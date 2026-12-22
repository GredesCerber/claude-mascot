//! Five authored Gallery storyboards (#31–35). Props snap to the same integer
//! grid as Claude's own hands; neither the clock nor physical position is changed.
use crate::{
    pack_actions::{cell, Frame},
    render::Canvas,
    Vec2,
};

const REST: [i8; 8] = [0, 0, -8, -8, 6, -8, 0, 0];

// Rig: x, bob, left x/y, right x/y, eye x/y. Authored holds are
// deliberately different lengths; the winding-up poses are not interpolated.
fn track(id: usize, n: usize) -> [i8; 8] {
    let pose: &[(usize, [i8; 8])] = match id {
        30 => &[
            (0, REST),
            (2, [0, 1, -8, -7, 7, -7, 1, 1]),
            (4, [1, 1, -7, -8, 8, -6, 2, 1]),
            (6, [1, 1, -6, -9, 9, -6, 2, 1]),
            (8, [1, 1, -6, -10, 9, -6, 2, 1]),
            (10, [1, 1, -5, -10, 9, -7, 2, 0]),
            (12, [1, 0, -5, -11, 9, -9, 2, 0]),
            (14, [0, 0, -4, -12, 9, -11, 2, -1]),
            (16, [0, 0, -4, -13, 8, -12, 1, -1]),
            (18, [-1, 0, -3, -12, 8, -13, 1, -1]),
            (20, [-1, 0, -4, -11, 9, -13, 2, -1]),
            (23, [0, 0, -5, -10, 9, -12, 2, -1]),
            (26, [1, 0, -5, -9, 9, -10, 2, 0]),
            (29, [1, 1, -6, -9, 9, -8, 2, 1]),
            (31, [1, 1, -7, -8, 9, -7, 2, 1]),
            (33, [1, 1, -8, -8, 9, -6, 2, 1]),
            (35, [1, 1, -8, -8, 9, -6, 1, 1]),
            (37, [0, 0, -8, -8, 8, -6, 1, 1]),
            (39, [0, 0, -8, -8, 7, -7, 1, 0]),
            (41, REST),
        ],
        31 => &[
            (0, REST),
            (3, [0, 1, -8, -8, 7, -7, 1, 1]),
            (5, [1, 1, -8, -8, 8, -7, 2, 1]),
            (7, [1, 0, -8, -8, 9, -8, 2, 0]),
            (9, [1, 0, -7, -7, 10, -9, 2, 0]),
            (11, [1, 1, -7, -7, 9, -10, 2, 0]),
            (13, [0, 1, -8, -7, 8, -8, 2, 0]),
            (15, [-1, 0, -10, -9, 7, -8, 2, -1]),
            (17, [-1, 1, -9, -7, 7, -7, 2, 1]),
            (19, [0, 2, -8, -6, 7, -7, 2, 1]),
            (21, [1, 1, -8, -7, 8, -8, 2, 1]),
            (23, [1, 1, -7, -8, 10, -10, 2, 0]),
            (25, [1, 1, -7, -8, 10, -11, 2, 0]),
            (27, [1, 0, -7, -8, 10, -10, 2, -1]),
            (30, [1, 0, -7, -8, 9, -9, 2, -1]),
            (33, [0, 0, -8, -8, 9, -8, 1, 0]),
            (35, [0, 1, -8, -7, 8, -7, 1, 1]),
            (38, [0, 1, -8, -8, 8, -6, 1, 1]),
            (40, [0, 0, -8, -8, 7, -7, 1, 0]),
            (43, REST),
        ],
        32 => &[
            (0, REST),
            (2, [-1, 1, -8, -6, 7, -7, 1, 1]),
            (4, [-1, 2, -9, -6, 8, -6, 2, 1]),
            (6, [0, 1, -9, -7, 8, -7, 2, 0]),
            (8, [1, 0, -8, -10, 8, -8, 2, 0]),
            (10, [1, 0, -7, -10, 8, -8, 2, 0]),
            (12, [0, 1, -8, -9, 8, -8, 2, 0]),
            (14, [-1, 0, -10, -7, 7, -9, 2, 0]),
            (16, [0, 0, -9, -8, 8, -10, 2, 0]),
            (18, [1, 0, -7, -10, 8, -8, 2, 0]),
            (20, [0, 1, -8, -9, 9, -8, 2, 0]),
            (22, [-1, 0, -10, -7, 8, -9, 2, 0]),
            (24, [0, 0, -9, -8, 9, -10, 2, 0]),
            (26, [1, 0, -7, -10, 9, -8, 2, 0]),
            (28, [0, 1, -8, -8, 9, -7, 2, 0]),
            (30, [-1, 1, -9, -7, 8, -8, 1, 1]),
            (32, [0, 1, -8, -7, 8, -7, 1, 1]),
            (34, [0, 1, -8, -7, 7, -6, 1, 1]),
            (36, [0, 0, -8, -8, 7, -7, 0, 1]),
            (39, REST),
        ],
        33 => &[
            (0, REST),
            (3, [0, 1, -8, -7, 7, -7, 1, 1]),
            (5, [1, 1, -9, -6, 8, -6, 2, 1]),
            (8, [1, 1, -8, -7, 9, -6, 2, 1]),
            (10, [1, 1, -8, -7, 9, -7, 2, 1]),
            (12, [1, 0, -8, -7, 9, -8, -1, 0]),
            (14, [0, 0, -9, -8, 10, -9, -2, 0]),
            (16, [0, 0, -10, -9, 10, -9, -2, 0]),
            (18, [-1, 1, -10, -10, 10, -9, -2, 0]),
            (20, [-1, 1, -9, -10, 9, -9, -2, -1]),
            (23, [0, 1, -9, -9, 8, -9, -2, 0]),
            (26, [0, 2, -8, -8, 8, -10, -1, 1]),
            (29, [0, 1, -8, -7, 8, -9, 0, 1]),
            (32, [1, 1, -8, -7, 9, -8, 1, 1]),
            (35, [1, 1, -8, -7, 9, -7, 2, 1]),
            (37, [1, 1, -8, -8, 9, -6, 2, 1]),
            (40, [0, 0, -8, -8, 9, -6, 1, 1]),
            (42, [0, 0, -8, -8, 7, -7, 1, 1]),
            (45, REST),
        ],
        34 => &[
            (0, REST),
            (3, [0, 1, -8, -7, 7, -6, 2, 1]),
            (5, [1, 2, -8, -7, 8, -6, 2, 1]),
            (7, [1, 2, -7, -7, 9, -6, 2, 1]),
            (9, [1, 1, -5, -6, 9, -7, 2, 1]),
            (11, [1, 1, -3, -6, 9, -8, 2, 1]),
            (13, [1, 1, -2, -6, 9, -7, 2, 1]),
            (15, [1, 2, -3, -6, 9, -6, 2, 1]),
            (17, [1, 2, -4, -7, 9, -6, 2, 1]),
            (19, [0, 1, -6, -7, 8, -7, 2, 1]),
            (21, [0, 1, -7, -8, 7, -8, 2, 0]),
            (23, [0, 0, -8, -8, 8, -9, 2, 0]),
            (25, [1, 0, -8, -8, 9, -10, 2, -1]),
            (27, [1, 0, -8, -8, 10, -11, 2, -1]),
            (29, [1, 0, -8, -8, 11, -12, 2, -1]),
            (31, [1, 0, -7, -8, 11, -13, 2, -2]),
            (34, [0, 0, -8, -8, 10, -11, 2, -1]),
            (37, [0, 1, -8, -7, 9, -9, 2, 0]),
            (40, [0, 1, -8, -7, 7, -8, 2, 1]),
            (43, [0, 0, -8, -8, 6, -8, 1, 1]),
            (46, REST),
        ],
        _ => unreachable!(),
    };
    let &(_, rig) = pose
        .iter()
        .rev()
        .find(|(tick, _)| *tick <= n)
        .unwrap_or(&pose[0]);
    rig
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
    let [x, bob, lx, ly, rx, ry, gx, gy] = track(id, n);
    f.body.body_x = f64::from(x);
    f.body.bob = f64::from(bob);
    f.body.hands = [
        Vec2::new(f64::from(lx), f64::from(ly)),
        Vec2::new(f64::from(rx), f64::from(ry)),
    ];
    f.gaze = Vec2::new(f64::from(gx), f64::from(gy));
    if id == 32 && (7..32).contains(&n) {
        f.body.lifted_pair = match n {
            7..=11 | 16..=19 | 24..=27 => Some(0),
            13..=15 | 21..=23 | 29..=31 => Some(1),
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
    fn dot(&mut self, x: i32, y: i32, col: u32) {
        self.rect(x, y, 1, 1, col);
    }
    fn star(&mut self, x: i32, y: i32, col: u32) {
        self.rect(x - 1, y, 3, 1, col);
        self.dot(x, y - 1, col);
        self.dot(x, y + 1, col);
    }
    fn fade(&mut self, n: usize, start: usize, end: usize) {
        self.alpha = if n < start || n >= end {
            0
        } else {
            ((n + 1 - start).min(end - n).min(4) as u32) * 255 / 4
        };
    }
}

fn palm(f: &Frame, i: usize) -> (i32, i32) {
    let p = f.body.hands[i];
    ((p.x + f.body.body_x) as i32, (p.y + f.body.bob) as i32)
}

fn orb(p: &mut Ink<'_>, f: &Frame, n: usize, front: bool) {
    p.fade(n, 4, 41);
    if !front {
        p.rect(10, -3, 9, 1, 0xB19C71);
        p.rect(11, -2, 7, 2, 0x514F5B);
        p.rect(12, -2, 5, 1, 0x877968);
        return;
    }
    let (hx, hy) = palm(f, 1);
    // Handoff begins/ends with the same world coordinate on the pedestal.
    let (x, y) = if (8..36).contains(&n) {
        (hx + 2, hy - 4)
    } else {
        (12, -9)
    };
    p.rect(x + 1, y, 5, 6, 0x47BE9B);
    p.rect(x, y + 1, 7, 4, 0x208978);
    p.rect(x + 1, y + 1, 5, 3, 0x78DBAD);
    p.rect(x + 2, y + 2, 3, 3, 0x39AC92);
    let flicker = ((n / 3) % 3) as i32;
    p.dot(x + 2 + flicker, y + 1, 0xC3F3CD);
    p.dot(x + 4 - flicker, y + 3, 0x99E7C1);
    if (14..32).contains(&n) {
        let t = (n - 14) as i32;
        if t < 10 {
            p.dot(x - 1 - t / 4, y - 1 - t / 5, 0x9DDDAD);
        }
        if t >= 3 {
            p.star(x + 8 + t / 6, y - 1 + t / 6, 0xE4D992);
        }
    }
}

fn failed(p: &mut Ink<'_>, n: usize, front: bool) {
    if front {
        return;
    }
    p.fade(n, 5, 43);
    let h = match n {
        0..=6 | 40.. => 2,
        7..=8 | 38..=39 => 5,
        9..=10 | 36..=37 => 8,
        _ => 10,
    };
    let top = -4 - h;
    // Fixed ground stand; target is independent of mascot's hand.
    p.rect(13, -2, 8, 2, 0x5D6E80);
    p.rect(16, -4, 2, 2, 0x788C9A);
    p.rect(12, top, 12, h, 0x627CA5);
    p.rect(12, top, 12, 1, 0x9BACD1);
    if h < 4 {
        return;
    }
    p.rect(13, top + 2, 10, h - 3, 0x303C61);
    for i in 0..3 {
        p.dot(13 + 2 * i, top, 0xD8B2C9);
    }
    if h >= 8 {
        if (12..24).contains(&n) {
            if n <= 20 || n.is_multiple_of(2) {
                for i in 0..4 {
                    p.dot(15 + i, top + 3 + i, 0xF384A3);
                    p.dot(18 - i, top + 3 + i, 0xF384A3);
                }
            }
            if (14..19).contains(&n) {
                p.dot(20, top + 2, 0xF8B877);
            }
        } else if n >= 24 {
            p.rect(14, top + 3, ((n - 23) / 2 + 2).min(8) as i32, 1, 0x9BDCB0);
            if n >= 28 {
                for (i, y) in [2, 3, 2, 1].iter().enumerate() {
                    p.dot(17 + i as i32, top + 3 + y, 0x79CF9C);
                }
            }
        } else {
            p.rect(14, top + 4, 6, 1, 0x8CA5D0);
        }
    }
}

fn speed(p: &mut Ink<'_>, f: &Frame, n: usize, front: bool) {
    p.fade(n, 5, 39);
    if !front {
        // Defined upstream emission times draw a compact changing trail,
        // not interchangeable animated widths all at a fixed location.
        for start in [7_usize, 11, 15, 19, 23, 27, 31] {
            if n >= start && n - start <= 8 {
                let k = (n - start) as i32;
                let lane = ((start / 4) % 3) as i32;
                let y = -4 - lane * 3 - k / 4;
                let x = -11 - k * 2;
                let w = if k <= 2 { 3 + k } else { (7 - k).max(1) };
                p.rect(x, y, w, 1, [0xAC91D8, 0xEFC56D, 0x6EC5A0][lane as usize]);
            }
        }
        return;
    }
    let (x, y) = palm(f, 1);
    // Baton stays beside the same palm during every stride, then slots low
    // as the arm relaxes. No prop is painted over the eyes.
    let h = if (7..32).contains(&n) { 4 } else { 3 };
    p.rect(x + 2, y - h + 2, 3, h, 0xCBD9B4);
    p.rect(x + 2, y - h + 2, 3, 1, 0xE9D49F);
    p.dot(x + 2, y + 1, 0x729B72);
    p.dot(x + 3, y - h + 1, 0x71BD98);
}

fn flames(p: &mut Ink<'_>, f: &Frame, n: usize, front: bool) {
    if !front {
        p.fade(n, 5, 45);
        p.rect(10, -2, 9, 2, 0x55515B);
        p.rect(11, -2, 7, 1, 0xA98C6A);
        p.rect(-22, -3, 12, 3, 0x595269);
        p.rect(-23, -3, 14, 1, 0x897269);
        p.rect(-20, -2, 8, 1, 0x706168);
        if (9..40).contains(&n) {
            let primary = match n {
                9..=11 => 2,
                12..=15 => 4,
                16..=21 => 8,
                22..=25 => 6,
                26..=29 => 4,
                30..=34 => 3,
                _ => 2,
            };
            let flicker = ((n / 2) % 3) as i32;
            p.rect(-21, -3 - primary, 3, primary, 0xD97051);
            p.rect(-18, -4 - primary / 2, 4, 1 + primary / 2, 0xF3B55E);
            p.rect(
                -14,
                -3 - primary / 2 - flicker,
                3,
                primary / 2 + flicker,
                0xC9604F,
            );
            p.rect(-19, -4 - primary / 2, 3, 1 + primary / 2, 0xEE946A);
            if primary >= 4 {
                p.dot(-18 + flicker, -5 - primary, 0xEFBE6F);
            }
        }
        return;
    }
    p.fade(n, 5, 45);
    let (hx, hy) = palm(f, 1);
    let (x, y) = if (8..40).contains(&n) {
        (hx + 2, hy - 2)
    } else {
        (12, -7)
    };
    p.rect(x, y, 5, 1, 0xE2BE96);
    p.rect(x, y + 1, 5, 3, 0xCAA886);
    p.rect(x + 1, y + 4, 3, 1, 0x7B7066);
    p.rect(x - 1, y + 1, 1, 2, 0xD7AD81);
    p.rect(x + 1, y, 3, 1, 0x795B54);
    if (25..36).contains(&n) {
        let k = ((n - 25) / 3) as i32;
        p.dot(x + 2, y - 2 - k, 0xD9D3BB);
        if k >= 1 {
            p.dot(x + 3, y - 3 - k, 0xC1C9B4);
        }
    }
}
fn greenery(p: &mut Ink<'_>, f: &Frame, n: usize, front: bool) {
    if front {
        p.fade(n, 6, 46);
        let (hx, hy) = palm(f, 1);
        let (x, y) = if (7..18).contains(&n) {
            (hx + 2, hy)
        } else {
            (12, -4)
        };
        p.rect(x, y, 6, 1, 0xEBA984);
        p.rect(x + 1, y + 1, 4, 3, 0xA96860);
        p.rect(x + 2, y + 3, 2, 1, 0x744D60);
        if n >= 7 {
            p.rect(x + 1, y - 1, 4, 1, 0x625F4F);
        }
        return;
    }
    if n < 18 {
        return;
    }
    p.fade(n, 18, 46);
    // All branches grow from the same planted center (14,-4).
    let h = match n {
        18..=21 => 2,
        22..=24 => 4,
        25..=27 => 6,
        28..=30 => 8,
        31..=33 => 10,
        _ => 9,
    };
    p.rect(14, -4 - h, 1, h, 0x559A72);
    if n >= 22 {
        p.rect(11, -6, 3, 1, 0x76BA8C);
        p.rect(10, -7, 3, 1, 0xA7D29B);
    }
    if n >= 25 {
        p.rect(15, -8, 3, 1, 0x548E79);
        p.rect(16, -9, 4, 1, 0x8BCB9D);
    }
    if n >= 28 {
        let sway = if (31..34).contains(&n) { 1 } else { 0 };
        p.rect(12, -4 - h, 5 + sway, 1, 0x79B88B);
        p.rect(12 + sway, -5 - h, 3, 1, 0xA8D9A2);
        p.dot(14 + sway, -6 - h, 0xBEDDA1);
    }
    if (30..36).contains(&n) {
        p.dot(19, -4 - h, 0xD7D9A2);
        if n >= 32 {
            p.dot(20, -6 - h, 0x96C58C);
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
    // Each pose follows another at full authored 12 Hz. Ink moves in whole
    // cells and the existing compositor mirrors it about planted feet.
    let mut p = Ink {
        target,
        facing,
        alpha: 255,
    };
    match id {
        30 => orb(&mut p, &f, n, front),
        31 => failed(&mut p, n, front),
        32 => speed(&mut p, &f, n, front),
        33 => flames(&mut p, &f, n, front),
        34 => greenery(&mut p, &f, n, front),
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
    fn every_redraw_has_authored_contacts_and_keeps_its_ink_bounded() {
        for spec in &CATALOG[30..35] {
            let id = spec.id.index();
            let mut signatures = std::collections::BTreeSet::new();
            for n in 0..=(spec.duration * 12.).ceil() as usize {
                let t = n as f64 / 12.;
                let end = t >= spec.duration;
                let f = frame(id, t, spec.duration);
                assert!(f.body.body_x.abs() <= 1.);
                assert!(f
                    .body
                    .hands
                    .iter()
                    .all(|h| h.x.abs() <= 11. && (-13. ..=-6.).contains(&h.y)));
                let mut ink = Canvas::new(WIDTH, HEIGHT);
                for front in [false, true] {
                    draw(&mut ink, id, t, 1., spec.duration, front);
                }
                if t == 0. || end {
                    assert!(ink.pixels.iter().all(|&p| p == 0), "lifetime {id} at t={t}");
                    assert_eq!(f.body.bob, 0.);
                }
                for (i, _) in ink.pixels.iter().enumerate().filter(|(_, p)| **p != 0) {
                    assert!(
                        i / WIDTH < 216 && i % WIDTH > 0 && i % WIDTH < WIDTH - 1,
                        "clip/floor {id} at t={t}"
                    );
                }
                signatures.insert(ink.pixels);
            }
            assert!(signatures.len() >= 12, "flat prop track {id}");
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
        for spec in &CATALOG[30..35] {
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
                }
            }
        }
    }

    #[test]
    fn stage_transitions_do_not_remove_the_support_surface() {
        for n in 19..38 {
            let t = n as f64 / 12.;
            let mut new = Canvas::new(WIDTH, HEIGHT);
            for front in [false, true] {
                draw(&mut new, 34, t, 1., 4.1, front);
            }
            // 14+1/2 grid cells: leaf/stem contacts the planter center and
            // stays above its bottom. Both marks exist throughout growth.
            assert_ne!(new.pixels[193 * WIDTH + 212], 0, "missing root at tick {n}");
            assert_ne!(
                new.pixels[207 * WIDTH + 212],
                0,
                "missing planter at tick {n}"
            );
        }
    }
}
