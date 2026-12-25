//! Scene 26, pair programming: explains the bug to a rubber duck, which had
//! understood it first and looks cool about it when nobody is watching.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, ALARM, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 26,
    pose,
    // The hand on the duck.
    holds: |t| [false, (4.3..4.7).contains(&t)],
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(3.99, 0.0, Both), (4.24, 6.0, Both), (4.8, 6.0, Both), (5.0, 0.0, Both)],
    sq: &[(0.34, 1.0, Both), (0.4, 0.94, Out), (0.6, 1.0, Both), (0.8, 1.05, Both),
        (3.05, 1.0, Both), (3.12, 1.06, Out), (3.56, 1.05, Both), (3.62, 1.13, Out),
        (3.7, 0.85, Both), (3.78, 1.1, Out), (3.98, 1.0, Both), (4.04, 0.86, Out),
        (4.2, 1.0, Both), (4.8, 1.0, Both), (5.4, 0.97, Both), (6.0, 1.0, Both)],
    lean: &[(0.6, 0.0, Both), (0.95, 0.1, Both), (1.5, 0.07, Both), (1.62, -0.06, Both),
        (2.1, -0.04, Both), (2.22, 0.12, Both), (2.5, -0.03, Both), (2.74, 0.13, Both),
        (3.0, 0.05, Both), (3.12, 0.0, Both), (3.58, 0.0, Both), (3.66, -0.08, Out),
        (4.0, 0.0, Both), (4.24, 0.08, Both), (4.8, 0.06, Both), (5.0, -0.06, Both),
        (5.8, -0.08, Both), (5.92, 0.1, Over), (6.2, 0.08, Both), (6.5, 0.0, Both)],
    out: [
        &[],
        &[(0.95, 0.0, Both), (1.1, 3.87, Both), (1.3, 1.62, Both), (1.46, 3.87, Both),
            (1.62, 0.0, Both)],
    ],
    up: [
        &[(1.5, 0.0, Both), (1.68, 15.75, Over), (1.84, 8.25, Both), (2.0, 15.75, Both),
            (2.14, 8.25, Both), (2.3, 8.25, Both), (2.4, 21.75, Both), (2.56, 9.75, Both),
            (2.72, 23.25, Both), (2.88, 11.25, Both), (3.02, 14.25, Both), (3.56, 14.25, Both),
            (3.64, 30.75, Out), (4.0, 12.75, Both), (4.3, 0.0, Both)],
        &[(0.7, 0.0, Both), (0.95, 12.75, Over), (1.12, 6.75, Both), (1.3, 14.25, Both),
            (1.46, 8.25, Both), (1.62, 3.75, Both), (2.1, 3.75, Both), (2.24, 21.75, Both),
            (2.4, 9.75, Both), (2.56, 23.25, Both), (2.72, 11.25, Both), (2.88, 24.75, Both),
            (3.02, 21.75, Both), (3.56, 20.25, Both), (3.64, 30.75, Out), (4.0, 15.75, Both),
            (4.9, 0.0, Both), (5.7, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (0.8, 5.0, Both), (1.5, 5.0, Both),
            (1.62, -3.0, Both), (1.8, 5.0, Both), (3.05, 5.0, Both), (3.3, 1.5, Both),
            (3.56, 0.0, Both), (4.05, 5.0, Both), (4.86, 5.0, Both), (5.0, -5.5, Out),
            (5.84, -5.5, Both), (5.92, 5.5, Out), (6.4, 5.0, Both), (6.6, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -2.4, Both), (0.42, 0.0, Both),
            (1.62, -2.4, Both), (1.8, 0.0, Both), (3.1, -2.0, Both), (3.56, -3.6, Both),
            (3.8, -2.4, Both), (4.05, -0.8, Both), (5.0, -1.2, Both), (5.9, -0.8, Both),
            (6.24, -0.8, Both), (6.44, -4.8, Both), (6.6, 0.0, Both)],
    ],
    open: &[(3.5, 1.0, Both), (3.58, 1.35, Out), (3.76, 1.0, Both), (5.88, 1.0, Both),
        (5.94, 1.2, Both), (6.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.72, Happy, Happy), (4.9, Dot, Dot), (6.0, Flat, Flat),
        (6.3, Dot, Dot)],
    blinks: &[0.7, 2.2, 3.34, 5.1, 6.7],
    breath: &[(3.0, 1.0, Both), (3.1, 0.0, Both), (3.6, 0.0, Both), (4.2, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -230.0, Both), (0.38, 0.0, In), (6.24, 0.0, Both),
    (6.32, 3.0, Out), (6.56, -240.0, In)];
#[rustfmt::skip]
const GLASSES: &[Key] = &[(5.12, -195.0, Both), (5.36, 0.0, In), (5.4, -5.0, Out),
    (5.46, 0.0, In), (5.84, 0.0, Both), (5.98, -190.0, In)];
/// The bug is seen, and two pats on the head.
const FOUND: f64 = 3.62;
const PATS: [(f64, f64); 2] = [(4.3, 4.5), (4.52, 4.72)];

const FLOOR: f64 = 216.0;
/// Middle of the box with the duck.
const DUCK: f64 = 212.0;
const INK: u32 = 0x1B1B1B;
const GREEN: u32 = 0x4DB56A;
const SYNTAX: [u32; 6] = [0xE98A6A, 0x8FD3A5, 0xE8C56A, 0x8FB4F0, 0xC79BF0, 0xC3CEDC];

pub(super) const HEAD: [&str; 8] = [
    "......YYYYYY..........",
    ".....YYYYYYYY.........",
    "....YYEEYYYYYY........",
    "....YYEEYYYYYY........",
    "OOOOYYYYYYYYYY........",
    ".OOOOYYYYYYYYY......Y.",
    "....YYYYYYYYY......YY.",
    ".....YYYYYYY......YYY.",
];
pub(super) const TRUNK: [&str; 8] = [
    "....YYYYYYYYYYYYYYYYY.",
    "...YYYYYYYYLLLLLLYYYYY",
    "..YYYYYYYYLYYYYYYLYYYY",
    "..YYYYYYYYLYYYYYYLYYYY",
    "..YYYYYYYYYLLLLLLYYYY.",
    "..YYYYYYYYYYYYYYYYYYY.",
    "...YYYYYYYYYYYYYYYYY..",
    "....LLLLLLLLLLLLLLL...",
];
pub(super) const RUBBER: [(u8, u32); 4] = [
    (b'Y', 0xFFCF3F),
    (b'L', 0xE0A020),
    (b'O', 0xF0803C),
    (b'E', INK),
];
const TICK: [&str; 4] = ["...X", "X.XX", "XXX.", ".X.."];

fn pats(t: f64) -> f64 {
    PATS.iter().map(|&(from, to)| bump(t, from, to)).sum()
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(3.74, 4.0, 14.0)]);
    act.steps(&[(3.99, 4.24), (4.8, 5.0)]);
    if (1.0..3.05).contains(&t) {
        // It talks with the whole body.
        act.sq += 0.035 * (t * 9.0).sin().abs();
    }
    let reach = sample(
        t,
        &[
            (4.14, 0.0, Both),
            (4.28, 1.0, Both),
            (4.72, 1.0, Both),
            (4.86, 0.0, Both),
        ],
    );
    act.touch(1, Vec2::new(DUCK - 16.0, 162.0 + 5.0 * pats(t)), reach);
    act.pose()
}

fn duck(b: &mut Brush<'_>, t: f64) {
    let y = FLOOR + f64::from(px(sample(t, FALL).min(0.0)));
    if y < 4.0 {
        return;
    }
    b.bar(DUCK - 26.0, y - 14.0, 56, 14, 0xB98552);
    b.bar(DUCK - 26.0, y - 14.0, 56, 2, 0xD9A873);
    b.bar(DUCK - 26.0, y - 4.0, 56, 2, 0x8A5C3C);
    b.bar(DUCK - 2.0, y - 14.0, 4, 14, 0x8A5C3C);
    let landed = t - 0.38;
    // Not a trace of it later: the cells would flicker.
    let wobble = if (0.0..0.6).contains(&landed) {
        0.3 * (-7.0 * landed).exp() * (landed * 26.0).cos()
    } else {
        0.0
    };
    let sq = 1.0 - wobble - 0.22 * pats(t);
    // It nods as soon as it is alone.
    let nod = 4.0 * bump(t, 5.5, 5.72);
    let eye = if (5.08..5.16).contains(&t) {
        0xE0A020
    } else {
        INK
    };
    let colors = [
        (b'Y', 0xFFCF3F),
        (b'L', 0xE0A020),
        (b'O', 0xF0803C),
        (b'E', eye),
    ];
    let size = (1.25 * (2.0 - sq), 1.25 * sq);
    let trunk = Art::new(&TRUNK, &colors).row(8.0).size(size.0, size.1);
    b.art(DUCK, y - 14.0, &trunk);
    let head = Art::new(&HEAD, &colors).row(16.0).size(size.0, size.1);
    b.art(DUCK, y - 14.0 + nod, &head);
    if (5.12..5.98).contains(&t) {
        let (x, y) = (DUCK - 20.0, y - 50.0 + sample(t, GLASSES) + nod);
        // A light rim: they have to be seen on a dark desktop.
        for (rim, rgb) in [(1, 0x74849C), (0, INK)] {
            let out = f64::from(rim);
            b.bar(x - out, y - out, 30 + 2 * rim, 3 + 2 * rim, rgb);
            for (dx, w) in [(1.0, 12), (17.0, 10)] {
                b.bar(x + dx - out, y - out, w + 2 * rim, 9 + 2 * rim, rgb);
            }
        }
        for dx in [1.0, 17.0] {
            b.bar(x + dx + 2.0, y + 2.0, 4, 2, 0xFFFFFF);
        }
    }
}

/// What it is talking about: three lines, the last one is wrong.
fn bubble(b: &mut Brush<'_>, t: f64) {
    let k = pop(t, 0.78, 4.86);
    if k < 0.1 {
        return;
    }
    let (w, h) = (px(43.0 * k) * 2, px(27.0 * k) * 2);
    let x = 84.0 - f64::from(w / 2);
    let y = f64::from(px(108.0 + 1.5 * (t * 3.0).sin()) - h / 2);
    let fixed = t > FOUND;
    let edge = if fixed { GREEN } else { 0x9FAABC };
    b.bar(x + 2.0, y, w - 4, h, edge);
    b.bar(x, y + 2.0, w, h - 4, edge);
    for j in 0..5 {
        let x = 84.0 + (22.0 * k).round() + f64::from(j);
        b.bar(x, y + f64::from(h - 2 + 2 * j), 10 - 2 * j, 2, edge);
    }
    b.bar(x + 2.0, y + 2.0, w - 4, h - 4, 0x232C3F);
    if k < 0.9 {
        return;
    }
    let done = usize::from(t > 1.55) + usize::from(t > 2.15) + usize::from(fixed);
    for (i, words) in [[16, 24], [24, 10], [12, 22]].into_iter().enumerate() {
        let y = y + 10.0 + 14.0 * i as f64;
        if i == done && t > 1.0 {
            b.bar(x + 4.0, y - 4.0, w - 8, 12, 0x35425C);
        }
        let mut at = x + 20.0;
        for (q, word) in words.into_iter().enumerate() {
            b.bar(at, y, word, 4, SYNTAX[(2 * i + q) % 6]);
            at += f64::from(word + 4);
        }
        if i < done {
            b.art(
                x + 11.0,
                y + 2.0,
                &Art::new(&TICK, &[(b'X', 0x63CC80)]).sign(),
            );
        }
        if i == 2 && !fixed {
            for q in 0..19 {
                let y = y + 6.0 + f64::from(q / 2 % 2 * 2);
                b.bar(x + 20.0 + f64::from(2 * q), y, 2, 2, ALARM);
            }
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let dust = (t - 0.38) / 0.35;
    stage.brush.kick(DUCK, FLOOR, dust, 46.0, 8);
    duck(stage.brush, t);
    bubble(stage.brush, t);
    if (4.2..4.8).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.bang(head.x + 8.0, head.y - 6.0, pop(t, 3.58, 4.05), 0xF2A93B);
    for i in 0..3 {
        if let Some(u) = life(t, 4.4 + 0.12 * f64::from(i), 0.5) {
            let color = if i % 2 == 1 { ALARM } else { 0xF58AA0 };
            let x = DUCK + 14.0 * f64::from(i - 1);
            b.art(
                x,
                138.0 - 26.0 * u,
                &Art::new(&TINY_HEART, &[(b'X', color)]),
            );
        }
    }
}
