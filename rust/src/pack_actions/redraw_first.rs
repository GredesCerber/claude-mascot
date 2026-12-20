//! Redrawn story beats for catalog IDs 0–4. All prop/hand offsets are authored
//! on the native grid. The animation clock, body renderer and durations are unchanged.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

type Key = (usize, [i8; 8]);

// tick, body x/y, left and right palms, then eyes.
const LAPTOP: &[Key] = &[
    (0, [0, 0, -8, -8, 6, -8, 0, 0]),
    (2, [0, 1, -8, -7, 7, -7, 1, 1]),
    (4, [1, 1, -7, -7, 9, -5, 2, 1]),
    (6, [1, 0, -4, -6, 9, -7, 2, 0]),
    (8, [1, 0, -1, -5, 9, -10, 2, 0]),
    (10, [1, 0, 3, -5, 9, -6, 2, 1]),
    (12, [1, 1, 7, -5, 9, -5, 2, 1]),
    (13, [2, 1, 7, -4, 8, -5, 2, 1]),
    (15, [1, 0, 7, -5, 10, -4, 2, 1]),
    (17, [0, 0, 4, -7, 8, -7, 2, 0]),
    (18, [0, 0, 1, -8, 8, -7, 2, 0]),
    (19, [-1, 0, -1, -9, 7, -8, 2, 0]),
    (20, [-1, 0, 1, -7, 7, -8, 2, 0]),
    (21, [0, 1, 3, -6, 9, -7, 2, 1]),
    (23, [1, 1, 6, -4, 9, -5, 2, 1]),
    (24, [1, 1, 7, -4, 9, -5, 2, 1]),
    (25, [1, 0, 7, -5, 10, -4, 2, 1]),
    (27, [1, 0, 7, -5, 9, -5, 2, 1]),
    (29, [1, 0, 5, -5, 9, -5, 2, 1]),
    (30, [0, 0, 3, -6, 9, -7, 1, 0]),
    (32, [0, 0, 0, -6, 10, -11, 2, 0]),
    (34, [1, 1, -3, -7, 9, -9, 2, 1]),
    (36, [1, 1, -5, -7, 9, -6, 2, 1]),
    (38, [0, 1, -7, -7, 8, -5, 1, 1]),
    (40, [0, 0, -8, -8, 7, -7, 1, 0]),
    (42, [0, 0, -8, -8, 6, -8, 0, 0]),
];
const COFFEE: &[Key] = &[
    (0, [0, 0, -8, -8, 6, -8, 0, 0]),
    (3, [0, 1, -8, -7, 7, -6, 1, 1]),
    (5, [1, 1, -8, -7, 8, -5, 2, 1]),
    (7, [1, 1, -7, -6, 8, -5, 2, 1]),
    (9, [1, 0, -5, -6, 8, -6, 2, 1]),
    (11, [0, 0, -3, -6, 6, -7, 2, 0]),
    (13, [0, 0, -1, -6, 4, -8, 1, 0]),
    (15, [-1, 0, 0, -6, 2, -7, 1, 0]),
    (17, [-1, 0, 1, -6, 1, -7, 1, 0]),
    (19, [0, 1, 1, -5, 0, -7, 0, 1]),
    (21, [0, 0, 0, -6, 1, -7, 1, 0]),
    (23, [0, 0, -2, -6, 3, -8, 1, 0]),
    (25, [0, 0, -4, -6, 5, -7, 2, 0]),
    (27, [1, 0, -6, -6, 6, -6, 2, 0]),
    (29, [1, 1, -7, -7, 7, -6, 2, 1]),
    (31, [1, 1, -8, -7, 8, -5, 2, 1]),
    (33, [1, 1, -8, -7, 8, -5, 2, 1]),
    (35, [0, 0, -8, -8, 8, -6, 1, 1]),
    (37, [0, 0, -8, -8, 7, -7, 1, 0]),
    (39, [0, 0, -8, -8, 6, -8, 0, 0]),
];
const STORM: &[Key] = &[
    (0, [0, 0, -8, -8, 6, -8, 0, 0]),
    (3, [0, 1, -7, -7, 6, -7, 0, 1]),
    (5, [0, 2, -5, -7, 4, -7, 0, 1]),
    (7, [0, 2, -4, -9, 3, -9, 0, 1]),
    (9, [0, 1, -4, -11, 4, -11, 0, 0]),
    (11, [0, 0, -5, -13, 5, -13, 0, -1]),
    (13, [0, -1, -6, -15, 6, -15, 0, -1]),
    (15, [0, -1, -7, -17, 7, -17, 0, -2]),
    (17, [0, -2, -9, -19, 8, -18, 0, -2]),
    (18, [0, 1, -10, -15, 9, -16, 0, -2]),
    (20, [1, 2, -11, -13, 9, -13, 0, -1]),
    (22, [0, 1, -9, -12, 8, -12, 0, -1]),
    (25, [0, 0, -8, -11, 7, -11, 0, -1]),
    (28, [0, 0, -8, -10, 7, -10, 0, 0]),
    (31, [0, 0, -8, -9, 7, -9, 0, 0]),
    (34, [0, 0, -8, -8, 6, -8, 0, 0]),
];
const RESPONSE: &[Key] = &[
    (0, [0, 0, -8, -8, 6, -8, 0, 0]),
    (2, [-1, 1, -9, -7, 6, -8, -1, 1]),
    (4, [-1, 0, -10, -9, 6, -8, -2, 0]),
    (6, [-1, 0, -10, -12, 6, -8, -2, -1]),
    (8, [-1, 0, -9, -14, 6, -8, -2, -1]),
    (10, [0, 0, -9, -15, 7, -9, -1, -2]),
    (12, [0, 0, -9, -15, 8, -11, 0, -2]),
    (14, [1, 0, -8, -13, 9, -13, 1, -2]),
    (16, [1, 0, -8, -11, 9, -15, 2, -1]),
    (18, [1, 0, -8, -9, 9, -16, 2, -1]),
    (20, [0, -1, -8, -8, 10, -15, 2, -1]),
    (22, [0, 0, -8, -8, 10, -14, 2, -1]),
    (25, [0, 0, -8, -8, 10, -14, 2, -1]),
    (28, [0, 0, -8, -8, 9, -12, 2, 0]),
    (30, [0, 0, -8, -8, 8, -10, 1, 0]),
    (32, [0, 0, -8, -8, 7, -9, 1, 0]),
    (34, [0, 0, -8, -8, 6, -8, 0, 0]),
];
const PARTY: &[Key] = &[
    (0, [0, 0, -8, -8, 6, -8, 0, 0]),
    (3, [0, 1, -7, -7, 6, -7, 0, 1]),
    (5, [0, 2, -6, -6, 5, -6, 0, 1]),
    (7, [0, 2, -5, -6, 5, -7, 0, 1]),
    (9, [0, 1, -5, -7, 4, -7, 0, 1]),
    (11, [0, 1, -6, -7, 4, -7, 0, 0]),
    (12, [0, 0, -6, -8, 6, -10, 0, -1]),
    (13, [0, 0, -6, -8, 8, -13, 0, -1]),
    (15, [0, 0, -6, -9, 9, -14, 0, -2]),
    (17, [0, 0, -6, -10, 9, -14, 0, -2]),
    (19, [0, -1, -8, -12, 7, -13, 0, -2]),
    (21, [0, -1, -9, -15, 8, -16, 0, -1]),
    (23, [1, 0, -7, -15, 8, -15, 0, -1]),
    (25, [0, 0, -7, -14, 7, -14, 0, -1]),
    (27, [-1, 0, -7, -11, 8, -13, 0, 0]),
    (32, [0, 0, -8, -9, 7, -11, 0, 0]),
    (37, [0, 1, -8, -8, 7, -9, 0, 1]),
    (40, [0, 2, -8, -7, 7, -8, 0, 1]),
    (43, [0, 1, -8, -8, 6, -8, 0, 1]),
    (46, [0, 0, -8, -8, 6, -8, 0, 0]),
];

pub(super) const fn owns(id: usize) -> bool {
    id < 5
}

fn tick(t: f64) -> usize {
    (t.max(0.) * 12. + 1e-8).floor() as usize
}

pub(super) fn active(id: usize, t: f64) -> bool {
    let track = [LAPTOP, COFFEE, STORM][id];
    (track[1].0..track[track.len() - 1].0).contains(&tick(t))
}

pub(super) fn frame(id: usize, t: f64, d: f64) -> Frame {
    let mut out = Frame::neutral();
    if t <= 0. || t >= d {
        return out;
    }
    let track = [LAPTOP, COFFEE, STORM, RESPONSE, PARTY][id];
    let now = tick(t);
    let [x, y, lx, ly, rx, ry, gx, gy] = track
        .iter()
        .rev()
        .find(|k| now >= k.0)
        .unwrap_or(&track[0])
        .1;
    out.body.body_x = f64::from(x);
    out.body.bob = f64::from(y);
    out.body.hands = [
        Vec2::new(f64::from(lx), f64::from(ly)),
        Vec2::new(f64::from(rx), f64::from(ry)),
    ];
    out.gaze = Vec2::new(f64::from(gx), f64::from(gy));
    out
}

struct Pen<'a> {
    c: &'a mut Canvas,
    facing: f64,
    a: u32,
}

impl Pen<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if self.a > 0 && w > 0 && h > 0 {
            cell(
                self.c,
                self.facing,
                x as f64,
                y as f64,
                w as f64,
                h as f64,
                color,
                self.a,
            );
        }
    }
    fn dot(&mut self, x: i32, y: i32, color: u32) {
        self.r(x, y, 1, 1, color);
    }
    fn plus(&mut self, x: i32, y: i32, color: u32) {
        self.r(x - 1, y, 3, 1, color);
        self.dot(x, y - 1, color);
        self.dot(x, y + 1, color);
    }
    fn letters(&mut self, left: i32, y: i32) {
        // Keep readable lettering when the prop is on the opposite side.
        let (mirror, x) = if self.facing < 0. {
            (true, -left - 11)
        } else {
            (false, left)
        };
        let old = self.facing;
        if mirror {
            self.facing = 1.;
        }
        for (j, bits) in [[2, 5, 7, 5, 5], [6, 5, 6, 4, 4], [7, 2, 2, 2, 7]]
            .into_iter()
            .enumerate()
        {
            for (row, mask) in bits.into_iter().enumerate() {
                for col in 0..3 {
                    if mask & (4 >> col) != 0 {
                        self.dot(x + j as i32 * 4 + col, y + row as i32, 0x684CA8);
                    }
                }
            }
        }
        self.facing = old;
    }
}

fn hand(f: &Frame, i: usize) -> (i32, i32) {
    let h = f.body.hands[i];
    ((h.x + f.body.body_x) as i32, (h.y + f.body.bob) as i32)
}

fn fade(tick: usize, start: usize, end: usize) -> u32 {
    if tick < start || tick >= end {
        return 0;
    }
    (tick + 1 - start).min(end - tick).min(4) as u32 * 255 / 4
}

fn laptop(p: &mut Pen<'_>, n: usize, front: bool) {
    if front {
        if [13, 14, 15, 16, 23, 24, 25, 26].contains(&n) {
            let x = if [13, 14, 23, 24].contains(&n) { 9 } else { 11 };
            p.r(x, -4, 1, 1, 0xF5B9D1);
        }
        return;
    }
    p.a = fade(n, 4, 42);
    let h = match n {
        0..=5 | 39.. => 1,
        6..=7 | 37..=38 => 3,
        8..=9 | 35..=36 => 6,
        10..=11 | 33..=34 => 8,
        _ => 9,
    };
    let y = -5 - h;
    p.r(7, -4, 16, 2, 0x4D426C);
    p.r(8, -4, 14, 1, 0xA487D6);
    p.r(10, y, 13, h, 0x7554AF);
    if h > 2 {
        p.r(11, y + 1, 11, h - 2, 0x343557);
        p.r(12, y + 2, 6, 1, 0xB3A5F9);
        if h > 5 {
            let color = if (17..22).contains(&n) {
                0xF390B2
            } else if (27..33).contains(&n) {
                0x91DBA9
            } else {
                0x969AF4
            };
            p.r(12, y + 4, if n % 4 < 2 { 7 } else { 4 }, 1, color);
            p.dot(19, y + 5, color);
        }
    }
    if (17..23).contains(&n) {
        let rise = ((n - 17) / 2) as i32;
        p.plus(21, y - 2 - rise, 0xF5BD59);
        if n >= 19 {
            p.dot(17, y - 1 - rise, 0xDB789A);
        }
    }
}

fn coffee(p: &mut Pen<'_>, f: &Frame, n: usize, front: bool) {
    if !front {
        p.a = fade(n, 4, 39);
        p.r(8, -2, 11, 1, 0x7E7863);
        p.r(9, -2, 9, 1, 0xE0B986);
        p.r(11, -1, 5, 1, 0x675D51);
        return;
    }
    p.a = fade(n, 4, 39);
    let (hx, hy) = hand(f, 1);
    let (x, y) = if (8..35).contains(&n) {
        (hx + 1, (hy - 1).min(-6))
    } else {
        (10, -6)
    };
    let tilted = (17..22).contains(&n);
    // Broad rim, tapered mug, handle located against the supporting knuckle.
    p.r(x, y + 1, 6, 3, 0x92B8A2);
    p.r(x + 1, y + 4, 4, 1, 0x506D63);
    p.r(x - 2, y + 1, 2, 1, 0x506D63);
    p.dot(x - 2, y + 2, 0x506D63);
    p.r(x - 2, y + 3, 2, 1, 0x506D63);
    p.r(x, y, 6, 1, 0xEDCB9A);
    p.r(x + 1, y, 4, 1, 0x875743);
    p.dot(x + 4, y + 2, 0xBBDEC1);
    if tilted {
        p.dot(x, y - 1, 0xEDCB9A);
        p.r(x + 4, y + 3, 2, 1, 0x729886);
    }
    if (5..16).contains(&n) || (25..35).contains(&n) {
        let drift = (n % 5) as i32;
        p.dot(x + 3, y - 2 - drift / 2, 0xC8D3C5);
        if drift >= 2 {
            p.dot(x + 4, y - 4 - drift / 3, 0x8FB1A8);
        }
    }
}

fn storm(p: &mut Pen<'_>, n: usize, front: bool) {
    if !front {
        return;
    }
    if (5..17).contains(&n) {
        p.a = fade(n, 5, 19);
        let y = -10 - ((n - 5) / 2) as i32;
        p.plus(0, y, 0x79D2B8);
        if n >= 9 {
            p.dot(-3, y + 1, 0xABE2AB);
            p.dot(2, y - 2, 0xABE2AB);
        }
        if n >= 13 {
            p.r(-1, y - 2, 3, 2, 0xD9EFA6);
            p.dot(1, y + 2, 0xF4D37D);
        }
    } else if (17..31).contains(&n) {
        p.a = fade(n, 14, 31);
        let height = if n < 21 { -26 } else { -25 };
        for (x, y, w) in [
            (1, 0, 3),
            (0, 2, 3),
            (-2, 4, 6),
            (1, 6, 3),
            (0, 8, 3),
            (-1, 10, 2),
        ] {
            p.r(
                x,
                height + y,
                w,
                2,
                if n < 21 { 0xF3D378 } else { 0x8FCDB9 },
            );
        }
        if (19..27).contains(&n) {
            let spread = ((n - 19) / 2) as i32;
            p.plus(-9 - spread, -19 + spread, 0xEBBD68);
            p.plus(8 + spread, -20 + spread, 0x91DCB6);
        }
    }
}

fn response(p: &mut Pen<'_>, f: &Frame, n: usize, front: bool) {
    if !front {
        if (10..17).contains(&n) {
            let q = (n - 10) as i32;
            p.a = 255;
            p.r(-10 + 3 * q, -21 - (3 - (q - 3).abs()), 2, 2, 0xE5CAEF);
            p.dot(-12 + 3 * q, -20 - (3 - (q - 3).abs()), 0x9D84C8);
        }
        return;
    }
    p.a = fade(n, 4, 19);
    if p.a > 0 {
        let (lx, ly) = hand(f, 0);
        let height = if !(6..17).contains(&n) { 3 } else { 7 };
        p.r(lx - 11, ly - height + 1, 12, height, 0xC1AADF);
        if height >= 7 {
            p.letters(lx - 11, ly - height + 2);
        }
    }
    p.a = fade(n, 14, 33);
    if p.a > 0 {
        let (rx, ry) = hand(f, 1);
        let size = match n {
            0..=15 | 31.. => 2,
            16..=17 | 29..=30 => 4,
            _ => 7,
        };
        let y = ry - size + 2;
        p.r(rx, y, size, size, 0x9EDCCA);
        p.r(rx, y, size, 1, 0x3EAB9C);
        if size == 7 && n >= 20 {
            p.dot(rx + 1, y + 3, 0x207C77);
            p.dot(rx + 2, y + 4, 0x207C77);
            if n >= 21 {
                p.dot(rx + 3, y + 3, 0x207C77);
                p.dot(rx + 4, y + 2, 0x207C77);
            }
            if n >= 22 {
                p.dot(rx + 5, y + 1, 0x207C77);
            }
        }
    }
}

fn party(p: &mut Pen<'_>, f: &Frame, n: usize, front: bool) {
    if !front {
        if (18..38).contains(&n) {
            p.a = fade(n, 17, 38);
            let age = ((n - 18) / 2) as i32;
            for (x, y, dx, color) in [
                (-4, -19, -1, 0xF2BD62),
                (5, -21, 1, 0x8CE0AB),
                (-7, -16, -1, 0xE999C3),
                (7, -16, 1, 0xF4D478),
            ] {
                let x = x + dx * age;
                let y = y + (age - 3).pow(2) / 4 - 2;
                if age < 4 {
                    p.plus(x, y, color);
                } else {
                    p.r(x, y, 1, 2, color);
                }
            }
        }
        return;
    }
    p.a = fade(n, 5, 23);
    if p.a > 0 {
        let cy = if n < 12 { -4 } else { -6 };
        p.r(-5, cy, 11, 4, 0xAE6391);
        p.r(-4, cy + 1, 9, 2, 0xD480A9);
        p.r(0, cy, 2, 4, 0xF1C079);
        // Lift below the eyes, then turn the lid edge-on beside the head.
        let (x, y) = hand(f, 1);
        match n {
            0..=10 => p.r(-5, cy - 1, 11, 1, 0xEDA8B8),
            11 => p.r(3, -6, 4, 1, 0xEDA8B8),
            12 => {
                p.r(1, -7, 5, 1, 0xEDA8B8);
                p.r(6, -9, 2, 3, 0xEDA8B8);
            }
            _ => p.r(x, y + 1, 2, 5, 0xEDA8B8),
        }
    }
    p.a = fade(n, 13, 47);
    if p.a > 0 {
        let y = match n {
            13..=14 => -10,
            15..=16 => -15,
            17..=18 => -20,
            19..=21 => -23,
            22..=23 => -19,
            24..=36 => -14,
            n if n < 41 => -13,
            _ => -14,
        };
        let (x, dy) = (
            f.body.body_x as i32,
            if n >= 24 { f.body.bob as i32 } else { 0 },
        );
        let y = y + dy;
        p.r(x - 6, y, 12, 2, 0xEABC5C);
        p.r(x - 6, y - 2, 2, 2, 0xF2D37B);
        p.r(x - 1, y - 3, 2, 3, 0xF2D37B);
        p.r(x + 4, y - 2, 2, 2, 0xF2D37B);
        p.dot(x, y, 0xDB78A2);
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64, front: bool) {
    if t <= 0. || t >= d {
        return;
    }
    let mut pen = Pen { c, facing, a: 255 };
    let n = tick(t);
    let f = frame(id, t, d);
    match id {
        0 => laptop(&mut pen, n, front),
        1 => coffee(&mut pen, &f, n, front),
        2 => storm(&mut pen, n, front),
        3 => response(&mut pen, &f, n, front),
        4 => party(&mut pen, &f, n, front),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        activities::CATALOG,
        render::{HEIGHT, WIDTH},
    };
    #[test]
    fn each_redraw_has_authored_beats_and_empty_prop_boundaries() {
        for spec in &CATALOG[..5] {
            let id = spec.id.index();
            let mut images = std::collections::BTreeSet::new();
            for n in 0..=(spec.duration * 12.).ceil() as usize {
                let t = n as f64 / 12.;
                let f = frame(id, t, spec.duration);
                let mut c = Canvas::new(WIDTH, HEIGHT);
                for front in [false, true] {
                    draw(&mut c, id, t, 1., spec.duration, front);
                }
                if t == 0. || t >= spec.duration {
                    assert!(c.pixels.iter().all(|&px| px == 0), "leaking prop for {id}");
                    assert_eq!(f.body.bob, 0.);
                }
                assert!(f
                    .body
                    .hands
                    .iter()
                    .all(|h| h.x.abs() <= 12. && (-20. ..=-4.).contains(&h.y)));
                assert!(c
                    .pixels
                    .as_chunks::<WIDTH>()
                    .0
                    .iter()
                    .enumerate()
                    .all(|(y, row)| {
                        !(y == 0 || y == HEIGHT - 1) || row.iter().all(|&px| px == 0)
                    }));
                images.insert(c.pixels);
            }
            assert!(images.len() >= 12, "few distinct object poses for {id}");
        }
    }
}
