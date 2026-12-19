//! Export the animated README hero from the real simulation and renderer.
//! Run from the repository root:
//! cargo run --release --manifest-path rust/Cargo.toml --example readme_hero -- docs/images
//!
//! Four Claudes wave, stretch, dance and look around, then build a tower through the
//! same `SocialCoordinator` and `ContactCoordinator` the app uses. The export
//! fails instead of writing a GIF if the tower does not form.
use claude_mascot::{
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    palette,
    render::{Canvas, Renderer, FEET_X, FEET_Y},
    social::{SocialCoordinator, SocialMotion},
    Rect, Vec2, World,
};
use std::{collections::HashMap, fs::File, io::BufWriter, path::Path};

const BACKGROUND: u32 = 0xFF252220;
const FLOOR: u32 = 0xFF5A4940;
/// Physics steps per second, as in the app.
const HZ: f64 = 240.0;
/// GIF frame rate; browsers clamp delays shorter than 2 cs.
const FPS: usize = 20;
const STEPS_PER_FRAME: usize = HZ as usize / FPS;
/// World area: pets stay inside it, so they stay inside the frame.
const WORLD_W: f64 = 360.0;
const WORLD_H: f64 = 600.0;
/// Nearest-neighbor upscale. The renderer draws 5 px cells, so 1.6 gives even 8 px cells.
const SCALE: f64 = 1.6;
/// Side margin so a pet standing at the world edge is drawn whole.
const MARGIN: f64 = 72.0;
const WIDTH: usize = 720;
const HEIGHT: usize = 680;
const FLOOR_Y: f64 = 650.0;
/// Earliest second of the tower request; it waits for the solo activities to end.
const SOLO: f64 = 2.0;
/// Seconds to hold the finished tower.
const HOLD: f64 = 2.5;
const LIMIT: f64 = 30.0;
const PETS: u64 = 4;

fn stamp(canvas: &mut Canvas, renderer: &mut Renderer, pet: &Pet) {
    let x = MARGIN + pet.pos.x * SCALE;
    let y = FLOOR_Y + (pet.pos.y - WORLD_H) * SCALE;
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

fn draw(renderer: &mut Renderer, pets: &[Pet]) -> Canvas {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    canvas.pixels.fill(BACKGROUND);
    canvas.rect(24.0, FLOOR_Y, WIDTH as f64 - 48.0, 2.0, FLOOR);
    for pet in pets {
        stamp(&mut canvas, renderer, pet);
    }
    canvas
}

fn main() -> Result<(), String> {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "docs/images".into());
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new()?;

    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, WORLD_W, WORLD_H)],
        ..World::default()
    };
    let mut pets: Vec<_> = (0..PETS)
        .map(|index| {
            let mut p = Pet::new(index + 1, Skin::Claude, Vec2::default());
            p.state = State::Idle;
            p.body_color = palette::distinct_color([0, 3, 4, 5][index as usize]);
            p.pos = Vec2::new(45.0 + index as f64 * 90.0, WORLD_H);
            p.facing = if index < 2 { 1.0 } else { -1.0 };
            p.auto_activities = false;
            p.auto_reactions = false;
            p
        })
        .collect();
    let solo = [
        Command::Wave,
        Command::Stretch,
        Command::Dance,
        Command::LookAround,
    ];
    for (pet, command) in pets.iter_mut().zip(solo) {
        pet.command(command, &world);
    }

    let mut social = SocialCoordinator::new();
    social.frequency = 0;
    let mut contacts = ContactCoordinator::new();
    let mut frames = Vec::new();
    let mut requested = false;
    let mut built_at = None;
    let dt = 1.0 / HZ;
    let mut step = 0usize;
    loop {
        let t = step as f64 * dt;
        if t > LIMIT {
            for p in &pets {
                eprintln!("pet {}: {:?} {:?}", p.id, p.state, p.bubble);
            }
            return Err("Four-pet tower did not form; refusing to export the GIF".into());
        }
        // The tower starts once every solo activity has finished on its own.
        if !requested && t >= SOLO && pets.iter().all(|p| p.state == State::Idle) {
            social.request_tower(Some(1));
            requested = true;
        }
        if step.is_multiple_of(STEPS_PER_FRAME) {
            frames.push(draw(&mut renderer, &pets));
        }
        for p in &mut pets {
            p.update(dt, &world);
        }
        contacts.update(dt, pets.iter_mut(), &world);
        social.update(dt, pets.iter_mut(), &world);
        let perched = pets
            .iter()
            .filter(|p| matches!(p.social_motion, Some(SocialMotion::Perch { .. })))
            .count();
        if built_at.is_none() && perched == PETS as usize - 1 {
            built_at = Some(t);
        }
        if built_at.is_some_and(|at| t - at >= HOLD) {
            break;
        }
        step += 1;
    }

    // Nothing may touch the frame edges: a cropped pet would look like a bug.
    for (number, frame) in frames.iter().enumerate() {
        let at = |x: usize, y: usize| frame.pixels[y * WIDTH + x];
        let rows = (0..WIDTH).flat_map(|x| [at(x, 0), at(x, HEIGHT - 1)]);
        let columns = (0..HEIGHT).flat_map(|y| [at(0, y), at(WIDTH - 1, y)]);
        if rows.chain(columns).any(|color| color != BACKGROUND) {
            return Err(format!("frame {number} touches the image edge"));
        }
    }

    // One exact global palette: the renderer's flat pixel colors fit into 256.
    let mut index: HashMap<u32, u8> = HashMap::new();
    let mut palette_rgb = Vec::new();
    let mut indexed = Vec::with_capacity(frames.len());
    for frame in &frames {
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

    let path = dir.join("claude-hero.gif");
    let file = File::create(&path).map_err(|e| e.to_string())?;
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
        "{} frames, {} colors, tower after {:.1} s -> {}",
        frames.len(),
        index.len(),
        built_at.unwrap_or_default(),
        path.display()
    );
    Ok(())
}
