//! Capture the app's own context menus, with sample data, for the README.
//! Run from the repository root (Windows only):
//! cargo run --release --manifest-path rust/Cargo.toml --example menu_screenshot -- docs/images [ru]
//!
//! The menus open on a desktop of their own that is never shown, so they take
//! no key and no click from the user, and nothing else can get into the picture.
#[cfg(windows)]
fn main() -> Result<(), String> {
    use claude_mascot::{
        language::{self, Language},
        menu::MenuState,
        platform::{initialize, NativeHost},
        tray::TrayHost,
    };
    use std::{path::PathBuf, sync::mpsc, thread, time::Duration};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_RIGHT};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "docs/images".into()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let russian = args.next().is_some_and(|a| a == "ru");
    capture::use_private_desktop()?;
    initialize()?;
    let words = |en, ru| if russian { ru } else { en };
    if russian {
        language::set(Language::Russian);
    }
    let state = MenuState {
        name: words("Ginger", "Рыжик").into(),
        satisfaction: 80,
        pets: 4,
        ..MenuState::default()
    };
    let instance = format!("Mascot menu screenshot {}", std::process::id());
    let host = NativeHost::new(&instance, 16, 16)?;
    host.set_menu_state(state.clone());
    let tray = TrayHost::new(&instance, "")?;
    tray.set_menu_state(state.clone());
    let tray_window = {
        let name: Vec<u16> = instance.encode_utf16().chain(Some(0)).collect();
        let class: Vec<u16> = "claude-mascot-tray\0".encode_utf16().collect();
        // SAFETY: both strings outlive the call.
        unsafe { FindWindowW(class.as_ptr(), name.as_ptr()) }
    };
    let tray_click = (WM_APP + 23, WM_RBUTTONUP as isize);
    // The keys lead to "Do not disturb" and into it, or to "What to do".
    let shots = [
        ("menu-pet", host.hwnd(), (WM_CONTEXTMENU, 0), 6),
        ("menu-actions", host.hwnd(), (WM_CONTEXTMENU, 0), 4),
        ("menu-tray", tray_window, tray_click, 2),
        ("menu-tray-resting", tray_window, tray_click, 3),
    ];
    for (name, owner, (message, lparam), steps) in shots {
        if name == "menu-tray-resting" {
            tray.set_menu_state(MenuState {
                resting: Some(words("until 14:30", "до 14:30").into()),
                ..state.clone()
            });
        }
        let (send, receive) = mpsc::channel();
        let address = owner as usize;
        let watcher = thread::spawn(move || {
            let owner = address as HWND;
            let pause = || thread::sleep(Duration::from_millis(250));
            capture::join_private_desktop();
            for _ in 0..20 {
                pause();
                if capture::menus().is_ok() {
                    break;
                }
            }
            let keys = std::iter::repeat_n(VK_DOWN, steps).chain([VK_RIGHT]);
            for key in keys {
                // SAFETY: messages to a window of this process.
                unsafe { PostMessageW(owner, WM_KEYDOWN, usize::from(key), 0) };
                thread::sleep(Duration::from_millis(40));
            }
            pause();
            let picture = capture::menus();
            // SAFETY: as above; it closes the menu.
            unsafe { PostMessageW(owner, WM_CANCELMODE, 0, 0) };
            let _ = send.send(picture);
        });
        // SAFETY: the window is ours. The call returns when the menu is closed.
        unsafe { SendMessageW(owner, message, 0, lparam) };
        watcher.join().map_err(|_| "the watcher failed")?;
        let path = dir.join(format!("{name}.png"));
        receive
            .recv()
            .map_err(|e| e.to_string())??
            .save_png(&path)?;
        println!("{}", path.display());
    }
    Ok(())
}

#[cfg(windows)]
mod capture {
    use claude_mascot::render::Canvas;
    use std::ptr::{null, null_mut};
    use std::sync::OnceLock;
    use windows_sys::Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::{FindWindowExW, GetWindowRect, IsWindowVisible},
    };
    #[link(name = "user32")]
    extern "system" {
        fn PrintWindow(hwnd: HWND, dc: HDC, flags: u32) -> i32;
        fn CreateDesktopW(
            name: *const u16,
            device: *const u16,
            mode: *const u8,
            flags: u32,
            access: u32,
            security: *const u8,
        ) -> isize;
        fn SetThreadDesktop(desktop: isize) -> i32;
    }
    static DESKTOP: OnceLock<isize> = OnceLock::new();

    pub fn use_private_desktop() -> Result<(), String> {
        const GENERIC_ALL: u32 = 0x1000_0000;
        let name: Vec<u16> = format!("MascotScreenshots{}\0", std::process::id())
            .encode_utf16()
            .collect();
        // SAFETY: the name outlives the call; Windows frees the desktop with the process.
        let desktop =
            unsafe { CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, null()) };
        if desktop == 0 {
            return Err("CreateDesktopW failed".into());
        }
        DESKTOP.get_or_init(|| desktop);
        join_private_desktop();
        Ok(())
    }

    pub fn join_private_desktop() {
        if let Some(&desktop) = DESKTOP.get() {
            // SAFETY: the thread has no windows yet and the desktop lives on.
            unsafe { SetThreadDesktop(desktop) };
        }
    }

    /// Every open menu of this desktop, side by side as they stand.
    pub fn menus() -> Result<Canvas, String> {
        let class: Vec<u16> = "#32768\0".encode_utf16().collect();
        let mut windows: Vec<(HWND, RECT)> = Vec::new();
        // SAFETY: plain lookups with live arguments.
        unsafe {
            let mut hwnd = null_mut();
            loop {
                hwnd = FindWindowExW(null_mut(), hwnd, class.as_ptr(), null());
                if hwnd.is_null() {
                    break;
                }
                let mut rect: RECT = std::mem::zeroed();
                if IsWindowVisible(hwnd) != 0 && GetWindowRect(hwnd, &mut rect) != 0 {
                    windows.push((hwnd, rect));
                }
            }
        }
        if windows.is_empty() {
            return Err("no menu is open".into());
        }
        let edge = |f: fn(&RECT) -> i32| windows.iter().map(move |(_, r)| f(r));
        let left = edge(|r| r.left).min().unwrap();
        let top = edge(|r| r.top).min().unwrap();
        let right = edge(|r| r.right).max().unwrap();
        let bottom = edge(|r| r.bottom).max().unwrap();
        let mut canvas = Canvas::new((right - left) as usize, (bottom - top) as usize);
        for (hwnd, rect) in windows.iter().rev() {
            // SAFETY: the window belongs to this process and is open.
            let (width, pixels) = unsafe { print(*hwnd, rect) }?;
            for (i, pixel) in pixels.iter().enumerate() {
                let x = i % width + (rect.left - left) as usize;
                let y = i / width + (rect.top - top) as usize;
                let at = y * canvas.width + x;
                canvas.pixels[at] = 0xFF00_0000 | pixel;
            }
        }
        Ok(canvas)
    }

    unsafe fn print(hwnd: HWND, rect: &RECT) -> Result<(usize, Vec<u32>), String> {
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let previous = SelectObject(dc, bitmap);
        let printed = PrintWindow(hwnd, dc, 0);
        SelectObject(dc, previous);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut pixels = vec![0u32; (w * h) as usize];
        let rows = GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            pixels.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        );
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        if printed == 0 || rows != h {
            return Err("PrintWindow failed".into());
        }
        Ok((w as usize, pixels))
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The menus exist only on Windows.");
}
