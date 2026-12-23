//! Scene 73, check mark: painted at one go, and good for a ride.
use super::cast::{chance, Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::{grid, life};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 73,
    pose,
    holds: |t| [false, (0.5..DROPPED).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[],
    sq: &[(0.1, 1.0, Both), (0.28, 0.92, Both), (0.54, 1.05, Both), (0.7, 1.0, Both),
        (0.96, 0.82, Both), (1.2, 0.92, Both), (1.34, 0.74, Both), (1.44, 1.18, Out),
        (1.8, 1.08, Both), (2.12, 1.0, Both), (2.17, 0.82, Out), (2.3, 0.9, Both),
        (2.7, 0.8, Both), (2.96, 1.1, Out), (3.4, 1.0, Both), (3.46, 0.66, Out),
        (3.66, 1.08, Over), (3.8, 1.0, Both), (4.1, 0.97, Both), (4.26, 0.86, Both),
        (4.36, 1.08, Out), (4.6, 0.88, Both), (4.68, 1.05, Both), (4.9, 0.9, Both),
        (5.05, 1.0, Both), (5.3, 1.0, Both), (5.4, 1.04, Both), (5.5, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.28, -0.07, Both), (0.54, 0.06, Both), (0.64, -0.12, Both),
        (0.94, -0.14, Both), (1.02, 0.04, Both), (1.24, 0.16, Both), (1.34, 0.12, Both),
        (1.5, -0.1, Both), (1.8, -0.05, Both), (2.1, -0.22, Both), (2.66, -0.3, Both),
        (2.78, 0.1, Lin), (2.94, 0.3, Both), (3.0, 0.0, Both), (3.42, 0.0, Both),
        (3.5, -0.2, Out), (3.7, 0.04, Over), (3.9, 0.0, Both), (4.3, -0.06, Both),
        (5.2, -0.06, Both), (5.5, 0.1, Both), (6.25, 0.1, Both), (6.45, 0.0, Both)],
    up: [
        &[(1.3, 0.0, Both), (1.44, 17.25, Out), (1.9, 20.25, Both), (2.1, 21.75, Both),
            (2.7, 24.75, Both), (3.42, 20.25, Both), (3.7, 2.25, Both), (4.24, -2.25, Both),
            (4.36, 21.75, Out), (4.6, 14.25, Both), (4.72, 21.75, Both), (5.0, 0.0, Both),
            (5.5, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.28, -3.75, Both), (0.5, 11.25, Over), (0.95, 11.25, Both),
            (1.86, 20.25, Both), (2.1, 21.75, Both), (2.7, 24.75, Both), (3.42, 20.25, Both),
            (3.7, 2.25, Both), (4.24, -2.25, Both), (4.36, 21.75, Out), (4.6, 14.25, Both),
            (4.72, 21.75, Both), (5.0, 0.0, Both), (5.5, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.1, 1.0, Both), (0.26, 0.3, Both), (0.36, 0.3, Both), (0.52, 1.0, Both)],
    ],
    look: [
        &[(0.08, 0.0, Both), (0.2, 4.0, Both), (0.6, 2.0, Both), (0.68, -4.0, Both),
            (0.94, -3.0, Both), (1.02, 4.0, Both), (1.9, 4.0, Both), (2.04, -3.0, Both),
            (2.9, -5.0, Both), (3.42, 0.0, Both), (3.7, 5.0, Out), (5.4, 5.0, Both),
            (6.3, 4.0, Both), (6.5, 0.0, Both)],
        &[(0.9, 0.0, Both), (1.0, 2.4, Both), (1.34, 1.6, Both), (1.5, -3.2, Both),
            (1.9, -2.4, Both), (2.04, 2.4, Both), (2.9, -1.2, Both), (3.42, 0.0, Both),
            (3.72, -2.4, Both), (5.4, -2.4, Both), (6.0, 0.0, Both)],
    ],
    open: &[(1.8, 1.0, Both), (1.92, 1.35, Out), (2.2, 1.1, Both), (3.4, 1.0, Both),
        (5.36, 1.0, Both), (5.44, 1.2, Both), (5.7, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.0, Flat, Flat), (1.34, Squeeze, Squeeze), (1.84, Dot, Dot),
        (2.2, Happy, Happy), (3.4, Squeeze, Squeeze), (3.58, Dot, Dot), (3.96, Happy, Happy),
        (5.3, Dot, Dot)],
    blinks: &[0.74, 3.84, 5.9, 6.7],
    ..Tracks::REST
};
#[rustfmt::skip]
const AIM: &[Key] = &[(0.3, -1.2, Both), (0.56, 0.5, Over), (0.8, 0.3, Both), (1.0, -0.7, Both)];
#[rustfmt::skip]
const HOME: &[Key] = &[(5.5, -76.0, Both), (6.35, 0.0, Lin)];
#[rustfmt::skip]
const SIZE: &[Key] = &[(5.3, 1.0, Both), (5.42, 1.03, Out), (5.7, 0.0, In)];
/// The two strokes, the ride, the flight.
const SHORT: (f64, f64) = (1.0, 1.26);
const LONG: (f64, f64) = (1.34, 1.84);
const RIDE: (f64, f64) = (2.2, 2.74);
const FLIGHT: (f64, f64) = (2.94, 3.42);
/// On the slope the pet is the double, turned to it: from when to when it
/// settles there.
const SITS: (f64, f64) = (1.98, 2.16);
#[rustfmt::skip]
const TILT: &[Key] = &[(SITS.0, 0.2, Both), (SITS.1, 0.845, Both), (2.66, 0.845, Both),
    (2.8, -0.65, Both)];
const DROPPED: f64 = 1.88;

const FLOOR: f64 = 216.0;
const MIDDLE: f64 = 140.0;
const TICK: [Vec2; 3] = [
    Vec2 { x: 100.0, y: 168.0 },
    Vec2 { x: 142.0, y: 200.0 },
    Vec2 { x: 238.0, y: 92.0 },
];
const GREEN: [u32; 3] = [0x4DB56A, 0x8FE0A4, 0x35864C];
/// The pet keeps this far behind its brush.
const BEHIND: f64 = 42.0;

fn mix(a: Vec2, b: Vec2, u: f64) -> Vec2 {
    Vec2::new(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u)
}

fn tip(t: f64) -> Vec2 {
    if t < LONG.0 {
        mix(TICK[0], TICK[1], part(t, SHORT.0, SHORT.1))
    } else {
        mix(TICK[1], TICK[2], Both.at(part(t, LONG.0, LONG.1)))
    }
}

/// Height of the soles on the tick at an offset of the pet.
fn slope(x: f64) -> f64 {
    let x = MIDDLE + x;
    let far = if x > TICK[1].x { TICK[2] } else { TICK[0] };
    let y = TICK[1].y + (x - TICK[1].x) * (far.y - TICK[1].y) / (far.x - TICK[1].x);
    FLOOR - y + 9.0
}

/// Where the pet is: painting, on the top, riding down, up the short side and off.
fn place(t: f64) -> (f64, f64) {
    let top = TICK[2].x - BEHIND - MIDDLE;
    match t {
        _ if t < SHORT.0 => (sample(t, &[(0.6, 0.0, Both), (0.98, -82.0, Lin)]), 0.0),
        _ if t < LONG.1 => {
            let at = tip(t);
            let climbed = (TICK[1].y - at.y) / (TICK[1].y - TICK[2].y);
            let up = if t > LONG.0 {
                climbed * (178.0 - TICK[2].y)
            } else {
                0.0
            };
            (at.x - BEHIND - MIDDLE, up)
        }
        _ if t < RIDE.0 => {
            let hangs = 178.0 - TICK[2].y;
            let x = top + 4.0 * part(t, LONG.1, 2.04);
            let up = [
                (LONG.1, hangs, Both),
                (1.96, hangs + 9.0, Out),
                (2.14, slope(top + 4.0), In),
            ];
            (x, sample(t, &up))
        }
        _ if t < FLIGHT.0 => {
            let ride = [
                (RIDE.0, top + 4.0, Both),
                (RIDE.1, 2.0, In),
                (FLIGHT.0, -36.0, Lin),
            ];
            let x = sample(t, &ride);
            (x, slope(x))
        }
        _ if t < FLIGHT.1 => {
            let u = part(t, FLIGHT.0, FLIGHT.1);
            (
                -36.0 - 40.0 * u,
                slope(-36.0) * (1.0 - u) + 184.0 * u * (1.0 - u),
            )
        }
        _ => (sample(t, HOME), 0.0),
    }
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    (act.x, act.lift) = place(t);
    for (from, to) in [(0.6, 0.98), SHORT, (5.5, 6.35)] {
        act.stride((from, to), (place(from).0, place(to).0));
    }
    act.hop(&[(4.3, 4.58, 11.0), (4.62, 4.86, 8.0)]);
    if (1.86..FLIGHT.0).contains(&t) {
        act.tuck = 0.0;
    } else if act.lift > 2.0 {
        act.tuck = 1.0;
    }
    act.hidden = (SITS.0..FLIGHT.1).contains(&t);
    if (SHORT.0 - 0.1..LONG.1 + 0.1).contains(&t) {
        let body = Body::of(&act.pose());
        let y = (tip(t).y - 14.0).clamp(f64::from(body.top) - 6.0, f64::from(body.bottom) - 6.0);
        let hold = part(t, SHORT.0 - 0.1, SHORT.0) - part(t, LONG.1, LONG.1 + 0.1);
        act.touch(1, Vec2::new(f64::from(body.right()) + 12.0, y), hold);
    }
    act.pose()
}

fn tick(b: &mut Brush<'_>, t: f64) {
    if !(SHORT.0..5.7).contains(&t) {
        return;
    }
    let size = sample(t, SIZE);
    if size < 0.06 {
        return;
    }
    let jar = if t > LONG.1 {
        3.0 * (-5.0 * (t - LONG.1)).exp() * ((t - LONG.1) * 40.0).sin().abs()
    } else {
        0.0
    };
    let corner = if t < SHORT.1 { tip(t) } else { TICK[1] };
    let mut strokes = vec![(TICK[0], corner)];
    if t > LONG.0 {
        strokes.push((TICK[1], tip(t)));
    }
    let middle = Vec2::new(165.0, 150.0);
    for (rgb, down, wide) in [
        (GREEN[2], 5.0, 17.0),
        (GREEN[0], 0.0, 17.0),
        (GREEN[1], -5.0, 5.0),
    ] {
        let wide = (wide * size).max(2.0);
        for &(from, to) in &strokes {
            let n = ((to.x - from.x).hypot(to.y - from.y) / 2.0) as i32 + 1;
            for i in 0..=n {
                let at = mix(from, to, f64::from(i) / f64::from(n));
                let x = middle.x + (at.x - middle.x) * size - wide / 2.0;
                let y = middle.y + (at.y + down - middle.y) * size - wide / 2.0 - jar;
                b.bar(grid(x), grid(y), px(wide), px(wide), rgb);
            }
        }
    }
}

fn brush(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let mut hand = stage.palm(1);
    let mut angle = sample(t, AIM);
    let mut to = Vec2::new(hand.x + 26.0 * angle.cos(), hand.y - 26.0 * angle.sin());
    if t < DROPPED {
        to = mix(to, tip(t), Both.at(part(t, SHORT.0 - 0.16, SHORT.0)));
    } else {
        // Tossed away over the end of the stroke.
        let u = (t - DROPPED) / 0.5;
        let from = pose(DROPPED);
        hand = super::cast::palm(&Body::of(&from), &from, 1);
        // It goes on turning from the way it was held.
        let held = tip(DROPPED);
        let long = (held.x - hand.x).hypot(held.y - hand.y);
        let long = long + (26.0 - long) * part(u, 0.0, 0.3);
        angle = (hand.y - held.y).atan2(held.x - hand.x) + 9.0 * u;
        hand = Vec2::new(hand.x + 110.0 * u, hand.y - 50.0 * u + 190.0 * u * u);
        to = Vec2::new(hand.x + long * angle.cos(), hand.y - long * angle.sin());
        if hand.y > FLOOR - 24.0 {
            return;
        }
    }
    let (dx, dy) = (to.x - hand.x, to.y - hand.y);
    let long = dx.hypot(dy).max(1.0);
    let (dx, dy) = (dx / long, dy / long);
    let from_tip = |back: f64| Vec2::new(to.x - back * dx, to.y - back * dy);
    let b = &mut *stage.brush;
    let end = Vec2::new(hand.x - 4.0 * dx, hand.y - 4.0 * dy);
    b.line(end, from_tip(12.0), 5, 0xC99A6A);
    b.line(from_tip(14.0), from_tip(9.0), 10, 0xA9B4C6);
    b.line(from_tip(8.0), to, 10, GREEN[0]);
}

fn behind(stage: &mut Stage<'_, '_>) {
    tick(stage.brush, stage.t);
    if let Some(u) = life(stage.t, 5.62, 0.5) {
        let far = Out.at(u);
        for i in 0..12 {
            let (sin, cos) = (TAU * i as f64 / 12.0).sin_cos();
            let (x, y) = (165.0 + 80.0 * far * cos, 150.0 - 60.0 * far * sin);
            let size = if u < 0.6 { 2 } else { 1 };
            stage.brush.star(x, y, size, [GREEN[0], 0xF2BC4B][i % 2]);
        }
    }
    if (0.3..0.44).contains(&stage.t) {
        brush(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (0.44..2.5).contains(&t) {
        brush(stage);
        if t < DROPPED {
            stage.arm(1);
        }
    }
    if (SITS.0..FLIGHT.1).contains(&t) {
        let (x, up) = place(t);
        let spin = Both.at(part(t, FLIGHT.0, 3.4));
        let tilt = sample(t, TILT);
        let turn = tilt + (TAU - tilt) * spin;
        // Its soles are on the edge of the stroke, across the slope.
        let on = part(t, SITS.0, SITS.1) - part(t, FLIGHT.0, FLIGHT.0 + 0.16);
        let sq = 1.0 + (sample(t, ACT.sq) - 1.0) * on;
        let high = 30.0 * sq + 8.5 * on;
        let foot = Vec2::new(MIDDLE + x, FLOOR - up + 9.0 * on);
        let straight = Vec2::new(foot.x, foot.y - 30.0);
        let across = Vec2::new(foot.x - high * turn.sin(), foot.y - high * turn.cos());
        let doll = Doll {
            at: mix(straight, across, on),
            turn,
            arms: [1.0; 2],
            swing: 3.0 * on * (t * 30.0).sin(),
            mood: if t < 2.2 { Dot } else { Happy },
            ..Doll::STANDING
        };
        stage.doll(&doll.squash(sq));
    }
    let bottom = f64::from(stage.body.bottom);
    let b = &mut *stage.brush;
    for i in 0..9 {
        // Drops of paint.
        let from = 1.06 + 0.084 * i as f64;
        if let Some(u) = life(t, from, 0.4) {
            let at = tip(from);
            let y = at.y + 12.0 + 40.0 * u * u;
            if y < FLOOR - 4.0 {
                b.bar(at.x + 16.0 * (chance(i, 0) - 0.5) * u, y, 4, 4, GREEN[0]);
            }
        }
    }
    if (2.24..2.9).contains(&t) {
        for k in 0..3 {
            let far = f64::from(k);
            let from = Vec2::new(head.x + 34.0 + 8.0 * far, bottom - 30.0 + 12.0 * far);
            let to = Vec2::new(from.x + 14.0, from.y - 16.0);
            b.line(from, to, 2, [0xB4BAC6, 0x969DAC][k as usize % 2]);
        }
    }
    b.kick(MIDDLE - 76.0, FLOOR, (t - FLIGHT.1) / 0.4, 56.0, 9);
    for (from, x, y) in [
        (3.75, 232.0, 84.0),
        (4.0, 128.0, 150.0),
        (4.25, 196.0, 120.0),
    ] {
        if let Some(u) = life(t, from, 0.4) {
            let size = if (0.25..0.7).contains(&u) { 3 } else { 2 };
            b.star(x, y, size, 0xF2BC4B);
        }
    }
}
