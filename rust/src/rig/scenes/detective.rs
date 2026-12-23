//! Scene 25, the detective: finds a bug, throws the hat over it, and the bug
//! walks off with the hat.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, Art, Colors, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Squeeze};

pub(in crate::rig) const SCENE: Scene = Scene {
    id: 25,
    pose,
    holds: |t| [false, (0.95..5.35).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.6,
    x: &[(2.45, 0.0, Both), (3.0, 20.0, Lin), (3.72, 20.0, Both), (4.0, -4.0, Out),
        (5.7, -4.0, Both), (6.1, 0.0, Both)],
    sq: &[(0.42, 1.0, Both), (0.47, 0.8, Out), (0.6, 1.06, Both), (0.75, 1.0, Both),
        (0.9, 1.0, Both), (2.45, 1.0, Both), (2.9, 0.9, Both), (3.6, 0.9, Both),
        (3.7, 0.78, Out), (3.78, 1.2, Out), (3.98, 1.05, Both), (4.05, 0.76, Out),
        (4.25, 1.05, Both), (4.4, 1.0, Both), (5.9, 1.0, Both), (6.0, 1.05, Both),
        (6.2, 1.0, Both)],
    lean: &[(0.55, 0.0, Both), (0.75, -0.07, Both), (1.0, 0.06, Over), (1.2, 0.0, Both),
        (1.35, -0.06, Both), (1.7, -0.06, Both), (1.85, 0.05, Both), (2.45, 0.06, Both),
        (2.95, 0.2, Both), (3.62, 0.22, Both), (3.78, -0.2, Out), (4.1, -0.06, Over),
        (4.9, 0.0, Both), (5.1, 0.1, Over), (5.7, 0.13, Both), (6.1, 0.0, Over)],
    out: [
        &[],
        &[(0.6, 0.0, Both), (1.0, 3.42, Both), (1.2, 1.62, Both), (2.45, 1.62, Both),
            (2.8, 4.32, Both), (3.7, 4.32, Both), (4.2, 1.62, Both), (5.6, 0.0, Both)],
    ],
    up: [
        &[(2.45, 0.0, Both), (2.8, 3.75, Both), (3.68, 3.0, Both), (3.78, 19.5, Out),
            (4.05, 11.25, Both), (4.3, 0.0, Over)],
        &[(0.6, 0.0, Both), (0.75, -4.5, Both), (1.0, 9.75, Over), (1.2, -9.0, Both),
            (2.45, -9.0, Both), (2.85, -0.75, Both), (3.68, -0.75, Both), (3.8, 18.75, Out),
            (4.1, 3.75, Both), (4.4, 0.0, Both), (5.35, 0.0, Both), (5.6, -4.5, Both),
            (5.85, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.55, 1.0, Both), (0.72, 0.3, Both), (0.8, 0.3, Both), (0.95, 1.0, Over),
            (5.35, 1.0, Both), (5.58, 0.3, Both), (5.7, 0.3, Both), (5.88, 1.0, Over)],
    ],
    look: [
        &[(0.6, 0.0, Both), (0.7, 3.5, Both), (1.0, 3.5, Both), (1.2, 0.0, Both),
            (1.35, -5.0, Out), (1.75, -5.0, Both), (1.85, 4.5, Out), (2.45, 4.5, Both),
            (3.7, 5.0, Both), (3.95, 5.0, Both), (5.9, 5.5, Both), (6.1, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.15, -3.6, Both), (0.38, -3.6, Both), (0.45, 0.0, Both),
            (1.85, 0.0, Both), (2.2, 2.8, Both), (3.7, 4.0, Both), (3.8, -3.6, Both),
            (4.05, -3.6, Both), (4.3, 4.0, In), (5.7, 3.2, Both), (6.0, 0.0, Both)],
    ],
    open: &[(3.68, 1.0, Both), (3.76, 1.35, Both), (4.8, 1.3, Both), (5.0, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.42, Squeeze, Squeeze), (0.54, Dot, Dot)],
    blinks: &[1.62, 1.8, 5.75, 6.15, 6.32],
    ..Tracks::REST
};
#[rustfmt::skip]
const HAT: &[Key] = &[(0.0, -190.0, Both), (0.42, 0.0, In), (0.5, -9.0, Out), (0.6, 0.0, In)];
#[rustfmt::skip]
const LA: &[Key] = &[(0.6, 3.15, Both), (0.78, 3.15, Both), (1.0, 1.0, Out), (1.2, 2.42, Over),
    (2.45, 2.42, Both), (2.85, -0.38, Out), (3.7, -0.38, Both), (3.85, 0.9, Out),
    (4.2, 0.5, Both), (5.1, 0.7, Both), (5.35, 1.1, Both), (5.6, 3.15, In)];
#[rustfmt::skip]
const BUG_X: &[Key] = &[(1.75, 292.0, Both), (2.05, 264.0, Lin), (2.15, 264.0, Both),
    (2.4, 232.0, Lin), (2.5, 232.0, Both), (2.6, 222.0, Lin)];
#[rustfmt::skip]
const ESC: &[Key] = &[(4.95, 0.0, Both), (5.1, -4.0, Out), (5.95, 130.0, In)];

/// The bug looks back. Another ending may take over here.
const FOUND: f64 = 3.74;
/// The bug and the hat meet here.
const SPOT: f64 = 222.0;
const FLOOR: f64 = 216.0;

const FEDORA: [&str; 12] = [
    "...............KKKKK..KKKKK...............",
    ".............KKKKKKKKKKKKKKKK.............",
    "............KHHKKKKKKKKKKKKKKK............",
    "............KHHKKKKKKKKKKKKKKK............",
    "...........KKHKKKKKKKKKKKKKKKKK...........",
    "...........KKKKKKKKKKKKKKKKKKKK...........",
    "...........KKKKKKKKKKKKKKKKKKKK...........",
    "...........KKKKKKKKKKKKKKKKKKKK...........",
    "...........RRRRRRRRRRRRRRRRRRRR...........",
    "...........RRRRRRRRRRRRRRRRRRRR...........",
    "...KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK...",
    "KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK",
];
const FELT: Colors = &[(b'K', 0x4A3A33), (b'H', 0x7A6358), (b'R', 0xC99A4B)];
const BUG: [&str; 4] = ["......X.X", ".GGLG.GG.", "GGGGGGGKG", "DGDGDGGG."];
/// The same bug through the lens.
pub(super) const FACE: [&str; 10] = [
    "..X.....X..",
    "...X...X...",
    "..GGGGGGL..",
    ".GEEEGEEEG.",
    ".GEKEGEKEG.",
    ".GEKEGEKEG.",
    ".GGGGGGGGG.",
    "XXDDDDDDDXX",
    "..GGGDGGG..",
    ".XGGGDGGGX.",
];
const GREEN: u32 = 0x57B560;
const GREEN_DARK: u32 = 0x2F7A45;

pub(super) fn green(eyes: [u32; 2]) -> [(u8, u32); 6] {
    [
        (b'X', 0x3F8F4F),
        (b'G', GREEN),
        (b'L', 0x9BE08F),
        (b'E', eyes[0]),
        (b'K', eyes[1]),
        (b'D', GREEN_DARK),
    ]
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.gait = sample(
        t,
        &[
            (2.40, 0.0, Both),
            (2.50, 1.0, Both),
            (2.95, 1.0, Both),
            (3.05, 0.0, Both),
            (5.60, 0.0, Both),
            (5.75, 1.0, Both),
            (6.05, 1.0, Both),
            (6.20, 0.0, Both),
        ],
    );
    act.hop(&[(0.43, 0.55, 4.0), (3.72, 4.0, 20.0)]);
    act.tuck = 1.0;
    act.pose()
}

fn lens(stage: &mut Stage<'_, '_>) {
    const R: f64 = 17.0;
    let t = stage.t;
    let hand = stage.palm(1);
    let angle = sample(t, LA);
    let (cos, sin) = (angle.cos(), angle.sin());
    let on = |far: f64| Vec2::new(hand.x + cos * far, hand.y - sin * far);
    let mut glass = on(R + 12.0);
    // It may touch the floor, not sink into it.
    glass.y = glass.y.min(FLOOR - R - 1.0);
    let (x, y) = (f64::from(px(glass.x)), f64::from(px(glass.y)));
    let b = &mut *stage.brush;
    b.line(on(-5.0), on(12.0), 4, 0x9A6A3F);
    b.disc(x, y, R, 0x6B7A8C);
    b.disc(x, y, R - 4.0, 0xD5ECF5);
    if (1.12..2.55).contains(&t) {
        // Its own eye, enormous.
        b.disc(x, y, R - 4.0, stage.palette.highlight);
        let ink = stage.palette.eyes;
        let at = x + f64::from(px(stage.pose.look.x * 0.8));
        if stage.pose.open > 0.3 {
            b.bar(at - 5.0, y - 9.0, 10, 18, ink);
            b.bar(at - 3.0, y - 7.0, 4, 4, 0xFFFFFF);
        } else {
            b.bar(at - 8.0, y, 16, 4, ink);
        }
    } else if (2.75..3.72).contains(&t) {
        let blink = (t - 3.35).abs() < 0.05;
        let eyes = if blink {
            [GREEN; 2]
        } else {
            [0xF2F6EE, 0x1B1B1B]
        };
        let fright = if t > 3.6 { (t * 70.0).sin() } else { 0.0 };
        b.art(x + fright, y + 1.0, &Art::new(&FACE, &green(eyes)));
    }
    b.bar(x - 10.0, y - 8.0, 4, 2, 0xFFFFFF);
    b.bar(x - 12.0, y - 6.0, 2, 4, 0xFFFFFF);
}

fn behind(stage: &mut Stage<'_, '_>) {
    if (0.6..0.9).contains(&stage.t) || (5.4..5.6).contains(&stage.t) {
        lens(stage);
    }
}

/// The hat on the floor, with somebody under it.
fn trap(stage: &mut Stage<'_, '_>) {
    let (t, b) = (stage.t, &mut *stage.brush);
    let runs = t > 4.95;
    let x = SPOT + sample(t, ESC);
    let shiver = if (4.55..4.85).contains(&t) {
        f64::from(px((t * 75.0).sin()))
    } else {
        0.0
    };
    let raised = if runs {
        6.0 + (t * 32.0).sin().abs() * 3.0
    } else {
        2.0 * f64::from((4.6..4.9).contains(&t))
    };
    if raised > 0.0 {
        for k in 0..4 {
            let k = f64::from(k);
            let step = f64::from(px((t * 60.0 + k * 2.0).sin() * 2.0));
            b.bar(x - 11.0 + 7.0 * k + step, FLOOR - 4.0, 2, 4, GREEN);
        }
    }
    let sq = sample(
        t,
        &[(4.30, 0.7, Both), (4.42, 1.12, Both), (4.55, 1.0, Both)],
    );
    let hat = Art::new(&FEDORA, FELT).row(12.0).size(1.0, sq);
    let hat = hat.turn(if runs { -0.12 } else { 0.0 });
    b.art(x + shiver, FLOOR - raised, &hat);
    if runs {
        b.kick(x - 34.0, FLOOR, ((t - 4.95) * 3.2).fract(), 12.0, 4);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if t >= 4.3 {
        trap(stage);
    } else if t > 1.75 {
        let x = sample(t, BUG_X);
        let b = &mut *stage.brush;
        let colors = green([0xF2F6EE, 0x1B1B1B]);
        let art = Art::new(&BUG, &colors).row(4.0).flip(true);
        b.art(x, FLOOR - 2.0, &art);
        let runs = f64::from(t < 2.6 && !(2.05..2.15).contains(&t));
        for k in 0..3 {
            let k = f64::from(k);
            let step = f64::from(px((t * 60.0 + k * 2.1).sin() * runs));
            b.bar(x - 5.0 + 4.0 * k + step, FLOOR - 2.0, 2, 2, GREEN_DARK);
        }
    }
    if t < FOUND {
        let lag = (sample(t, ACT.lean) - sample(t - 0.1, ACT.lean)) * 0.8;
        stage.hat(&FEDORA, FELT, -sample(t, HAT), lag, 0.0);
    }
    if (0.9..=5.4).contains(&t) {
        lens(stage);
        stage.arm(1);
    }
    if let Some(u) = life(t, FOUND, 0.56) {
        // Off the head, over the lens and down on the bug.
        let (from, turned) = (Vec2::new(154.0, 163.0), Ease::Both.at(u));
        let arc = 312.0 * u * (1.0 - u) * (1.0 - 0.2 * u);
        let middle = 1.0 - (2.0 * u - 1.0).abs();
        let hat = Art::new(&FEDORA, FELT)
            .row(12.0 - 6.0 * (std::f64::consts::PI * u).sin())
            .turn(-TAU * turned);
        stage.brush.art(
            from.x + (SPOT - from.x) * u,
            from.y + (FLOOR - from.y) * u - arc - 12.0 * middle,
            &hat,
        );
    }
    let size = sample(
        t,
        &[
            (3.70, 0.0, Both),
            (3.80, 1.2, Out),
            (3.90, 1.0, Both),
            (4.35, 1.0, Both),
            (4.42, 0.0, In),
        ],
    );
    let head = stage.head();
    stage.brush.bang(head.x, head.y - 6.0, size, ALARM);
}
