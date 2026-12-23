//! Capture the app's own Settings window, with sample data, for the README.
//! Run from the repository root (Windows only):
//! cargo run --release --manifest-path rust/Cargo.toml --example settings_screenshot -- docs/images
//!
//! `PrintWindow` asks this one window to draw itself into a bitmap, so nothing
//! else on the desktop can appear. The window opens for a few seconds. No
//! settings file is read or written. Fonts, theme and scaling come from the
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
        FindWindowExW, GetWindowThreadProcessId, SendMessageW, WM_COMMAND,
    };

    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "docs/images".into());
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    initialize()?;
    language::set(Language::English);

    let mut panel = PreferencesWindow::new()?;
    panel.show(PreferencesState {
        pet_ids: vec![1, 2, 3, 4],
        pet_names: ["Ginger", "Mint", "Sky", "Plum"].map(String::from).into(),
        body_color: palette::distinct_color(0),
        ..PreferencesState::default()
    });

    // Find the window by title, but only accept one from this process.
    let title: Vec<u16> = "Claude Mascot · Settings\0".encode_utf16().collect();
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

    // Stable page IDs from `PAGES` in preferences/mod.rs.
    // Gallery tiles animate, so wait until the first scenes are mid-action.
    for (page, name, wait) in [(0, "appearance", 600), (5, "gallery", 2200)] {
        // SAFETY: `hwnd` is our live window; this is its own navigation command.
        unsafe { SendMessageW(hwnd, WM_COMMAND, 3000 + page, 0) };
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(wait) {
            NativeHost::pump();
            panel.poll();
            std::thread::sleep(Duration::from_millis(8));
        }
        let path = dir.join(format!("settings-{name}.png"));
        // SAFETY: `hwnd` stays alive while `panel` is in scope.
        unsafe { capture::window(hwnd)? }.save_png(&path)?;
        println!("{}", path.display());
    }
    Ok(())
}

#[cfg(windows)]
mod capture {
    use claude_mascot::render::Canvas;
    use windows_sys::Win32::{
        Foundation::{HWND, RECT},
        Graphics::{
            Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS},
            Gdi::*,
        },
        UI::WindowsAndMessaging::GetWindowRect,
    };
    #[link(name = "user32")]
    extern "system" {
        fn PrintWindow(hwnd: HWND, dc: HDC, flags: u32) -> i32;
    }
    const PW_RENDERFULLCONTENT: u32 = 2;

    /// # Safety
    /// `hwnd` must be a live window of the calling thread.
    pub unsafe fn window(hwnd: HWND) -> Result<Canvas, String> {
        let mut outer: RECT = std::mem::zeroed();
        let mut visible: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut outer) == 0 {
            return Err("GetWindowRect failed".into());
        }
        // The outer rectangle includes invisible resize borders; crop to what is drawn.
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut visible as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        ) != 0
        {
            visible = outer;
        }
        let (w, h) = (outer.right - outer.left, outer.bottom - outer.top);
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let previous = SelectObject(dc, bitmap);
        let printed = PrintWindow(hwnd, dc, PW_RENDERFULLCONTENT);
        SelectObject(dc, previous);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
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
        ReleaseDC(std::ptr::null_mut(), screen);
        if printed == 0 || rows != h {
            return Err("PrintWindow failed".into());
        }
        let left = (visible.left - outer.left) as usize;
        let top = (visible.top - outer.top) as usize;
        let mut canvas = Canvas::new(
            (visible.right - visible.left) as usize,
            (visible.bottom - visible.top) as usize,
        );
        let width = canvas.width;
        for y in 0..canvas.height {
            for x in 0..width {
                canvas.pixels[y * width + x] =
                    0xFF00_0000 | pixels[(y + top) * w as usize + x + left];
            }
        }
        Ok(canvas)
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The Settings window exists only on Windows.");
}
