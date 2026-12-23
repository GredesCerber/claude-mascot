//! Scene 21, building blocks: the tower falls over and lands as the same
//! tower on the other side.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 21,
    pose,
    holds: |t| [false, (2.24..2.36).contains(&t)],
    behind: |stage| tower(stage, true),
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    sq: &[(1.9, 1.0, Both), (2.24, 0.74, Both), (2.34, 1.18, Out), (2.62, 1.0, Both),
        (2.7, 0.84, Out), (2.86, 1.0, Both), (3.0, 1.06, Both), (3.2, 0.9, Both),
        (3.5, 0.95, Both), (3.6, 1.1, Out), (3.8, 0.72, Out), (4.8, 0.74, Both),
        (5.0, 0.82, Both), (5.24, 1.1, Over), (5.5, 0.95, Both), (5.65, 1.05, Both),
        (5.8, 0.96, Both), (6.0, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.5, 0.05, Both), (1.8, 0.07, Both), (2.1, 0.0, Both),
        (2.36, 0.06, Both), (2.7, 0.0, Both), (2.8, 0.14, Both), (3.0, -0.14, Both),
        (3.24, 0.1, Both), (3.42, -0.06, Both), (3.6, -0.1, Out), (3.8, 0.03, Both),
        (4.8, 0.03, Both), (5.05, -0.1, Both), (5.3, -0.08, Both), (6.1, -0.06, Both),
        (6.4, 0.0, Both)],
    up: [
        &[(2.24, 0.0, Both), (2.4, 12.75, Both), (2.75, 12.75, Both), (2.9, 17.25, Both),
            (3.2, 2.25, Both), (3.5, 0.75, Both), (3.6, 21.75, Out), (3.78, 13.5, Both),
            (4.86, 13.5, Both), (5.05, 2.25, Both), (5.22, 20.25, Out), (5.4, 11.25, Both),
            (5.58, 21.75, Both), (5.76, 11.25, Both), (6.0, 0.0, Both)],
        &[(2.0, 0.0, Both), (2.1, -3.75, Both), (2.24, 5.25, Both), (2.4, 30.75, Over),
            (2.55, 21.75, Both), (2.75, 12.75, Both), (2.9, 17.25, Both), (3.2, 2.25, Both),
            (3.5, 0.75, Both), (3.6, 21.75, Out), (3.78, 13.5, Both), (4.86, 13.5, Both),
            (5.05, 2.25, Both), (5.22, 20.25, Out), (5.4, 11.25, Both), (5.58, 21.75, Both),
            (5.76, 11.25, Both), (6.0, 0.0, Both)],
    ],
    over: [
        &[(3.62, 0.0, Both), (3.78, 24.0, Out), (4.86, 24.0, Both), (5.0, 0.0, Both)],
        &[(3.62, 0.0, Both), (3.78, 24.0, Out), (4.86, 24.0, Both), (5.0, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(1.95, 1.0, Both), (2.08, 0.3, Both), (2.16, 0.3, Both), (2.28, 1.0, Both),
            (2.36, 1.3, Both), (2.6, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.14, 4.5, Both), (3.5, 5.0, Both), (3.7, 2.5, Both),
            (3.78, 0.0, Both), (4.98, 0.0, Both), (5.08, -5.5, Out), (6.3, -5.5, Both),
            (6.5, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.5, 0.8, Both), (0.9, -0.8, Both), (1.22, -2.0, Both),
            (1.5, -3.2, Both), (1.76, -4.4, Both), (3.5, -4.4, Both), (3.7, -4.8, Both),
            (3.8, 0.0, Both), (5.0, 0.0, Both), (5.1, -2.4, Both), (6.05, -2.4, Both),
            (6.35, 3.2, Both), (6.55, 0.0, Both)],
    ],
    open: &[(3.44, 1.0, Both), (3.54, 1.35, Out), (3.7, 1.3, Both), (3.8, 1.0, Both),
        (5.0, 1.0, Both), (5.1, 1.35, Out), (5.2, 1.3, Both), (5.5, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.04, Happy, Happy), (3.4, Dot, Dot), (3.72, Squeeze, Squeeze),
        (4.78, Dot, Squeeze), (5.04, Dot, Dot), (5.24, Happy, Happy), (6.02, Dot, Dot)],
    blinks: &[0.7, 2.02, 4.96, 6.62],
    ..Tracks::REST
};
#[rustfmt::skip]
const SWAY: &[Key] = &[(2.5, 0.0, Both), (2.62, 0.05, Out), (2.9, -0.05, Both),
    (3.2, 0.035, Both), (3.42, -0.03, Both), (3.5, -0.03, Both), (FALL, TIPS, In)];
/// When each block lies in its place; the last one is the roof.
const PUT: [f64; 6] = [0.52, 0.9, 1.22, 1.5, 1.76, 2.5];
/// The tower tips in one piece, then it flies over the pet block by block.
const FALL: f64 = 3.62;
const LOOSE: f64 = 3.78;
const TIPS: f64 = 0.06;
/// How high they fly: the lowest one just over the head.
const OVER: f64 = 56.0;
const GONE: f64 = 6.02;

const FLOOR: f64 = 216.0;
/// The tower, before and after.
const HERE: f64 = 214.0;
const THERE: f64 = 62.0;
const SIDE: f64 = 26.0;

const ROOF: [&str; 8] = [
    "......RR......",
    ".....RRRR.....",
    "....RRLRRR....",
    "...RRLRRRRR...",
    "..RRLRRRRRRR..",
    ".RRRRRRRRRRRR.",
    "RRRRRRRRRRRRRR",
    "DDDDDDDDDDDDDD",
];
const TILES: Colors = &[(b'R', 0xF0803C), (b'L', 0xF9B27A), (b'D', 0xB4551F)];
/// A circle, a square, a cross and a triangle: all read the same mirrored.
const SHAPES: [[&str; 13]; 4] = [
    [
        "LLLLLLLLLLLLL",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXWXXXXXD",
        "LXXXXWWWXXXXD",
        "LXXXWWWWWXXXD",
        "LXXWWWWWWWXXD",
        "LXXXWWWWWXXXD",
        "LXXXXWWWXXXXD",
        "LXXXXXWXXXXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "DDDDDDDDDDDDD",
    ],
    [
        "LLLLLLLLLLLLL",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "LXXWWWWWWWXXD",
        "LXXWWWWWWWXXD",
        "LXXWWXXXWWXXD",
        "LXXWWXXXWWXXD",
        "LXXWWXXXWWXXD",
        "LXXWWWWWWWXXD",
        "LXXWWWWWWWXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "DDDDDDDDDDDDD",
    ],
    [
        "LLLLLLLLLLLLL",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "LXXXXWWWXXXXD",
        "LXXXXWWWXXXXD",
        "LXXWWWWWWWXXD",
        "LXXWWWWWWWXXD",
        "LXXWWWWWWWXXD",
        "LXXXXWWWXXXXD",
        "LXXXXWWWXXXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "DDDDDDDDDDDDD",
    ],
    [
        "LLLLLLLLLLLLL",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXWXXXXXD",
        "LXXXXXWXXXXXD",
        "LXXXXWWWXXXXD",
        "LXXXXWWWXXXXD",
        "LXXXWWWWWXXXD",
        "LXXXWWWWWXXXD",
        "LXXWWWWWWWXXD",
        "LXXXXXXXXXXXD",
        "LXXXXXXXXXXXD",
        "DDDDDDDDDDDDD",
    ],
];
const PAINT: [[u32; 3]; 5] = [
    [0xE5405E, 0xF58AA0, 0xB2324A],
    [0xF2BC4B, 0xFFE59A, 0xC98F2A],
    [0x4DB56A, 0x9BE08F, 0x35864C],
    [0x5C9CFA, 0xA9CBFF, 0x3F74C4],
    [0xB06BE0, 0xD6ACF5, 0x8448B0],
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(2.26, 2.68, 26.0)]);
    for put in &PUT[..5] {
        // Reaches back, throws, follows through.
        act.up[1] += 22.5 * bump(t, put - 0.3, put + 0.08);
        act.sq += 0.08 * bump(t, put - 0.2, put + 0.06) - 0.07 * bump(t, put - 0.42, put - 0.2);
        act.arm[1] *= 1.0 - 0.65 * bump(t, put - 0.42, put - 0.24);
    }
    if (FALL + 0.1..4.7).contains(&t) {
        act.shake = 0.8 * (t * 70.0).sin();
    }
    act.pose()
}

/// Placed by its middle.
fn block(b: &mut Brush<'_>, x: f64, y: f64, i: usize, turn: f64) {
    if i == 5 {
        return b.art(x, y, &Art::new(&ROOF, TILES).turn(turn));
    }
    let [face, light, dark] = PAINT[i];
    let colors = [(b'X', face), (b'L', light), (b'D', dark), (b'W', 0xFFF6E6)];
    b.art(x, y, &Art::new(&SHAPES[i % 4], &colors).turn(turn));
}

/// Half the height of a block.
fn half(i: usize) -> f64 {
    if i < 5 {
        SIDE / 2.0
    } else {
        8.0
    }
}

/// Place and turn of a block of the tipping tower. It turns about its lower
/// corner on the side of the pet.
fn tipping(i: usize, t: f64) -> (Vec2, f64) {
    let angle = TIPS + 0.44 * In.at(part(t, FALL, LOOSE));
    let (sin, cos) = angle.sin_cos();
    let (aside, up) = (SIDE / 2.0, SIDE * i as f64 + half(i));
    let x = HERE - aside + aside * cos - up * sin;
    (Vec2::new(x, FLOOR - aside * sin - up * cos), angle)
}

fn tower(stage: &mut Stage<'_, '_>, behind: bool) {
    let t = stage.t;
    let hand = stage.palm(1);
    let b = &mut *stage.brush;
    for (i, put) in PUT.into_iter().enumerate() {
        let k = i as f64;
        let y = FLOOR - SIDE * k - half(i);
        let lands = LOOSE + 0.42 + 0.06 * k;
        if t < put - if i == 5 { 0.38 } else { 0.3 } {
            continue;
        }
        // Out from behind the back, tossed on top.
        let toss = (t - put + 0.3) / 0.3;
        // Clear of the body it comes to the front.
        if behind != (toss < if i == 5 { 0.17 } else { 0.55 }) {
            continue;
        }
        if t < put {
            if i == 5 {
                let u = part(t, 2.36, 2.5);
                let hidden = 28.0 * (1.0 - part(t, put - 0.38, put - 0.25));
                let (x0, y0) = (hand.x + 2.0 - hidden, hand.y - 11.0);
                // Up first, then over the edge.
                let y = y0 + (y - y0) * Out.at(u) - 40.0 * u * (1.0 - u);
                block(b, x0 + (HERE - x0) * u * u, y, i, 0.0);
            } else {
                // High enough to come down on the tower from above.
                let high = (1.7 * (186.0 - y) + 8.0).max(90.0);
                let y = 186.0 + (y - 186.0) * toss - high * toss * (1.0 - toss);
                let x = 150.0 + (HERE - 150.0) * toss;
                block(b, x, y, i, -0.5 * (PI * toss).sin());
            }
        } else if t < FALL {
            // Everything put on top shakes what is below.
            let shiver = |from: f64, size: f64, slow: f64| {
                size * (-slow * (t - from)).exp() * ((t - from) * 38.0).sin()
            };
            let others = PUT.iter().filter(|&&s| t > s && s != put);
            let shaken: f64 = others.map(|&s| shiver(s, 0.03, 8.0)).sum();
            let angle = sample(t, SWAY) + shaken * k / 5.0;
            let up = SIDE * k + half(i);
            let x = HERE - up * angle.sin() * (0.4 + 0.6 * k / 5.0);
            let turn = angle + shiver(put, 0.06, 9.0);
            let turn = if turn.abs() > 0.11 { turn } else { 0.0 };
            block(b, x, FLOOR - up * angle.cos(), i, turn);
        } else if t < lands {
            // Over the head, the lowest one ahead.
            let (from, turn) = tipping(i, t.min(LOOSE));
            let u = part(t, LOOSE, lands);
            let aside = if i % 2 == 0 { 5.0 } else { -5.0 };
            let x = from.x + (THERE - from.x) * u + aside * (PI * u).sin();
            let y = from.y + (y - from.y) * u - 4.0 * OVER * u * (1.0 - u);
            let turn = if i == 5 {
                turn + (TAU - turn) * u
            } else {
                turn * (1.0 - u) - 0.04 * aside * (PI * u).sin()
            };
            block(b, x, y, i, turn);
        } else {
            let since = t - lands;
            let bounce = 2.4 * (-8.0 * since).exp() * (since * 26.0).sin().abs();
            let slip = 5.0 * (-7.0 * since).exp() * (since * 34.0).sin();
            // They leave one by one, the roof first.
            let from = GONE + 0.05 * (5.0 - k);
            let gone = 240.0 * In.at(part(t, from, from + 0.3));
            if gone < 239.0 {
                block(b, THERE + slip, y - bounce - gone, i, 0.0);
            }
            b.kick(THERE, FLOOR - SIDE * k, since / 0.25, 16.0, 4);
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    tower(stage, false);
    if (2.2..2.52).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    let dust = Puff {
        r: 8.0,
        n: 4,
        rise: 2.0,
        seed: 1,
        ..Puff::SMOKE
    };
    let u = (t - 3.02) / 0.5;
    let x = head.x + 8.0 + 44.0 * Out.at(u.clamp(0.0, 1.0));
    b.puff(x, head.y + 28.0, u, &dust);
    for k in 0..5 {
        let k = f64::from(k);
        if let Some(u) = life(t, 5.2 + 0.06 * k, 0.5) {
            let angle = PI * (k + 0.5) / 5.0;
            let x = THERE + (24.0 + 26.0 * u) * angle.cos();
            let y = 70.0 - (10.0 + 22.0 * u) * angle.sin() + 14.0 * u * u;
            b.star(x, y, if u < 0.6 { 2 } else { 1 }, 0xF2BC4B);
        }
    }
}
