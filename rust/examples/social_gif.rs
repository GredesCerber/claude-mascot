//! Pictures of what pets do together, from the real simulation: every pet is
//! drawn in its own window by the application's renderer and put on one stage.
//!
//! `cargo run --release --example social_gif -- OUTPUT gif [CLIP ...]`
//!     `soc-CLIP.gif`: enlarged, and at real size on a light and a dark desktop,
//!     with a sheet of its pictures, `check-soc-CLIP.png`.
//! `... -- OUTPUT strip CLIP FROM TO STEP ZOOM`
//!     consecutive pictures, 60 a second, counted from the start of the game.
use claude_mascot::{
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    palette::PRESETS,
    render::{Canvas, Renderer, FEET_X, FEET_Y},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};
use fontdue::{Font, FontSettings};
use std::{collections::HashMap, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIGHT: u32 = 0xEFEAE0;
const DARK: u32 = 0x22262E;
const FLOOR: f64 = 1040.0;
const MIDDLE: f64 = 960.0;
const STEP: f64 = 1.0 / 240.0;
/// Seconds of standing around before the game.
const BEFORE: f64 = 0.5;

struct Image {
    w: usize,
    h: usize,
    rgb: Vec<u32>,
}

impl Image {
    fn new(w: usize, h: usize, color: u32) -> Self {
        let rgb = vec![color; w * h];
        Self { w, h, rgb }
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
                let color = from.rgb[yy / zoom * from.w + xx / zoom];
                self.put((x + xx) as i32, (y + yy) as i32, color);
            }
        }
    }
    fn text(&mut self, font: Option<&Font>, text: &str, x: i32, y: i32, size: f32, color: u32) {
        let Some(font) = font else { return };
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
    fn save(&self, path: &Path) -> Result<()> {
        let mut canvas = Canvas::new(self.w, self.h);
        for (to, from) in canvas.pixels.iter_mut().zip(&self.rgb) {
            *to = 0xFF00_0000 | from;
        }
        Ok(canvas.save_png(path)?)
    }
}

struct Gif {
    encoder: gif::Encoder<fs::File>,
    last: Option<Image>,
}

impl Gif {
    fn new(path: &Path, (w, h): (usize, usize)) -> Result<Self> {
        let mut encoder = gif::Encoder::new(fs::File::create(path)?, w as u16, h as u16, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        Ok(Self {
            encoder,
            last: None,
        })
    }

    /// Only the box that changed is written.
    fn push(&mut self, image: Image) -> Result<()> {
        let (mut x0, mut y0, mut x1, mut y1) = (0, 0, image.w, image.h);
        if let Some(last) = &self.last {
            (x0, y0, x1, y1) = (image.w, image.h, 0, 0);
            for (i, (a, b)) in image.rgb.iter().zip(&last.rgb).enumerate() {
                if a != b {
                    let (x, y) = (i % image.w, i / image.w);
                    (x0, x1) = (x0.min(x), x1.max(x + 1));
                    (y0, y1) = (y0.min(y), y1.max(y + 1));
                }
            }
            if x0 >= x1 {
                (x0, y0, x1, y1) = (0, 0, 1, 1);
            }
        }
        let mut index: HashMap<u32, u8> = HashMap::new();
        let mut palette: Vec<u8> = Vec::new();
        let mut pixels = Vec::with_capacity((x1 - x0) * (y1 - y0));
        for y in y0..y1 {
            for &color in &image.rgb[y * image.w + x0..y * image.w + x1] {
                let next = (palette.len() / 3) as u8;
                let known = *index.entry(color).or_insert_with(|| {
                    if palette.len() < 256 * 3 {
                        palette.extend([(color >> 16) as u8, (color >> 8) as u8, color as u8]);
                        return next;
                    }
                    // Only faded edges get here: take the nearest known color.
                    let far = |c: &[u8]| {
                        let d = |i: usize, s: u32| i32::from(c[i]) - ((color >> s) & 255) as i32;
                        d(0, 16).pow(2) + d(1, 8).pow(2) + d(2, 0).pow(2)
                    };
                    let near = palette.chunks(3).enumerate().min_by_key(|(_, c)| far(c));
                    near.map_or(0, |(i, _)| i as u8)
                });
                pixels.push(known);
            }
        }
        let (w, h) = ((x1 - x0) as u16, (y1 - y0) as u16);
        let mut frame = gif::Frame::from_palette_pixels(w, h, pixels, palette, None);
        (frame.left, frame.top) = (x0 as u16, y0 as u16);
        frame.delay = 4;
        frame.dispose = gif::DisposalMethod::Keep;
        self.encoder.write_frame(&frame)?;
        self.last = Some(image);
        Ok(())
    }
}

#[derive(Clone)]
struct Clip {
    name: &'static str,
    title: &'static str,
    kind: SocialKind,
    way: usize,
    /// Seconds after the start of the game.
    seconds: f64,
    /// Visible desktop in pixels, and how much larger the big picture is.
    size: (usize, usize),
    zoom: usize,
    /// Place from the middle, color, size on the desktop.
    pets: Vec<(f64, usize, f64)>,
    /// Width of the desktop.
    area: f64,
    /// Something that happens to the pets meanwhile.
    script: fn(f64, &mut [Pet], &World),
}

fn clip(name: &'static str, title: &'static str, kind: SocialKind, way: usize) -> Clip {
    Clip {
        name,
        title,
        kind,
        way,
        seconds: 4.8,
        size: (300, 150),
        zoom: 2,
        pets: vec![(-75.0, 0, 1.0), (75.0, 4, 1.0)],
        area: 1920.0,
        script: |_, _, _| {},
    }
}

fn clips() -> Vec<Clip> {
    use SocialKind::*;
    let near = |x: f64, a: usize, b: usize| vec![(-x, a, 1.0), (x, b, 1.0)];
    let five = |name, title, way, color| Clip {
        seconds: 2.9,
        size: (240, 150),
        pets: near(46.0, 0, color),
        ..clip(name, title, HighFive, way)
    };
    let share = |name, title, way, color| Clip {
        seconds: 10.7,
        pets: near(66.0, 0, color),
        ..clip(name, title, ShareLaptop, way)
    };
    let tag = |name, title, way, color| Clip {
        seconds: 9.0,
        size: (800, 140),
        zoom: 1,
        pets: vec![(-120.0, 0, 1.0), (40.0, color, 1.0)],
        area: 780.0,
        ..clip(name, title, Tag, way)
    };
    let leap = |name, title, way, color| Clip {
        seconds: 7.0,
        size: (700, 250),
        zoom: 1,
        area: 690.0,
        pets: near(60.0, 0, color),
        ..clip(name, title, Leapfrog, way)
    };
    let rough = |name, title, way, color| Clip {
        seconds: 6.0,
        size: (640, 190),
        zoom: 1,
        pets: vec![(-160.0, 0, 1.0), (-10.0, color, 1.0)],
        ..clip(name, title, RoughPlay, way)
    };
    let snow = |name, title, way, color| Clip {
        seconds: 6.8,
        pets: near(75.0, 0, color),
        ..clip(name, title, Snowballs, way)
    };
    let gift = |name, title, way, color| Clip {
        seconds: 7.6,
        size: (330, 170),
        pets: near(72.0, 0, color),
        ..clip(name, title, Present, way)
    };
    let tower = |name, title, way, n: usize| Clip {
        seconds: 5.0 + 1.25 * n as f64,
        size: (720, 190 + 55 * n),
        zoom: 1,
        pets: (0..n)
            .map(|i| {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                (side * 82.0 * i.div_ceil(2) as f64, i, 1.0)
            })
            .collect(),
        ..clip(name, title, Tower, way)
    };
    vec![
        clip("greet-hop", "Привет: с прыжком", Greeting, 0),
        Clip {
            pets: near(75.0, 0, 3),
            ..clip("greet-bow", "Привет: кто кому ниже", Greeting, 1)
        },
        Clip {
            pets: near(75.0, 0, 5),
            ..clip("greet-shy", "Привет: застенчивый", Greeting, 2)
        },
        Clip {
            seconds: 7.0,
            size: (620, 150),
            zoom: 1,
            pets: near(210.0, 0, 6),
            ..clip("come", "Привет издалека", Greeting, 0)
        },
        five("five", "Дай пять", 0, 2),
        five("five-miss", "Дай пять: мимо", 1, 5),
        five("five-spin", "Дай пять: от души", 2, 1),
        clip("dance-copy", "Танец: делай как я", DanceTogether, 0),
        Clip {
            pets: near(75.0, 0, 3),
            ..clip("dance-wave", "Танец: волна", DanceTogether, 1)
        },
        Clip {
            pets: near(75.0, 0, 5),
            ..clip("dance-battle", "Танец: кто кого", DanceTogether, 2)
        },
        Clip {
            pets: near(75.0, 0, 4),
            ..clip("comfort-cloud", "Утешение: тучка", Comfort, 0)
        },
        Clip {
            pets: near(75.0, 0, 3),
            ..clip("comfort-heart", "Утешение: сердце", Comfort, 1)
        },
        Clip {
            pets: near(75.0, 0, 6),
            ..clip("comfort-clown", "Утешение: клоун", Comfort, 2)
        },
        share("laptop-film", "Один ноутбук: кино", 0, 4),
        share("laptop-help", "Один ноутбук: ошибка", 1, 2),
        share("laptop-tug", "Один ноутбук: чей он?", 2, 5),
        tag("tag", "Салки", 0, 4),
        tag("tag-plane", "Салки: самолётик", 1, 3),
        tag("tag-tease", "Салки: дразнилка", 2, 5),
        leap("leap", "Чехарда", 0, 6),
        leap("leap-roll", "Чехарда: кувырком", 1, 4),
        leap("leap-belly", "Чехарда: супергерой", 2, 2),
        rough("rough-box", "Возня: бокс", 0, 5),
        rough("rough-bull", "Возня: бык и тореадор", 1, 3),
        rough("rough-sneak", "Возня: это не я", 2, 4),
        snow("snow-volley", "Снежки: перестрелка", 0, 3),
        snow("snow-duck", "Снежки: увернулся", 1, 4),
        snow("snow-large", "Снежки: слишком большой", 2, 5),
        gift("gift-duck", "Подарок: то, что надо", 0, 3),
        gift("gift-glove", "Подарок: сюрприз", 1, 4),
        gift("gift-boxes", "Подарок: коробка в коробке", 2, 5),
        tower("tower-ola", "Башня: волна", 0, 4),
        tower("tower-wobble", "Башня: еле устояли", 1, 5),
        tower("tower-sneeze", "Башня: апчхи", 2, 3),
        Clip {
            seconds: 15.0,
            size: (1000, 620),
            ..tower("tower-8", "Башня из восьми", 0, 8)
        },
        Clip {
            pets: vec![
                (-40.0, 0, 1.0),
                (60.0, 4, 1.5),
                (170.0, 3, 0.75),
                (-130.0, 5, 1.0),
            ],
            size: (720, 430),
            ..tower("tower-sizes", "Башня: разный рост", 1, 4)
        },
        Clip {
            seconds: 11.0,
            script: |t, pets, w| {
                // The lowest one is called away.
                if (5.3..5.3 + STEP).contains(&t) {
                    let base = pets.iter_mut().max_by(|a, b| {
                        let first = |p: &Pet| (p.pos.y, -(p.pos.x - MIDDLE).abs());
                        first(a).partial_cmp(&first(b)).unwrap()
                    });
                    base.unwrap().command(Command::Wander, w);
                }
            },
            ..tower("tower-called", "Башня: нижнего позвали", 1, 5)
        },
        Clip {
            seconds: 11.0,
            script: |t, pets, _| {
                // Somebody pulls the lowest one out.
                if !(5.3..7.1).contains(&t) {
                    if t >= 7.1 {
                        for p in pets.iter_mut().filter(|p| p.dragging) {
                            p.release_from_pointer(Vec2::default());
                        }
                    }
                    return;
                }
                let base = pets.iter_mut().max_by(|a, b| {
                    let first = |p: &Pet| (p.dragging, p.pos.y, -(p.pos.x - MIDDLE).abs());
                    first(a).partial_cmp(&first(b)).unwrap()
                });
                let base = base.unwrap();
                let u = ((t - 5.3) / 0.35).clamp(0.0, 1.0);
                let x = MIDDLE + 200.0 * u * u * (3.0 - 2.0 * u);
                let feet = Vec2::new(x, FLOOR - 40.0 * u);
                let hand = Vec2::new(feet.x + 4.0, feet.y - 45.0);
                base.drag_from_pointer(feet, hand, Vec2::default());
            },
            ..tower("tower-pulled", "Башня: нижнего вытащили", 1, 5)
        },
        Clip {
            size: (330, 230),
            pets: vec![(-60.0, 0, 1.0), (72.0, 4, 1.5)],
            ..five("five-sizes", "Дай пять: большой и маленький", 0, 4)
        },
        Clip {
            size: (330, 200),
            pets: vec![(-60.0, 0, 1.0), (60.0, 1, 0.75)],
            script: |t, pets, w| {
                if (0.7..0.7 + STEP).contains(&t) {
                    pets[1].command(Command::Wander, w);
                }
            },
            ..five("five-cut", "Прервано посреди сцены", 0, 1)
        },
    ]
}

/// Part of the desktop, with every pet placed as the application places it.
fn view(frames: &[(Vec2, f64, Canvas)], size: (usize, usize), back: u32) -> Image {
    let mut out = Image::new(size.0, size.1, back);
    let (left, top) = (
        MIDDLE as i32 - size.0 as i32 / 2,
        FLOOR as i32 + 24 - size.1 as i32,
    );
    let line = if back == DARK { 0x3C424D } else { 0xD3CCBE };
    for x in 0..size.0 as i32 {
        out.put(x, FLOOR as i32 - top, line);
        // Marks every 20 px show any sliding.
        if (left + x).rem_euclid(20) == 0 {
            for y in 1..5 {
                out.put(x, FLOOR as i32 - top + y, line);
            }
        }
    }
    for (pos, scale, frame) in frames {
        let x0 = (pos.x - FEET_X * scale).round() as i32 - left;
        let y0 = (pos.y - FEET_Y * scale).round() as i32 - top;
        for (i, &pixel) in frame.pixels.iter().enumerate() {
            let (x, y) = ((i % frame.width) as i32, (i / frame.width) as i32);
            out.over(x0 + x, y0 + y, pixel);
        }
    }
    out
}

fn friends(clip: &Clip) -> Vec<Pet> {
    let mut pets = Vec::new();
    for (i, &(x, color, scale)) in clip.pets.iter().enumerate() {
        let at = Vec2::new(MIDDLE + x, FLOOR);
        let mut p = Pet::new(i as u64 + 1, Skin::Claude, at);
        p.holiday = ["snow", "gift"]
            .iter()
            .any(|name| clip.name.starts_with(name))
            .then_some(claude_mascot::holidays::Holiday::NewYear);
        p.state = State::Idle;
        p.auto_activities = false;
        p.auto_reactions = false;
        p.activity_intensity = 0;
        p.frequencies.wandering = 0;
        p.frequencies.exploration = 0;
        p.frequencies.speech = 0;
        p.body_color = PRESETS[color].2;
        p.display_scale = scale;
        p.facing = if x < 0.0 { 1.0 } else { -1.0 };
        p.show_variant(Some(clip.way));
        pets.push(p);
    }
    pets
}

/// Runs the game and shows every `every`th step from `from` to `to`, seconds
/// after its start.
fn play(
    clip: &Clip,
    (from, to): (f64, f64),
    every: usize,
    mut show: impl FnMut(f64, &[(Vec2, f64, Canvas)]) -> Result<()>,
) -> Result<()> {
    let world = World {
        work_areas: vec![Rect::new(MIDDLE - clip.area / 2.0, 0.0, clip.area, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    let mut renderer = Renderer::new()?;
    renderer.in_window = true;
    let mut pets = friends(clip);
    let (mut social, mut contacts) = (SocialCoordinator::new(), ContactCoordinator::new());
    social.frequency = 0;
    let first = (BEFORE / STEP) as usize;
    for tick in 0.. {
        let t = tick as f64 * STEP - BEFORE;
        if t > to {
            break;
        }
        if tick == first {
            social.request_for(1, Some(clip.kind));
        }
        (clip.script)(t, &mut pets, &world);
        if t >= from - 1e-9 && tick % every == 0 {
            let frames: Vec<_> = pets
                .iter()
                .map(|p| {
                    let frame = renderer.frame_scaled(p, false, p.display_scale);
                    let mut copy = Canvas::new(frame.width, frame.height);
                    copy.pixels.copy_from_slice(&frame.pixels);
                    (p.pos, p.display_scale, copy)
                })
                .collect();
            show(t, &frames)?;
        }
        for pet in &mut pets {
            pet.update(STEP, &world);
        }
        contacts.update(STEP, pets.iter_mut(), &world);
        social.update(STEP, pets.iter_mut(), &world);
    }
    Ok(())
}

fn sheet(pictures: &[(f64, Image)], font: Option<&Font>, zoom: usize, wide: usize) -> Image {
    let (w, h) = (pictures[0].1.w * zoom + 2, pictures[0].1.h * zoom + 2);
    let columns = (wide / w).clamp(1, pictures.len());
    let mut out = Image::new(columns * w, pictures.len().div_ceil(columns) * h, 0x969696);
    for (i, (t, picture)) in pictures.iter().enumerate() {
        let (x, y) = (i % columns * w, i / columns * h);
        out.paste(picture, x, y, zoom);
        let label = format!("{t:.3}");
        out.text(font, &label, x as i32 + 4, y as i32 + 14, 13.0, 0x9A2020);
    }
    out
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "OUTPUT gif [CLIP ...] | OUTPUT strip CLIP FROM TO STEP ZOOM";
    let (Some(dir), Some(mode)) = (args.first(), args.get(1)) else {
        return Err(usage.into());
    };
    let dir = Path::new(dir);
    fs::create_dir_all(dir)?;
    let font = [
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    .iter()
    .find_map(|path| {
        let bytes = fs::read(path).ok()?;
        Font::from_bytes(bytes, FontSettings::default()).ok()
    });
    let font = font.as_ref();
    let named = |name: &str| clips().into_iter().find(|clip| clip.name == name);
    if mode == "strip" {
        let clip = args.get(2).and_then(|name| named(name)).ok_or(usage)?;
        let number = |i: usize, or: f64| args.get(i).map_or(Ok(or), |v| v.parse::<f64>());
        let (from, to) = (number(3, 0.0)?, number(4, clip.seconds)?);
        let (step, zoom) = (number(5, 1.0)? as usize, number(6, 1.0)? as usize);
        let mut pictures = Vec::new();
        play(&clip, (from, to), 4 * step.max(1), |t, frames| {
            pictures.push((t, view(frames, clip.size, LIGHT)));
            Ok(())
        })?;
        let path = dir.join(format!("strip-{}.png", clip.name));
        sheet(&pictures, font, zoom.max(1), 1560).save(&path)?;
        println!("{} pictures: {}", pictures.len(), path.display());
        return Ok(());
    }
    let mut wanted = Vec::new();
    for name in &args[2..] {
        wanted.push(named(name).ok_or_else(|| format!("no clip {name}"))?);
    }
    if wanted.is_empty() {
        wanted = clips();
    }
    for clip in wanted {
        let ((w, h), zoom) = (clip.size, clip.zoom);
        // A picture of eight pets is large enough on one desktop.
        let dark = h < 500;
        let (small_x, small_y) = if zoom > 1 { (w * zoom, 0) } else { (0, h) };
        let size = if zoom > 1 {
            (w * zoom + w, (h * zoom).max(2 * h))
        } else {
            (w, if dark { 2 * h } else { h })
        };
        let path = dir.join(format!("soc-{}.gif", clip.name));
        let mut gif = Gif::new(&path, size)?;
        let mut pictures = Vec::new();
        let mut n = 0;
        // 24 pictures a second, played at 25.
        let every = 10;
        let each = ((clip.seconds + 0.2) / STEP / every as f64 / 20.0).ceil() as usize;
        play(&clip, (-0.2, clip.seconds), every, |t, frames| {
            let light = view(frames, clip.size, LIGHT);
            let mut out = Image::new(size.0, size.1, LIGHT);
            out.paste(&light, 0, 0, zoom);
            if zoom > 1 {
                out.paste(&light, small_x, 0, 1);
                out.paste(&view(frames, clip.size, DARK), small_x, h, 1);
            } else if dark {
                out.paste(&view(frames, clip.size, DARK), small_x, small_y, 1);
            }
            out.text(font, clip.title, 10, 24, 17.0, 0x57504C);
            if n % each == 0 {
                pictures.push((t, light));
            }
            n += 1;
            gif.push(out)
        })?;
        drop(gif);
        let wide = if w > 400 { 1300 } else { 1520 };
        sheet(&pictures, font, 1, wide).save(&dir.join(format!("check-soc-{}.png", clip.name)))?;
        println!(
            "{}: {n} pictures, {} KB",
            clip.name,
            fs::metadata(&path)?.len() / 1024
        );
    }
    Ok(())
}
