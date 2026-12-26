//! Export the four animated README demos from the real simulation and renderer.
//! Run from the repository root:
//! cargo run --release --manifest-path rust/Cargo.toml --example readme_demos -- docs/images [NAME ...]
//!
//! `claude-cursor.gif`, `claude-throw.gif`, `claude-climb.gif` and `claude-surf.gif` use only inputs
//! a user has: the pointer position, pointer drag and release, and public
//! commands. Only the initial scene is set up by hand. The pointer arrow and the
//! window are drawn by this example. The export fails instead of writing a GIF
//! if the states do not follow the expected order or a frame touches the edge.
use claude_mascot::{
    activities::Answer,
    engine::{Command, Pet, Skin, State},
    render::{Canvas, Renderer, FEET_X, FEET_Y},
    timing::DragVelocity,
    Rect, Vec2, WindowInfo, World,
};
use std::{
    cell::Cell,
    collections::HashMap,
    fs::File,
    io::BufWriter,
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

const BACKGROUND: u32 = 0xFF252220;
const FLOOR: u32 = 0xFF5A4940;
const WINDOW_BODY: u32 = 0xFF37322F;
const WINDOW_BAR: u32 = 0xFF4A433F;
const WINDOW_DOT: u32 = 0xFF8A7F78;
const POINTER_FILL: u32 = 0xFFFFFFFF;
const POINTER_EDGE: u32 = 0xFF0D0B0A;
/// Physics steps per second, as in the app.
const HZ: f64 = 240.0;
/// GIF frame rate; browsers clamp delays shorter than 2 cs.
const FPS: usize = 20;
const STEPS_PER_FRAME: usize = HZ as usize / FPS;
/// Nearest-neighbor scale. The renderer draws 5 px cells, so 1.2 gives 6 px cells.
const SCALE: f64 = 1.2;
const MARGIN: f64 = 48.0;
const WIDTH: usize = 720;
const HEIGHT: usize = 460;
const FLOOR_Y: f64 = 430.0;
/// World area: pets stay inside it, so they stay inside the frame.
const WORLD_W: f64 = 520.0;
const WORLD_H: f64 = 340.0;
/// Seconds to keep recording after the last expected state.
const TAIL: f64 = 1.5;
const LIMIT: f64 = 12.0;

/// Pixel arrow: `#` outline, `o` fill. The top-left cell is the hotspot.
const POINTER: [&str; 12] = [
    "#",
    "##",
    "#o#",
    "#oo#",
    "#ooo#",
    "#oooo#",
    "#ooooo#",
    "#oooooo#",
    "#oooo####",
    "#o#oo#",
    "## #oo#",
    "    ###",
];
const POINTER_CELL: f64 = 3.0;

fn to_screen(p: Vec2) -> (f64, f64) {
    (MARGIN + p.x * SCALE, FLOOR_Y + (p.y - WORLD_H) * SCALE)
}

fn stamp(canvas: &mut Canvas, renderer: &mut Renderer, pet: &Pet) {
    let (x, y) = to_screen(pet.pos);
    let frame = renderer.frame(pet, false).scaled(SCALE);
    let ox = (x - FEET_X * SCALE).round() as i32;
    let oy = (y - FEET_Y * SCALE).round() as i32;
    for py in 0..frame.height {
        for px in 0..frame.width {
            let color = frame.pixels[py * frame.width + px];
            let alpha = color >> 24;
            if alpha != 0 {
                let channel = |shift: u32| (((color >> shift) & 255) * 255 / alpha).min(255);
                canvas.pixel(
                    ox + px as i32,
                    oy + py as i32,
                    (alpha << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0),
                );
            }
        }
    }
}

fn draw(renderer: &mut Renderer, pet: &Pet, world: &World, pointer: bool) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    canvas.pixels.fill(BACKGROUND);
    canvas.rect(24.0, FLOOR_Y, WIDTH as f64 - 48.0, 2.0, FLOOR);
    for window in &world.windows {
        let (x, y) = to_screen(Vec2::new(window.rect.x, window.rect.y));
        let (w, h) = (window.rect.w * SCALE, window.rect.h * SCALE);
        canvas.rect(x, y, w, h, WINDOW_BODY);
        canvas.rect(x, y, w, 30.0, WINDOW_BAR);
        for dot in 0..3 {
            canvas.rect(x + 14.0 + dot as f64 * 18.0, y + 11.0, 8.0, 8.0, WINDOW_DOT);
        }
    }
    stamp(&mut canvas, renderer, pet);
    if pointer {
        let (x, y) = to_screen(world.cursor);
        for (row, line) in POINTER.iter().enumerate() {
            for (column, cell) in line.chars().enumerate() {
                let color = match cell {
                    '#' => POINTER_EDGE,
                    'o' => POINTER_FILL,
                    _ => continue,
                };
                canvas.rect(
                    x + column as f64 * POINTER_CELL,
                    y + row as f64 * POINTER_CELL,
                    POINTER_CELL,
                    POINTER_CELL,
                    color,
                );
            }
        }
    }
    canvas
}

fn scene(x: f64) -> (Pet, World) {
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, WORLD_W, WORLD_H)],
        ..World::default()
    };
    let mut pet = Pet::new(1, Skin::Claude, Vec2::new(x, WORLD_H));
    pet.state = State::Idle;
    pet.facing = 1.0;
    pet.auto_activities = false;
    pet.auto_reactions = false;
    pet.frequencies.wandering = 0;
    pet.frequencies.exploration = 0;
    (pet, world)
}

/// Smooth 0..1 ramp between two times.
fn ease(t: f64, from: f64, to: f64) -> f64 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn mix(a: Vec2, b: Vec2, k: f64) -> Vec2 {
    Vec2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k)
}

struct Recording {
    frames: Vec<Canvas>,
    states: Vec<State>,
}

/// Runs the simulation until `TAIL` seconds after `done`. `input` is the user:
/// it runs before every physics step.
fn record(
    renderer: &mut Renderer,
    mut pet: Pet,
    mut world: World,
    pointer: bool,
    mut input: impl FnMut(f64, &mut Pet, &mut World),
    done: impl Fn(&Pet, &[State]) -> bool,
) -> Result<Recording, String> {
    let dt = 1.0 / HZ;
    let mut recording = Recording {
        frames: Vec::new(),
        states: vec![pet.state],
    };
    let mut done_at = None;
    for step in 0.. {
        let t = step as f64 * dt;
        if t > LIMIT {
            return Err(format!("demo did not finish: {:?}", recording.states));
        }
        input(t, &mut pet, &mut world);
        if recording.states.last() != Some(&pet.state) {
            recording.states.push(pet.state);
        }
        if step % STEPS_PER_FRAME == 0 {
            recording.frames.push(draw(renderer, &pet, &world, pointer));
        }
        pet.update(dt, &world);
        if recording.states.last() != Some(&pet.state) {
            recording.states.push(pet.state);
        }
        if done_at.is_none() && done(&pet, &recording.states) {
            done_at = Some(t);
        }
        if done_at.is_some_and(|at| t - at >= TAIL) {
            break;
        }
    }
    Ok(recording)
}

/// The pet chases the pointer, catches it, rides along and is shaken off.
fn cursor_demo(renderer: &mut Renderer) -> Result<Recording, String> {
    let (pet, mut world) = scene(60.0);
    let low = Vec2::new(190.0, WORLD_H - 98.0);
    let far = Vec2::new(330.0, WORLD_H - 98.0);
    let high = Vec2::new(330.0, WORLD_H - 175.0);
    world.cursor = low;
    let (mut chasing, mut caught, mut thrown) = (false, None, false);
    record(
        renderer,
        pet,
        world,
        true,
        move |t, pet, world| {
            if !chasing && t >= 0.5 {
                pet.command(Command::Chase, world);
                chasing = true;
            }
            if pet.state == State::Hold && caught.is_none() {
                caught = Some((t, world.cursor));
            }
            // Once the pet is flung off, the user switches the chase off again,
            // so it recovers instead of running straight back to the pointer.
            if pet.state == State::Thrown && !thrown {
                pet.command(Command::Chase, world);
                thrown = true;
            }
            if let Some((at, from)) = caught {
                let held = t - at;
                let left = Vec2::new(150.0, WORLD_H - 205.0);
                let middle = Vec2::new(265.0, WORLD_H - 165.0);
                world.cursor = if held < 1.4 {
                    mix(from, left, ease(held, 0.3, 1.4))
                } else if held < 2.6 {
                    mix(left, middle, ease(held, 1.4, 2.6))
                } else if !thrown {
                    let swing = 60.0 * ((held - 2.6) * 5.0 * std::f64::consts::TAU).sin();
                    Vec2::new(middle.x + swing, middle.y + swing * 0.15)
                } else {
                    world.cursor
                };
            } else {
                let ahead = mix(low, far, ease(t, 0.5, 1.5));
                world.cursor = mix(ahead, high, ease(t, 1.5, 2.0));
            }
        },
        |pet, states| states.contains(&State::Thrown) && pet.state == State::Idle && !pet.chase,
    )
}

/// The pointer picks the pet up, swings it in an arc and lets go, using the
/// same calls as the app's pointer handling.
fn throw_demo(renderer: &mut Renderer) -> Result<Recording, String> {
    const GRAB: f64 = 0.8;
    const SWING: f64 = 1.7;
    const RELEASE: f64 = 2.5;
    let (pet, mut world) = scene(140.0);
    let rest = Vec2::new(250.0, WORLD_H - 120.0);
    let grip = Vec2::new(140.0, WORLD_H - 40.0);
    let back = Vec2::new(90.0, WORLD_H - 110.0);
    let dip = Vec2::new(170.0, WORLD_H - 45.0);
    let end = Vec2::new(290.0, WORLD_H - 140.0);
    world.cursor = rest;
    let mut drag: Option<(Vec2, DragVelocity)> = None;
    let mut released = false;
    let mut rightward = false;
    let bounced = Rc::new(Cell::new(false));
    let hit = Rc::clone(&bounced);
    let start = Instant::now();
    let recording = record(
        renderer,
        pet,
        world,
        true,
        move |t, pet, world| {
            let now = start + Duration::from_secs_f64(t);
            if t < GRAB {
                world.cursor = mix(rest, grip, ease(t, 0.2, GRAB - 0.1));
                return;
            }
            if released {
                rightward |= pet.vel.x > 0.0;
                hit.set(hit.get() || (rightward && pet.vel.x < 0.0));
                // The hand drifts to a stop after letting go.
                let coast = 1.0 - ease(t, RELEASE, RELEASE + 0.3);
                world.cursor.x += 120.0 * coast / HZ;
                world.cursor.y -= 80.0 * coast / HZ;
                return;
            }
            let p = if t < SWING {
                mix(grip, back, ease(t, GRAB + 0.15, SWING))
            } else {
                // Quadratic curve with growing speed: a wind-up and a flick.
                let u = ((t - SWING) / (RELEASE - SWING)).min(1.0).powi(2);
                mix(mix(back, dip, u), mix(dip, end, u), u)
            };
            world.cursor = p;
            let (offset, samples) = drag.get_or_insert_with(|| {
                let mut samples = DragVelocity::default();
                samples.begin(now, p);
                (Vec2::new(pet.pos.x - p.x, pet.pos.y - p.y), samples)
            });
            if t < GRAB + 0.15 {
                return;
            }
            let velocity = samples.push(now, p);
            pet.drag_from_pointer(Vec2::new(p.x + offset.x, p.y + offset.y), p, velocity);
            if t >= RELEASE {
                pet.release_from_pointer(velocity);
                released = true;
            }
        },
        |pet, states| states.contains(&State::Land) && pet.state == State::Idle,
    )?;
    if !bounced.get() {
        return Err("the thrown pet did not bounce off the wall".into());
    }
    Ok(recording)
}

/// The pet is told to climb a window: it goes to the edge, climbs and stands on top.
fn climb_demo(renderer: &mut Renderer) -> Result<Recording, String> {
    let (pet, mut world) = scene(80.0);
    world.windows.push(WindowInfo {
        id: 1,
        rect: Rect::new(250.0, WORLD_H - 200.0, 230.0, 200.0),
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    let mut asked = false;
    record(
        renderer,
        pet,
        world,
        false,
        move |t, pet, world| {
            if !asked && t >= 0.8 {
                pet.command(Command::Climb, world);
                asked = true;
            }
        },
        |pet, states| states.contains(&State::Ledge) && pet.state == State::Idle,
    )
}

/// The user drags a window to and fro, and the pet on top of it surfs.
fn surf_demo(renderer: &mut Renderer) -> Result<Recording, String> {
    let rect = Rect::new(20.0, WORLD_H - 190.0, 210.0, 110.0);
    let (mut pet, mut world) = scene(rect.x + 95.0);
    pet.pos.y = rect.y - 2.0;
    pet.state = State::Fall;
    pet.auto_reactions = true;
    let grip = Vec2::new(rect.x + 185.0, rect.y + 14.0);
    let rest = Vec2::new(grip.x + 60.0, grip.y + 90.0);
    world.cursor = rest;
    world.windows.push(WindowInfo {
        id: 1,
        rect,
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    const START: f64 = 1.4;
    const STROKE: f64 = 1.5;
    const FAR: f64 = 270.0;
    let surfed = Rc::new(Cell::new(false));
    let seen = Rc::clone(&surfed);
    let recording = record(
        renderer,
        pet,
        world,
        true,
        move |t, pet, world| {
            let surfs = pet.watch.is_some_and(|w| matches!(w.1, Answer::Surf(_)));
            seen.set(seen.get() || pet.state == State::Watch && surfs);
            // There, back, there and back.
            let strokes = ((t - START) / STROKE).clamp(0.0, 4.0);
            let part = ease(strokes.fract(), 0.0, 1.0);
            let there = match strokes as usize {
                0 | 2 => part,
                1 | 3 => 1.0 - part,
                _ => 0.0,
            };
            world.windows[0].rect.x = rect.x + FAR * there;
            let hand = Vec2::new(grip.x + FAR * there, grip.y);
            let end = START + 4.0 * STROKE;
            world.cursor = if t < START {
                mix(rest, grip, ease(t, 0.3, START - 0.1))
            } else {
                mix(hand, rest, ease(t, end + 0.2, end + 0.9))
            };
        },
        |pet, states| states.contains(&State::Watch) && pet.state == State::Idle,
    )?;
    if !surfed.get() {
        return Err("the pet did not surf".into());
    }
    Ok(recording)
}

fn export(path: &Path, recording: &Recording, expected: &[State]) -> Result<(), String> {
    if recording.states != expected {
        return Err(format!(
            "{}: states {:?}, expected {expected:?}",
            path.display(),
            recording.states
        ));
    }
    // Nothing may touch the frame edges: a cropped pet would look like a bug.
    for (number, frame) in recording.frames.iter().enumerate() {
        let at = |x: usize, y: usize| frame.pixels[y * WIDTH + x];
        let rows = (0..WIDTH).flat_map(|x| [at(x, 0), at(x, HEIGHT - 1)]);
        let columns = (0..HEIGHT).flat_map(|y| [at(0, y), at(WIDTH - 1, y)]);
        if rows.chain(columns).any(|color| color != BACKGROUND) {
            return Err(format!(
                "{}: frame {number} touches the image edge",
                path.display()
            ));
        }
    }

    // One exact global palette: the flat pixel colors fit into 256.
    let mut index: HashMap<u32, u8> = HashMap::new();
    let mut palette_rgb = Vec::new();
    let mut indexed = Vec::with_capacity(recording.frames.len());
    for frame in &recording.frames {
        let mut pixels = Vec::with_capacity(frame.pixels.len());
        for &color in &frame.pixels {
            let rgb = color & 0x00FF_FFFF;
            let next = index.len();
            let slot = match index.get(&rgb) {
                Some(&slot) => slot,
                None => {
                    if next >= 256 {
                        return Err("more than 256 colors; refusing to quantize".into());
                    }
                    index.insert(rgb, next as u8);
                    palette_rgb.extend_from_slice(&[
                        (rgb >> 16) as u8,
                        (rgb >> 8) as u8,
                        rgb as u8,
                    ]);
                    next as u8
                }
            };
            pixels.push(slot);
        }
        indexed.push(pixels);
    }

    let file = File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = gif::Encoder::new(
        BufWriter::new(file),
        WIDTH as u16,
        HEIGHT as u16,
        &palette_rgb,
    )
    .map_err(|e| e.to_string())?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|e| e.to_string())?;
    for pixels in indexed {
        let mut frame = gif::Frame::from_indexed_pixels(WIDTH as u16, HEIGHT as u16, pixels, None);
        frame.delay = (100 / FPS) as u16;
        encoder.write_frame(&frame).map_err(|e| e.to_string())?;
    }
    println!(
        "{} frames, {:.2} s, {} colors, {:?} -> {}",
        recording.frames.len(),
        recording.frames.len() as f64 / FPS as f64,
        index.len(),
        recording.states,
        path.display()
    );
    Ok(())
}

fn main() -> Result<(), String> {
    use State::*;
    type Demo = fn(&mut Renderer) -> Result<Recording, String>;
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "docs/images".into());
    let names: Vec<String> = args.collect();
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new()?;

    let demos: [(&str, Demo, &[State]); 4] = [
        (
            "claude-cursor",
            cursor_demo,
            &[
                Idle, Chase, Jump, Land, Chase, Jump, Hold, Thrown, Land, Idle,
            ],
        ),
        ("claude-throw", throw_demo, &[Idle, Thrown, Land, Idle]),
        ("claude-climb", climb_demo, &[Idle, Run, Climb, Ledge, Idle]),
        ("claude-surf", surf_demo, &[Fall, Land, Idle, Watch, Idle]),
    ];
    for (name, demo, expected) in demos {
        if names.is_empty() || names.iter().any(|wanted| wanted == name) {
            let recording = demo(&mut renderer)?;
            export(&dir.join(name).with_extension("gif"), &recording, expected)?;
        }
    }
    Ok(())
}
