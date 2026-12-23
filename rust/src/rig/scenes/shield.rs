//! Scene 6, shield: ready for the worst, and the worst is a snowflake.
use super::cast::{chance, palm, Act, Mood, Tracks};
use super::paint::{grid, life, Art};
use super::{Scene, Stage};
use crate::rig::draw::{Body, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{FRAC_PI_2, PI};

use Ease::{Both, In, Out, Over};
use Mood::{Angry, Dot, Flat, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 6,
    pose,
    holds: |t| [false, (0.6..5.5).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.6, 0.0, Both), (0.9, -10.0, Both), (1.3, -10.0, Both), (1.42, -17.0, Out),
        (1.62, -17.0, Both), (1.74, -24.0, Out), (1.9, -24.0, Both), (2.02, -31.0, Out),
        (6.3, -31.0, Both), (6.82, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.28, 0.92, Both), (0.55, 1.05, Both), (0.8, 0.96, Both),
        (1.1, 0.84, Both), (2.1, 0.84, Both), (2.3, 0.82, Both), (2.56, 1.12, Over),
        (2.82, 1.12, Both), (2.88, 0.96, Out), (3.1, 1.0, Both), (3.38, 0.92, Both),
        (3.7, 1.0, Both), (3.86, 1.0, Both), (4.0, 1.06, Out), (4.2, 0.8, Both),
        (4.7, 0.7, Both), (5.3, 0.72, Both), (5.5, 0.8, Both), (5.8, 0.84, Both),
        (6.0, 1.08, Out), (6.2, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.28, -0.08, Both), (0.55, 0.06, Both), (0.9, 0.03, Both),
        (1.15, 0.13, Both), (2.1, 0.15, Both), (2.4, 0.06, Both), (2.58, 0.14, Both),
        (2.83, 0.12, Both), (2.9, -0.24, Out), (3.2, -0.05, Both), (3.42, 0.1, Both),
        (3.5, -0.1, Both), (3.58, 0.08, Both), (3.7, 0.0, Both), (4.0, 0.0, Both),
        (4.3, 0.2, Both), (5.3, 0.22, Both), (5.6, 0.14, Both), (5.9, 0.0, Both),
        (6.1, 0.08, Both), (6.4, 0.0, Both)],
    spread: &[(0.9, 0.0, Both), (1.15, 5.0, Both), (2.2, 5.0, Both), (2.5, 2.0, Both),
        (3.8, 2.0, Both), (4.2, 8.0, Both), (5.4, 8.0, Both), (5.9, 0.0, Both)],
    up: [
        &[(1.2, 0.0, Both), (2.84, -0.75, Both), (2.92, 15.75, Out), (3.2, 0.0, Both),
            (4.0, 2.25, Both), (4.3, 3.5, Both), (5.3, 3.5, Both), (5.9, 2.25, Both),
            (6.0, 12.75, Out), (6.3, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.28, -3.75, Both), (0.58, 0.75, Over), (1.1, 0.0, Both),
            (2.4, -2.25, Both), (2.56, -11.25, Both), (2.84, -11.25, Both), (2.94, -3.75, Both),
            (3.7, -0.75, Both), (4.2, 3.75, Both), (5.4, 3.75, Both), (5.66, 0.75, Both),
            (5.9, 0.0, Both)],
    ],
    over: [
        &[(4.05, 0.0, Both), (4.3, 18.0, Both), (5.3, 18.0, Both), (5.6, 0.0, Both)],
        &[],
    ],
    arm: [
        &[],
        &[(0.1, 1.0, Both), (0.26, 0.3, Both), (0.36, 0.3, Both), (0.52, 1.1, Both),
            (5.7, 1.1, Both), (5.9, 1.0, Both)],
    ],
    look: [
        &[(0.08, 0.0, Both), (0.2, 4.0, Both), (1.0, 5.0, Both), (2.3, 5.0, Both),
            (3.0, 5.0, Both), (3.1, 0.0, Both), (3.36, 0.0, Both), (3.6, 0.0, Both),
            (3.76, 5.0, Both), (5.3, 4.0, Both), (5.6, 4.5, Both), (6.5, 5.0, Both),
            (6.7, 0.0, Both)],
        &[(1.0, 0.0, Both), (2.4, 0.0, Both), (2.56, -2.4, Both), (2.84, -2.4, Both),
            (3.0, 0.0, Both), (3.72, -0.8, Both), (4.1, -2.8, Both), (4.4, 0.0, Both),
            (5.36, -0.8, Both), (5.6, -0.8, Both), (5.98, 4.0, In), (6.22, 4.0, Both),
            (6.34, -4.6, Both), (6.5, -4.6, Both), (6.7, 0.0, Both)],
    ],
    open: &[(1.0, 1.0, Both), (2.5, 1.0, Both), (2.6, 1.2, Both), (3.6, 1.0, Both),
        (3.88, 1.0, Both), (3.98, 1.35, Out), (4.2, 1.2, Both), (5.4, 1.0, Both),
        (5.98, 1.0, Both), (6.02, 1.2, Both), (6.5, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.12, Angry, Angry), (1.28, Squeeze, Squeeze), (2.16, Dot, Dot),
        (2.84, Squeeze, Squeeze), (3.12, Dot, Dot), (3.38, Squeeze, Squeeze), (3.64, Dot, Dot),
        (4.24, Squeeze, Squeeze), (5.32, Dot, Squeeze), (5.52, Dot, Dot), (6.06, Flat, Flat),
        (6.5, Dot, Dot)],
    blinks: &[0.9, 3.28, 5.8, 6.8],
    breath: &[(3.8, 1.0, Both), (4.0, 0.0, Both), (5.4, 0.0, Both), (6.2, 1.0, Both)],
    ..Tracks::REST
};
/// Snowballs against the shield, and the one over it.
const HITS: [f64; 3] = [1.3, 1.62, 1.9];
const FACE: f64 = 2.84;
/// The flake arrives; the shield gives up.
const TOUCH: f64 = 5.56;
const CRUSH: f64 = 5.64;
const MELTS: f64 = 5.98;

const FLOOR: f64 = 216.0;
const GREEN: [u32; 2] = [0x43A867, 0x2F7F4E];
const GOLD: [u32; 2] = [0xF2BC4B, 0xE1A33A];
const SNOW: [u32; 3] = [0xF7FBFF, 0xB9CDE4, 0xC4D6EA];
const HEART: [&str; 13] = [
    "..XXXX...XXXX..",
    ".XXXXXX.XXXXXX.",
    "XXXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXXD",
    ".XXXXXXXXXXXXD.",
    "..XXXXXXXXXXD..",
    "...XXXXXXXXD...",
    "....XXXXXXD....",
    ".....XXXXD.....",
    "......XXD......",
    ".......D.......",
];
const FLAKE: [&str; 7] = [
    "..X..", "X.X.X", ".XXX.", "XXXXX", ".XXX.", "X.X.X", "..X..",
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[(0.58, 0.92), (6.3, 6.82)]);
    for hit in HITS {
        // Every ball throws it back a little.
        act.hop(&[(hit, hit + 0.13, 4.0)]);
        if t > hit {
            act.sq -= 0.1 * (-9.0 * (t - hit)).exp() * ((t - hit) * 12.0).cos().abs();
        }
    }
    if (3.4..3.64).contains(&t) {
        act.shake = 4.0 * ((t - 3.4) * 60.0).sin();
    } else if (3.9..5.3).contains(&t) {
        act.shake = 0.9 * (t * 80.0).sin();
    }
    act.pose()
}

/// A kite of 48 x 60 px on its tip.
fn kite(x: f64, up: f64) -> Option<u32> {
    if !(0.0..60.0).contains(&up) {
        return None;
    }
    let row = ((60.0 - up) / 2.0).floor() * 2.0;
    let half = if row < 30.0 {
        24.0
    } else {
        24.0 * (1.0 - ((row - 30.0) / 31.0).powf(1.8)).sqrt()
    };
    let half = grid(half).max(2.0);
    if x.abs() >= half {
        None
    } else if row < 4.0 || (half > 6.0 && x < 4.0 - half) {
        Some(GOLD[0])
    } else if half <= 6.0 || x >= half - 4.0 {
        Some(GOLD[1])
    } else {
        Some(GREEN[usize::from(x >= 0.0)])
    }
}

/// Standing with its tip on (x, y), pressed flat by `size`.
fn shield(b: &mut Brush<'_>, x: f64, y: f64, turn: f64, size: f64) {
    b.shape(x, y, 66.0, turn, |x, up| kite(x, up / size));
    if size > 0.3 {
        let up = 36.0 * size;
        let heart = [(b'X', 0xFFF6E6), (b'D', 0xDCCFB0)];
        let art = Art::new(&HEART, &heart).size(1.0, size).turn(turn);
        b.art(x - up * turn.sin(), y - up * turn.cos(), &art);
    }
}

const DRAWN: &[Key] = &[(0.3, 0.0, Both), (0.52, 1.0, Both)];

/// The tip of the shield in the hand of a pose.
fn place(hand: Vec2, t: f64) -> Vec2 {
    let k = sample(t, DRAWN);
    let x = 146.0 + (hand.x + 15.0 - 146.0) * k;
    let y = 198.0 + (hand.y + 34.0 - 198.0) * k;
    Vec2::new(x, y.min(FLOOR))
}

fn resting() -> Vec2 {
    let pose = pose(CRUSH);
    place(palm(&Body::of(&pose), &pose, 1), CRUSH)
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.3..0.48).contains(&t) {
        // Folded it fits behind the back.
        let at = place(stage.palm(1), t);
        shield(stage.brush, at.x, at.y, 0.0, 0.55 + 0.45 * sample(t, DRAWN));
    }
}

fn flake(b: &mut Brush<'_>, x: f64, y: f64) {
    let art = Art::new(&FLAKE, &[(b'X', 0x7FA8E0)]);
    b.art(x, y, &art.size(1.5, 1.5));
}

fn splash(b: &mut Brush<'_>, at: Vec2, u: f64) {
    for i in 0..12 {
        let angle = PI * (i as f64 + 0.5) / 12.0 - FRAC_PI_2;
        let x = at.x + 44.0 * angle.cos() * u;
        let y = at.y - 40.0 * angle.sin() * u * (0.6 + 0.5 * chance(i, 0)) + 56.0 * u * u;
        let r = 5.5 * (1.0 - u) + 1.0;
        if y + r < FLOOR - 2.0 {
            b.disc(x, y, r, SNOW[usize::from(i % 3 == 0)]);
        }
    }
}

/// Full in the face; then the eyes come out, then it is shaken off.
fn snow_face(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (FACE..3.66).contains(&t) {
        for i in -13..14 {
            // Shaken off a clump at a time.
            if t > 3.4 + 0.028 * f64::from((4 * ((i + 13) / 3)) % 9) {
                continue;
            }
            let k = (1.0 - (f64::from(i) / 14.0).powi(2)).sqrt();
            let x = head.x + f64::from(2 * i);
            let seed = (i + 13) as usize;
            let drip = grid(6.0 * chance(seed, 7) * k);
            let y = head.y + 15.0 + f64::from(stage.body.slope(x as i32));
            let long = grid(22.0 * k) + drip;
            let y = y - grid(11.0 * k);
            stage.brush.bar(x, y, 2, long as i32, SNOW[0]);
            stage.brush.bar(x, y + long - 2.0, 2, 2, SNOW[1]);
        }
        if t > 3.15 {
            stage.face();
        }
    }
    for i in 0..27 {
        if let Some(u) = life(t, 3.39 + 0.01 * i as f64, 0.45) {
            // Three crumbs from the place of every clump: 7 undoes the 4 above.
            let clump = 7 * (i / 3) % 9;
            let from = 2.0 * (3 * clump + i % 3) as f64 - 26.0;
            let far = 18.0 + 40.0 * chance(i, 0);
            let x = head.x + from + from.signum() * far * u;
            let y = head.y + 6.0 + 16.0 * chance(i, 2) - 24.0 * u + 72.0 * u * u;
            if y < FLOOR - 4.0 {
                stage.brush.bar(x, y, 4, 4, SNOW[usize::from(i % 3 == 0)]);
            }
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let at = if t < CRUSH {
        place(stage.palm(1), t)
    } else {
        resting()
    };
    if (0.48..CRUSH).contains(&t) {
        let rock = |hit: f64| 0.12 * (-9.0 * (t - hit)).exp() * ((t - hit) * 30.0).cos();
        let turn: f64 = HITS
            .iter()
            .filter(|&&hit| t > hit)
            .map(|&hit| rock(hit))
            .sum();
        let turn = if turn.abs() > 0.03 { turn } else { 0.0 };
        shield(
            stage.brush,
            at.x,
            at.y,
            turn,
            0.55 + 0.45 * sample(t, DRAWN),
        );
        stage.arm(1);
    } else if (CRUSH..6.7).contains(&t) {
        // Pressed into a pancake, which springs off.
        let flat = [
            (CRUSH, 0.0, Both),
            (5.96, 0.87, In),
            (6.02, 0.8, Out),
            (6.1, 0.87, In),
            (6.16, 0.87, Both),
            (6.28, 0.5, Out),
        ];
        let away = [(6.2, 0.0, Both), (6.52, 250.0, In)];
        let y = at.y + (FLOOR - at.y) * part(t, CRUSH, 5.76) - sample(t, &away);
        let size = 1.0 - sample(t, &flat);
        shield(stage.brush, at.x + 4.0, y, 0.0, size);
        if t < MELTS {
            // It sits on what it has done.
            flake(stage.brush, at.x + 4.0, y - 60.0 * size - 10.0);
        }
        if t < 5.8 {
            stage.arm(1);
        }
    }
    snow_face(stage);
    let b = &mut *stage.brush;
    for hit in [HITS[0], HITS[1], HITS[2], FACE] {
        let to = if hit < FACE {
            Vec2::new(at.x + 24.0, at.y - 36.0)
        } else {
            Vec2::new(head.x + 22.0, head.y + 16.0)
        };
        if let Some(u) = life(t, hit - 0.34, 0.34) {
            let x = 292.0 + (to.x - 292.0) * u;
            let y = 120.0 + (to.y - 120.0) * u - 60.0 * u * (1.0 - u);
            b.disc(x, y, 9.0, SNOW[2]);
            b.disc(x - 1.0, y - 1.0, 7.0, SNOW[0]);
        }
        if let Some(u) = life(t, hit, 0.45) {
            splash(b, to, u);
        }
    }
    if (4.5..CRUSH).contains(&t) {
        // The worst, at last.
        let u = part(t, 4.5, TOUCH);
        let to = at.x + 4.0;
        let way = 0.45 * u + 0.55 * Both.at(u);
        let x = 304.0 + (to - 304.0) * way + 12.0 * (u * 9.0).sin() * (1.0 - u);
        let y = 64.0 + (at.y - 70.0 - 64.0) * u;
        flake(b, x, y);
    }
    for i in 0..4 {
        if let Some(u) = life(t, MELTS, 0.3) {
            let side = f64::from(i) - 1.5;
            let x = at.x + 4.0 + side * (6.0 + 14.0 * u);
            b.bar(x, FLOOR - 14.0 - 26.0 * u + 38.0 * u * u, 3, 3, 0x7FA8E0);
        }
    }
    if let Some(u) = life(t, TOUCH, 0.16) {
        for k in [-1.0, 0.0, 1.0_f64] {
            let y = at.y - 74.0 - 6.0 * u - 4.0 * (1.0 - k.abs());
            b.bar(at.x + 4.0 + 9.0 * k * (1.0 + u), y, 2, 4, 0x8FB8E8);
        }
    }
    b.kick(at.x + 4.0, FLOOR, (t - 5.94) / 0.4, 40.0, 8);
}
