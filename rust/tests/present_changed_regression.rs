//! Windows gets only the changed part of a pet, and shows the whole of it.
#![cfg(windows)]
use claude_mascot::{
    platform::{initialize, NativeHost},
    render::Area,
};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::GetWindowRect,
};

#[path = "../examples/support/capture.rs"]
mod capture;

#[link(name = "user32")]
extern "system" {
    fn PrintWindow(hwnd: HWND, dc: HDC, flags: u32) -> i32;
}
const SIZE: usize = 40;

/// The colors of the window, without its transparency.
fn seen(host: &NativeHost) -> Vec<u32> {
    const FULL_CONTENT: u32 = 2;
    let (_, _, width, height) = place(host);
    let mut pixels = vec![0u32; (width * height) as usize];
    // SAFETY: the window lives, and the buffer is as large as the bitmap.
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        let previous = SelectObject(dc, bitmap);
        assert_ne!(PrintWindow(host.hwnd(), dc, FULL_CONTENT), 0);
        SelectObject(dc, previous);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let to = pixels.as_mut_ptr().cast();
        let rows = GetDIBits(dc, bitmap, 0, height as u32, to, &mut info, DIB_RGB_COLORS);
        assert_eq!(rows, height);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
    }
    pixels.iter().map(|pixel| pixel & 0xFF_FFFF).collect()
}

fn on_private_desktop() {
    static MADE: std::sync::Once = std::sync::Once::new();
    MADE.call_once(|| capture::use_private_desktop().unwrap());
    capture::join_private_desktop();
    initialize().unwrap();
}

fn place(host: &NativeHost) -> (i32, i32, i32, i32) {
    // SAFETY: a plain structure of numbers.
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    // SAFETY: the window lives.
    assert_ne!(unsafe { GetWindowRect(host.hwnd(), &mut rect) }, 0);
    let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
    (rect.left, rect.top, width, height)
}

#[test]
fn a_changed_part_and_a_move_leave_the_rest_as_it_is() {
    on_private_desktop();
    let size = SIZE as i32;
    let mut host = NativeHost::new("Mascot repaint test", size, size).unwrap();
    let mut picture: Vec<u32> = (0..SIZE * SIZE)
        .map(|i| 0xFF00_0000 | (i as u32 * 977))
        .collect();
    let colors = |picture: &[u32]| -> Vec<u32> { picture.iter().map(|p| p & 0xFF_FFFF).collect() };

    // The first time everything is new, whatever the caller says.
    assert!(host.present_changed(&picture, None, 30, 40).unwrap());
    host.set_visible(true);
    assert_eq!(place(&host), (30, 40, size, size));
    assert!(seen(&host) == colors(&picture));

    assert!(!host.present_changed(&picture, None, 30, 40).unwrap());

    assert!(host.present_changed(&picture, None, 55, 41).unwrap());
    assert_eq!(place(&host), (55, 41, size, size));
    assert!(seen(&host) == colors(&picture), "after a move");

    let part = Area {
        left: 7,
        top: 11,
        right: 19,
        bottom: 23,
    };
    for y in part.top..part.bottom {
        picture[y * SIZE + part.left..y * SIZE + part.right].fill(0xFF12_3456);
    }
    assert!(host.present_changed(&picture, Some(part), 56, 41).unwrap());
    assert_eq!(place(&host), (56, 41, size, size));
    assert!(seen(&host) == colors(&picture), "after a change");

    // Something else has moved the window: it comes back.
    host.set_visible(false);
    host.set_visible(true);
    // SAFETY: only the position of our own window.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        SetWindowPos(host.hwnd(), null_mut(), 5, 5, 0, 0, flags);
    }
    assert!(host.present_changed(&picture, None, 56, 41).unwrap());
    assert_eq!(place(&host), (56, 41, size, size));
    assert!(seen(&host) == colors(&picture), "after it was moved away");
}

/// A pet that walks and jumps is seen at each step where it belongs, although
/// its window stays where it is most of the time.
#[test]
fn a_pet_walks_inside_its_window() {
    on_private_desktop();
    let size = SIZE as i32;
    let host = NativeHost::new("Mascot walk test", size, size).unwrap();
    let mut host = host.with_room().unwrap();
    host.set_visible(true);
    let mut luck = 7u64;
    let mut dice = |sides: u64| {
        luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((luck >> 33) % sides) as i32
    };
    let (mut x, mut y) = (300, 200);
    let mut picture = vec![0u32; SIZE * SIZE];
    let (mut window, mut moves) = (None, 0);
    for step in 0..400 {
        // Mostly a pixel to the right; now and then far away, or not at all.
        match dice(40) {
            0 => (x, y) = (dice(900) - 100, dice(600) - 100),
            1..=5 => {}
            6..=9 => y += dice(5) - 2,
            _ => x += 1,
        }
        let mut changed = None;
        if dice(3) == 0 {
            let old = picture.clone();
            picture.fill(0);
            let (left, top) = (dice(20) as usize, dice(20) as usize);
            let color = 0xFF00_0000 | dice(0xFF_FFFF) as u32;
            for row in top..top + 12 {
                picture[row * SIZE + left..row * SIZE + left + 15].fill(color);
            }
            let differs = |i: &usize| old[*i] != picture[*i];
            let all: Vec<usize> = (0..SIZE * SIZE).filter(differs).collect();
            let columns = all.iter().map(|i| i % SIZE);
            changed = all.first().map(|first| Area {
                left: columns.clone().min().unwrap(),
                top: first / SIZE,
                right: columns.max().unwrap() + 1,
                bottom: all.last().unwrap() / SIZE + 1,
            });
        }
        host.present_changed(&picture, changed, x, y).unwrap();
        let (left, top, width, height) = place(&host);
        assert_eq!((width, height), (size + 128, size + 128));
        moves += usize::from(window.replace((left, top)) != Some((left, top)));
        let mut expected = vec![0u32; (width * height) as usize];
        for (i, &pixel) in picture.iter().enumerate() {
            let (column, row) = ((i % SIZE) as i32 + x - left, (i / SIZE) as i32 + y - top);
            assert!((0..width).contains(&column) && (0..height).contains(&row));
            expected[(row * width + column) as usize] = pixel & 0xFF_FFFF;
        }
        assert!(seen(&host) == expected, "step {step}");
    }
    // Another size and back while it is hidden, as from the settings.
    host.set_visible(false);
    host.set_size(size * 2, size * 2).unwrap();
    host.set_size(size, size).unwrap();
    host.set_visible(true);
    host.present_changed(&picture, None, x, y).unwrap();
    let (left, top, width, _) = place(&host);
    let seen = seen(&host);
    for (i, &pixel) in picture.iter().enumerate() {
        let (column, row) = ((i % SIZE) as i32 + x - left, (i / SIZE) as i32 + y - top);
        let there = seen[(row * width + column) as usize];
        assert_eq!(there, pixel & 0xFF_FFFF, "after another size");
    }
    println!("the window moved {moves} times in 400 steps");
    assert!(moves < 250, "the window moved {moves} times");
}
