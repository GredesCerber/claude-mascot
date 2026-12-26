//! What there is to see in an ordinary day at the desk: how often each scene,
//! game and play begins, and what the pets do in between. The user of this
//! report works, opens folders, drags windows, listens to music and moves the
//! mouse; the desktop is free for about half of the time.
//!
//! `cargo run --release --example life_report -- [HOURS] [PETS ...]`
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Pet, Skin, State},
    social::SocialCoordinator,
    Battery, Rect, Vec2, WindowInfo, World,
};
use std::collections::BTreeMap;

const HZ: f64 = 60.0;
const SEEDS: u64 = 6;
type Counts = BTreeMap<String, f64>;

struct Luck(u64);

impl Luck {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(0x9E37_79B9);
        (self.0 >> 40) as f64 / (1u64 << 24) as f64
    }
}

fn window(id: usize, rect: Rect) -> WindowInfo {
    WindowInfo {
        id,
        rect,
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }
}

/// A bin, three folders and six programs in two columns.
fn icons(world: &mut World) -> Vec<WindowInfo> {
    let list: Vec<_> = (0..10)
        .map(|i| {
            let (column, row) = (i / 7, i % 7);
            let at = Rect::new(75.0 * column as f64, 8.0 + 100.0 * row as f64, 75.0, 78.0);
            WindowInfo {
                is_desktop_icon: true,
                ..window(100 + i, at)
            }
        })
        .collect();
    world.icons.bin = Some(100);
    world.icons.bin_items = Some(3);
    world.icons.folders = vec![101, 102, 107];
    world.icons.programs = vec![103, 104, 105, 106, 108, 109];
    world.icons.picture = Some(48.0);
    list
}

/// What the user does at this time.
fn day(world: &mut World, desktop: &[WindowInfo], t: f64, luck: &mut Luck, hand: &mut [f64; 4]) {
    world.windows = desktop.to_vec();
    // Seven minutes in one large window, seven with the desktop in sight.
    let free = (t / 420.0) as u64 % 2 == 1;
    if free {
        // One of them is dragged now and then.
        let drag = (t % 150.0 - 60.0).clamp(0.0, 1.6) / 1.6;
        let there = ((t / 150.0) as u64).is_multiple_of(2);
        let x = 420.0 + 420.0 * if there { drag } else { 1.0 - drag };
        world
            .windows
            .push(window(1, Rect::new(x, 420.0, 620.0, 380.0)));
        world
            .windows
            .push(window(2, Rect::new(1150.0, 560.0, 700.0, 480.0)));
        if (200.0..290.0).contains(&(t % 420.0)) {
            world.windows.push(WindowInfo {
                is_file_manager: true,
                active: true,
                title: "Papers".into(),
                ..window(
                    3 + (t / 420.0) as usize * 10,
                    Rect::new(300.0, 640.0, 560.0, 400.0),
                )
            });
        }
    } else {
        world.windows.push(WindowInfo {
            active: true,
            ..window(4, Rect::new(0.0, 0.0, 1920.0, 1040.0))
        });
    }
    // The mouse rests, and goes somewhere else.
    if t >= hand[0] {
        *hand = [
            t + 4.0 + 40.0 * luck.next() * luck.next(),
            t,
            1920.0 * luck.next(),
            200.0 + 830.0 * luck.next(),
        ];
    }
    let k = ((t - hand[1]) * 1.5).clamp(0.0, 1.0) * 0.08;
    world.cursor.x += (hand[2] - world.cursor.x) * k;
    world.cursor.y += (hand[3] - world.cursor.y) * k;
    world.computer.music = (t / 900.0) as u64 % 3 == 1;
    let hour = t % 3600.0;
    world.computer.hour = (3000.0..3012.0)
        .contains(&hour)
        .then_some(1 + ((t / 3600.0) as u8 + 8) % 12);
    let charge = 1.0 - (t / 3600.0 / 2.0).fract();
    world.computer.battery = Some(Battery {
        percent: (100.0 * charge) as u8,
        charging: charge > 0.9,
    });
}

fn live(count: u64, seed: u64, hours: f64) -> (Counts, Counts) {
    let mut world = World::default();
    let desktop = icons(&mut world);
    let mut luck = Luck(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut hand = [0.0; 4];
    let mut pets: Vec<_> = (0..count)
        .map(|i| {
            let x = 400.0 + 300.0 * i as f64;
            let mut p = Pet::new(seed * 100 + i, Skin::Claude, Vec2::new(x, 1040.0));
            p.state = State::Idle;
            p
        })
        .collect();
    let mut contacts = ContactCoordinator::new();
    let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
    let mut social = SocialCoordinator::new();
    let (mut begins, mut shares) = (Counts::new(), Counts::new());
    let mut was = vec![String::new(); pets.len()];
    for n in 0..(hours * 3600.0 * HZ) as u64 {
        if n.is_multiple_of(2) {
            day(&mut world, &desktop, n as f64 / HZ, &mut luck, &mut hand);
        }
        for p in &mut pets {
            p.update(1.0 / HZ, &world);
        }
        contacts.update(1.0 / HZ, &mut pets, &world);
        behavior.update(1.0 / HZ, &mut pets, &world);
        social.update(1.0 / HZ, &mut pets, &world);
        if !n.is_multiple_of(6) {
            continue;
        }
        for (p, was) in pets.iter().zip(&mut was) {
            let (kind, now) = if let Some(s) = p.social {
                ("game", format!("game {:?}", s.kind))
            } else if let Some((_, answer)) = p.watch.filter(|_| p.state == State::Watch) {
                ("play", format!("play {answer:?}"))
            } else if let Some(id) = p.activity.filter(|_| p.state == State::Activity) {
                ("scene", format!("scene {}", id.spec().slug))
            } else {
                ("", format!("{:?}", p.state))
            };
            let share = if kind.is_empty() { now.as_str() } else { kind };
            *shares.entry(share.into()).or_default() += 1.0;
            if now != *was {
                if !kind.is_empty() {
                    *begins.entry(now.clone()).or_default() += 1.0;
                }
                *was = now;
            }
        }
    }
    (begins, shares)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let hours: f64 = args.first().map_or(3.0, |a| a.parse().unwrap());
    let mut companies: Vec<u64> = args.iter().skip(1).map(|a| a.parse().unwrap()).collect();
    if companies.is_empty() {
        companies = vec![1, 4];
    }
    for count in companies {
        let runs: Vec<_> = (1..=SEEDS)
            .map(|seed| std::thread::spawn(move || live(count, seed, hours)))
            .collect();
        let (mut begins, mut shares) = (Counts::new(), Counts::new());
        for run in runs {
            let (b, s) = run.join().unwrap();
            for (name, n) in b {
                *begins.entry(name).or_default() += n;
            }
            for (name, n) in s {
                *shares.entry(name).or_default() += n;
            }
        }
        let all: f64 = shares.values().sum();
        println!("== {count} pets, {} hours", hours * SEEDS as f64);
        let mut shares: Vec<_> = shares.into_iter().collect();
        shares.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (name, n) in shares {
            println!("{:5.1} % of the time  {name}", 100.0 * n / all);
        }
        for (name, n) in begins {
            println!("{:7.2} an hour  {name}", n / hours / SEEDS as f64);
        }
    }
}
