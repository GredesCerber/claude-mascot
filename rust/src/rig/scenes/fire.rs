//! Scene 33, calm in the fire: tea while everything burns, one look, and the
//! fire thinks better of it.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{sample, Ease, Key};
use std::f64::consts::PI;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 33,
    pose: |t| Act::at(t, &ACT).pose(),
    holds: |t| [false, (0.8..6.6).contains(&t)],
    behind,
    mid: |stage| {
        if (0.8..=6.62).contains(&stage.t) {
            mug(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.2,
    sq: &[(0.2, 1.0, Both), (0.4, 0.94, Both), (0.7, 1.03, Both), (0.9, 1.0, Both),
        (1.9, 1.0, Both), (2.3, 0.97, Both), (3.0, 0.97, Both), (3.2, 1.05, Both),
        (3.5, 1.0, Both), (4.05, 1.0, Both), (4.35, 0.96, Both), (4.8, 0.97, Both),
        (5.0, 1.0, Both), (6.0, 1.0, Both), (6.15, 1.05, Both), (6.35, 0.98, Both),
        (6.6, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.4, -0.05, Both), (0.7, 0.06, Both), (1.0, 0.0, Both),
        (2.0, 0.0, Both), (2.3, -0.07, Both), (2.95, -0.08, Both), (3.2, 0.0, Both),
        (4.05, 0.0, Both), (4.3, -0.08, Both), (4.75, -0.08, Both), (5.0, 0.0, Both),
        (6.3, 0.0, Both), (6.5, 0.05, Both), (6.8, 0.0, Both)],
    up: [
        &[],
        &[(0.2, 0.0, Both), (0.4, -5.25, Both), (0.75, 0.75, Over), (1.1, -12.0, Both),
            (2.0, -12.0, Both), (2.25, -4.5, Both), (2.95, -4.5, Both), (3.15, -12.75, Both),
            (4.05, -12.0, Both), (4.3, -4.5, Both), (4.75, -4.5, Both), (4.95, -12.75, Both),
            (6.3, -12.0, Both), (6.55, 0.75, Both), (6.75, -5.25, Both), (7.0, 0.0, Both)],
    ],
    over: [
        &[],
        &[(0.85, 0.0, Both), (1.1, 14.0, Both), (2.0, 14.0, Both), (2.25, 22.0, Both),
            (2.95, 22.0, Both), (3.15, 14.0, Both), (4.05, 14.0, Both), (4.3, 22.0, Both),
            (4.75, 22.0, Both), (4.95, 14.0, Both), (6.3, 14.0, Both), (6.5, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.2, 1.0, Both), (0.42, 0.3, Both), (0.52, 0.3, Both), (0.75, 1.3, Over),
            (1.0, 1.0, Both), (6.4, 1.0, Both), (6.52, 1.3, Both), (6.76, 0.3, Both),
            (6.85, 0.3, Both), (7.02, 1.0, Both)],
    ],
    look: [
        &[(0.12, 0.0, Both), (0.24, 3.5, Both), (0.8, 3.5, Both), (1.0, 0.0, Both),
            (1.45, 0.0, Both), (5.1, 0.0, Both), (5.2, -6.0, Out), (5.5, -6.0, Both),
            (5.6, 6.0, Both), (5.9, 6.0, Both), (6.05, 0.0, Both)],
        &[(0.8, 0.0, Both), (1.0, 2.4, Both), (1.4, 1.6, Both), (3.2, 0.0, Both),
            (5.2, -0.4, Both), (6.0, 0.0, Both)],
    ],
    open: &[(1.95, 1.0, Both), (2.1, 0.0, Both), (3.12, 0.0, Both), (3.2, 1.0, Both),
        (4.0, 1.0, Both), (4.12, 0.0, Both), (5.1, 0.0, Both), (5.18, 1.2, Over),
        (5.95, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.15, Flat, Flat), (5.14, Dot, Dot), (6.02, Happy, Happy),
        (6.42, Dot, Dot)],
    blinks: &[1.1, 3.6, 5.55, 6.9],
    ..Tracks::REST
};
#[rustfmt::skip]
const TILT: &[Key] = &[(2.0, 0.0, Both), (2.25, 0.45, Both), (2.95, 0.45, Both), (3.15, 0.0, Both),
    (4.05, 0.0, Both), (4.3, 0.55, Both), (4.75, 0.55, Both), (4.95, 0.0, Both)];

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
/// The look, and the end of the fire.
const LOOK: f64 = 5.2;
const OUT: f64 = 5.72;

/// Place, height, width, start, and whether it burns in front of the pet.
type Flame = (f64, f64, f64, f64, bool);
const FLAMES: [Flame; 14] = [
    (66.0, 92.0, 17.0, 1.3, false),
    (36.0, 62.0, 15.0, 1.75, false),
    (94.0, 66.0, 14.0, 2.1, false),
    (216.0, 84.0, 17.0, 2.4, false),
    (188.0, 66.0, 14.0, 2.75, false),
    (244.0, 58.0, 15.0, 3.0, false),
    (124.0, 96.0, 17.0, 3.35, false),
    (160.0, 104.0, 18.0, 3.6, false),
    (52.0, 34.0, 11.0, 2.0, true),
    (84.0, 24.0, 9.0, 2.9, true),
    (232.0, 34.0, 11.0, 2.7, true),
    (200.0, 26.0, 9.0, 3.3, true),
    (110.0, 16.0, 8.0, 3.9, true),
    (176.0, 18.0, 8.0, 4.0, true),
];
const RED: u32 = 0xEE5A2E;
const ORANGE: u32 = 0xF9A03A;

const MUG: [&str; 8] = [
    "DBBBBBBD...",
    "DDDDDDDDDD.",
    "DHDDDDDD.DD",
    "DHDWWWDD.DD",
    "DHDWWWDD.DD",
    "DHDDDDDDDD.",
    "DDDDDDDD...",
    ".DDDDDD....",
];
const CHINA: Colors = &[
    (b'D', 0x3F6E96),
    (b'H', 0x86B4D6),
    (b'B', 0x5A3422),
    (b'W', 0xF6F1E7),
];

/// One tongue of fire: three flat layers with a belly, the tip whips around.
fn tongue(b: &mut Brush<'_>, x: f64, h: f64, w: f64, t: f64, seed: f64) {
    if h < 3.0 {
        return;
    }
    for (color, tall, wide) in [
        (RED, 1.0, 1.0),
        (ORANGE, 0.74, 0.72),
        (0xFFE07A, 0.46, 0.42),
    ] {
        let flicker = 1.0 + 0.1 * (t * 13.0 + seed * 5.0).sin() + 0.06 * (t * 23.0 + seed).sin();
        let rows = (h * tall * flicker / 2.0) as i32;
        for j in 0..rows {
            let v = f64::from(j) / f64::from(rows);
            let belly = 0.72 + 0.4 * (PI * (v * 1.7 + 0.12).min(1.0)).sin();
            let width = w * wide * (1.0 - v.powf(1.5)) * belly;
            let whip = (v * 4.2 - t * 9.0 + seed * 2.3).sin() * v * w * 0.42;
            let half = px(width / 2.0).max(1);
            let full = if width > 1.4 { 4 * half } else { 2 };
            b.bar(
                grid(x + whip) - f64::from(2 * half),
                FLOOR - 2.0 - f64::from(2 * j),
                full,
                2,
                color,
            );
        }
    }
}

fn fire(b: &mut Brush<'_>, t: f64, near: bool) {
    for (i, (x, h, w, from, before)) in FLAMES.into_iter().enumerate() {
        if before != near {
            continue;
        }
        let out = OUT + 0.25 * chance(i, 0);
        let grown = sample(
            t,
            &[
                (from, 0.0, Both),
                (from + 0.5, 0.55, Over),
                (4.40, 1.0, Both),
                (LOOK, 1.0, Both),
                (5.34, 0.5, Out),
                (5.44, 0.62, Both),
                (out, 0.5, Both),
                (out + 0.16, 0.0, In),
            ],
        );
        // It shrinks back from the look and trembles.
        let away = 6.0 * (x - CENTER).signum() * sample(t, &[(LOOK, 0.0, Both), (5.36, 1.0, Out)]);
        let fear = if (5.36..out).contains(&t) {
            f64::from(px((t * 80.0).sin()))
        } else {
            0.0
        };
        let wide = w * (0.5 + grown).min(1.0);
        tongue(b, x + away + fear, h * grown, wide, t, i as f64);
        let smoke = Puff {
            r: 8.0,
            n: 3,
            rise: 16.0,
            seed: i,
            ..Puff::SMOKE
        };
        b.puff(x + away, FLOOR - 8.0, (t - out - 0.12) / 0.55, &smoke);
    }
}

fn mug(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    // From behind the back into the hand, over to the mouth, and back.
    let side = sample(
        t,
        &[
            (0.46, -16.0, Both),
            (0.60, 12.0, Out),
            (0.95, 12.0, Both),
            (1.12, -12.0, Both),
            (6.40, -12.0, Both),
            (6.56, 12.0, Both),
            (6.68, 12.0, Both),
            (6.84, -16.0, In),
        ],
    );
    let outside = !(1.04..6.48).contains(&t);
    let (x, y, tilt) = (hand.x + side, hand.y - 2.0, sample(t, TILT));
    let b = &mut *stage.brush;
    let art = Art::new(&MUG, CHINA).col(5.0).turn(tilt).flip(outside);
    b.art(x, y, &art);
    if tilt < 0.1 && ((1.1..4.9).contains(&t) || (5.9..6.3).contains(&t)) {
        for i in 0..2 {
            let rise = (t * 0.7 + f64::from(i) / 2.0).fract();
            for j in (0..3).filter(|_| rise < 0.85) {
                let y = y - 12.0 - 16.0 * rise - f64::from(2 * j);
                let drift = f64::from(px((y * 0.35 + t * 2.0).sin()) * 2);
                let color = Puff::SMOKE.colors[if j > 0 { 2 } else { 0 }];
                b.bar(x - 4.0 + f64::from(6 * i) + drift, y, 2, 2, color);
            }
        }
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    fire(stage.brush, stage.t, false);
    if (0.46..0.8).contains(&stage.t) || (6.62..6.86).contains(&stage.t) {
        mug(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.6..6.86).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    fire(b, t, true);
    if let Some(u) = life(t, 0.85, 0.5) {
        // One ember starts it.
        let (x, y) = (74.0 * u, 176.0 - 60.0 * u * (1.0 - u) + 38.0 * u * u);
        b.bar(x - 6.0, y, 4, 4, ORANGE);
        b.bar(x - 14.0, y - 2.0 - 2.0 * u * u, 4, 2, RED);
    }
    for i in 0..34 {
        let length = 0.9 + 0.5 * chance(i, 0);
        if let Some(u) = life(t, 1.6 + 0.11 * i as f64, length).filter(|_| t < 5.9) {
            let x = 24.0 + 236.0 * chance(i, 2) + 8.0 * (u * 7.0 + i as f64).sin();
            let y = 178.0 - 130.0 * u * (0.5 + 0.5 * chance(i, 3));
            let size = if u < 0.4 { 4 } else { 2 };
            b.bar(x, y, size, size, [ORANGE, RED][i % 2]);
        }
    }
}
