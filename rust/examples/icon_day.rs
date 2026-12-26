//! A pet among the icons of a real desktop, as `claude-mascot --desktop-probe`
//! tells where they are: places and kinds, no names. The icons are sketched.
//!
//! `cargo run --release --example icon_day -- PROBE.json OUTPUT.gif SIZE SECONDS [ask] [ID]`
//!     `ask`: the pet is asked for it at once, and again whenever it is done.
use claude_mascot::{
    engine::{Pet, Skin, State},
    render::{Canvas, Renderer, Shown, FEET_X, FEET_Y, WIDTH},
    Rect, Vec2, WindowInfo, World,
};
use std::fs;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HZ: usize = 240;
const RATE: usize = 12;
const VIEW: (usize, usize) = (420, 340);

fn number(value: &serde_json::Value, names: &[&str]) -> f64 {
    let found = names.iter().find_map(|name| value[*name].as_f64());
    found.unwrap_or(f64::NAN)
}

fn rect(value: &serde_json::Value) -> Rect {
    Rect::new(
        number(value, &["x", "left"]),
        number(value, &["y", "top"]),
        number(value, &["w", "width"]),
        number(value, &["h", "height"]),
    )
}

fn bar(stage: &mut Canvas, from: Vec2, x: f64, y: f64, w: f64, h: f64, color: u32) {
    let (x, y) = ((x - from.x) as i32, (y - from.y) as i32);
    for yy in y.max(0)..(y + h as i32).min(stage.height as i32) {
        for xx in x.max(0)..(x + w as i32).min(stage.width as i32) {
            stage.pixel(xx, yy, 0xFF00_0000 | color);
        }
    }
}

fn sketch(stage: &mut Canvas, from: Vec2, world: &World, icon: &WindowInfo) {
    let r = icon.rect;
    let k = world.icons.picture.unwrap_or(0.64 * r.w) / 48.0;
    let (x, y) = (r.x + r.w / 2.0, r.y + 2.0 * k);
    let mut part = |dx: f64, dy: f64, w: f64, h: f64, color| {
        bar(stage, from, x + dx * k, y + dy * k, w * k, h * k, color);
    };
    if world.icons.bin == Some(icon.id) {
        part(-19.0, 5.0, 38.0, 43.0, 0xC9D6DF);
        part(-22.0, 1.0, 44.0, 4.0, 0x9FB3C1);
        part(-8.0, 18.0, 16.0, 14.0, 0x4D8FD6);
    } else if world.icons.folders.contains(&icon.id) {
        part(-23.0, 3.0, 18.0, 6.0, 0xC98F2B);
        part(-23.0, 7.0, 46.0, 38.0, 0xF2BC4B);
    } else if world.icons.programs.contains(&icon.id) {
        part(-22.0, 1.0, 44.0, 44.0, 0x5B6CD9);
        part(-12.0, 11.0, 24.0, 24.0, 0xFFFFFF);
    } else {
        part(-17.0, 1.0, 34.0, 44.0, 0xE9EEF2);
    }
    part(-26.0, 52.0, 52.0, 3.0, 0xE6EEF3);
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [probe, output, size, seconds, rest @ ..] = &args[..] else {
        return Err("PROBE.json OUTPUT.gif SIZE SECONDS [ask] [ID]".into());
    };
    let probe: serde_json::Value = serde_json::from_slice(&fs::read(probe)?)?;
    let (size, seconds): (f64, f64) = (size.parse()?, seconds.parse()?);
    let ask = rest.iter().any(|a| a == "ask");
    let id = rest.iter().find_map(|a| a.parse().ok()).unwrap_or(1);
    let monitors = probe["displays"]["monitors"].as_array();
    let monitors = monitors.ok_or("no monitors")?;
    let mut world = World {
        work_areas: monitors.iter().map(|m| rect(&m["work"])).collect(),
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    world.icons.picture = probe["icon_kinds"]["picture"].as_f64();
    world.icons.bin_items = probe["icon_kinds"]["bin_items"].as_u64();
    for (i, value) in probe["rectangles"].as_array().unwrap().iter().enumerate() {
        let id = 100 + i;
        match value["kind"].as_str() {
            Some("bin") => world.icons.bin = Some(id),
            Some("folder") => world.icons.folders.push(id),
            Some("program") => world.icons.programs.push(id),
            _ => {}
        }
        world.windows.push(WindowInfo {
            id,
            rect: rect(value),
            title: String::new(),
            active: false,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: true,
        });
    }
    let area = world.work_areas[0];
    let mut p = Pet::new(
        id,
        Skin::Claude,
        Vec2::new(area.x + 0.25 * area.w, area.bottom()),
    );
    p.state = State::Idle;
    p.satisfaction = 80.0;
    p.set_size(size);
    let mut renderer = Renderer::new()?;
    let mut shown = Shown::default();
    let mut eye = p.pos;
    let (w, h) = (VIEW.0 as u16, VIEW.1 as u16);
    let mut encoder = gif::Encoder::new(fs::File::create(output)?, w, h, &[])?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    let (mut last, mut free) = (None, 0.0);
    for n in 0..(seconds * HZ as f64) as usize {
        let now = p.watch.filter(|_| p.state == State::Watch).map(|w| w.1);
        if now != last {
            if let Some(answer) = now {
                let under = world.windows.iter().position(|w| {
                    let r = w.rect;
                    (r.x..r.right()).contains(&p.pos.x)
                        && (r.y - 2.0..r.bottom()).contains(&p.pos.y)
                });
                println!(
                    "{:6.1} s  {answer:?} at icon {under:?}, feet {:.0},{:.0}, size {:.2} of {size}",
                    n as f64 / HZ as f64,
                    p.pos.x,
                    p.pos.y,
                    p.display_scale
                );
            }
            last = now;
        }
        free = if p.state == State::Idle {
            free + 1.0
        } else {
            0.0
        };
        if ask && free > 0.8 * HZ as f64 {
            println!(
                "{:6.1} s  asked: {}",
                n as f64 / HZ as f64,
                p.play_with_icon(&world)
            );
            free = 0.0;
        }
        p.set_size(size);
        p.update(1.0 / HZ as f64, &world);
        // The camera goes along softly.
        let up = Vec2::new(p.pos.x, p.pos.y - 40.0 * size);
        eye.x += (up.x - eye.x) * 0.03;
        eye.y += (up.y - eye.y) * 0.03;
        if n % (HZ / RATE) != 0 {
            continue;
        }
        let fit = |at: f64, long: usize, low: f64, high: f64| {
            (at - long as f64 / 2.0)
                .min(high - long as f64)
                .max(low)
                .round()
        };
        let from = Vec2::new(
            fit(eye.x, VIEW.0, area.x, area.right()),
            fit(eye.y, VIEW.1, area.y, area.bottom() + 24.0),
        );
        let mut stage = Canvas::new(VIEW.0, VIEW.1);
        stage.pixels.fill(0xFF1F_4E6B);
        bar(
            &mut stage,
            from,
            area.x,
            area.bottom(),
            area.w,
            40.0,
            0x14202B,
        );
        for icon in &world.windows {
            sketch(&mut stage, from, &world, icon);
        }
        renderer.repaint_fit(&mut shown, &p, true, size, p.fit());
        let wide = (WIDTH as f64 * size).round() as usize;
        let (left, top) = (
            (p.pos.x - FEET_X * size - from.x).round() as i32,
            (p.pos.y - FEET_Y * size - from.y).round() as i32,
        );
        for (i, &pixel) in shown.pixels().iter().enumerate() {
            if pixel >> 24 != 0 {
                stage.pixel(left + (i % wide) as i32, top + (i / wide) as i32, pixel);
            }
        }
        let mut rgba: Vec<u8> = stage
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
