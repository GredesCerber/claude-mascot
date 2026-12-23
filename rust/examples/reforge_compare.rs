//! Before/after GIFs of the animation reforge, from the real simulation.
//!
//! `cargo run --release --example reforge_compare -- OUTPUT [CLIP ...]`
//! One simulated pet, drawn by the 0.17.1 code (left) and by the rig (right):
//! large at 3x, and at real size on a light and a dark desktop. Extra clips
//! show 75% and 200% scale and the four idle temperaments.
use claude_mascot::{
    activities::CATALOG,
    engine::{Command, Pet, Skin, State},
    render::{Canvas, Renderer, FEET_X, FEET_Y},
    Rect, Vec2, World,
};
use fontdue::{Font, FontSettings};
use std::{collections::HashMap, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIGHT: u32 = 0xEFEAE0;
const DARK: u32 = 0x22262E;
const FLOOR: f64 = 1040.0;
const STEP: f64 = 1.0 / 240.0;
/// Simulation steps per picture: 48 pictures a second, played at 50.
const EVERY: usize = 5;

struct Image {
    w: usize,
    h: usize,
    rgb: Vec<u32>,
}
impl Image {
    fn new(w: usize, h: usize, color: u32) -> Self {
        Self {
            w,
            h,
            rgb: vec![color; w * h],
        }
    }
    fn put(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.rgb[y as usize * self.w + x as usize] = color;
        }
    }
    fn over(&mut self, x: i32, y: i32, premultiplied: u32) {
        let a = premultiplied >> 24;
        if a == 0 || x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let d = &mut self.rgb[y as usize * self.w + x as usize];
        let mix = |s: u32| ((premultiplied >> s) & 255) + ((*d >> s) & 255) * (255 - a) / 255;
        *d = mix(16) << 16 | mix(8) << 8 | mix(0);
    }
    fn paste(&mut self, from: &Image, x: usize, y: usize, zoom: usize) {
        for yy in 0..from.h * zoom {
            for xx in 0..from.w * zoom {
                self.put(
                    (x + xx) as i32,
                    (y + yy) as i32,
                    from.rgb[yy / zoom * from.w + xx / zoom],
                );
            }
        }
    }
    fn text(&mut self, font: &Font, text: &str, x: i32, y: i32, size: f32, color: u32) {
        let mut x = x as f32;
        for ch in text.chars() {
            let (m, coverage) = font.rasterize(ch, size);
            for yy in 0..m.height {
                for xx in 0..m.width {
                    // Few shades: the picture shares one GIF palette.
                    let a = u32::from(coverage[yy * m.width + xx]) / 43 * 51;
                    let part = |s: u32| ((color >> s) & 255) * a / 255;
                    self.over(
                        x as i32 + m.xmin + xx as i32,
                        y - m.ymin - m.height as i32 + yy as i32,
                        a << 24 | part(16) << 16 | part(8) << 8 | part(0),
                    );
                }
            }
            x += m.advance_width;
        }
    }
}

/// Part of the desktop around the pet, placed as the application places it.
fn view(
    frame: &Canvas,
    p: &Pet,
    (clip, window): (&Clip, Option<Rect>),
    size: (usize, usize),
    back: u32,
) -> Image {
    let camera = camera(clip, p);
    let mut out = Image::new(size.0, size.1, back);
    let (left, top) = (camera.0 - size.0 as i32 / 2, camera.1 - size.1 as i32);
    let line = if back == DARK { 0x3C424D } else { 0xD3CCBE };
    // Marks every 20 px, on the floor and in the air, show any sliding.
    for x in 0..size.0 as i32 {
        for y in 0..size.1 as i32 {
            let (wx, wy) = (left + x, top + y);
            if wy == FLOOR as i32
                || (wx.rem_euclid(20) == 0 && (1..5).contains(&(wy - FLOOR as i32)))
                || (wy < FLOOR as i32 - 100
                    && wy.rem_euclid(50) == 0
                    && !(16..size.0 as i32 - 16).contains(&x))
            {
                out.put(x, y, line);
            }
        }
    }
    if let Some(r) = window {
        let (fill, bar) = if back == DARK {
            (0x333A47, 0x4A5466)
        } else {
            (0xFBF9F4, 0xC9D3DD)
        };
        for y in r.y as i32..r.bottom() as i32 {
            for x in r.x as i32..r.right() as i32 {
                let color = if y < r.y as i32 + 12 { bar } else { fill };
                out.put(x - left, y - top, color);
            }
        }
    }
    let scale = p.display_scale;
    let x0 = (p.pos.x - FEET_X * scale).round() as i32 - left;
    let y0 = (p.pos.y - FEET_Y * scale).round() as i32 - top;
    for y in 0..frame.height {
        for x in 0..frame.width {
            out.over(
                x0 + x as i32,
                y0 + y as i32,
                frame.pixels[y * frame.width + x],
            );
        }
    }
    out
}

struct Gif {
    encoder: gif::Encoder<fs::File>,
    size: (usize, usize),
}
impl Gif {
    fn new(path: &Path, size: (usize, usize)) -> Result<Self> {
        let mut encoder =
            gif::Encoder::new(fs::File::create(path)?, size.0 as u16, size.1 as u16, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        Ok(Self { encoder, size })
    }
    fn push(&mut self, image: &Image) -> Result<()> {
        assert_eq!((image.w, image.h), self.size);
        let mut index: HashMap<u32, u8> = HashMap::new();
        let mut palette = Vec::new();
        let mut pixels = Vec::with_capacity(image.rgb.len());
        for &color in &image.rgb {
            let known = index.get(&color).copied().unwrap_or_else(|| {
                if palette.len() < 256 * 3 {
                    let i = (palette.len() / 3) as u8;
                    palette.extend([(color >> 16) as u8, (color >> 8) as u8, color as u8]);
                    index.insert(color, i);
                    return i;
                }
                // Only faded edges get here: take the nearest known color.
                let far = |c: &[u8]| {
                    let d = |i: usize, s: u32| i32::from(c[i]) - ((color >> s) & 255) as i32;
                    d(0, 16).pow(2) + d(1, 8).pow(2) + d(2, 0).pow(2)
                };
                let i = palette
                    .chunks(3)
                    .enumerate()
                    .min_by_key(|(_, c)| far(c))
                    .map_or(0, |(i, _)| i as u8);
                index.insert(color, i);
                i
            });
            pixels.push(known);
        }
        let mut frame =
            gif::Frame::from_palette_pixels(image.w as u16, image.h as u16, pixels, palette, None);
        frame.delay = 2;
        self.encoder.write_frame(&frame)?;
        Ok(())
    }
}

#[derive(Clone)]
struct Clip {
    name: &'static str,
    seconds: f64,
    /// Visible desktop in pixels.
    size: (usize, usize),
    area: Rect,
    start: Vec2,
    /// Keep the pet in the middle; otherwise the camera stands still.
    follow: bool,
    /// A window on the desktop to climb.
    window: Option<Rect>,
    script: fn(usize, &mut Pet, &mut World),
}

fn batch(clip: &str) -> &'static str {
    match clip.split('-').next().unwrap_or(clip) {
        "idle" | "walk" | "jump" | "fall" | "hold" | "coffee" => "b1",
        "sit" | "bench" | "sleep" | "nap" | "dance" | "wave" | "laptop" | "land" | "stretch"
        | "wake" | "look" | "peek" | "happy" => "b3",
        "salto" | "vault" | "pull" | "clumsy" | "low" | "route" => "b2-climb",
        _ => "b2",
    }
}

fn quiet_pet(id: u64, at: Vec2) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, at);
    p.state = State::Idle;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.frequencies.speech = 0;
    p
}

fn at(tick: usize, seconds: f64) -> bool {
    tick == (seconds * 240.0).round() as usize
}

fn desktop_window(rect: Rect) -> claude_mascot::WindowInfo {
    claude_mascot::WindowInfo {
        id: 7,
        rect,
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }
}

fn walking(p: &Pet) -> bool {
    p.state == State::Walk
}

/// One command half a second in.
fn order(tick: usize, p: &mut Pet, w: &World, command: Command) {
    if at(tick, 0.5) {
        p.command(command, w);
    }
}

/// Fast asleep at the start, woken by the returning user half a second in.
fn doze(tick: usize, p: &mut Pet, w: &mut World) {
    if tick == 0 {
        w.idle_seconds = 900.0;
        for _ in 0..1000 {
            p.update(STEP, w);
        }
        (p.auto_activities, p.activity_intensity) = (true, 1);
    } else if at(tick, 0.5) {
        w.idle_seconds = 0.0;
    } else if at(tick, 0.6) {
        p.auto_activities = false;
    }
}

/// At the corner of a window with a film, as the engine places the pet.
fn watch(tick: usize, p: &mut Pet, w: &mut World) {
    if tick == 0 {
        p.surface = Some(0);
        w.video_window = Some(7);
    } else if at(tick, 0.5) {
        p.state = State::Peek;
        p.state_time = 0.0;
    }
}

/// Idle for a while: what each temperament does every third time.
fn habit(tick: usize, p: &mut Pet, w: &mut World) {
    if tick == 0 {
        let span = [111.0, 85.0, 144.0, 67.0][p.id as usize - 1];
        p.time = (2.0 * span - 17.0 * (p.id as f64 - 1.0)) / 12.0 - 1.4;
        for _ in 0..360 {
            p.update(STEP, w);
        }
    }
}

fn topple(tick: usize, p: &mut Pet) {
    if tick == 0 {
        p.state = State::Fall;
        p.pos.y -= 340.0;
    }
}

fn climb_script(tick: usize, p: &mut Pet, w: &mut World) {
    if at(tick, 0.3) {
        p.command(Command::Climb, w);
    }
}

fn clips() -> Vec<Clip> {
    let wide = Rect::new(0.0, 0.0, 1920.0, FLOOR);
    let climb = Clip {
        name: "climb",
        seconds: 6.0,
        size: (200, 310),
        area: wide,
        start: Vec2::new(1000.0, FLOOR),
        follow: false,
        window: Some(Rect::new(600.0, 850.0, 350.0, 190.0)),
        script: climb_script,
    };
    let solo = Clip {
        name: "solo",
        seconds: 3.0,
        size: (150, 130),
        area: wide,
        start: Vec2::new(960.0, FLOOR),
        follow: false,
        window: None,
        script: |_, _, _| {},
    };
    let act = |name, seconds, script| Clip {
        name,
        seconds,
        script,
        size: (if seconds > 6.0 { 190 } else { 150 }, 130),
        ..solo.clone()
    };
    vec![
        act("dance-groove", 4.0, |tick, p, w| {
            p.show_variant(Some(0));
            order(tick, p, w, Command::Dance);
        }),
        act("dance-robot", 4.0, |tick, p, w| {
            p.show_variant(Some(1));
            order(tick, p, w, Command::Dance);
        }),
        act("dance-disco", 4.0, |tick, p, w| {
            p.show_variant(Some(2));
            order(tick, p, w, Command::Dance);
        }),
        act("wave-friendly", 3.0, |tick, p, w| {
            p.show_variant(Some(0));
            order(tick, p, w, Command::Wave);
        }),
        act("wave-shy", 3.0, |tick, p, w| {
            p.show_variant(Some(1));
            order(tick, p, w, Command::Wave);
        }),
        act("wave-excited", 3.0, |tick, p, w| {
            p.show_variant(Some(2));
            order(tick, p, w, Command::Wave);
        }),
        act("laptop-quiet", 11.2, |tick, p, w| {
            p.show_variant(Some(0));
            order(tick, p, w, Command::Laptop);
        }),
        act("laptop-stuck", 11.2, |tick, p, w| {
            p.show_variant(Some(1));
            order(tick, p, w, Command::Laptop);
        }),
        act("laptop-triumph", 11.2, |tick, p, w| {
            p.show_variant(Some(2));
            order(tick, p, w, Command::Laptop);
        }),
        act("stretch-ceiling", 3.6, |tick, p, w| {
            p.show_variant(Some(0));
            order(tick, p, w, Command::Stretch);
        }),
        act("stretch-cat", 3.6, |tick, p, w| {
            p.show_variant(Some(1));
            order(tick, p, w, Command::Stretch);
        }),
        act("stretch-neck", 3.6, |tick, p, w| {
            p.show_variant(Some(2));
            order(tick, p, w, Command::Stretch);
        }),
        act("wake-sleepy", 4.4, |tick, p, w| {
            p.show_variant(Some(0));
            doze(tick, p, w);
        }),
        act("wake-startled", 4.4, |tick, p, w| {
            p.show_variant(Some(1));
            doze(tick, p, w);
        }),
        act("wake-lazy", 4.4, |tick, p, w| {
            p.show_variant(Some(2));
            doze(tick, p, w);
        }),
        act("look-curious", 3.0, |tick, p, w| {
            p.show_variant(Some(0));
            order(tick, p, w, Command::LookAround);
        }),
        act("look-sailor", 3.0, |tick, p, w| {
            p.show_variant(Some(1));
            order(tick, p, w, Command::LookAround);
        }),
        act("look-watched", 3.0, |tick, p, w| {
            p.show_variant(Some(2));
            order(tick, p, w, Command::LookAround);
        }),
        act("happy-melt", 2.2, |tick, p, _| {
            p.show_variant(Some(0));
            if at(tick, 0.5) {
                p.pet();
            }
        }),
        act("happy-jump", 2.2, |tick, p, _| {
            p.show_variant(Some(1));
            if at(tick, 0.5) {
                p.pet();
            }
        }),
        act("happy-drum", 2.2, |tick, p, _| {
            p.show_variant(Some(2));
            if at(tick, 0.5) {
                p.pet();
            }
        }),
        Clip {
            window: Some(Rect::new(984.0, FLOOR - 60.0, 260.0, 60.0)),
            start: Vec2::new(960.0, FLOOR - 60.0),
            ..act("peek-front", 9.2, |tick, p, w| {
                p.show_variant(Some(0));
                watch(tick, p, w);
            })
        },
        Clip {
            window: Some(Rect::new(676.0, FLOOR - 60.0, 260.0, 60.0)),
            start: Vec2::new(960.0, FLOOR - 60.0),
            ..act("peek-secret", 9.2, |tick, p, w| {
                p.show_variant(Some(1));
                watch(tick, p, w);
            })
        },
        act("laptop-away", 6.4, |tick, p, w| {
            // Called away twice, facing the other way: a walk, and a jump.
            if tick == 0 {
                p.facing = -1.0;
            }
            p.show_variant(Some(1));
            order(tick, p, w, Command::Laptop);
            if at(tick, 2.6) {
                p.state = State::Walk;
                p.state_time = 0.0;
            } else if at(tick, 3.4) {
                p.command(Command::Laptop, w);
            } else if at(tick, 5.2) {
                p.jump();
            }
        }),
        act("idle-habits", 3.4, habit),
        act("land-soft", 2.4, |tick, p, _| {
            p.show_variant(Some(0));
            topple(tick, p);
        }),
        act("land-heavy", 2.4, |tick, p, _| {
            p.show_variant(Some(1));
            topple(tick, p);
        }),
        act("land-rubber", 2.4, |tick, p, _| {
            p.show_variant(Some(2));
            topple(tick, p);
        }),
        Clip {
            name: "idle",
            seconds: 6.0,
            size: (150, 110),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: None,
            script: |_, _, _| {},
        },
        Clip {
            name: "walk",
            seconds: 8.0,
            size: (180, 100),
            // A narrow desktop: the pet turns at its walls by itself.
            area: Rect::new(900.0, 0.0, 130.0, FLOOR),
            start: Vec2::new(935.0, FLOOR),
            follow: true,
            window: None,
            script: |tick, p, w| {
                let go = (0.4..5.2).contains(&(tick as f64 / 240.0))
                    || (6.2..7.4).contains(&(tick as f64 / 240.0));
                if go && !walking(p) {
                    p.state = State::Walk;
                    p.state_time = 0.0;
                } else if !go && walking(p) {
                    p.command(Command::Wander, w);
                }
            },
        },
        Clip {
            name: "jump",
            seconds: 2.4,
            size: (170, 210),
            area: wide,
            start: Vec2::new(930.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, _| {
                if at(tick, 0.7) {
                    p.jump();
                }
            },
        },
        Clip {
            name: "fall",
            seconds: 2.4,
            size: (170, 180),
            area: wide,
            start: Vec2::new(960.0, FLOOR - 340.0),
            follow: true,
            window: None,
            script: |tick, p, _| {
                if tick == 0 {
                    p.state = State::Fall;
                    p.vel = Vec2::new(40.0, 0.0);
                }
            },
        },
        Clip {
            name: "hold",
            seconds: 7.5,
            size: (260, 190),
            area: wide,
            start: Vec2::new(860.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                let t = tick as f64 / 240.0;
                let ease = |a: f64, b: f64| {
                    let t = ((t - a) / (b - a)).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                // Catch, a glide to the side, a rest, then a slow swing.
                let swing = ease(4.0, 4.2) * (1.0 - ease(5.6, 5.8));
                let host = (t * 60.0).floor() / 60.0;
                w.cursor = Vec2::new(
                    930.0 + 90.0 * ease(2.0, 2.6) - 60.0 * ease(3.4, 4.0)
                        + 26.0 * swing * ((host - 4.0) * 7.0).sin(),
                    FLOOR - 118.0 - 22.0 * ease(2.0, 2.6),
                );
                if at(tick, 0.4) || at(tick, 6.4) {
                    p.command(Command::Chase, w);
                }
            },
        },
        Clip {
            name: "coffee",
            seconds: 4.6,
            size: (160, 150),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                if at(tick, 0.5) {
                    p.command(Command::Activity(CATALOG[1].id), w);
                    p.bubble = None;
                }
            },
        },
        Clip {
            name: "run",
            seconds: 5.0,
            size: (180, 100),
            area: Rect::new(500.0, 0.0, 600.0, FLOOR),
            start: Vec2::new(620.0, FLOOR),
            follow: true,
            window: None,
            script: |tick, p, _| {
                // Two runs with a stop, the second one the other way.
                let t = tick as f64 / 240.0;
                let go = (0.4..2.0).contains(&t) || (3.0..4.1).contains(&t);
                if go && p.state != State::Run {
                    p.facing = if t < 2.5 { 1.0 } else { -1.0 };
                    p.state = State::Run;
                    p.state_time = 0.0;
                } else if !go && p.state == State::Run {
                    p.state = State::Idle;
                    p.state_time = 0.0;
                }
            },
        },
        Clip {
            name: "chase",
            seconds: 6.0,
            size: (180, 110),
            area: wide,
            start: Vec2::new(620.0, FLOOR),
            follow: true,
            window: None,
            script: |tick, p, w| {
                // Runs after the pointer, turns on the spot, waits under it,
                // then follows it in small steps.
                let t = tick as f64 / 240.0;
                w.cursor = Vec2::new(
                    match t {
                        t if t < 1.6 => 900.0,
                        t if t < 3.0 => 640.0,
                        t => 640.0 + 40.0 * (t - 4.2).clamp(0.0, 1.0),
                    },
                    if t < 0.4 { -5000.0 } else { FLOOR - 12.0 },
                );
                if at(tick, 0.4) {
                    p.command(Command::Chase, w);
                }
            },
        },
        Clip {
            name: "drag",
            seconds: 7.0,
            size: (260, 200),
            area: wide,
            start: Vec2::new(900.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, _| {
                // Picked up by the head, swung, held; then once more by the
                // side; put down gently both times.
                let t = tick as f64 / 240.0;
                let (from, grip) = if t < 4.0 {
                    (0.5, Vec2::new(4.0, -52.0))
                } else {
                    (4.5, Vec2::new(27.0, -42.0))
                };
                let feet = |t: f64| {
                    let ease = |a: f64, b: f64| {
                        let t = ((t - a) / (b - a)).clamp(0.0, 1.0);
                        t * t * (3.0 - 2.0 * t)
                    };
                    if t < 4.0 {
                        Vec2::new(
                            900.0 + 110.0 * ease(1.0, 1.35) - 70.0 * ease(1.9, 2.2),
                            FLOOR - 90.0 * ease(0.5, 0.8) + 72.0 * ease(3.1, 3.4),
                        )
                    } else {
                        Vec2::new(940.0 + 40.0 * ease(5.0, 5.3), FLOOR - 80.0 * ease(4.5, 4.8))
                    }
                };
                let held = (0.5..3.5).contains(&t) || (4.5..6.2).contains(&t);
                if held && tick % 4 == 0 {
                    let (now, old) = (feet(t), feet((t - 1.0 / 30.0).max(from)));
                    p.drag_from_pointer(
                        now,
                        Vec2::new(now.x + grip.x, now.y + grip.y),
                        Vec2::new((now.x - old.x) * 30.0, (now.y - old.y) * 30.0),
                    );
                } else if !held && p.dragging {
                    p.release_from_pointer(Vec2::default());
                }
            },
        },
        Clip {
            name: "throw",
            seconds: 6.5,
            size: (300, 230),
            area: Rect::new(700.0, 0.0, 520.0, FLOOR),
            start: Vec2::new(800.0, FLOOR),
            follow: true,
            window: None,
            script: |tick, p, _| {
                // A toss, then a hard throw that rolls over and ends dizzy.
                let t = tick as f64 / 240.0;
                for (from, to, up, throw) in [
                    (0.3, 0.6, 60.0, Vec2::new(420.0, -560.0)),
                    (2.6, 2.9, 160.0, Vec2::new(-700.0, -1150.0)),
                ] {
                    if at(tick, from) {
                        p.drag_from_pointer(
                            p.pos,
                            Vec2::new(p.pos.x, p.pos.y - 45.0),
                            Vec2::default(),
                        );
                    } else if (from..to).contains(&t) && tick % 4 == 0 && p.dragging {
                        let step = Vec2::new(throw.x * 0.02, -up / 18.0);
                        let now = Vec2::new(p.pos.x + step.x * 0.3, p.pos.y + step.y);
                        p.drag_from_pointer(
                            now,
                            Vec2::new(now.x, now.y - 45.0),
                            Vec2::new(step.x * 60.0, step.y * 60.0),
                        );
                    } else if at(tick, to) {
                        p.release_from_pointer(throw);
                    }
                }
            },
        },
        climb.clone(),
        Clip {
            name: "salto",
            script: |tick, p, w| {
                p.show_variant(Some(0));
                climb_script(tick, p, w);
            },
            ..climb.clone()
        },
        Clip {
            name: "vault",
            script: |tick, p, w| {
                p.show_variant(Some(1));
                climb_script(tick, p, w);
            },
            ..climb.clone()
        },
        Clip {
            name: "pull",
            script: |tick, p, w| {
                p.show_variant(Some(2));
                climb_script(tick, p, w);
            },
            ..climb.clone()
        },
        Clip {
            name: "clumsy",
            script: |tick, p, w| {
                p.show_variant(Some(3));
                climb_script(tick, p, w);
            },
            ..climb.clone()
        },
        Clip {
            name: "low",
            seconds: 3.5,
            size: (200, 130),
            // Its rim is below the raised hands.
            window: Some(Rect::new(600.0, FLOOR - 45.0, 350.0, 80.0)),
            ..climb.clone()
        },
        Clip {
            name: "route",
            seconds: 7.5,
            size: (200, 340),
            window: Some(Rect::new(600.0, FLOOR - 220.0, 350.0, 220.0)),
            script: |tick, p, w| {
                if tick > 0 {
                    return;
                }
                // It goes exploring by itself: shown from the side it is on.
                p.auto_activities = true;
                p.activity_intensity = 100;
                p.frequencies.exploration = 100;
                p.frequencies.wandering = 100;
                let on_the_right =
                    |p: &Pet| p.state == State::Climb && !p.climb_front && p.facing > 0.0;
                for _ in 0..5_000_000 {
                    p.update(STEP, w);
                    if on_the_right(p) {
                        break;
                    }
                }
                p.frequencies.wandering = 0;
            },
            ..climb.clone()
        },
        Clip {
            name: "face",
            seconds: 5.0,
            size: (200, 270),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: Some(Rect::new(870.0, 850.0, 180.0, 190.0)),
            script: |tick, p, _| {
                if at(tick, 0.3) {
                    // The face of a window is climbed on exploring routes only.
                    p.surface = Some(0);
                    p.climb_front = true;
                    p.state = State::Climb;
                    p.state_time = 0.0;
                }
            },
        },
        Clip {
            name: "balance",
            seconds: 4.4,
            size: (220, 110),
            area: wide,
            start: Vec2::new(960.0, FLOOR - 40.0),
            follow: false,
            window: Some(Rect::new(700.0, FLOOR - 40.0, 520.0, 40.0)),
            script: |tick, p, w| {
                p.auto_reactions = true;
                if tick == 0 {
                    p.surface = Some(0);
                }
                // The user pulls the window: a nudge, a push, a jerk.
                let t = tick as f64 / 240.0;
                if tick % 6 == 0 {
                    for (from, to, step) in [(0.4, 0.6, 2.5), (1.6, 1.8, -7.0), (3.0, 3.12, 20.0)] {
                        if (from..to).contains(&t) {
                            w.windows[0].rect.x += step;
                        }
                    }
                    w.windows_sampled_at = Some(
                        std::time::Instant::now() + std::time::Duration::from_secs_f64(1.0 + t),
                    );
                }
            },
        },
        Clip {
            name: "sit",
            seconds: 9.0,
            size: (150, 100),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                if at(tick, 0.4) {
                    p.command(Command::Sit, w);
                } else if at(tick, 7.8) {
                    p.command(Command::Wander, w);
                }
            },
        },
        Clip {
            name: "bench",
            seconds: 9.0,
            size: (180, 140),
            area: wide,
            start: Vec2::new(960.0, FLOOR - 50.0),
            follow: false,
            window: Some(Rect::new(880.0, FLOOR - 50.0, 240.0, 50.0)),
            script: |tick, p, w| {
                if tick == 0 {
                    p.surface = Some(0);
                }
                if at(tick, 0.4) {
                    p.command(Command::Sit, w);
                } else if at(tick, 7.8) {
                    p.command(Command::Wander, w);
                }
            },
        },
        Clip {
            name: "sleep",
            seconds: 11.5,
            size: (170, 130),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                // The user leaves and comes back: a natural sleep.
                let away = (0.4..9.6).contains(&(tick as f64 / 240.0));
                w.idle_seconds = if away { 900.0 } else { 0.0 };
                if at(tick, 9.6) {
                    (p.auto_activities, p.activity_intensity) = (true, 1);
                }
                if at(tick, 10.7) {
                    p.auto_activities = false;
                }
            },
        },
        Clip {
            name: "nap",
            seconds: 9.0,
            size: (170, 130),
            area: wide,
            start: Vec2::new(960.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                // From the seat into sleep, back into the seat, up.
                for (seconds, command) in [
                    (0.3, Command::Sit),
                    (1.8, Command::Sleep),
                    (5.0, Command::Sit),
                    (6.4, Command::Sleep),
                    (6.9, Command::Sit),
                    (7.6, Command::Wander),
                ] {
                    if at(tick, seconds) {
                        p.command(command, w);
                    }
                }
            },
        },
        Clip {
            name: "drop",
            seconds: 5.0,
            size: (180, 150),
            area: wide,
            start: Vec2::new(940.0, FLOOR),
            follow: false,
            window: None,
            script: |tick, p, w| {
                // Coffee and an old scene, both interrupted.
                if at(tick, 0.2) {
                    p.command(Command::Activity(CATALOG[1].id), w);
                } else if at(tick, 1.6) {
                    p.command(Command::Wander, w);
                } else if at(tick, 3.2) {
                    p.command(Command::Activity(CATALOG[21].id), w);
                } else if at(tick, 4.2) {
                    p.command(Command::Wander, w);
                }
            },
        },
    ]
}

/// Run a script and hand over the pet at every picture.
fn play(
    clip: &Clip,
    id: u64,
    scale: f64,
    mut show: impl FnMut(&Pet, Option<Rect>) -> Result<()>,
) -> Result<()> {
    let mut world = World {
        work_areas: vec![clip.area],
        cursor: Vec2::new(-5000.0, -5000.0),
        windows: clip.window.map(desktop_window).into_iter().collect(),
        ..World::default()
    };
    let mut pet = quiet_pet(id, clip.start);
    pet.display_scale = scale;
    for tick in 0..(clip.seconds * 240.0) as usize {
        (clip.script)(tick, &mut pet, &mut world);
        pet.update(STEP, &world);
        pet.bubble = None;
        if tick % EVERY == 0 {
            show(&pet, world.windows.first().map(|w| w.rect))?;
        }
    }
    Ok(())
}

fn camera(clip: &Clip, p: &Pet) -> (i32, i32) {
    let floor = FLOOR as i32 + 8;
    if clip.follow {
        let room = clip.size.1 as i32 - 70;
        (
            p.pos.x.round() as i32,
            floor.min(p.pos.y.round() as i32 + room / 2 + 8),
        )
    } else {
        (960, floor)
    }
}

fn compare(clip: &Clip, out: &Path, font: &Font, renderers: &mut [Renderer; 2]) -> Result<()> {
    let (w, h) = clip.size;
    let head = 56;
    let panel = (w * 3 + w, head + (h * 3).max(h * 2 + 40));
    let mut gif = Gif::new(
        &out.join(format!("{}-{}.gif", batch(clip.name), clip.name)),
        (panel.0 * 2, panel.1),
    )?;
    play(clip, 1, 1.0, |p, window| {
        let mut sheet = Image::new(panel.0 * 2, panel.1, LIGHT);
        for (i, renderer) in renderers.iter_mut().enumerate() {
            let left = i * panel.0;
            let frame = renderer.frame_scaled(p, false, 1.0);
            let light = view(frame, p, (clip, window), clip.size, LIGHT);
            let dark = view(frame, p, (clip, window), clip.size, DARK);
            sheet.paste(&light, left, head, 3);
            sheet.paste(&light, left + w * 3, head, 1);
            sheet.paste(&dark, left + w * 3, head + h, 1);
            let title = ["Сейчас (0.17.1)", "Новая анимация"][i];
            sheet.text(font, title, left as i32 + 12, 34, 22.0, 0x241B1B);
        }
        for y in 0..panel.1 {
            sheet.put(panel.0 as i32, y as i32, 0xD3CCBE);
        }
        gif.push(&sheet)
    })
}

/// One pet per panel at the given scales: old above, new below.
fn scales(clip: &Clip, out: &Path, font: &Font, renderers: &mut [Renderer; 2]) -> Result<()> {
    let mut runs: Vec<Vec<Pet>> = Vec::new();
    for scale in [0.75_f64, 2.0] {
        let mut pets = Vec::new();
        // A big pet needs a wider room between the same two walls.
        let mut clip = clip.clone();
        clip.area.w *= scale.max(1.0) * 1.3;
        play(&clip, 1, scale, |p, _| {
            pets.push(p.clone());
            Ok(())
        })?;
        runs.push(pets);
    }
    let size = (clip.size.0 * 2, clip.size.1 * 2);
    let mut gif = Gif::new(
        &out.join(format!("{}-scales-{}.gif", batch(clip.name), clip.name)),
        (size.0 * 2, size.1 * 2),
    )?;
    for n in 0..runs[0].len() {
        let mut sheet = Image::new(size.0 * 2, size.1 * 2, LIGHT);
        for (row, renderer) in renderers.iter_mut().enumerate() {
            for (column, run) in runs.iter().enumerate() {
                let p = &run[n];
                let frame = renderer.frame_scaled(p, false, p.display_scale);
                let back = if column == 0 { LIGHT } else { DARK };
                let picture = view(frame, p, (clip, None), size, back);
                let corner = (column * size.0, row * size.1);
                sheet.paste(&picture, corner.0, corner.1, 1);
                let title = format!(
                    "{} {}%",
                    ["Сейчас", "Новая"][row],
                    (p.display_scale * 100.0) as u32
                );
                let color = if back == DARK { 0xEFEAE0 } else { 0x241B1B };
                sheet.text(
                    font,
                    &title,
                    corner.0 as i32 + 8,
                    corner.1 as i32 + 20,
                    14.0,
                    color,
                );
            }
        }
        gif.push(&sheet)?;
    }
    Ok(())
}

fn temperaments(clip: &Clip, out: &Path, renderers: &mut [Renderer; 2]) -> Result<()> {
    let runs: Vec<Vec<Pet>> = (1..=4)
        .map(|id| {
            let mut pets = Vec::new();
            play(clip, id, 1.0, |p, _| {
                pets.push(p.clone());
                Ok(())
            })
            .map(|()| pets)
        })
        .collect::<Result<_>>()?;
    let (w, h) = (clip.size.0, clip.size.1);
    let mut gif = Gif::new(
        &out.join(format!("{}-{}-four.gif", batch(clip.name), clip.name)),
        (w * 8, h * 4),
    )?;
    for n in 0..runs[0].len() {
        let mut sheet = Image::new(w * 8, h * 4, LIGHT);
        for (row, renderer) in renderers.iter_mut().enumerate() {
            for (column, run) in runs.iter().enumerate() {
                let mut p = run[n].clone();
                p.body_color = claude_mascot::palette::distinct_color([0, 7, 3, 4][column]);
                let frame = renderer.frame_scaled(&p, false, 1.0);
                let picture = view(frame, &p, (clip, None), clip.size, LIGHT);
                sheet.paste(&picture, column * w * 2, row * h * 2, 2);
            }
        }
        gif.push(&sheet)?;
    }
    Ok(())
}

/// Average cost of one picture, old against new.
fn cost(renderers: &mut [Renderer; 2]) {
    for (name, state) in [
        ("idle", State::Idle),
        ("walk", State::Walk),
        ("run", State::Run),
        ("coffee", State::Activity),
        ("climb", State::Climb),
        ("dizzy", State::Dizzy),
        ("carried", State::Thrown),
    ] {
        let mut p = quiet_pet(1, Vec2::new(960.0, FLOOR));
        p.state = state;
        p.activity = (state == State::Activity).then_some(CATALOG[1].id);
        if state == State::Thrown {
            p.drag_to(p.pos);
        }
        let mut best = [f64::MAX; 2];
        let world = World {
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        };
        for _ in 0..15 {
            for (i, renderer) in renderers.iter_mut().enumerate() {
                let mut pet = p.clone();
                let started = std::time::Instant::now();
                let mut check = 0;
                let count = 800;
                for n in 0..count {
                    if matches!(state, State::Walk | State::Run) {
                        // Its phase is private: let the pet really walk.
                        pet.state = state;
                        pet.update(1.0 / 60.0, &world);
                    } else {
                        pet.time = f64::from(n % 200) / 60.0;
                        pet.state_time = pet.time;
                    }
                    check ^= renderer.frame(&pet, false).pixels[50_000];
                }
                std::hint::black_box(check);
                best[i] = best[i].min(started.elapsed().as_secs_f64() / f64::from(count));
            }
        }
        println!(
            "{name}: old {:.1} us, new {:.1} us per frame",
            best[0] * 1e6,
            best[1] * 1e6
        );
    }
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .ok_or("usage: reforge_compare OUTPUT [CLIP ...]")?;
    let out = Path::new(&out);
    let wanted: Vec<String> = args.collect();
    let want = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    fs::create_dir_all(out)?;
    let font = [
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    .iter()
    .find_map(|path| fs::read(path).ok())
    .ok_or("no font for the captions")?;
    let font = Font::from_bytes(font, FontSettings::default())?;
    let mut renderers = [Renderer::new()?, Renderer::new()?];
    renderers[0].old_drawing = true;
    renderers[1].in_window = true;
    if want("cost") {
        cost(&mut renderers);
    }
    let clips = clips();
    for clip in &clips {
        if want(clip.name) {
            compare(clip, out, &font, &mut renderers)?;
            println!("{}", clip.name);
        }
    }
    if want("four") {
        for clip in clips.iter().filter(|clip| clip.name.starts_with("idle")) {
            temperaments(clip, out, &mut renderers)?;
        }
    }
    if want("scales") {
        for name in [
            "walk",
            "jump",
            "run",
            "dance-disco",
            "laptop-stuck",
            "wake-startled",
        ] {
            let clip = clips.iter().find(|clip| clip.name == name).unwrap();
            scales(clip, out, &font, &mut renderers)?;
        }
    }
    Ok(())
}
