//! What pets make of the user's hand, from the real simulation: a tower built
//! by hand, a catch, ninepins, a prank, sleepers that move together.
//!
//! `cargo run --release --example play_gif -- OUTPUT gif|sheet [CLIP ...]`
use claude_mascot::{
    activities::ActivityId,
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    render::{Canvas, Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};
use std::{fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FLOOR: f64 = 1000.0;
const MIDDLE: f64 = 900.0;
const STEP: f64 = 1.0 / 240.0;
const GROUND: u32 = 0xFF22_262E;
const PICTURE: (usize, usize) = (760, 400);

/// What the hand does with a pet, one after the other.
#[derive(Clone, Copy)]
enum Act {
    Wait(f64),
    /// To this place beside and above the middle of the floor.
    Carry(usize, f64, f64),
    /// Onto the head of another one, so far beside its middle.
    Put(usize, usize, f64),
    Drop(usize),
    Throw(usize, f64, f64),
    Tell(usize, Command),
    /// The first one shall play this.
    Play(SocialKind),
    /// The first one counts down to fireworks.
    Light,
}
use Act::*;

fn clip(name: &str) -> Option<(Vec<f64>, Vec<Act>)> {
    let scene = |slug| Command::Activity(ActivityId::from_slug(slug).unwrap());
    Some(match name {
        "tower" => (
            vec![-60.0, 90.0, 180.0, 270.0],
            vec![
                Wait(0.4),
                Put(1, 0, 4.0),
                Wait(1.6),
                Put(2, 1, -5.0),
                Wait(1.4),
                Put(3, 2, 3.0),
                Wait(3.4),
                Carry(1, 200.0, 90.0),
                Drop(1),
                Wait(1.6),
            ],
        ),
        "crooked" => (
            vec![-60.0, 90.0, 180.0, 270.0],
            vec![
                Put(1, 0, 36.0),
                Wait(0.7),
                Put(2, 1, 36.0),
                Wait(0.7),
                Put(3, 2, 36.0),
                Wait(4.0),
            ],
        ),
        "catch" => (
            vec![-120.0, 230.0],
            vec![
                Wait(0.4),
                Carry(1, 230.0, 120.0),
                Throw(1, -330.0, -760.0),
                Wait(8.5),
            ],
        ),
        "marks" => (
            vec![-330.0, -240.0, -150.0, 40.0],
            vec![
                Wait(0.4),
                Carry(3, 20.0, 260.0),
                Throw(3, 240.0, -900.0),
                Wait(5.6),
            ],
        ),
        "train" => (
            vec![-150.0, -40.0, 80.0, 200.0],
            vec![Wait(0.3), Play(SocialKind::Train), Wait(17.5)],
        ),
        "fireworks" => (vec![0.0], vec![Wait(0.4), Light, Wait(10.0)]),
        "salute" => (vec![-240.0, 0.0, 240.0], vec![Wait(0.4), Light, Wait(11.0)]),
        "strike" => (
            vec![-60.0, 60.0, 150.0, 270.0],
            vec![
                Put(1, 0, 3.0),
                Wait(0.3),
                Put(2, 1, -3.0),
                Wait(1.2),
                Carry(3, 280.0, 100.0),
                Throw(3, -1300.0, -160.0),
                Wait(4.0),
            ],
        ),
        "rivals" => (
            vec![-190.0, 20.0, 140.0, 210.0, 290.0],
            vec![
                Put(2, 1, 0.0),
                Wait(0.3),
                Put(3, 0, 0.0),
                Wait(0.3),
                Put(4, 3, 0.0),
                Wait(8.5),
            ],
        ),
        "domino" => (
            vec![-50.0, -190.0, -330.0, 80.0, 170.0, 260.0, 345.0],
            vec![
                Put(3, 0, 0.0),
                Put(4, 1, 0.0),
                Put(5, 2, 0.0),
                Wait(0.8),
                Carry(6, 250.0, 90.0),
                Throw(6, -1500.0, -60.0),
                Wait(4.5),
            ],
        ),
        "boo" => (
            vec![-80.0, 260.0],
            vec![
                Tell(0, scene("lab-science-testing")),
                Wait(1.5),
                Carry(1, 60.0, 150.0),
                Carry(1, 55.0, 24.0),
                Drop(1),
                Wait(7.0),
            ],
        ),
        "huddle" => (
            vec![-90.0, 80.0],
            vec![Tell(0, Command::Sleep), Tell(1, Command::Sleep), Wait(30.0)],
        ),
        _ => return None,
    })
}
const CLIPS: [&str; 8] = [
    "tower", "crooked", "catch", "strike", "boo", "huddle", "rivals", "domino",
];

struct Stage {
    world: World,
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
    renderer: Renderer,
    pictures: Vec<Canvas>,
    steps: usize,
    every: usize,
}

impl Stage {
    fn step(&mut self) {
        for p in &mut self.pets {
            p.update(STEP, &self.world);
        }
        self.contacts.update(STEP, &mut self.pets, &self.world);
        self.behavior.update(STEP, &mut self.pets, &self.world);
        self.social.update(STEP, &mut self.pets, &self.world);
        if self.steps.is_multiple_of(self.every) {
            self.draw();
        }
        self.steps += 1;
    }

    fn draw(&mut self) {
        let mut stage = Canvas::new(PICTURE.0, PICTURE.1);
        stage.pixels.fill(GROUND);
        for p in &self.pets {
            let middle = PICTURE.0 as f64 / 2.0;
            let left = (p.pos.x - MIDDLE + middle - FEET_X).round() as i32;
            let top = (p.pos.y - FLOOR + PICTURE.1 as f64 - 14.0 - FEET_Y).round() as i32;
            let frame = self.renderer.frame(p, true);
            for y in 0..HEIGHT as i32 {
                for x in 0..WIDTH as i32 {
                    let from = frame.pixels[(y * WIDTH as i32 + x) as usize];
                    if from >> 24 != 0 {
                        stage.pixel(x + left, y + top, from);
                    }
                }
            }
        }
        self.pictures.push(stage);
    }

    /// Lifted first, then sideways, then down: as a hand does it.
    fn carry(&mut self, who: usize, to: Vec2, seconds: f64) {
        let from = self.pets[who].pos;
        let steps = (seconds / STEP) as usize;
        for n in 1..=steps {
            let k = n as f64 / steps as f64;
            let soft = k * k * (3.0 - 2.0 * k);
            let at = Vec2::new(
                from.x + (to.x - from.x) * soft,
                from.y + (to.y - from.y) * soft,
            );
            let grip = Vec2::new(at.x, at.y - 30.0);
            let speed = Vec2::new((to.x - from.x) / seconds, (to.y - from.y) / seconds);
            self.pets[who].drag_from_pointer(at, grip, speed);
            self.step();
        }
    }
}

fn play(name: &str, rate: usize) -> Result<Vec<Canvas>> {
    let (places, acts) = clip(name).ok_or("no such clip")?;
    let colors = [0xD97757, 0x63B69A, 0x609BD5, 0xC9A227];
    let colors = colors.into_iter().cycle();
    let pets = places
        .iter()
        .zip(colors)
        .enumerate()
        .map(|(i, (dx, color))| {
            let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(MIDDLE + dx, FLOOR));
            p.state = State::Idle;
            p.body_color = color;
            p.frequencies.wandering = 0;
            p.frequencies.exploration = 0;
            p.auto_activities = false;
            p
        })
        .collect();
    let mut social = SocialCoordinator::new();
    // The judges shall not begin a game of their own.
    social.frequency = u8::from(!matches!(name, "marks" | "rivals" | "domino"));
    let mut stage = Stage {
        world: World {
            work_areas: vec![Rect::new(0.0, 0.0, 1800.0, FLOOR)],
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        },
        pets,
        contacts: ContactCoordinator::new(),
        behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
        social,
        renderer: Renderer::new()?,
        pictures: Vec::new(),
        steps: 0,
        every: 240 / rate,
    };
    if name == "boo" {
        // Every third visit is a prank.
        stage.social.skip_visits(2);
    }
    for act in acts {
        match act {
            Wait(seconds) => (0..(seconds / STEP) as usize).for_each(|_| stage.step()),
            Carry(who, x, up) => stage.carry(who, Vec2::new(MIDDLE + x, FLOOR - up), 0.6),
            Put(who, on, beside) => {
                let high = stage.pets[on].pos.y - 130.0;
                let from = stage.pets[who].pos.x;
                stage.carry(who, Vec2::new(from, high), 0.4);
                let x = stage.pets[on].pos.x + beside;
                stage.carry(who, Vec2::new(x, high), 0.5);
                stage.carry(who, Vec2::new(x, high + 55.0), 0.25);
                stage.pets[who].release_from_pointer(Vec2::default());
            }
            Drop(who) => stage.pets[who].release_from_pointer(Vec2::default()),
            Throw(who, x, y) => stage.pets[who].release_from_pointer(Vec2::new(x, y)),
            Light => stage.social.request_fireworks(1),
            Play(kind) => stage.social.request_for(1, Some(kind)),
            Tell(who, command) => stage.pets[who].command(command, &stage.world),
        }
    }
    Ok(stage.pictures)
}

fn save_gif(path: &Path, pictures: &[Canvas], rate: u16) -> Result<()> {
    let (w, h) = (pictures[0].width as u16, pictures[0].height as u16);
    let mut encoder = gif::Encoder::new(fs::File::create(path)?, w, h, &[])?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    for picture in pictures {
        let mut rgba: Vec<u8> = picture
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255])
            .collect();
        let mut frame = gif::Frame::from_rgba_speed(w, h, &mut rgba, 10);
        frame.delay = 100 / rate;
        encoder.write_frame(&frame)?;
    }
    Ok(())
}

fn save_sheet(path: &Path, pictures: &[Canvas]) -> Result<()> {
    const COLUMNS: usize = 5;
    let (w, h) = (pictures[0].width / 2, pictures[0].height / 2);
    let mut sheet = Canvas::new(w * COLUMNS, h * pictures.len().div_ceil(COLUMNS));
    for (i, picture) in pictures.iter().enumerate() {
        let (left, top) = (i % COLUMNS * w, i / COLUMNS * h);
        for y in 0..h {
            for x in 0..w {
                let to = (top + y) * sheet.width + left + x;
                sheet.pixels[to] = picture.pixels[2 * y * picture.width + 2 * x];
            }
        }
    }
    Ok(sheet.save_png(path)?)
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("where to?")?;
    let kind = args.next().ok_or("gif or sheet?")?;
    fs::create_dir_all(&dir)?;
    let mut names: Vec<String> = args.collect();
    if names.is_empty() {
        names = CLIPS.map(String::from).into();
    }
    for name in names {
        let path = Path::new(&dir).join(&name);
        let slow = name == "huddle";
        if kind == "gif" {
            let pictures = play(&name, if slow { 5 } else { 15 })?;
            save_gif(&path.with_extension("gif"), &pictures, 15)?;
        } else {
            let rate = if slow { 1 } else { 4 };
            save_sheet(&path.with_extension("png"), &play(&name, rate)?)?;
        }
        println!("{name}");
    }
    Ok(())
}
