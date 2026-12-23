//! Native Windows host. Coordinates are physical virtual-desktop pixels and the
//! pixel surface passed to `present` is premultiplied BGRA (ARGB `u32` values).
use crate::{Rect, Vec2, WindowInfo, World};
use std::ffi::c_void;
use std::mem::{size_of, size_of_val, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    Mutex, OnceLock,
};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    CreateMutexW, CreateWaitableTimerExW, GetCurrentProcessId, SetWaitableTimer, INFINITE,
    SYNCHRONIZATION_SYNCHRONIZE, TIMER_MODIFY_STATE,
};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS_NAME: &[u16] = &[
    99, 108, 97, 117, 100, 101, 45, 109, 97, 115, 99, 111, 116, 45, 110, 97, 116, 105, 118, 101, 0,
];
const TRAY_MESSAGE: u32 = WM_APP + 23;
pub const RESUME_COMMAND_ID: u16 = 40;
const TRAY_ICON: &[u8] = include_bytes!("../assets/claude-icon.ico");
// Always return to the frame loop even if mouse input keeps arriving faster
// than it can be dispatched. The next iteration resumes draining the queue.
const MAX_MESSAGES_PER_PUMP: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum InputEvent {
    PointerDown(Vec2),
    PointerMove(Vec2),
    PointerUp(Vec2),
    PointerCancel,
    DoubleClick,
    Command(u16),
    Quit,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuState {
    pub selected_action: u16,
    pub paused: bool,
    pub hide_fullscreen: bool,
    pub autostart: bool,
    pub auto_updates: bool,
    pub auto_install_updates: bool,
    pub chase: bool,
    pub scale: f64,
    pub target_fps: u32,
    pub show_bubbles: bool,
    pub social_enabled: bool,
    pub auto_activities: bool,
    pub auto_reactions: bool,
    pub desktop_perches: bool,
    pub personal_space_min: f64,
    pub personal_space_max: f64,
    pub body_color: u32,
    pub satisfaction: u8,
}
impl Default for MenuState {
    fn default() -> Self {
        Self {
            selected_action: 1,
            paused: false,
            hide_fullscreen: false,
            autostart: false,
            auto_updates: true,
            auto_install_updates: false,
            chase: false,
            scale: 1.0,
            target_fps: crate::timing::DEFAULT_FPS,
            show_bubbles: true,
            social_enabled: true,
            auto_activities: true,
            auto_reactions: true,
            desktop_perches: true,
            personal_space_min: 24.0,
            personal_space_max: 96.0,
            body_color: crate::palette::DEFAULT_BODY_COLOR,
            satisfaction: 75,
        }
    }
}

/// Own this guard for the lifetime of the process. `Ok(None)` means another copy is running.
pub struct InstanceGuard(HANDLE);
impl InstanceGuard {
    pub fn acquire(name: &str) -> Result<Option<Self>, String> {
        let name = wide(name);
        let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        if handle.is_null() {
            return Err(last_error("CreateMutexW"));
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                CloseHandle(handle);
            }
            Ok(None)
        } else {
            Ok(Some(Self(handle)))
        }
    }
}
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                CloseHandle(self.0);
            }
        }
    }
}

/// Establish per-monitor physical-pixel coordinates before creating any windows.
pub fn initialize() -> Result<(), String> {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            let e = GetLastError();
            // ERROR_ACCESS_DENIED usually means the executable manifest already
            // selected awareness. Accept it only when it selected the exact
            // context this host requires for physical-pixel coordinates.
            let already_per_monitor_v2 = e == ERROR_ACCESS_DENIED
                && AreDpiAwarenessContextsEqual(
                    GetThreadDpiAwarenessContext(),
                    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
                ) != 0;
            if !already_per_monitor_v2 {
                return Err(format!("SetProcessDpiAwarenessContext failed ({e})"));
            }
        }
    }
    ensure_class()
}

struct HostState {
    events: Mutex<Vec<InputEvent>>,
    menu_state: Mutex<MenuState>,
    dragging: AtomicBool,
    visible: AtomicBool,
    hwnd: HWND,
    tray: bool,
    tray_id: u32,
    tray_icon: HICON,
}
static NEXT_TRAY_ID: AtomicU32 = AtomicU32::new(1);
static CLASS: OnceLock<Result<(), String>> = OnceLock::new();

pub struct NativeHost {
    state: Box<HostState>,
    dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    dib: *mut c_void,
    dib_size: (i32, i32),
}

impl NativeHost {
    pub fn choose_body_color(&self, initial: u32) -> Option<u32> {
        use windows_sys::Win32::UI::Controls::Dialogs::*;
        let convert = |rgb: u32| ((rgb & 255) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 255);
        let mut custom = [0xFFFFFFu32; 16];
        for (slot, (_, _, rgb)) in custom.iter_mut().zip(crate::palette::PRESETS.iter()) {
            *slot = convert(*rgb);
        }
        let mut dialog = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.state.hwnd,
            rgbResult: convert(initial),
            lpCustColors: custom.as_mut_ptr(),
            Flags: CC_FULLOPEN | CC_RGBINIT | CC_ANYCOLOR,
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: owner is a live native window; custom colors and dialog
        // storage remain valid until this synchronous OS dialog returns.
        (unsafe { ChooseColorW(&mut dialog) } != 0).then(|| convert(dialog.rgbResult))
    }
    pub fn new(title: &str, width: i32, height: i32, tray: bool) -> Result<Self, String> {
        ensure_class()?;
        if width <= 0 || height <= 0 {
            return Err("window dimensions must be positive".into());
        }
        let mut state = Box::new(HostState {
            events: Mutex::new(Vec::new()),
            menu_state: Mutex::new(MenuState::default()),
            dragging: AtomicBool::new(false),
            visible: AtomicBool::new(false),
            hwnd: null_mut(),
            tray,
            tray_id: NEXT_TRAY_ID.fetch_add(1, Ordering::Relaxed),
            tray_icon: null_mut(),
        });
        let hinst = unsafe { GetModuleHandleW(null()) };
        if hinst.is_null() {
            return Err(last_error("GetModuleHandleW"));
        }
        let title = wide(title);
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS_NAME.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                width,
                height,
                null_mut(),
                null_mut(),
                hinst,
                (&mut *state as *mut HostState).cast(),
            )
        };
        if hwnd.is_null() {
            return Err(last_error("CreateWindowExW"));
        }
        state.hwnd = hwnd;
        let mut host = Self {
            state,
            dc: null_mut(),
            bitmap: null_mut(),
            old_bitmap: null_mut(),
            dib: null_mut(),
            dib_size: (0, 0),
        };
        if tray {
            if let Err(e) = host.add_tray() {
                drop(host);
                return Err(e);
            }
        }
        Ok(host)
    }

    pub fn hwnd(&self) -> HWND {
        self.state.hwnd
    }

    /// Make this host visible to UI inspection tools without activating it.
    /// The default host remains a tool window; callers must opt in explicitly.
    pub fn expose_for_inspection(&self) -> Result<(), String> {
        unsafe {
            let mut style = GetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE);
            style &= !(WS_EX_TOOLWINDOW as isize);
            style |= WS_EX_APPWINDOW as isize;
            SetLastError(0);
            let previous = SetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE, style);
            let error = GetLastError();
            if previous == 0 && error != 0 {
                return Err(format!("SetWindowLongPtrW(GWL_EXSTYLE) failed ({error})"));
            }
            if SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            ) == 0
            {
                return Err(last_error("SetWindowPos(SWP_FRAMECHANGED)"));
            }
        }
        Ok(())
    }

    /// Make this overlay ignore pointer input while remaining visible and topmost.
    /// Intended for cosmetic overlays that must never block the foreign window.
    pub fn set_input_transparent(&self) -> Result<(), String> {
        unsafe {
            let mut style = GetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE);
            style |= (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
            SetLastError(0);
            let previous = SetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE, style);
            let error = GetLastError();
            if previous == 0 && error != 0 {
                return Err(format!("SetWindowLongPtrW(GWL_EXSTYLE) failed ({error})"));
            }
            if SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            ) == 0
            {
                return Err(last_error("SetWindowPos(SWP_FRAMECHANGED)"));
            }
        }
        Ok(())
    }

    pub fn take_events(&self) -> Vec<InputEvent> {
        self.state
            .events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect()
    }
    pub fn set_visible(&self, visible: bool) {
        if !change_visibility(&self.state.visible, visible) {
            return;
        }
        unsafe {
            ShowWindow(
                self.state.hwnd,
                if visible { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
    }
    pub fn set_size(&self, width: i32, height: i32) -> Result<(), String> {
        if width <= 0 || height <= 0 {
            return Err("window dimensions must be positive".into());
        }
        if unsafe {
            SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                width,
                height,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        } == 0
        {
            Err(last_error("SetWindowPos"))
        } else {
            Ok(())
        }
    }
    pub fn set_menu_state(&self, menu_state: MenuState) {
        *self
            .state
            .menu_state
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = menu_state;
    }

    /// Present one premultiplied BGRA canvas at physical desktop coordinate `(x,y)`.
    pub fn present(&mut self, pixels: &[u32], x: i32, y: i32) -> Result<(), String> {
        let mut size = unsafe { zeroed::<RECT>() };
        if unsafe { GetWindowRect(self.state.hwnd, &mut size) } == 0 {
            return Err(last_error("GetWindowRect"));
        }
        let width = size.right - size.left;
        let height = size.bottom - size.top;
        if width <= 0 || height <= 0 || pixels.len() < width as usize * height as usize {
            return Err("pixel buffer is smaller than the host window".into());
        }
        if self.dib_size != (width, height) {
            self.resize_dib(width, height)?;
        }
        // SAFETY: resize_dib created a writable 32-bit top-down DIB of exactly this
        // size, and the length check above guarantees the source contains all pixels.
        unsafe {
            std::ptr::copy_nonoverlapping(
                pixels.as_ptr(),
                self.dib.cast::<u32>(),
                (width as usize) * (height as usize),
            );
        }
        let dst = POINT { x, y };
        let src = POINT { x: 0, y: 0 };
        let sz = SIZE {
            cx: width,
            cy: height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        if unsafe {
            UpdateLayeredWindow(
                self.state.hwnd,
                null_mut(),
                &dst,
                &sz,
                self.dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            )
        } == 0
        {
            return Err(last_error("UpdateLayeredWindow"));
        }
        Ok(())
    }

    fn resize_dib(&mut self, width: i32, height: i32) -> Result<(), String> {
        unsafe {
            if !self.dc.is_null() {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.dc, self.old_bitmap);
                    self.old_bitmap = null_mut();
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                    self.bitmap = null_mut();
                }
                DeleteDC(self.dc);
                self.dc = null_mut();
                self.dib = null_mut();
                self.dib_size = (0, 0);
            }
            let screen = GetDC(null_mut());
            if screen.is_null() {
                return Err(last_error("GetDC"));
            }
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            if dc.is_null() {
                return Err(last_error("CreateCompatibleDC"));
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                DeleteDC(dc);
                return Err(last_error("CreateDIBSection"));
            }
            let old = SelectObject(dc, bitmap);
            if old.is_null() || old as isize == GDI_ERROR as isize {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return Err(last_error("SelectObject"));
            }
            self.dc = dc;
            self.bitmap = bitmap;
            self.old_bitmap = old;
            self.dib = bits;
            self.dib_size = (width, height);
        }
        Ok(())
    }

    pub fn refresh_tray_language(&self) {
        if self.state.tray_icon.is_null() {
            return;
        }
        let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.state.hwnd;
        data.uID = self.state.tray_id;
        data.uFlags = NIF_TIP;
        let tip = wide(crate::language::text(
            "Claude · Desktop pet",
            "Клод — питомец рабочего стола",
        ));
        let n = tip.len().min(data.szTip.len());
        data.szTip[..n].copy_from_slice(&tip[..n]);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }
    fn add_tray(&mut self) -> Result<(), String> {
        let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.state.hwnd;
        data.uID = self.state.tray_id;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = TRAY_MESSAGE;
        let icon = unsafe { tray_icon_from_ico(TRAY_ICON) };
        if icon.is_null() {
            return Err("embedded tray icon could not be decoded".into());
        }
        data.hIcon = icon;
        let tip = wide(crate::language::text(
            "Claude · Desktop pet",
            "Клод — питомец рабочего стола",
        ));
        let n = tip.len().min(data.szTip.len());
        data.szTip[..n].copy_from_slice(&tip[..n]);
        if unsafe { Shell_NotifyIconW(NIM_ADD, &data) } == 0 {
            unsafe { DestroyIcon(icon) };
            Err(last_error("Shell_NotifyIconW(NIM_ADD)"))
        } else {
            // The host owns this icon until it removes the tray entry.
            self.state.tray_icon = icon;
            Ok(())
        }
    }

    pub fn pump() -> bool {
        unsafe {
            let mut msg: MSG = zeroed();
            let mut running = true;
            for _ in 0..MAX_MESSAGES_PER_PUMP {
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                    break;
                }
                if msg.message == WM_QUIT {
                    running = false;
                    break;
                }
                if crate::preferences::preprocess_message(&msg) {
                    continue;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            running
        }
    }

    pub fn wait(milliseconds: u32) {
        unsafe {
            MsgWaitForMultipleObjects(0, null(), 0, milliseconds, QS_ALLINPUT);
        }
    }

    /// Wait for a frame deadline while still waking for native input. Uses a
    /// per-call high-resolution waitable timer when Windows supports it.
    pub fn wait_precise(duration: std::time::Duration) {
        let ticks = duration.as_nanos().saturating_add(99) / 100;
        if ticks == 0 {
            return;
        }
        unsafe {
            // CREATE_WAITABLE_TIMER_HIGH_RESOLUTION is available on newer
            // Windows builds; older builds reject the flag and use the legacy wait.
            let timer = CreateWaitableTimerExW(
                null(),
                null(),
                0x2,
                TIMER_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
            );
            if timer.is_null() {
                Self::wait(wait_millis_ceil(duration));
                return;
            }
            struct TimerGuard(HANDLE);
            impl Drop for TimerGuard {
                fn drop(&mut self) {
                    unsafe {
                        CloseHandle(self.0);
                    }
                }
            }
            let _guard = TimerGuard(timer);
            let due = -(ticks.min(i64::MAX as u128) as i64);
            if SetWaitableTimer(timer, &due, 0, None, null(), 0) == 0 {
                Self::wait(wait_millis_ceil(duration));
                return;
            }
            MsgWaitForMultipleObjects(1, &timer, 0, INFINITE, QS_ALLINPUT);
        }
    }
}

fn change_visibility(current: &AtomicBool, visible: bool) -> bool {
    current.swap(visible, Ordering::Relaxed) != visible
}

fn enqueue_pointer_end(
    captured: &AtomicBool,
    events: &Mutex<Vec<InputEvent>>,
    event: impl FnOnce() -> InputEvent,
) {
    if captured.swap(false, Ordering::Relaxed) {
        events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(event());
    }
}

fn enqueue_pointer_move(events: &mut Vec<InputEvent>, point: Vec2) {
    if let Some(InputEvent::PointerMove(last)) = events.last_mut() {
        *last = point;
    } else {
        events.push(InputEvent::PointerMove(point));
    }
}

impl Drop for NativeHost {
    fn drop(&mut self) {
        unsafe {
            if self.state.tray {
                let mut data: NOTIFYICONDATAW = zeroed();
                data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                data.hWnd = self.state.hwnd;
                data.uID = self.state.tray_id;
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            if !self.state.tray_icon.is_null() {
                DestroyIcon(self.state.tray_icon);
                self.state.tray_icon = null_mut();
            }
            if !self.dc.is_null() {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.dc, self.old_bitmap);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.dc);
            }
            if !self.state.hwnd.is_null() && IsWindow(self.state.hwnd) != 0 {
                DestroyWindow(self.state.hwnd);
            }
        }
    }
}

fn wait_millis_ceil(duration: std::time::Duration) -> u32 {
    duration
        .as_millis()
        .saturating_add(u128::from(
            !duration.subsec_nanos().is_multiple_of(1_000_000),
        ))
        .min(u32::MAX as u128) as u32
}

#[cfg(windows)]
unsafe fn tray_icon_from_ico(ico: &[u8]) -> HICON {
    icon_from_ico(ico, 32)
}

/// Returns an owned icon; the caller must destroy it after its window closes.
pub(crate) unsafe fn application_icon(size: i32) -> HICON {
    icon_from_ico(TRAY_ICON, size)
}

unsafe fn icon_from_ico(ico: &[u8], requested: i32) -> HICON {
    // ICO directory entries point at RT_ICON-compatible payloads. The checked-in
    // icon includes PNG-compressed frames, supported by Windows Vista and newer.
    if ico.len() < 6 || ico[0..4] != [0, 0, 1, 0] {
        return null_mut();
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let directory_end = match 6usize.checked_add(count.saturating_mul(16)) {
        Some(end) if end <= ico.len() => end,
        _ => return null_mut(),
    };
    let mut selected: Option<(usize, usize, usize)> = None;
    for entry in ico[6..directory_end].as_chunks::<16>().0 {
        let width = if entry[0] == 0 {
            256
        } else {
            entry[0] as usize
        };
        let height = if entry[1] == 0 {
            256
        } else {
            entry[1] as usize
        };
        let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        if width >= 32
            && height >= 32
            && offset >= directory_end
            && offset.checked_add(size).is_some_and(|end| end <= ico.len())
            && selected.is_none_or(|(_, _, best): (usize, usize, usize)| width * height > best)
        {
            selected = Some((offset, size, width * height));
        }
    }
    let Some((offset, size, _)) = selected else {
        return null_mut();
    };
    CreateIconFromResourceEx(
        ico[offset..offset + size].as_ptr(),
        size as u32,
        1,
        0x0003_0000,
        requested,
        requested,
        LR_DEFAULTCOLOR,
    )
}

/// Owns a menu tree until it is attached to its parent (or explicitly destroyed).
/// DestroyMenu recursively frees any submenus already attached to the root.
struct MenuGuard(HMENU);
impl MenuGuard {
    unsafe fn popup() -> Option<Self> {
        let menu = CreatePopupMenu();
        (!menu.is_null()).then_some(Self(menu))
    }
    fn raw(&self) -> HMENU {
        self.0
    }
    fn into_raw(self) -> HMENU {
        let menu = self.0;
        std::mem::forget(self);
        menu
    }
}
impl Drop for MenuGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                DestroyMenu(self.0);
            }
        }
    }
}

unsafe fn append_item(menu: HMENU, id: u16, label: &str, flags: u32) -> bool {
    let label = wide(label);
    AppendMenuW(menu, flags | MF_STRING, id as usize, label.as_ptr()) != 0
}

unsafe fn append_submenu(parent: HMENU, child: MenuGuard, label: &str) -> bool {
    let label = wide(label);
    if AppendMenuW(parent, MF_POPUP, child.raw() as usize, label.as_ptr()) == 0 {
        return false;
    }
    child.into_raw(); // ownership moved to parent
    true
}

unsafe fn build_menu_tree(s: MenuState) -> Option<MenuGuard> {
    let root = MenuGuard::popup()?;
    if s.paused
        && (!append_item(
            root.raw(),
            RESUME_COMMAND_ID,
            crate::language::text("Resume", "Продолжить"),
            0,
        ) || AppendMenuW(root.raw(), MF_SEPARATOR, 0, null()) == 0)
    {
        return None;
    }
    let activities = MenuGuard::popup()?;
    for (id, label) in [
        (70, crate::language::text("Jump", "Прыгнуть")),
        (71, crate::language::text("Pet", "Погладить")),
        (72, crate::language::text("Dance", "Потанцевать")),
        (73, crate::language::text("Wave", "Помахать")),
        (
            74,
            crate::language::text("Type on laptop", "Печатать на ноутбуке"),
        ),
        (75, crate::language::text("Stretch", "Потянуться")),
        (76, crate::language::text("Look around", "Осмотреться")),
    ] {
        if !append_item(activities.raw(), id, label, 0) {
            return None;
        }
    }
    for id in 74..=76 {
        check_menu(activities.raw(), id, s.selected_action == id);
    }
    let scenes = MenuGuard::popup()?;
    for (index, spec) in crate::activities::visible().enumerate() {
        if crate::activities::visible()
            .take(index)
            .any(|previous| previous.group == spec.group)
        {
            continue;
        }
        let group = MenuGuard::popup()?;
        for scene in crate::activities::visible().filter(|scene| scene.group == spec.group) {
            let command = 100 + scene.id.0 as u16;
            if !append_item(group.raw(), command, scene.title(), 0) {
                return None;
            }
            check_menu(group.raw(), command, s.selected_action == command);
        }
        if !append_submenu(scenes.raw(), group, spec.group.label()) {
            return None;
        }
    }
    if !append_submenu(
        activities.raw(),
        scenes,
        &crate::localized_format!(
            "All activities ({})",
            "Все занятия ({})",
            crate::activities::visible().count()
        ),
    ) {
        return None;
    }
    if !append_submenu(
        root.raw(),
        activities,
        crate::language::text("Activities", "Заняться"),
    ) || !append_item(
        root.raw(),
        0,
        &crate::localized_format!(
            "Mood: {} · {}%",
            "Настроение: {} · {}%",
            if s.satisfaction >= 70 {
                crate::language::text("happy", "доволен")
            } else if s.satisfaction >= 35 {
                crate::language::text("calm", "спокоен")
            } else {
                crate::language::text("angry", "сердится")
            },
            s.satisfaction.min(100)
        ),
        MF_GRAYED,
    ) || AppendMenuW(root.raw(), MF_SEPARATOR, 0, null()) == 0
    {
        return None;
    }

    let actions = MenuGuard::popup()?;
    for (id, label) in [
        (1, crate::language::text("Walk", "Гулять")),
        (2, crate::language::text("Sit", "Сидеть")),
        (3, crate::language::text("Sleep", "Спать")),
        (4, crate::language::text("Climb", "Карабкаться")),
        (
            5,
            crate::language::text("Chase cursor", "Бегать за курсором"),
        ),
    ] {
        if !append_item(actions.raw(), id, label, 0) {
            return None;
        }
    }
    if (1..=4).contains(&s.selected_action) {
        CheckMenuRadioItem(actions.raw(), 1, 4, s.selected_action as u32, MF_BYCOMMAND);
    } else {
        for id in 1..=4 {
            check_menu(actions.raw(), id, false);
        }
    }
    check_menu(actions.raw(), 5, s.chase);
    if !append_submenu(
        root.raw(),
        actions,
        crate::language::text("Behavior", "Поведение"),
    ) {
        return None;
    }

    let friends = MenuGuard::popup()?;
    let together = MenuGuard::popup()?;
    for (id, label) in [
        (
            90,
            crate::language::text("Choose together", "Выбрать вместе"),
        ),
        (91, crate::language::text("Say hello", "Поздороваться")),
        (92, crate::language::text("High five", "Дать пять")),
        (
            93,
            crate::language::text("Dance together", "Потанцевать вместе"),
        ),
        (
            94,
            crate::language::text("Share a laptop", "Посидеть за ноутбуком"),
        ),
        (
            95,
            crate::language::text("Cheer up a friend", "Подбодрить друга"),
        ),
        (
            96,
            crate::language::text("Play tag", "Поиграть в догонялки"),
        ),
        (
            97,
            crate::language::text("Build a tower together", "Построить башню всем вместе"),
        ),
        (
            98,
            crate::language::text("Play leapfrog", "Поиграть в чехарду"),
        ),
        (
            99,
            crate::language::text("Start a play fight", "Устроить дружескую потасовку"),
        ),
    ] {
        if !append_item(together.raw(), id, label, 0) {
            return None;
        }
    }
    if !append_item(
        friends.raw(),
        20,
        crate::language::text("Invite Claude", "Позвать Claude"),
        0,
    ) || !append_submenu(
        friends.raw(),
        together,
        crate::language::text("With a friend", "Вместе с другом"),
    ) || !append_item(
        friends.raw(),
        45,
        crate::language::text("Interact with friends", "Взаимодействовать с друзьями"),
        0,
    ) {
        return None;
    }
    check_menu(friends.raw(), 45, s.social_enabled);
    if !append_item(
        friends.raw(),
        30,
        crate::language::text("Remove this pet", "Убрать этого питомца"),
        0,
    ) || !append_submenu(
        root.raw(),
        friends,
        crate::language::text("Friends", "Друзья"),
    ) {
        return None;
    }

    if !append_item(
        root.raw(),
        49,
        crate::language::text("Open settings…", "Открыть настройки…"),
        0,
    ) || AppendMenuW(root.raw(), MF_SEPARATOR, 0, null()) == 0
        || !append_item(root.raw(), 31, crate::language::text("Exit", "Выход"), 0)
    {
        return None;
    }
    Some(root)
}

unsafe fn check_menu(menu: HMENU, id: u16, checked: bool) {
    CheckMenuItem(
        menu,
        id as u32,
        MF_BYCOMMAND | if checked { MF_CHECKED } else { MF_UNCHECKED },
    );
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam as *const CREATESTRUCTW;
        // SAFETY: Windows sends WM_NCCREATE synchronously from CreateWindowExW with
        // its CREATESTRUCTW pointer in LPARAM; lpCreateParams is our still-live Box.
        if !cs.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        }
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HostState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    // SAFETY: NativeHost keeps HostState in a Box at a stable address until after
    // DestroyWindow returns in Drop. The callback only mutates its Mutex event queue.
    let state = &*ptr;
    if msg == taskbar_created_message() {
        if state.tray && !state.tray_icon.is_null() {
            add_tray_icon(state);
        }
        return 0;
    }
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => {
            state.dragging.store(true, Ordering::Relaxed);
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::PointerDown(cursor_point()));
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE if GetCapture() == hwnd => {
            enqueue_pointer_move(
                &mut state.events.lock().unwrap_or_else(|e| e.into_inner()),
                cursor_point(),
            );
            0
        }
        WM_LBUTTONUP => {
            enqueue_pointer_end(&state.dragging, &state.events, || {
                InputEvent::PointerUp(cursor_point())
            });
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            0
        }
        WM_CANCELMODE | WM_CAPTURECHANGED => {
            // The pointer is no longer ours. Its current desktop location
            // is not a release coordinate and must not throw or pet Claude.
            enqueue_pointer_end(&state.dragging, &state.events, || InputEvent::PointerCancel);
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::DoubleClick);
            0
        }
        WM_CONTEXTMENU => {
            show_menu(hwnd, state);
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xffff) as u16;
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::Command(id));
            0
        }
        WM_CLOSE => {
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::Quit);
            0
        }
        TRAY_MESSAGE => {
            if lparam as u32 == WM_RBUTTONUP
                || lparam as u32 == WM_CONTEXTMENU
                || lparam as u32 == WM_LBUTTONUP
            {
                show_menu(hwnd, state);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn taskbar_created_message() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) })
}

unsafe fn add_tray_icon(state: &HostState) {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = state.hwnd;
    data.uID = state.tray_id;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY_MESSAGE;
    data.hIcon = state.tray_icon;
    let tip = wide(crate::language::text(
        "Claude · Desktop pet",
        "Клод — питомец рабочего стола",
    ));
    let n = tip.len().min(data.szTip.len());
    data.szTip[..n].copy_from_slice(&tip[..n]);
    Shell_NotifyIconW(NIM_ADD, &data);
}

fn show_menu(hwnd: HWND, state: &HostState) {
    unsafe {
        let s = *state.menu_state.lock().unwrap_or_else(|e| e.into_inner());
        let Some(menu) = build_menu_tree(s) else {
            return;
        };
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        let chosen = TrackPopupMenu(
            menu.raw(),
            TPM_RIGHTBUTTON | TPM_RETURNCMD,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        if chosen != 0 {
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::Command(chosen as u16));
        }
        // Required for notification-area menus so Explorer dismisses the menu
        // after TrackPopupMenu returns.
        PostMessageW(hwnd, WM_NULL, 0, 0);
    }
}

pub fn snapshot() -> World {
    unsafe {
        let mut world = World::default();
        world.windows.clear();
        world.work_areas.clear();
        world.work_areas = monitors().iter().map(|m| m.work).collect();
        if world.work_areas.is_empty() {
            world.work_areas.push(Rect::new(0.0, 0.0, 1920.0, 1040.0));
        }
        if let Some(cursor) = cursor_position() {
            world.cursor = cursor;
        }
        let mut last: LASTINPUTINFO = zeroed();
        last.cbSize = size_of::<LASTINPUTINFO>() as u32;
        if GetLastInputInfo(&mut last) != 0 {
            world.idle_seconds = (GetTickCount().wrapping_sub(last.dwTime) as f64) / 1000.0;
        }
        let mut list: Vec<WindowInfo> = Vec::new();
        world.windows_sampled_at = Some(std::time::Instant::now());
        EnumWindows(
            Some(enum_window),
            (&mut list as *mut Vec<WindowInfo>) as LPARAM,
        );
        list.reverse();
        world.windows = list;
        world.video_window = None;
        world
    }
}

// Auto-hide taskbars do not reliably change rcWork. Their visible geometry
// is the physical floor while they slide into view; never change shell settings.
fn clip_bottom_taskbar(mut work: Rect, full: Rect, bar: Rect) -> Rect {
    let visible_height = bar.bottom().min(full.bottom()) - bar.y.max(full.y);
    let overlap = bar.right().min(full.right()) - bar.x.max(full.x);
    if bar.is_valid()
        && visible_height > 4.0
        && overlap >= full.w * 0.5
        && bar.y >= full.bottom() - full.h * 0.3
        && bar.y > work.y + 100.0
        && bar.y < work.bottom()
    {
        work.h = bar.y - work.y;
    }
    work
}
unsafe fn visible_taskbars() -> Vec<Rect> {
    let mut bars = Vec::with_capacity(4);
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = wide(class);
        let mut previous = null_mut();
        for _ in 0..16 {
            let hwnd = FindWindowExW(null_mut(), previous, class.as_ptr(), null());
            if hwnd.is_null() || hwnd == previous {
                break;
            }
            previous = hwnd;
            let mut rect: RECT = zeroed();
            if IsWindowVisible(hwnd) != 0 && GetWindowRect(hwnd, &mut rect) != 0 {
                bars.push(Rect::new(
                    rect.left as f64,
                    rect.top as f64,
                    (rect.right - rect.left) as f64,
                    (rect.bottom - rect.top) as f64,
                ));
            }
        }
    }
    bars
}

/// Connected monitors in enumeration order, with work areas as the app uses them.
pub fn monitors() -> Vec<crate::displays::Monitor> {
    let mut found: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only receives `found`, which outlives the call.
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(enum_monitor),
            (&mut found as *mut Vec<Monitor>) as LPARAM,
        );
    }
    let taskbars = unsafe { visible_taskbars() };
    let rect = |r: RECT| {
        Rect::new(
            r.left as f64,
            r.top as f64,
            (r.right - r.left) as f64,
            (r.bottom - r.top) as f64,
        )
    };
    found
        .iter()
        .map(|m| {
            let full = rect(m.full);
            let (mut dpi_x, mut dpi_y) = (0, 0);
            // SAFETY: the handle comes from the enumeration above; both outputs are live.
            if unsafe { GetDpiForMonitor(m.handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
                != S_OK
            {
                dpi_x = 0;
            }
            crate::displays::Monitor {
                full,
                work: taskbars.iter().fold(rect(m.work), |work, &bar| {
                    clip_bottom_taskbar(work, full, bar)
                }),
                primary: m.primary,
                dpi: dpi_x,
            }
        })
        .collect()
}

/// Where a window really is, for `--desktop-probe`.
pub struct PlacedWindow {
    /// Bounds from the desktop compositor in physical pixels. Unlike
    /// `GetWindowRect`, these are not adjusted for the caller's DPI awareness.
    pub frame: Rect,
    /// Full rectangle of the monitor Windows assigns the window to.
    pub monitor: Rect,
    pub dpi: u32,
}

/// Where `host` really is on the desktop.
pub fn placed_window(host: &NativeHost) -> Result<PlacedWindow, String> {
    let hwnd = host.hwnd();
    let rect = |r: RECT| {
        Rect::new(
            r.left as f64,
            r.top as f64,
            (r.right - r.left) as f64,
            (r.bottom - r.top) as f64,
        )
    };
    // SAFETY: the window is alive while `host` is borrowed; the output
    // structures are live and their sizes are passed.
    unsafe {
        let mut frame: RECT = zeroed();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut frame as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        ) != S_OK
        {
            return Err("DwmGetWindowAttribute failed".into());
        }
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return Err("GetMonitorInfoW failed".into());
        }
        Ok(PlacedWindow {
            frame: rect(frame),
            monitor: rect(info.rcMonitor),
            dpi: GetDpiForWindow(hwnd),
        })
    }
}

/// DPI awareness of the calling thread, as a stable report string.
pub fn dpi_awareness() -> &'static str {
    // SAFETY: both calls only inspect awareness context handles.
    unsafe {
        let current = GetThreadDpiAwarenessContext();
        [
            (DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, "per-monitor-v2"),
            (DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, "per-monitor"),
            (DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, "system"),
            (DPI_AWARENESS_CONTEXT_UNAWARE, "unaware"),
        ]
        .into_iter()
        .find(|&(context, _)| AreDpiAwarenessContextsEqual(current, context) != 0)
        .map_or("unknown", |(_, name)| name)
    }
}

/// Windows `major.minor`, build and update revision from the registry.
pub fn windows_version() -> (String, u32, u32) {
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let number = |name: &str| {
        let name = wide(name);
        let mut value = 0u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: the output buffer is a u32 and `size` states its length.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut value as *mut u32).cast(),
                &mut size,
            )
        };
        if status == 0 {
            value
        } else {
            0
        }
    };
    let build = {
        let name = wide("CurrentBuildNumber");
        let mut text = [0u16; 16];
        let mut size = size_of_val(&text) as u32;
        // SAFETY: the output buffer and its byte length match.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                text.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let length = text.iter().position(|&c| c == 0).unwrap_or(0);
        if status == 0 {
            String::from_utf16_lossy(&text[..length])
                .parse()
                .unwrap_or(0)
        } else {
            0
        }
    };
    let version = format!(
        "{}.{}",
        number("CurrentMajorVersionNumber"),
        number("CurrentMinorVersionNumber")
    );
    (version, build, number("UBR"))
}

struct Monitor {
    handle: HMONITOR,
    work: RECT,
    full: RECT,
    primary: bool,
}
unsafe extern "system" fn enum_monitor(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    // SAFETY: EnumDisplayMonitors invokes this callback synchronously with the
    // address of the caller-owned Vec<Monitor> supplied as dwData.
    if GetMonitorInfoW(h, &mut info) != 0 {
        (*(data as *mut Vec<Monitor>)).push(Monitor {
            handle: h,
            primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
            work: info.rcWork,
            full: info.rcMonitor,
        });
    }
    1
}
unsafe extern "system" fn enum_window(hwnd: HWND, data: LPARAM) -> BOOL {
    // SAFETY: EnumWindows invokes this callback synchronously with the address of
    // the caller-owned Vec<WindowInfo> supplied as lParam.
    let vec = &mut *(data as *mut Vec<WindowInfo>);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == GetCurrentProcessId() {
        return 1;
    }
    if !GetWindow(hwnd, GW_OWNER).is_null() {
        return 1;
    }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex & WS_EX_TOOLWINDOW != 0 {
        return 1;
    }
    let mut class_buf = [0u16; 128];
    let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    let class = String::from_utf16_lossy(&class_buf[..class_len.max(0) as usize]);
    let is_file_manager = matches!(class.as_str(), "CabinetWClass" | "ExploreWClass");
    if matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return 1;
    }
    let mut cloaked = 0u32;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        &mut cloaked as *mut _ as *mut c_void,
        size_of::<u32>() as u32,
    ) == S_OK
        && cloaked != 0
    {
        return 1;
    }
    let mut rect: RECT = zeroed();
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        &mut rect as *mut _ as *mut c_void,
        size_of::<RECT>() as u32,
    ) != S_OK
        && GetWindowRect(hwnd, &mut rect) == 0
    {
        return 1;
    }
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return 1;
    }
    let len = GetWindowTextLengthW(hwnd);
    let mut title_buf = vec![0u16; (len.max(0) as usize) + 1];
    GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
    let title = String::from_utf16_lossy(
        &title_buf[..title_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(title_buf.len())],
    );
    let active = GetForegroundWindow() == hwnd;
    let mut fullscreen = false;
    if active && unsafe { IsZoomed(hwnd) } == 0 {
        let mut mons = Vec::<Monitor>::new();
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(enum_monitor),
            (&mut mons as *mut Vec<Monitor>) as LPARAM,
        );
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
        // A maximized window may cover the monitor when taskbar auto-hide is
        // enabled. Treat only borderless popup windows as fullscreen candidates.
        let borderless =
            style & (WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) == 0;
        fullscreen = borderless
            && mons.iter().any(|m| {
                (rect.left - m.full.left).abs() <= 2
                    && (rect.top - m.full.top).abs() <= 2
                    && (rect.right - m.full.right).abs() <= 2
                    && (rect.bottom - m.full.bottom).abs() <= 2
            });
    }
    vec.push(WindowInfo {
        id: hwnd as usize,
        rect: Rect::new(
            rect.left as f64,
            rect.top as f64,
            (rect.right - rect.left) as f64,
            (rect.bottom - rect.top) as f64,
        ),
        title,
        active,
        fullscreen,
        is_file_manager,
        is_desktop_icon: false,
    });
    1
}

fn ensure_class() -> Result<(), String> {
    CLASS
        .get_or_init(|| unsafe {
            let hinst = GetModuleHandleW(null());
            if hinst.is_null() {
                return Err(last_error("GetModuleHandleW"));
            }
            let wc = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: CLASS_NAME.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                let e = GetLastError();
                if e != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(format!("RegisterClassW failed ({e})"));
                }
            }
            Ok(())
        })
        .clone()
}
/// Current pointer position in physical desktop pixels. This is one cheap
/// call, unlike `snapshot`, so the frame loop reads it on every pass: a pet
/// hanging from the cursor must follow it at the render rate, not at the
/// window-enumeration rate.
pub fn cursor_position() -> Option<Vec2> {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        (GetCursorPos(&mut p) != 0).then(|| Vec2::new(p.x as f64, p.y as f64))
    }
}
fn cursor_point() -> Vec2 {
    cursor_position().unwrap_or_default()
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn last_error(api: &str) -> String {
    format!("{api} failed ({})", unsafe { GetLastError() })
}

#[cfg(test)]
mod tests {
    use super::{change_visibility, enqueue_pointer_move, wait_millis_ceil, InputEvent};
    use crate::Vec2;
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    #[test]
    fn captured_pointer_move_flood_is_coalesced_without_crossing_event_barriers() {
        let mut events = vec![InputEvent::PointerDown(Vec2::new(1.0, 2.0))];
        for n in 0..100_000 {
            enqueue_pointer_move(&mut events, Vec2::new(n as f64, 2.0));
        }
        assert_eq!(events.len(), 2, "a move flood should occupy one queue slot");
        assert_eq!(
            events[1],
            InputEvent::PointerMove(Vec2::new(99_999.0, 2.0)),
            "the latest cursor point must be retained"
        );

        events.push(InputEvent::PointerUp(Vec2::new(100_000.0, 2.0)));
        enqueue_pointer_move(&mut events, Vec2::new(100_001.0, 2.0));
        assert_eq!(events.len(), 4, "up events must remain ordering barriers");
        assert_eq!(events[2], InputEvent::PointerUp(Vec2::new(100_000.0, 2.0)));
        assert_eq!(
            events[3],
            InputEvent::PointerMove(Vec2::new(100_001.0, 2.0))
        );
    }

    #[test]
    fn capture_loss_is_not_a_release_and_duplicate_end_is_ignored() {
        use super::enqueue_pointer_end;
        let captured = AtomicBool::new(true);
        let events = std::sync::Mutex::new(vec![InputEvent::PointerDown(Vec2::default())]);
        enqueue_pointer_end(&captured, &events, || InputEvent::PointerCancel);
        enqueue_pointer_end(&captured, &events, || {
            panic!("a stale UP must not be sampled")
        });
        assert_eq!(
            events.into_inner().unwrap(),
            [
                InputEvent::PointerDown(Vec2::default()),
                InputEvent::PointerCancel
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn pump_returns_after_budget_with_thread_queue_messages_remaining() {
        use super::*;
        use std::sync::mpsc;
        use std::thread;

        let (thread_id_tx, thread_id_rx) = mpsc::channel();
        let (run_tx, run_rx) = mpsc::channel();
        let worker = thread::spawn(move || unsafe {
            let mut message: MSG = zeroed();
            // Force creation of this test thread's private message queue before
            // the parent thread posts any messages to it.
            PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE);
            thread_id_tx
                .send(windows_sys::Win32::System::Threading::GetCurrentThreadId())
                .unwrap();
            run_rx.recv().unwrap();

            let running = NativeHost::pump();
            let has_remaining = PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE) != 0;
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {}
            (running, has_remaining)
        });

        let thread_id = thread_id_rx.recv().unwrap();
        for _ in 0..512 {
            assert_ne!(
                unsafe { PostThreadMessageW(thread_id, WM_NULL, 0, 0) },
                0,
                "posting a message to the test thread should succeed"
            );
        }
        run_tx.send(()).unwrap();
        let (running, has_remaining) = worker.join().unwrap();
        assert!(running);
        assert!(
            has_remaining,
            "one pump call must leave queued messages for the next frame"
        );
    }

    #[test]
    fn visibility_calls_are_needed_only_when_state_changes() {
        let visible = AtomicBool::new(false);
        assert!(!change_visibility(&visible, false));
        assert!(change_visibility(&visible, true));
        assert!(!change_visibility(&visible, true));
        assert!(change_visibility(&visible, false));
    }

    #[test]
    fn wait_fallback_rounds_positive_submillisecond_remainders_up() {
        assert_eq!(wait_millis_ceil(Duration::from_nanos(1)), 1);
        assert_eq!(wait_millis_ceil(Duration::from_millis(1)), 1);
        assert_eq!(wait_millis_ceil(Duration::from_micros(1_001)), 2);
        assert_eq!(wait_millis_ceil(Duration::MAX), u32::MAX);
    }

    #[test]
    fn context_menu_offers_resume_at_the_top_only_while_paused() {
        use super::*;
        use crate::language::{self, Language};

        unsafe {
            let running = build_menu_tree(MenuState::default()).unwrap();
            assert_eq!(
                GetMenuState(running.raw(), RESUME_COMMAND_ID as u32, MF_BYCOMMAND),
                u32::MAX
            );
            for (language, expected) in [
                (Language::English, "Resume"),
                (Language::Russian, "Продолжить"),
            ] {
                language::set(language);
                let paused = build_menu_tree(MenuState {
                    paused: true,
                    ..MenuState::default()
                })
                .unwrap();
                assert_eq!(GetMenuItemID(paused.raw(), 0), RESUME_COMMAND_ID as u32);
                let state = GetMenuState(paused.raw(), RESUME_COMMAND_ID as u32, MF_BYCOMMAND);
                assert_eq!(state & (MF_DISABLED | MF_GRAYED), 0);
                let mut label = [0u16; 32];
                let len = GetMenuStringW(
                    paused.raw(),
                    RESUME_COMMAND_ID as u32,
                    label.as_mut_ptr(),
                    label.len() as i32,
                    MF_BYCOMMAND,
                );
                assert!(len > 0);
                assert_eq!(String::from_utf16_lossy(&label[..len as usize]), expected);
            }
            language::set(Language::English);
        }
    }

    #[cfg(windows)]
    #[test]
    fn context_menu_builds_claude_actions_and_valid_native_commands() {
        use super::*;

        unsafe fn find_command(menu: HMENU, id: u16) -> Option<HMENU> {
            for index in 0..GetMenuItemCount(menu).max(0) as u32 {
                let item_id = GetMenuItemID(menu, index as i32);
                if item_id == id as u32 {
                    return Some(menu);
                }
                let submenu = GetSubMenu(menu, index as i32);
                if !submenu.is_null() {
                    if let Some(found) = find_command(submenu, id) {
                        return Some(found);
                    }
                }
            }
            None
        }

        unsafe fn command_state(menu: HMENU, id: u16) -> u32 {
            let owner =
                find_command(menu, id).unwrap_or_else(|| panic!("menu command {id} must exist"));
            let state = GetMenuState(owner, id as u32, MF_BYCOMMAND);
            assert_ne!(state, u32::MAX, "native menu command {id} must be valid");
            state
        }

        unsafe {
            let menu = build_menu_tree(MenuState {
                selected_action: 74,
                chase: true,
                target_fps: 120,
                ..MenuState::default()
            })
            .expect("Windows should build the native menu tree");

            for id in [
                1, 2, 3, 4, 5, 20, 30, 31, 49, 70, 71, 72, 73, 45, 74, 75, 76, 90, 91, 92, 93, 94,
                95, 96, 97, 98, 99,
            ] {
                let _ = command_state(menu.raw(), id);
            }
            for id in [
                6, 7, 8, 10, 11, 21, 40, 41, 42, 43, 44, 46, 47, 48, 50, 51, 52, 60, 61, 62, 63,
                80, 81, 82, 83, 84, 85, 86, 87, 180, 188,
            ] {
                assert!(
                    find_command(menu.raw(), id).is_none(),
                    "removed command {id}"
                );
            }
            assert_eq!(
                find_command(menu.raw(), 49),
                Some(menu.raw()),
                "direct settings entry"
            );
            assert_eq!(command_state(menu.raw(), 2) & MF_CHECKED, 0);
            assert_ne!(command_state(menu.raw(), 5) & MF_CHECKED, 0);
            assert_ne!(command_state(menu.raw(), 74) & MF_CHECKED, 0);
            assert_eq!(command_state(menu.raw(), 75) & MF_CHECKED, 0);
            assert_ne!(command_state(menu.raw(), 45) & MF_CHECKED, 0);
            for scene in &crate::activities::CATALOG {
                let command = 100 + scene.id.0 as u16;
                if scene.id.retired_into().is_some() {
                    assert!(
                        find_command(menu.raw(), command).is_none(),
                        "{}",
                        scene.slug
                    );
                } else {
                    assert_eq!(command_state(menu.raw(), command) & MF_CHECKED, 0);
                }
            }
            let selected_scene = build_menu_tree(MenuState {
                selected_action: 121,
                social_enabled: false,
                auto_activities: false,
                ..MenuState::default()
            })
            .unwrap();
            assert_ne!(command_state(selected_scene.raw(), 121) & MF_CHECKED, 0);
            assert_eq!(command_state(selected_scene.raw(), 45) & MF_CHECKED, 0);
        }
    }
}

#[cfg(test)]
mod taskbar_floor_tests {
    use super::*;
    #[test]
    fn visible_bottom_taskbar_clips_only_its_monitor_and_ignores_hidden_sliver() {
        let monitor = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 1078.0, 1920.0, 48.0)),
            monitor
        );
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 1032.0, 1920.0, 48.0)).bottom(),
            1032.0
        );
        let other = Rect::new(-1920.0, 0.0, 1920.0, 1080.0);
        assert_eq!(
            clip_bottom_taskbar(other, other, Rect::new(0.0, 1032.0, 1920.0, 48.0)),
            other
        );
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 0.0, 48.0, 1080.0)),
            monitor
        );
    }
}
