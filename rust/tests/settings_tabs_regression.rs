//! A click on a section of the settings shows it whole: nothing of the old one
//! below, and no control in the look Windows would give it.
//!
//! The window opens on a desktop that nobody sees. While its thread changes the
//! page, another one keeps taking pictures of what is on the screen.
#![cfg(windows)]
use claude_mascot::{
    platform::{initialize, NativeHost},
    preferences::{PreferencesState, PreferencesWindow},
    render::Canvas,
};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, UI::HiDpi::GetDpiForWindow, UI::WindowsAndMessaging::*,
};

#[path = "../examples/support/capture.rs"]
mod capture;

struct Frame {
    after: Duration,
    pixels: Vec<u32>,
}

/// What the screen shows of the window at this moment, its children included.
struct Camera {
    hwnd: HWND,
    size: (i32, i32),
    left: usize,
    dc: HDC,
    bitmap: HBITMAP,
    pixels: *mut u32,
}
impl Camera {
    unsafe fn new(hwnd: HWND) -> Self {
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut client);
        let (w, h) = (client.right, client.bottom);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut pixels = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        SelectObject(dc, bitmap);
        Self {
            hwnd,
            size: (w, h),
            left: 206 * GetDpiForWindow(hwnd) as usize / 96,
            dc,
            bitmap,
            pixels: pixels.cast(),
        }
    }
    unsafe fn take(&self) -> Vec<u32> {
        let (w, h) = self.size;
        // Of the cache: it does not leave the children out.
        let screen = GetDCEx(self.hwnd, null_mut(), DCX_CACHE);
        BitBlt(self.dc, 0, 0, w, h, screen, 0, 0, SRCCOPY);
        ReleaseDC(self.hwnd, screen);
        GdiFlush();
        // The page alone, right of the bar with the sections.
        std::slice::from_raw_parts(self.pixels, (w * h) as usize)
            .chunks(w as usize)
            .flat_map(|row| &row[self.left..])
            .copied()
            .collect()
    }
}
impl Drop for Camera {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}

/// How much of the color of its thumb the size slider shows.
unsafe fn accent_on_slider(hwnd: HWND) -> usize {
    let class = |name: &str| name.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let page = class("ClaudeMascotPrefsPage");
    let page = FindWindowExW(hwnd, null_mut(), page.as_ptr(), null());
    let slider = class("msctls_trackbar32");
    let slider = FindWindowExW(page, null_mut(), slider.as_ptr(), null());
    assert!(!slider.is_null());
    let mut camera = Camera::new(slider);
    camera.left = 0;
    let picture = camera.take();
    picture
        .iter()
        .filter(|&p| p & 0xFF_FFFF == 0xD9_7757)
        .count()
}

fn different(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

/// Where the gallery is on the pictures of the camera, if the page has one.
unsafe fn gallery(camera: &Camera) -> Option<RECT> {
    let class = |name: &str| name.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let page = class("ClaudeMascotPrefsPage");
    let page = FindWindowExW(camera.hwnd, null_mut(), page.as_ptr(), null());
    let name = class("ClaudeAnimationGallery");
    let gallery = FindWindowExW(page, null_mut(), name.as_ptr(), null());
    if gallery.is_null() {
        return None;
    }
    let mut place: RECT = std::mem::zeroed();
    GetWindowRect(gallery, &mut place);
    MapWindowPoints(null_mut(), camera.hwnd, (&raw mut place).cast(), 2);
    place.left -= camera.left as i32;
    place.right -= camera.left as i32;
    Some(place)
}

/// How far a picture is from `page`, when `other` is the page before or after.
/// The pets in the gallery move from picture to picture, so there only pieces
/// of the other page count.
fn apart(
    picture: &[u32],
    page: &[u32],
    other: &[u32],
    width: usize,
    gallery: Option<RECT>,
) -> usize {
    (0..picture.len())
        .filter(|&i| picture[i] != page[i])
        .filter(|&i| {
            let (x, y) = ((i % width) as i32, (i / width) as i32);
            let moves = gallery
                .is_some_and(|g| (g.left..g.right).contains(&x) && (g.top..g.bottom).contains(&y));
            !moves || picture[i] == other[i]
        })
        .count()
}

#[test]
fn a_section_appears_whole() {
    capture::use_private_desktop().unwrap();
    initialize().unwrap();
    let mut panel = PreferencesWindow::new().unwrap();
    let state = PreferencesState {
        pet_ids: vec![1, 2, 3, 4],
        pet_names: ["A", "B", "C", "D"].map(String::from).into(),
        pet_colors: vec![0xD97757, 0x63B69A, 0x609BD5, 0xD2AC4A],
        ..PreferencesState::default()
    };
    panel.show(state.clone());
    let title: Vec<u16> = "Claude Mascot · Settings\0".encode_utf16().collect();
    let hwnd = unsafe { FindWindowExW(null_mut(), null_mut(), null(), title.as_ptr()) };
    assert!(!hwnd.is_null());
    let settle = |panel: &mut PreferencesWindow, ms: u64| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {
            NativeHost::pump();
            panel.poll();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    settle(&mut panel, 500);
    let folder = std::env::var_os("MASCOT_TAB_FRAMES").map(std::path::PathBuf::from);
    let mut worst = Vec::new();
    for page in [4, 0, 1, 2, 3, 4] {
        let camera = unsafe { Camera::new(hwnd) };
        let before = unsafe { camera.take() };
        let gallery_before = unsafe { gallery(&camera) };
        let (ready, done) = (AtomicBool::new(false), AtomicBool::new(false));
        let window = hwnd as isize;
        let (frames, took) = std::thread::scope(|scope| {
            let film = scope.spawn(|| {
                capture::join_private_desktop();
                let camera = unsafe { Camera::new(window as HWND) };
                let start = Instant::now();
                let mut frames: Vec<Frame> = Vec::new();
                ready.store(true, Ordering::Release);
                while !done.load(Ordering::Acquire) {
                    let pixels = unsafe { camera.take() };
                    if frames.last().is_none_or(|f| f.pixels != pixels) {
                        frames.push(Frame {
                            after: start.elapsed(),
                            pixels,
                        });
                    }
                }
                frames
            });
            while !ready.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            let start = Instant::now();
            unsafe { SendMessageW(GetDlgItem(hwnd, 3000 + page), BM_CLICK, 0, 0) };
            NativeHost::pump();
            let took = start.elapsed();
            settle(&mut panel, 400);
            done.store(true, Ordering::Release);
            (film.join().unwrap(), took)
        });
        let after = unsafe { camera.take() };
        let whole = different(&before, &after);
        let moving = unsafe { gallery(&camera) }.or(gallery_before);
        let width = camera.size.0 as usize - camera.left;
        let mixed: Vec<_> = frames
            .iter()
            .filter(|f| {
                let old = apart(&f.pixels, &before, &after, width, moving);
                let new = apart(&f.pixels, &after, &before, width, moving);
                old.min(new) > whole / 20
            })
            .collect();
        println!(
            "page {page}: {whole} px change, the click took {took:?}, {} pictures, {} of them mixed, {:?}",
            frames.len(),
            mixed.len(),
            mixed.iter().map(|f| f.after.as_millis()).collect::<Vec<_>>()
        );
        assert!(whole > 1000, "nothing to be seen on this desktop");
        assert!(page != 1 || moving.is_some(), "no gallery found");
        if let Some(folder) = &folder {
            std::fs::create_dir_all(folder).unwrap();
            for (i, frame) in mixed.iter().enumerate().take(3) {
                let mut canvas =
                    Canvas::new(camera.size.0 as usize - camera.left, camera.size.1 as usize);
                for (to, from) in canvas.pixels.iter_mut().zip(&frame.pixels) {
                    *to = 0xFF00_0000 | from;
                }
                canvas
                    .save_png(&folder.join(format!("page{page}-{i}.png")))
                    .unwrap();
            }
        }
        worst.push(mixed.len());
    }
    assert!(worst.iter().all(|&n| n == 0), "mixed pictures: {worst:?}");

    // The slider paints itself the moment it is moved from outside.
    unsafe { SendMessageW(GetDlgItem(hwnd, 3000), BM_CLICK, 0, 0) };
    settle(&mut panel, 200);
    for scale in [2.0, 1.0] {
        panel.sync(PreferencesState {
            scale,
            ..state.clone()
        });
        settle(&mut panel, 200);
        let thumb = unsafe { accent_on_slider(hwnd) };
        assert!(thumb > 50, "no thumb at {scale}: {thumb} px");
    }
}
