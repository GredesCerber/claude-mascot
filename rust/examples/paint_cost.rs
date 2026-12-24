//! What it costs to show four busy pets at 120 FPS: every picture in full, or
//! only what changes. The windows are on a desktop that
//! nobody sees. Processor time, so that other programs disturb it less.
//!
//! `cargo run --release --example paint_cost`
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
#[path = "support/capture.rs"]
mod capture;

#[cfg(windows)]
fn main() {
    use claude_mascot::{
        behavior::{BehaviorCoordinator, BehaviorSettings},
        contacts::ContactCoordinator,
        engine::{Pet, Skin},
        platform::{initialize, NativeHost},
        render::{Renderer, Shown, FEET_X, FEET_Y, HEIGHT, WIDTH},
        social::SocialCoordinator,
        Rect, Vec2, World,
    };
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };
    /// Seconds in the program and in Windows.
    fn processor() -> [f64; 2] {
        // SAFETY: four plain structures that outlive the call.
        let times = unsafe {
            let mut times: [FILETIME; 4] = std::mem::zeroed();
            let [made, ended, kernel, user] = &mut times;
            GetProcessTimes(GetCurrentProcess(), made, ended, kernel, user);
            times
        };
        [times[3], times[2]]
            .map(|t| (u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)) as f64 / 1e7)
    }
    const SECONDS: usize = 20;
    let scale = 1.5;
    let size = |v: usize| (v as f64 * scale).round() as i32;
    capture::use_private_desktop().unwrap();
    initialize().unwrap();
    for (name, whole) in [
        ("in full", true),
        ("changes only", false),
        ("no windows", false),
    ] {
        let world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 1440.0, 770.0)],
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        };
        let mut pets: Vec<Pet> = (0..4)
            .map(|i| {
                let at = Vec2::new(300.0 + 200.0 * i as f64, 770.0);
                let mut pet = Pet::new(i + 1, Skin::Claude, at);
                pet.display_scale = scale;
                pet
            })
            .collect();
        let mut hosts: Vec<(NativeHost, Shown)> = (0..4)
            .map(|_| {
                let host = NativeHost::new("Paint cost", size(WIDTH), size(HEIGHT)).unwrap();
                let mut host = if whole {
                    host
                } else {
                    host.with_room().unwrap()
                };
                host.set_visible(true);
                (host, Shown::default())
            })
            .collect();
        let mut contacts = ContactCoordinator::new();
        let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
        let mut social = SocialCoordinator::new();
        let mut renderer = Renderer::new().unwrap();
        renderer.in_window = true;
        let before = processor();
        for _ in 0..120 * SECONDS {
            for _ in 0..2 {
                for pet in &mut pets {
                    pet.update(1.0 / 240.0, &world);
                }
                contacts.update(1.0 / 240.0, pets.iter_mut(), &world);
                behavior.update(1.0 / 240.0, pets.iter_mut(), &world);
                social.update(1.0 / 240.0, pets.iter_mut(), &world);
            }
            NativeHost::pump();
            if name == "no windows" {
                continue;
            }
            for (pet, (host, shown)) in pets.iter().zip(&mut hosts) {
                let x = (pet.pos.x - FEET_X * scale).round() as i32;
                let y = (pet.pos.y - FEET_Y * scale).round() as i32;
                if whole {
                    let frame = renderer.frame_scaled(pet, true, scale);
                    host.present(&frame.pixels, x, y).unwrap();
                } else {
                    let changed = renderer.repaint(shown, pet, true, scale);
                    host.present_changed(shown.pixels(), changed, x, y).unwrap();
                }
            }
        }
        let after = processor();
        let [user, kernel] = [0, 1].map(|i| (after[i] - before[i]) / SECONDS as f64 * 100.0);
        println!("{name:13} {user:5.1}% of a core in the program, {kernel:5.1}% in Windows");
    }
}
