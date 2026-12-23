//! Scene 68, treasure map: looked everywhere except under itself.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, pop, Art, ALARM, QUESTION};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 68,
    pose,
    holds: |t| {
        // It spins free when it is turned the right way up.
        let held = !(TOSSED.0..TOSSED.1).contains(&t);
        [
            held && (0.86..4.26).contains(&t),
            held && (0.46..4.48).contains(&t),
        ]
    },
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.98, 0.0, Both), (1.72, 64.0, Lin), (1.94, 64.0, Both), (2.94, -64.0, Lin),
        (3.62, -64.0, Both), (4.22, 0.0, Lin)],
    sq: &[(0.05, 1.0, Both), (0.22, 0.92, Both), (0.5, 1.05, Both), (0.8, 0.98, Both),
        (0.95, 1.0, Both), (1.7, 1.0, Both), (1.76, 0.94, Both), (1.92, 1.0, Both),
        (2.96, 0.94, Both), (3.1, 1.0, Both), (3.4, 1.03, Both), (4.18, 1.0, Both),
        (4.24, 0.94, Out), (4.5, 1.04, Both), (4.7, 1.0, Both), (4.92, 0.95, Both),
        (5.18, 0.93, Both), (5.24, 1.14, Out), (5.6, 0.96, Both), (5.8, 1.04, Both),
        (6.0, 0.96, Both), (6.2, 1.02, Both), (6.34, 1.0, Both), (6.52, 1.03, Both),
        (6.57, 0.88, Out), (6.75, 1.0, Both)],
    lean: &[(0.05, 0.0, Both), (0.22, -0.06, Both), (0.6, 0.05, Both), (0.9, 0.0, Both),
        (1.02, 0.09, Both), (1.7, 0.09, Both), (1.78, -0.08, Out), (1.94, 0.0, Both),
        (2.04, -0.09, Both), (2.9, -0.09, Both), (2.98, 0.08, Out), (3.1, 0.0, Both),
        (3.36, 0.1, Both), (3.6, 0.1, Both), (3.72, 0.09, Both), (4.14, 0.09, Both),
        (4.24, -0.05, Out), (4.4, 0.0, Both), (5.2, 0.0, Both), (5.7, 0.05, Both),
        (5.9, -0.05, Both), (6.1, 0.04, Both), (6.3, 0.0, Both)],
    up: [
        &[(4.7, 0.0, Both), (5.22, 21.75, Out), (5.5, 12.75, Both), (5.66, 12.75, Both),
            (5.84, 20.25, Both), (6.0, 12.75, Both), (6.3, 14.25, Both), (6.6, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.2, -3.75, Both), (0.4, 0.75, Both), (4.3, 0.75, Both),
            (4.5, 0.75, Both), (4.6, -3.75, Both), (4.76, 0.0, Both), (5.22, 21.75, Out),
            (5.5, 12.75, Both), (5.66, 20.25, Both), (5.84, 12.75, Both), (6.0, 20.25, Both),
            (6.3, 14.25, Both), (6.6, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.05, 1.0, Both), (0.18, 0.3, Both), (0.26, 0.3, Both), (0.4, 1.0, Both),
            (4.52, 1.0, Both), (4.62, 0.3, Both), (4.68, 0.3, Both), (4.8, 1.0, Both)],
    ],
    look: [
        &[(0.06, 0.0, Both), (0.16, 4.0, Both), (0.5, 2.0, Both), (0.8, 0.0, Both),
            (1.0, 3.5, Both), (1.7, 3.5, Both), (1.8, 0.0, Both), (1.96, -3.5, Both),
            (2.9, -3.5, Both), (3.0, 0.0, Both), (3.6, 0.0, Both), (3.7, 3.5, Both),
            (4.2, 2.5, Both), (4.5, 0.0, Both), (4.56, -5.0, Out), (4.68, -5.0, Both),
            (4.76, 5.0, Out), (4.86, 5.0, Both), (4.92, 0.0, Both)],
        &[(0.8, 0.0, Both), (0.9, -1.2, Both), (1.2, 0.4, Both), (1.5, -2.0, Both),
            (1.9, -1.6, Both), (2.3, 0.4, Both), (2.7, -2.0, Both), (2.98, 0.4, Both),
            (3.12, -4.8, Out), (3.3, -4.0, Both), (3.44, -1.6, Both),
            (4.3, -1.6, Both), (4.5, 0.0, Both), (4.84, -0.8, Both), (4.94, 4.4, Out),
            (5.2, 4.0, Both), (5.3, -1.2, Both), (6.3, 1.6, Both), (6.6, 0.0, Both)],
    ],
    open: &[(4.86, 1.0, Both), (4.94, 1.35, Out), (5.4, 1.35, Both), (5.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (5.52, Happy, Happy), (6.3, Dot, Dot)],
    blinks: &[0.85, 1.84, 3.1, 3.38, 6.72],
    ..Tracks::REST
};
#[rustfmt::skip]
const UNFOLD: &[Key] = &[(0.4, 0.2, Both), (0.52, 0.46, Over), (0.66, 0.73, Over),
    (0.84, 1.0, Over), (4.24, 1.0, Both), (4.34, 0.5, In), (4.46, 0.2, In)];
/// Thrown up, turned the right way up in the air, and caught.
const TOSSED: (f64, f64) = (3.0, 3.44);
#[rustfmt::skip]
const FLIP: &[Key] = &[(TOSSED.0, 0.0, Both), (TOSSED.1, 1.0, Both)];
#[rustfmt::skip]
const DRAWN: &[Key] = &[(0.24, 0.0, Both), (OUT, 1.0, Both), (IN, 1.0, Both), (4.66, 0.0, Both)];
/// Beside the body it changes from behind it to the front, and back.
const OUT: f64 = 0.38;
const IN: f64 = 4.52;
#[rustfmt::skip]
const RISE: &[Key] = &[(5.2, 0.0, Both), (5.44, 1.08, Both), (5.54, 1.0, Both),
    (6.36, 1.0, Both), (6.54, 0.0, In)];

const FLOOR: f64 = 216.0;
const MIDDLE: f64 = 140.0;
const WIDE: f64 = 92.0;
const PAPER: [u32; 3] = [0xF0DDB0, 0xE6CF9C, 0xCDB37C];
const INK: u32 = 0xE5405E;
const GOLD: [u32; 2] = [0xF2BC4B, 0xFFE59A];
const TREE: [&str; 4] = ["..G..", ".GGG.", "GGGGG", "..D.."];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[(0.96, 1.74), (1.92, 2.96), (3.6, 4.24)]);
    act.hop(&[(5.32, 5.7, 14.0)]);
    if t > 0.3 && t < 4.54 {
        // Both hands at the edges of the paper.
        let y = 200.0 - 16.0 * bump(t, TOSSED.0 - 0.06, TOSSED.0 + 0.14);
        let x = MIDDLE + act.x + 9.0 * act.lean;
        let right = [
            (0.3, 0.0, Both),
            (0.42, 1.0, Both),
            (4.42, 1.0, Both),
            (4.54, 0.0, Both),
        ];
        act.touch(1, Vec2::new(x + 43.0, y), sample(t, &right));
        let left = [
            (0.66, 0.0, Both),
            (0.84, 1.0, Both),
            (4.24, 1.0, Both),
            (4.36, 0.0, Both),
        ];
        act.touch(0, Vec2::new(x - 43.0, y), sample(t, &left));
    }
    let mut pose = act.pose();
    let carried = chest_top(t);
    pose.y += carried;
    for foot in &mut pose.feet {
        foot.y += carried;
    }
    pose
}

fn ajar(t: f64) -> f64 {
    if (5.5..6.2).contains(&t) {
        3.0 * (t * 14.0).sin().abs()
    } else {
        0.0
    }
}

/// The chest carries the pet on its lid.
fn chest_top(t: f64) -> f64 {
    let rise = sample(t, RISE);
    if rise < 0.03 {
        0.0
    } else {
        36.0 * rise + ajar(t)
    }
}

/// What is drawn on the paper, from its left top corner.
fn drawn(x: f64, y: f64, here: f64) -> Option<u32> {
    let near = |cx: f64, cy: f64, r: f64| (x - cx).hypot(y - cy) < r;
    let marker = (40.0 + 22.0 * here, 14.0 + 3.0 * here);
    if near(marker.0, marker.1, 4.2) {
        return Some(0x3F6E96);
    }
    let (dx, dy) = ((x - 70.0).abs(), (y - 19.0).abs());
    if (dx - dy).abs() < 2.1 && dx < 7.0 {
        return Some(INK);
    }
    for (cx, cy) in [(14.0, 24.0), (26.0, 25.0), (62.0, 7.0), (82.0, 10.0)] {
        let (column, row) = ((x - cx) / 2.0 + 2.5, (y - cy) / 2.0 + 2.0);
        if column >= 0.0 && row >= 0.0 {
            let cell = TREE.get(row as usize).map(|row| row.as_bytes());
            match cell.and_then(|row| row.get(column as usize)) {
                Some(b'G') => return Some(0x57B560),
                Some(b'D') => return Some(0x8A5C3C),
                _ => {}
            }
        }
    }
    let in_box = |cx: f64, cy: f64| (cx..cx + 4.0).contains(&x) && (cy..cy + 3.0).contains(&y);
    for k in 0..12 {
        let k = f64::from(k);
        if in_box(46.0 + 3.0 * k, 27.0 + (2.0 * (k * 1.1).sin()).round()) {
            return Some(0x5C9CFA);
        }
    }
    for k in 0..8 {
        let u = f64::from(k) / 7.0;
        if in_box(14.0 + 46.0 * u, 7.0 + 11.0 * u + 5.0 * (u * 6.0).sin()) {
            return Some(0x7A4A2C);
        }
    }
    None
}

fn paper(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let (head, hand) = (stage.head(), stage.palm(1));
    let open = sample(t, UNFOLD);
    let wide = WIDE * open;
    let flip = std::f64::consts::PI * sample(t, FLIP);
    // Folded it is in the right hand, open in the middle.
    let k = ((open - 0.2) / 0.8).clamp(0.0, 1.0);
    // Behind the back it is folded, and all of it hidden.
    let out = sample(t, DRAWN);
    let x = (hand.x + 4.0 - 26.0 * (1.0 - out)) * (1.0 - k) + head.x * k;
    let held = if (TOSSED.0..TOSSED.1).contains(&t) {
        200.0
    } else {
        hand.y
    };
    let y = 181.0 + (held - 3.0 - 181.0) * out - 84.0 * flip.sin().max(0.0);
    let here = ((head.x - MIDDLE) / 60.0).clamp(-1.0, 1.0);
    stage.brush.shape(x, y, 52.0, flip, |x, up| {
        let u = x / wide + 0.5;
        if !(0.0..1.0).contains(&u) {
            return None;
        }
        let fold = (u * 4.0) as usize % 2;
        let y = 17.0 - up - 2.0 * fold as f64;
        if !(0.0..34.0).contains(&y) {
            return None;
        }
        if y >= 32.0 {
            return Some(PAPER[2]);
        }
        drawn(u * WIDE, y, here).or(Some(PAPER[fold]))
    });
    // Fists around the edges.
    for side in [0, 1] {
        if (side == 1 && (OUT..IN).contains(&t)) || (0.8..4.27).contains(&t) {
            let palm = stage.palm(side);
            let body = stage.palette.body & 0xFF_FFFF;
            stage.brush.bar(palm.x - 5.0, palm.y - 5.0, 10, 10, body);
        }
    }
}

fn chest(b: &mut Brush<'_>, t: f64) {
    let rise = sample(t, RISE);
    if rise < 0.03 {
        return;
    }
    let y = (FLOOR + 36.0 * (1.0 - rise)).round();
    let lid = px(ajar(t));
    let mut cut = |x: f64, up: i32, w: i32, h: i32, rgb: u32| {
        let top = y - f64::from(up);
        let h = h.min(px(FLOOR - top));
        if h > 0 {
            b.bar(MIDDLE + x, top, w, h, rgb);
        }
    };
    // Shot up too high it gets taller, it does not leave the ground.
    let raised = px(FLOOR - y).max(0);
    cut(-30.0, 22, 60, 22 + raised, 0x9A6236);
    cut(-30.0, 22, 60, 4, 0x7A4A2C);
    cut(-30.0, 2 - raised, 60, 2, 0x6B3F22);
    if lid > 0 {
        cut(-28.0, 23 + lid, 56, 2 + lid, GOLD[1]);
    }
    cut(-30.0, 36 + lid, 60, 14, 0xB97A45);
    cut(-30.0, 36 + lid, 60, 4, 0xD9A06A);
    for x in [-25.0, 19.0] {
        cut(x, 22, 6, 22 + raised, GOLD[0]);
        cut(x, 36 + lid, 6, 14, GOLD[0]);
    }
    cut(-5.0, 27, 10, 10, GOLD[0]);
    cut(-1.0, 24, 2, 4, 0x5A4320);
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // The cross, stroke by stroke.
    if (0.6..5.26).contains(&t) {
        for (k, lean) in [(0.0, 4.0), (1.0, -4.0)] {
            let u = ((t - 0.6 - 0.1 * k) / 0.1).clamp(0.0, 1.0);
            if u > 0.0 {
                let from = Vec2::new(MIDDLE - 17.0, 209.0 - lean);
                let to = Vec2::new(from.x + 34.0 * u, from.y + 2.0 * lean * u);
                stage.brush.line(from, to, 4, INK);
            }
        }
    }
    chest(stage.brush, t);
    if (0.24..OUT).contains(&t) || (IN..4.66).contains(&t) {
        paper(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (OUT..IN).contains(&t) {
        paper(stage);
    }
    let b = &mut *stage.brush;
    b.soil(MIDDLE, FLOOR, (t - 5.2) / 0.4, 60.0, 10);
    b.soil(MIDDLE, FLOOR, (t - 6.46) / 0.3, 50.0, 6);
    for i in 0..12 {
        if let Some(u) = life(t, 5.42 + 0.06 * i as f64, 0.75) {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let x = MIDDLE + side * (24.0 + 70.0 * (0.3 + 0.7 * chance(i, 0)) * u);
            let y = 178.0 - (60.0 + 60.0 * chance(i, 1)) * 2.2 * u * (1.0 - u) + 36.0 * u * u;
            let y = y.min(FLOOR - 5.0);
            let w = 2 * px(5.0 * (t * 9.0 + i as f64).cos().abs()).max(1);
            let left = x - f64::from(w / 2);
            b.bar(left, y - 5.0, w, 10, GOLD[0]);
            b.bar(left, y - 5.0, (w / 3).max(2), 10, GOLD[1]);
        }
    }
    b.bang(head.x, head.y - 6.0, pop(t, 4.86, 5.18), ALARM);
    let size = pop(t, 3.42, 3.74);
    let ask = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]).sign();
    b.art(head.x, head.y - 14.0, &ask.size(size, size));
}
