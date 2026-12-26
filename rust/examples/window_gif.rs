//! What pets do with windows of the user's: every idea before a window that is
//! only sketched, and the chin-ups on the way up.
//!
//! `cargo run --release --example window_gif -- OUTPUT [NAME ...]`
use claude_mascot::{
    activities::Answer,
    engine::{Command, Pet, Skin, State},
    render::{Canvas, Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH},
    Rect, Vec2, WindowInfo, World,
};
use std::{fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const STEP: f64 = 1.0 / 240.0;
const RATE: usize = 15;
const FLOOR: f64 = 1000.0;
const GROUND: u32 = 0xFF22_262E;
const SIZE: (usize, usize) = (360, 260);

const IDEAS: [(&str, Answer); 9] = [
    ("leaf", Answer::Leaf),
    ("dive", Answer::Dive),
    ("read-shrug", Answer::Read(0)),
    ("read-laugh", Answer::Read(1)),
    ("read-sleep", Answer::Read(2)),
    ("magnify", Answer::Magnify),
    ("knock", Answer::Knock),
    ("polish", Answer::Polish),
    ("startle", Answer::Startle),
];

/// The part of the desktop with its middle at `x`, down to `bottom`.
fn view(renderer: &mut Renderer, p: &Pet, window: Rect, x: f64, bottom: f64) -> Canvas {
    let mut stage = Canvas::new(SIZE.0, SIZE.1);
    let (left, top) = (x - SIZE.0 as f64 / 2.0, bottom - SIZE.1 as f64);
    for (i, pixel) in stage.pixels.iter_mut().enumerate() {
        let at = Vec2::new(left + (i % SIZE.0) as f64, top + (i / SIZE.0) as f64);
        *pixel = match at.y - window.y {
            _ if !window.contains(at) => GROUND,
            y if y < 22.0 => 0xFF3A_4252,
            // Something that looks like text.
            y if y as i32 % 14 < 3 && (at.x - window.x) as i32 % 90 < 70 => 0xFF46_4F61,
            _ => 0xFF2C_323E,
        };
    }
    let frame = renderer.frame(p, false);
    let (x0, y0) = (
        (p.pos.x - FEET_X - left).round() as i32,
        (p.pos.y - FEET_Y - top).round() as i32,
    );
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let from = frame.pixels[(y * WIDTH as i32 + x) as usize];
            if from >> 24 != 0 {
                stage.pixel(x + x0, y + y0, from);
            }
        }
    }
    stage
}

/// What the user's hand does with a pet beside the window.
fn hand(name: &str) -> Result<Vec<Canvas>> {
    let mut renderer = Renderer::new()?;
    let window = Rect::new(900.0, 640.0, 700.0, 330.0);
    let world = World {
        windows: vec![WindowInfo {
            id: 1,
            rect: window,
            title: String::new(),
            active: true,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: false,
        }],
        work_areas: vec![Rect::new(0.0, 0.0, 1800.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    // What it does in the end is a matter of luck.
    let seed = if name == "throw-falls" { 1 } else { 2 };
    let mut p = Pet::new(seed, Skin::Claude, Vec2::new(740.0, FLOOR));
    p.state = State::Idle;
    p.auto_activities = false;
    let mut pictures = Vec::new();
    for n in 0..(6.5 / STEP) as usize {
        let t = n as f64 * STEP;
        let from = Vec2::new(700.0, 850.0);
        if name == "carry" {
            let k = (t / 1.2).min(1.0);
            let back = ((t - 2.2) / 0.8).clamp(0.0, 1.0);
            let again = ((t - 3.4) / 0.8).clamp(0.0, 1.0);
            let near = k - 0.5 * back + 0.5 * again;
            if t < 4.8 {
                p.drag_to(Vec2::new(from.x + 155.0 * near, from.y));
            } else if p.dragging {
                p.release_from_pointer(Vec2::default());
            }
        } else if t < 0.5 {
            p.drag_to(from);
        } else if p.dragging {
            let speed = if name == "throw-slow" { 480.0 } else { 1300.0 };
            p.release_from_pointer(Vec2::new(speed, -260.0));
        }
        p.update(STEP, &world);
        if n % (240 / RATE) == 0 {
            pictures.push(view(&mut renderer, &p, window, 850.0, FLOOR + 14.0));
        }
    }
    Ok(pictures)
}

fn play(name: &str) -> Result<Vec<Canvas>> {
    if name == "carry" || name.starts_with("throw") {
        return hand(name);
    }
    let mut renderer = Renderer::new()?;
    let climbs = name == "chins";
    let window = if climbs {
        Rect::new(600.0, 760.0, 700.0, 200.0)
    } else {
        Rect::new(560.0, 500.0, 700.0, 500.0)
    };
    let world = World {
        windows: vec![WindowInfo {
            id: 1,
            rect: window,
            title: String::new(),
            active: true,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: false,
        }],
        work_areas: vec![Rect::new(0.0, 0.0, 1800.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    let at = if climbs {
        Vec2::new(576.0, FLOOR - 120.0)
    } else {
        Vec2::new(900.0, FLOOR)
    };
    let mut p = Pet::new(1, Skin::Claude, at);
    p.state = State::Idle;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    let mut long = 6.0;
    if climbs {
        p.show_variant(Some(4));
        p.command(Command::Climb, &world);
    } else {
        let answer = IDEAS.iter().find(|idea| idea.0 == name);
        let answer = answer.ok_or("no such idea")?.1;
        p.state = State::Watch;
        p.watch = Some((1, answer));
        long = answer.duration() + 0.3;
    }
    let mut pictures = Vec::new();
    for n in 0..(long / STEP) as usize {
        if n % (240 / RATE) == 0 {
            let bottom = if climbs { FLOOR - 80.0 } else { FLOOR + 14.0 };
            pictures.push(view(&mut renderer, &p, window, at.x, bottom));
        }
        if climbs {
            p.update(STEP, &world);
        } else {
            p.time += STEP;
            p.state_time = p.time;
        }
    }
    Ok(pictures)
}

fn save(path: &Path, pictures: &[Canvas]) -> Result<()> {
    let (w, h) = (SIZE.0 as u16, SIZE.1 as u16);
    let mut encoder = gif::Encoder::new(fs::File::create(path)?, w, h, &[])?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    for picture in pictures {
        let mut rgba: Vec<u8> = picture
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255])
            .collect();
        let mut frame = gif::Frame::from_rgba_speed(w, h, &mut rgba, 10);
        frame.delay = 100 / RATE as u16;
        encoder.write_frame(&frame)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("where to?")?;
    fs::create_dir_all(&dir)?;
    let mut names: Vec<String> = args.collect();
    if names.is_empty() {
        names = IDEAS.iter().map(|idea| idea.0.into()).collect();
        names.extend(["chins", "throw-fast", "throw-slow", "carry"].map(String::from));
    }
    for name in names {
        let path = Path::new(&dir).join(&name).with_extension("gif");
        save(&path, &play(&name)?)?;
        println!("{name}");
    }
    Ok(())
}
