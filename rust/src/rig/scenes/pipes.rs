//! Scene 56, repair: three leaks for two hands and a head; the tap was above
//! it all the time.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::FRAC_PI_2;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 56,
    pose,
    holds: |t| {
        let wrench = (1.0..1.9).contains(&t);
        [(2.3..4.3).contains(&t), wrench || (2.8..4.3).contains(&t)]
    },
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.7, 0.0, Both), (1.0, 0.0, Both), (1.7, 0.0, Both), (2.0, 0.0, Both),
        (2.2, -4.0, Out), (2.6, -4.0, Both), (2.74, 0.0, Out), (4.44, 0.0, Both),
        (4.58, 0.0, Both)],
    sq: &[(0.36, 1.0, Both), (0.41, 0.94, Both), (0.6, 0.9, Out), (0.75, 1.0, Both),
        (1.12, 0.95, Both), (1.2, 1.02, Both), (1.3, 0.95, Both), (1.38, 1.02, Both),
        (1.46, 0.93, Both), (1.56, 1.05, Both), (1.9, 1.0, Both), (1.96, 1.07, Out),
        (2.2, 0.95, Both), (2.45, 1.0, Both), (2.76, 0.94, Both), (3.02, 0.9, Both),
        (3.16, 0.82, Both), (3.36, 1.42, Over), (4.36, 1.42, Both), (4.46, 0.85, In),
        (4.6, 1.08, Both), (5.0, 1.0, Both), (5.2, 0.94, Both), (5.5, 1.02, Both),
        (5.9, 1.0, Both), (5.94, 0.92, Out), (6.1, 1.0, Both)],
    lean: &[(0.8, 0.0, Both), (1.0, 0.08, Both), (1.18, 0.02, Both), (1.24, 0.1, Both),
        (1.36, 0.02, Both), (1.42, 0.1, Both), (1.54, 0.0, Both), (1.9, 0.0, Both),
        (2.0, 0.1, Out), (2.22, -0.14, Over), (2.44, -0.08, Both), (2.52, -0.14, Both),
        (2.74, 0.08, Over), (3.0, 0.0, Both), (4.36, 0.0, Both), (4.5, -0.05, Both),
        (4.64, 0.05, Both), (5.1, 0.0, Both)],
    up: [
        &[(1.6, 0.0, Both), (1.72, 12.75, Both), (1.88, 3.75, Both), (1.96, 18.75, Out),
            (2.2, 2.25, Both), (4.36, 2.25, Both), (4.5, 14.25, Out), (5.1, 0.0, Both)],
        &[(0.55, 0.0, Both), (0.72, -3.75, Both), (0.9, 3.75, Over), (1.7, 11.25, Both),
            (1.85, 9.75, Both), (1.96, 18.75, Out), (2.4, 3.75, Both), (4.36, 2.25, Both),
            (4.5, 15.75, Both), (5.1, 3.75, Both), (5.4, 2.25, Both), (5.7, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.58, 1.0, Both), (0.74, 0.3, Both), (0.8, 0.3, Both), (0.92, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (0.6, 5.0, Both), (1.6, 5.0, Both),
            (1.7, 0.0, Both), (1.92, 0.0, Both), (1.98, -5.5, Out), (2.4, -5.5, Both),
            (2.5, 5.5, Out), (2.92, 5.0, Both), (3.02, 0.0, Both), (3.5, 0.0, Both),
            (3.6, -5.0, Out), (3.8, -5.0, Both), (3.88, 5.0, Out), (4.3, 4.5, Both),
            (4.6, 4.5, Both), (5.05, 2.5, Both), (5.3, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.2, Both), (0.42, 0.0, Both),
            (0.7, 1.6, Both), (1.6, 1.2, Both), (1.75, 0.0, Both), (2.94, 0.0, Both),
            (3.02, -4.8, Out), (3.2, -3.6, Both), (3.36, 0.0, Both), (3.88, 0.0, Both),
            (4.08, -4.4, Out), (4.95, -4.4, Both), (5.2, 0.0, Both), (5.6, 0.0, Both),
            (5.7, -4.0, Both), (5.9, -4.0, Both), (5.98, 0.0, Both), (6.2, -1.2, Both),
            (6.4, 0.0, Both)],
    ],
    open: &[(1.9, 1.0, Both), (1.97, 1.35, Out), (2.3, 1.1, Both), (2.46, 1.0, Both),
        (2.52, 1.35, Out), (2.8, 1.1, Both), (3.0, 1.35, Both), (3.2, 1.0, Both),
        (4.04, 1.0, Both), (4.12, 1.35, Out), (4.5, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.0, Flat, Flat), (1.6, Happy, Happy), (1.9, Dot, Dot),
        (3.12, Squeeze, Squeeze), (3.52, Dot, Dot), (4.44, Squeeze, Squeeze),
        (4.56, Angry, Angry), (5.02, Flat, Flat), (5.32, Squeeze, Squeeze), (5.6, Dot, Dot),
        (5.9, Squeeze, Squeeze), (6.04, Flat, Flat), (6.36, Dot, Dot)],
    blinks: &[0.88, 3.72, 6.7],
    breath: &[(3.3, 1.0, Both), (3.4, 0.0, Both), (4.4, 0.0, Both), (5.0, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const DROP: &[Key] = &[(0.02, -250.0, Both), (0.4, 0.0, In), (0.47, -6.0, Out), (0.54, 0.0, In),
    (6.2, 0.0, Both), (6.5, -260.0, In)];
#[rustfmt::skip]
const TURN: &[Key] = &[(4.6, 0.0, Both), (4.96, 7.54, Lin)];
#[rustfmt::skip]
const WORK: &[Key] = &[(0.9, -FRAC_PI_2, Both), (1.02, 0.0, Both), (1.06, 0.0, Both),
    (1.18, -0.6, Both), (1.24, 0.0, Both), (1.36, -0.6, Both), (1.42, 0.0, Both),
    (1.54, -0.7, Both), (1.7, -0.5, Both), (1.96, -1.0, Out)];
/// Leaks: right joint, left joint, the one overhead.
type Leak = &'static [(f64, f64)];
const RIGHT_LEAK: Leak = &[(0.62, 1.52), (2.45, 2.76), (BURST, 5.02)];
const LEFT_LEAK: Leak = &[(1.9, 2.24), (BURST, 5.0)];
const TOP_LEAK: Leak = &[(2.98, 3.36), (BURST, 5.04)];
const BURST: f64 = 4.36;

const FLOOR: f64 = 216.0;
const CENTER: f64 = 140.0;
const LEFT: f64 = 90.0;
const RIGHT: f64 = 190.0;
const TOP: f64 = 132.0;
const JOINT: f64 = 180.0;
const VALVE: f64 = 171.0;
const PIPE: [u32; 3] = [0x8C9BB0, 0xC3CEDC, 0x5F6E84];
const WATER: [u32; 2] = [0x5CB4E6, 0xC4E8FA];
const WRENCH: [&str; 12] = [
    ".XX..XX.", "XXL..XXX", "XXL..XXX", "XXXLXXXX", ".XXLXXX.", "..XLXX..", "..XLXX..", "..XLXX..",
    "..XLXX..", "..XLXX..", "..XXXX..", "...XX...",
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.41, 0.58, 8.0), (4.46, 4.62, 9.0)]);
    act.steps(&[(2.0, 2.2), (2.6, 2.74)]);
    if (3.4..4.4).contains(&t) {
        act.shake = 0.9 * (t * 90.0).sin();
    }
    if (5.32..5.6).contains(&t) {
        // Shakes the water off.
        act.shake = 3.0 * (t * 60.0).sin();
    }
    let hold = |from: f64, to: f64| {
        let on = sample(t, &[(from, 0.0, Both), (from + 0.14, 1.0, Both)]);
        on * sample(t, &[(to, 1.0, Both), (to + 0.1, 0.0, Both)])
    };
    let turn = sample(t, WORK);
    let handle = Vec2::new(177.0 - 3.0 * turn.sin(), 186.0 - 4.0 * turn);
    act.touch(1, handle, hold(0.88, 1.56));
    act.touch(1, Vec2::new(RIGHT - 6.0, JOINT), hold(2.6, BURST));
    act.touch(0, Vec2::new(LEFT + 6.0, JOINT), hold(2.1, BURST));
    let crank = Vec2::new(VALVE + 6.0 + 6.0 * (t * 40.0).sin(), 157.0);
    act.touch(1, crank, hold(4.46, 5.0));
    act.pose()
}

fn pipes(b: &mut Brush<'_>, t: f64) {
    let fall = f64::from(px(sample(t, DROP)));
    let foot = FLOOR + fall;
    if foot < 0.0 {
        return;
    }
    let shiver = if (3.5..5.0).contains(&t) {
        f64::from(px(1.4 * (t * 85.0).sin()))
    } else {
        0.0
    };
    let y = TOP + fall;
    for x in [LEFT, RIGHT] {
        let long = (foot - y) as i32;
        b.bar(x - 6.0 + shiver, y, 12, long, PIPE[0]);
        b.bar(x - 6.0 + shiver, y, 4, long, PIPE[1]);
        b.bar(x + 4.0 + shiver, y, 2, long, PIPE[2]);
        b.bar(x - 10.0, foot - 4.0, 20, 4, PIPE[2]);
    }
    let wide = (RIGHT - LEFT) as i32;
    b.bar(LEFT - 6.0, y - 6.0 + shiver, wide + 12, 12, PIPE[0]);
    b.bar(LEFT - 6.0, y - 6.0 + shiver, wide + 12, 4, PIPE[1]);
    b.bar(LEFT - 2.0, y + 4.0 + shiver, wide + 4, 2, PIPE[2]);
    for x in [LEFT, RIGHT] {
        let y = JOINT + fall;
        b.bar(x - 9.0 + shiver, y - 8.0, 18, 16, PIPE[2]);
        b.bar(x - 9.0 + shiver, y - 8.0, 18, 4, PIPE[1]);
        b.bar(x - 9.0 + shiver, y - 4.0, 14, 8, PIPE[0]);
    }
    b.bar(CENTER - 9.0, y - 9.0 + shiver, 18, 18, PIPE[2]);
    b.bar(CENTER - 9.0, y - 9.0 + shiver, 14, 14, PIPE[0]);
    b.bar(CENTER - 9.0, y - 9.0 + shiver, 18, 4, PIPE[1]);
    if (3.5..BURST).contains(&t) {
        // The pressure looks for a way out.
        let there = ((t - 3.5) * 2.4 + 1.0).rem_euclid(2.0) - 1.0;
        let x = LEFT + 10.0 + (RIGHT - LEFT - 20.0) * there.abs();
        b.bar(x - 8.0, y - 9.0, 16, 18, PIPE[0]);
        b.bar(x - 8.0, y - 9.0, 16, 4, PIPE[1]);
    }
    let turn = sample(t, TURN);
    let half = 13.0 * (0.55 + 0.45 * turn.cos().abs());
    b.bar(VALVE - 3.0, y + 4.0, 6, 12, PIPE[2]);
    b.bar(VALVE - half, y + 15.0, px(2.0 * half), 7, ALARM);
    b.bar(VALVE - half, y + 15.0, px(2.0 * half), 2, 0xF58AA0);
    let spoke = VALVE - half + (2.0 * half - 4.0) * (0.5 + 0.5 * turn.sin());
    b.bar(spoke, y + 15.0, 4, 7, 0xB2324A);
}

/// Drops that leave (x, y) at a speed and fall, down to what is under them
/// when they are born.
fn jet(
    b: &mut Brush<'_>,
    t: f64,
    leak: Leak,
    at: Vec2,
    speed: (f64, f64),
    end: impl Fn(f64) -> f64,
) {
    for &(from, to) in leak {
        for i in 0..=((to - from) / 0.022) as usize {
            let born = from + 0.022 * i as f64;
            let Some(u) = life(t, born, 0.42).filter(|_| born < to) else {
                continue;
            };
            let k = ((born - from) / 0.1).min(1.0);
            let x = at.x + speed.0 * (0.75 + 0.5 * chance(i, 0)) * k * u;
            let y = at.y + speed.1 * (0.7 + 0.6 * chance(i, 1)) * k * u + 90.0 * u * u;
            if y < end(born) - 5.0 {
                b.bar(grid(x), grid(y), 4, 4, WATER[usize::from(i % 3 == 0)]);
            }
        }
    }
}

/// Held near its lower end.
fn wrench(b: &mut Brush<'_>, at: Vec2, turn: f64) {
    let art = Art::new(&WRENCH, &[(b'X', 0xE98A3A), (b'L', 0xF9C48A)]);
    b.art(at.x, at.y, &art.row(9.0).turn(turn).size(1.2, 1.2));
}

/// Where the water on the floor begins and where it ends.
fn flood(t: f64) -> (f64, f64) {
    let tail = sample(t, &[(4.5, 96.0, Both), (5.4, 330.0, In)]);
    let front = sample(t, &[(BURST + 0.04, 150.0, Both), (5.24, 330.0, Lin)]);
    (tail, front)
}

fn behind(stage: &mut Stage<'_, '_>) {
    let hand = stage.palm(1);
    pipes(stage.brush, stage.t);
    if (0.72..0.9).contains(&stage.t) {
        // Lying, out from behind the back.
        let hidden = sample(stage.t, &[(0.74, 26.0, Both), (0.9, 0.0, Both)]);
        let at = Vec2::new(hand.x + 2.0 - hidden, hand.y);
        wrench(stage.brush, at, sample(stage.t, WORK));
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let hand = stage.palm(1);
    let b = &mut *stage.brush;
    jet(
        b,
        t,
        RIGHT_LEAK,
        Vec2::new(RIGHT - 8.0, 178.0),
        (-46.0, -30.0),
        |_| FLOOR,
    );
    jet(
        b,
        t,
        LEFT_LEAK,
        Vec2::new(LEFT + 8.0, 176.0),
        (46.0, -30.0),
        |_| FLOOR,
    );
    for side in [-34.0, 34.0] {
        jet(
            b,
            t,
            TOP_LEAK,
            Vec2::new(CENTER, TOP + 6.0),
            (side, -8.0),
            |born| if born < BURST { head.y + 3.0 } else { FLOOR },
        );
    }
    if (0.9..2.6).contains(&t) {
        wrench(b, Vec2::new(hand.x + 2.0, hand.y), sample(t, WORK));
    } else if (2.6..5.4).contains(&t) {
        // Dropped for something more urgent, later washed away.
        let u = part(t, 2.6, 2.84);
        let start = sample(t, WORK);
        // The flood takes it along.
        let away = (flood(t).1 - 196.0).max(0.0);
        let x = 178.0 + 28.0 * u + away;
        let y = (hand.y.min(JOINT) + 40.0 * u * u - 14.0 * u * (1.0 - u)).min(FLOOR - 11.0);
        wrench(
            b,
            Vec2::new(x, if u < 1.0 { y } else { FLOOR - 11.0 }),
            start - (FRAC_PI_2 + start) * u,
        );
    }
    if (2.0..4.5).contains(&t) {
        stage.arm(0);
    }
    if (0.84..5.1).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    if (BURST + 0.04..5.4).contains(&t) {
        let (tail, front) = flood(t);
        let mut x = grid(tail);
        while x < front {
            // Highest where it rolls on.
            let near = part(x, front - 40.0, front) * part(front - x, 0.0, 8.0);
            let h = grid(3.0 + 5.0 * near + 1.4 * (x * 0.16 - t * 20.0).sin());
            b.bar(x, FLOOR - h, 2, h as i32, WATER[0]);
            b.bar(x, FLOOR - h, 2, 2, WATER[1]);
            x += 2.0;
        }
    }
    for x in [LEFT, RIGHT] {
        b.kick(x, FLOOR, (t - 0.4) / 0.35, 26.0, 5);
    }
    for i in 0..12 {
        if let Some(u) = life(t, 5.36 + 0.015 * i as f64, 0.4) {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let x = head.x + side * (24.0 + 40.0 * chance(i, 0) * u);
            let y = 164.0 + 26.0 * chance(i, 1) - 20.0 * u + 50.0 * u * u;
            let size = if u < 0.6 { 4 } else { 2 };
            b.bar(x, y.min(FLOOR - 6.0), size, size, WATER[0]);
        }
    }
    // One last drop.
    if (5.62..5.92).contains(&t) {
        let from = TOP + 8.0;
        let keys = [
            (5.62, from, Both),
            (5.72, from + 4.0, Both),
            (5.92, head.y, In),
        ];
        b.drop(CENTER - 2.0, sample(t, &keys));
    }
    if let Some(u) = life(t, 5.92, 0.22) {
        for side in [-1.0, 1.0] {
            let y = head.y - 32.0 * u * (1.0 - u) - 2.0;
            b.bar(CENTER - 2.0 + 14.0 * u * side, y, 4, 4, WATER[0]);
        }
    }
    b.bang(VALVE + 2.0, 122.0, pop(t, 4.08, 4.5), ALARM);
}
