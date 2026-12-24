//! Prop painting shared by the scenes: flat colors on the 2 px grid.
//!
//! Points are `f64` canvas coordinates of the forward-facing picture; the brush
//! rounds and mirrors. Colors are 0xRRGGBB.
use super::cast::{chance, palm};
use super::Stage;
use crate::rig::draw::{arm, arm_over, eye, eyes, limbs, px, Body, Brush, GROUND};
use crate::rig::keys::{part, Ease};
use crate::Vec2;
use std::f64::consts::PI;

/// Letters of a bitmap and their colors; other letters are holes.
pub(in crate::rig) type Colors<'a> = &'a [(u8, u32)];

/// A bitmap of 2 px cells that can turn, stretch and stay readable.
#[derive(Clone, Copy)]
pub(super) struct Art<'a> {
    rows: &'a [&'a str],
    colors: Colors<'a>,
    /// The cell that lies on the given point.
    pivot: (f64, f64),
    turn: f64,
    size: (f64, f64),
    flip: bool,
    sign: bool,
    ride: Option<&'a Body>,
    slant: f64,
    /// Where the slant is zero, from the pivot.
    axis: i32,
}

impl<'a> Art<'a> {
    /// Placed by its middle.
    pub fn new(rows: &'a [&'a str], colors: Colors<'a>) -> Self {
        Self {
            rows,
            colors,
            pivot: (rows[0].len() as f64 / 2.0, rows.len() as f64 / 2.0),
            turn: 0.0,
            size: (1.0, 1.0),
            flip: false,
            sign: false,
            ride: None,
            slant: 0.0,
            axis: 0,
        }
    }
    /// Placed by another column.
    pub fn col(mut self, x: f64) -> Self {
        self.pivot.0 = x;
        self
    }
    /// Placed by another row: `rows.len()` stands it on the point.
    pub fn row(mut self, y: f64) -> Self {
        self.pivot.1 = y;
        self
    }
    /// Turned around the pivot, radians counter-clockwise.
    pub fn turn(mut self, angle: f64) -> Self {
        self.turn = angle;
        self
    }
    pub fn size(mut self, x: f64, y: f64) -> Self {
        self.size = (x, y);
        self
    }
    pub fn flip(mut self, flip: bool) -> Self {
        self.flip = flip;
        self
    }
    /// Reads the same whichever way the pet faces.
    pub fn sign(mut self) -> Self {
        self.sign = true;
        self
    }
    /// Tilted together with the body it lies on.
    pub fn on(mut self, body: &'a Body) -> Self {
        self.ride = Some(body);
        self
    }

    /// Columns slide down towards the front.
    pub fn slant(mut self, slope: f64) -> Self {
        self.slant = slope;
        self
    }

    fn color(&self, column: usize, row: usize) -> Option<u32> {
        let row = self.rows[row].as_bytes();
        let key = row.get(column)?;
        let found = self.colors.iter().find(|(k, _)| k == key);
        found.map(|&(_, color)| color)
    }
}

/// A cloud that swells and then eats itself away.
#[derive(Clone, Copy)]
pub(super) struct Puff {
    pub r: f64,
    pub n: usize,
    /// How far it goes up.
    pub rise: f64,
    pub colors: [u32; 3],
    pub seed: usize,
}

impl Puff {
    pub const SMOKE: Self = Self {
        r: 16.0,
        n: 7,
        rise: 10.0,
        colors: [0xB4BAC6, 0x969DAC, 0xCDD2DB],
        seed: 0,
    };
}

const STAR: [&str; 7] = [
    "...X...", "...X...", ".XXXXX.", "XXXLXXX", ".XXXXX.", "...X...", "...X...",
];
pub(super) const QUESTION: [&str; 7] = [
    ".XXX.", "XX.XX", "...XX", "..XX.", "..XX.", ".....", "..XX.",
];
pub(super) const TINY_HEART: [&str; 4] = [".X.X.", "XXXXX", ".XXX.", "..X.."];
pub(super) const ALARM: u32 = 0xE5405E;

/// The nearest even number: a place on the prop grid.
pub(super) fn grid(v: f64) -> f64 {
    f64::from(px(v / 2.0) * 2)
}

/// A turn so small that steps of 2 px would tear the picture.
fn slight(turn: f64) -> bool {
    turn != 0.0 && turn.abs() < 0.16
}

/// Runs of one life: 0 to 1 while `t` is inside, otherwise nothing.
pub(super) fn life(t: f64, from: f64, length: f64) -> Option<f64> {
    let u = (t - from) / length;
    (u > 0.0 && u < 1.0).then_some(u)
}

/// A thing that pops up at `from` and is gone at `to`: its size.
pub(super) fn pop(t: f64, from: f64, to: f64) -> f64 {
    if !(from..to).contains(&t) {
        return 0.0;
    }
    Ease::Over.at(part(t, from, from + 0.14)) * (1.0 - Ease::In.at(part(t, to - 0.14, to)))
}

impl Brush<'_> {
    /// An opaque rectangle.
    pub(super) fn bar(&mut self, x: f64, y: f64, w: i32, h: i32, rgb: u32) {
        self.rect(px(x), px(y), w, h, 0xFF00_0000 | rgb);
    }

    pub(super) fn art(&mut self, x: f64, y: f64, art: &Art<'_>) {
        let (w, h) = (art.rows[0].len(), art.rows.len());
        let (ax, ay) = art.pivot;
        let (sx, sy) = art.size;
        if sx.abs().min(sy.abs()) < 0.04 {
            return;
        }
        let (x, y) = (px(x), px(y));
        #[cfg(test)]
        if art.sign {
            super::tests::note_sign(x, y, art.colors);
        }
        // Undo the mirror of the rectangles inside the bitmap.
        let flip = art.flip != (art.sign && self.flip);
        let drop = |at: i32| {
            let ride = art.ride.map_or(0, |body| body.slope(at));
            ride + px(f64::from(at - x - art.axis) * art.slant)
        };
        if art.turn == 0.0 && art.size == (1.0, 1.0) {
            for j in 0..h {
                for i in 0..w {
                    let from = if flip { w - 1 - i } else { i };
                    if let Some(rgb) = art.color(from, j) {
                        let x = x + px((i as f64 - ax) * 2.0);
                        let y = y + px((j as f64 - ay) * 2.0) + drop(x);
                        self.rect(x, y, 2, 2, 0xFF00_0000 | rgb);
                    }
                }
            }
            return;
        }
        let (cos, sin) = (art.turn.cos(), art.turn.sin());
        let far = |size: f64, at: f64, all: usize| at.max(all as f64 - at) * size.abs();
        // A slight tilt has steps, and a letter that grows has strokes, finer
        // than the prop grid.
        let fine = slight(art.turn) || (art.sign && art.turn == 0.0);
        let cell = if fine { 1 } else { 2 };
        let reach = far(sx, ax, w).hypot(far(sy, ay, h)) as i32 + 2;
        let reach = reach * 2 / cell;
        for j in -reach..reach {
            for i in -reach..reach {
                let scale = f64::from(cell) / 2.0;
                let (u, v) = (scale * (f64::from(i) + 0.5), scale * (f64::from(j) + 0.5));
                let column = (u * cos - v * sin) / sx + ax;
                let row = (u * sin + v * cos) / sy + ay;
                if row < 0.0 || column < 0.0 || row >= h as f64 || column >= w as f64 {
                    continue;
                }
                let column = if flip {
                    w - 1 - column as usize
                } else {
                    column as usize
                };
                if let Some(rgb) = art.color(column, row as usize) {
                    let x = x + cell * i;
                    let y = y + cell * j + drop(x);
                    self.rect(x, y, cell, cell, 0xFF00_0000 | rgb);
                }
            }
        }
    }

    /// A shape told point by point: `cell` gets the way to the right and up
    /// from (x, y) and says the color. It reaches `r` px at most, is turned
    /// counter-clockwise and cut by the floor.
    pub(super) fn shape(
        &mut self,
        x: f64,
        y: f64,
        r: f64,
        turn: f64,
        cell: impl Fn(f64, f64) -> Option<u32>,
    ) {
        let size = if slight(turn) { 1 } else { 2 };
        self.cells(size, (x, y), r, turn, cell);
    }

    /// The same on single pixels: the pet itself is not made of 2 px cells.
    pub(super) fn figure(
        &mut self,
        x: f64,
        y: f64,
        r: f64,
        turn: f64,
        cell: impl Fn(f64, f64) -> Option<u32>,
    ) {
        self.cells(1, (x, y), r, turn, cell);
    }

    fn cells(
        &mut self,
        size: i32,
        (x, y): (f64, f64),
        r: f64,
        turn: f64,
        cell: impl Fn(f64, f64) -> Option<u32>,
    ) {
        let (x, y) = (px(x), px(y));
        let (cos, sin) = (turn.cos(), turn.sin());
        let n = (r / f64::from(size)) as i32 + 1;
        let middle = |i: i32| f64::from(size) * (f64::from(i) + 0.5);
        for j in -n..n {
            for i in -n..n {
                let (u, v) = (middle(i), middle(j));
                let bottom = y - size * j;
                if bottom > GROUND {
                    continue;
                }
                if let Some(rgb) = cell(u * cos + v * sin, v * cos - u * sin) {
                    self.rect(x + size * i, bottom - size, size, size, 0xFF00_0000 | rgb);
                }
            }
        }
    }

    pub(super) fn disc(&mut self, x: f64, y: f64, r: f64, rgb: u32) {
        let (x, y) = (px(x), px(y));
        let n = (r / 2.0) as i32 + 1;
        for j in -n..n {
            let v = f64::from(2 * j + 1);
            if v.abs() <= r {
                let k = (((r * r - v * v).sqrt() + 1.0) / 2.0) as i32;
                self.rect(x - 2 * k, y + 2 * j, 4 * k, 2, 0xFF00_0000 | rgb);
            }
        }
    }

    pub(super) fn line(&mut self, from: Vec2, to: Vec2, w: i32, rgb: u32) {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let n = (dx.abs().max(dy.abs()) / 2.0).floor().max(1.0);
        let half = f64::from(w) / 2.0;
        for i in 0..=n as i32 {
            let u = f64::from(i) / n;
            self.bar(
                grid(from.x + dx * u - half),
                grid(from.y + dy * u - half),
                w,
                w,
                rgb,
            );
        }
    }

    /// `u` is the life of the cloud, 0 to 1; nothing outside of it.
    pub(super) fn puff(&mut self, x: f64, y: f64, u: f64, puff: &Puff) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let grown = Ease::Out3.at((u / 0.35).min(1.0));
        let left = 1.0 - Ease::In.at(part(u, 0.3, 1.0));
        for k in 0..puff.n {
            let angle = k as f64 * 2.4 + puff.seed as f64;
            let far = puff.r * (0.35 + 0.75 * chance(k, puff.seed)) * grown * (1.0 + 0.35 * u);
            let r = puff.r * (0.42 + 0.3 * chance(k, puff.seed + 2)) * grown * left;
            let up = puff.rise * u * (0.5 + chance(k, puff.seed + 1));
            // Clouds lie on the floor, not under it.
            let y = (y + far * angle.sin() * 0.8 - up).min(f64::from(GROUND) - r - 2.0);
            self.disc(x + far * angle.cos(), y, r, puff.colors[k % 3]);
        }
    }

    /// An explosion with `rays` points, three colors from the outside in,
    /// cut by the floor.
    pub(super) fn burst(&mut self, x: f64, y: f64, r: f64, rays: f64, colors: [u32; 3]) {
        for (rgb, size) in colors.into_iter().zip([1.0, 0.7, 0.4]) {
            let n = (r * size / 2.0) as i32 + 1;
            for j in -n..n {
                for i in -n..n {
                    let (u, v) = (f64::from(2 * i + 1), f64::from(2 * j + 1));
                    let edge = 0.62 + 0.38 * (v.atan2(u) * rays / 2.0).cos().abs().powi(3);
                    let (x, y) = (px(x) + 2 * i, px(y) + 2 * j);
                    if u.hypot(v) < r * size * edge && y + 2 <= GROUND {
                        self.rect(x, y, 2, 2, 0xFF00_0000 | rgb);
                    }
                }
            }
        }
    }

    /// `n` rays that leave a shining thing, over its upper half.
    pub(super) fn rays(&mut self, at: Vec2, u: f64, near: f64, n: usize) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        for k in 0..n {
            let angle = PI * (k as f64 / (n - 1) as f64 * 1.2 - 0.1);
            let from = near + 12.0 * Ease::Out3.at(u);
            let long = 10.0 * (1.0 - u) * (u * 5.0).min(1.0) + 2.0;
            let on = |r: f64| Vec2::new(at.x + r * angle.cos(), at.y - r * angle.sin());
            let w = if u < 0.6 { 4 } else { 2 };
            self.line(on(from), on(from + long), w, 0xF6B23C);
        }
    }

    /// Dust thrown to both sides of a landing on `floor`, `width` far.
    pub(super) fn kick(&mut self, x: f64, floor: f64, u: f64, width: f64, n: usize) {
        self.scatter(x, floor, u, width, n, [0xB9AE9E, 0x9C9184]);
    }

    /// The same with earth: something came out of the ground or went back.
    pub(super) fn soil(&mut self, x: f64, floor: f64, u: f64, width: f64, n: usize) {
        self.scatter(x, floor, u, width, n, [0x8A5C3C, 0x6F4A30]);
    }

    fn scatter(&mut self, x: f64, floor: f64, u: f64, width: f64, n: usize, colors: [u32; 2]) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let grown = Ease::Out3.at(u);
        for k in 0..n {
            let side = if k % 2 == 1 { -1.0 } else { 1.0 };
            let q = 0.4 + 0.6 * chance(k, width as usize);
            let r = 5.5 * (1.0 - u) * (0.6 + 0.6 * q);
            self.disc(
                x + side * (6.0 + width * q * grown),
                floor - (r + 2.0).max(2.0 + 7.0 * grown * chance(k, 3)),
                r,
                colors[k % 2],
            );
        }
    }

    /// A spark: 3 is a star, 2 a cross, 1 a dot.
    pub(super) fn star(&mut self, x: f64, y: f64, size: usize, rgb: u32) {
        match size {
            3 => self.art(x, y, &Art::new(&STAR, &[(b'X', rgb), (b'L', 0xFFF3C4)])),
            2 => {
                self.bar(x - 3.0, y - 1.0, 6, 2, rgb);
                self.bar(x - 1.0, y - 3.0, 2, 6, rgb);
            }
            _ => self.bar(x - 1.0, y - 1.0, 2, 2, rgb),
        }
    }

    /// An exclamation mark that pops up to `size`; symmetric, so it reads the
    /// same both ways.
    pub(super) fn bang(&mut self, x: f64, y: f64, size: f64, rgb: u32) {
        if size > 0.1 {
            let h = px(7.0 * size) * 2;
            self.bar(x - 2.0, y - f64::from(h) - 6.0, 4, h, rgb);
            self.bar(x - 2.0, y - 4.0, 4, 4, rgb);
        }
    }

    /// A drop of sweat or a tear.
    pub(super) fn drop(&mut self, x: f64, y: f64) {
        self.bar(x, y, 4, 4, 0x6DB9E4);
        self.bar(x + 1.0, y - 2.0, 2, 2, 0x6DB9E4);
    }
}

impl Stage<'_, '_> {
    pub(super) fn palm(&self, side: usize) -> Vec2 {
        palm(self.body, self.pose, side)
    }

    /// Paint an arm once more, over a prop in its hand.
    pub(super) fn arm(&mut self, side: usize) {
        let limbs = limbs(self.pose, self.palette);
        if px(self.pose.over[side]) > 0 {
            arm_over(self.brush, self.body, self.pose, side, &limbs);
        } else {
            arm(self.brush, self.body, self.pose, side, limbs.body);
        }
    }

    /// Paint the eyes once more, over whatever covers the body.
    pub(super) fn face(&mut self) {
        eyes(self.brush, self.body, self.pose, false, self.palette);
    }

    /// Top left corner of an eye.
    pub(super) fn eye(&self, side: usize) -> Vec2 {
        let (x, y) = eye(self.body, self.pose, side);
        Vec2::new(f64::from(x), f64::from(y))
    }

    /// Middle of the top of the head.
    pub(super) fn head(&self) -> Vec2 {
        Vec2::new(f64::from(self.body.center), f64::from(self.body.top))
    }

    /// A hat `raised` over its place. The brim follows the tilt of the head,
    /// `lag` pushes the crown back against the movement, `slant` hangs it askew.
    pub(super) fn hat(
        &mut self,
        rows: &[&str],
        colors: Colors<'_>,
        raised: f64,
        lag: f64,
        slant: f64,
    ) {
        self.worn(rows, colors, Vec2::new(0.0, raised), lag, slant);
    }

    /// The same, moved aside and up.
    pub(in crate::rig) fn worn(
        &mut self,
        rows: &[&str],
        colors: Colors<'_>,
        by: Vec2,
        lag: f64,
        slant: f64,
    ) {
        let head = self.head();
        for (j, row) in rows.iter().enumerate() {
            let up = (rows.len() - j) as f64;
            // Whole cells aside, and steps in the same columns for every row:
            // otherwise the background shows between them.
            let back = grid(lag * up * 2.0);
            let art = Art {
                axis: px(back),
                ..Art::new(std::slice::from_ref(row), colors).row(0.0)
            };
            self.brush.art(
                head.x + by.x - back,
                head.y + 4.0 - by.y - 2.0 * up,
                &art.on(self.body).slant(slant),
            );
        }
    }
}

/// Points evenly on a fan over a point, from the right to the left.
pub(super) fn fan(k: usize, n: usize) -> f64 {
    PI * (k as f64 + 0.5) / n as f64
}
