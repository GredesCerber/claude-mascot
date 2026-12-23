//! Scene 72, welcome sign: tired of waving, and the picture helps out.
use super::cast::{Act, Mood, Tracks};
use super::paint::{grid, Puff};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Out, Over, Ring};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 72,
    pose,
    // The post, and the palm that is slapped.
    holds: |t| [false, (0.56..0.8).contains(&t) || (4.56..4.68).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.3,
    x: &[(0.3, 0.0, Both), (0.5, 8.0, Both), (0.84, 8.0, Both), (1.1, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.34, 0.9, Both), (0.56, 1.06, Both), (0.7, 1.08, Both),
        (0.8, 0.84, In), (1.0, 1.03, Both), (1.2, 1.0, Both), (2.0, 0.98, Both),
        (2.34, 0.86, Both), (2.95, 0.87, Both), (3.3, 1.06, Over), (3.7, 1.0, Both),
        (4.4, 0.9, Both), (4.56, 1.1, Out), (4.7, 0.92, Both), (4.8, 1.06, Both),
        (5.0, 0.94, Both), (5.2, 1.0, Both), (6.0, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.34, -0.1, Both), (0.58, 0.1, Both), (0.8, 0.05, Both),
        (1.0, 0.0, Both), (1.1, -0.07, Both), (1.3, 0.05, Both), (1.5, -0.07, Both),
        (1.7, 0.05, Both), (1.9, -0.06, Both), (2.2, 0.0, Both), (2.4, 0.06, Both),
        (2.95, 0.05, Both), (3.2, -0.12, Over), (3.6, -0.04, Both), (4.1, 0.0, Both),
        (4.4, -0.12, Both), (4.56, 0.1, In), (4.8, 0.0, Both), (5.6, 0.0, Both)],
    out: [
        &[(1.0, 0.0, Both), (1.14, 0.72, Both), (1.34, 3.42, Both), (1.54, 0.72, Both),
            (1.74, 3.42, Both), (1.94, 0.72, Both), (2.2, 0.0, Both)],
        &[(4.4, 0.0, Both), (4.56, 3.87, Both), (4.72, 1.62, Both), (5.6, 1.62, Both),
            (5.9, 0.0, Both)],
    ],
    up: [
        &[(0.98, 0.0, Both), (1.14, 27.0, Both), (1.34, 15.0, Both), (1.54, 27.0, Both),
            (1.74, 15.0, Both), (1.94, 27.0, Both), (2.14, 12.75, Both), (2.4, -6.75, Both),
            (3.0, -6.75, Both), (3.2, 12.75, Out), (3.6, 3.75, Both), (4.0, 0.0, Both),
            (4.56, -2.25, Both), (4.72, 14.25, Both), (4.95, 12.75, Both), (5.1, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.34, -3.75, Both), (0.8, 0.0, Both), (2.2, 0.0, Both),
            (2.4, -5.25, Both), (3.0, -5.25, Both), (3.2, 9.75, Out), (3.6, 0.0, Both),
            (4.16, 0.0, Both), (4.4, -0.75, Both), (4.56, 32.25, In), (4.72, 26.25, Both),
            (5.0, 27.75, Both), (5.13, 17.25, Both), (5.26, 27.75, Both), (5.39, 17.25, Both),
            (5.52, 27.75, Both), (5.75, 17.25, Both), (6.0, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.1, 1.0, Both), (0.28, 0.3, Both), (0.4, 0.3, Both), (0.52, 1.0, Both)],
    ],
    look: [
        &[(0.15, 0.0, Both), (0.3, 4.0, Both), (0.95, 4.0, Both), (1.05, 0.0, Both),
            (2.0, 0.0, Both), (2.1, -5.0, Both), (2.24, -5.0, Both), (2.36, 0.0, Both),
            (2.9, 0.0, Both), (3.02, 5.5, Out), (5.6, 5.0, Both), (5.9, 0.0, Both)],
        &[(0.45, 0.0, Both), (0.6, -3.2, Both), (0.9, -1.2, Both), (1.05, 0.0, Both),
            (2.36, 3.2, Both), (2.9, 3.2, Both), (3.02, -4.0, Out), (4.7, -4.0, Both),
            (5.4, -3.6, Both), (5.65, 3.2, Both), (5.8, 3.2, Both), (6.0, 0.0, Both)],
    ],
    open: &[(2.2, 1.0, Both), (2.4, 0.6, Both), (2.9, 0.6, Both), (3.0, 1.35, Out),
        (3.5, 1.35, Both), (3.7, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.08, Happy, Happy), (1.98, Dot, Dot), (3.78, Happy, Happy),
        (4.4, Dot, Dot), (4.56, Squeeze, Squeeze), (4.72, Happy, Happy), (5.6, Dot, Dot)],
    blinks: &[0.9, 2.62, 6.1],
    ..Tracks::REST
};
#[rustfmt::skip]
const RISE: &[Key] = &[(0.28, 0.0, Both), (0.6, 1.0, Over)];
#[rustfmt::skip]
const PLACE: &[Key] = &[(0.56, 0.0, Both), (0.68, -12.0, Out), (0.8, 6.0, In), (5.3, 6.0, Both),
    (5.4, 0.0, Out), (5.72, 130.0, In)];
#[rustfmt::skip]
const TILT: &[Key] = &[(0.8, 0.0, Both), (0.84, 0.1, Out), (1.2, 0.0, Ring), (4.18, 0.0, Both),
    (4.4, -0.12, Both), (4.56, 0.34, In), (4.72, 0.26, Both), (5.1, 0.0, Over)];
#[rustfmt::skip]
const WAVE: &[Key] = &[(2.62, 0.0, Both), (2.8, 0.16, Both), (3.0, 0.0, Both),
    (3.12, 0.5, Both), (3.32, -0.4, Both), (3.52, 0.5, Both), (3.72, -0.4, Both),
    (3.92, 0.4, Both), (4.15, 0.0, Both), (5.02, 0.0, Both), (5.12, 0.45, Both),
    (5.24, -0.35, Both), (5.36, 0.45, Both), (5.48, -0.35, Both), (5.6, 0.3, Both)];
#[rustfmt::skip]
const SIZE: &[Key] = &[(4.4, 1.0, Both), (4.56, 1.25, Both), (4.8, 1.0, Over)];
const FLOOR: f64 = 216.0;
const POST: f64 = 206.0;
const TEAL: [u32; 3] = [0x3BAF93, 0x7FDCC4, 0x2A8A74];
const PALM: [&str; 12] = [
    "....YY.YY.....",
    ".YY.YY.YY.YY..",
    ".YY.YY.YY.YY..",
    ".YY.YY.YY.YY..",
    ".YY.YY.YY.YY..",
    ".YYYYYYYYYY...",
    ".YYYYYYYYYY.YY",
    ".YYYYYYYYYYYYY",
    ".YYYYYYYYYYYY.",
    "..YYYYYYYYYY..",
    "...YYYYYYYY...",
    "....YYYYYY....",
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.8, 0.96, 8.0), (4.72, 4.95, 9.0)]);
    act.steps(&[(0.28, 0.52), (0.94, 1.12)]);
    let hold = [
        (0.42, 0.0, Both),
        (0.54, 1.0, Both),
        (0.78, 1.0, Both),
        (0.84, 0.0, Both),
    ];
    let y = 178.0 + 0.8 * sample(t, PLACE).min(8.0);
    act.touch(1, Vec2::new(POST - 4.0, y), sample(t, &hold));
    act.pose()
}

/// The whole sign: `x` off the post, `up` over its foot.
fn cell(x: f64, up: f64, wave: f64, size: f64) -> Option<u32> {
    // The painted palm bends over its wrist, row by row: turned, a thing this
    // small would lose its fingers.
    let (u, v) = (x / size, (up - 61.0) / size);
    let u = u + grid(v * wave);
    let (column, row) = (u / 2.0 + 7.0, 12.0 - v / 2.0);
    let on_board = x.abs() < 25.0 && (52.0..96.0).contains(&up);
    if column >= 0.0 && (0.0..12.0).contains(&row) && on_board {
        let row = PALM[row as usize].as_bytes();
        if row.get(column as usize) == Some(&b'Y') {
            return Some(0xFFF0D2);
        }
    }
    match up {
        _ if on_board => Some(TEAL[usize::from(up >= 94.0)]),
        _ if x.abs() < 27.0 && (50.0..98.0).contains(&up) => Some(TEAL[2]),
        _ if (-4.0..2.0).contains(&x) && (-6.0..50.0).contains(&up) => {
            Some(if x < -2.0 { 0xC99A6A } else { 0xA9784A })
        }
        _ => None,
    }
}

fn sign(b: &mut Brush<'_>, t: f64) {
    let rise = sample(t, RISE);
    let x = 146.0 + (POST - 146.0) * rise;
    let y = FLOOR + sample(t, PLACE) + 62.0 * (1.0 - rise);
    let turn = sample(t, TILT) - 0.3 * (1.0 - rise);
    let (wave, size) = (sample(t, WAVE), sample(t, SIZE));
    b.shape(x, y, 104.0, turn, |x, up| cell(x, up, wave, size));
}

fn behind(stage: &mut Stage<'_, '_>) {
    if (0.28..0.44).contains(&stage.t) {
        sign(stage.brush, stage.t);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (0.44..5.74).contains(&t) {
        sign(stage.brush, t);
        if t < 0.86 || (4.3..4.8).contains(&t) {
            stage.arm(1);
        }
    }
    let slap = stage.palm(1);
    let b = &mut *stage.brush;
    b.soil(POST, FLOOR, (t - 0.8) / 0.3, 20.0, 6);
    b.soil(POST, FLOOR, (t - 5.42) / 0.4, 18.0, 6);
    if (4.56..4.72).contains(&t) {
        let r = if t > 4.6 { 15.0 } else { 20.0 };
        b.burst(
            slap.x + 6.0,
            slap.y - 8.0,
            r,
            8.0,
            [0xF2BC4B, 0xFFE07A, 0xFFF6CF],
        );
    }
    let tired = Puff {
        r: 7.0,
        n: 4,
        rise: 4.0,
        ..Puff::SMOKE
    };
    b.puff(head.x - 38.0, head.y + 26.0, (t - 2.3) / 0.5, &tired);
}
