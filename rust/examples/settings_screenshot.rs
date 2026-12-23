//! Capture the app's own Settings window, with sample data, for the README.
//! Run from the repository root (Windows only):
//! cargo run --release --manifest-path rust/Cargo.toml --example settings_screenshot -- docs/images [ru]
//!
//! The window opens on a desktop of its own that is never shown, and
//! `PrintWindow` asks only this window to draw itself. No settings file is read or written. Fonts, theme and scaling come from the
//! machine, so unlike the renderer exports the result is not byte-for-byte
//! reproducible.
#[cfg(windows)]
fn main() -> Result<(), String> {
    use claude_mascot::{
        language::{self, Language},
        palette,
        platform::{initialize, NativeHost},
        preferences::{PreferencesState, PreferencesWindow},
    };
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetDlgItem, GetWindowThreadProcessId, SendMessageW, BM_CLICK,
    };

    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "docs/images".into());
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    capture::use_private_desktop()?;
    initialize()?;
    let russian = std::env::args().nth(2).is_some_and(|a| a == "ru");
    language::set(if russian {
        Language::Russian
    } else {
        Language::English
    });

    let mut panel = PreferencesWindow::new()?;
    panel.show(PreferencesState {
        pet_ids: vec![1, 2, 3, 4],
        pet_names: if russian {
            ["Рыжик", "Мята", "Небо", "Слива"]
        } else {
            ["Ginger", "Mint", "Sky", "Plum"]
        }
        .map(String::from)
        .into(),
        pet_colors: [0, 3, 4, 5].map(palette::distinct_color).into(),
        ..PreferencesState::default()
    });

    // Find the window by title, but only accept one from this process.
    let title: Vec<u16> = if russian {
        "Claude Mascot · Настройки\0"
    } else {
        "Claude Mascot · Settings\0"
    }
    .encode_utf16()
    .collect();
    let mut hwnd = std::ptr::null_mut();
    loop {
        // SAFETY: plain window lookup with a NUL-terminated title.
        unsafe {
            hwnd = FindWindowExW(std::ptr::null_mut(), hwnd, std::ptr::null(), title.as_ptr());
            if hwnd.is_null() {
                return Err("the Settings window did not open".into());
            }
            let mut owner = 0;
            GetWindowThreadProcessId(hwnd, &mut owner);
            if owner == std::process::id() {
                break;
            }
        }
    }

    // The sections in their order; `ID_NAV_BASE` in preferences/mod.rs. The
    // gallery moves, so wait until the first scenes are mid-action.
    let pages = [
        ("pets", 600),
        ("activities", 2200),
        ("character", 400),
        ("desktop", 400),
        ("program", 400),
    ];
    for (page, (name, wait)) in (0..).zip(pages) {
        // SAFETY: `hwnd` is our live window and the control belongs to it.
        unsafe { SendMessageW(GetDlgItem(hwnd, 3000 + page), BM_CLICK, 0, 0) };
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(wait) {
            NativeHost::pump();
            panel.poll();
            std::thread::sleep(Duration::from_millis(8));
        }
        let path = dir.join(format!("settings-{name}.png"));
        // SAFETY: `hwnd` stays alive while `panel` is in scope.
        unsafe { capture::client(hwnd)? }.save_png(&path)?;
        println!("{}", path.display());
    }
    Ok(())
}

#[cfg(windows)]
#[path = "support/capture.rs"]
mod capture;

#[cfg(not(windows))]
fn main() {
    eprintln!("The Settings window exists only on Windows.");
}
