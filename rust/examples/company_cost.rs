//! What eight pets cost: time per simulation step and per picture while they
//! stand, play in pairs, form a tower and fall apart. Only uses what every
//! version of the library offers, so that it can be built against an old one.
//!
//! `cargo run --release --example company_cost`
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    render::Renderer,
    social::{SocialCoordinator, SocialKind, SocialMotion},
    Rect, Vec2, World,
};
use std::time::{Duration, Instant};

const HZ: usize = 240;
const STEP: f64 = 1.0 / HZ as f64;

struct Company {
    world: World,
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
}

impl Company {
    fn new() -> Self {
        let pets = (0..8).map(|i| {
            let x = 666.0 + 84.0 * i as f64;
            let mut p = Pet::new(i + 1, Skin::Claude, Vec2::new(x, 1040.0));
            p.state = State::Idle;
            p.auto_activities = false;
            p.auto_reactions = false;
            p.activity_intensity = 0;
            p.frequencies.wandering = 0;
            p.frequencies.exploration = 0;
            p
        });
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        Self {
            world: World {
                work_areas: vec![Rect::new(0.0, 0.0, 1920.0, 1040.0)],
                cursor: Vec2::new(-5000.0, -5000.0),
                ..World::default()
            },
            pets: pets.collect(),
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social,
        }
    }

    fn step(&mut self) {
        for p in &mut self.pets {
            p.update(STEP, &self.world);
        }
        self.contacts
            .update(STEP, self.pets.iter_mut(), &self.world);
        self.behavior
            .update(STEP, self.pets.iter_mut(), &self.world);
        self.social.update(STEP, self.pets.iter_mut(), &self.world);
    }

    fn ask(&mut self, kind: SocialKind, by: u64) {
        self.social.request_for(by, Some(kind));
        self.social.update(0.0, self.pets.iter_mut(), &self.world);
    }

    fn tower(&mut self) {
        self.ask(SocialKind::Tower, 1);
        for _ in 0..HZ * 20 {
            self.step();
            let up = |p: &&Pet| matches!(p.social_motion, Some(SocialMotion::Perch { .. }));
            if self.pets.iter().filter(up).count() == 7 {
                return;
            }
        }
        let states = self.pets.iter().map(|p| (p.id, p.state, p.pos.x, p.pos.y));
        panic!(
            "no tower: {:?} {:?}",
            self.social.stats,
            states.collect::<Vec<_>>()
        );
    }
}

/// Per frame of eight pets at 60 Hz: its four steps, and its eight pictures.
fn measure(name: &str, frames: usize, start: impl Fn() -> Company) {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    let mut best = [vec![Duration::MAX; frames], vec![Duration::MAX; frames]];
    // Tells whether two versions paint the same.
    let mut print = 0xCBF2_9CE4_8422_2325_u64;
    for round in 0..7 {
        let mut day = start();
        for n in 0..frames {
            let from = Instant::now();
            for _ in 0..HZ / 60 {
                day.step();
            }
            let middle = Instant::now();
            for p in &day.pets {
                std::hint::black_box(renderer.frame(p, false));
            }
            let end = Instant::now();
            // The same frame every time: the fastest is the least disturbed.
            best[0][n] = best[0][n].min(middle - from);
            best[1][n] = best[1][n].min(end - middle);
            for p in day.pets.iter().filter(|_| round == 0) {
                for &pixel in &renderer.frame(p, false).pixels {
                    print = (print ^ u64::from(pixel)).wrapping_mul(0x100_0000_01B3);
                }
            }
        }
    }
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    print!("{name:13}");
    for times in &mut best {
        let mean = times.iter().copied().map(ms).sum::<f64>() / frames as f64;
        times.sort();
        print!("  {mean:7.3} {:7.3}", ms(times[frames * 99 / 100]));
    }
    println!("  {print:016x}");
}

fn main() {
    println!("ms per frame of 8 pets: 4 steps (mean, 99%), 8 pictures (mean, 99%), print");
    measure("idle", 240, Company::new);
    for kind in [
        SocialKind::Greeting,
        SocialKind::HighFive,
        SocialKind::DanceTogether,
        SocialKind::Comfort,
        SocialKind::RoughPlay,
        SocialKind::Snowballs,
    ] {
        measure(&format!("{kind:?}"), 180, || {
            let mut day = Company::new();
            for by in [1, 3, 5, 7] {
                day.ask(kind, by);
            }
            day
        });
    }
    measure("tower", 140, || {
        let mut day = Company::new();
        day.tower();
        day
    });
    measure("falls apart", 120, || {
        let mut day = Company::new();
        day.tower();
        for p in &mut day.pets {
            if !matches!(p.social_motion, Some(SocialMotion::Perch { .. })) {
                p.command(Command::Wander, &day.world);
            }
        }
        day
    });
}
