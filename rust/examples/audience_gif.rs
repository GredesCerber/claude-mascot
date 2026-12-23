//! How friends answer a scene, from the real simulation: one pet is asked for
//! a scene, two others stand around and do what they like.
//!
//! `cargo run --release --example audience_gif -- OUTPUT gif [SLUG ...]`
//!     one GIF for each scene, 15 pictures a second.
//! `... -- OUTPUT sheet [SLUG ...]`
//!     the same as a sheet of pictures, two a second, for a review.
use claude_mascot::{
    activities::ActivityId,
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    render::{Canvas, Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH},
    social::SocialCoordinator,
    Rect, Vec2, World,
};
use std::{fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FLOOR: f64 = 1000.0;
const MIDDLE: f64 = 900.0;
const STEP: f64 = 1.0 / 240.0;
const GROUND: u32 = 0xFF22_262E;
/// One scene for every answer.
const CLIPS: [&str; 7] = [
    "fine-under-pressure",
    "lifting-heavy-barbell",
    "in-constant-loop",
    "artboard-2cla3",
    "broken-heart-sad",
    "baking-steaming-pie",
    "sleeping-soundly",
];

/// The pictures of one scene, `rate` a second.
fn play(slug: &str, rate: usize) -> Result<Vec<Canvas>> {
    let scene = ActivityId::from_slug(slug).ok_or("no such scene")?;
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, 1800.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    let colors = [0xD97757, 0x63B69A, 0x609BD5];
    // The first company in which both friends answer.
    for seed in 0..60 {
        let mut pets: Vec<_> = [0.0, -112.0, 118.0]
            .iter()
            .zip(colors)
            .enumerate()
            .map(|(i, (dx, color))| {
                let at = Vec2::new(MIDDLE + dx, FLOOR);
                let mut p = Pet::new(seed * 10 + i as u64 + 1, Skin::Claude, at);
                p.state = State::Idle;
                p.body_color = color;
                p.frequencies.wandering = 0;
                p.frequencies.exploration = 0;
                p
            })
            .collect();
        let mut contacts = ContactCoordinator::new();
        let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        let mut renderer = Renderer::new()?;
        let mut pictures = Vec::new();
        let mut answers = 0;
        let mut asked = false;
        for step in 0..(8.6 / STEP) as usize {
            for p in &mut pets {
                p.update(STEP, &world);
            }
            contacts.update(STEP, &mut pets, &world);
            behavior.update(STEP, &mut pets, &world);
            social.update(STEP, &mut pets, &world);
            if !asked && step as f64 * STEP > 0.5 {
                asked = true;
                pets[0].command(Command::Activity(scene), &world);
            }
            answers += usize::from(
                pets[1..]
                    .iter()
                    .any(|p| p.state == State::Watch && p.state_time < STEP * 0.5),
            );
            if step % (240 / rate) != 0 {
                continue;
            }
            let mut stage = Canvas::new(560, 220);
            stage.pixels.fill(GROUND);
            for p in &pets {
                let left = (p.pos.x - MIDDLE + 280.0 - FEET_X).round() as i32;
                let top = (p.pos.y - FLOOR + 206.0 - FEET_Y).round() as i32;
                let frame = renderer.frame(p, false);
                for y in 0..HEIGHT as i32 {
                    for x in 0..WIDTH as i32 {
                        let from = frame.pixels[(y * WIDTH as i32 + x) as usize];
                        if from >> 24 != 0 {
                            stage.pixel(x + left, y + top, from);
                        }
                    }
                }
            }
            pictures.push(stage);
        }
        if answers >= 2 {
            println!("{slug}: company {seed}");
            return Ok(pictures);
        }
    }
    Err(format!("{slug}: the friends never answer").into())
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
    const COLUMNS: usize = 3;
    let (w, h) = (pictures[0].width, pictures[0].height);
    let mut sheet = Canvas::new(w * COLUMNS, h * pictures.len().div_ceil(COLUMNS));
    for (i, picture) in pictures.iter().enumerate() {
        let (left, top) = (i % COLUMNS * w, i / COLUMNS * h);
        for y in 0..h {
            let to = (top + y) * sheet.width + left;
            sheet.pixels[to..to + w].copy_from_slice(&picture.pixels[y * w..(y + 1) * w]);
        }
    }
    Ok(sheet.save_png(path)?)
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("where to?")?;
    let kind = args.next().ok_or("gif or sheet?")?;
    fs::create_dir_all(&dir)?;
    let mut slugs: Vec<String> = args.collect();
    if slugs.is_empty() {
        slugs = CLIPS.map(String::from).into();
    }
    for slug in slugs {
        let path = Path::new(&dir).join(&slug);
        if kind == "gif" {
            save_gif(&path.with_extension("gif"), &play(&slug, 15)?, 15)?;
        } else {
            save_sheet(&path.with_extension("png"), &play(&slug, 2)?)?;
        }
    }
    Ok(())
}
