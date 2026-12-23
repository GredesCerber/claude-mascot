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
#[path = "support/capture.rs"]
mod capture;

#[cfg(not(windows))]
fn main() {
    eprintln!("The menus exist only on Windows.");
}
