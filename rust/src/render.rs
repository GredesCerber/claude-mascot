//! CPU renderer. Pixels are premultiplied ARGB u32 (BGRA in little-endian memory).
//! No native handles or behavior decisions live here.
use crate::engine::{Pet, State};
use crate::letters::{self, Letters};
use crate::social::{SocialKind, SocialRole};
use std::path::Path;

pub const WIDTH: usize = 280;
pub const HEIGHT: usize = 240;
pub const FEET_X: f64 = 140.0;
pub const FEET_Y: f64 = 216.0;
/// Body rotation pivot height above the feet (center of the contact box).
pub(crate) const BODY_PIVOT_Y: f64 = 27.5;
/// Small effects share one stepped clock; the pet itself moves continuously.
pub(crate) fn pose_time(time: f64) -> f64 {
    if time.is_finite() {
        (time.max(0.0) * 12.0 + 1e-8).floor() / 12.0
    } else {
        0.0
    }
}

/// Size of the blocks that effects are made of, in pixels at 100% scale.
const UNIT: f64 = 5.0;

fn speech_visible(pet: &Pet) -> bool {
    pet.social.is_none_or(|activity| {
        matches!(activity.kind, SocialKind::Tower | SocialKind::Train)
            || crate::social::in_turn(activity.kind)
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

/// A part of a canvas: from `left` and `top` up to `right` and `bottom`, those
/// two not included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}
impl Area {
    pub fn of(canvas: &Canvas) -> Self {
        Self {
            left: 0,
            top: 0,
            right: canvas.width,
            bottom: canvas.height,
        }
    }
    /// The smallest part that holds both.
    pub(crate) fn and(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn shifted(self, (x, y): (i32, i32)) -> Self {
        let (x, y) = (x as usize, y as usize);
        Self {
            left: self.left + x,
            top: self.top + y,
            right: self.right + x,
            bottom: self.bottom + y,
        }
    }
    /// The smallest part that holds everything that is not empty.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn used(pixels: &[u32], width: usize) -> Option<Self> {
        Self::around(pixels.chunks(width).enumerate(), width, |row, x| {
            row[x] != 0
        })
    }
    /// The smallest part that holds every difference between two pictures of
    /// the same size.
    fn changed(old: &[u32], new: &[u32], width: usize) -> Option<Self> {
        let rows = old.chunks(width).zip(new.chunks(width)).enumerate();
        // Most rows are equal, and that is quick to tell.
        let rows = rows.filter(|(_, (a, b))| a != b);
        Self::around(rows, width, |(a, b), x| a[x] != b[x])
    }
    fn around<R>(
        rows: impl Iterator<Item = (usize, R)>,
        width: usize,
        counts: impl Fn(&R, usize) -> bool,
    ) -> Option<Self> {
        let mut area: Option<Self> = None;
        for (y, row) in rows {
            let Some(left) = (0..width).find(|&x| counts(&row, x)) else {
                continue;
            };
            let right = (left..width).rfind(|&x| counts(&row, x)).unwrap_or(left) + 1;
            let line = Self {
                left,
                top: y,
                right,
                bottom: y + 1,
            };
            area = Some(area.map_or(line, |area| area.and(line)));
        }
        area
    }
}

/// What the window of one pet shows. The pose changes a few times a second and
/// the screen is painted up to 240 times: this tells what is left to do.
#[derive(Default)]
pub struct Shown {
    /// Before it is enlarged.
    small: Vec<u32>,
    speech: Option<String>,
    scale: f64,
    fit: f64,
    canvas: Canvas,
}
impl Shown {
    pub fn pixels(&self) -> &[u32] {
        &self.canvas.pixels
    }
}

#[derive(Default)]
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
    pub(crate) fn over_premultiplied(&mut self, x: usize, y: usize, source: u32) {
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
    pub fn scaled(&self, scale: f64) -> Self {
        let mut out = Self::new(0, 0);
        self.scale_into(&mut out, scale, Area::of(self));
        out
    }
    /// Bring `part` of this canvas up to date in its enlarged copy, and tell
    /// where that is. A copy of another size is made anew.
    fn scale_into(&self, out: &mut Self, scale: f64, part: Area) -> Area {
        let size = |v: usize| (v as f64 * scale).round() as usize;
        let mut part = part;
        if (out.width, out.height) != (size(self.width), size(self.height)) {
            *out = Self::new(size(self.width), size(self.height));
            part = Area::of(self);
        }
        // Where a row and a column come from. A column is taken by its middle,
        // and one between two pixels goes to the outer: so the left and the
        // right half mirror each other at every size of the slider.
        let from_row = |y: usize| ((y as f64 / scale) as usize).min(self.height - 1);
        let from_column = |x: usize| {
            let middle = self.width as f64 / 2.0;
            let aside = (x as f64 + 0.5) / scale - middle;
            let outer = ((middle + aside.abs() + 1e-9) as usize).min(self.width - 1);
            if aside < 0.0 {
                self.width - 1 - outer
            } else {
                outer
            }
        };
        // The first one that comes from `v` or from behind it.
        let first = |v: usize, end: usize, from: &dyn Fn(usize) -> usize| {
            let near = ((v as f64 * scale) as usize).saturating_sub(1);
            (near..end).find(|&at| from(at) >= v).unwrap_or(end)
        };
        let to = Area {
            left: first(part.left, out.width, &from_column),
            top: first(part.top, out.height, &from_row),
            right: first(part.right, out.width, &from_column),
            bottom: first(part.bottom, out.height, &from_row),
        };
        let columns: Vec<usize> = (to.left..to.right).map(from_column).collect();
        for y in to.top..to.bottom {
            let sy = from_row(y);
            let row = y * out.width + to.left..y * out.width + to.right;
            if y > to.top && from_row(y - 1) == sy {
                out.pixels
                    .copy_within(row.start - out.width..row.end - out.width, row.start);
                continue;
            }
            let source = &self.pixels[sy * self.width..][..self.width];
            for (pixel, &sx) in out.pixels[row].iter_mut().zip(&columns) {
                *pixel = source[sx];
            }
        }
        to
    }
    /// Onto a canvas `scale` times as large, everything on it `fit` times that,
    /// around the feet. What does not fit is cut off.
    fn zoom_into(&self, out: &mut Self, scale: f64, fit: f64) {
        let size = |v: usize| (v as f64 * scale).round() as usize;
        if (out.width, out.height) != (size(self.width), size(self.height)) {
            *out = Self::new(size(self.width), size(self.height));
        }
        let from = |at: usize, feet: f64, end: usize| {
            let v = feet + (at as f64 + 0.5 - feet * scale) / (scale * fit);
            (v >= 0.0 && v < end as f64).then_some(v as usize)
        };
        let columns: Vec<_> = (0..out.width)
            .map(|x| from(x, FEET_X, self.width))
            .collect();
        for y in 0..out.height {
            let row = &mut out.pixels[y * out.width..][..out.width];
            let Some(sy) = from(y, FEET_Y, self.height) else {
                row.fill(0);
                continue;
            };
            let source = &self.pixels[sy * self.width..][..self.width];
            for (pixel, column) in row.iter_mut().zip(&columns) {
                *pixel = column.map_or(0, |x| source[x]);
            }
        }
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
    /// The caller shows frames in a window at `pos - feet * scale` rounded to
    /// whole pixels, as the application does. Planted feet then make up for
    /// the rounding. Off for plain pictures, which must mirror exactly.
    pub in_window: bool,
    scaled_canvas: Canvas,
    /// Reused scratch layer for the body while it is rotated by a tumble.
    body: Canvas,
    letters: Letters,
}
impl Renderer {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            canvas: Canvas::new(WIDTH, HEIGHT),
            in_window: false,
            scaled_canvas: Canvas::new(WIDTH, HEIGHT),
            body: Canvas::new(WIDTH, HEIGHT),
            letters: Letters::default(),
        })
    }
    pub fn frame(&mut self, pet: &Pet, show_bubbles: bool) -> &Canvas {
        self.canvas.clear();
        let animation_time = pose_time(pet.time);
        let snap = if self.in_window && pet.pos.x.is_finite() && pet.pos.y.is_finite() {
            let scale = pet.display_scale.clamp(0.5, 3.0);
            let lost = |v: f64| (v - v.round()) / scale;
            crate::Vec2::new(
                lost(pet.pos.x - FEET_X * scale),
                lost(pet.pos.y - FEET_Y * scale),
            )
        } else {
            crate::Vec2::default()
        };
        draw_motion_trails(&mut self.canvas, pet);
        // An interrupted scene does not lose its prop in one frame.
        self.body.clear();
        if let Some(size) = crate::rig::tucked(pet, &mut self.body) {
            blit_shrunk(&self.body, &mut self.canvas, size);
        }
        crate::rig::props(pet, &mut self.canvas, false);
        let turn = crate::rig::turn(pet);
        if turn == crate::rig::Turn::NONE {
            crate::rig::draw(&mut self.canvas, pet, snap);
        } else {
            // The same sprite is drawn once, then rotated with
            // nearest-neighbor sampling. Speech stays upright.
            self.body.clear();
            crate::rig::draw(&mut self.body, pet, snap);
            blit_rotated(&self.body, &mut self.canvas, turn);
        }
        crate::rig::fallen(&mut self.canvas, pet);
        crate::rig::props(pet, &mut self.canvas, true);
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
            let t = crate::rig::asleep(pet).map(pose_time);
            let phase = t.map_or(0.0, |t| (t / crate::rig::breath(pet)).fract());
            if t.is_some() && (0.06..0.94).contains(&phase) {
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
                    SNORE_SIZE,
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
        let scale = valid_scale(scale);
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
                    &mut self.letters,
                    text,
                    tall,
                    scale,
                );
            }
        }
        &self.scaled_canvas
    }
    /// The same picture as [`Self::frame_scaled`], kept in `picture`. Returns
    /// the part that is not as it was, if there is one.
    pub fn repaint(
        &mut self,
        picture: &mut Shown,
        pet: &Pet,
        show_bubbles: bool,
        scale: f64,
    ) -> Option<Area> {
        let scale = valid_scale(scale);
        self.letters.prepare(&[SNORE_SIZE, speech_size(scale)]);
        // At its own size a picture has the speech in it, see `frame_scaled`.
        let enlarged = scale != 1.0;
        self.frame(pet, show_bubbles && !enlarged);
        let speech = pet
            .bubble
            .as_deref()
            .filter(|_| enlarged && show_bubbles && pet.bubble_time > 0.0 && speech_visible(pet));
        let fresh = (picture.scale, picture.fit) != (scale, 1.0)
            || picture.small.len() != self.canvas.pixels.len();
        let mut changed = if fresh || picture.speech.as_deref() != speech {
            Some(Area::of(&self.canvas))
        } else {
            Area::changed(&picture.small, &self.canvas.pixels, self.canvas.width)
        }?;
        if speech.is_some() {
            // It lies over the pet: both anew.
            changed = Area::of(&self.canvas);
        }
        (picture.scale, picture.fit) = (scale, 1.0);
        picture.small.clone_from(&self.canvas.pixels);
        if picture.speech.as_deref() != speech {
            picture.speech = speech.map(String::from);
        }
        let changed = self.canvas.scale_into(&mut picture.canvas, scale, changed);
        if let Some(text) = speech {
            draw_bubble(&mut picture.canvas, &mut self.letters, text, false, scale);
        }
        Some(changed)
    }
    /// The same for a pet that is `fit` times as large as usual for a while. The
    /// window keeps its size and the feet their place in it.
    pub fn repaint_fit(
        &mut self,
        picture: &mut Shown,
        pet: &Pet,
        show_bubbles: bool,
        scale: f64,
        fit: f64,
    ) -> Option<Area> {
        if (fit - 1.0).abs() < 1e-6 || !fit.is_finite() || fit <= 0.0 {
            return self.repaint(picture, pet, show_bubbles, scale);
        }
        let scale = valid_scale(scale);
        self.letters.prepare(&[SNORE_SIZE, speech_size(scale)]);
        self.frame(pet, false);
        let speech = pet
            .bubble
            .as_deref()
            .filter(|_| show_bubbles && pet.bubble_time > 0.0 && speech_visible(pet));
        if (picture.scale, picture.fit) == (scale, fit)
            && picture.speech.as_deref() == speech
            && picture.small == self.canvas.pixels
        {
            return None;
        }
        self.canvas.zoom_into(&mut picture.canvas, scale, fit);
        if let Some(text) = speech {
            draw_bubble(&mut picture.canvas, &mut self.letters, text, false, scale);
        }
        (picture.scale, picture.fit) = (scale, fit);
        picture.small.clone_from(&self.canvas.pixels);
        picture.speech = speech.map(String::from);
        Some(Area::of(&picture.canvas))
    }
    fn text(&mut self, text: &str, x: f64, y: f64, size: f32, color: u32) {
        draw_text(
            &mut self.canvas,
            &mut self.letters,
            text,
            (x, y),
            size,
            color,
        );
    }
    fn bubble(&mut self, text: &str, tall: bool) {
        draw_bubble(&mut self.canvas, &mut self.letters, text, tall, 1.0);
    }
}

fn valid_scale(scale: f64) -> f64 {
    if scale.is_finite() {
        scale.clamp(0.5, 3.0)
    } else {
        1.0
    }
}

const SNORE_SIZE: f32 = 15.0;

/// At small UI scales preserve a readable minimum physical font size.
fn speech_size(scale: f64) -> f32 {
    (16.0 * scale as f32).clamp(13.0, 40.0)
}

pub(crate) fn draw_text(
    canvas: &mut Canvas,
    letters: &mut Letters,
    text: &str,
    origin: (f64, f64),
    size: f32,
    color: u32,
) {
    let Some(letters) = letters.of(text, size) else {
        return;
    };
    let (mut x, y) = origin;
    for ch in text.chars() {
        let Some((metrics, coverage)) = letters.get(&ch) else {
            continue;
        };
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

fn draw_bubble(canvas: &mut Canvas, letters: &mut Letters, text: &str, tall: bool, scale: f64) {
    let scale = scale.clamp(0.5, 3.0);
    let font_size = speech_size(scale);
    let margin_x = (12.0 * scale).max(6.0);
    let max_text_width = (canvas.width as f64 - margin_x * 2.0).max(0.0);
    let mut text = text.chars().take(40).collect::<String>();
    let Some(known) = letters.of(&text, font_size) else {
        return;
    };
    while letters::width(known, &text) > max_text_width && !text.is_empty() {
        text.pop();
    }
    let w = (letters::width(known, &text) + margin_x * 2.0).min(canvas.width as f64);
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
        letters,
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
/// `press` flattens the picture towards its lowest pixel. A pet that is `free`
/// is in the air and nothing is lifted.
fn blit_rotated(src: &Canvas, dst: &mut Canvas, turn: crate::rig::Turn) {
    let crate::rig::Turn {
        angle,
        press,
        middle,
        free,
        ground,
    } = turn;
    let (w, h) = (src.width, src.height);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
    // The corners of the first and the last pixel of every row.
    let mut outline = Vec::new();
    for (y, row) in src.pixels.chunks_exact(w.max(1)).enumerate().take(h) {
        let seen = |pixel: &u32| pixel >> 24 != 0;
        let (Some(from), Some(to)) = (row.iter().position(seen), row.iter().rposition(seen)) else {
            continue;
        };
        (x0, x1) = (x0.min(from), x1.max(to));
        (y0, y1) = (y0.min(y), y1.max(y));
        for x in [from as f64, to as f64 + 1.0] {
            outline.extend([(x, y as f64), (x, y as f64 + 1.0)]);
        }
    }
    if x0 > x1 || y0 > y1 {
        return;
    }
    let (sin, cos) = angle.sin_cos();
    let pivot = middle.map_or((FEET_X, FEET_Y - BODY_PIVOT_Y), |at| {
        (FEET_X + at.x, FEET_Y + at.y)
    });
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (cx, cy) in outline {
        let (rx, ry) = (cx - pivot.0, cy - pivot.1);
        let x = rx * cos - ry * sin;
        let y = rx * sin + ry * cos;
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let mut bottom = pivot.1 + max_y;
    bottom -= (bottom - y1 as f64 - 1.0).max(0.0) * (1.0 - free);
    if let Some((below, firm)) = ground {
        let floor = FEET_Y + below;
        bottom = (bottom + (floor - bottom) * firm).min(floor);
    }
    let wide = press.powf(-0.5);
    (min_x, max_x) = (min_x * wide, max_x * wide);
    (min_y, max_y) = (min_y * press, max_y * press);
    let target = (pivot.0, bottom - max_y);
    let bx0 = (target.0 + min_x).floor().max(0.0) as usize;
    let by0 = (target.1 + min_y).floor().max(0.0) as usize;
    let bx1 = ((target.0 + max_x).ceil().max(0.0) as usize).min(dst.width);
    let by1 = ((target.1 + max_y).ceil().max(0.0) as usize).min(dst.height);
    let (columns, rows) = (x0 as f64..(x1 + 1) as f64, y0 as f64..(y1 + 1) as f64);
    for dy in by0..by1 {
        let ry = (dy as f64 + 0.5 - target.1) / press;
        let (across, down) = (ry * sin, ry * cos);
        for dx in bx0..bx1 {
            // Inverse-map the destination pixel center into the source sprite.
            let rx = (dx as f64 + 0.5 - target.0) / wide;
            let sx = rx * cos + across + pivot.0;
            let sy = -rx * sin + down + pivot.1;
            if !columns.contains(&sx) || !rows.contains(&sy) {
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
    let from = |v: usize, c: f64, end: usize| {
        let at = (c + (v as f64 + 0.5 - c) / size).floor();
        (0.0..end as f64).contains(&at).then_some(at as usize)
    };
    let columns = (0..dst.width).filter_map(|x| Some((x, from(x, cx, src.width)?)));
    let columns: Vec<_> = columns.collect();
    for y in 0..dst.height {
        let Some(sy) = from(y, cy, src.height) else {
            continue;
        };
        // Most of the canvas is empty.
        let row = &src.pixels[sy * src.width..][..src.width];
        if row.iter().all(|pixel| pixel >> 24 == 0) {
            continue;
        }
        for &(x, sx) in &columns {
            let pixel = row[sx];
            if pixel >> 24 != 0 {
                dst.over_premultiplied(x, y, pixel);
            }
        }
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

/// The body as `frame` draws it, without trails, props and speech.
#[cfg(test)]
fn draw_claude(c: &mut Canvas, p: &Pet) {
    crate::rig::draw(c, p, crate::Vec2::default());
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
        for spec in crate::activities::visible() {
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
                    pet.walk_distance = pet.time * 55.;
                    let frame = renderer.frame(&pet, false);
                    let bottom = frame.pixels.iter().rposition(|&c| c != 0).unwrap() / WIDTH;
                    // A run leaves the ground, but not by much.
                    let up = if state == State::Run { 7 } else { 1 };
                    let ground = FEET_Y as usize - up..FEET_Y as usize;
                    assert!(ground.contains(&bottom), "{id} {state:?} at {tick}");
                    poses.push(frame.pixels.iter().filter(|&&c| c != 0).count());
                }
            }
            assert!(sequences.insert(poses));
        }
    }
    #[test]
    fn walk_uses_distance_instead_of_wall_time() {
        let mut p = Pet::new(1, Skin::Claude, crate::Vec2::default());
        p.state = State::Walk;
        p.state_time = 0.7;
        p.walk_distance = 20.0;
        let mut renderer = Renderer::new().unwrap();
        p.time = 0.25;
        let held = renderer.frame(&p, false).pixels.clone();
        p.time = 0.5;
        assert!(
            held == renderer.frame(&p, false).pixels,
            "feet must stay planted without travel"
        );
        p.walk_distance = 26.0;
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
                pet.walk_distance = pet.time * if state == State::Run { 150.0 } else { 55.0 };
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
            if matches!(state, State::Idle | State::Walk | State::Sit) {
                // Continuous, but still only a breath or a step's worth.
                let range = tops.last().unwrap() - tops.first().unwrap();
                assert!((1..=8).contains(&range), "{state:?}: {tops:?}");
            } else {
                let range = tops.last().unwrap() - tops.first().unwrap();
                assert!((8..=20).contains(&range), "{state:?}: {tops:?}");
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
            assert_eq!((p.pos, p.state), (pos, State::Idle));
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
            let current = chase_floor_centers(&mut renderer, &pet);
            assert!(initial
                .iter()
                .all(|old| current.iter().any(|new| (new - old).abs() <= 1.0)));
        }
        pet.command(crate::engine::Command::Sit, &world);
        assert_eq!(pet.state, State::Sit);
    }

    #[test]
    fn natural_sleep_begins_on_its_feet_and_can_be_interrupted() {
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
        let before = r.frame(&p, false).pixels.clone();
        let position = p.pos;
        p.update(1. / 240., &world);
        assert_eq!(
            (p.state, p.pos, p.vel),
            (State::Sleep, position, crate::Vec2::default())
        );
        assert!(r.frame(&p, false).pixels == before, "no pop at the start");
        for _ in 0..2 * 240 {
            p.update(1. / 240., &world);
            let floor = (FEET_Y as usize - 1) * WIDTH;
            let row = &r.frame(&p, false).pixels[floor..floor + WIDTH];
            assert!(row.iter().any(|&px| px != 0));
        }
        assert_eq!((p.state, p.pos), (State::Sleep, position));
        assert!(top(&r.frame(&p, false).pixels) >= top(&before) + 12);
        world.idle_seconds = 0.;
        p.state_time = 1.0;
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
            // A seat is a little higher than a bed, but nobody stands up.
            assert!(top(r.frame(&p, false)).abs_diff(before) <= 6);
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
        assert!(p.dragging);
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
        p.state_time = 1. / 12.;
        p.command(Command::Sit, &world);
        assert_eq!(p.state_time, 1. / 12., "repeated Sit must not rewind");
        p.command(Command::Dance, &world);
        assert_eq!(p.state, State::Dance);

        p.state_time = 1.30;
        p.command(Command::Sit, &world);
        assert_eq!((p.state, p.pos, p.state_time), (State::Sit, floor, 0.));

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
        assert!(p.dragging);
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
                pet.walk_distance = 13.0 * f64::from(tick);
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
        assert!(renderer.frame(&pet, false).pixels.contains(&0xFF8390A6));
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
                .any(|v| [0xFF8390A6, 0xFFB3BECE, 0xFF5D6A80].contains(v)),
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
            .filter(|pixel| **pixel == 0xFF8390A6)
            .count();
        let open_laptop = snapshots[2]
            .iter()
            .filter(|pixel| **pixel == 0xFF8390A6)
            .count();
        assert!(
            open_laptop > closed_laptop,
            "open rear lid should have more visible area"
        );
        assert!(
            snapshots[2].contains(&0xFF2C3A52),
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
        // The hand-off from the pose before is over.
        (p.time, p.state_time) = (1.0, 1.0);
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
        // One eye after the other first, then the long stretch.
        p.auto_activities = false;
        p.show_variant(Some(0));
        for _ in 0..340 {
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
    fn the_coffee_mug_meets_the_mouth() {
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(1, Skin::Claude, crate::Vec2::default());
        pet.state = State::Activity;
        let palette = crate::palette::Palette::from_rgb(pet.body_color);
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
            // The body hangs a little under the engine's point between two pulls.
            assert!(
                min_x >= 90 && max_x < 190 && min_y >= 130 && max_y < 226,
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
        if renderer.letters.of("a", 16.0).is_none() {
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
                    let mut pet = tumbling_pet(f64::from(step) * std::f64::consts::PI / 12.0);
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
        assert!(crate::rig::turn(&held) == crate::rig::Turn::NONE);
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
