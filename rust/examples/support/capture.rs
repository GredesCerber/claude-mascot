//! Pictures of our own windows, taken on a desktop that nobody sees.
#![allow(dead_code)] // each example uses its part

use claude_mascot::render::Canvas;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{FindWindowExW, GetClientRect, GetWindowRect, IsWindowVisible},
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
    let desktop = unsafe { CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, null()) };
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

/// What a window shows inside its frame. The frame on a desktop that nobody
/// sees is not the one the user has.
///
/// # Safety
/// `hwnd` must be a live window of this process.
pub unsafe fn client(hwnd: HWND) -> Result<Canvas, String> {
    let mut outer: RECT = std::mem::zeroed();
    let mut inner: RECT = std::mem::zeroed();
    let mut corner = POINT { x: 0, y: 0 };
    if GetWindowRect(hwnd, &mut outer) == 0
        || GetClientRect(hwnd, &mut inner) == 0
        || ClientToScreen(hwnd, &mut corner) == 0
    {
        return Err("the window is gone".into());
    }
    let (width, pixels) = print(hwnd, &outer)?;
    let left = (corner.x - outer.left) as usize;
    let top = (corner.y - outer.top) as usize;
    let mut canvas = Canvas::new(inner.right as usize, inner.bottom as usize);
    for (y, row) in canvas.pixels.chunks_mut(canvas.width).enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = 0xFF00_0000 | pixels[(y + top) * width + x + left];
        }
    }
    Ok(canvas)
}
