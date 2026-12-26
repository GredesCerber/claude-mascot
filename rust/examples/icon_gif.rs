//! What pets do on icons of the desktop. The icons are only sketched; the pet
//! is the real one, painted over them as on the desktop.
//!
//! `cargo run --release --example icon_gif -- OUTPUT [NAME ...]`, or `--readme` for
//! the three of the README, larger and on its background.
use claude_mascot::{
    activities::Answer,
    engine::{Pet, Skin, State, EDGE_AT, POINTER_AT},
    render::{Canvas, Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH},
    Vec2,
};
use std::{fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const RATE: usize = 15;
const GROUND: u32 = 0xFF1F_4E6B;
const SIZE: (usize, usize) = (300, 300);
/// For the README: names of the files there, and which idea each one shows.
const README: [(&str, &str); 3] = [
    ("claude-bin", "bin-full"),
    ("claude-folder", "folder-stuck"),
    ("claude-mouse", "pointer-poke"),
];
const README_GROUND: u32 = 0xFF25_2220;
const README_SCALE: usize = 2;
/// Left, top and side of the part that it shows.
const README_PART: (usize, usize, usize) = (35, 66, 230);
/// Where the feet are in the picture: the top of the icon.
const FEET: (i32, i32) = (150, 212);

const IDEAS: [(&str, Answer, Icon); 30] = [
    ("bin-full", Answer::Bin(0), Icon::Bin),
    ("bin-empty", Answer::Bin(1), Icon::Bin),
    ("bin-thrown", Answer::Bin(2), Icon::Bin),
    ("folder-peek", Answer::Flap(0), Icon::Folder),
    ("folder-stuck", Answer::Flap(1), Icon::Folder),
    ("folder-hide", Answer::Flap(2), Icon::Folder),
    ("door", Answer::Door, Icon::Program),
    ("nudge", Answer::Nudge, Icon::Program),
    ("measure", Answer::Measure, Icon::Program),
    ("corner-bin", Answer::Bin(3), Icon::BinBehind),
    ("corner-empty", Answer::Bin(4), Icon::BinBehind),
    ("corner-folder", Answer::Flap(3), Icon::FolderBehind),
    ("corner-knock", Answer::Bin(5), Icon::BinBehind),
    ("corner-plane", Answer::Flap(4), Icon::FolderBehind),
    ("pointer-high", Answer::Pointer(2), Icon::Floor),
    ("listen-headphones", Answer::Listen(0), Icon::Floor),
    ("listen-conductor", Answer::Listen(1), Icon::Floor),
    ("listen-guitar", Answer::Listen(2), Icon::Floor),
    ("cuckoo", Answer::Cuckoo(3), Icon::Floor),
    ("cuckoo-noon", Answer::Cuckoo(12), Icon::Floor),
    ("drained", Answer::Drained, Icon::Floor),
    ("charged", Answer::Charged, Icon::Floor),
    ("welcome", Answer::Welcome, Icon::Floor),
    ("surf", Answer::Surf(0), Icon::Floor),
    ("surf-flat", Answer::Surf(1), Icon::Floor),
    ("dizzy", Answer::Dizzy, Icon::Floor),
    ("pointer-poke", Answer::Pointer(0), Icon::Pointer),
    ("pointer-lean", Answer::Pointer(1), Icon::Pointer),
    ("hide-peep", Answer::Hide(0), Icon::Edge),
    ("hide-wave", Answer::Hide(1), Icon::Edge),
];

#[derive(Clone, Copy, PartialEq)]
enum Icon {
    Bin,
    Folder,
    Program,
    /// The pet stands on the words, before the picture.
    BinBehind,
    FolderBehind,
    /// No icon: the taskbar under its feet.
    Floor,
    /// The same with the mouse lying there, or with a window.
    Pointer,
    Edge,
}

fn bar(stage: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: u32) {
    for yy in y..y + h {
        for xx in x..x + w {
            stage.pixel(FEET.0 + xx, FEET.1 + yy, 0xFF00_0000 | color);
        }
    }
}

/// As large as what there is to see of an icon after the pet has taken on the
/// size of that: measured on the pictures of Windows 11.
fn sketch(stage: &mut Canvas, icon: Icon, up: i32, facing: f64) {
    let bar = |stage: &mut Canvas, x, y, w, h, color| bar(stage, x, y - up, w, h, color);
    if matches!(icon, Icon::Floor | Icon::Pointer | Icon::Edge) {
        bar(stage, -150, 0, 300, 40, 0x14202B);
        if icon == Icon::Edge {
            let edge = EDGE_AT as i32;
            let x = if facing > 0.0 { edge } else { -edge - 200 };
            bar(stage, x, -170, 200, 170, 0xE9EDF0);
            bar(stage, x, -170, 200, 22, 0xC4CDD4);
        }
        return;
    }
    match icon {
        Icon::Bin | Icon::BinBehind => {
            for (x, high) in [(-23, 6), (-12, 9), (0, 7), (10, 8)] {
                bar(stage, x, -high, 12, high, 0xEDF1F3);
            }
            for j in 0..60 {
                let half = 28 - j / 9;
                bar(stage, -half, j, 2 * half, 1, 0xC9D6DF);
                bar(stage, -half + 3, j, 40, 1, 0xE9F1F6);
            }
            bar(stage, -10, 20, 20, 18, 0x4D8FD6);
        }
        Icon::Folder | Icon::FolderBehind => {
            bar(stage, -28, -7, 20, 8, 0xC98F2B);
            bar(stage, -28, 0, 56, 37, 0xF2BC4B);
            bar(stage, -28, 0, 56, 2, 0xF9DB8E);
        }
        Icon::Program | Icon::Floor | Icon::Pointer | Icon::Edge => {
            bar(stage, -22, 4, 44, 44, 0x5B6CD9);
            bar(stage, -12, 14, 24, 24, 0xFFFFFF);
        }
    }
    bar(stage, -26, 70, 52, 3, 0xE6EEF3);
    bar(stage, -18, 77, 36, 3, 0xE6EEF3);
}

fn play(name: &str, facing: f64) -> Result<Vec<Canvas>> {
    let idea = IDEAS.iter().find(|idea| idea.0 == name);
    let (_, answer, icon) = *idea.ok_or("no such idea")?;
    let mut renderer = Renderer::new()?;
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Watch;
    p.watch = Some((1, answer));
    p.facing = facing;
    let mut pictures = Vec::new();
    for n in 0..((answer.duration() + 0.4) * RATE as f64) as usize {
        p.time = n as f64 / RATE as f64;
        p.state_time = p.time.min(answer.duration());
        let mut stage = Canvas::new(SIZE.0, SIZE.1);
        stage.pixels.fill(GROUND);
        let up = match icon {
            Icon::BinBehind => 66,
            Icon::FolderBehind => 43,
            _ => 0,
        };
        sketch(&mut stage, icon, up, facing);
        let frame = renderer.frame(&p, false);
        for y in 0..HEIGHT as i32 {
            for x in 0..WIDTH as i32 {
                let from = frame.pixels[(y * WIDTH as i32 + x) as usize];
                if from >> 24 != 0 {
                    let (dx, dy) = (x - FEET_X as i32, y - FEET_Y as i32);
                    stage.pixel(FEET.0 + dx, FEET.1 + dy, from);
                }
            }
        }
        if icon == Icon::Pointer {
            // An arrow like that of Windows, over everything as there.
            let (x, y) = ((POINTER_AT.0 * facing) as i32, POINTER_AT.1 as i32);
            for j in 0..17 {
                let w = if j < 12 { j + 1 } else { 17 - j };
                bar(&mut stage, x, y + j, w, 1, 0x101010);
                bar(&mut stage, x + 1, y + j, (w - 2).max(0), 1, 0xFFFFFF);
            }
        }
        pictures.push(stage);
    }
    Ok(pictures)
}

/// The same picture on the background of the README.
fn for_readme(picture: &Canvas) -> Canvas {
    let (left, top, side) = README_PART;
    let w = side * README_SCALE;
    let mut large = Canvas::new(w, w);
    for (i, pixel) in large.pixels.iter_mut().enumerate() {
        let (x, y) = (left + i % w / README_SCALE, top + i / w / README_SCALE);
        let color = picture.pixels[y * SIZE.0 + x];
        *pixel = match color {
            GROUND => README_GROUND,
            0xFF14_202B => 0xFF5A_4940,
            _ => color,
        };
    }
    large
}

fn save(path: &Path, pictures: &[Canvas]) -> Result<()> {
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
    if names == ["--readme"] {
        for (file, idea) in README {
            let pictures: Vec<_> = play(idea, 1.0)?.iter().map(for_readme).collect();
            save(&Path::new(&dir).join(file).with_extension("gif"), &pictures)?;
            println!("{file}");
        }
        return Ok(());
    }
    if names.is_empty() {
        names = IDEAS.iter().map(|idea| idea.0.into()).collect();
    }
    for name in names {
        let path = Path::new(&dir).join(&name).with_extension("gif");
        // `surf-left`: the same, turned round.
        let (idea, facing) = match name.strip_suffix("-left") {
            Some(idea) => (idea, -1.0),
            None => (name.as_str(), 1.0),
        };
        save(&path, &play(idea, facing)?)?;
        println!("{name}");
    }
    Ok(())
}
