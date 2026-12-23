//! Version 6 of the common controls, for the windows that ask for it.
//!
//! The program is linked without a manifest, so Windows gives it the old
//! controls: they look like Windows 2000 and never send `NM_CUSTOMDRAW`, which
//! leaves a check box or a radio button no way to be painted by its parent
//! without giving up its own state and its accessibility pattern. An activation
//! context gets the new controls without a manifest of our own, and so without
//! a build script or a step that the tests, the examples and the GNU toolchain
//! would each need. It also leaves every other window of the program alone.
use std::marker::PhantomData;
use std::mem::{size_of, zeroed};
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::ApplicationInstallationAndServicing::*;
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

// Not in windows-sys; values from winbase.h.
const ACTCTX_FLAG_ASSEMBLY_DIRECTORY_VALID: u32 = 0x4;
const ACTCTX_FLAG_RESOURCE_NAME_VALID: u32 = 0x8;
/// The manifest in shell32.dll that asks for version 6 and nothing else. Qt and
/// others rely on the same one; it has been there since Windows XP.
const SHELL_MANIFEST: usize = 124;

/// While this lives, controls created on this thread are of version 6. They
/// stay so afterwards: a window keeps the context it was created in.
pub struct VisualStyles {
    cookie: usize,
    // The context is active on one thread only.
    _thread: PhantomData<*const ()>,
}

impl VisualStyles {
    /// `None` if Windows refuses; the controls then are the old ones.
    pub fn enter() -> Option<Self> {
        let context = context()?;
        let mut cookie = 0;
        // SAFETY: the context is valid for the life of the process.
        let active = unsafe { ActivateActCtx(context as _, &mut cookie) } != 0;
        active.then_some(Self {
            cookie,
            _thread: PhantomData,
        })
    }
}

impl Drop for VisualStyles {
    fn drop(&mut self) {
        // SAFETY: the cookie comes from this thread's ActivateActCtx, and the
        // scopes end in reverse order, as Windows demands.
        unsafe {
            DeactivateActCtx(0, self.cookie);
        }
    }
}

/// Created once and never released: windows of the program refer to it.
fn context() -> Option<isize> {
    static CONTEXT: OnceLock<Option<isize>> = OnceLock::new();
    *CONTEXT.get_or_init(|| {
        let mut directory = [0u16; 260];
        // SAFETY: the buffer is live and its length is passed.
        let length = unsafe { GetSystemDirectoryW(directory.as_mut_ptr(), 260) } as usize;
        if length == 0 || length >= directory.len() {
            return None;
        }
        let source: Vec<u16> = directory[..length]
            .iter()
            .copied()
            .chain("\\shell32.dll\0".encode_utf16())
            .collect();
        // SAFETY: plain data; every pointer in it outlives the call. The
        // resource "name" is a number, as MAKEINTRESOURCE passes it.
        unsafe {
            let request = ACTCTXW {
                cbSize: size_of::<ACTCTXW>() as u32,
                dwFlags: ACTCTX_FLAG_RESOURCE_NAME_VALID | ACTCTX_FLAG_ASSEMBLY_DIRECTORY_VALID,
                lpSource: source.as_ptr(),
                lpAssemblyDirectory: directory.as_ptr(),
                lpResourceName: SHELL_MANIFEST as *const u16,
                ..zeroed()
            };
            let context = CreateActCtxW(&request);
            (context != INVALID_HANDLE_VALUE).then_some(context as isize)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const PAINT: u32 = 0x00_57_77_D9;
    thread_local! {
        static STAGES: RefCell<Vec<(usize, u32)>> = const { RefCell::new(Vec::new()) };
    }

    unsafe extern "system" fn parent(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if msg == WM_NOTIFY && (*(l as *const NMHDR)).code == NM_CUSTOMDRAW {
            let draw = &*(l as *const NMCUSTOMDRAW);
            STAGES.with_borrow_mut(|s| s.push((draw.hdr.idFrom, draw.dwDrawStage)));
            if draw.dwDrawStage == CDDS_PREPAINT {
                let brush = CreateSolidBrush(PAINT);
                FillRect(draw.hdc, &draw.rc, brush);
                DeleteObject(brush);
                return CDRF_SKIPDEFAULT as LRESULT;
            }
            return CDRF_DODEFAULT as LRESULT;
        }
        DefWindowProcW(hwnd, msg, w, l)
    }

    /// Paint a control into a bitmap. No window has to be shown for that.
    unsafe fn painted(control: HWND) -> COLORREF {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 120, 24);
        let previous = SelectObject(dc, bitmap);
        SendMessageW(
            control,
            WM_PRINTCLIENT,
            dc as usize,
            (PRF_CLIENT | PRF_ERASEBKGND) as LPARAM,
        );
        let pixel = GetPixel(dc, 60, 12);
        SelectObject(dc, previous);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        pixel
    }

    #[test]
    fn parent_paints_check_boxes_and_radio_buttons_that_keep_their_own_state() {
        let class: Vec<u16> = "MascotVisualStylesTest\0".encode_utf16().collect();
        let button: Vec<u16> = "BUTTON\0".encode_utf16().collect();
        // SAFETY: strings outlive the calls, the procedure is static, and every
        // window is created, used and destroyed on this thread.
        unsafe {
            let instance = GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(parent),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..zeroed()
            });
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                200,
                100,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!window.is_null());
            let styles = VisualStyles::enter().expect("Windows has the new controls");
            let controls = [(1, BS_AUTOCHECKBOX), (2, BS_AUTORADIOBUTTON)].map(|(id, kind)| {
                CreateWindowExW(
                    0,
                    button.as_ptr(),
                    class.as_ptr(),
                    WS_CHILD | WS_VISIBLE | kind as u32,
                    0,
                    id * 30,
                    120,
                    24,
                    window,
                    id as usize as HMENU,
                    instance,
                    null(),
                )
            });
            // The controls keep the new version after the scope has ended.
            drop(styles);
            for (id, control) in (1..).zip(controls) {
                assert!(!control.is_null());
                STAGES.take();
                assert_eq!(painted(control), PAINT, "control {id}");
                let stages = STAGES.take();
                assert!(stages.contains(&(id, CDDS_PREPAINT)), "{stages:?}");
                assert_eq!(SendMessageW(control, BM_GETCHECK, 0, 0), 0);
                SendMessageW(control, BM_CLICK, 0, 0);
                assert_eq!(
                    SendMessageW(control, BM_GETCHECK, 0, 0),
                    BST_CHECKED as LRESULT
                );
            }
            DestroyWindow(window);
        }
    }
}
