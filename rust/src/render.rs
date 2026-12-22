//! CPU renderer. Pixels are premultiplied ARGB u32 (BGRA in little-endian memory).
//! No native handles or behavior decisions live here.
use crate::activities::ActivityGroup;
use crate::engine::{corner_ease, BalancePace, Pet, State};
use crate::social::{SocialKind, SocialRole};
use fontdue::{Font, FontSettings};
use std::{collections::BTreeMap, path::Path};

pub const WIDTH: usize = 280;
pub const HEIGHT: usize = 240;
pub const FEET_X: f64 = 140.0;
pub const FEET_Y: f64 = 216.0;
/// Body rotation pivot height above the feet (center of the contact box).
const BODY_PIVOT_Y: f64 = 27.5;
/// Rotations snap to 15 degree steps so nearest-neighbor pixels stay crisp.
const ROTATION_STEP: f64 = std::f64::consts::PI / 12.0;

/// Quantized on-screen body rotation for a pet. Speech never rotates.
pub(crate) fn body_angle(p: &Pet) -> f64 {
    // `visual_tilt` is the physical tilt sampled on the 12 Hz pose clock, so
    // the sprite holds each rotated pose like every other pixel pose.
    if p.state == State::Activity && !p.dragging && p.activity.is_some() {
        return 0.0;
    }
    let held = p.visual_tilt();
    if p.dragging || p.state == State::Hold || !held.is_finite() {
        return 0.0;
    }
    let mut angle = held;
    if p.state == State::Dizzy {
        // A small rocking wobble on the shared pose clock fades out as the
        // dizzy spell ends.
        let t = pose_time(p.state_time);
        let duration = p.state_duration.max(0.1);
        let fade = ((duration - t) / duration).clamp(0.0, 1.0);
        angle += (t * 7.0).sin() * 0.3 * fade;
    }
    let steps = (angle / ROTATION_STEP).round();
    if !steps.is_finite() || steps == 0.0 {
        0.0
    } else {
        steps * ROTATION_STEP
    }
}

pub(crate) const WALK_SETTLE_TIME: f64 = 0.16;
const SLEEP_SETTLE_TIME: f64 = 4.0 / 12.0;

/// Sprite gestures share one stepped clock; world-space physics stays at 240 Hz.
/// Planted legs compensate root translation between held gesture poses.
pub(crate) fn pose_time(time: f64) -> f64 {
    if time.is_finite() {
        (time.max(0.0) * 12.0 + 1e-8).floor() / 12.0
    } else {
        0.0
    }
}

/// One logical pixel in physical pixels at 100% scale. Every animated offset
/// moves by whole logical pixels so poses, props and effects share one grid.
pub(crate) const UNIT: f64 = 5.0;

/// Alternating pose held for 1 / `hz` seconds; a full cycle spans two poses.
/// Step rates divide the 12 Hz pose clock (12, 6, 4, 3, 2, 1).
pub(crate) fn alt(t: f64, hz: f64) -> bool {
    (t * hz + 1e-8).floor() as i64 % 2 == 0
}

/// Stepped triangle wave over 0, +1, 0, -1 logical pixels, `hz` steps per second.
pub(crate) fn step_wave(t: f64, hz: f64) -> f64 {
    [0.0, 1.0, 0.0, -1.0][((t * hz + 1e-8).floor() as i64).rem_euclid(4) as usize]
}

/// Effort beat shared by the lifting pose and the barbell prop: 2 beats per
/// second, raised for two of the six pose frames in each beat.
pub(crate) fn strength_raised(t: f64) -> bool {
    matches!(((t * 12.0 + 1e-8).floor() as i64).rem_euclid(6), 2 | 3)
}

/// Whole-logical-pixel block drawn relative to the feet anchor (no mirroring).
fn block(c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, color: u32) {
    c.rect(
        FEET_X + x * UNIT,
        FEET_Y + y * UNIT,
        w * UNIT,
        h * UNIT,
        color,
    );
}

fn speech_visible(pet: &Pet) -> bool {
    pet.social.is_none_or(|activity| {
        activity.kind == SocialKind::Tower
            || activity.partner_offset.x.abs() > 200.0 * pet.display_scale
            || match activity.role {
                SocialRole::Initiator => pet.bubble_time > 1.0,
                SocialRole::Partner => pet.bubble_time <= 1.0,
            }
    })
}

#[cfg(test)]
thread_local! {
    static CLIPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub struct Canvas {
    pub pixels: Vec<u32>,
    pub width: usize,
    pub height: usize,
}
impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            pixels: vec![0; width * height],
            width,
            height,
        }
    }
    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }
    pub fn pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            #[cfg(test)]
            CLIPPED.set(CLIPPED.get() + 1);
            return;
        }
        let a = color >> 24;
        let source = ((((color >> 16) & 255) * a / 255) << 16)
            | ((((color >> 8) & 255) * a / 255) << 8)
            | ((color & 255) * a / 255);
        let d = &mut self.pixels[y as usize * self.width + x as usize];
        let inv = 255 - a;
        let blend =
            |shift: u32| ((source >> shift) & 255u32) + (((*d >> shift) & 255u32) * inv / 255u32);
        *d = ((a + (*d >> 24) * inv / 255) << 24) | (blend(16) << 16) | (blend(8) << 8) | blend(0);
    }
    /// Composite an already premultiplied pixel.
    fn over_premultiplied(&mut self, x: usize, y: usize, source: u32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let d = &mut self.pixels[y * self.width + x];
        let inv = 255 - (source >> 24);
        let channel = |shift: u32| ((source >> shift) & 255) + ((*d >> shift) & 255) * inv / 255;
        *d = (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0);
    }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        let x0 = x.round() as i32;
        let y0 = y.round() as i32;
        let x1 = (x + w).round() as i32;
        let y1 = (y + h).round() as i32;
        #[cfg(test)]
        if x0 < 0 || y0 < 0 || x1 > self.width as i32 || y1 > self.height as i32 {
            CLIPPED.set(CLIPPED.get() + 1);
        }
        let x1 = x1.min(self.width as i32);
        for py in y0.max(0)..y1.min(self.height as i32) {
            for px in x0.max(0)..x1 {
                self.pixel(px, py, color);
            }
        }
    }
    /// Whole-pixel rectangle; opaque colors skip the blending.
    pub(crate) fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let (right, bottom) = (x + w, y + h);
        #[cfg(test)]
        if x < 0 || y < 0 || right > self.width as i32 || bottom > self.height as i32 {
            CLIPPED.set(CLIPPED.get() + 1);
        }
        let x0 = x.clamp(0, self.width as i32);
        let x1 = right.clamp(x0, self.width as i32);
        for py in y.max(0)..bottom.min(self.height as i32) {
            if color >> 24 == 255 {
                let row = py as usize * self.width;
                self.pixels[row + x0 as usize..row + x1 as usize].fill(color);
            } else {
                for px in x0..x1 {
                    self.pixel(px, py, color);
                }
            }
        }
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x).abs();
        let sx = if x < x1 { 1 } else { -1 };
        let dy = -(y1 - y).abs();
        let sy = if y < y1 { 1 } else { -1 };
        let mut e = dx + dy;
        loop {
            self.pixel(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    pub fn scaled(&self, scale: f64) -> Self {
        let w = (self.width as f64 * scale).round() as usize;
        let h = (self.height as f64 * scale).round() as usize;
        let mut out = Self::new(w, h);
        for y in 0..h {
            for x in 0..w {
                out.pixels[y * w + x] =
                    self.pixels[((y as f64 / scale) as usize).min(self.height - 1) * self.width
                        + ((x as f64 / scale) as usize).min(self.width - 1)];
            }
        }
        out
    }
    pub fn save_png(&self, path: &Path) -> Result<(), String> {
        let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut enc = png::Encoder::new(file, self.width as u32, self.height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        let mut bytes = Vec::with_capacity(self.pixels.len() * 4);
        for &p in &self.pixels {
            let a = p >> 24;
            let un = |s: u32| {
                (((p >> s) & 255) * 255)
                    .checked_div(a)
                    .unwrap_or(0)
                    .min(255) as u8
            };
            bytes.extend_from_slice(&[un(16), un(8), un(0), a as u8]);
        }
        writer.write_image_data(&bytes).map_err(|e| e.to_string())
    }
}

pub struct Renderer {
    pub canvas: Canvas,
    /// Draw every state the old way; for before/after comparisons only.
    #[doc(hidden)]
    pub old_drawing: bool,
    /// The caller shows frames in a window at `pos - feet * scale` rounded to
    /// whole pixels, as the application does. Planted feet then make up for
    /// the rounding. Off for plain pictures, which must mirror exactly.
    pub in_window: bool,
    scaled_canvas: Canvas,
    /// Reused scratch layer for the body while it is rotated by a tumble.
    body: Canvas,
    font: Option<Font>,
    glyphs: BTreeMap<(char, u16), (fontdue::Metrics, Vec<u8>)>,
}
impl Renderer {
    pub fn new() -> Result<Self, String> {
        let font = [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .iter()
        .find_map(|p| {
            std::fs::read(p)
                .ok()
                .and_then(|b| Font::from_bytes(b, FontSettings::default()).ok())
        });
        Ok(Self {
            canvas: Canvas::new(WIDTH, HEIGHT),
            old_drawing: false,
            in_window: false,
            scaled_canvas: Canvas::new(WIDTH, HEIGHT),
            body: Canvas::new(WIDTH, HEIGHT),
            font,
            glyphs: BTreeMap::new(),
        })
    }
    pub fn frame(&mut self, pet: &Pet, show_bubbles: bool) -> &Canvas {
        self.canvas.clear();
        let animation_time = pose_time(pet.time);
        let old = self.old_drawing || !crate::rig::owns(pet);
        let snap = if self.in_window && pet.pos.x.is_finite() {
            let scale = pet.display_scale.clamp(0.5, 3.0);
            let left = pet.pos.x - FEET_X * scale;
            (left - left.round()) / scale
        } else {
            0.0
        };
        let draw_body = |c: &mut Canvas| {
            if old {
                draw_claude_old(c, pet);
            } else {
                crate::rig::draw(c, pet, snap);
            }
        };
        draw_motion_trails(&mut self.canvas, pet);
        // The rig draws the props of its own scenes.
        if old && pet.state == State::Activity && !pet.dragging {
            if let Some(activity) = pet.activity {
                crate::activities::draw_activity(
                    &mut self.canvas,
                    activity,
                    pose_time(pet.state_time),
                    pet.facing,
                    pet.gaze,
                );
            }
        }
        if !self.old_drawing {
            // An interrupted scene does not lose its prop in one frame.
            if let Some((activity, time, facing, gaze, size)) = crate::rig::tucked(pet) {
                self.body.clear();
                crate::activities::draw_activity(&mut self.body, activity, time, facing, gaze);
                crate::pack_actions::draw_foreground(
                    &mut self.body,
                    activity.index(),
                    time,
                    facing,
                    activity.duration(),
                );
                blit_shrunk(&self.body, &mut self.canvas, size);
            }
        }
        // Activities contribute only their props. Claude's recognizable body,
        // palette, eyes, and proportions always come from this renderer.
        let (angle, press) = if old {
            (body_angle(pet), 1.0)
        } else {
            crate::rig::turn(pet)
        };
        if angle == 0.0 && press == 1.0 {
            draw_body(&mut self.canvas);
        } else {
            // The same canonical sprite is drawn once, then rotated with
            // nearest-neighbor sampling. Speech stays upright.
            self.body.clear();
            draw_body(&mut self.body);
            blit_rotated(&self.body, &mut self.canvas, angle, press);
        }
        if old && pet.state == State::Activity && !pet.dragging {
            if let Some(activity) = pet.activity {
                crate::pack_actions::draw_foreground(
                    &mut self.canvas,
                    activity.index(),
                    pose_time(pet.state_time),
                    pet.facing,
                    activity.duration(),
                );
            }
        }
        if !self.old_drawing {
            crate::rig::fallen(&mut self.canvas, pet);
        }
        if old && pet.state == State::Dizzy && !pet.dragging {
            dizzy_stars(&mut self.canvas, pose_time(pet.state_time));
        }
        if pet.hearts > 0.0 {
            for n in 0..3 {
                let t = (animation_time * 0.8 + n as f64 * 0.3).fract();
                let x =
                    FEET_X - 32.0 + n as f64 * 30.0 + (animation_time * 3.0 + n as f64).sin() * 7.0;
                let y = FEET_Y - 80.0 - t * 65.0;
                heart(
                    &mut self.canvas,
                    x,
                    y,
                    ((255.0 * (1.0 - t)) as u32) << 24 | 0xF17692,
                );
            }
        }
        if pet.state == State::Sleep && !pet.dragging {
            // Suppress the first exhale during the entry pose, without
            // retiming the established sleeping cycle afterwards.
            let t = pose_time(pet.state_time);
            let settling = pet.sleep_origin.is_some() && t < SLEEP_SETTLE_TIME;
            let period = [3.5, 2.75, 4.5, 3.0][pet.motion_profile()];
            let phase = (t / period).fract();
            if !settling && (0.06..0.94).contains(&phase) {
                let label = if phase < 0.3 {
                    "z"
                } else if phase < 0.6 {
                    "z z"
                } else {
                    "z z Z"
                };
                let drift = (phase * 4.0).floor() * UNIT;
                self.text(
                    label,
                    FEET_X + 20.0 + drift,
                    FEET_Y - 64.0 - drift * 2.0,
                    15.0,
                    0xFFDDD7CA,
                );
            }
        }
        if show_bubbles && speech_visible(pet) {
            if let Some(text) = &pet.bubble {
                if pet.bubble_time > 0.0 {
                    self.bubble(text, false);
                }
            }
        }
        &self.canvas
    }
    /// Render the pixel-art scene at its logical size, then draw speech at the
    /// final output resolution so small fonts are never reduced by nearest-neighbor scaling.
    pub fn frame_scaled(&mut self, pet: &Pet, show_bubbles: bool, scale: f64) -> &Canvas {
        let scale = if scale.is_finite() {
            scale.clamp(0.5, 3.0)
        } else {
            1.0
        };
        if scale == 1.0 {
            return self.frame(pet, show_bubbles);
        }
        self.frame(pet, false);
        self.scaled_canvas = self.canvas.scaled(scale);
        if show_bubbles && pet.bubble_time > 0.0 && speech_visible(pet) {
            if let Some(text) = &pet.bubble {
                let tall = false;
                draw_bubble(
                    &mut self.scaled_canvas,
                    self.font.as_ref(),
                    &mut self.glyphs,
                    text,
                    tall,
                    scale,
                );
            }
        }
        &self.scaled_canvas
    }
    fn text(&mut self, text: &str, x: f64, y: f64, size: f32, color: u32) {
        draw_text(
            &mut self.canvas,
            self.font.as_ref(),
            &mut self.glyphs,
            text,
            (x, y),
            size,
            color,
        );
    }
    fn bubble(&mut self, text: &str, tall: bool) {
        draw_bubble(
            &mut self.canvas,
            self.font.as_ref(),
            &mut self.glyphs,
            text,
            tall,
            1.0,
        );
    }
}

fn font_text_width(font: Option<&Font>, text: &str, size: f32) -> f64 {
    font.map(|font| {
        text.chars()
            .map(|ch| font.metrics(ch, size).advance_width as f64)
            .sum()
    })
    .unwrap_or(0.0)
}

fn draw_text(
    canvas: &mut Canvas,
    font: Option<&Font>,
    glyphs: &mut BTreeMap<(char, u16), (fontdue::Metrics, Vec<u8>)>,
    text: &str,
    origin: (f64, f64),
    size: f32,
    color: u32,
) {
    let Some(font) = font else {
        return;
    };
    let (mut x, y) = origin;
    for ch in text.chars() {
        let (metrics, coverage) = glyphs
            .entry((ch, (size * 10.0).round() as u16))
            .or_insert_with(|| font.rasterize(ch, size));
        for yy in 0..metrics.height {
            for xx in 0..metrics.width {
                // fontdue supplies grayscale coverage. Keep every coverage
                // value and let Canvas::pixel premultiply and composite it.
                let alpha = coverage[yy * metrics.width + xx] as u32 * (color >> 24) / 255;
                canvas.pixel(
                    x.round() as i32 + metrics.xmin + xx as i32,
                    y.round() as i32 - metrics.ymin - metrics.height as i32 + yy as i32,
                    (alpha << 24) | (color & 0x00FF_FFFF),
                );
            }
        }
        x += metrics.advance_width as f64;
    }
}

fn draw_bubble(
    canvas: &mut Canvas,
    font: Option<&Font>,
    glyphs: &mut BTreeMap<(char, u16), (fontdue::Metrics, Vec<u8>)>,
    text: &str,
    tall: bool,
    scale: f64,
) {
    if font.is_none() {
        return;
    }
    let scale = scale.clamp(0.5, 3.0);
    // At small UI scales preserve a readable minimum physical font size.
    let font_size = (16.0 * scale as f32).clamp(13.0, 40.0);
    let margin_x = (12.0 * scale).max(6.0);
    let max_text_width = (canvas.width as f64 - margin_x * 2.0).max(0.0);
    let mut text = text.chars().take(40).collect::<String>();
    while font_text_width(font, &text, font_size) > max_text_width && !text.is_empty() {
        text.pop();
    }
    let w = (font_text_width(font, &text, font_size) + margin_x * 2.0).min(canvas.width as f64);
    let x = (canvas.width as f64 - w) / 2.0;
    let y = if tall { 28.0 } else { 95.0 } * scale;
    let height = font_size as f64 + 18.0 * scale;
    let baseline = y + font_size as f64 * 1.38;

    // Opaque dark fill and a warm, bright edge keep the antialiased glyphs
    // readable against both the pet and desktop regardless of what is behind it.
    canvas.rect(x, y, w, height, 0xFF241B1B);
    canvas.rect(
        x + 1.0 * scale,
        y + 1.0 * scale,
        (w - 2.0 * scale).max(0.0),
        1.0 * scale,
        0xFFE8957A,
    );
    draw_text(
        canvas,
        font,
        glyphs,
        &text,
        (x + margin_x, baseline),
        font_size,
        0xFFFFF8F2,
    );
    let tail_step = scale.max(1.0);
    for n in 0..5 {
        let inset = n as f64 * tail_step;
        canvas.rect(
            canvas.width as f64 / 2.0 - 5.0 * scale + inset,
            y + height + n as f64 * tail_step,
            (10.0 * scale - 2.0 * inset).max(tail_step),
            tail_step,
            0xFF241B1B,
        );
    }
}
/// Rotate the visible body pixels of `src` around the body center and
/// composite them over `dst`. The pivot is raised just enough that the lowest
/// rotated pixel stays on the feet line, so a rolled body never sinks into the
/// floor or leaves the window bottom.
/// `press` is the height left by an impact; the lowest pixel stays down.
fn blit_rotated(src: &Canvas, dst: &mut Canvas, angle: f64, press: f64) {
    let (w, h) = (src.width, src.height);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
    for (y, row) in src.pixels.chunks_exact(w.max(1)).enumerate().take(h) {
        for (x, pixel) in row.iter().enumerate() {
            if pixel >> 24 != 0 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    if x0 > x1 || y0 > y1 {
        return;
    }
    let (sin, cos) = angle.sin_cos();
    let pivot = (FEET_X, FEET_Y - BODY_PIVOT_Y);
    let corners = [
        (x0 as f64, y0 as f64),
        (x1 as f64 + 1.0, y0 as f64),
        (x0 as f64, y1 as f64 + 1.0),
        (x1 as f64 + 1.0, y1 as f64 + 1.0),
    ];
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (cx, cy) in corners {
        let (rx, ry) = (cx - pivot.0, cy - pivot.1);
        let x = rx * cos - ry * sin;
        let y = rx * sin + ry * cos;
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let wide = press.powf(-0.5);
    (min_x, max_x) = (min_x * wide, max_x * wide);
    (min_y, max_y) = (min_y * press, max_y * press);
    let lift = max_y - (y1 as f64 + 1.0 - pivot.1);
    let lift = if press < 1.0 { lift } else { lift.max(0.0) };
    let target = (pivot.0, pivot.1 - lift);
    let bx0 = (target.0 + min_x).floor().max(0.0) as usize;
    let by0 = (target.1 + min_y).floor().max(0.0) as usize;
    let bx1 = ((target.0 + max_x).ceil().max(0.0) as usize).min(dst.width);
    let by1 = ((target.1 + max_y).ceil().max(0.0) as usize).min(dst.height);
    for dy in by0..by1 {
        for dx in bx0..bx1 {
            // Inverse-map the destination pixel center into the source sprite.
            let rx = (dx as f64 + 0.5 - target.0) / wide;
            let ry = (dy as f64 + 0.5 - target.1) / press;
            let sx = (rx * cos + ry * sin + pivot.0).floor();
            let sy = (-rx * sin + ry * cos + pivot.1).floor();
            if sx < x0 as f64 || sy < y0 as f64 || sx > x1 as f64 || sy > y1 as f64 {
                continue;
            }
            let pixel = src.pixels[sy as usize * w + sx as usize];
            if pixel >> 24 != 0 {
                dst.over_premultiplied(dx, dy, pixel);
            }
        }
    }
}

/// The picture drawn smaller, towards the chest of the pet.
fn blit_shrunk(src: &Canvas, dst: &mut Canvas, size: f64) {
    let size = size.clamp(0.05, 1.0);
    let (cx, cy) = (FEET_X, FEET_Y - 30.0);
    let from = |v: f64, c: f64| (c + (v + 0.5 - c) / size).floor();
    for y in 0..dst.height {
        let sy = from(y as f64, cy);
        if sy < 0.0 || sy >= src.height as f64 {
            continue;
        }
        let row = sy as usize * src.width;
        for x in 0..dst.width {
            let sx = from(x as f64, cx);
            if sx < 0.0 || sx >= src.width as f64 {
                continue;
            }
            let pixel = src.pixels[row + sx as usize];
            if pixel >> 24 != 0 {
                dst.over_premultiplied(x, y, pixel);
            }
        }
    }
}

/// Three small stars circle above the head during a dizzy spell. Their
/// positions step with the shared 12 Hz pose clock.
fn dizzy_stars(c: &mut Canvas, t: f64) {
    for n in 0..3 {
        let a = (t * 4.0).floor() * 0.5 + n as f64 * std::f64::consts::TAU / 3.0;
        let x = ((FEET_X + a.cos() * 25.0) / UNIT).round() * UNIT;
        let y = ((FEET_Y - 66.0 + a.sin() * 5.0) / UNIT).round() * UNIT;
        c.rect(x - 2.5, y - 2.5, UNIT, UNIT, 0xFFF2D46B);
    }
}

fn heart(c: &mut Canvas, x: f64, y: f64, color: u32) {
    let x = (x / UNIT).round() * UNIT;
    let y = (y / UNIT).round() * UNIT;
    for (dx, dy, w) in [
        (1.0, 0.0, 1.0),
        (3.0, 0.0, 1.0),
        (0.0, 1.0, 5.0),
        (1.0, 2.0, 3.0),
        (2.0, 3.0, 1.0),
    ] {
        c.rect(x + dx * UNIT, y + dy * UNIT, w * UNIT, UNIT, color);
    }
}
// Paint two stepped, fading dashes behind the body, including during tumbles.
// The short vertical wake fits into the space below the feet on takeoff.
fn draw_motion_trails(c: &mut Canvas, p: &Pet) {
    if p.dragging || !matches!(p.state, State::Thrown | State::Fall | State::Jump) {
        return;
    }
    let speed = p.vel.x.hypot(p.vel.y);
    if !speed.is_finite() || speed < 210.0 {
        return;
    }
    let (dx, dy) = (-p.vel.x / speed, -p.vel.y / speed);
    let opacity = ((speed - 210.0) * 0.32).clamp(0.0, 155.0) as u32;
    let accent = crate::palette::Palette::from_rgb(p.body_color).highlight & 0xffffff;
    for (side, length) in [(-9.0, 5), (9.0, 3)] {
        for step in 0..length {
            let back = 34.0 + dx.abs() * 13.0 + f64::from(step) * 3.0;
            let x = FEET_X + dx * back - dy * side;
            let y = FEET_Y - BODY_PIVOT_Y + dy * back + dx * side;
            let alpha = opacity * (length - step) / length;
            c.rect(
                x.round() - 1.0,
                y.round() - 1.0,
                3.0,
                3.0,
                (alpha << 24) | accent,
            );
        }
    }
}

// Separate clocks keep little gestures independent of the simulation RNG.
// Uneven intervals include a single quick double blink in each 22s cycle.
pub(crate) fn blinks(id: u64, tick: u64) -> bool {
    let offset = id.wrapping_sub(1) % 264 * 37;
    matches!((tick % 264 + offset) % 264, 59 | 94 | 98 | 161 | 203 | 247)
}

#[derive(Clone, Copy)]
struct BalanceSilhouette {
    direction: f64,
    lean: f64,
    lift: f64,
    crouch: f64,
    paw_reach: f64,
    raised: f64,
    low: f64,
}

impl BalanceSilhouette {
    fn at(direction: f64, beat: u8, pace: BalancePace) -> Self {
        let i = beat as usize;
        // Body, free feet and paws each settle on a different beat. Small
        // shifts need only a palm; bigger ones read as a step or a low brace.
        let (lean, lift, crouch, paw_reach, raised, low) = match pace {
            BalancePace::Slow => (
                [1., 1., 0., 0.][i],
                0.,
                0.,
                [0., 1., 1., 0.][i],
                [2., 1., 2., 2.][i],
                3.,
            ),
            BalancePace::Medium => (
                [1., 1., 2., 2., 1., 0.][i],
                [0., 1., 2., 2., 1., 0.][i],
                0.,
                [1., 1., 2., 2., 1., 0.][i],
                [2., 1., 0., 0., 1., 2.][i],
                [3., 3., 4., 4., 3., 3.][i],
            ),
            BalancePace::Fast => (
                [2., 2., 3., 3., 2., 1., 0.][i],
                [0., 1., 2., 2., 1., 0., 0.][i],
                // One compression at impact. Don't dip again as the free
                // feet come down; the paws and lean finish the recovery.
                [1., 1., 0., 0., 0., 0., 0.][i],
                [1., 2., 3., 3., 2., 1., 0.][i],
                [1., 0., -1., -1., 0., 1., 2.][i],
                [2., 1., 1., 2., 3., 3., 3.][i],
            ),
        };
        Self {
            direction,
            lean,
            lift,
            crouch,
            paw_reach,
            raised,
            low,
        }
    }
}

fn draw_gait_leg(
    px: &mut impl FnMut(f64, f64, f64, f64, u32),
    hip: f64,
    foot: f64,
    hip_y: f64,
    sole: f64,
    color: u32,
) {
    // Four shallow connected steps keep the figure reading as weight on a
    // limb, rather than a detached foot or a long horizontal pixel rail.
    let mut previous = hip;
    for j in 0..4 {
        let t = (j + 1) as f64 / 4.0;
        let x = hip + (foot - hip) * t;
        let y = hip_y + (sole - hip_y) * (t - 0.25);
        let h = (sole - hip_y) * 0.25;
        let (left, right) = match j {
            3 => (x, x),
            2 => (foot.min(previous), foot.max(previous)),
            _ => (x.min(previous), x.max(previous)),
        };
        px(left, y, right - left + 1.0, h, color);
        previous = x;
    }
}

const CHASE_PLANT_TIME: f64 = 0.18;
const GAIT_TOES: [f64; 4] = [-5., -3., 2., 4.];
const RUN_QUARTERS: [f64; 4] = [13., 12.5, 16., 14.];

fn run_phase(distance: f64, quarter: f64) -> (usize, f64) {
    let length = 2.0 * quarter;
    let cycle = (distance / length).floor() as usize;
    (cycle % 2, distance.rem_euclid(length) / length)
}

fn run_foot(i: usize, cell: f64, quarter: f64, swing: usize, progress: f64) -> (f64, f64) {
    let smooth = progress * progress * (3.0 - 2.0 * progress);
    let (travel, lift) = if i / 2 == swing {
        (
            (2.0 * smooth - 1.0) * quarter,
            (std::f64::consts::PI * progress).sin() * 3.1,
        )
    } else {
        ((1.0 - 2.0 * progress) * quarter, 0.0)
    };
    let clearance = ((2.0 * quarter + 2.5 - 4.0 * cell) / (2.0 * cell)).max(0.0);
    let spread = if i < 2 { -clearance } else { clearance };
    (GAIT_TOES[i] + spread + travel / cell, -lift)
}

/// Visible toes of a running pet in sprite pixels from rest, height upwards.
pub(crate) fn run_feet(p: &Pet) -> [(f64, f64); 4] {
    let cell = UNIT * p.display_scale.clamp(0.5, 3.0);
    let quarter = RUN_QUARTERS[p.motion_profile()];
    let (swing, progress) = run_phase(p.walk_distance, quarter);
    std::array::from_fn(|i| {
        let (x, y) = run_foot(i, cell, quarter, swing, progress);
        ((x - GAIT_TOES[i]) * UNIT, -y * UNIT)
    })
}

/// Whether the pet is drawn by the new rig, not by the 0.17.1 code.
#[doc(hidden)]
pub fn drawn_by_rig(pet: &Pet) -> bool {
    crate::rig::owns(pet)
}

/// Brief presentation handoff. Physical facing and position remain authoritative.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChasePlant {
    at: f64,
    x: f64,
    /// Previous toes in world order: horizontal offset from x, local sole height.
    feet: [(f64, f64); 4],
    bob: f64,
}
impl ChasePlant {
    pub(crate) fn active(self, now: f64) -> bool {
        (0.0..CHASE_PLANT_TIME).contains(&(now - self.at))
    }

    fn foot(self, i: usize, frame: ChaseFootprint, target: (f64, f64)) -> (f64, f64) {
        let index = if frame.direction < 0. { 3 - i } else { i };
        let (from_x, from_y) = self.feet[index];
        let from_x = (self.x - frame.x + from_x) * frame.direction / frame.cell - 0.5;
        let t = ((frame.now - self.at) / CHASE_PLANT_TIME).clamp(0., 1.);
        let weight = corner_ease(t);
        // The outgoing support gets a short loaded contact. The next
        // support can touch down before that pair releases, never after it.
        let loaded = from_y == 0.;
        let place_from = if loaded {
            corner_ease((t - 0.34) / 0.66)
        } else {
            weight
        };
        let sole = if loaded && !frame.running && t > 0.48 {
            // On a brake, set down the free paws before picking up the
            // loaded pair to close the stance, rather than sliding all four.
            -((t - 0.48) / 0.52 * std::f64::consts::PI).sin() * 0.75
        } else if (loaded && t < 0.48) || (target.1 == 0. && t > 0.32) {
            0.
        } else {
            from_y * (1. - weight) + target.1 * weight
        };
        (from_x * (1. - place_from) + target.0 * place_from, sole)
    }

    fn bob(self, now: f64, target: f64) -> f64 {
        let t = ((now - self.at) / CHASE_PLANT_TIME).clamp(0., 1.);
        let weight = corner_ease(t);
        self.bob * (1. - weight) + target * weight + (t * std::f64::consts::PI).sin() * 0.55
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ChaseFootprint {
    now: f64,
    x: f64,
    cell: f64,
    direction: f64,
    distance: f64,
    sampled: f64,
    running: bool,
    quarter: f64,
    prior: Option<ChasePlant>,
}

impl ChaseFootprint {
    pub(crate) fn of(p: &Pet) -> Self {
        let squash = (p.squash.clamp(0., 1.) * 4.).round() / 4.;
        Self {
            now: p.time,
            x: p.pos.x,
            cell: 5. * (1. + squash * 0.16) * p.display_scale.clamp(0.5, 3.0),
            direction: if p.facing < 0. { -1. } else { 1. },
            distance: p.walk_distance,
            sampled: p.sampled_walk_distance,
            running: p.state == State::Chase,
            quarter: RUN_QUARTERS[p.motion_profile()],
            prior: p.chase_plant.filter(|old| old.active(p.time)),
        }
    }

    pub(crate) fn plant(self, at: f64) -> ChasePlant {
        let stance = run_phase(self.distance, self.quarter);
        let feet = std::array::from_fn(|world_index| {
            let i = if self.direction < 0. {
                3 - world_index
            } else {
                world_index
            };
            let current = run_foot(i, self.cell, self.quarter, stance.0, stance.1);
            let (x, y) = self.prior.map_or(current, |old| old.foot(i, self, current));
            (self.direction * (x + 0.5) * self.cell, y)
        });
        let passing = ((self.sampled / self.quarter + 1e-8).floor() as u64) % 2 == 1;
        let bob = if passing { -1. } else { 0. };
        ChasePlant {
            at,
            x: self.x,
            feet,
            bob: self.prior.map_or(bob, |old| old.bob(self.now, bob)),
        }
    }
}

fn ambient_breath(p: &Pet, tick: u64, state_time: f64, resting: bool) -> (u64, bool) {
    // Fixed traits vary cadence and phase without changing the RNG or physics.
    let profile = p.motion_profile();
    let period = if p.state == State::Sleep {
        [55, 45, 67, 51][profile]
    } else {
        [40, 29, 51, 34][profile]
    };
    let cycle = (tick % period + p.id.wrapping_sub(1) % 120 * 17) % period;
    let inhale = if p.catching_breath() {
        (2.0 / 12.0..6.0 / 12.0).contains(&state_time)
    } else {
        resting && cycle < period / 3
    };
    (cycle, inhale)
}

fn seat_tuck(state_time: f64) -> f64 {
    (2.0 - (state_time * 12.0).floor()).max(0.0)
}

/// Quiet gestures rise from rest. A laptop can keep an existing seat.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RestExit {
    depth: f64,
    closed: bool,
}

impl RestExit {
    /// Outgoing seat depth in cells, and whether the eyes were closed.
    pub(crate) fn shape(self) -> (f64, bool) {
        (self.depth, self.closed)
    }

    pub(crate) fn capture(p: &Pet, next: State) -> Option<Self> {
        if p.dragging
            || !matches!(
                next,
                State::Idle | State::Dance | State::Wave | State::LookAround | State::Laptop
            )
        {
            return None;
        }
        // A short Idle can end before the first standing pose.
        if p.state == State::Idle && p.state_time < 0.25 {
            let last = p.rest_exit?;
            let t = pose_time(p.state_time);
            return Some(Self {
                depth: last.depth * (1.0 - t * 4.0),
                closed: last.closed && t < 1.0 / 12.0,
            });
        }
        let (lift, closed) = match p.state {
            State::Sleep => {
                let pose = SleepToSit::capture(p);
                (pose.rise, pose.closed)
            }
            State::Sit => {
                let pose = SleepOrigin::capture(p);
                (pose.lift, pose.carried.is_some_and(|last| last.closed))
            }
            _ => return None,
        };
        Some(Self {
            depth: (3.0 - lift).max(0.0),
            closed,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SleepOrigin {
    seated: bool,
    lift: f64,
    /// Pose from an interrupted, not-yet-neutral Sleep-to-Sit handoff.
    carried: Option<SleepToSit>,
}
impl SleepOrigin {
    pub(crate) fn capture(p: &Pet) -> Self {
        use crate::engine::corner_ease;
        let seated = matches!(p.state, State::Sit | State::Ledge);
        let state_time = pose_time(p.state_time);
        if p.state == State::Sit && state_time < 0.25 {
            if let Some(last) = p.sleep_to_sit {
                let blend = corner_ease(state_time * 4.0);
                let remaining = 1.0 - blend;
                let carried = SleepToSit {
                    rise: last.rise * remaining,
                    torso_extra: last.torso_extra * remaining,
                    paws_visible: last.paws_visible,
                    folded: last.folded * remaining,
                    hand_height: last.hand_height,
                    closed: last.closed && state_time < 1.0 / 12.0,
                    cheeks: last.cheeks * remaining + blend,
                };
                return Self {
                    seated: !carried.paws_visible,
                    lift: carried.rise,
                    carried: Some(carried),
                };
            }
        }
        let resting = matches!(p.state, State::Idle | State::Sit)
            && !p.dragging
            && p.social.is_none()
            && state_time >= 0.5;
        let tick = (pose_time(p.time) * 12.0).round() as u64;
        let (_, inhale) = ambient_breath(p, tick, state_time, resting);
        let tuck = if p.state == State::Sit {
            seat_tuck(state_time)
        } else if seated {
            0.0
        } else {
            3.0
        };
        let breath = if p.state == State::Idle && crate::rig::owns(p) {
            // Go down from the height that is really on screen.
            let pose = crate::rig::pose(p);
            ((pose.sq - 1.0) * 40.0 + pose.y) / UNIT
        } else {
            f64::from(inhale)
        };
        Self {
            seated,
            lift: tuck + breath,
            carried: None,
        }
    }

    fn resumed(self, t: f64) -> Option<SleepToSit> {
        use crate::engine::corner_ease;
        let from = self.carried.filter(|_| t < SLEEP_SETTLE_TIME)?;
        let rise = 1.0 - corner_ease(t * 4.0);
        let fold = corner_ease((t - 1.0 / 12.0) * 4.0);
        Some(SleepToSit {
            rise: from.rise * rise,
            torso_extra: from.torso_extra * rise,
            paws_visible: from.paws_visible && rise > 0.0,
            folded: from.folded + (1.0 - from.folded) * fold,
            hand_height: from.hand_height + (4.0 - from.hand_height) * fold,
            closed: from.closed || t >= 2.0 / 12.0,
            cheeks: from.cheeks * (1.0 - fold),
        })
    }
}

/// Presentation snapshot of an already seated/sleeping pose. The Sit
/// command has already taken effect; only the sprite completes this beat.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SleepToSit {
    rise: f64,
    torso_extra: f64,
    paws_visible: bool,
    folded: f64,
    hand_height: f64,
    closed: bool,
    cheeks: f64,
}
impl SleepToSit {
    pub(crate) fn capture(p: &Pet) -> Self {
        use crate::engine::corner_ease;
        let t = pose_time(p.state_time);
        let tick = (pose_time(p.time) * 12.0).round() as u64;
        let (_, inhale) = ambient_breath(p, tick, t, !p.dragging && p.social.is_none() && t >= 0.5);
        let entry = p.sleep_origin;
        if let Some(current) = entry.and_then(|origin| origin.resumed(t)) {
            return current;
        }
        let lift = entry.map_or(0.0, |s| s.lift * (1.0 - corner_ease(t * 4.0)));
        let seated = entry.is_some_and(|s| s.seated);
        let folded = entry.map_or(1.0, |_| corner_ease((t - 1.0 / 12.0) * 4.0));
        Self {
            rise: lift + f64::from(inhale),
            torso_extra: if seated { lift } else { 0.0 } + f64::from(inhale),
            paws_visible: lift > 0.0 && !seated,
            folded,
            hand_height: if inhale { 5.0 } else { 4.0 },
            closed: entry.is_none() || t >= 2.0 / 12.0,
            cheeks: if seated { 1.0 - folded } else { 0.0 },
        }
    }
}

/// The body as `frame` picks it, without trails, props and speech.
#[cfg(test)]
fn draw_claude(c: &mut Canvas, p: &Pet) {
    if crate::rig::owns(p) {
        crate::rig::draw(c, p, 0.0);
    } else {
        draw_claude_old(c, p);
    }
}

/// The 0.17.1 drawing. States move from here to `rig` batch by batch.
fn draw_claude_old(c: &mut Canvas, p: &Pet) {
    let animation_time = pose_time(p.time);
    let state_time = pose_time(p.state_time);
    let tick = (animation_time * 12.0).round() as u64;
    let offset = p.id.wrapping_sub(1) % 120 * 17;
    let resting = matches!(p.state, State::Idle | State::Sit | State::Sleep)
        && !p.dragging
        && p.social.is_none()
        && state_time >= 0.5;
    let profile = p.motion_profile();
    let (cycle, inhale) = ambient_breath(p, tick, state_time, resting);
    let free_look = p.attention_target.is_none() && p.gaze.x.abs() < 0.08 && p.gaze.y.abs() < 0.08;
    let balance = p
        .balance_pose()
        .map(|(direction, beat, pace)| BalanceSilhouette::at(direction, beat, pace));
    let balance_lean = balance.map(|pose| pose.direction * pose.lean);
    let glance = if let Some(lean) = balance_lean {
        lean
    } else if resting && p.state != State::Sleep && free_look {
        let span = [111, 85, 144, 67][profile];
        let beat = (tick % span + offset) % span;
        if (10..10 + [7, 4, 12, 8][profile]).contains(&beat) {
            1.0
        } else if (span / 2..span / 2 + [4, 6, 7, 10][profile]).contains(&beat) {
            -1.0
        } else {
            0.0
        }
    } else {
        0.0
    };
    let palette = crate::palette::Palette::from_rgb(p.body_color);
    let grip = p.corner_grip();
    let sitting = (matches!(p.state, State::Sit | State::Sleep)
        || (p.state == State::Ledge && grip.is_none()))
        || (!p.dragging
            && p.state == State::Social
            && p.social
                .is_some_and(|s| s.kind == SocialKind::Leapfrog && s.role == SocialRole::Partner));
    let moving = matches!(
        p.state,
        State::Walk | State::Run | State::Chase | State::Approach
    );
    let crouching = p.state == State::Crouch && !p.dragging;
    let air = matches!(p.state, State::Fall | State::Jump | State::Thrown);
    let running = matches!(p.state, State::Run | State::Chase) && !p.dragging;
    let walking = matches!(p.state, State::Walk | State::Approach) && !p.dragging;
    // Sample ballistic velocity at the beginning of the pose. Keep the apex
    // readable for at least one tick even on a 240 Hz physics loop.
    let vy = p.vel.y - crate::engine::GRAVITY * (p.state_time - state_time);
    let rising = p.state == State::Jump && vy < -95.0;
    let descending = matches!(p.state, State::Jump | State::Fall) && vy > 95.0;
    let landing_brace =
        p.state == State::Land && !p.dragging && state_time < 0.25 && p.squash >= 0.375;

    // A slow walk has longer contacts. Running covers more ground per
    // step, so we never strobe between the same two poses at 150 px/s.
    let quarter = if running {
        RUN_QUARTERS[profile]
    } else {
        [8., 6., 10., 7.][profile]
    };
    // A moved perch takes over the entire balance silhouette; an idle
    // walk settle must not add its old gait lean on top of the new reaction.
    let settle = if p.state == State::Idle && !p.dragging && balance.is_none() {
        p.walk_idle_distance
            .filter(|_| p.state_time < WALK_SETTLE_TIME)
    } else {
        None
    };
    let walk = if walking {
        Some((p.walk_distance, 1.0))
    } else {
        settle.map(|distance| (distance, 1.0 - p.state_time / WALK_SETTLE_TIME))
    };
    let walk_step = walk.map(|(distance, blend)| {
        let cycle = (distance / (2.0 * quarter)).floor() as usize;
        let within = distance.rem_euclid(2.0 * quarter);
        (cycle % 2, within, blend)
    });
    let stride = ((p.sampled_walk_distance / quarter + 1e-8).floor() as u64) % 4;
    let passing = stride % 2 == 1;
    let phase = (stride / 2) as usize;
    let walk_load = walk_step.map_or(0., |(swing, _, blend)| {
        if swing == 0 {
            0.5 * blend
        } else {
            -0.5 * blend
        }
    });
    let push_off = running && passing;
    let run_step = running.then(|| run_phase(p.walk_distance, quarter));
    let chase_plant = p.chase_plant.filter(|plant| {
        !p.dragging
            && balance.is_none()
            && p.social.is_none()
            && matches!(p.state, State::Chase | State::Idle)
            && plant.active(p.time)
    });
    let chase_frame = chase_plant.map(|plant| (plant, ChaseFootprint::of(p)));
    let climbing = p.state == State::Climb && !p.dragging;
    // Six deliberate holds per second: reach, grip, pull on each side.
    // Positions remain tied to the real window; the pose never moves it.
    let climb_phase = (state_time * 6.0).floor() as usize % 6;
    let pull = climb_phase % 3 == 2;
    let brace = descending && vy >= 450.0;
    let launch = rising && vy < -450.0;
    let edge_climbing = climbing && !p.climb_front;
    let (gap, rim_x, open) = grip.unwrap_or((0., 0., 0.));
    let rim_x = rim_x / UNIT;
    let reach = corner_ease((79. - gap) / 25.);
    let load = corner_ease((73. - gap) / 15.) * corner_ease(gap / 31.);
    let profile_shape = if grip.is_some() {
        1. - open
    } else {
        f64::from(edge_climbing)
    };
    let social = if !p.dragging { p.social.as_ref() } else { None };
    // The first pet raises a palm; the other answers two ticks later.
    // Spacing may turn a walker around, so remember the original side.
    let sign_off = p.sign_off.filter(|cue| {
        !p.dragging
            && social.is_none()
            && matches!(p.state, State::Idle | State::Walk)
            && (0.0..crate::social::SIGN_OFF_DURATION).contains(&(p.time - cue.started))
    });
    let nod = sign_off.is_some_and(|cue| {
        cue.role == SocialRole::Partner && pose_time(p.time - cue.started) >= 2.0 / 12.0
    });
    let social_kind = social.map(|activity| activity.kind);
    // Local state clocks may restart independently while a pair remains active.
    let pair_time = social.map_or(state_time, |s| pose_time(s.elapsed));
    let partner = social.is_some_and(|s| s.role == SocialRole::Partner);
    let performing =
        |kind| social_kind == Some(kind) && pair_time < crate::social::duration(kind) - 0.15;
    let social_greeting = social_kind == Some(SocialKind::Greeting);
    let greeting_time = social.map_or(state_time, |s| {
        let delay = if s.role == SocialRole::Partner {
            crate::social::REPLY_DELAY
        } else {
            0.0
        };
        pose_time(s.elapsed) - delay
    });
    let watching_jump = social.is_some_and(|s| {
        s.kind == SocialKind::Leapfrog && s.role == SocialRole::Partner && p.state == State::Social
    });
    let social_high_five = social_kind == Some(SocialKind::HighFive);
    let social_dance = performing(SocialKind::DanceTogether);
    let social_comfort = performing(SocialKind::Comfort);
    let social_rough = social_kind == Some(SocialKind::RoughPlay);
    let dizzy = p.state == State::Dizzy && !p.dragging;
    let social_watching_laptop = social_kind == Some(SocialKind::ShareLaptop)
        && social.is_some_and(|activity| activity.role == SocialRole::Partner);
    let shared_laptop_owner = social_kind == Some(SocialKind::ShareLaptop)
        && social.is_some_and(|activity| activity.role == SocialRole::Initiator);
    let scene_scale = if p.display_scale.is_finite() {
        p.display_scale.clamp(0.75, 3.0)
    } else {
        1.0
    };
    let peer_dx = social.map_or(0.0, |activity| activity.partner_offset.x / scene_scale);
    let activity = if p.state == State::Activity && !p.dragging {
        p.activity.map(|id| id.spec())
    } else {
        None
    };
    let authored = activity
        .and_then(|spec| crate::pack_actions::frame(spec.id.index(), state_time, spec.duration));
    let replacement_props = authored.is_some_and(|frame| frame.replace_props);
    let showcase_pose = activity
        .and_then(|spec| crate::showcase::pose(spec.id.index(), state_time))
        .or_else(|| authored.map(|frame| frame.body));
    let activity_group = activity.map(|spec| spec.group);
    let activity_slug = activity.map_or("", |spec| spec.slug);
    let activity_food = activity_group == Some(ActivityGroup::Food);
    let activity_strength = activity_group == Some(ActivityGroup::Strength);
    let activity_nature = activity_group == Some(ActivityGroup::Nature);
    let activity_reflection = activity_group == Some(ActivityGroup::Reflection);
    let activity_celebration = activity_group == Some(ActivityGroup::Celebration);
    let activity_coding = activity_group == Some(ActivityGroup::Coding);
    let activity_laptop = matches!(
        activity_slug,
        "angry-at-laptop" | "writing-software-code" | "developer-pair-programming-scene"
    ) && !replacement_props;
    let expression = activity.and_then(|spec| {
        crate::pack_actions::expression(spec.id.index(), state_time, spec.duration)
    });
    let activity_angry = matches!(expression, Some(crate::pack_actions::Expression::Angry));
    let activity_sad = matches!(expression, Some(crate::pack_actions::Expression::Sad));
    let activity_lightning = activity_slug == "angry-powerful-lightning" && !replacement_props;
    let activity_wizard = activity_slug == "artboard-2cla3" && !replacement_props;
    let activity_document = activity_slug == "reading-data-document" && !replacement_props;
    let activity_malware = activity_slug == "malware-detection-window" && !replacement_props;
    let activity_ninja = activity_slug == "stealth-ninja-security" && !replacement_props;
    // Opposite hands answer across the same downbeat.
    // A Sit command takes effect immediately. Fold the *last* solo pose
    // over four sprite ticks without advancing the beat or moving the root.
    let sit_from_dance = p.sit_from_dance.filter(|_| {
        p.state == State::Sit && !p.dragging && social.is_none() && state_time < 4.0 / 12.0
    });
    let folded = if sit_from_dance.is_some() {
        // Mostly linear: a full smoothstep drops the leading paw too far
        // in the middle two frames when the shoulders are also descending.
        let t = state_time / (4.0 / 12.0);
        (2.0 * t + corner_ease(t)) / 3.0
    } else {
        0.0
    };
    let (solo_clock, solo_duration) = sit_from_dance
        .map(|(t, duration)| (pose_time(t), duration))
        .unwrap_or((state_time, p.state_duration));
    let dance_clock = if social_dance { pair_time } else { solo_clock };
    let dance_beat =
        ((dance_clock * 4.0).floor() as usize + 2 * usize::from(social_dance && partner)) % 4;
    let solo_dance = (p.state == State::Dance && !p.dragging) || sit_from_dance.is_some();
    let dancing = solo_dance || social_dance;
    // The paired scene has its own shared beat and sign-off. A solo dance
    // instead gathers and settles its weight around the existing dance clock.
    let solo_remaining = if solo_duration > 0.0 {
        (solo_duration - solo_clock).max(0.0)
    } else {
        f64::INFINITY
    };
    let solo_strength = if solo_dance {
        corner_ease((solo_clock - 1.0 / 12.0) / (3.0 / 12.0))
            * corner_ease((solo_remaining - 1.0 / 12.0) / (3.0 / 12.0))
            * (1.0 - folded)
    } else {
        1.0
    };
    let dance_load =
        |t| corner_ease(t / (2.0 / 12.0)) * (1.0 - corner_ease((t - 2.0 / 12.0) / (2.0 / 12.0)));
    let solo_load = if solo_dance {
        0.6 * (dance_load(solo_clock) + dance_load(solo_remaining)) * (1.0 - folded)
    } else {
        0.0
    };
    let wave_left = p.state_duration - state_time;
    let manual_wave = p.state == State::Wave
        && !p.dragging
        && (p.state_duration <= 0.0 || wave_left > 1.0 / 12.0);
    let waving = manual_wave || (social_greeting && (0.0..1.35).contains(&greeting_time));
    let typing = p.state == State::Laptop && !p.dragging;
    let typing_pose = typing || activity_coding;
    let laptop_front = typing || activity_laptop;
    let stretching = p.state == State::Stretch && !p.dragging;
    let ease = |t: f64| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let stretch_prep = if stretching && p.wake_stretch {
        1.0 - ease(state_time / 0.25)
    } else {
        0.0
    };
    let stretch_amount = if stretching {
        let left = p.state_duration - state_time - 1.0 / 12.0;
        let settle = if p.state_duration > 0.0 {
            ease(left / 0.25)
        } else {
            1.0
        };
        let reach = ease(state_time / if p.wake_stretch { 0.42 } else { 0.25 });
        reach.min(settle)
    } else {
        0.0
    };
    let sleep_start = p
        .sleep_origin
        .filter(|_| p.state == State::Sleep && !p.dragging);
    let sleep_resume = sleep_start.and_then(|origin| origin.resumed(state_time));
    // Body sinks first on the same support, then the little hands fold.
    let sit_from_sleep = p
        .sleep_to_sit
        .filter(|_| p.state == State::Sit && !p.dragging);
    let sit_blend = ease(state_time * 4.0);
    let sleep_rise = sleep_start.map_or(0.0, |origin| origin.lift * (1.0 - ease(state_time * 4.0)))
        + sit_from_sleep.map_or(0.0, |last| last.rise * (1.0 - sit_blend));
    let sleep_hands = sleep_resume.map_or_else(
        || sleep_start.map_or(1.0, |_| ease((state_time - 1.0 / 12.0) * 4.0)),
        |visible| visible.folded,
    );
    let sleep_padding = sleep_resume.map_or_else(
        || {
            if sleep_start.is_some_and(|origin| origin.seated) {
                sleep_rise
            } else {
                0.0
            }
        },
        |visible| visible.torso_extra,
    );
    let seat_padding =
        sleep_padding + sit_from_sleep.map_or(0.0, |last| last.torso_extra * (1.0 - sit_blend));
    let looking = p.state == State::LookAround && !p.dragging;
    let laptop_phase = if activity_laptop {
        let duration = activity.map_or(3.8, |spec| spec.duration).max(0.1);
        (state_time / duration * 10.0).clamp(0.0, 10.0)
    } else {
        pair_time.clamp(0.0, 10.0)
    };
    let sharing_laptop = shared_laptop_owner || social_watching_laptop;
    // The solo command has a timed exit rather than a social handoff.
    // Leave its last held pose upright, with no prop to pop off at Idle.
    let solo_finish = (typing && social.is_none() && p.state_duration > 0.0)
        .then(|| SoloLaptopFinish::at(p.state_duration - state_time));
    let laptop_ease = |a, b| corner_ease((laptop_phase - a) / (b - a));
    let (shared_seat, shared_reach) = if shared_laptop_owner {
        (
            laptop_ease(0.0, 0.6) * (1.0 - laptop_ease(9.1, 9.75)),
            laptop_ease(0.45, 1.2) * (1.0 - laptop_ease(8.85, 9.60)),
        )
    } else if social_watching_laptop {
        (
            laptop_ease(0.23, 0.92) * (1.0 - laptop_ease(8.95, 9.64)),
            laptop_ease(1.13, 1.83) * (1.0 - laptop_ease(8.6, 9.28)),
        )
    } else {
        (0.0, 0.0)
    };
    let angry = p.satisfaction < 30.0 || activity_angry;
    let bob = if let Some(pose) = showcase_pose {
        pose.bob
    } else if nod || p.returning_nod() {
        1.0
    } else if grip.is_some() {
        // Loading the wrist raises the shoulder; the knees lift around it.
        -(if pull && climbing { 1. - reach } else { 0. }) - 1.35 * load
    } else if social_high_five {
        let delay = if partner { 2.0 / 12.0 } else { 0.0 };
        let weight = |a, b, c| {
            corner_ease((pair_time - a) / (b - a)) * (1.0 - corner_ease((pair_time - b) / (c - b)))
        };
        // Briefly gather weight on the planted feet, then yield on impact.
        0.75 * weight(delay, delay + 2.0 / 12.0, delay + 4.0 / 12.0)
            + 0.90 * weight(9.0 / 12.0, 10.0 / 12.0, 14.0 / 12.0)
    } else if let Some(pose) = balance {
        pose.crouch
    } else if climbing {
        if pull {
            -1.0
        } else {
            0.0
        }
    } else if dancing {
        -f64::from(alt(dance_clock, 4.0)) * solo_strength + solo_load
    } else if p.state == State::Hold {
        if alt(animation_time, 3.0) {
            0.0
        } else {
            -1.0
        }
    } else if let Some((_, within, blend)) = walk_step {
        (if within < quarter { 0.5 } else { -1.0 }) * blend
    } else if inhale || push_off {
        -1.0
    } else {
        0.0
    };
    let bob = chase_plant.map_or(bob, |plant| plant.bob(p.time, bob));
    // Lower the torso over three poses. Use the full-height body as
    // support until the last pixel settles; never move the feet anchor.
    let tuck = if p.state == State::Sit
        && !p.dragging
        && sit_from_sleep.is_none()
        && sit_from_dance.is_none()
    {
        seat_tuck(state_time)
    } else {
        0.0
    };
    let laptop_tuck = if typing && social.is_none() {
        seat_tuck(state_time).min(p.rest_exit.map_or(3.0, |last| 3.0 - last.depth))
    } else {
        0.0
    };
    let rest_exit = p.rest_exit.filter(|_| {
        !p.dragging
            && social.is_none()
            && matches!(
                p.state,
                State::Idle | State::Dance | State::Wave | State::LookAround
            )
            && state_time < 0.25
    });
    let seat_depth = rest_exit.map_or(0.0, |last| last.depth * (1.0 - state_time * 4.0));
    let top = if sharing_laptop {
        // Knees fold onto the planted feet, then both actors are upright
        // again before the coordinator ends the scene.
        -11.0 + 3.0 * shared_seat
    } else if sit_from_dance.is_some() {
        -11.0 + 3.0 * folded
    } else if typing {
        -8.0 - solo_finish.map_or(0.0, |finish| 3.0 * finish.rise)
    } else if crouching || sitting {
        -8.0
    } else {
        -11.0
    } + bob
        - tuck
        - laptop_tuck
        + seat_depth
        + 3.0 * stretch_prep
        - sleep_rise;
    let (drag_grip, drag_lag, drag_weight) = p.pointer_drag_appearance().unwrap_or((
        crate::Vec2::new(0.0, -35.0),
        crate::Vec2::default(),
        f64::from(p.dragging),
    ));
    let drag_x = drag_lag.x * p.facing.signum() / UNIT;
    let drag_y = drag_lag.y / UNIT;
    let drape = |y: f64| drag_weight * drag_x * ((y - drag_grip.y / UNIT) / 7.0).clamp(-0.75, 1.0);
    let displace = |a, b| a + (b - a) * drag_weight;
    let slack = (p.time * 8.5).sin();
    // While the body is being let go, open into the *next* falling pose
    // rather than snapping open on the first 12 Hz descent frame.
    let drag_descent = if drag_weight > 0.0 && p.state == State::Fall {
        corner_ease((p.vel.y - 40.0) / 110.0)
    } else {
        0.0
    };

    let upper_shift = std::cell::Cell::new(0.0);
    let squash = if activity.is_some() || grip.is_some() || p.state == State::Hold || p.dragging {
        0.
    } else {
        p.squash.clamp(0.0, 1.0)
    };
    let squash = (squash * 4.).round() / 4.;
    let sx = 1. + squash * 0.16;
    let sy = 1. - squash * 0.32;
    // A half-cell walk lean can land on a pixel tie. Reflect the same
    // rounded bounds as the face, including for the moving feet.
    let horizontal = |x: f64, w: f64, sx: f64| {
        let start = FEET_X + (x + upper_shift.get()) * UNIT * sx;
        let width = w * UNIT * sx;
        if p.facing >= 0.0 {
            (start, width)
        } else if walking {
            let right = (start + width).round();
            (2. * FEET_X - right, right - start.round())
        } else {
            (FEET_X + (-x - w - upper_shift.get()) * UNIT * sx, width)
        }
    };
    let mut px = |x: f64, y: f64, w: f64, h: f64, col: u32| {
        let (left, width) = horizontal(x, w, sx);
        c.rect(left, FEET_Y + y * 5.0 * sy, width, h * 5.0 * sy, col);
    };
    for (i, lx) in GAIT_TOES.iter().enumerate() {
        if let Some(pose) = showcase_pose {
            let lifted = pose.lifted_pair == Some(i / 2);
            let leg_top = (-3.0 + bob).min(-4.0);
            px(
                *lx,
                leg_top,
                1.0,
                -leg_top - if lifted { 2.0 } else { 0.0 },
                palette.shadow,
            );
        } else if grip.is_some() {
            let traditional = if i / 2 == climb_phase / 3 {
                if pull {
                    1.
                } else {
                    2.
                }
            } else {
                0.
            };
            let tuck = if i / 2 == 0 {
                2.5 * corner_ease((65. - gap) / 55.)
            } else {
                2.2 * corner_ease((51. - gap) / 48.)
            };
            let lift = (traditional * (1. - reach) + tuck * reach) * (1. - open);
            let hip_y = (-4.0_f64).min(top + 7.55);
            let hip_x = (*lx - lift * 0.42).max(-6.1 + 2. * profile_shape);
            px(hip_x, hip_y, 1., -lift - hip_y, palette.shadow);
        } else if let Some(pose) = balance {
            // The side under the lean takes the weight first. Fold the
            // free side in as it lifts; the supporting feet stay anchored.
            let local_direction = pose.direction * p.facing.signum();
            let free_pair = usize::from(local_direction < 0.0);
            let lift = if i / 2 == free_pair { pose.lift } else { 0.0 };
            let leg_top = (-3.0 + bob).min(-3.0);
            let bend = if lift == 2.0 {
                (pose.lean - 1.0) * local_direction
            } else {
                0.0
            };
            let foot_x = *lx + bend;
            px(foot_x, leg_top, 1.0, -leg_top - lift, palette.shadow);
            if lift > 0.0 {
                // The high/returning outer foot can sit beyond the shifted
                // belly. Stitch its top into the hip without moving its tip.
                let torso_left = -6.0 + pose.lean * local_direction;
                let hip_x = foot_x.clamp(torso_left, torso_left + 11.0);
                if hip_x != foot_x {
                    px(
                        foot_x.min(hip_x),
                        leg_top - 0.6,
                        (hip_x - foot_x).abs() + 1.0,
                        1.2,
                        palette.shadow,
                    );
                }
            }
        } else if let Some((plant, frame)) = chase_frame {
            let target = run_step.map_or((*lx, 0.), |(swing, progress)| {
                run_foot(i, frame.cell, quarter, swing, progress)
            });
            let (foot, sole) = plant.foot(i, frame, target);
            let hip_y = (-3.0 + bob).min(sole - 0.8);
            draw_gait_leg(&mut px, *lx, foot, hip_y, sole, palette.shadow);
        } else if let Some((swing, within, blend)) = walk_step {
            // Local foot coordinates cancel translational root travel while
            // planted. The continued stance of the outgoing pair is two
            // quarters older. Only after release may that pair travel forward.
            let outgoing = i / 2 == swing;
            let lead = 1.5 * quarter;
            let (offset, lift) = if !outgoing {
                (lead - within, 0.0)
            } else if within < quarter {
                (lead - 2.0 * quarter - within, 0.0)
            } else {
                let t = (within - quarter) / quarter;
                let eased = t * t * (3.0 - 2.0 * t);
                (
                    (2.0 * eased - 1.0) * lead,
                    (std::f64::consts::PI * t).sin() * 2.4,
                )
            };
            let unit = 5.0 * sx * p.display_scale.clamp(0.5, 3.0);
            // The two inner toes must not collapse into one mark when a
            // wide stride crosses the sprite at small display scales.
            let clearance = ((2.0 * quarter + 2.5 - 4.0 * unit) / (2.0 * unit)).max(0.0);
            let spread = if i < 2 { -clearance } else { clearance };
            let hip = *lx + walk_load * 0.75;
            let foot = *lx + (spread + offset / unit) * blend;
            let sole = -lift * blend;
            let hip_y = (-3.0 + bob).min(sole - 0.8);
            draw_gait_leg(&mut px, hip, foot, hip_y, sole, palette.shadow);
        } else if let Some((swing, progress)) = run_step {
            // The same 2*quarter stride as before, with the heel now pinned
            // against actual root travel instead of a held local offset.
            // The other pair takes off and swings back to the next contact.
            let cell = 5.0 * sx * p.display_scale.clamp(0.5, 3.0);
            let (foot, sole) = run_foot(i, cell, quarter, swing, progress);
            let hip_y = (-3.0 + bob).min(sole - 0.8);
            draw_gait_leg(&mut px, *lx, foot, hip_y, sole, palette.shadow);
        } else if climbing {
            let pair_phase = climb_phase / 3;
            let pair = i / 2;
            let lifted = pair == pair_phase;
            px(
                *lx,
                -4.0,
                1.0,
                if lifted {
                    if pull {
                        3.0
                    } else {
                        2.0
                    }
                } else {
                    4.0
                },
                palette.shadow,
            );
        } else if crouching {
            px(*lx, -2.0, 1.0, 2.0, palette.shadow);
        } else if typing_pose {
            px(*lx, -3.0, 1.0, 3.0, palette.shadow);
        } else if stretching {
            let splay = if i % 2 == 0 { -1.0 } else { 1.0 };
            let hip_y = (top + 8.0).min(0.0);
            px(
                *lx + splay * stretch_amount,
                hip_y,
                1.0,
                -hip_y,
                palette.shadow,
            );
        } else if dancing {
            let pair_phase = dance_beat % 2;
            let lifted = i / 2 == pair_phase;
            if solo_dance {
                let hip_y = -3.0 + bob + 3.0 * folded;
                let lift = if lifted { 2.0 * solo_strength } else { 0.0 };
                px(*lx, hip_y, 1.0, -hip_y - lift, palette.shadow);
            } else {
                px(
                    *lx,
                    -4.0,
                    1.0,
                    if lifted { 2.0 } else { 4.0 },
                    palette.shadow,
                );
            }
        } else if drag_weight > 0.0 || p.dragging {
            let side = if i / 2 == 0 { -1.0 } else { 1.0 };
            let hip_y = displace(-3.0, top + 7.1);
            let hip_x = *lx + drape(hip_y);
            let foot_x = *lx + drape(-0.3) + drag_weight * (drag_x * 0.38 + slack * 0.24 * side);
            let rest = if p.dragging { 0.0 } else { -1.0 + drag_descent };
            let sole = displace(rest, 0.1 + drag_y * 0.40 + slack * 0.40 * side);
            draw_gait_leg(&mut px, hip_x, foot_x, hip_y, sole, palette.shadow);
        } else if p.state == State::Hold {
            px(
                lx + if alt(animation_time, 3.0) == (i < 2) {
                    0.0
                } else {
                    1.0
                },
                -3.0 + bob,
                1.0,
                4.0,
                palette.shadow,
            );
        } else if p.state == State::Ledge {
            px(lx + 1.0, -1.0, 1.0, 3.5, palette.shadow);
        } else if sleep_rise > 0.0
            && (sleep_start.is_some_and(|origin| !origin.seated)
                || sit_from_sleep.is_some_and(|last| last.paws_visible))
        {
            let leg_top = (-3.0_f64).min(-sleep_rise);
            px(*lx, leg_top, 1.0, -leg_top, palette.shadow);
        } else if !sitting {
            let (x, y, h) = if launch {
                (*lx - 1.0, -3.0, 3.0)
            } else if brace {
                (*lx + if i / 2 == 0 { -1.0 } else { 1.0 }, -3.0, 3.0)
            } else if air && rising {
                (*lx + if i / 2 == 0 { -1.0 } else { 1.0 }, -3.0, 2.0)
            } else if air && descending {
                (*lx, -3.0, 3.0)
            } else if air {
                (*lx, -3.0, 2.0)
            } else if landing_brace {
                (*lx + if i / 2 == 0 { -1.0 } else { 1.0 }, -3.0, 3.0)
            } else {
                // Keep planted feet touching the floor and joined to the
                // torso even on the raised half of a stride.
                (*lx, -3.0 + bob, 3.0 - bob)
            };
            px(x, y, 1.0, h, palette.shadow);
        }
    }
    upper_shift
        .set(showcase_pose.map_or(glance * p.facing.signum() + walk_load, |pose| pose.body_x));
    if let Some(pose) = showcase_pose {
        // A short pixel staircase joins each shoulder and palm behind the
        // torso. Cross-body reaches are occluded instead of outlining a loop.
        for (shoulder, hand) in [(-8.0, pose.hands[0]), (6.0, pose.hands[1])] {
            let mut x = (shoulder + 1.0_f64).round() as i32;
            let mut y = (top + 3.0).round() as i32;
            let end_x = (hand.x + 1.0).round() as i32;
            let end_y = (hand.y + pose.bob + 1.0).round() as i32;
            let dx = (end_x - x).abs();
            let dy = -(end_y - y).abs();
            let sx = if x < end_x { 1 } else { -1 };
            let sy = if y < end_y { 1 } else { -1 };
            let mut error = dx + dy;
            loop {
                px(x as f64, y as f64, 1.0, 1.0, palette.body);
                if x == end_x && y == end_y {
                    break;
                }
                let twice = 2 * error;
                let previous_y = y;
                if twice >= dy {
                    error += dy;
                    x += sx;
                }
                if twice <= dx {
                    error += dx;
                    y += sy;
                }
                if previous_y != y {
                    px(x as f64, previous_y as f64, 1.0, 1.0, palette.body);
                }
            }
        }
    }
    let torso_shift = if showcase_pose.is_some() {
        0.0
    } else if activity_nature {
        0.3
    } else if climbing {
        if climb_phase < 3 {
            0.0
        } else {
            -0.2
        }
    } else {
        0.0
    };
    let torso_height = if crouching {
        7.0
    } else if sitting {
        8.0 + tuck + f64::from(inhale) + seat_padding
    } else {
        8.0
    };
    let torso_x = -6. + 2. * profile_shape;
    let torso_w = 12. - 3. * profile_shape;
    if (drag_weight * drag_x).abs() > 0.02 {
        // Shear the torso around the actual hit row. The body root and the
        // pixel row being pulled lead; the rest drapes in the opposite
        // direction. No rotation around the feet or fake pointer attachment.
        for row in 0..16 {
            let y = top + row as f64 * 0.5;
            px(torso_x + drape(y + 0.25), y, torso_w, 0.5, palette.body);
        }
    } else {
        px(
            torso_x + torso_shift,
            top,
            torso_w,
            torso_height,
            palette.body,
        );
    }
    px(
        torso_x + drape(top + torso_height - 0.5),
        top + torso_height - 1.,
        torso_w,
        1.,
        palette.shadow,
    );
    px(
        torso_x + 1. + drape(top + 0.5),
        top,
        3.,
        1.,
        palette.highlight,
    );
    drop(px);
    if laptop_front {
        let phase = solo_finish.map_or(laptop_phase, |finish| {
            laptop_phase + (10.0 - laptop_phase) * finish.close
        });
        draw_laptop(
            c,
            phase,
            solo_finish
                .map_or(0.0, |finish| finish.stow)
                .max(laptop_tuck / 2.0),
            FEET_X
                + if shared_laptop_owner {
                    (peer_dx * 0.5).clamp(-105.0, 105.0)
                } else {
                    0.0
                },
        );
    }
    let mut px = |x: f64, y: f64, w: f64, h: f64, col: u32| {
        let sx = 1.0
            + (((if activity.is_some() || grip.is_some() {
                0.0
            } else {
                p.squash.clamp(0.0, 1.0)
            }) * 4.0)
                .round()
                / 4.0)
                * 0.16;
        let sy = 1.0
            - (((if activity.is_some() || grip.is_some() {
                0.0
            } else {
                p.squash.clamp(0.0, 1.0)
            }) * 4.0)
                .round()
                / 4.0)
                * 0.32;
        let (left, width) = horizontal(x, w, sx);
        c.rect(left, FEET_Y + y * 5.0 * sy, width, h * 5.0 * sy, col);
    };
    let up = climbing
        || waving
        || stretching
        || p.dragging
        || matches!(
            p.state,
            State::Happy | State::Jump | State::Thrown | State::Hold | State::Climb
        );
    let arm = top
        + if up {
            0.0
        } else if crouching {
            2.0
        } else {
            3.0
        };
    if let Some(pose) = showcase_pose {
        for (shoulder_x, hand) in [(-8.0, pose.hands[0]), (6.0, pose.hands[1])] {
            let shoulder_y = top + 2.0;
            px(shoulder_x, shoulder_y, 2.0, 2.0, palette.body);

            px(hand.x, hand.y + pose.bob, 2.0, 2.0, palette.body);
            px(hand.x, hand.y + pose.bob, 1.0, 1.0, palette.highlight);
        }
    } else if landing_brace {
        // The palms overshoot on touchdown, then settle on the next pose.
        let drop = if state_time < 1.0 / 12.0 { 6.0 } else { 4.0 };
        px(-8.0, top + drop, 2.0, 2.0, palette.body);
        px(6.0, top + drop, 2.0, 2.0, palette.body);
    } else if let Some(pose) = balance {
        let reach = pose.paw_reach;
        let brace_left = pose.direction * p.facing.signum() < 0.0;
        let (left, right) = if brace_left {
            (pose.low, pose.raised)
        } else {
            (pose.raised, pose.low)
        };
        px(-8.0 - reach, top + left, 2.0 + reach, 2.0, palette.body);
        px(6.0, top + right, 2.0 + reach, 2.0, palette.body);
    } else if let Some(cue) = sign_off.filter(|cue| cue.role == SocialRole::Initiator) {
        let time = pose_time(p.time - cue.started);
        let forward = cue.direction * p.facing >= 0.0;
        let (hand, other): (f64, f64) = if forward { (6.0, -8.0) } else { (-8.0, 6.0) };
        if (1.0 / 12.0..3.0 / 12.0).contains(&time) {
            px(hand - hand.signum(), top - 1.0, 2.0, 2.0, palette.body);
            px(hand, top - 2.0, 2.0, 2.0, palette.body);
        } else {
            px(hand, top + 1.0, 2.0, 2.0, palette.body);
        }
        px(other, top + 3.0, 2.0, 2.0, palette.body);
    } else if moving && !p.dragging {
        // Counterbalance the advancing feet; arms pass neutral on contact.
        let reach = if running && profile == 1 {
            2.0
        } else if passing || running {
            1.0
        } else {
            0.0
        };
        let swing = if phase == 0 { reach } else { -reach };
        px(-8.0, top + 3.0 + swing, 2.0, 2.0, palette.body);
        px(6.0, top + 3.0 - swing, 2.0, 2.0, palette.body);
    } else if drag_weight > 0.0 || p.dragging {
        // Aim for the genuine airborne rest pose only after the hands are
        // free. No overhead grip or change to the body trajectory.
        for side in [-1.0_f64, 1.0] {
            let shoulder_y = top + 4.1;
            let shoulder_x = side * 5.2 + drape(shoulder_y);
            let rest_y = top
                + if p.dragging {
                    4.0
                } else if p.state == State::Thrown {
                    1.0
                } else {
                    2.0 + (1.5 + side * 0.5) * drag_descent
                };
            let wrist_y = displace(
                rest_y,
                (top + 6.65 + side * (drag_x * 0.45 + 0.65 * slack) + drag_y * 0.20)
                    .max(shoulder_y + 1.4),
            );
            let wrist_x = displace(side * 7.0, side * 6.8 + drag_x * 0.55) + drape(wrist_y);
            if drag_weight > 0.04 {
                for j in 0..6 {
                    let t = j as f64 / 5.0;
                    px(
                        shoulder_x + (wrist_x - shoulder_x) * t - 0.48,
                        shoulder_y + (wrist_y - shoulder_y) * t - 0.50,
                        1.1,
                        1.15,
                        palette.body,
                    );
                }
            }
            let paw_w = displace(2.0, 1.45);
            let paw_h = displace(2.0, 1.15);
            px(
                wrist_x - paw_w / 2.0,
                wrist_y - paw_h / 2.0,
                paw_w,
                paw_h,
                palette.body,
            );
        }
    } else if let Some((aim, reach, attached)) = p.cursor_arm_pose() {
        let center_x = aim.x * p.facing.signum() / UNIT - upper_shift.get();
        let center_y = aim.y / UNIT;
        let mix = |a, b, t| a + (b - a) * t;
        for side in [-1.0_f64, 1.0] {
            let shoulder_x = side * 4.9;
            let shoulder_y = top + 3.0;
            let rest_x = side * 7.0;
            let rest_y = top + 2.0 + if rising && side < 0.0 { 1.0 } else { 0.0 };
            let target_x = center_x + side * if attached { 2.0 } else { 2.45 };
            let target_y = center_y + if attached { 0.0 } else { 0.95 };
            // Keep the approaching/opening hand below the cursor and
            // shorten the approach ray to the same reachable limb length.
            let dv_x = target_x - shoulder_x;
            let dv_y = target_y - shoulder_y;
            let limited = if attached {
                1.0
            } else {
                (11.0 / dv_x.hypot(dv_y).max(1.0)).min(1.)
            };
            let palm_x = mix(rest_x, shoulder_x + dv_x * limited, reach);
            let palm_y = mix(rest_y, shoulder_y + dv_y * limited, reach);

            let elbow_x = side * (side * shoulder_x).max(side * palm_x + 0.8);
            let elbow_y = shoulder_y * 0.50 + (palm_y + 1.6) * 0.50;
            for (ax, ay, bx, by) in [
                (
                    shoulder_x,
                    shoulder_y,
                    mix(shoulder_x, elbow_x, reach),
                    elbow_y,
                ),
                (
                    mix(shoulder_x, elbow_x, reach),
                    elbow_y,
                    palm_x,
                    palm_y + 1.0,
                ),
            ] {
                let n = ((bx - ax).abs().max((by - ay).abs()) * 1.5)
                    .ceil()
                    .clamp(1.0, 24.0) as usize;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    px(
                        ax + (bx - ax) * t - 0.65,
                        ay + (by - ay) * t - 0.55,
                        1.3,
                        1.25,
                        palette.body,
                    );
                }
            }
            px(palm_x - 0.8, palm_y - 0.6, 1.6, 1.9, palette.body);
            if attached {
                px(palm_x - 0.5, palm_y - 0.6, 1.0, 0.7, palette.highlight);
            }
        }
    } else if p.state == State::Jump || p.state == State::Fall {
        // A trailing arm opens during ascent; both hands brace near the
        // floor. Never predict or alter the ballistic landing itself.
        let (rear, front) = if launch {
            (4.0, 0.0)
        } else if rising {
            (2.0, 0.0)
        } else if brace {
            (5.0, 5.0)
        } else if descending {
            (2.0, 3.0)
        } else {
            (1.0, 1.0)
        };
        px(-8.0, top + rear, 2.0, 2.0, palette.body);
        px(6.0, top + front, 2.0, 2.0, palette.body);
    } else if grip.is_some() {
        let side_reach = [-2., -1., 0., 1., 0., -1.][climb_phase];
        // Stay locked in world coordinates until the corner passes the
        // shoulder. Then open the paw and draw it back toward neutral.
        let release = if p.has_exploration_route() {
            // Keep the palm planted until the root has crossed the rim.
            corner_ease(rim_x * UNIT / 10.)
        } else {
            corner_ease((rim_x + 3.8) / 4.)
        };
        let engage = reach * (1. - release);
        let lerp = |a, b, t| a + (b - a) * t;
        let rest_x = lerp(-5., -6.4, open);
        let rest_y = top + lerp(side_reach + 1., 4., open);
        let hand_x = lerp(rest_x, rim_x - 1.1, engage);
        let hand_y = lerp(rest_y, -gap / UNIT, engage);
        let shoulder_x = -4. + open * -2.;
        let shoulder_y = top + 4.;
        // Overlapping pixel steps connect palm and shoulder throughout reach.
        let joints = ((hand_x - shoulder_x).abs().max((hand_y - shoulder_y).abs()) * 1.4)
            .ceil()
            .clamp(1., 24.) as usize;
        for step in 0..=joints {
            let t = step as f64 / joints as f64;
            px(
                lerp(shoulder_x, hand_x, t) - 0.75,
                lerp(shoulder_y, hand_y, t) - 0.55,
                1.5,
                1.3,
                palette.shadow,
            );
        }
        let width = 2. + 2. * engage;
        px(hand_x - 1.6, hand_y - 1., width, 2., palette.body);
        px(
            hand_x - 1.6,
            hand_y - 1.,
            1. + engage,
            1.,
            palette.highlight,
        );
        let balance = corner_ease((43. - gap) / 42.) * (1. - open);
        let back_x = lerp(-6., 6. + 0.9 * balance, reach.max(open));
        let back_y = lerp(
            top + 4. - side_reach,
            top + 3. - 2.2 * balance,
            reach.max(open),
        );
        if back_x > 4. {
            px(4., back_y + 0.7, back_x - 3.5, 1.15, palette.shadow);
        }
        px(back_x, back_y, 2., 2. + 0.8 * balance, palette.body);
    } else if edge_climbing {
        // Facing points away from the window: both hands must stay on the
        // inward edge (negative local x), mirrored together at the other side.
        let reach = [-2.0, -1.0, 0.0, 1.0, 0.0, -1.0][climb_phase];
        px(-6.0, top + reach, 2.0, 3.0, palette.body);
        px(-6.0, top + 4.0 - reach, 2.0, 2.0, palette.body);
        px(-6.0, top + reach, 1.0, 1.0, palette.highlight);
        px(-5.0, -3.0, 3.0, 1.0, palette.shadow);
        px(-5.0, -3.0, 1.0, 2.0, palette.shadow);
    } else if climbing {
        // Reach alternates sides; mirroring is handled by px(), so the leading
        // hand stays in front of the direction Claude is climbing.
        let reach = if climb_phase < 3 { 1.0 } else { -1.0 };
        let lead_x = if reach > 0.0 { 6.0 } else { -8.0 };
        let trail_x = if reach > 0.0 { -8.0 } else { 6.0 };
        let lead_arm_x = if reach > 0.0 { 5.0 } else { -7.0 };
        let trail_arm_x = if reach > 0.0 { -7.0 } else { 5.0 };
        let grip = [3.0, 2.0, 1.0][climb_phase % 3];
        px(lead_arm_x, top - grip, 2.0, grip + 1.0, palette.body);
        px(trail_arm_x, top + 1.0, 2.0, 2.8, palette.body);
        px(lead_x, top - grip, 2.0, 2.0, palette.body);
        px(trail_x, top + 2.0, 2.0, 2.0, palette.body);
    } else if social_high_five && (1.0 / 12.0..19.0 / 12.0).contains(&pair_time) {
        // The initiator offers first. The second pet catches up for one
        // impact beat; each withdraws at its own pace on the same pair clock.
        let ease = |start, end| corner_ease((pair_time - start) / (end - start));
        let delay = if partner { 2.0 / 12.0 } else { 0.0 };
        let release = if partner { 0.08 } else { 0.0 };
        let lift = ease(delay, 6.0 / 12.0) * (1.0 - ease(10.0 / 12.0 + release, 18.0 / 12.0));
        let strike = ease(6.0 / 12.0, 8.0 / 12.0) * (1.0 - ease(9.0 / 12.0, 1.0));
        let recoil = ease(9.0 / 12.0, 10.0 / 12.0) * (1.0 - ease(10.0 / 12.0, 14.0 / 12.0));

        // Aim the *outside edge* of each palm at the same world midpoint.
        // Previously both two-cell hands were drawn across the midpoint.
        let gap = peer_dx.abs() / (2.0 * UNIT * sx);
        let meeting_edge = if gap.is_finite() && gap >= 6.6 {
            gap.min(12.0)
        } else {
            7.5
        };
        let ready_edge = (meeting_edge - 1.65).max(6.3);
        let outer = ready_edge + (meeting_edge - ready_edge) * strike;
        let contact_height = -13.2
            + social.map_or(0.0, |scene| {
                (scene.partner_offset.y / (2.0 * UNIT * scene_scale)).clamp(-1.0, 1.0)
            });
        let hand_y = (arm + (contact_height / sy - arm) * lift + recoil * 0.65).min(arm);
        let hand_w = (0.9 + lift * 0.8).min(outer - 4.7);
        let hand_x = outer - hand_w;
        let shoulder = torso_x + torso_w - 1.0;
        let elbow_y = top + 3.5 - lift;
        // Two connected segments keep the shoulder attached throughout both
        // roles even when the palm is at its farthest supported reach.
        px(shoulder, elbow_y, outer - shoulder, 1.4, palette.body);
        px(
            hand_x,
            hand_y + 0.6,
            hand_w,
            elbow_y - hand_y + 0.8,
            palette.body,
        );
        px(hand_x, hand_y, hand_w, 1.0 + lift * 0.8, palette.highlight);
        let trailing = -(torso_x + torso_w) - 2.0;
        px(trailing, arm + recoil * 0.7, 2.0, 2.0, palette.body);
    } else if social_comfort {
        let open = if alt(pair_time + if partner { 0.25 } else { 0.0 }, 2.0) {
            0.0
        } else {
            1.0
        };
        px(-9.0, top + 1.5 + open, 3.0, 2.0, palette.body);
        px(-11.0, top + 0.5 + open, 2.0, 2.0, palette.highlight);
        px(6.0, top + 1.5 - open, 3.0, 2.0, palette.body);
        px(9.0, top + 0.5 - open, 2.0, 2.0, palette.highlight);
    } else if sharing_laptop {
        // Owner and watcher use the same midpoint and rounded deck as the
        // prop. Only the owner taps, and only while the lid is open.
        let shared_center = peer_dx.abs() * 0.5 / UNIT;
        let near_edge = ((shared_center - 5.0) / sx).clamp(5.0, 17.0);
        let tap = if shared_laptop_owner && (1.2..8.85).contains(&laptop_phase) {
            f64::from(alt(laptop_phase, 5.0)) * 0.85
        } else {
            0.0
        };
        let hand = 6.0 + (near_edge - 6.0) * shared_reach;
        let hand_y = arm + ((-2.45 + tap) / sy - arm) * shared_reach;
        let shoulder_x = torso_x + torso_w - 1.0;
        let shoulder_y = arm + 0.75 * shared_reach;
        if shared_reach > 0.0 {
            // Connected elbow and wrist through the whole reach/withdrawal.
            let elbow = shoulder_y.max(hand_y + 0.5);
            px(
                shoulder_x,
                shoulder_y,
                (hand + 1.2 - shoulder_x).max(1.0),
                elbow - shoulder_y + 1.1,
                palette.body,
            );
            px(
                hand,
                elbow - 0.5,
                1.8,
                (hand_y + 1.6 - elbow + 0.5).max(1.1),
                palette.body,
            );
        }
        let hand_color = if shared_reach >= 0.62 {
            palette.highlight
        } else {
            palette.body
        };
        px(hand, hand_y, 2.0, 2.0, hand_color);
        px(-8.0, arm, 2.0, 2.0, palette.body);
    } else if activity_strength {
        // Lift on the effort beat, lower into a short breathing pause.
        if strength_raised(state_time) {
            px(-8.0, top - 1.0, 2.0, 3.0, palette.body);
            px(6.0, top - 1.0, 2.0, 3.0, palette.body);
            px(-9.0, top - 3.0, 2.0, 2.0, palette.highlight);
            px(7.0, top - 3.0, 2.0, 2.0, palette.highlight);
        } else {
            px(-8.0, top + 3.0, 2.0, 2.0, palette.body);
            px(6.0, top + 3.0, 2.0, 2.0, palette.body);
        }
    } else if activity_food {
        // A small centered hold pose supports the food prop without changing
        // Claude's torso size or replacing the canonical hands.
        px(-7.0, top + 2.0, 2.0, 2.0, palette.body);
        px(5.0, top + 2.0, 2.0, 2.0, palette.body);
        px(-3.0, top + 4.0, 2.0, 2.0, palette.highlight);
        px(1.0, top + 4.0, 2.0, 2.0, palette.highlight);
    } else if activity_nature {
        // Claude reaches down gently toward the growing prop beside him.
        px(-7.0, top + 3.0, 2.0, 2.0, palette.body);
        px(5.0, top + 3.0, 2.0, 2.0, palette.body);
        px(7.0, top + 5.0, 2.0, 2.0, palette.highlight);
    } else if activity_reflection {
        // A tiny hand-to-chin gesture reads as thought while keeping the face
        // and its eye grid in the same canonical position.
        px(5.0, top + 2.0, 2.0, 2.0, palette.body);
        px(4.0, top + 1.0, 2.0, 2.0, palette.highlight);
        px(-8.0, top + 3.0, 2.0, 2.0, palette.body);
    } else if activity_celebration {
        let lift = if alt(state_time, 3.0) { -2.0 } else { -1.0 };
        px(-9.0, top + lift, 2.0, 3.0, palette.body);
        px(-11.0, top + lift - 1.0, 2.0, 2.0, palette.highlight);
        px(7.0, top + lift, 2.0, 3.0, palette.body);
        px(9.0, top + lift - 1.0, 2.0, 2.0, palette.highlight);
    } else if social_rough {
        // Playful guard: both hands forward, bouncing on the pose clock.
        let bounce = if alt(pair_time, 4.0) { 0.0 } else { 1.0 };
        px(6.0, top + 1.5 + bounce, 2.0, 2.0, palette.body);
        px(8.0, top + 2.0 + bounce, 2.0, 2.0, palette.highlight);
        px(-8.0, top + 2.0 - bounce, 2.0, 2.0, palette.body);
    } else if crouching {
        // Fixed compact pose for the brief pre-jump crouch.
        px(-8.0, top + 2.0, 3.0, 2.0, palette.body);
        px(-6.0, top + 3.0, 2.0, 2.0, palette.highlight);
        px(5.0, top + 2.0, 3.0, 2.0, palette.body);
        px(4.0, top + 3.0, 2.0, 2.0, palette.highlight);
    } else if typing_pose {
        // The same wrists come back from the closed lid as the knees unfold.
        let tapping = (1.0..9.0).contains(&laptop_phase) && alt(laptop_phase, 3.0);
        let free = solo_finish
            .map_or(0.0, |finish| finish.withdraw)
            .max(laptop_tuck / 2.0);
        px(-7.0 - free, top + 2.0 + free, 2.0, 2.0, palette.body);
        px(5.0 + free, top + 2.0 + free, 2.0, 2.0, palette.body);
        px(-5.0 - 3.0 * free, top + 4.0 - free, 2.0, 2.0, palette.body);
        px(3.0 + 3.0 * free, top + 4.0 - free, 2.0, 2.0, palette.body);
        px(
            -3.0 - 5.0 * free,
            top + 5.0 + if tapping { 0.0 } else { 1.0 } - 3.0 * free,
            2.0,
            2.0,
            palette.body,
        );
        px(
            1.0 + 5.0 * free,
            top + 5.0 + if tapping { 1.0 } else { 0.0 } - 2.0 * free,
            2.0,
            2.0,
            palette.body,
        );
    } else if stretching {
        // The torso rises on its support before the arms reach. For manual
        // gestures too, leave the hands visibly at rest before returning Idle.
        let a = stretch_amount;
        let offset = if alt(state_time, 2.0) { 0.0 } else { 1.0 };
        for (x, side, shift) in [(-8.0, -1.0, offset), (6.0, 1.0, -offset)] {
            let rest = top + 3.0 + stretch_prep;
            let shoulder = rest - (5.0 - shift) * a;
            let arm_x = if side < 0.0 { x - a } else { x };
            // Keep a shared shoulder row even when the far paw is at full reach.
            px(
                arm_x,
                shoulder,
                2.0 + a,
                2.0 + (1.4 - shift.min(0.0)) * a,
                palette.body,
            );
            if a > 0.001 {
                px(
                    x + side * 2.0 * a,
                    shoulder - 2.0 * a,
                    2.0,
                    2.0,
                    palette.body,
                );
            }
        }
    } else if dancing {
        let beat = dance_beat;
        let raised = if beat < 2 { -8.0 } else { 6.0 };
        let lowered = if raised < 0.0 { 6.0 } else { -8.0 };
        if solo_dance {
            // Bring the leading hand through the shoulder instead of
            // teleporting it into the high pose. The free hand comes down
            // with the transfer back to four planted paws.
            let lift = 5.0 * solo_strength;
            let bend = if raised < 0.0 { 1.0 } else { -1.0 };
            px(raised, arm - lift, 2.0, 2.0 + solo_strength, palette.body);
            if solo_strength > 0.0 {
                px(
                    raised + bend,
                    arm - lift * 0.8,
                    2.0,
                    2.0 + lift * 0.8,
                    palette.body,
                );
            }
            px(lowered, arm - solo_strength, 2.0, 2.0, palette.body);
        } else {
            px(raised, top - 2.0, 2.0, 3.0, palette.body);
            px(lowered, top + 2.0, 2.0, 2.0, palette.body);
        }
    } else if waving {
        // Raise from the shoulder, hold an expressive wave, then return
        // to the neutral hand pose before the next action takes ownership.
        let wave = if social_greeting {
            step_wave(greeting_time, 6.0)
        } else {
            step_wave(state_time, [6., 9., 4., 7.][profile])
        };
        let lower = manual_wave
            && (state_time < 2.0 / 12.0 || (p.state_duration > 0.0 && wave_left <= 0.25));
        if lower {
            px(6.0, top + 1.0, 2.0, 2.0, palette.body);
        } else {
            px(5.0, top - 1.0 + wave, 2.0, 2.0 - wave, palette.body);
            px(6.0, top - 2.0 + wave, 2.0, 2.0, palette.body);
        }
        px(-8.0, top + 3.0, 2.0, 2.0, palette.body);
    } else if (p.state == State::Sleep && !p.dragging)
        || (sit_from_sleep.is_some() && sit_blend < 1.0)
    {
        let (folded, height) = sit_from_sleep.map_or(
            (
                sleep_hands,
                sleep_resume.map_or(if inhale { 5.0 } else { 4.0 }, |visible| {
                    visible.hand_height
                }),
            ),
            |last| (last.folded * (1.0 - sit_blend), last.hand_height),
        );
        let hand_y = arm + (top + height - arm) * folded;
        px(-8.0 + folded, hand_y, 2.0, 2.0, palette.body);
        px(6.0 - folded, hand_y, 2.0, 2.0, palette.body);
        if folded >= 0.5 {
            px(-7.0 + folded, hand_y, 2.0, 1.0, palette.highlight);
            px(5.0 - folded, hand_y, 2.0, 1.0, palette.highlight);
        }
    } else if resting && p.state != State::Sleep && free_look && profile == 2 && glance != 0.0 {
        // Thoughtful: pause with one hand tucked under the face.
        px(-8.0, arm, 2.0, 2.0, palette.body);
        px(5.0, top + 5.0, 2.0, 2.0, palette.body);
        px(4.0, top + 5.0, 2.0, 1.0, palette.highlight);
    } else if resting && p.state == State::Idle && profile == 1 && cycle < 4 {
        px(-8.0, arm - 2.0, 2.0, 2.0, palette.body);
        px(6.0, arm - 2.0, 2.0, 2.0, palette.body);
    } else if resting && p.state != State::Sleep && profile == 3 && glance != 0.0 {
        let side = if glance * p.facing.signum() > 0.0 {
            6.0
        } else {
            -8.0
        };
        px(side, top - 1.0, 2.0, 3.0, palette.body);
        px(side - side.signum(), top - 1.0, 2.0, 1.0, palette.highlight);
        px(-2.0 - side, arm, 2.0, 2.0, palette.body);
    } else {
        px(-8.0, arm, 2.0, 2.0, palette.body);
        px(6.0, arm, 2.0, 2.0, palette.body);
    }
    let blink = blinks(p.id, tick);
    let activity_closed_eyes = match activity_slug {
        "sleeping-soundly" => {
            activity.is_some_and(|spec| (0.25..spec.duration - 0.35).contains(&state_time))
        }
        "artboard-24cla2" => {
            activity.is_some_and(|spec| (0.22..0.75).contains(&(state_time / spec.duration)))
        }
        _ => false,
    };
    let sleeping_eyes = (p.state == State::Sleep
        && sleep_resume.map_or_else(
            || sleep_start.is_none() || state_time >= 2.0 / 12.0,
            |visible| visible.closed,
        ))
        || sit_from_sleep.is_some_and(|last| last.closed && state_time < 1.0 / 12.0)
        || rest_exit.is_some_and(|last| last.closed && state_time < 1.0 / 12.0)
        || stretch_prep > 0.65;
    let eyes_closed =
        sleeping_eyes || p.state == State::Happy || nod || activity_closed_eyes || blink;
    let facing_sign = if p.facing < 0.0 { -1.0 } else { 1.0 };
    let cursor_gaze_x = if p.gaze.x.is_finite() {
        p.gaze.x.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let cursor_gaze_y = if p.gaze.y.is_finite() {
        p.gaze.y.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let look_around_x = if looking && free_look {
        if ((state_time * 2.0).floor() as usize).is_multiple_of(2) {
            facing_sign
        } else {
            -facing_sign
        }
    } else {
        glance
    };
    let social_look = if watching_jump {
        (peer_dx / 80.0).clamp(-1.0, 1.0)
    } else if social_watching_laptop || shared_laptop_owner || social_greeting || social_high_five {
        if peer_dx.abs() > 1.0 {
            peer_dx.signum() * 0.8
        } else {
            facing_sign * 0.8
        }
    } else {
        0.0
    };
    let gaze_x = if eyes_closed {
        0.0
    } else {
        (cursor_gaze_x
            + look_around_x
            + social_look
            + authored.map_or(0.0, |f| f.gaze.x) * facing_sign)
            .clamp(-1.0, 1.0)
    };
    let gaze_y = if eyes_closed {
        0.0
    } else if watching_jump {
        social.map_or(0.0, |s| {
            (s.partner_offset.y / (80.0 * scene_scale)).clamp(-1.0, 0.0)
        })
    } else {
        (cursor_gaze_y + authored.map_or(0.0, |f| f.gaze.y)).clamp(-1.0, 1.0)
    };
    // Keep a visible glance at 100% scale while staying within the face.
    // The local pixel unit is 5 physical pixels.
    let eye_offset_x = gaze_x * facing_sign * 0.5 + profile_shape + drape(top + 3.6);
    let eye_offset_y = gaze_y * 0.3;
    // Match the upper-body pixel scale, including a squashed held pose.
    let face_squash = if activity.is_some() || grip.is_some() {
        0.
    } else {
        (p.squash.clamp(0., 1.) * 4.).round() / 4.
    };
    let face_sx = 1. + face_squash * 0.16;
    let sy = 1. - face_squash * 0.32;
    // Reflect the rounded half-open interval. Rounding a mirrored half-pixel
    // independently would shift it one physical pixel to the right.
    let mut px = |x: f64, y: f64, w: f64, h: f64, col: u32| {
        let start = FEET_X + (x + upper_shift.get()) * UNIT * face_sx;
        let left = start.round();
        let right = (start + w * UNIT * face_sx).round();
        let x = if p.facing < 0. {
            2. * FEET_X - right
        } else {
            left
        };
        c.rect(x, FEET_Y + y * UNIT * sy, right - left, h * UNIT * sy, col);
    };
    for eye in [-4.0, 3.0] {
        if climbing && p.climb_front {
            continue;
        } // Back view against the glass.
        if eye > 0.0 && profile_shape > 0.0 {
            if profile_shape < 0.99 {
                let width = (1. - profile_shape) * 1.6;
                px(
                    eye - 0.3 + eye_offset_x,
                    top + 3.1,
                    width,
                    1.6,
                    palette.eyes,
                );
            }
            continue;
        }
        if sleeping_eyes || activity_closed_eyes || blink {
            px(eye - 0.3, top + 3.2, 1.6, 0.6, palette.eyes);
        } else if rest_exit.is_some_and(|last| last.closed && state_time < 2.0 / 12.0) {
            px(eye, top + 3.0, 1.0, 1.0, palette.eyes);
        } else if p.state == State::Happy || nod {
            px(eye - 0.3, top + 2.8, 0.6, 0.6, palette.eyes);
            px(eye + 0.3, top + 2.2, 0.6, 0.6, palette.eyes);
            px(eye + 0.9, top + 2.8, 0.6, 0.6, palette.eyes);
        } else if dizzy {
            // Same canonical eye blocks, wandering in opposite directions.
            let swing = if alt(state_time, 4.0) { 1.0 } else { -1.0 };
            let side = if eye < 0.0 { 1.0 } else { -1.0 };
            px(eye + side * swing, top + 2.0, 1.0, 2.0, palette.eyes);
        } else {
            px(
                eye + eye_offset_x,
                top + 2.0 + eye_offset_y,
                1.0,
                2.0,
                palette.eyes,
            );
        }
    }
    if angry
        && !(climbing && p.climb_front)
        && !matches!(p.state, State::Happy | State::Sleep)
        && !(sit_from_sleep.is_some() && sit_blend < 0.5)
    {
        px(-4.5, top + 1.2, 2.0, 0.6, 0xFF6E3029);
        px(2.5, top + 1.2, 2.0, 0.6, 0xFF6E3029);
    }
    let sleep_cheeks = sleep_resume.map_or_else(
        || {
            if sleep_start.is_some_and(|origin| origin.seated) {
                1.0 - sleep_hands
            } else {
                0.0
            }
        },
        |visible| visible.cheeks,
    );
    let seated_sleep = sleep_cheeks > 0.0;
    if (matches!(
        p.state,
        State::Happy | State::Sit | State::Ledge | State::Peek
    ) || seated_sleep)
        && grip.is_none()
    {
        let alpha = if seated_sleep {
            (170.0 * sleep_cheeks).round() as u32
        } else if let Some(last) = sit_from_sleep {
            (170.0 * (last.cheeks * (1.0 - sit_blend) + sit_blend)).round() as u32
        } else {
            170
        };
        let cheeks = (alpha << 24) | 0xFF8C96;
        px(-5.5, top + 4.6, 1.5, 0.8, cheeks);
        px(4.0, top + 4.6, 1.5, 0.8, cheeks);
    }
    if social_greeting && waving {
        px(-0.4, top + 5.1, 1.8, 1.1, 0xFF6E3029);
    }
    if activity_sad {
        // Keep the canonical eye locations and mark sadness with a small
        // downturned mouth and restrained tear pixels.
        px(-0.5, top + 5.1, 1.0, 0.6, 0xFF6E3029);
        px(-2.5, top + 4.7, 0.6, 1.0, 0xFF8BC9D2);
        px(2.0, top + 4.7, 0.6, 1.0, 0xFF8BC9D2);
    }
    if social_comfort {
        let elapsed = social.map_or(0.0, |activity| pose_time(activity.elapsed));
        let pulse = step_wave(elapsed, 2.0) * UNIT;
        heart(c, FEET_X + 17.0, FEET_Y - 102.0 - pulse, 0xBFFF9AAE);
    }
    if social_high_five
        && !partner
        && (8.0 / 12.0..10.0 / 12.0).contains(&pair_time)
        && (6.6..=12.0).contains(&(peer_dx.abs() / (2.0 * UNIT * sx)))
    {
        // One shared spark, on the actual contact beat. Do not duplicate it
        // in each native window or flash during the anticipation/release.
        let x = FEET_X + peer_dx * 0.5;
        let y = FEET_Y - 73.0;
        let spark = 0xFFD9C88C;
        c.rect(x - 2.5, y - 2.5, UNIT, UNIT, spark);
        if pair_time < 9.0 / 12.0 {
            for (dx, dy) in [(0.0, -UNIT), (0.0, UNIT), (-UNIT, 0.0), (UNIT, 0.0)] {
                c.rect(x - 2.5 + dx, y - 2.5 + dy, UNIT, UNIT, spark);
            }
        }
    }
    if activity_lightning {
        // The source bolt was masked with its imported body; this small
        // green bolt sits above Claude's head and stays clear of the eyes.
        for (i, dx) in [4.0, 3.0, 2.0, 1.0].into_iter().enumerate() {
            block(c, dx, top - 4.0 + i as f64, 2.0, 1.0, 0xFF78C56A);
        }
    }
    if activity_wizard {
        // A blue pointed hat preserves the activity cue without importing a
        // differently proportioned face or body.
        block(c, -1.0, top - 4.0, 2.0, 1.0, 0xFF527CC2);
        block(c, -2.0, top - 3.0, 4.0, 1.0, 0xFF527CC2);
        block(c, -3.0, top - 2.0, 6.0, 1.0, 0xFF527CC2);
        block(c, -4.0, top - 1.0, 8.0, 1.0, 0xFF527CC2);
        block(c, -3.0, top - 1.0, 1.0, 1.0, 0xFFE7C766);
    }
    if activity_ninja {
        // Headband crosses the forehead above the canonical eye row.
        block(c, -6.0, top + 1.0, 12.0, 1.0, 0xFF4A9B54);
        block(c, 6.0, top + 1.0, 2.0, 1.0, 0xFF4A9B54);
        block(c, 7.0, top + 2.0, 1.0, 1.0, 0xFF4A9B54);
    }
    if activity_document {
        // A page held beside the torso remains visible without covering
        // Claude's canonical face or changing its proportions.
        let (x, hand_x) = if p.facing >= 0.0 {
            (6.0, 5.0)
        } else {
            (-11.0, -7.0)
        };
        let y = -9.0;
        block(c, x, y, 5.0, 6.0, 0xFFE6E1D4);
        for (row, w) in [(1.0, 3.0), (3.0, 2.0), (5.0, 3.0)] {
            block(c, x + 1.0, y + row, w, 1.0, 0xFF8A8790);
        }
        block(c, hand_x, y + 4.0, 2.0, 2.0, palette.body);
    }
    if activity_malware {
        // Keep the security window small, green, and grounded beside Claude.
        let (x, y) = (9.0, -6.0);
        block(c, x, y, 6.0, 5.0, 0xFF56A95B);
        block(c, x + 1.0, y + 1.0, 4.0, 3.0, 0xFF263C32);
        block(c, x + 1.0, y + 1.0, 1.0, 1.0, 0xFF80D577);
        block(c, x + 3.0, y + 1.0, 1.0, 1.0, 0xFF80D577);
        block(c, x + 1.0, y + 3.0, 3.0, 1.0, 0xFF79B978);
    }
    if activity_document {
        // Thin frames follow the fixed eye grid; the eyes remain visible in
        // the open center of each lens.
        let y = top + 1.0;
        for x in [-6.0, 1.0] {
            block(c, x, y, 5.0, 1.0, 0xFF77528E);
            block(c, x, y + 1.0, 1.0, 2.0, 0xFF77528E);
            block(c, x + 4.0, y + 1.0, 1.0, 2.0, 0xFF77528E);
            block(c, x, y + 3.0, 5.0, 1.0, 0xFF77528E);
        }
        block(c, -1.0, y + 1.0, 2.0, 1.0, 0xFF77528E);
    }
}

#[derive(Clone, Copy)]
struct SoloLaptopFinish {
    close: f64,
    stow: f64,
    rise: f64,
    withdraw: f64,
}
impl SoloLaptopFinish {
    fn at(left: f64) -> Self {
        use crate::engine::corner_ease;
        Self {
            close: corner_ease((0.52 - left) / 0.14),
            stow: corner_ease((0.35 - left) / 0.18),
            rise: corner_ease((0.35 - left) / 0.25),
            withdraw: corner_ease((0.24 - left) / 0.14),
        }
    }
}

/// Draw the rear of a compact laptop lid with its keyboard deck facing Claude.
/// The open amount maps to the ten second sequence: open, type, then close.
fn draw_laptop(c: &mut Canvas, phase: f64, stow: f64, center: f64) {
    if stow >= 1.0 {
        return;
    }
    let open = if phase < 1.0 {
        phase
    } else if phase < 9.0 {
        1.0
    } else {
        10.0 - phase
    }
    .clamp(0.0, 1.0);
    // Lid height steps through whole logical pixels: 1..4.
    let lid = 1.0 + (open * 3.0).round();
    let rect = |c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, col: u32| {
        let (y, h) = if stow > 0.0 {
            // Draw only the visible lower edge as the flat prop slips
            // behind the body. It does not shrink or change its width.
            let y0 = y - 2.2 * stow;
            let cut = y0.max(-3.0 + stow);
            (cut, (y0 + h - cut).max(0.0))
        } else {
            (y, h)
        };
        if h > 0.0 {
            c.rect(
                center + x * UNIT,
                FEET_Y + y * UNIT,
                w * UNIT,
                h * UNIT,
                col,
            );
        }
    };

    // The matte rear lid faces the viewer; no display content faces outward.
    rect(c, -4.0, -2.0 - lid, 8.0, lid, 0xFF393638);
    if lid >= 3.0 {
        rect(c, -3.0, -1.0 - lid, 6.0, lid - 2.0, 0xFF5B5653);
    }
    if open > 0.2 {
        rect(c, -1.0, -2.0 - lid, 2.0, 1.0, 0xFFB7A99A);
    }

    // Keyboard deck and wrists sit on the Claude-facing side; alternating key
    // shades imply taps.
    let key_flash = if (1.0..9.0).contains(&phase) && alt(phase, 3.0) {
        0xFF736B66
    } else {
        0xFF625B57
    };
    rect(c, -4.0, -2.0, 8.0, 1.0, key_flash);
    rect(c, -5.0, -1.0, 10.0, 1.0, 0xFFB9ADA0);
}

#[cfg(test)]
mod tests {
    #[test]
    fn canvas_bounds_detect_clipping() {
        let mut c = Canvas::new(2, 2);
        CLIPPED.set(0);
        c.rect(-1., 0., 2., 1., u32::MAX);
        assert_eq!(CLIPPED.get(), 1);
        c.pixel(2, 1, u32::MAX);
        assert_eq!(CLIPPED.replace(0), 2);
    }

    #[test]
    fn canvas_bounds_catalog_and_preview() {
        use crate::Vec2;
        let mut renderer = Renderer::new().unwrap();
        let mut check = |p: &mut Pet, time: f64| {
            p.time = time;
            p.state_time = time;
            for facing in [-1., 1.] {
                p.facing = facing;
                for scale in [0.5, 1., 3.] {
                    p.display_scale = scale;
                    CLIPPED.set(0);
                    let c = renderer.frame(p, false);
                    let clipped = CLIPPED.get();
                    let clear = c.pixels.chunks_exact(c.width).enumerate().all(|(y, row)| {
                        if y == 0 || y == c.height - 1 {
                            row.iter().all(|v| v >> 24 == 0)
                        } else {
                            (row[0] | row[c.width - 1]) >> 24 == 0
                        }
                    });
                    assert!(clipped == 0 && clear,
                        "{:?} {:?} time {time} facing {facing} scale {scale} squash {}: {clipped} clips, clear border {clear}",
                        p.state, p.activity, p.squash);
                }
            }
        };
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.state = State::Activity;
        for spec in &crate::activities::CATALOG {
            p.activity = Some(spec.id);
            for tick in 0..=(spec.duration * 12.).ceil() as usize {
                check(&mut p, tick as f64 / 12.);
            }
        }

        // Match preview_states_mirror_without_speech_bubbles in tests/animation_frames.rs.
        use State::*;
        for state in [
            Idle, Walk, Run, Approach, Crouch, Chase, Sit, Sleep, Happy, Jump, Thrown, Hold, Dance,
            Wave, Climb, Laptop, Stretch, LookAround,
        ] {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            p.state = state;
            if state == Thrown {
                p.vel = Vec2::new(650., -180.);
            }
            if state == Happy {
                p.hearts = 1.;
            }
            let phases: &[f64] = match state {
                Laptop => &[0., 0.5, 1.5, 3., 9.5],
                Stretch => &[0.5, 0.2, 1.2, 2.3],
                LookAround => &[0.5, 0.2, 0.8, 1.8],
                _ => &[0.5],
            };
            for squash in [0., 0.5, 1.] {
                p.squash = squash;
                for &time in phases {
                    check(&mut p, time);
                }
            }
        }
    }

    #[test]
    fn counterbalance_fast_compresses_once_and_then_settles() {
        for direction in [-1.0, 1.0] {
            let poses: Vec<_> = (0..7)
                .map(|i| BalanceSilhouette::at(direction, i, BalancePace::Fast))
                .collect();
            assert!(poses[0].crouch > 0.0);
            assert!(poses
                .windows(2)
                .all(|pair| pair[0].crouch >= pair[1].crouch));
            let end = poses[6];
            assert_eq!(
                (end.crouch, end.lift, end.lean, end.paw_reach),
                (0.0, 0.0, 0.0, 0.0)
            );
        }
    }

    #[test]
    fn nearby_social_speakers_take_turns() {
        use super::*;
        let mut pet = Pet::new(1, crate::engine::Skin::Claude, crate::Vec2::default());
        pet.social = Some(crate::social::SocialActivity {
            kind: SocialKind::Greeting,
            role: SocialRole::Initiator,
            partner_id: 2,
            elapsed: 0.0,
            partner_offset: crate::Vec2::new(120.0, 0.0),
        });
        pet.bubble_time = 2.0;
        assert!(speech_visible(&pet));
        pet.social.as_mut().unwrap().role = SocialRole::Partner;
        assert!(!speech_visible(&pet));
        pet.bubble_time = 0.5;
        assert!(speech_visible(&pet));
        pet.social.as_mut().unwrap().role = SocialRole::Initiator;
        assert!(!speech_visible(&pet));
    }
    #[test]
    fn pacing_breath_lifts_the_body_once_with_feet_planted() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., 1040.));
        p.state = State::Run;
        p.state_duration = 2.;
        p.state_time = 1.99;
        let world = crate::World::default();
        p.update(0.02, &world);
        let mut tops = vec![];
        for _ in 0..3 {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw_claude(&mut c, &p);
            tops.push(c.pixels.iter().position(|&v| v != 0).unwrap() / WIDTH);
            assert_eq!(
                c.pixels.iter().rposition(|&v| v != 0).unwrap() / WIDTH,
                FEET_Y as usize - 1
            );
            for _ in 0..5 {
                p.update(0.05, &world);
            }
        }
        // The first picture still shows the run it stops from.
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_claude(&mut c, &Pet::new(1, Skin::Claude, p.pos));
        let standing = c.pixels.iter().position(|&v| v != 0).unwrap() / WIDTH;
        assert!(tops[1] < standing);
        assert_eq!(tops[2], standing);
    }

    #[test]
    fn motion_profiles_read_differently_even_without_different_colors() {
        let mut renderer = Renderer::new().unwrap();
        let mut sequences = std::collections::HashSet::new();
        for id in 1..=4 {
            let mut pet = Pet::new(id, Skin::Claude, crate::Vec2::default());
            pet.body_color = crate::palette::DEFAULT_BODY_COLOR;
            let mut poses = Vec::new();
            for state in [State::Walk, State::Run, State::Sit, State::Sleep] {
                pet.state = state;
                for tick in 0..24 {
                    pet.time = f64::from(tick) / 12.;
                    pet.state_time = pet.time;
                    pet.sampled_walk_distance = pet.time * 55.;
                    let frame = renderer.frame(&pet, false);
                    let bottom = frame.pixels.iter().rposition(|&c| c != 0).unwrap() / WIDTH;
                    assert_eq!(bottom, FEET_Y as usize - 1, "{id} {state:?} at {tick}");
                    poses.push(frame.pixels.iter().filter(|&&c| c != 0).count());
                }
            }
            assert!(sequences.insert(poses));
        }
    }
    #[test]
    fn walk_uses_sampled_distance_instead_of_wall_time() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
        p.state = State::Walk;
        p.state_time = 0.7;
        p.walk_distance = 20.0;
        p.sampled_walk_distance = 18.0;
        let mut renderer = Renderer::new().unwrap();
        p.time = 0.25;
        let held = renderer.frame(&p, false).pixels.clone();
        p.time = 0.5;
        assert!(
            held == renderer.frame(&p, false).pixels,
            "feet must stay planted without travel"
        );
        p.sampled_walk_distance = 26.0;
        p.walk_distance = p.sampled_walk_distance;
        assert!(
            held != renderer.frame(&p, false).pixels,
            "a step advances after travel"
        );
    }
    #[test]
    fn gestures_have_a_neutral_finish_and_ignore_ambient_phase() {
        let mut p = Pet::new(2, Skin::Claude, crate::Vec2::default());
        let mut renderer = Renderer::new().unwrap();
        p.state = State::Idle;
        let neutral = renderer.frame(&p, false).pixels.clone();
        p.state = State::Wave;
        p.state_duration = 1.8;
        p.state_time = 1.77;
        assert!(neutral == renderer.frame(&p, false).pixels);
        p.state_time = 0.5;
        assert!(neutral != renderer.frame(&p, false).pixels);
    }
    #[test]
    fn blinks_have_individual_timing_and_idle_breath_never_lifts_the_feet() {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let mut renderer = Renderer::new().unwrap();
        for id in 1..=8 {
            assert_eq!((0..264).filter(|&t| blinks(id, t)).count(), 6);
            assert!((0..264).any(|t| blinks(id, t) != blinks(id + 1, t)));
        }
        for state in [State::Idle, State::Sit, State::Walk, State::Run] {
            pet.state = state;
            let mut tops = std::collections::BTreeSet::new();
            for t in 6..56 {
                pet.time = f64::from(t) / 12.0;
                pet.state_time = pet.time;
                pet.sampled_walk_distance =
                    pet.time * if state == State::Run { 150.0 } else { 55.0 };
                pet.walk_distance = pet.sampled_walk_distance;
                let canvas = renderer.frame(&pet, false);
                let top = canvas.pixels.iter().position(|&c| c != 0).unwrap() / WIDTH;
                let bottom = canvas.pixels.iter().rposition(|&c| c != 0).unwrap() / WIDTH;
                if state == State::Run {
                    // It leaves the ground, but not by much.
                    assert!((FEET_Y as usize - 7..FEET_Y as usize).contains(&bottom));
                } else {
                    assert_eq!(bottom, FEET_Y as usize - 1, "{state:?} at {t}");
                }
                for y in top..=bottom {
                    assert!(
                        canvas.pixels[y * WIDTH..(y + 1) * WIDTH]
                            .iter()
                            .any(|&c| c != 0),
                        "floating body in {state:?} at {t}, y={y}"
                    );
                }
                tops.insert(top);
            }
            if matches!(state, State::Idle | State::Walk) {
                // Continuous, but still only a breath or a step's worth.
                let range = tops.last().unwrap() - tops.first().unwrap();
                assert!((1..=8).contains(&range), "{state:?}: {tops:?}");
            } else if state == State::Run {
                let range = tops.last().unwrap() - tops.first().unwrap();
                assert!((8..=20).contains(&range), "{state:?}: {tops:?}");
            } else {
                assert_eq!(tops.len(), 2, "{state:?}");
            }
        }
    }

    #[test]
    fn walking_contacts_show_weight_and_only_release_the_passing_pair() {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let mut renderer = Renderer::new().unwrap();
        for state in [State::Walk, State::Approach] {
            pet.state = state;
            for facing in [-1.0, 1.0] {
                pet.facing = facing;
                for scale in [0.75, 1.0, 3.0] {
                    pet.display_scale = scale;
                    let step = crate::rig::cycle(&pet) / 4.0;
                    let samples = [(step, 4), (2.0 * step, 2), (3.0 * step, 4), (4.0 * step, 2)];
                    let mut top_start = None;
                    for (distance, ground_paws) in samples {
                        pet.sampled_walk_distance = distance;
                        pet.walk_distance = distance;
                        let frame = renderer.frame_scaled(&pet, false, scale);
                        let mut row = (FEET_Y * scale).round() as usize - 1;
                        // Nearest-neighbor sampling rounds differently at 75%;
                        // examine the last visible row, no more than 1 px above ground.
                        if frame.pixels[row * frame.width..(row + 1) * frame.width]
                            .iter()
                            .all(|pixel| *pixel == 0)
                        {
                            row -= 1;
                        }
                        let row_pixels = &frame.pixels[row * frame.width..(row + 1) * frame.width];
                        let contacts = row_pixels
                            .iter()
                            .enumerate()
                            .filter(|(i, pixel)| {
                                **pixel != 0 && (*i == 0 || row_pixels[*i - 1] == 0)
                            })
                            .count();
                        assert_eq!(
                            contacts, ground_paws,
                            "{state:?} {facing}, {scale} {distance}"
                        );
                        let top = frame.pixels.iter().position(|pixel| *pixel != 0).unwrap()
                            / frame.width;
                        if ground_paws == 4 {
                            top_start = Some(top);
                        } else {
                            assert!(
                                top + 2 <= top_start.unwrap(),
                                "lower body on contact, then rise"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stopping_midstep_keeps_the_first_idle_footprint_and_then_settles() {
        let mut renderer = Renderer::new().unwrap();
        let w = crate::World::default();
        for facing in [-1., 1.] {
            let p = Pet::new(
                1,
                Skin::Claude,
                crate::Vec2::new(500., w.area_at(crate::Vec2::new(500., 100.)).bottom()),
            );
            let mut p = p;
            p.state = State::Walk;
            p.facing = facing;
            p.walk_distance = 10.;
            p.sampled_walk_distance = 10.;
            p.state_duration = 0.001;
            p.auto_reactions = false;
            p.auto_activities = false;
            let lower = (FEET_Y as usize - 7) * WIDTH;
            let before = renderer.frame(&p, false).pixels[lower..].to_vec();
            let pos = p.pos;
            p.update(1. / 240., &w);
            assert_eq!((p.pos, p.state), (pos, State::Idle));
            assert!(renderer.frame(&p, false).pixels[lower..] == before);
            for _ in 0..40 {
                p.update(1. / 240., &w);
            }
            assert_eq!(
                (p.pos, p.state, p.walk_idle_distance),
                (pos, State::Idle, None)
            );
            assert!(renderer.frame(&p, false).pixels[lower..] != before);
        }
    }

    fn chase_floor_centers(renderer: &mut Renderer, pet: &Pet) -> Vec<f64> {
        let frame = renderer.frame(pet, false);
        let start = (FEET_Y as usize - 1) * frame.width;
        let row = &frame.pixels[start..start + frame.width];
        let mut centers = Vec::new();
        let mut x = 0;
        while x < row.len() {
            if row[x] == 0 {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < row.len() && row[x] != 0 {
                x += 1;
            }
            centers.push(pet.pos.x + (x0 + x - 1) as f64 * 0.5 - FEET_X);
        }
        centers
    }

    fn chaser_test_instance(direction: f64) -> (Pet, crate::World) {
        let mut world = crate::World::default();
        let x = 500.;
        let y = world.area_at(crate::Vec2::new(x, 100.)).bottom();
        world.cursor = crate::Vec2::new(x + 300. * direction, y - 24.);
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::new(x, y));
        pet.auto_reactions = false;
        pet.auto_activities = false;
        pet.command(crate::engine::Command::Chase, &world);
        pet.state = State::Chase;
        pet.facing = direction;
        // One loaded pair, after a full cycle.
        pet.walk_distance = crate::rig::run_cycle(&pet) + 4.;
        pet.sampled_walk_distance = pet.walk_distance;
        (pet, world)
    }

    #[test]
    fn chase_brake_keeps_the_loaded_paws_before_neutral() {
        let mut renderer = Renderer::new().unwrap();
        for direction in [-1., 1.] {
            let (mut pet, mut world) = chaser_test_instance(direction);
            let before = chase_floor_centers(&mut renderer, &pet);
            assert_eq!(before.len(), 2);
            let position = pet.pos;
            world.cursor.x = pet.pos.x;
            pet.update(1. / 240., &world);
            assert_eq!((pet.state, pet.pos), (State::Idle, position));
            assert_eq!(chase_floor_centers(&mut renderer, &pet), before);
            for _ in 0..120 {
                pet.update(1. / 240., &world);
            }
            assert_eq!((pet.state, pet.pos), (State::Idle, position));
            assert_eq!(chase_floor_centers(&mut renderer, &pet).len(), 4);
        }
    }

    #[test]
    fn chase_turn_does_not_mirror_the_planted_paws() {
        let mut renderer = Renderer::new().unwrap();
        for direction in [-1., 1.] {
            let (mut pet, mut world) = chaser_test_instance(direction);
            let before = chase_floor_centers(&mut renderer, &pet);
            assert_eq!(before.len(), 2);
            world.cursor.x = pet.pos.x - 300. * direction;
            let x = pet.pos.x;
            pet.update(1. / 240., &world);
            assert_eq!(pet.facing, -direction, "physical turn still happens now");
            assert_eq!(pet.pos.x, x - direction * 150. / 240.);
            let after = chase_floor_centers(&mut renderer, &pet);
            for previous in before {
                assert!(
                    after.iter().any(|next| (next - previous).abs() <= 1.0),
                    "painted sole jumped on a physical turn: {previous} -> {after:?}"
                );
            }
        }
    }

    #[test]
    fn chase_visual_handoff_can_retarget_but_never_delays_a_command() {
        let mut renderer = Renderer::new().unwrap();
        let (mut pet, mut world) = chaser_test_instance(1.);
        let initial = chase_floor_centers(&mut renderer, &pet);
        for direction in [-1., 1., -1., 1.] {
            world.cursor.x = pet.pos.x + direction * 250.;
            pet.update(1. / 240., &world);
            assert_eq!(pet.facing, direction);
            assert!(pet.chase_plant.is_some());
            let current = chase_floor_centers(&mut renderer, &pet);
            assert!(initial
                .iter()
                .all(|old| current.iter().any(|new| (new - old).abs() <= 1.0)));
        }
        pet.command(crate::engine::Command::Sit, &world);
        assert_eq!(pet.state, State::Sit);
        assert!(pet.chase_plant.is_none());
    }

    #[test]
    fn natural_sleep_lowers_its_weight_without_erasing_the_first_support() {
        let mut world = crate::World {
            idle_seconds: 600.,
            cursor: crate::Vec2::new(1100., 90.),
            ..crate::World::default()
        };
        let y = world.area_at(crate::Vec2::new(500., 100.)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., y));
        p.state = State::Idle;
        p.time = 0.70;
        p.state_time = 0.70;
        p.auto_reactions = false;
        let mut r = Renderer::new().unwrap();
        let top = |pixels: &[u32]| pixels.iter().position(|&pixel| pixel != 0).unwrap() / WIDTH;
        let floor = (FEET_Y as usize - 1) * WIDTH;
        let before = r.frame(&p, false).pixels.clone();
        let mut heights = Vec::new();
        let position = p.pos;
        for sample in 0..4 {
            for _ in 0..if sample == 0 { 1 } else { 20 } {
                p.update(1. / 240., &world);
            }
            assert_eq!(
                (p.state, p.pos, p.vel),
                (State::Sleep, position, crate::Vec2::default())
            );
            let pixels = &r.frame(&p, false).pixels;
            let row = &pixels[floor..floor + WIDTH];
            assert!(row.iter().any(|&px| px != 0));
            if sample == 0 {
                assert_eq!(
                    &before[floor..floor + WIDTH],
                    row,
                    "old load remains visible"
                );
            }
            heights.push(top(pixels));
        }
        assert_eq!(heights[0], top(&before));
        assert!(heights.windows(2).all(|steps| steps[1] > steps[0]));
        world.idle_seconds = 0.;
        p.update(1. / 240., &world);
        assert_eq!(
            p.state,
            State::Idle,
            "brief sleep can still be interrupted immediately"
        );
    }

    #[test]
    fn sit_command_from_sleep_does_not_stand_up_first() {
        let w = crate::World::default();
        let y = w.area_at(crate::Vec2::new(500., 100.)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., y));
        p.state = State::Sleep;
        p.time = 0.45;
        p.state_time = 0.45;
        let mut r = Renderer::new().unwrap();
        let top = |image: &Canvas| {
            (0..FEET_Y as usize)
                .find(|y| {
                    (FEET_X as usize - 20..FEET_X as usize + 20)
                        .any(|x| image.pixels[y * image.width + x] != 0)
                })
                .unwrap()
        };
        let before = top(r.frame(&p, false));
        let anchor = p.pos;
        p.command(crate::engine::Command::Sit, &w);
        assert_eq!((p.state, p.pos, p.state_time), (State::Sit, anchor, 0.));
        for _ in 0..36 {
            assert_eq!(top(r.frame(&p, false)), before);
            p.update(1. / 240., &w);
        }
    }

    #[test]
    fn sit_during_sleep_entry_preserves_visible_paws_and_yields_to_drag() {
        let w = crate::World::default();
        let y = w.area_at(crate::Vec2::new(500., 100.)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., y));
        p.state = State::Idle;
        p.auto_reactions = false;
        p.command(crate::engine::Command::Sleep, &w);
        assert_eq!(p.state, State::Sleep);
        let mut r = Renderer::new().unwrap();
        let before = r.frame(&p, false).pixels.clone();
        p.command(crate::engine::Command::Sit, &w);
        assert_eq!(p.state, State::Sit);
        assert!(
            r.frame(&p, false).pixels == before,
            "do not lose paws on interruption"
        );
        p.drag_to(crate::Vec2::new(550., y - 200.));
        assert_eq!(p.state, State::Thrown);
        assert!(p.dragging && p.sleep_to_sit.is_none());
    }

    #[test]
    fn seated_transitions_do_not_replay_previous_sleep_or_dance_during_pointer_release() {
        use crate::engine::Command;
        let world = crate::World::default();
        let y = world.area_at(crate::Vec2::new(500., 100.)).bottom();
        let floor = crate::Vec2::new(500., y);
        let mut p = Pet::new(1, Skin::Claude, floor);
        p.state = State::Idle;
        p.auto_reactions = false;
        let mut renderer = Renderer::new().unwrap();

        p.command(Command::Sleep, &world);
        p.state_time = 0.45;
        p.command(Command::Sit, &world);
        assert_eq!((p.state, p.pos, p.state_time), (State::Sit, floor, 0.));
        assert!(p.sleep_to_sit.is_some() && p.sit_from_dance.is_none());
        p.state_time = 1. / 12.;
        p.command(Command::Sit, &world);
        assert_eq!(p.state_time, 1. / 12., "repeated Sit must not rewind");
        p.command(Command::Dance, &world);
        assert_eq!(p.state, State::Dance);
        assert!(p.sleep_to_sit.is_none() && p.sit_from_dance.is_none());

        p.state_time = 1.30;
        let last_dance = renderer.frame(&p, false).pixels.clone();
        p.command(Command::Sit, &world);
        assert_eq!((p.state, p.pos, p.state_time), (State::Sit, floor, 0.));
        assert!(p.sleep_to_sit.is_none() && p.sit_from_dance.is_some());
        let first_seat = renderer.frame(&p, false);
        assert!(last_dance
            .iter()
            .zip(&first_seat.pixels)
            .all(|(&a, &b)| (a == 0) == (b == 0)));

        p.state_time = 1. / 12.;
        p.command(Command::Sit, &world);
        assert_eq!(p.state_time, 1. / 12.);
        let held = crate::Vec2::new(570., y - 180.);
        let pointer = crate::Vec2::new(held.x - 7., held.y - 10.);
        let velocity = crate::Vec2::new(320., -110.);
        p.drag_from_pointer(held, pointer, velocity);
        for _ in 0..20 {
            p.update(1. / 120., &world);
            p.drag_from_pointer(held, pointer, velocity);
        }
        assert!(p.sleep_to_sit.is_none() && p.sit_from_dance.is_none());
        let mut carry_body = Canvas::new(WIDTH, HEIGHT);
        draw_claude(&mut carry_body, &p);
        let carry = renderer.frame(&p, false).pixels.clone();
        p.release_from_pointer(velocity);
        assert_eq!((p.state, p.pos, p.vel), (State::Thrown, held, velocity));
        assert!(!p.dragging && p.pointer_drag_appearance().is_some());
        let mut released_body = Canvas::new(WIDTH, HEIGHT);
        draw_claude(&mut released_body, &p);
        assert!(
            released_body.pixels == carry_body.pixels,
            "the paws do not snap"
        );
        let released = renderer.frame(&p, false);
        // A fast throw begins drawing its existing speed streaks at pointer-up.
        assert!(released
            .pixels
            .iter()
            .zip(&carry)
            .any(|(&after, &before)| { before == 0 && (1..255).contains(&(after >> 24)) }));
    }

    #[test]
    fn rapid_sleep_sit_sleep_carries_the_actual_pose() {
        let world = crate::World::default();
        let y = world.area_at(crate::Vec2::new(500.0, 100.0)).bottom();
        for settle_ticks in [0, 20, 80] {
            let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500.0, y));
            p.state = State::Sleep;
            p.state_time = 0.7;
            p.time = 0.9;
            p.auto_activities = false;
            p.auto_reactions = false;
            p.command(crate::engine::Command::Sit, &world);
            for _ in 0..settle_ticks {
                p.update(1.0 / 240.0, &world);
            }
            let mut r = Renderer::new().unwrap();
            let before = r.frame(&p, false).pixels.clone();
            let pos = p.pos;
            p.command(crate::engine::Command::Sleep, &world);
            assert_eq!((p.state, p.pos, p.state_time), (State::Sleep, pos, 0.0));
            assert!(
                r.frame(&p, false).pixels == before,
                "interrupted Sit at {settle_ticks}/240s"
            );
        }
    }

    #[test]
    fn repeatedly_interrupting_sleep_does_not_drop_partially_visible_paws() {
        let world = crate::World::default();
        let y = world.area_at(crate::Vec2::new(500.0, 100.0)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500.0, y));
        p.state = State::Idle;
        p.auto_reactions = false;
        let mut r = Renderer::new().unwrap();
        p.command(crate::engine::Command::Sleep, &world);
        let before = r.frame(&p, false).pixels.clone();
        for _ in 0..3 {
            for input in [crate::engine::Command::Sit, crate::engine::Command::Sleep] {
                p.command(input, &world);
                assert!(
                    r.frame(&p, false).pixels == before,
                    "do not replace the loaded legs or hands"
                );
            }
        }
        p.drag_to(crate::Vec2::new(520.0, y - 150.0));
        assert!(p.dragging && p.sleep_origin.is_none() && p.sleep_to_sit.is_none());
    }

    #[test]
    fn sleep_command_from_sitting_keeps_the_seat_on_its_first_pose() {
        let world = crate::World::default();
        let y = world.area_at(crate::Vec2::new(500., 100.)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., y));
        p.state = State::Sit;
        p.time = 0.70;
        p.state_time = 0.70;
        let mut r = Renderer::new().unwrap();
        let before = r.frame(&p, false).pixels.clone();
        p.command(crate::engine::Command::Sleep, &world);
        assert_eq!(p.state, State::Sleep);
        assert!(
            r.frame(&p, false).pixels == before,
            "already seated: no instant jump in arm position, eyes or seat"
        );
    }

    #[test]
    fn pacing_nod_changes_only_two_poses_after_the_pet_reappears() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500., 1040.));
        p.state = State::Idle;
        p.note_desktop_presented(false);
        let mut ordinary = p.clone();
        p.note_desktop_hidden();
        p.note_desktop_presented(false);
        let mut changed = vec![];
        for tick in 0..12 {
            p.time = tick as f64 / 12.;
            ordinary.time = p.time;
            p.note_desktop_presented(false);
            let mut a = Canvas::new(WIDTH, HEIGHT);
            let mut b = Canvas::new(WIDTH, HEIGHT);
            draw_claude(&mut a, &p);
            draw_claude(&mut b, &ordinary);
            if a.pixels != b.pixels {
                changed.push(tick);
                assert_eq!(
                    a.pixels.iter().rposition(|&v| v != 0).unwrap() / WIDTH,
                    FEET_Y as usize - 1
                );
            }
            assert_eq!(p.pos, ordinary.pos);
            assert_eq!(p.state, ordinary.state);
        }
        assert_eq!(changed, [2, 3]);
    }

    #[test]
    fn jump_has_three_silhouettes_and_run_has_four_steps_in_each_direction() {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let mut canvas = Canvas::new(WIDTH, HEIGHT);
        for facing in [-1., 1.] {
            pet.facing = facing;
            let mut poses = std::collections::HashSet::new();
            pet.state = State::Run;
            for tick in 0..4 {
                pet.time = f64::from(tick) / 12.;
                pet.sampled_walk_distance = 13.0 * f64::from(tick);
                pet.walk_distance = pet.sampled_walk_distance;
                canvas.clear();
                draw_claude(&mut canvas, &pet);
                assert!(poses.insert(canvas.pixels.clone()));
            }
            pet.state = State::Jump;
            pet.state_time = 0.3;
            for vy in [-250., 0., 250.] {
                pet.vel.y = vy;
                canvas.clear();
                draw_claude(&mut canvas, &pet);
                assert!(poses.insert(canvas.pixels.clone()));
            }
        }
    }

    #[test]
    fn pixel_poses_hold_between_common_animation_ticks() {
        use super::*;
        let mut pet = Pet::new(1, crate::engine::Skin::Claude, crate::Vec2::default());
        let mut renderer = Renderer::new().unwrap();
        for state in [
            State::Walk,
            State::Dance,
            State::Laptop,
            State::Stretch,
            State::LookAround,
        ] {
            pet.state = state;
            pet.time = 2.01;
            pet.state_time = 2.01;
            let first = renderer.frame(&pet, false).pixels.clone();
            pet.time = 2.06;
            pet.state_time = 2.06;
            assert_eq!(
                first,
                renderer.frame(&pet, false).pixels,
                "{state:?} must hold its pose during a shared animation tick"
            );
        }
        assert_eq!(pose_time(2.06), 2.0);
        assert!(pose_time(2.09) > 2.0);
    }
    #[test]
    fn document_keeps_its_page_and_glasses_when_facing_either_direction() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Activity;
        pet.activity = crate::activities::ActivityId::new(54);
        pet.time = 1.0;
        pet.state_time = 1.9;
        for facing in [-1.0, 1.0] {
            pet.facing = facing;
            let pixels = &renderer.frame(&pet, false).pixels;
            assert!(
                pixels.iter().filter(|&&c| c == 0xFFD97757).count() > 500,
                "canonical body"
            );
            assert!(
                pixels.iter().filter(|&&c| c == 0xFF1B1B1B).count() >= 40,
                "visible eyes"
            );
            assert!(
                pixels
                    .iter()
                    .filter(|&&c| c >> 24 == 255
                        && (c >> 16 & 255) > 180
                        && (c >> 8 & 255) > 150
                        && (c & 255) > 100)
                    .count()
                    >= 20,
                "readable paper still present"
            );
        }
    }
    #[test]
    fn recoloring_preserves_claude_geometry_and_laptop_colors() {
        use super::*;
        use crate::engine::Skin;
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Idle;
        let mut renderer = Renderer::new().unwrap();
        let original = renderer.frame(&pet, false).pixels.clone();
        pet.body_color = 0x609BD5;
        let colored = renderer.frame(&pet, false).pixels.clone();
        assert!(colored.iter().filter(|&&c| c == 0xFF609BD5).count() > 500);
        assert!(original
            .iter()
            .zip(&colored)
            .all(|(a, b)| a >> 24 == b >> 24));
        assert!(!colored.contains(&0xFFD97757));
        pet.state = State::Laptop;
        pet.state_time = 4.0;
        assert!(renderer.frame(&pet, false).pixels.contains(&0xFF5B5653));
    }
    use super::*;
    use crate::engine::Skin;
    #[test]
    fn alpha_is_premultiplied() {
        let mut c = Canvas::new(2, 2);
        c.pixel(0, 0, 0x80FF0000);
        assert_eq!(c.pixels[0], 0x80800000);
        c.pixel(0, 0, 0x800000FF);
        assert_eq!(c.pixels[0] >> 24, 191);
        assert!(c.pixels[0] & 255 <= c.pixels[0] >> 24);
    }
    #[test]
    fn solo_laptop_natural_finish_stands_and_stows_before_idle() {
        let world = crate::World::default();
        let y = world.area_at(crate::Vec2::new(500.0, 100.0)).bottom();
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(500.0, y));
        p.state = State::Laptop;
        p.state_time = 9.98;
        p.state_duration = 10.0;
        p.auto_reactions = false;
        p.auto_activities = false;
        let mut renderer = Renderer::new().unwrap();
        let last = renderer.frame(&p, false).pixels.clone();
        let top = |pixels: &[u32]| pixels.iter().position(|&pixel| pixel != 0).unwrap() / WIDTH;
        let anchor = p.pos;
        p.update(0.025, &world);
        assert_eq!((p.state, p.pos), (State::Idle, anchor));
        assert_eq!(
            top(&last),
            top(&renderer.frame(&p, false).pixels),
            "stand before the regular 10s handoff, not on the Idle frame"
        );
        assert!(
            !last
                .iter()
                .any(|v| [0xFF393638, 0xFF625B57, 0xFFB9ADA0].contains(v)),
            "the closed laptop has already been tucked away"
        );
    }

    #[test]
    fn laptop_open_type_close_has_three_distinct_phases() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Laptop;
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/qa-0.5.0/previews");
        std::fs::create_dir_all(&preview_dir).unwrap();
        let frames = [0.0, 0.5, 1.5, 3.0, 9.5];
        let mut snapshots = Vec::new();
        for time in frames {
            pet.state_time = time;
            snapshots.push(renderer.frame(&pet, false).pixels.clone());
            renderer
                .canvas
                .save_png(&preview_dir.join(format!("laptop-{time:.1}.png")))
                .unwrap();
        }
        assert_ne!(snapshots[0], snapshots[1], "lid should visibly open");
        assert_ne!(
            snapshots[1], snapshots[2],
            "lid should finish opening before typing"
        );
        assert_ne!(snapshots[2], snapshots[3], "typing should animate");
        assert_ne!(snapshots[3], snapshots[4], "lid should visibly close");
        let closed_laptop = snapshots[0]
            .iter()
            .filter(|pixel| **pixel == 0xFF393638)
            .count();
        let open_laptop = snapshots[2]
            .iter()
            .filter(|pixel| **pixel == 0xFF393638)
            .count();
        assert!(
            open_laptop > closed_laptop,
            "open rear lid should have more visible area"
        );
        assert!(
            snapshots[2].contains(&0xFFB7A99A),
            "rear mark should be visible"
        );
        assert!(
            !snapshots[2].contains(&0xFF9DC6C1),
            "display should face Claude"
        );
    }
    #[test]
    fn a_manual_stretch_raises_then_lowers_its_paws_before_returning_to_idle() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(400., 1040.));
        let w = crate::World::default();
        p.state = State::Idle;
        let mut renderer = Renderer::new().unwrap();
        let neutral = renderer.frame(&p, false).pixels.clone();
        p.command(crate::engine::Command::Stretch, &w);
        assert_eq!(p.state, State::Stretch);
        assert!(
            renderer.frame(&p, false).pixels == neutral,
            "no raised-paw pop at entry"
        );
        p.state_time = 1.0;
        assert!(
            renderer.frame(&p, false).pixels != neutral,
            "stretch actually opens"
        );
        p.state_time = 2.49;
        assert!(
            renderer.frame(&p, false).pixels == neutral,
            "hands settle before the state exits"
        );
    }

    #[test]
    fn waking_stretches_from_the_sleeping_height_with_a_supported_first_pose() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(400., 1040.));
        let w = crate::World::default();
        let mut renderer = Renderer::new().unwrap();
        p.state = State::Sleep;
        p.state_time = 2.55;
        p.auto_activities = true;
        p.auto_reactions = false;
        let absolute = p.pos;
        let torso_top = |pixels: &[u32]| {
            pixels
                .as_chunks::<WIDTH>()
                .0
                .iter()
                .position(|row| row[FEET_X as usize] != 0)
                .unwrap()
        };
        let before = torso_top(&renderer.frame(&p, false).pixels);
        p.update(1.0 / 240.0, &w);
        assert_eq!((p.pos, p.state), (absolute, State::Stretch));
        let first = renderer.frame(&p, false);
        let start = torso_top(&first.pixels);
        assert!(
            (start as i32 - before as i32).abs() <= 6,
            "the body popped from {before} to {start}"
        );
        assert_eq!(
            first.pixels.iter().rposition(|&px| px != 0).unwrap() / WIDTH,
            FEET_Y as usize - 1
        );
        for _ in 0..85 {
            p.update(1.0 / 240.0, &w);
        }
        assert_eq!(p.pos, absolute);
        assert!(torso_top(&renderer.frame(&p, false).pixels) + 8 <= start);
    }

    #[test]
    fn stretch_and_look_around_have_distinct_poses() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Stretch;
        pet.state_time = 0.2;
        let stretch = renderer.frame(&pet, false).pixels.clone();
        pet.state = State::LookAround;
        pet.state_time = 0.2;
        let look_a = renderer.frame(&pet, false).pixels.clone();
        pet.state_time = 0.8;
        let look_b = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(
            stretch, look_a,
            "stretch should use a relaxed extended pose"
        );
        assert_ne!(
            look_a, look_b,
            "look-around should shift the eyes over time"
        );
    }
    #[test]
    fn cursor_gaze_moves_open_eyes_and_stays_clamped() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.time = 1.0;
        let neutral = renderer.frame(&pet, false).pixels.clone();

        pet.gaze = crate::Vec2::new(-1.0, -1.0);
        let left_up = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(neutral, left_up, "open eyes should follow cursor direction");
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/qa-0.5.0/previews");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer
            .canvas
            .save_png(&preview_dir.join("gaze-left-up.png"))
            .unwrap();

        pet.gaze = crate::Vec2::new(1.0, 1.0);
        let right_down = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(left_up, right_down, "eyes should move in both axes");
        renderer
            .canvas
            .save_png(&preview_dir.join("gaze-right-down.png"))
            .unwrap();

        pet.gaze = crate::Vec2::new(50.0, -50.0);
        let extreme = renderer.frame(&pet, false).pixels.clone();
        pet.gaze = crate::Vec2::new(1.0, -1.0);
        let bounded = renderer.frame(&pet, false).pixels.clone();
        assert_eq!(extreme, bounded, "gaze should clamp to normalized bounds");

        for state in [State::Sleep, State::Happy] {
            pet.state = state;
            pet.gaze = crate::Vec2::default();
            let closed_neutral = renderer.frame(&pet, false).pixels.clone();
            pet.gaze = crate::Vec2::new(-1.0, 1.0);
            assert_eq!(
                closed_neutral,
                renderer.frame(&pet, false).pixels,
                "closed eyes in {state:?} should ignore gaze"
            );
        }
        pet.state = State::Idle;
        pet.time = 4.95;
        pet.gaze = crate::Vec2::default();
        let blink = renderer.frame(&pet, false).pixels.clone();
        pet.gaze = crate::Vec2::new(-1.0, 1.0);
        assert_eq!(
            blink,
            renderer.frame(&pet, false).pixels,
            "blink should ignore gaze"
        );
    }

    #[test]
    fn cursor_glance_visibly_tracks_world_direction_when_facing_either_way() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Idle;
        pet.time = 1.0;
        let centroid = |pixels: &[u32]| {
            let mut x_sum = 0.0;
            let mut y_sum = 0.0;
            let mut count = 0.0;
            for y in 165..188 {
                for x in 105..176 {
                    if pixels[y * WIDTH + x] == 0xFF1B1B1B {
                        x_sum += x as f64;
                        y_sum += y as f64;
                        count += 1.0;
                    }
                }
            }
            assert!(count >= 80.0, "both canonical pupils must remain visible");
            (x_sum / count, y_sum / count)
        };
        for facing in [-1.0, 1.0] {
            pet.facing = facing;
            pet.gaze = crate::Vec2::new(-1.0, -1.0);
            let left_up = centroid(&renderer.frame(&pet, false).pixels);
            pet.gaze = crate::Vec2::new(1.0, 1.0);
            let right_down = centroid(&renderer.frame(&pet, false).pixels);
            assert!(
                right_down.0 - left_up.0 >= 4.0,
                "nearby left/right gaze must visibly differ"
            );
            assert!(
                right_down.1 - left_up.1 >= 2.0,
                "nearby up/down gaze must visibly differ"
            );
        }
    }
    #[test]
    fn gestures_keep_hands_and_feet_attached_at_every_pose() {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        for state in [
            State::Wave,
            State::Dance,
            State::Stretch,
            State::Hold,
            State::Walk,
            State::Run,
        ] {
            pet.state = state;
            for tick in 0..12 {
                pet.time = f64::from(tick) / 12.;
                pet.state_time = pet.time;
                c.clear();
                draw_claude(&mut c, &pet);
                // Four-connected pixels must reach the center of the torso.
                let mut stack = vec![(FEET_Y as usize - 25) * WIDTH + FEET_X as usize];
                while let Some(i) = stack.pop() {
                    if c.pixels[i] == 0 {
                        continue;
                    }
                    c.pixels[i] = 0;
                    stack.extend([i - 1, i + 1, i - WIDTH, i + WIDTH]);
                }
                assert!(
                    c.pixels.iter().all(|&c| c == 0),
                    "detached pixels in {state:?} at {tick}"
                );
            }
        }
    }

    #[test]
    fn high_five_reply_is_staggered_but_the_raised_palms_meet_once() {
        use crate::{
            social::{SocialActivity, SocialRole},
            Vec2,
        };
        let mut renderer = Renderer::new().unwrap();
        for scale in [0.75, 1.0, 3.0] {
            for unscaled_gap in [76.0, 84.0, 94.0] {
                for reverse in [false, true] {
                    let mut pair = [
                        Pet::new(1, Skin::Claude, Vec2::new(650., 1040.)),
                        Pet::new(
                            2,
                            Skin::Claude,
                            Vec2::new(650. + unscaled_gap * scale, 1040.),
                        ),
                    ];
                    for (i, p) in pair.iter_mut().enumerate() {
                        p.state = State::Social;
                        p.display_scale = scale;
                        p.facing = if i == 0 { 1.0 } else { -1.0 };
                        p.social = Some(SocialActivity {
                            kind: SocialKind::HighFive,
                            partner_id: 2 - i as u64,
                            role: if (i == 0) != reverse {
                                SocialRole::Initiator
                            } else {
                                SocialRole::Partner
                            },
                            elapsed: 0.0,
                            partner_offset: Vec2::new(unscaled_gap * scale * p.facing, 0.0),
                        });
                    }
                    let mut palm = |p: &mut Pet, tick| {
                        p.social.as_mut().unwrap().elapsed = f64::from(tick) / 12.0;
                        let ox = (p.pos.x - FEET_X * scale).round() as i32;
                        let oy = (p.pos.y - FEET_Y * scale).round() as i32;
                        let canvas = renderer.frame_scaled(p, false, scale);
                        let highlight = crate::palette::Palette::from_rgb(p.body_color).highlight;
                        let mut front_min = i32::MAX;
                        let mut front_max = i32::MIN;
                        let mut y_min = i32::MAX;
                        let mut y_max = i32::MIN;
                        for (i, &color) in canvas.pixels.iter().enumerate() {
                            if color != highlight {
                                continue;
                            }
                            let x = ox + (i % canvas.width) as i32;
                            let y = oy + (i / canvas.width) as i32;
                            if (f64::from(x) - p.pos.x) * p.facing >= 30.0 * scale
                                && f64::from(y) < p.pos.y - 45.0 * scale
                            {
                                front_min = front_min.min(x);
                                front_max = front_max.max(x);
                                y_min = y_min.min(y);
                                y_max = y_max.max(y);
                            }
                        }
                        (front_min, front_max, y_min, y_max)
                    };
                    let early = [palm(&mut pair[0], 3), palm(&mut pair[1], 3)];
                    assert!(
                        early[usize::from(reverse)].2 < early[usize::from(!reverse)].2,
                        "initiator lifts first at {scale} / {unscaled_gap} / {reverse}: {early:?}"
                    );
                    if scale == 1.0 {
                        let before_left = palm(&mut pair[0], 7);
                        let before_right = palm(&mut pair[1], 7);
                        assert!(
                            before_right.0 > before_left.1 + 1,
                            "no touch before the impact beat"
                        );
                    }
                    for tick in [8, 9] {
                        let left = palm(&mut pair[0], tick);
                        let right = palm(&mut pair[1], tick);
                        assert!(
                            left.2.max(right.2) <= left.3.min(right.3),
                            "palms share contact height"
                        );
                        let gap = right.0 - left.1 - 1;
                        assert!(
                            (-1..=2).contains(&gap),
                            "palms touch at {scale} / {unscaled_gap}: gap {gap}"
                        );
                        if scale == 1.0 {
                            assert!(gap >= 0, "mirrored palms do not overlap at native scale");
                            let midpoint = (pair[0].pos.x + pair[1].pos.x) * 0.5;
                            assert!((f64::from(left.1 + 1) - midpoint).abs() <= 1.0);
                            assert!((f64::from(right.0) - midpoint).abs() <= 1.0);
                        }
                    }
                    let left = palm(&mut pair[0], 11);
                    let right = palm(&mut pair[1], 11);
                    assert!(right.0 - left.1 > 3, "the palms separate after the impact");
                }
            }
        }
    }

    #[test]
    fn paired_gestures_follow_shared_elapsed_not_local_state_time() {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
        for kind in [
            SocialKind::DanceTogether,
            SocialKind::ShareLaptop,
            SocialKind::Comfort,
        ] {
            p.state = if kind == SocialKind::ShareLaptop {
                State::Laptop
            } else {
                State::Social
            };
            p.social = Some(crate::social::SocialActivity {
                kind,
                role: SocialRole::Initiator,
                partner_id: 2,
                elapsed: 0.8,
                partner_offset: crate::Vec2::new(100., 0.),
            });
            p.state_time = 0.0;
            c.clear();
            draw_claude(&mut c, &p);
            let before = c.pixels.clone();
            p.state_time = 0.83;
            c.clear();
            draw_claude(&mut c, &p);
            assert!(before == c.pixels, "{kind:?} drifted from the shared clock");
        }
    }

    #[test]
    fn social_dance_partners_answer_each_other_then_settle() {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
        p.state = State::Social;
        draw_claude(&mut c, &p);
        let neutral = c.pixels.clone();
        p.social = Some(crate::social::SocialActivity {
            kind: SocialKind::DanceTogether,
            role: SocialRole::Initiator,
            partner_id: 2,
            elapsed: 0.6,
            partner_offset: crate::Vec2::new(100., 0.),
        });
        c.clear();
        draw_claude(&mut c, &p);
        let lead = c.pixels.clone();
        p.social.as_mut().unwrap().role = SocialRole::Partner;
        c.clear();
        draw_claude(&mut c, &p);
        assert!(lead != c.pixels);
        p.social.as_mut().unwrap().elapsed = 3.95;
        c.clear();
        draw_claude(&mut c, &p);
        assert!(neutral == c.pixels);
    }
    #[test]
    fn greeting_partner_watches_before_waving_and_then_lowers_the_arm() {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Social;
        let mut c = Canvas::new(WIDTH, HEIGHT);
        for (elapsed, raised) in [(0.25, false), (0.75, true), (2.5, false)] {
            pet.social = Some(crate::social::SocialActivity {
                kind: SocialKind::Greeting,
                role: SocialRole::Partner,
                partner_id: 2,
                elapsed,
                partner_offset: crate::Vec2::new(150., 0.),
            });
            c.clear();
            draw_claude(&mut c, &pet);
            let raised_arm = c.pixels[..160 * WIDTH].iter().any(|&c| c != 0);
            assert_eq!(raised_arm, raised);
        }
    }

    #[test]
    fn rising_trails_never_cover_body_pixels() {
        let mut pet = Pet::new(4, Skin::Claude, crate::Vec2::default());
        pet.state = State::Jump;
        pet.vel.y = -700.;
        let mut body = Canvas::new(WIDTH, HEIGHT);
        draw_claude(&mut body, &pet);
        let mut renderer = Renderer::new().unwrap();
        let frame = renderer.frame(&pet, false);
        assert_ne!(body.pixels, frame.pixels);
        for (&original, &combined) in body.pixels.iter().zip(&frame.pixels) {
            if original >> 24 == 255 {
                assert_eq!(combined, original);
            }
        }
    }

    #[test]
    fn social_interactions_have_distinct_rendered_poses() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.time = 1.0;
        let idle = renderer.frame(&pet, false).pixels.clone();
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/qa-0.5.0/previews");
        std::fs::create_dir_all(&preview_dir).unwrap();
        let cases = [
            (SocialKind::Greeting, SocialRole::Initiator, 0.2),
            (SocialKind::HighFive, SocialRole::Initiator, 0.2),
            (SocialKind::DanceTogether, SocialRole::Partner, 0.2),
            (SocialKind::ShareLaptop, SocialRole::Partner, 0.2),
            (SocialKind::Comfort, SocialRole::Partner, 0.2),
        ];
        for (kind, role, elapsed) in cases {
            pet.state = State::Social;
            pet.state_time = elapsed;
            pet.social = Some(crate::social::SocialActivity {
                kind,
                role,
                partner_id: 2,
                elapsed,
                partner_offset: crate::Vec2::new(80.0, 0.0),
            });
            let pose = renderer.frame(&pet, false).pixels.clone();
            assert_ne!(idle, pose, "{kind:?} should have a distinct social pose");
            renderer
                .canvas
                .save_png(&preview_dir.join(format!("social-{kind:?}.png").to_lowercase()))
                .unwrap();
            if matches!(
                kind,
                SocialKind::Greeting
                    | SocialKind::HighFive
                    | SocialKind::DanceTogether
                    | SocialKind::Comfort
            ) {
                pet.state_time = 0.8;
                pet.social.as_mut().unwrap().elapsed = 0.8;
                let later = renderer.frame(&pet, false).pixels.clone();
                assert_ne!(
                    pose, later,
                    "{kind:?} should animate through its interaction"
                );
            }
        }
    }
    #[test]
    fn high_five_reaches_toward_friend_when_facing_left_or_right() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.time = 1.0;
        pet.state = State::Social;
        pet.state_time = 8.0 / 12.0;
        pet.social = Some(crate::social::SocialActivity {
            kind: SocialKind::HighFive,
            role: SocialRole::Initiator,
            partner_id: 2,
            elapsed: 8.0 / 12.0,
            partner_offset: crate::Vec2::new(80.0, 0.0),
        });
        pet.facing = 1.0;
        let right_facing = renderer.frame(&pet, false).pixels.clone();
        pet.facing = -1.0;
        pet.social.as_mut().unwrap().partner_offset.x = -80.0;
        let left_facing = renderer.frame(&pet, false).pixels.clone();
        let hand_bounds = |pixels: &[u32]| {
            let mut xs = (WIDTH, 0);
            for y in 135..160 {
                for x in 0..WIDTH {
                    if pixels[y * WIDTH + x] == 0xFFE8957A {
                        xs.0 = xs.0.min(x);
                        xs.1 = xs.1.max(x);
                    }
                }
            }
            xs
        };
        let right = hand_bounds(&right_facing);
        let left = hand_bounds(&left_facing);
        assert!(
            right.0 > FEET_X as usize,
            "right-facing lead hand should reach right"
        );
        assert!(
            left.1 < FEET_X as usize,
            "left-facing lead hand should reach left"
        );
        // The contact is the palm edge, not its midpoint. Centering the
        // whole palm on the meeting point would overlap the opposite pet.
        let right_offset = (right.1 + 1) as f64 - FEET_X;
        let left_offset = FEET_X - left.0 as f64;
        assert!((right_offset - 40.0).abs() <= 1.0);
        assert!((left_offset - 40.0).abs() <= 1.0);
        assert!((left_offset - right_offset).abs() <= 1.0);
    }

    #[test]
    fn high_five_lifts_and_returns_the_hand_instead_of_only_blinking_a_spark() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Social;
        pet.time = 1.0;
        let count_raised = |pixels: &[u32]| {
            (135..160)
                .flat_map(|y| (165..190).map(move |x| y * WIDTH + x))
                .filter(|&i| pixels[i] == 0xFFE8957A)
                .count()
        };
        let mut samples = Vec::new();
        for elapsed in [0.05, 0.65, 1.95] {
            pet.state_time = elapsed;
            pet.social = Some(crate::social::SocialActivity {
                kind: SocialKind::HighFive,
                role: SocialRole::Initiator,
                partner_id: 2,
                elapsed,
                partner_offset: crate::Vec2::new(80.0, 0.0),
            });
            samples.push(count_raised(&renderer.frame(&pet, false).pixels));
        }
        assert!(
            samples[1] > samples[0] + 20,
            "hand must visibly lift toward contact"
        );
        assert!(
            samples[1] > samples[2] + 20,
            "hand must return after contact"
        );
    }

    #[test]
    fn solo_dance_sit_keeps_the_last_beat_then_folds_onto_planted_paws() {
        use crate::engine::Command;
        let mut renderer = Renderer::new().unwrap();
        let world = crate::World::default();
        for scale in [0.75, 1.0, 3.0] {
            for facing in [-1.0, 1.0] {
                for beat in [1.05, 1.30, 1.55, 1.80] {
                    let mut p = Pet::new(1, Skin::Claude, crate::Vec2::new(400., 1040.));
                    p.display_scale = scale;
                    p.facing = facing;
                    p.state = State::Idle;
                    p.command(Command::Dance, &world);
                    p.state_time = beat;
                    let before = renderer.frame_scaled(&p, false, scale).pixels.clone();
                    p.command(Command::Sit, &world);
                    assert_eq!(p.state, State::Sit, "the command is immediate");
                    let first = renderer.frame_scaled(&p, false, scale);
                    assert!(
                        before
                            .iter()
                            .zip(&first.pixels)
                            .all(|(&a, &b)| (a == 0) == (b == 0)),
                        "no hand or foot pop at {beat}s, {scale}x, facing {facing}"
                    );
                    let top =
                        |c: &Canvas| c.pixels.iter().position(|&px| px != 0).unwrap() / c.width;
                    let mut y = top(first);
                    for tick in 1..=4 {
                        p.state_time = f64::from(tick) / 12.;
                        let frame = renderer.frame_scaled(&p, false, scale);
                        let floor = ((FEET_Y * scale).ceil() as usize - 1) * frame.width;
                        assert!(frame.pixels[floor..floor + frame.width]
                            .iter()
                            .any(|&px| px != 0));
                        let next = top(frame);
                        assert!(
                            next >= y && (next - y) as f64 <= 10. * scale + 1.,
                            "unsteady landing: {y} -> {next}"
                        );
                        y = next;
                    }
                    let settled = renderer.frame_scaled(&p, false, scale).pixels.clone();
                    p.command(Command::Wander, &world);
                    p.command(Command::Sit, &world);
                    let plain = renderer.frame_scaled(&p, false, scale).pixels.clone();
                    assert!(plain != before, "a new Sit never replays the old beat");
                    p.state_time = 4. / 12.;
                    assert!(renderer.frame_scaled(&p, false, scale).pixels == settled);
                }
            }
        }
    }

    #[test]
    fn solo_dance_plants_on_entry_and_before_the_neutral_exit() {
        let mut renderer = Renderer::new().unwrap();
        for scale in [0.75, 1.0, 3.0] {
            for facing in [-1.0, 1.0] {
                for duration in [2.6, 3.0] {
                    let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
                    p.display_scale = scale;
                    p.facing = facing;
                    p.time = 0.3; // fixed blink phase for silhouette comparisons
                    p.state = State::Idle;
                    let base = renderer.frame_scaled(&p, false, scale).pixels.clone();
                    let entering = {
                        p.state = State::Dance;
                        p.state_duration = duration;
                        renderer.frame_scaled(&p, false, scale)
                    };
                    assert_eq!(entering.pixels, base, "starts with a planted neutral pose");

                    p.state_time = 0.58;
                    let dance = renderer.frame_scaled(&p, false, scale);
                    let row = ((FEET_Y * scale).ceil() as usize - 1) * dance.width;
                    let feet = |pixels: &[u32], width| {
                        pixels[row..row + width]
                            .iter()
                            .filter(|&&col| col != 0)
                            .count()
                    };
                    let planted = feet(&base, dance.width);
                    let dancing = feet(&dance.pixels, dance.width);
                    assert!(
                        dancing > 0 && dancing < planted,
                        "one pair supports the beat"
                    );

                    p.state_time = duration - 0.02;
                    let last = renderer.frame_scaled(&p, false, scale);
                    let foot_row = &last.pixels[row..row + last.width];
                    assert_eq!(foot_row, &base[row..row + last.width], "lands before exit");
                    let top = |pixels: &[u32]| {
                        pixels.iter().position(|&col| col != 0).unwrap() / last.width
                    };
                    assert!(
                        (top(&last.pixels).abs_diff(top(&base)) as f64) <= 3.0 * scale + 1.0,
                        "hands and torso are already settled"
                    );
                }
            }
        }
    }

    #[test]
    fn shared_laptop_reaches_only_after_opening_and_retracts_during_close() {
        let mut renderer = Renderer::new().unwrap();
        for scale in [0.75, 1.0, 3.0] {
            for facing in [-1.0, 1.0] {
                let mut props = [None; 2];
                for (ri, role) in [SocialRole::Initiator, SocialRole::Partner]
                    .into_iter()
                    .enumerate()
                {
                    let owner = ri == 0;
                    let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
                    pet.display_scale = scale;
                    pet.facing = facing;
                    pet.state = if owner { State::Laptop } else { State::Social };
                    pet.social = Some(crate::social::SocialActivity {
                        kind: SocialKind::ShareLaptop,
                        role,
                        partner_id: 2,
                        elapsed: 0.0,
                        partner_offset: crate::Vec2::new(139.0 * scale * facing, 0.0),
                    });
                    let shade = crate::palette::Palette::from_rgb(pet.body_color).highlight;
                    let mut frame = |pet: &mut Pet, phase| {
                        pet.social.as_mut().unwrap().elapsed = phase;
                        let buffer = renderer.frame_scaled(pet, false, scale);
                        let mut top = usize::MAX;
                        let mut palm = 0;
                        for (i, &px) in buffer.pixels.iter().enumerate() {
                            if px == 0 {
                                continue;
                            }
                            let x = (i % buffer.width) as f64;
                            let y = (i / buffer.width) as f64;
                            let front = (x - FEET_X * scale) * facing;
                            if front.abs() <= 10.0 * scale {
                                top = top.min(i / buffer.width);
                            }
                            if px == shade && front > 42.0 * scale && y > (FEET_Y - 24.0) * scale {
                                palm += 1;
                            }
                        }
                        (top, palm, buffer.pixels.contains(&0xFF5B5653))
                    };
                    let opening = frame(&mut pet, 0.16);
                    let typing = frame(&mut pet, 2.0);
                    let closing = frame(&mut pet, 9.83);
                    assert!(typing.0 != usize::MAX && closing.0 != usize::MAX);
                    let rise = (typing.0 as f64 - closing.0 as f64) / scale;
                    assert!(
                        rise >= 9.0,
                        "should stand before the scene ends: {scale}, {role:?}"
                    );
                    assert!(opening.1 == 0 && typing.1 > 0 && closing.1 == 0,
                        "reach must rise and retract within the shared scene: {scale}, {role:?}, {opening:?}, {typing:?}, {closing:?}");
                    props[ri] = Some(typing.2);
                }
                assert_eq!(props, [Some(true), Some(false)]);
            }
        }
    }

    #[test]
    fn a_shared_laptop_has_one_owner_and_sits_between_the_two_pets() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Laptop;
        pet.time = 1.0;
        pet.state_time = 2.0;
        pet.social = Some(crate::social::SocialActivity {
            kind: SocialKind::ShareLaptop,
            role: SocialRole::Initiator,
            partner_id: 2,
            elapsed: 2.0,
            partner_offset: crate::Vec2::new(160.0, 0.0),
        });
        let frame = renderer.frame(&pet, false);
        let xs: Vec<_> = frame
            .pixels
            .iter()
            .enumerate()
            .filter(|(_, p)| **p == 0xFF5B5653)
            .map(|(i, _)| (i % WIDTH) as f64)
            .collect();
        assert!(xs.len() > 50, "shared owner must draw the rear lid");
        let center = (xs.iter().copied().fold(f64::INFINITY, f64::min)
            + xs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            * 0.5;
        assert!(
            (center - (FEET_X + 80.0)).abs() < 3.0,
            "shared prop must be halfway to the partner"
        );
        pet.state = State::Social;
        pet.facing = -1.0;
        pet.social.as_mut().unwrap().role = SocialRole::Partner;
        pet.social.as_mut().unwrap().partner_offset.x = -90.0;
        assert!(
            !renderer.frame(&pet, false).pixels.contains(&0xFF5B5653),
            "partner must not draw a duplicate laptop"
        );
    }
    #[test]
    fn activity_state_uses_pack_drawing_path() {
        let mut renderer = Renderer::new().unwrap();
        let mut actor = Canvas::new(WIDTH, HEIGHT);
        let mut foreground = Canvas::new(WIDTH, HEIGHT);
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Activity;
        let palette = crate::palette::Palette::from_rgb(pet.body_color);
        let canonical = [
            palette.body,
            palette.shadow,
            palette.highlight,
            palette.eyes,
        ];
        for (index, spec) in crate::activities::CATALOG.iter().enumerate() {
            pet.activity = Some(spec.id);
            let mut unobscured_face = false;
            for phase in [0.0, 0.2, 0.45, 0.5, 0.65, 0.85] {
                pet.state_time = spec.duration * phase;
                pet.time = pet.state_time;
                actor.clear();
                foreground.clear();
                draw_claude(&mut actor, &pet);
                crate::pack_actions::draw_foreground(
                    &mut foreground,
                    index,
                    pet.state_time,
                    pet.facing,
                    spec.duration,
                );
                let activity = &renderer.frame(&pet, false).pixels;
                let mut body = 0;
                let mut eyes = [false; 2];
                for (i, &color) in actor.pixels.iter().enumerate() {
                    if !canonical.contains(&color) || foreground.pixels[i] != 0 {
                        continue;
                    }
                    assert_eq!(
                        activity[i], color,
                        "{} unoccluded canonical pixel {i} at phase {phase}",
                        spec.slug
                    );
                    if color == palette.body {
                        body += 1;
                    }
                    if color == palette.eyes && (150..205).contains(&(i / WIDTH)) {
                        let x = i % WIDTH;
                        eyes[0] |= (102..144).contains(&x);
                        eyes[1] |= (145..182).contains(&x);
                    }
                }
                assert!(
                    body >= 500,
                    "{} too little visible torso at phase {phase}",
                    spec.slug
                );
                unobscured_face |= eyes[0] && eyes[1];
                assert_eq!(activity[0], 0, "{} transparent margin", spec.slug);
            }
            assert!(
                unobscured_face,
                "{} never shows the two canonical eyes",
                spec.slug
            );
        }
        let coffee = &crate::activities::CATALOG[1];
        assert_eq!(coffee.slug, "angry-pixel-coffee");
        pet.activity = Some(coffee.id);
        pet.state_time = coffee.duration * 0.5;
        pet.time = pet.state_time;
        let mug = 0xFF35506B;
        let contact = 190 * WIDTH + 140;
        let sip = renderer.frame(&pet, false);
        // Columns and rows of one color: left, right, top, bottom.
        let extent = |color: u32| {
            let ink = sip.pixels.iter().enumerate();
            ink.filter(|(_, &v)| v == color)
                .map(|(i, _)| ((i % WIDTH) as i32, (i / WIDTH) as i32))
                .fold((i32::MAX, 0, i32::MAX, 0), |e, (x, y)| {
                    (e.0.min(x), e.1.max(x), e.2.min(y), e.3.max(y))
                })
        };
        let (cup, face) = (extent(mug), extent(palette.eyes));
        // The cup is 16 px wide without its handle. Its rim is at the mouth:
        // in the middle under the closed eyes.
        let aside = cup.0 + 8 - (face.0 + face.1 + 1) / 2;
        let below = cup.2 - face.3;
        assert!(aside.abs() <= 2, "the mug is {aside} px beside the mouth");
        assert!((0..=3).contains(&below), "the rim is {below} px off");
        pet.state_time = 0.0;
        pet.time = 0.0;
        assert_eq!(
            renderer.frame(&pet, false).pixels[contact],
            palette.body,
            "rest pose unobscured"
        );

        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/qa-0.5.0/previews");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer
            .canvas
            .save_png(&preview_dir.join("activity-sample.png"))
            .unwrap();
    }

    #[test]
    fn pair_programming_activity_keeps_only_the_current_claude_and_its_laptop() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Activity;
        pet.activity = Some(crate::activities::ActivityId::new(26).unwrap());
        pet.state_time = 2.0;
        pet.time = 1.0;
        let frame = renderer.frame(&pet, false);
        assert_eq!(frame.pixels[184 * WIDTH + 140], 0xFFD97757);
        let authored = crate::pack_actions::frame(26, 2.0, 4.1).unwrap();
        assert!(
            authored.replace_props,
            "the original human-containing art must stay suppressed"
        );
        let mut props = Canvas::new(WIDTH, HEIGHT);
        crate::activities::draw_activity(
            &mut props,
            pet.activity.unwrap(),
            2.0,
            1.0,
            crate::Vec2::default(),
        );
        crate::pack_actions::draw_foreground(&mut props, 26, 2.0, 1.0, 4.1);
        assert!(
            !props.pixels.contains(&0xFFD97757),
            "props cannot introduce another Claude body"
        );
        assert!(
            props.pixels.iter().any(|&p| p != 0),
            "the authored laptop is present"
        );
    }
    #[test]
    fn flight_progresses_from_push_off_to_bracing_with_its_velocity() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        p.state = State::Jump;
        let mut poses = std::collections::HashSet::new();
        for vy in [-700., -180., 0., 180., 700.] {
            p.state_time = 0.3;
            p.vel.y = vy;
            c.clear();
            draw_claude(&mut c, &p);
            poses.insert(c.pixels.clone());
        }
        assert_eq!(poses.len(), 5);
    }
    #[test]
    fn face_and_edge_climbing_have_distinct_crisp_poses() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Climb;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/climb-modes-preview");
        std::fs::create_dir_all(&dir).unwrap();
        for phase in [0.05, 0.25, 0.45, 0.65] {
            pet.state_time = phase;
            pet.climb_front = false;
            let side = renderer.frame(&pet, false).pixels.clone();
            renderer
                .canvas
                .save_png(&dir.join(format!("edge-{phase}.png")))
                .unwrap();
            pet.climb_front = true;
            let front = renderer.frame(&pet, false).pixels.clone();
            renderer
                .canvas
                .save_png(&dir.join(format!("face-{phase}.png")))
                .unwrap();
            assert_ne!(side, front);
        }
    }
    #[test]
    fn climbing_frames_alternate_and_stay_inside_mascot_bounds() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Climb;
        pet.facing = -1.0;
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/claude-only-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();
        let mut first = None;
        for (index, state_time) in [0.05, 0.25, 0.45, 0.65].into_iter().enumerate() {
            pet.state_time = state_time;
            let pixels = renderer.frame(&pet, false).pixels.clone();
            if let Some(previous) = &first {
                assert_ne!(
                    &pixels, previous,
                    "climbing phase {index} should change the pose"
                );
            } else {
                first = Some(pixels.clone());
            }
            let occupied = pixels
                .iter()
                .enumerate()
                .filter(|(_, px)| **px >> 24 > 0)
                .map(|(i, _)| (i % WIDTH, i / WIDTH));
            let (mut min_x, mut min_y, mut max_x, mut max_y) = (WIDTH, HEIGHT, 0, 0);
            for (x, y) in occupied {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
            assert!(
                min_x >= 90 && max_x < 190 && min_y >= 130 && max_y < 220,
                "climbing frame escaped expected bounds: ({min_x},{min_y})..({max_x},{max_y})"
            );
            renderer
                .canvas
                .save_png(&preview_dir.join(format!("claude-climb-{}.png", index + 1)))
                .unwrap();
        }
    }

    #[test]
    fn approach_walks_and_crouch_sinks_into_a_compact_pose() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Idle;
        pet.time = 0.0;
        let idle = renderer.frame(&pet, false).pixels.clone();
        pet.state = State::Approach;
        pet.time = 0.2;
        let approach = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(idle, approach, "approach should use a walk-like gait");

        pet.state = State::Crouch;
        pet.time = 0.3;
        let top = |pixels: &[u32]| pixels.iter().position(|&c| c != 0).unwrap() / WIDTH;
        let mut last = top(&idle);
        for state_time in [0.03, 0.08, 0.17] {
            pet.state_time = state_time;
            let now = top(&renderer.frame(&pet, false).pixels);
            assert!(now > last, "crouch keeps sinking until it is loaded");
            last = now;
        }
        let crouch = renderer.frame(&pet, false).pixels.clone();
        pet.state_time = 0.22;
        pet.time = 0.35;
        assert!(
            crouch == renderer.frame(&pet, false).pixels,
            "then it waits"
        );
        assert!(
            crouch.contains(&0xFF1B1B1B),
            "canonical eyes remain visible"
        );
        assert!(
            crouch.contains(&0xFFD97757),
            "canonical body palette remains visible"
        );
    }

    #[test]
    fn dance_wave_and_velocity_streaks_animate_only_in_their_states() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/claude-only-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer.frame(&pet, false);
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-idle.png"))
            .unwrap();
        pet.satisfaction = 18.0;
        renderer.frame(&pet, false);
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-mood-low.png"))
            .unwrap();
        pet.satisfaction = 82.0;
        renderer.frame(&pet, false);
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-mood-high.png"))
            .unwrap();
        pet.satisfaction = 75.0;
        pet.state = State::Hold;
        pet.time = 0.4;
        renderer.frame(&pet, false);
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-hold.png"))
            .unwrap();
        pet.state = State::Dance;
        pet.state_time = 0.1;
        let dance_a = renderer.frame(&pet, false).pixels.clone();
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-dance.png"))
            .unwrap();
        pet.state_time = 0.5;
        let dance_b = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(dance_a, dance_b, "dance beats should change Claude's pose");
        pet.state = State::Wave;
        pet.state_time = 0.1;
        let wave_a = renderer.frame(&pet, false).pixels.clone();
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-wave.png"))
            .unwrap();
        pet.state_time = 0.3;
        let wave_b = renderer.frame(&pet, false).pixels.clone();
        assert_ne!(wave_a, wave_b, "the raised hand should wave");

        pet.state = State::Thrown;
        pet.state_time = 0.4;
        pet.dragging = false;
        pet.vel = crate::Vec2::default();
        let still = renderer.frame(&pet, false).pixels.clone();
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-thrown-still.png"))
            .unwrap();
        pet.vel = crate::Vec2::new(900.0, -300.0);
        let moving = renderer.frame(&pet, false).pixels.clone();
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-speed-streaks.png"))
            .unwrap();
        assert_ne!(
            still, moving,
            "fast airborne movement should add velocity-aligned trails"
        );

        pet.state = State::Hold;
        pet.dragging = true;
        let held_fast = renderer.frame(&pet, false).pixels.clone();
        renderer
            .canvas
            .save_png(&preview_dir.join("claude-hold-fast.png"))
            .unwrap();
        pet.vel = crate::Vec2::default();
        let held_still = renderer.frame(&pet, false).pixels.clone();
        assert_eq!(
            held_fast, held_still,
            "held mascots must not show speed streaks"
        );
    }
    #[test]
    fn bubble_is_drawn_at_output_scale_with_coverage() {
        let mut renderer = Renderer::new().unwrap();
        if renderer.font.is_none() {
            return;
        }
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.bubble = Some("приятно :)".into());
        pet.bubble_time = 2.0;
        let regular = renderer.frame(&pet, true).pixels.clone();
        assert_eq!(regular, renderer.frame_scaled(&pet, true, 1.0).pixels);
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/text-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();

        for (scale, suffix) in [
            (0.5, "0_5x"),
            (1.0, "1x"),
            (1.5, "1_5x"),
            (2.0, "2x"),
            (3.0, "3x"),
        ] {
            let frame = renderer.frame_scaled(&pet, true, scale);
            assert_eq!(frame.width, (WIDTH as f64 * scale).round() as usize);
            assert_eq!(frame.height, (HEIGHT as f64 * scale).round() as usize);
            let bubble_top = (95.0 * scale).round() as usize;
            let bubble_bottom = (bubble_top + (54.0 * scale).round() as usize).min(frame.height);
            let near_white = frame
                .pixels
                .iter()
                .enumerate()
                .filter(|(index, pixel)| {
                    let y = index / frame.width;
                    let red = (**pixel >> 16) & 255;
                    let green = (**pixel >> 8) & 255;
                    let blue = **pixel & 255;
                    (bubble_top..bubble_bottom).contains(&y)
                        && red > 210
                        && green > 200
                        && blue > 180
                })
                .count();
            assert!(
                near_white > 30,
                "bubble text should remain readable at {scale}x"
            );
            frame
                .save_png(&preview_dir.join(format!("pleasant-{suffix}.png")))
                .unwrap();
        }
    }

    fn tumbling_pet(tilt: f64) -> Pet {
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Thrown;
        pet.time = 1.0;
        pet.state_time = 0.2;
        pet.vel = crate::Vec2::default();
        pet.body_color = 0x609BD5;
        pet.tilt = tilt;
        pet.visual_tilt = tilt;
        pet.bubble = Some("Кувырок!".into());
        pet.bubble_time = 2.0;
        pet
    }

    fn body_rows(pixels: &[u32], color: u32) -> (usize, usize, usize) {
        let mut count = 0;
        let (mut top, mut bottom) = (HEIGHT, 0);
        for (i, pixel) in pixels.iter().enumerate() {
            if *pixel == color {
                count += 1;
                top = top.min(i / WIDTH);
                bottom = bottom.max(i / WIDTH);
            }
        }
        (count, top, bottom)
    }

    #[test]
    fn desktop_render_does_not_draw_the_mood_bar() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.bubble = Some("Лапки побереги!".into());
        pet.bubble_time = 2.0;
        let kind = crate::social::SocialKind::Tower;
        let mut assert_no_meter = |in_tower: bool| {
            pet.state = if in_tower { State::Social } else { State::Idle };
            pet.social = in_tower.then_some(crate::social::SocialActivity {
                kind,
                role: crate::social::SocialRole::Partner,
                partner_id: 2,
                elapsed: 0.0,
                partner_offset: crate::Vec2::default(),
            });
            let (left, top) = if in_tower {
                ((FEET_X - 21.0 - 72.0) as usize, (FEET_Y - 30.0) as usize)
            } else {
                ((FEET_X - 21.0) as usize, 139_usize)
            };
            for (score, fill) in [(15.0, 0xFFE86B59), (55.0, 0xFFE5B85C), (90.0, 0xFF77C88A)] {
                pet.satisfaction = score;
                let frame = renderer.frame(&pet, true);
                for row in top..(top + 4) {
                    let bar = &frame.pixels[(row * WIDTH + left)..(row * WIDTH + left + 42)];
                    assert!(
                        !bar.contains(&fill) && !bar.contains(&0xFF493B35),
                        "former mood meter paints in tower={in_tower}, score={score}, row={row}"
                    );
                }
            }
        };
        assert_no_meter(false);
        assert_no_meter(true);
    }

    #[test]
    fn all_tumble_poses_fit_the_reserved_ceiling_clearance() {
        let mut renderer = Renderer::new().unwrap();
        let mut maximum_height: f64 = 0.0;
        for squash in [0.0, 0.5, 1.0] {
            for facing in [-1.0, 1.0] {
                for step in 0..24 {
                    let mut pet = tumbling_pet(step as f64 * ROTATION_STEP);
                    pet.squash = squash;
                    pet.facing = facing;
                    let frame = renderer.frame(&pet, false);
                    let top = frame.pixels.iter().position(|p| p >> 24 != 0).unwrap() / WIDTH;
                    maximum_height = maximum_height.max(FEET_Y - top as f64);
                }
            }
        }
        assert!(
            maximum_height <= crate::engine::TUMBLE_HEADROOM,
            "rendered tumble needs {maximum_height}px of headroom"
        );
    }

    #[test]
    fn tumbling_body_rotates_crisply_while_bubble_stays_upright() {
        let mut renderer = Renderer::new().unwrap();
        let upright = renderer.frame(&tumbling_pet(0.0), true).pixels.clone();
        let quarter = renderer
            .frame(&tumbling_pet(std::f64::consts::FRAC_PI_2), true)
            .pixels
            .clone();
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/impact-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer
            .canvas
            .save_png(&preview_dir.join("tumble-90.png"))
            .unwrap();
        assert_ne!(upright, quarter, "the body must visibly rotate");

        // Palette and proportions survive: the same body color covers about
        // the same area, and no blended in-between colors are introduced.
        let (upright_body, _, upright_bottom) = body_rows(&upright, 0xFF609BD5);
        let (rotated_body, rotated_top, rotated_bottom) = body_rows(&quarter, 0xFF609BD5);
        assert!(upright_body > 500);
        let ratio = rotated_body as f64 / upright_body as f64;
        assert!((0.85..=1.15).contains(&ratio), "body area ratio {ratio}");
        assert!(
            !quarter.contains(&0xFFD97757),
            "custom palette must persist"
        );
        let palette: std::collections::HashSet<u32> = upright.iter().copied().collect();
        assert!(
            quarter[(150 * WIDTH)..].iter().all(|c| palette.contains(c)),
            "nearest-neighbor rotation must not invent antialiased colors"
        );
        // A rotated body is lifted to the feet line instead of sinking.
        assert!(rotated_bottom <= FEET_Y as usize && upright_bottom <= FEET_Y as usize);
        assert!(rotated_top > 100, "rotated body must stay below the bubble");

        // Speech rows stay identical.
        assert_eq!(
            upright[(90 * WIDTH)..(130 * WIDTH)],
            quarter[(90 * WIDTH)..(130 * WIDTH)],
            "speech bubble must stay upright and unchanged"
        );
    }

    #[test]
    fn rotation_is_quantized_and_dizzy_shows_stars_upright() {
        let mut renderer = Renderer::new().unwrap();
        let upright = renderer.frame(&tumbling_pet(0.0), false).pixels.clone();
        let tiny = renderer.frame(&tumbling_pet(0.04), false).pixels.clone();
        assert_eq!(upright, tiny, "sub-step tilts snap to the upright sprite");
        let step = renderer.frame(&tumbling_pet(0.13), false).pixels.clone();
        assert_ne!(upright, step, "a turn is visible");
        for tilt in [0.6, 1.3, 2.4, -2.9, std::f64::consts::PI] {
            let frame = renderer.frame(&tumbling_pet(tilt), false).pixels.clone();
            let (count, _, bottom) = body_rows(&frame, 0xFF609BD5);
            assert!(count > 400, "body stays visible at tilt {tilt}");
            assert!(bottom <= FEET_Y as usize, "no sinking at tilt {tilt}");
        }
        let mut dizzy = tumbling_pet(0.0);
        dizzy.state = State::Dizzy;
        dizzy.state_duration = 1.2;
        dizzy.state_time = 0.3;
        let stars = renderer.frame(&dizzy, false).pixels.clone();
        assert!(stars.contains(&0xFFF2D46B), "dizzy stars should be drawn");
        assert!(stars.contains(&0xFF609BD5));
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/impact-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer
            .canvas
            .save_png(&preview_dir.join("dizzy.png"))
            .unwrap();
        // A dragged pet is never drawn rotated.
        let mut held = tumbling_pet(1.3);
        held.dragging = true;
        assert_eq!(body_angle(&held), 0.0);
    }

    #[test]
    fn simulated_tumble_rotation_holds_within_each_twelve_hertz_pose_frame() {
        let world = crate::World {
            work_areas: vec![crate::Rect::new(0.0, 0.0, 1600.0, 900.0)],
            ..crate::World::default()
        };
        let mut pet = Pet::new(3, Skin::Claude, crate::Vec2::new(500.0, 900.0));
        pet.state = State::Idle;
        pet.auto_activities = false;
        pet.auto_reactions = false;
        assert!(pet.knock_back(crate::engine::Knock {
            direction: 1.0,
            strength: 1000.0,
        }));
        let mut last: Option<(i64, State, f64)> = None;
        let mut changes = 0;
        for _ in 0..240 {
            pet.update(1.0 / 240.0, &world);
            let tick = (pet.time * 12.0 + 1e-8).floor() as i64;
            let angle = body_angle(&pet);
            if let Some((last_tick, last_state, last_angle)) = last {
                if last_tick == tick && last_state == pet.state && pet.state == State::Thrown {
                    assert_eq!(last_angle, angle, "rotation must hold inside a pose frame");
                } else if last_angle != angle {
                    changes += 1;
                }
            }
            last = Some((tick, pet.state, angle));
        }
        assert!(
            changes >= 4,
            "the held rotation still advances each pose frame"
        );
    }

    #[test]
    fn scaled_desktop_frames_rotate_the_body_but_not_speech() {
        let mut renderer = Renderer::new().unwrap();
        let scale = 1.5;
        let upright = renderer
            .frame_scaled(&tumbling_pet(0.0), true, scale)
            .pixels
            .clone();
        let rolled = renderer
            .frame_scaled(&tumbling_pet(std::f64::consts::FRAC_PI_2), true, scale)
            .pixels
            .clone();
        let width = (WIDTH as f64 * scale).round() as usize;
        assert_eq!(upright.len(), rolled.len());
        assert_ne!(upright, rolled, "the scaled body must rotate too");
        let preview_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("work/impact-preview");
        std::fs::create_dir_all(&preview_dir).unwrap();
        renderer
            .scaled_canvas
            .save_png(&preview_dir.join("tumble-90-scale-1_5.png"))
            .unwrap();
        // The bubble is drawn at output resolution after the rotated body.
        let rows = (140 * width)..(190 * width);
        assert_eq!(upright[rows.clone()], rolled[rows], "speech stays upright");
        let body = |pixels: &[u32]| pixels.iter().filter(|c| **c == 0xFF609BD5).count();
        let ratio = body(&rolled) as f64 / body(&upright) as f64;
        assert!((0.85..=1.15).contains(&ratio), "scaled body area {ratio}");
    }
}
