//! Scene 34, growing a plant: it grows only while nobody is looking.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, pop, Art, Colors, ALARM, QUESTION, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 34,
    pose,
    holds: |t| [false, (0.36..0.5).contains(&t) || (1.26..2.3).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(2.2, 0.0, Both), (2.5, -8.0, Both), (6.4, -8.0, Both), (6.9, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.3, 0.94, Both), (0.5, 1.04, Both), (0.7, 1.0, Both),
        (1.3, 1.0, Both), (1.55, 0.97, Both), (2.2, 1.0, Both), (2.6, 0.9, Both),
        (2.8, 0.92, Both), (2.9, 1.0, Both), (3.2, 0.96, Both), (3.6, 0.93, Both),
        (3.72, 1.0, Both), (4.05, 1.0, Both), (4.14, 1.12, Out), (4.4, 1.05, Both),
        (4.55, 0.9, Both), (5.15, 0.88, Both), (5.3, 1.04, Over), (5.5, 0.94, Both),
        (5.7, 0.86, Both), (5.86, 0.92, Both), (6.5, 1.0, Both), (6.95, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.32, -0.1, Both), (0.5, 0.1, In), (0.75, 0.0, Both),
        (1.35, 0.0, Both), (1.55, 0.09, Both), (2.1, 0.09, Both), (2.3, 0.0, Both),
        (2.6, 0.2, Both), (2.84, 0.2, Both), (2.94, -0.12, Out), (3.1, -0.1, Both),
        (3.24, 0.14, Over), (3.66, 0.19, Both), (3.78, -0.16, Out), (3.96, -0.14, Both),
        (4.1, 0.04, Over), (4.4, 0.0, Both), (5.2, 0.0, Both), (5.35, -0.06, Both),
        (5.7, -0.09, Both), (6.4, 0.0, Both)],
    up: [
        &[(0.5, 0.0, Both), (4.05, 0.75, Both), (4.14, 14.25, Out), (4.4, 5.25, Both),
            (4.56, 5.0, Both), (5.12, 5.0, Both), (5.24, 12.75, Both), (5.6, 2.25, Both),
            (6.6, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.3, -3.75, Both), (0.5, 15.75, In), (0.7, 11.25, Both),
            (0.95, 0.0, Both), (1.05, -3.75, Both), (1.3, 15.75, Over), (2.2, 15.75, Both),
            (2.4, -2.25, Both), (2.6, 0.0, Both), (3.2, 0.0, Both), (4.05, 0.75, Both),
            (4.14, 14.25, Out), (4.4, 5.25, Both), (4.56, 5.0, Both), (5.12, 5.0, Both),
            (5.24, 12.75, Both), (5.6, 2.25, Both), (6.6, 0.0, Both)],
    ],
    over: [
        &[(4.38, 0.0, Both), (4.54, 23.0, Both), (5.12, 23.0, Both), (5.24, 0.0, Both)],
        &[(4.38, 0.0, Both), (4.54, 23.0, Both), (4.86, 23.0, Both), (4.92, 18.0, Both),
            (5.02, 18.0, Both), (5.06, 23.0, Both), (5.12, 23.0, Both), (5.24, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.05, 1.0, Both), (0.18, 0.3, Both), (0.34, 1.0, Over), (0.95, 1.0, Both),
            (1.08, 0.3, Both), (1.16, 0.3, Both), (1.32, 1.3, Over), (2.2, 1.3, Both),
            (2.38, 0.3, Both), (2.46, 0.3, Both), (2.6, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 3.5, Both), (0.5, 4.5, Both), (2.84, 5.5, Both),
            (2.92, -5.5, Out), (3.12, -5.5, Both), (3.2, 5.5, Out), (3.68, 5.5, Both),
            (3.76, -5.5, Out), (4.0, -5.5, Both), (4.08, 5.5, Out), (4.4, 5.0, Both),
            (4.56, 0.0, Both), (5.2, 0.0, Both), (5.3, 4.5, Both), (5.6, 2.5, Both),
            (5.75, 1.0, Both), (6.6, 1.0, Both), (6.95, 0.0, Both)],
        &[(0.5, 0.0, Both), (0.68, -4.0, Both), (0.86, 2.4, Both), (2.2, 2.8, Both),
            (2.84, 4.0, Both), (2.9, -1.2, Both), (3.12, -1.2, Both), (3.2, 3.2, Both),
            (3.68, 3.2, Both), (3.76, -1.2, Both), (4.0, -1.2, Both), (4.08, -0.8, Both),
            (4.4, -0.8, Both), (5.2, 0.0, Both), (5.32, -4.8, Out), (5.8, -5.2, Both),
            (6.5, -4.8, Both), (6.8, 1.6, Both), (7.0, 0.0, Both)],
    ],
    open: &[(4.04, 1.0, Both), (4.12, 1.35, Out), (4.4, 1.3, Both), (4.5, 1.0, Both),
        (5.2, 1.0, Both), (5.3, 1.35, Out), (5.6, 1.3, Both), (5.8, 1.0, Both),
        (6.74, 1.0, Both), (6.8, 1.3, Both), (6.95, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.42, Flat, Flat), (3.74, Dot, Dot), (4.5, Squeeze, Squeeze),
        (5.18, Dot, Dot), (5.86, Happy, Happy), (6.76, Dot, Dot)],
    blinks: &[1.0, 2.4, 2.68, 6.9],
    ..Tracks::REST
};
#[rustfmt::skip]
const HEIGHT: &[Key] = &[(2.92, 0.0, Both), (3.06, 13.0, Over), (3.84, 13.0, Both),
    (4.02, 46.0, Over), (4.74, 46.0, Both), (5.2, 118.0, Over), (6.46, 118.0, Both),
    (6.56, 122.0, Both), (6.84, 0.0, In)];
#[rustfmt::skip]
const LEAVES: &[Key] = &[(2.94, 0.0, Both), (3.08, 0.5, Over), (3.86, 0.5, Both),
    (4.04, 0.9, Over), (4.76, 0.9, Both), (5.1, 1.25, Both)];
#[rustfmt::skip]
const FLOWER: &[Key] = &[(4.9, 0.0, Both), (5.24, 1.0, Over), (6.42, 1.0, Both),
    (6.5, 1.1, Both), (6.68, 0.0, In)];
#[rustfmt::skip]
const BEND: &[Key] = &[(4.74, 0.0, Both), (5.3, 14.0, Both), (5.42, 14.0, Both),
    (5.72, 58.0, Over), (6.5, 56.0, Both), (6.7, 0.0, Both)];
#[rustfmt::skip]
const POUR: &[Key] = &[(1.4, 0.0, Both), (1.56, -0.62, Over), (2.05, -0.62, Both),
    (2.2, 0.0, Both)];
const FLOOR: f64 = 216.0;
const PLACE: f64 = 208.0;
const STEM: u32 = 0x3F9A50;
const CAN: [&str; 9] = [
    "...HHHHHH.......",
    "..HH....HH......",
    "..H......H....SS",
    ".BBBBBBBBB...SS.",
    ".BLLBBBBBB..SS..",
    ".BLBBBBBBBBSS...",
    ".BBBBBBBBBSS....",
    ".BBBBBBBBB......",
    ".DDDDDDDDD......",
];
const TIN: Colors = &[
    (b'H', 0x3F6E96),
    (b'B', 0x5C9CC8),
    (b'L', 0xA9D8F0),
    (b'D', 0x3F6E96),
    (b'S', 0x3F6E96),
];
const LEAF: [&str; 5] = ["..GGGG..", ".GLLGGGG", "GLLGGGGG", "GGGGGGG.", "DDDDD..."];
const GREEN: Colors = &[(b'G', 0x57B560), (b'L', 0x9BE08F), (b'D', 0x2F7A45)];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[(2.18, 2.52), (6.38, 6.92)]);
    act.pose()
}

fn sunflower(b: &mut Brush<'_>, at: Vec2, size: f64, t: f64) {
    if size < 0.1 {
        return;
    }
    let r = 19.0 * size;
    for i in 0..10 {
        let angle = f64::from(i) * TAU / 10.0 + 0.12 * (t * 3.0).sin();
        let rgb = if i % 2 == 1 { 0xF6B23C } else { 0xFFD24A };
        b.disc(
            at.x + r * angle.cos(),
            at.y + r * angle.sin(),
            6.5 * size,
            rgb,
        );
    }
    b.disc(at.x, at.y, r * 0.82, 0x7A4A2C);
    b.disc(at.x, at.y, r * 0.6, 0xB98552);
    if size > 0.9 {
        // It has the same eyes and looks back.
        for side in [-7.0, 7.0] {
            b.bar(at.x + side - 6.0, at.y - 3.0, 4, 8, 0x1B1B1B);
        }
    }
}

fn plant(b: &mut Brush<'_>, t: f64) {
    let bed = sample(
        t,
        &[
            (0.86, 0.0, Both),
            (0.98, 1.0, Over),
            (6.8, 1.0, Both),
            (6.92, 0.0, Both),
        ],
    );
    for (x, r) in [(-8.0, 5.0), (0.0, 7.0), (8.0, 5.0)] {
        if bed > 0.05 {
            // The upper half of a heap.
            b.shape(PLACE + x, FLOOR, r * bed, 0.0, |u, v| {
                (v > 0.0 && u.hypot(v * 1.1) < r * bed).then_some(0x8A5C3C)
            });
        }
    }
    let h = sample(t, HEIGHT);
    if h < 3.0 {
        return;
    }
    let bend = sample(t, BEND);
    let on = |u: f64| {
        let sway = 2.0 * (t * 2.2 + u * 2.0).sin() * u;
        let y = FLOOR - 4.0 - h * u * (1.0 - 0.12 * bend / 58.0 * u);
        Vec2::new(PLACE - bend * u * u + sway, y)
    };
    b.line(on(0.0), on(0.0), 4, STEM);
    let n = (h / 6.0).ceil() as i32;
    for i in 0..n {
        let u = |i: i32| f64::from(i) / f64::from(n);
        b.line(on(u(i)), on(u(i + 1)), 4, STEM);
    }
    // Everything shrinks back into the ground at the end.
    let size = sample(t, LEAVES).min(h / if t < 6.0 { 10.0 } else { 80.0 });
    let leaves: &[(f64, bool)] = if h < 60.0 {
        &[(0.95, false), (0.95, true)]
    } else {
        &[(0.3, false), (0.42, true), (0.62, false)]
    };
    for &(u, back) in leaves {
        let (at, side) = (on(u), if back { -1.0 } else { 1.0 });
        let leaf = Art::new(&LEAF, GREEN).col(if back { 8.0 } else { 0.0 });
        let leaf = leaf.row(4.0).flip(back).turn(0.25 * side);
        b.art(at.x + 2.0 * side, at.y, &leaf.size(size, size));
    }
    sunflower(b, on(1.0), sample(t, FLOWER), t);
}

/// Hangs on the hand by its handle; from behind the back and to it again.
fn can(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    let back = 1.0 - Out.at(part(t, 1.06, 1.24)) + In.at(part(t, 2.3, 2.46));
    // Tipped it hangs on the back of the handle, clear of the body.
    let turn = sample(t, POUR);
    let art = Art::new(&CAN, TIN).col(5.0 + 4.5 * turn).row(1.0);
    let art = art.size(1.4, 1.4).turn(turn);
    stage
        .brush
        .art(hand.x + 6.0 - 44.0 * back, hand.y - 12.0 * back, &art);
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (1.06..1.24).contains(&t) || (2.3..2.46).contains(&t) {
        can(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    plant(stage.brush, t);
    let hand = stage.palm(1);
    if (0.3..0.86).contains(&t) {
        let u = part(t, 0.5, 0.86);
        let from = Vec2::new(hand.x + 4.0, hand.y - 5.0);
        let x = from.x + (PLACE - from.x) * u;
        let y = from.y + (FLOOR - 4.0 - from.y) * u - 150.0 * u * (1.0 - u);
        let seed = ["SS.", "SSS", ".SS"];
        stage
            .brush
            .art(x, y, &Art::new(&seed, &[(b'S', 0xC08A50)]).size(1.5, 1.5));
        if t < 0.5 {
            stage.arm(1);
        }
    }
    if (1.24..2.3).contains(&t) {
        can(stage);
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    for i in 0..16 {
        if let Some(u) = life(t, 1.54 + 0.034 * i as f64, 0.26) {
            let x = 211.0 + 5.0 * chance(i, 0) + 3.0 * u;
            let rgb = if i % 3 > 0 { 0x5CB4E6 } else { 0xA9D8F0 };
            b.bar(x, 187.0 + 24.0 * u * u, 2, 4, rgb);
        }
    }
    // Earth flies up with every jump of the plant.
    for (from, width, n) in [
        (0.84, 14.0, 4),
        (2.94, 18.0, 5),
        (3.86, 18.0, 5),
        (4.86, 18.0, 5),
        (6.8, 26.0, 7),
    ] {
        b.soil(PLACE, FLOOR, (t - from) / 0.3, width, n);
    }
    for i in 0..2 {
        let k = f64::from(i);
        if let Some(u) = life(t, 5.8 + 0.22 * k, 0.7) {
            let x = head.x - 34.0 - 12.0 * k + 5.0 * (u * 6.0).sin();
            let color = [(b'X', if i == 1 { ALARM } else { 0xF58AA0 })];
            b.art(x, head.y - 2.0 - 34.0 * u, &Art::new(&TINY_HEART, &color));
        }
    }
    let size = pop(t, 3.28, 3.66);
    let ask = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]).sign();
    b.art(head.x + 44.0, 140.0, &ask.size(size, size));
}
