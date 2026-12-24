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
    seen_in(host.hwnd())
}

fn seen_in(window: HWND) -> Vec<u32> {
    const FULL_CONTENT: u32 = 2;
    let (_, _, width, height) = place_of(window);
    let mut pixels = vec![0u32; (width * height) as usize];
    // SAFETY: the window lives, and the buffer is as large as the bitmap.
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        let previous = SelectObject(dc, bitmap);
        assert_ne!(PrintWindow(window, dc, FULL_CONTENT), 0);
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
    place_of(host.hwnd())
}

fn place_of(window: HWND) -> (i32, i32, i32, i32) {
    // SAFETY: a plain structure of numbers.
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    // SAFETY: the window lives.
    assert_ne!(unsafe { GetWindowRect(window, &mut rect) }, 0);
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

/// What a window shows, each point with its place on the screen.
fn points(window: HWND) -> Vec<(i32, i32, u32)> {
    let (left, top, width, _) = place_of(window);
    let at = |i: usize| (left + i as i32 % width, top + i as i32 / width);
    let all = seen_in(window).into_iter().enumerate();
    all.filter(|(_, color)| *color != 0)
        .map(|(i, color)| (at(i).0, at(i).1, color))
        .collect()
}

/// The pet is where it belongs: whole, in one window or in both, and nowhere
/// else. Tells how many windows show it.
fn assert_shown(host: &NativeHost, picture: &[u32], (x, y): (i32, i32), what: &str) -> usize {
    let expected: Vec<_> = picture
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel & 0xFF_FFFF != 0)
        .map(|(i, pixel)| {
            let (column, row) = ((i % SIZE) as i32, (i / SIZE) as i32);
            (x + column, y + row, pixel & 0xFF_FFFF)
        })
        .collect();
    let windows = [Some(host.hwnd()), host.second_hwnd()];
    let shown: Vec<_> = windows
        .into_iter()
        .flatten()
        .map(points)
        .filter(|points| !points.is_empty())
        .collect();
    assert!(!shown.is_empty(), "{what}: gone");
    for points in &shown {
        assert!(*points == expected, "{what}: something else, or elsewhere");
    }
    shown.len()
}

fn face(seed: u32) -> Vec<u32> {
    let mut picture = vec![0u32; SIZE * SIZE];
    for row in 8..30 {
        for column in 6..34 {
            let color = seed.wrapping_mul(7919) ^ (row * 1031 + column * 77) as u32;
            picture[row * SIZE + column] = 0xFF00_0001 | (color & 0xFF_FFFF);
        }
    }
    picture
}

/// A pet that jumps about has only one window, and is where it belongs.
#[test]
fn a_pet_that_jumps_about_is_seen_where_it_is() {
    on_private_desktop();
    let size = SIZE as i32;
    let host = NativeHost::new("Mascot jump test", size, size).unwrap();
    let mut host = host.with_room().unwrap();
    host.set_visible(true);
    let mut luck = 7u64;
    let mut dice = |sides: u64| {
        luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((luck >> 33) % sides) as i32
    };
    let everything = Area {
        left: 0,
        top: 0,
        right: SIZE,
        bottom: SIZE,
    };
    let mut picture = face(0);
    for step in 0..120 {
        let at = (dice(900) - 100, dice(600) - 100);
        let changed = (dice(3) == 0).then_some(everything);
        if changed.is_some() {
            picture = face(step);
        }
        host.present_changed(&picture, changed, at.0, at.1).unwrap();
        assert_shown(&host, &picture, at, &format!("jump {step}"));
    }
}

/// A pet walks a long way and back. Its windows take turns: it is always where
/// it belongs, and hardly ever does a window have to move.
#[test]
fn a_pet_that_walks_has_two_windows_that_take_turns() {
    on_private_desktop();
    let size = SIZE as i32;
    let host = NativeHost::new("Mascot walk test", size, size).unwrap();
    let mut host = host.with_room().unwrap();
    host.set_visible(true);
    let picture = face(3);
    let start = std::time::Instant::now();
    let (mut places, mut moves, mut both, mut second) = ([None; 2], 0, 0, 0);
    let (speed, long) = (160.0, 5.0);
    loop {
        let time = start.elapsed().as_secs_f64();
        if time > long {
            break;
        }
        // Right, and from the middle on back to the left.
        let way = speed * time.min(long - time);
        let at = (100 + way as i32, 200 + (way / 40.0) as i32);
        host.present_changed(&picture, None, at.0, at.1).unwrap();
        let shown = assert_shown(&host, &picture, at, &format!("after {time:.2} s"));
        both += usize::from(shown == 2);
        second += usize::from(points(host.hwnd()).is_empty());
        for (window, last) in [Some(host.hwnd()), host.second_hwnd()]
            .into_iter()
            .zip(&mut places)
        {
            let place = window.map(place_of);
            moves += usize::from(place != *last);
            *last = place;
        }
    }
    println!("{moves} moves, {both} times in both, {second} times in the second only");
    assert!(both > 0 && second > 0, "the windows never took turns");
    assert!(moves < 40, "{moves} moves for {:.0} px", speed * long);
}

/// A pet that goes to and fro never lets a window go that has just been emptied:
/// that would be a move and another picture at once.
#[test]
fn a_window_rests_before_it_goes_again() {
    on_private_desktop();
    let size = SIZE as i32;
    let host = NativeHost::new("Mascot to and fro test", size, size).unwrap();
    let mut host = host.with_room().unwrap();
    host.set_visible(true);
    let picture = face(9);
    let start = std::time::Instant::now();
    // For both windows: where it is, whether it shows the pet, since when.
    let mut last = [None; 2];
    let mut moves = 0;
    let mut stood = 300;
    while start.elapsed().as_secs_f64() < 8.0 {
        let time = start.elapsed().as_secs_f64();
        let way = (time * 180.0) % 260.0;
        let x = 300 + way.min(260.0 - way) as i32 + (time * 25.0) as i32;
        host.present_changed(&picture, None, x, 200).unwrap();
        let windows = [Some(host.hwnd()), host.second_hwnd()];
        for (window, last) in windows.into_iter().zip(&mut last) {
            let Some(window) = window else {
                *last = None;
                continue;
            };
            let (place, shows) = (place_of(window), !points(window).is_empty());
            let now = std::time::Instant::now();
            let since = match *last {
                Some((_, shown, since)) if shown == shows => since,
                _ => now,
            };
            if let Some((from, shown, emptied)) = *last {
                let (from, shown): ((i32, i32, i32, i32), bool) = (from, shown);
                let emptied: std::time::Instant = emptied;
                // With the pet in it a window goes only as far as the pet has.
                if (place.0 - from.0).abs() > (x - stood).abs() {
                    moves += 1;
                    assert!(!shown && !shows, "a window moves with the pet in it");
                    assert!(emptied.elapsed().as_millis() >= 25, "just emptied");
                }
            }
            *last = Some((place, shows, since));
        }
        stood = x;
    }
    println!("{moves} far moves");
    assert!(moves > 4);
}

/// Hidden, resized or thrown far away in the middle of a turn.
#[test]
fn a_turn_that_is_broken_off_leaves_one_pet() {
    on_private_desktop();
    let size = SIZE as i32;
    for what in ["hidden", "resized", "thrown", "turned"] {
        // At each moment of a turn.
        for moment in [10, 45, 80, 115, 150] {
            let host = NativeHost::new("Mascot turn test", size, size).unwrap();
            let mut host = host.with_room().unwrap();
            host.set_visible(true);
            let picture = face(5);
            let (start, mut turn) = (std::time::Instant::now(), None::<std::time::Instant>);
            let mut at = (100, 200);
            while turn.is_none_or(|turn| turn.elapsed().as_millis() < moment) {
                let time = start.elapsed().as_secs_f64();
                assert!(time < 5.0, "no turn at all");
                at.0 = 100 + (200.0 * time) as i32;
                host.present_changed(&picture, None, at.0, at.1).unwrap();
                turn = turn.or(host.second_hwnd().map(|_| std::time::Instant::now()));
                std::thread::sleep(std::time::Duration::from_millis(4));
            }
            let what = format!("{what} after {moment} ms");
            match &what[..4] {
                "hidd" => {
                    host.set_visible(false);
                    assert!(host.second_hwnd().is_none(), "{what}: still there");
                    host.set_visible(true);
                }
                "resi" => {
                    host.set_size(size * 2, size * 2).unwrap();
                    host.set_size(size, size).unwrap();
                }
                "thro" => at = (at.0 - 700, 500),
                _ => at.0 -= 90,
            }
            for _ in 0..60 {
                host.present_changed(&picture, None, at.0, at.1).unwrap();
                assert_shown(&host, &picture, at, &what);
                at.0 -= 1;
            }
        }
    }
}
