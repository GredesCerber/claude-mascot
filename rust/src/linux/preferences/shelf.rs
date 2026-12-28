//! The scenes on the page of activities: cards with a picture, and the one
//! under the mouse moves.
use super::*;
use crate::engine::{Pet, Skin, State as Doing};
use crate::render::{Canvas, Renderer};
use crate::Vec2;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The part of a frame around the pet, as in the gallery on Windows.
const PART: [f64; 4] = [25.0, 40.0, 230.0, 182.0];
const CARD: (f64, f64) = (158.0, 154.0);
const NAME: f64 = 30.0;
const GAP: f64 = 10.0;
/// Pictures a second of the card that moves.
const PACE: Duration = Duration::from_millis(33);

#[derive(Clone, Copy)]
struct Grid {
    columns: i32,
    card: (i32, i32),
    gap: i32,
}
impl Grid {
    fn new(width: i32, scale: f64) -> Self {
        let px = |v: f64| (v * scale).round() as i32;
        let gap = px(GAP);
        let columns = ((width + gap) / (px(CARD.0) + gap)).max(1);
        Self {
            columns,
            card: (((width - gap * (columns - 1)) / columns).max(1), px(CARD.1)),
            gap,
        }
    }
    fn place(self, n: usize) -> [i32; 4] {
        let (column, row) = (n as i32 % self.columns, n as i32 / self.columns);
        let (w, h) = self.card;
        [column * (w + self.gap), row * (h + self.gap), w, h]
    }
}

/// As high as so many cards; one row stays for "nothing found".
pub(super) fn gallery_height(width: i32, scale: f64, count: usize) -> i32 {
    let grid = Grid::new(width, scale);
    let rows = (count as i32 + grid.columns - 1) / grid.columns;
    rows.max(1) * (grid.card.1 + grid.gap) - grid.gap
}

type Still = (usize, Vec<u32>);

#[derive(Default)]
pub(super) struct Shelf {
    pub items: Vec<usize>,
    pub width: i32,
    /// The card under the mouse or the keys, by its place in `items`.
    pub chosen: Option<usize>,
    /// The chosen card was outside the window at the last paint.
    pub offscreen: bool,
    since: Option<Instant>,
    shown: Option<Instant>,
    renderer: Option<Renderer>,
    /// By scene, for one size and color.
    stills: HashMap<usize, Still>,
    look: (u32, i32),
}

impl Shelf {
    pub fn choose(&mut self, card: Option<usize>) -> bool {
        let card = card.filter(|&n| n < self.items.len());
        let other = self.chosen != card;
        if other {
            self.chosen = card;
            self.offscreen = false;
            self.since = card.map(|_| Instant::now());
        }
        other
    }

    pub fn hit(&self, scale: f64, (x, y): (i32, i32)) -> Option<usize> {
        let grid = Grid::new(self.width, scale);
        (0..self.items.len()).find(|&n| {
            let [left, top, w, h] = grid.place(n);
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        })
    }

    /// From this card with an arrow key.
    pub fn step(&self, scale: f64, by: (i32, i32)) -> usize {
        let grid = Grid::new(self.width, scale);
        let last = self.items.len() as i32 - 1;
        let now = self.chosen.map_or(0, |n| n as i32);
        let next = now + by.0 + by.1 * grid.columns;
        if (0..=last).contains(&next) {
            next as usize
        } else {
            now.clamp(0, last.max(0)) as usize
        }
    }

    pub fn place(&self, scale: f64, n: usize) -> [i32; 4] {
        Grid::new(self.width, scale).place(n)
    }

    /// Whether the card that moves wants its next picture.
    pub fn moves(&self) -> bool {
        self.chosen.is_some() && !self.offscreen && self.shown.is_none_or(|at| at.elapsed() >= PACE)
    }

    /// All cards between two heights of the page. `left` and `top` is where the
    /// gallery begins on the canvas.
    pub fn paint(
        &mut self,
        canvas: &mut Canvas,
        fonts: &Fonts,
        color: u32,
        (left, top): (i32, i32),
    ) {
        let c = Colors::OWN;
        let grid = Grid::new(self.width, fonts.scale);
        if self.look != (color, grid.card.0) {
            self.look = (color, grid.card.0);
            self.stills.clear();
        }
        if self.items.is_empty() {
            let nothing = crate::language::text(
                "Nothing found. Try another word.",
                "Ничего не нашлось. Попробуй другое слово.",
            );
            let place = [left, top, self.width, grid.card.1];
            fonts.say(canvas, fonts.text, nothing, place, Align::Center, c.quiet);
            return;
        }
        self.shown = Some(Instant::now());
        for n in 0..self.items.len() {
            let [x, y, w, h] = grid.place(n);
            let (x, y) = (left + x, top + y);
            if y + h <= 0 || y >= canvas.height as i32 {
                continue;
            }
            let (id, lit) = (self.items[n], self.chosen == Some(n));
            fill(canvas, [x, y, w, h], if lit { c.raised } else { c.plate });
            let name = fonts.px(NAME as i32);
            let factor = (f64::from(w) / PART[2]).min(f64::from(h - name) / PART[3]);
            let clock = self
                .since
                .filter(|_| lit)
                .map(|at| at.elapsed().as_secs_f64());
            let (wide, picture) = match clock {
                Some(clock) => self.picture(id, Some(clock), color, factor),
                None => {
                    if !self.stills.contains_key(&id) {
                        let still = self.picture(id, None, color, factor);
                        self.stills.insert(id, still);
                    }
                    self.stills[&id].clone()
                }
            };
            let tall = picture.len() / wide.max(1);
            let (px, py) = (x + (w - wide as i32) / 2, y + (h - name - tall as i32) / 2);
            for (row, line) in (0..).zip(picture.chunks_exact(wide.max(1))) {
                for (column, &pixel) in (0..).zip(line) {
                    if pixel >> 24 != 0 {
                        canvas.pixel(px + column, py + row, plain(pixel));
                    }
                }
            }
            let place = [x + fonts.px(6), y + h - name, w - fonts.px(12), name];
            let title = CATALOG[id].title();
            fonts.say(canvas, fonts.small, title, place, Align::Center, c.text);
            if lit {
                self.offscreen = false;
                outline(canvas, [x, y, w, h], fonts.px(2).max(1), c.accent);
            }
        }
    }

    fn picture(&mut self, id: usize, clock: Option<f64>, color: u32, factor: f64) -> Still {
        if self.renderer.is_none() {
            self.renderer = Renderer::new().ok();
        }
        let Some(renderer) = &mut self.renderer else {
            return (0, Vec::new());
        };
        let scene = &CATALOG[id];
        let long = scene.duration;
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.body_color = color;
        pet.state = Doing::Activity;
        pet.activity = Some(scene.id);
        // A still shows the middle, where most happens.
        pet.state_time = clock.map_or(0.45 * long, |clock| clock % long);
        pet.time = pet.state_time;
        let frame = renderer.frame_scaled(&pet, false, factor);
        let [x, y, w, h] = PART.map(|v| (v * factor) as usize);
        let (right, bottom) = ((x + w).min(frame.width), (y + h).min(frame.height));
        let mut pixels = Vec::with_capacity(w * h);
        for row in y..bottom {
            pixels
                .extend_from_slice(&frame.pixels[row * frame.width + x..row * frame.width + right]);
        }
        (right - x, pixels)
    }
}

/// `Canvas::pixel` wants colors that are not multiplied by their opacity.
fn plain(pixel: u32) -> u32 {
    let alpha = pixel >> 24;
    if alpha == 255 {
        return pixel;
    }
    let part = |shift: u32| (((pixel >> shift & 255) * 255 / alpha).min(255)) << shift;
    alpha << 24 | part(16) | part(8) | part(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_is_found_where_it_is_painted() {
        for (width, scale) in [(400, 1.0), (700, 1.0), (1400, 2.0)] {
            let shelf = Shelf {
                items: (0..41).collect(),
                width,
                ..Shelf::default()
            };
            let height = gallery_height(width, scale, 41);
            for n in 0..41 {
                let [x, y, w, h] = shelf.place(scale, n);
                assert!(x + w <= width && y + h <= height, "{n} at {width}");
                assert_eq!(shelf.hit(scale, (x + w / 2, y + h / 2)), Some(n));
            }
            assert_eq!(shelf.hit(scale, (-5, 5)), None);
        }
    }
}
