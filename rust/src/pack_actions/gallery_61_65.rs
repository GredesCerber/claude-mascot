//! Redrawn Gallery #61–65; local sprite ink, no change to simulation or cadence.
use crate::{
    pack_actions::{cell, Frame},
    render::Canvas,
    Vec2,
};

const REST: [i8; 8] = [0, 0, -8, -8, 6, -8, 0, 0];

// Each row is an intentional x/bob/wrist/gaze key on the native 12 Hz grid.
fn track(id: usize, n: usize) -> [i8; 8] {
    let rows: &[(usize, [i8; 8])] = match id {
        // Pull a separate cartridge up and seat it, then run its own lights.
        60 => &[
            (0, REST),
            (3, [0, 1, -8, -7, 6, -7, -1, 1]),
            (6, [-1, 1, -8, -6, 7, -7, -2, 1]),
            (8, [-1, 1, -9, -5, 7, -7, -2, 1]),
            (10, [-1, 1, -9, -6, 7, -7, -2, 1]),
            (12, [-1, 0, -10, -6, 7, -7, -2, 0]),
            (14, [0, 0, -10, -8, 7, -7, -2, 0]),
            (16, [0, 0, -10, -10, 7, -8, -2, -1]),
            (18, [0, 0, -9, -12, 7, -8, -2, -1]),
            (20, [0, 0, -8, -13, 7, -8, -2, -1]),
            (22, [0, 0, -8, -12, 7, -8, -2, -1]),
            (24, [0, 0, -8, -11, 7, -8, -2, -1]),
            (26, [0, 0, -7, -10, 7, -8, -2, -1]),
            (28, [0, 0, -8, -10, 7, -8, -2, -1]),
            (30, [-1, 0, -9, -10, 7, -7, -2, -1]),
            (32, [0, 0, -8, -10, 7, -7, -2, 0]),
            (35, [0, 1, -8, -9, 7, -7, -2, 0]),
            (38, [0, 1, -8, -8, 7, -7, -1, 0]),
            (43, REST),
        ],
        // Pat pillow, lower, take two uneven breaths and stretch on waking.
        61 => &[
            (0, REST),
            (2, [0, 0, -8, -7, 6, -7, -1, 1]),
            (4, [-1, 1, -9, -7, 5, -7, -2, 1]),
            (6, [-1, 2, -9, -6, 5, -7, -2, 1]),
            (8, [-1, 2, -8, -7, 4, -8, -2, 1]),
            (10, [-1, 3, -7, -8, 3, -9, 0, 1]),
            (12, [-1, 3, -6, -8, 2, -9, 0, 1]),
            (14, [-1, 4, -6, -8, 2, -9, 0, 1]),
            (18, [-1, 3, -6, -8, 2, -9, 0, 1]),
            (23, [-1, 4, -6, -8, 2, -9, 0, 1]),
            (28, [-1, 3, -6, -8, 2, -9, 0, 1]),
            (32, [-1, 4, -6, -8, 2, -9, 0, 1]),
            (36, [-1, 3, -7, -8, 3, -9, 0, 1]),
            (38, [-1, 2, -8, -8, 4, -8, 0, 1]),
            (40, [0, 1, -9, -8, 5, -8, 0, 0]),
            (42, [0, 0, -10, -9, 7, -9, 0, 0]),
            (44, [0, 0, -10, -10, 8, -10, 0, 0]),
            (46, [0, 0, -9, -9, 7, -9, 0, 0]),
            (47, REST),
        ],
        // Listen → alternate two toe-weight cycles → stop, then little salute.
        62 => &[
            (0, REST),
            (2, [0, 1, -8, -8, 6, -7, 2, 0]),
            (4, [0, 1, -8, -7, 7, -9, 2, 0]),
            (6, [-1, 2, -8, -7, 8, -10, 2, -1]),
            (8, [-1, 2, -7, -6, 8, -10, 2, -1]),
            (10, [0, 2, -8, -6, 7, -9, 2, 0]),
            (12, [1, 2, -8, -7, 7, -8, 2, 0]),
            (14, [1, 1, -9, -8, 6, -7, 2, 0]),
            (16, [0, 2, -8, -8, 7, -8, 2, 0]),
            (18, [-1, 2, -8, -7, 8, -9, 2, 0]),
            (20, [-1, 2, -7, -6, 8, -10, 2, 0]),
            (22, [0, 2, -8, -7, 7, -9, 2, 0]),
            (24, [1, 2, -9, -7, 7, -8, 2, 0]),
            (26, [1, 1, -9, -8, 8, -7, 2, 0]),
            (28, [0, 2, -8, -7, 7, -7, 2, 0]),
            (30, [0, 1, -8, -8, 7, -8, 2, 0]),
            (32, [0, 0, -8, -8, 8, -9, 2, 0]),
            (34, [0, 0, -8, -8, 8, -10, 2, -1]),
            (37, [0, 1, -8, -7, 7, -8, 1, 0]),
            (40, [0, 0, -8, -8, 7, -8, 0, 0]),
            (43, REST),
        ],
        // Gold pennant goes into a socket; low push seats it before applause.
        63 => &[
            (0, REST),
            (3, [0, 1, -8, -7, 7, -7, 2, 1]),
            (5, [1, 1, -8, -7, 8, -6, 2, 1]),
            (7, [1, 1, -8, -7, 9, -6, 2, 1]),
            (9, [1, 1, -7, -7, 9, -7, 2, 1]),
            (11, [1, 0, -7, -7, 9, -8, 2, 1]),
            (13, [1, 0, -7, -7, 10, -9, 2, 0]),
            (15, [0, 0, -6, -8, 10, -11, 2, -1]),
            (17, [0, 0, -5, -8, 11, -12, 2, -1]),
            (19, [0, 0, -4, -8, 10, -13, 2, -1]),
            (21, [0, 0, -4, -8, 10, -12, 2, -1]),
            (23, [0, 1, -4, -8, 10, -11, 2, 0]),
            (25, [0, 1, -4, -7, 10, -10, 2, 0]),
            (27, [0, 1, -5, -7, 9, -9, 2, 0]),
            (29, [0, 2, -6, -7, 8, -8, 2, 1]),
            (31, [0, 1, -7, -8, 7, -8, 2, 0]),
            (33, [-1, 0, -9, -9, 8, -10, 2, -1]),
            (35, [0, 0, -9, -9, 9, -10, 2, -1]),
            (37, [0, 1, -8, -7, 8, -9, 2, 0]),
            (40, [0, 0, -8, -8, 7, -8, 1, 0]),
            (45, REST),
        ],
        // Rotate the actual folded card, acknowledge its mark, close and set down.
        64 => &[
            (0, REST),
            (3, [0, 1, -8, -7, 6, -7, -2, 1]),
            (5, [-1, 1, -8, -6, 6, -7, -2, 1]),
            (7, [-1, 1, -9, -5, 6, -7, -2, 1]),
            (9, [-1, 1, -9, -6, 6, -7, -2, 1]),
            (11, [-1, 0, -10, -7, 6, -7, -2, 1]),
            (13, [-1, 0, -10, -8, 6, -7, -2, 0]),
            (15, [-1, 0, -10, -9, 6, -7, -2, 0]),
            (18, [-1, 0, -10, -9, 6, -8, -2, 0]),
            (20, [-1, 1, -10, -9, 4, -7, -2, 0]),
            (22, [-1, 1, -10, -10, 2, -7, -2, 0]),
            (24, [-1, 0, -10, -10, 0, -8, -2, 0]),
            (26, [-1, 0, -10, -9, 2, -8, -2, 0]),
            (29, [-1, 0, -10, -9, 4, -8, -2, 0]),
            (31, [-1, 0, -10, -8, 5, -8, -2, 0]),
            (33, [-1, 0, -10, -7, 6, -8, -2, 1]),
            (35, [-1, 1, -9, -6, 6, -7, -2, 1]),
            (37, [-1, 1, -9, -5, 6, -7, -2, 1]),
            (39, [0, 1, -8, -7, 6, -7, -1, 1]),
            (43, REST),
        ],
        _ => unreachable!(),
    };
    rows.iter()
        .rev()
        .find(|row| row.0 <= n)
        .unwrap_or(&rows[0])
        .1
}

fn tick(t: f64) -> usize {
    (t.max(0.) * 12. + 1e-8).floor() as usize
}

pub(in crate::pack_actions) fn frame(id: usize, t: f64, duration: f64) -> Frame {
    let mut f = Frame::neutral();
    if t <= 0. || t >= duration {
        return f;
    }
    let n = tick(t);
    let [x, bob, lx, ly, rx, ry, gx, gy] = track(id, n).map(f64::from);
    f.body.body_x = x;
    f.body.bob = bob;
    f.body.hands = [Vec2::new(lx, ly), Vec2::new(rx, ry)];
    f.gaze = Vec2::new(gx, gy);
    if id == 62 {
        f.body.lifted_pair = match n {
            9..=12 | 19..=22 => Some(0),
            14..=17 | 24..=27 => Some(1),
            _ => None,
        };
    }
    f
}

struct Ink<'a> {
    target: &'a mut Canvas,
    facing: f64,
    alpha: u32,
}
impl Ink<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        if self.alpha > 0 && w > 0 && h > 0 {
            cell(
                self.target,
                self.facing,
                x as f64,
                y as f64,
                w as f64,
                h as f64,
                rgb,
                self.alpha,
            );
        }
    }
    fn dot(&mut self, x: i32, y: i32, rgb: u32) {
        self.rect(x, y, 1, 1, rgb);
    }
    fn fade(&mut self, n: usize, start: usize, end: usize) {
        self.alpha = if n < start || n >= end {
            0
        } else {
            let a = (n - start + 1).min(end - n).min(3);
            (a * 85) as u32
        };
    }
    fn star(&mut self, x: i32, y: i32, rgb: u32) {
        self.rect(x - 1, y, 3, 1, rgb);
        self.dot(x, y - 1, rgb);
        self.dot(x, y + 1, rgb);
    }
    fn check(&mut self, x: i32, y: i32, col: u32) {
        self.dot(x, y + 1, col);
        self.dot(x + 1, y + 2, col);
        self.dot(x + 2, y + 1, col);
        self.dot(x + 3, y, col);
    }
}
fn palm(f: &Frame, i: usize) -> (i32, i32) {
    (
        (f.body.hands[i].x + f.body.body_x) as i32,
        (f.body.hands[i].y + f.body.bob) as i32,
    )
}

fn server(p: &mut Ink, x: i32, y: i32, light: u32, new: bool) {
    p.rect(x, y, 8, 4, if new { 0x4B6589 } else { 0x2C405F });
    p.rect(x + 1, y, 6, 1, if new { 0xA8BED8 } else { 0x607EA5 });
    p.rect(x + 1, y + 3, 6, 1, 0x233149);
    p.rect(x + 2, y + 2, 3, 1, 0x223047);
    p.dot(x + 6, y + 2, light);
}
fn stack(p: &mut Ink, f: &Frame, n: usize, front: bool) {
    p.fade(n, 3, 43);
    let (left, ly) = palm(f, 0);
    let carried = (8..24).contains(&n);
    let loc = if carried {
        (left - 7, ly - 2)
    } else if n < 8 {
        (-17, -6)
    } else {
        (-15, -13)
    };
    if !front {
        p.rect(-16, -1, 10, 1, 0x526078);
        server(p, -15, -5, if n >= 34 { 0xB2EC9F } else { 0x557189 }, false);
        server(p, -15, -9, if n >= 32 { 0xB2EC9F } else { 0x557189 }, false);
        if n < 8 {
            p.rect(-18, -2, 9, 1, 0x535665);
        }
        server(
            p,
            loc.0,
            loc.1,
            if n >= 30 { 0xBFEEA9 } else { 0xDCAD6F },
            true,
        );
        if (34..40).contains(&n) {
            p.check(-14, -18, 0xB2EC9F);
        }
    } else if carried {
        // A one-cell outer grip borders the visible wrist without masking it.
        p.dot(left - 1, ly, 0xABBCD6);
    }
}

fn z_mark(p: &mut Ink, x: i32, y: i32, w: i32, c: u32) {
    p.rect(x, y, w, 1, c);
    p.dot(x + w - 2, y + 1, c);
    p.dot(x + 1, y + 2, c);
    p.rect(x, y + 3, w, 1, c);
}
fn snooze(p: &mut Ink, f: &Frame, n: usize, front: bool) {
    if front {
        return;
    }
    p.fade(n, 3, 46);
    // Pillow stays on the floor: pat upper edge, compress, regain volume.
    let cap = match n {
        6..=8 | 12..=17 | 23..=27 | 32..=35 => -5,
        _ => -6,
    };
    p.rect(-13, cap, 8, -1 - cap, 0x655E8E);
    p.rect(-12, cap, 6, 1, 0xB3AED9);
    p.rect(-12, -2, 6, 1, 0x877EB7);
    p.dot(-13, -2, 0xA6A0C9);
    if (15..37).contains(&n) {
        let h = (n - 15) % 10;
        let (lx, ly) = palm(f, 1);
        p.alpha = p.alpha.min(((h + 1).min(10 - h).min(3) * 85) as u32);
        z_mark(
            p,
            lx + 6 + (h / 4) as i32,
            ly - 7 - (h / 2) as i32,
            if h < 5 { 3 } else { 4 },
            0xAC9AE3,
        );
        if h >= 4 {
            z_mark(p, lx + 11, ly - 12 - (h / 3) as i32, 3, 0xDDD0F0);
        }
    }
}

fn tiptoe(p: &mut Ink, f: &Frame, n: usize, front: bool) {
    let x = f.body.body_x as i32;
    let y = f.body.bob as i32;
    p.fade(n, 3, 43);
    if front {
        // Leave the face native. Only a two-cell knot overlays the outer tip.
        p.rect(x - 6, y - 12, 12, 1, 0x527F74);
        p.dot(x - 5, y - 12, 0xA1D09E);
        p.dot(x - 7, y - 12, 0x527F74);
    } else {
        let stream = match n {
            8..=13 | 19..=24 => 2,
            14..=18 | 25..=29 => 1,
            _ => 0,
        };
        p.rect(x - 10 - stream, y - 12, 4 + stream, 1, 0x527F74);
        p.rect(x - 11 - stream, y - 11, 2, 1, 0x72A790);
        if n >= 8 {
            p.rect(13, -1, 5, 1, 0x4A536D);
            p.rect(15, -9, 2, 8, 0x4A6480);
            p.rect(14, -10, 4, 2, 0x708EAA);
            let halo = if (11..29).contains(&n) {
                0xB3D8A1
            } else {
                0xE9BE78
            };
            p.dot(15, -10, halo);
            if (10..31).contains(&n) {
                let lens_y = -11 - ((n - 10) / 7 % 3) as i32;
                p.rect(12, lens_y, 2, 1, halo);
                if n >= 15 {
                    p.dot(10, lens_y, 0x7CBBA4);
                }
            }
        }
        if (33..38).contains(&n) {
            p.star(14, -13, 0xD1DBAA);
        }
    }
}

fn milestone(p: &mut Ink, f: &Frame, n: usize, front: bool) {
    p.fade(n, 3, 45);
    let (rx, ry) = palm(f, 1);
    let carried = (8..27).contains(&n);
    let (pole, bottom) = if carried {
        (rx + 2, ry + 3)
    } else if n < 8 {
        (12, -2)
    } else {
        (12, -7)
    };
    if !front {
        p.rect(10, -2, 8, 2, 0x485B70);
        p.rect(11, -4, 6, 2, 0x7B8CA2);
        p.rect(12, -6, 4, 2, 0x5C708C);
        p.rect(12, -7, 1, 2, 0x354760);
        p.rect(pole, bottom - 8, 1, 8, 0xC6A157);
        p.rect(pole + 1, bottom - 8, 5, 3, 0xE7B95A);
        p.rect(pole + 2, bottom - 7, 3, 1, 0xFBE4A0);
        p.dot(pole + 6, bottom - 8, 0xFBE4A0);
        if (31..39).contains(&n) {
            p.star(pole + 5, bottom - 10, 0xF5DF97);
            if n >= 34 {
                p.dot(pole + 8, bottom - 8, 0xF5DF97);
            }
        }
    } else if carried {
        p.dot(rx + 2, ry + 1, 0xF2CB75);
    }
}

fn card(p: &mut Ink, f: &Frame, n: usize, front: bool) {
    if front {
        return;
    }
    p.fade(n, 3, 42);
    let held = (8..37).contains(&n);
    let (l, ly) = palm(f, 0);
    let (edge, y) = if held { (l + 1, ly - 3) } else { (-9, -7) };
    let w = match n {
        12 | 32 => 5,
        13..=14 | 30..=31 => 7,
        15..=16 | 28..=29 => 9,
        17..=27 => 10,
        _ => 4,
    };
    if !held {
        p.rect(-15, -1, 7, 1, 0x645367);
    }
    let x = edge - w;
    p.rect(x, y, w, 6, 0xB15289);
    p.rect(x + 1, y + 1, w - 2, 4, 0xE687B3);
    p.rect(edge - 1, y + 1, 1, 4, 0xE9A7C9);
    p.dot(edge - 2, y + 1, 0xF8C6DC);
    if w >= 7 {
        p.rect(edge - 4, y + 1, 1, 4, 0xB96A9E);
        if n < 24 {
            p.rect(x + 2, y + 1, 1, 2, 0xFAE8EF);
            p.dot(x + 2, y + 4, 0xFAE8EF);
        } else {
            p.check(x + 1, y + 1, 0xE4F6CC);
        }
    }
}

pub(in crate::pack_actions) fn draw(
    target: &mut Canvas,
    id: usize,
    t: f64,
    facing: f64,
    duration: f64,
    front: bool,
) {
    if t <= 0. || t >= duration {
        return;
    }
    let n = tick(t);
    let f = frame(id, t, duration);
    let mut p = Ink {
        target,
        facing,
        alpha: 255,
    };
    match id {
        60 => stack(&mut p, &f, n, front),
        61 => snooze(&mut p, &f, n, front),
        62 => tiptoe(&mut p, &f, n, front),
        63 => milestone(&mut p, &f, n, front),
        64 => card(&mut p, &f, n, front),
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

    fn props(id: usize, t: f64, d: f64) -> Canvas {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        for layer in [false, true] {
            draw(&mut c, id, t, 1., d, layer);
        }
        c
    }
    fn at(c: &Canvas, x: i32, y: i32) -> u32 {
        let x = (140 + x * 5) as usize;
        let y = (216 + y * 5) as usize;
        c.pixels[y * WIDTH + x]
    }
    #[test]
    fn redraw_lifetimes_have_distinct_poses_and_ink() {
        use std::collections::BTreeSet;
        for spec in &CATALOG[60..65] {
            let id = spec.id.index();
            let mut staging = BTreeSet::new();
            let mut poses = BTreeSet::new();
            for n in 0..=(spec.duration * 12.).ceil() as usize {
                let t = n as f64 / 12.;
                let f = frame(id, t, spec.duration);
                assert!(f.body.body_x.abs() <= 1.);
                assert!(f.body.bob >= 0. && f.body.bob <= 4.);
                let [l, r] = f.body.hands;
                poses.insert((
                    f.body.body_x as i32,
                    f.body.bob as i32,
                    l.x as i32,
                    l.y as i32,
                    r.x as i32,
                    r.y as i32,
                ));
                let c = props(id, t, spec.duration);
                if n == 0 || t >= spec.duration {
                    assert!(c.pixels.iter().all(|&v| v == 0));
                }
                for (i, v) in c.pixels.iter().enumerate() {
                    if *v != 0 {
                        assert!(
                            (1..216).contains(&(i / WIDTH))
                                && (1..WIDTH - 1).contains(&(i % WIDTH))
                        );
                    }
                }
                staging.insert(c.pixels);
            }
            assert!(
                staging.len() >= 10 && poses.len() >= 11,
                "{} flattened",
                spec.slug
            );
        }
    }

    #[test]
    fn supports_and_cues_stay_in_order() {
        let before = props(60, 21. / 12., 3.9);
        let slotted = props(60, 26. / 12., 3.9);
        let lit = props(60, 35. / 12., 3.9);
        assert_ne!(at(&slotted, -14, -13), 0);
        assert_ne!(at(&before, -9, -7), at(&lit, -9, -7));
        assert_eq!(at(&lit, -9, -7), 0xFFB2EC9F);
        for n in 7..43 {
            let p = props(61, n as f64 / 12., 4.2);
            assert_ne!(at(&p, -12, -2), 0, "pillow lost support");
        }
        for n in [10, 16, 20, 26] {
            assert!(frame(62, n as f64 / 12., 3.9).body.lifted_pair.is_some());
        }
        assert!(frame(62, 28. / 12., 3.9).body.lifted_pair.is_none());
        for n in 28..43 {
            let p = props(63, n as f64 / 12., 4.);
            assert_ne!(at(&p, 12, -8), 0, "pennant moves after seated");
            assert_ne!(at(&p, 12, -1), 0, "podium moves after seated");
        }
        for n in 17..28 {
            let f = frame(64, n as f64 / 12., 3.8);
            let (x, y) = palm(&f, 0);
            let p = props(64, n as f64 / 12., 3.8);
            assert_ne!(at(&p, x - 1, y), 0, "open card detached from left grip");
        }
    }
    #[test]
    fn selected_gallery_actor_stays_connected_in_both_facings() {
        use crate::{
            engine::{Pet, Skin, State},
            palette::Palette,
            render::Renderer,
        };
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let rgb = 0x609BD5;
        let palette = Palette::from_rgb(rgb);
        let body = [palette.body, palette.highlight, palette.shadow];
        for spec in &CATALOG[60..65] {
            let mut p = Pet::new(7, Skin::Claude, Vec2::default());
            p.body_color = rgb;
            p.state = State::Activity;
            p.activity = Some(spec.id);
            for direction in [-1., 1.] {
                p.facing = direction;
                for ms in (0..(spec.duration * 1_000.).round() as u32).step_by(83) {
                    p.time = f64::from(ms) / 1_000.;
                    p.state_time = p.time;
                    let c = renderer.frame(&p, false);
                    let mut mark: Vec<_> =
                        c.pixels.iter().map(|color| body.contains(color)).collect();
                    let expected = mark.iter().filter(|&&m| m).count();
                    let initial = mark.iter().position(|&m| m).unwrap();
                    mark[initial] = false;
                    let mut reach = 0;
                    let mut stack = vec![initial];
                    while let Some(i) = stack.pop() {
                        reach += 1;
                        for adjacent in [
                            i.checked_sub(WIDTH),
                            (i + WIDTH < mark.len()).then_some(i + WIDTH),
                            (!i.is_multiple_of(WIDTH)).then(|| i - 1),
                            (!(i + 1).is_multiple_of(WIDTH)).then_some(i + 1),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            if mark[adjacent] {
                                mark[adjacent] = false;
                                stack.push(adjacent);
                            }
                        }
                    }
                    assert_eq!(reach, expected, "{} t={ms} face={direction}", spec.slug);
                    assert!(
                        c.pixels[215 * WIDTH..216 * WIDTH]
                            .iter()
                            .any(|c| body.contains(c)),
                        "no planted foot {} t={ms} face={direction}",
                        spec.slug
                    );
                }
            }
        }
    }
}
