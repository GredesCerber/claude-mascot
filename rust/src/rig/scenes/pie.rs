//! Scene 19, pie: only one slice. And then all the others.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, Art, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{Body, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Over, Step};
use Mood::{Angry, Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 19,
    pose,
    holds: |t| {
        let whole = (4.06..4.2).contains(&t);
        [whole, whole || (2.04..2.42).contains(&t)]
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(1.0, 0.0, Both), (1.7, 5.0, Both), (5.74, 5.0, Both), (5.9, 0.0, Both)],
    sq: &[(0.36, 1.0, Both), (0.42, 0.92, Out), (0.6, 1.0, Both), (0.9, 1.06, Both),
        (1.7, 1.04, Both), (1.78, 0.88, Out), (1.95, 1.0, Both), (3.1, 1.0, Both),
        (3.3, 1.04, Both), (3.6, 0.84, Both), (3.82, 0.8, Both), (4.0, 1.08, Out),
        (4.8, 1.0, Both), (5.0, 0.98, Both), (5.3, 0.94, Both), (5.41, 0.9, Both),
        (5.48, 1.12, Out), (5.62, 0.96, Both), (5.73, 0.88, Both), (5.8, 1.16, Out),
        (6.0, 0.96, Both), (6.2, 1.0, Both)],
    lean: &[(0.8, 0.0, Both), (1.05, 0.16, Both), (1.6, 0.2, Both), (1.75, 0.0, Both),
        (1.94, 0.12, Both), (2.2, 0.0, Both), (3.0, 0.0, Both), (3.6, 0.16, Both),
        (3.84, 0.2, Both), (4.04, -0.05, Over), (4.4, 0.0, Both), (4.9, 0.0, Both),
        (5.1, -0.04, Both), (5.3, 0.03, Both), (5.6, 0.0, Both)],
    crouch: &[(4.3, 0.0, Both), (4.8, 6.0, Both), (5.42, 6.0, Both), (5.8, 0.0, Both)],
    spread: &[(4.3, 0.0, Both), (4.8, 3.0, Both), (5.42, 3.0, Both), (5.8, 0.0, Both)],
    up: [
        &[(3.8, 0.0, Both), (4.06, -6.0, Both), (4.8, -6.0, Both), (4.96, -4.5, Both),
            (5.12, -8.25, Both), (5.28, -4.5, Both), (5.42, 2.25, Both), (5.8, 12.75, Out),
            (6.1, 0.0, Both)],
        &[(0.8, 0.0, Both), (1.1, 5.25, Both), (1.7, 5.25, Both), (2.2, -6.0, Both),
            (2.9, -5.25, Both), (3.05, 0.0, Both), (4.06, -6.0, Both), (4.8, -6.0, Both),
            (4.96, -8.25, Both), (5.12, -4.5, Both), (5.28, -8.25, Both), (5.42, 2.25, Both),
            (5.8, 12.75, Out), (6.1, 0.0, Both)],
    ],
    over: [
        &[(3.94, 0.0, Both), (4.08, 14.0, Both), (4.8, 14.0, Both), (4.95, 10.0, Both),
            (5.4, 10.0, Both), (5.6, 0.0, Both)],
        &[(2.1, 0.0, Both), (2.26, 24.0, Both), (2.86, 24.0, Both), (3.0, 0.0, Both),
            (3.94, 0.0, Both), (4.08, 14.0, Both), (4.8, 14.0, Both), (4.95, 10.0, Both),
            (5.4, 10.0, Both), (5.6, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (2.1, 4.5, Both), (2.24, 0.5, Both),
            (2.9, 0.0, Both), (3.06, -5.5, Out), (3.26, -5.5, Both), (3.34, 5.5, Out),
            (3.5, 5.5, Both), (3.58, 0.0, Both), (3.72, 5.0, Out), (4.0, 3.0, Both),
            (4.1, 0.0, Both), (6.0, 4.0, Both), (6.3, 4.0, Both), (6.45, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.0, Both), (0.3, -2.8, Both), (0.42, 0.0, Both),
            (1.0, -1.6, Both), (1.7, -0.8, Both), (1.9, 2.0, Both), (2.24, 0.8, Both),
            (2.9, 0.0, Both), (3.72, 2.0, Both), (4.1, 0.0, Both), (6.0, 2.4, Both),
            (6.3, 2.4, Both), (6.45, 0.0, Both)],
    ],
    open: &[(0.78, 1.0, Both), (0.9, 0.4, Both), (1.0, 0.0, Both), (1.7, 0.0, Both),
        (1.78, 1.2, Over), (2.0, 1.0, Both), (5.44, 1.0, Both), (5.52, 1.3, Both),
        (5.66, 1.0, Both), (5.76, 1.0, Both), (5.82, 1.35, Both), (6.05, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.3, Happy, Happy), (2.9, Dot, Dot), (3.72, Angry, Angry),
        (4.1, Squeeze, Squeeze), (4.84, Happy, Happy), (5.4, Dot, Dot)],
    blinks: &[3.62, 5.6, 6.2, 6.6],
    ..Tracks::REST
};
#[rustfmt::skip]
const BELLY: &[Key] = &[(2.42, 1.0, Both), (2.8, 1.05, Both), (4.2, 1.05, Both),
    (4.84, 1.5, Both), (5.42, 1.52, Both), (5.5, 1.28, Over), (5.74, 1.28, Both),
    (5.84, 1.0, Over)];
#[rustfmt::skip]
const DROP: &[Key] = &[(0.02, -230.0, Both), (0.4, 0.0, In), (0.47, -5.0, Out), (0.54, 0.0, In),
    (6.0, 0.0, Both), (6.1, 2.0, Both), (6.4, -240.0, In)];
#[rustfmt::skip]
const BITES: &[Key] = &[(2.3, 0.0, Both), (2.42, 0.34, Step), (2.6, 0.67, Step),
    (2.78, 1.0, Step)];
const FLOOR: f64 = 216.0;
const PLACE: f64 = 216.0;
const CRUST: [u32; 3] = [0xE0A048, 0xF6CC7E, 0xA96A2A];
const FILLING: u32 = 0xC43C5A;
const SMELL: [u32; 2] = [0xF0A85A, 0xF9D09A];
const SLICE: [&str; 7] = [
    "......LLLL",
    "...LLLLCCC",
    "LLLCCCCCCC",
    "FFFFFFFFFC",
    ".FFFFFFFFC",
    "..CCCCCCCC",
    "...DDDDDDD",
];
/// What the whole pie loses, bite by bite.
const HOLES: [(f64, f64); 9] = [
    (0.0, 34.0),
    (-16.0, 30.0),
    (16.0, 30.0),
    (-4.0, 16.0),
    (10.0, 14.0),
    (-30.0, 20.0),
    (30.0, 20.0),
    (-22.0, 6.0),
    (24.0, 6.0),
];

/// All of it, dish aside: from when to when it is pulled to the mouth.
const PULL: (f64, f64) = (3.82, 4.06);

fn pulled(t: f64) -> f64 {
    Both.at(part(t, PULL.0, PULL.1))
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.fat = sample(t, BELLY);
    // Follows its nose, off the ground.
    let float = [
        (1.0, 0.0, Both),
        (1.2, 7.0, Both),
        (1.6, 7.0, Both),
        (1.72, 0.0, In),
    ];
    act.lift = sample(t, &float);
    act.tuck = 0.4;
    act.hop(&[(5.42, 5.58, 6.0), (5.74, 5.9, 6.0)]);
    let chew = |from: f64, long: f64| (part(t, from, from + long) * TAU).sin();
    for bite in [2.38, 2.56, 2.74] {
        act.sq += 0.035 * chew(bite, 0.16);
    }
    for bite in [4.19, 4.33, 4.47, 4.61, 4.75] {
        act.sq += 0.08 * chew(bite, 0.14);
    }
    let take = [
        (1.8, 0.0, Both),
        (1.94, 1.0, Both),
        (1.98, 1.0, Both),
        (2.14, 0.0, Both),
    ];
    act.touch(1, Vec2::new(PLACE - 34.0, FLOOR - 16.0), sample(t, &take));
    let drag = [
        (3.7, 0.0, Both),
        (3.82, 1.0, Both),
        (3.94, 1.0, Both),
        (4.04, 0.0, Both),
    ];
    // The hand goes with the pie as far as an arm at the side can.
    let edge = PLACE - 24.0 - 71.0 * pulled(t);
    let side = f64::from(Body::of(&act.pose()).right()) + 1.0;
    let at = Vec2::new(edge.max(side), FLOOR - 14.0);
    act.touch(1, at, sample(t, &drag));
    act.pose()
}

/// Side view on a dish: the color `x` off the middle and `up` over the floor.
fn pie(x: f64, up: f64, bitten: usize, sliced: bool) -> Option<u32> {
    if HOLES[..bitten]
        .iter()
        .any(|&(u, v)| (x - u).hypot(up - v) < 13.0)
    {
        return None;
    }
    if sliced && x < -16.0 {
        // The cut shows what is inside.
        return match up {
            _ if x < -20.0 => None,
            _ if (4.0..22.0).contains(&up) => Some(FILLING),
            _ if (22.0..26.0).contains(&up) => Some(CRUST[1]),
            _ => None,
        };
    }
    let column = (x / 2.0).floor() * 2.0;
    for slit in [-16.0, 0.0, 16.0] {
        let low = if slit == 0.0 { 24.0 } else { 22.0 };
        if (slit - 2.0..slit + 2.0).contains(&x) && (low..low + 6.0).contains(&up) {
            return Some(FILLING);
        }
    }
    let dome = (1.0 - (column / 31.0).powi(2)).max(0.0).sqrt();
    let dome = 2.0 * (6.0 * dome).round();
    if x.abs() < 30.0 && (20.0..20.0 + dome).contains(&up) {
        let light = dome > 9.0 && x < 0.0;
        return Some(CRUST[usize::from(light)]);
    }
    if (20.0..24.0).contains(&up) && x.abs() < 38.0 {
        return ((x + 38.0).rem_euclid(8.0) < 6.0).then_some(CRUST[1]);
    }
    let row = ((up - 2.0) / 2.0).floor() * 2.0;
    if !(0.0..18.0).contains(&row) || x.abs() >= grid(26.0 + 0.75 * row) {
        return None;
    }
    let lattice = (x + 32.0).rem_euclid(12.0) < 4.0 && (8.0..14.0).contains(&up);
    Some(match row {
        _ if row < 2.0 => CRUST[2],
        _ if lattice || row < 10.0 => CRUST[0],
        _ if row > 12.0 => CRUST[1],
        _ => FILLING,
    })
}

/// The smell reaches out and beckons with a finger.
fn smell(b: &mut Brush<'_>, t: f64, nose: Vec2) {
    let from = sample(t, &[(0.62, 0.0, Both), (0.95, 1.0, Out)]);
    let to = sample(t, &[(1.6, 0.0, Both), (1.84, 1.0, In)]);
    for k in 0..48 {
        let v = f64::from(k) / 47.0;
        if v < to || v > from {
            continue;
        }
        let x = PLACE - 8.0 + (nose.x - PLACE + 8.0) * v;
        let y = FLOOR - 40.0 + (nose.y - FLOOR + 40.0) * v - 34.0 * (PI * v).sin();
        let y = y + 4.0 * (v * 11.0 - t * 9.0).sin();
        let w = if v < 0.8 { 6 } else { 8 };
        b.bar(grid(x), grid(y), w, w - 2, SMELL[usize::from(k % 6 < 2)]);
    }
    if from > 0.98 && to < 0.3 {
        let q = 0.5 + 0.5 * (t * 13.0).sin();
        let base = Vec2::new(nose.x + 2.0, nose.y);
        let tip = Vec2::new(base.x + 5.0 * q, base.y - 9.0 + 3.0 * q);
        b.line(base, tip, 6, SMELL[0]);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let hand = stage.palm(1);
    let mouth = Vec2::new(head.x, f64::from(stage.body.bottom) - 18.0);
    let b = &mut *stage.brush;
    let floor = FLOOR + sample(t, DROP).min(0.0);
    if floor > 0.0 {
        b.bar(PLACE - 40.0, floor - 4.0, 80, 2, 0xA9BACF);
        b.bar(PLACE - 30.0, floor - 2.0, 60, 2, 0x8CA3BF);
    }
    if t < PULL.0 {
        b.shape(PLACE, floor - 2.0, 44.0, 0.0, |x, up| {
            pie(x, up + 2.0, 0, t > 1.98)
        });
    } else if t < 4.84 {
        let k = pulled(t);
        let eaten = 9.0 * part(t, 4.12, 4.8);
        let chew = if k > 0.9 { 1.5 * (t * 60.0).sin() } else { 0.0 };
        let low = (mouth.y + 21.0).min(FLOOR - 2.0);
        // Without the first slice its middle is further to the right.
        let x = PLACE + (mouth.x - 5.0 - PLACE) * k + chew;
        let y = FLOOR + (low - FLOOR) * k - 4.0 * (PI * k).sin();
        b.shape(x, y, 44.0, 0.0, |x, up| pie(x, up, eaten as usize, true));
        stage.arm(1);
        stage.arm(0);
        let b = &mut *stage.brush;
        for i in 0..14 {
            if let Some(v) = life(t, 4.12 + 0.05 * i as f64, 0.35) {
                let x = head.x + (chance(i, 0) - 0.3) * 60.0 + 40.0 * (chance(i, 1) - 0.5) * v;
                let y = mouth.y - 6.0 - 30.0 * v * (1.0 - v) + 30.0 * v * v;
                b.bar(
                    x,
                    y.min(FLOOR - 6.0),
                    4,
                    4,
                    [CRUST[0], FILLING, CRUST[1]][i % 3],
                );
            }
        }
    }
    let b = &mut *stage.brush;
    if (0.62..1.84).contains(&t) {
        smell(b, t, Vec2::new(head.x + 32.0, head.y + 4.0));
    }
    if (1.98..3.05).contains(&t) {
        let gone = (10.0 * sample(t, BITES)) as usize;
        let g = Both.at(part(t, 1.98, 2.24));
        let from = Vec2::new(PLACE - 32.0, FLOOR - 14.0);
        let x = from.x + (hand.x - 8.0 - from.x) * g;
        let y = from.y + (hand.y - 1.0 - from.y) * g - 4.0 * (PI * g).sin();
        let b = &mut *stage.brush;
        if gone < 10 {
            let colors = [
                (b'L', CRUST[1]),
                (b'C', CRUST[0]),
                (b'F', FILLING),
                (b'D', CRUST[2]),
            ];
            let rows = SLICE.map(|row| &row[gone..]);
            let slice = Art::new(&rows, &colors).col(5.0 - gone as f64);
            b.art(x, y, &slice.size(1.5, 1.5));
        }
        stage.arm(1);
        let b = &mut *stage.brush;
        for i in 0..6 {
            if let Some(v) = life(t, 2.42 + 0.09 * i as f64, 0.3) {
                let x = head.x + 6.0 + 28.0 * (chance(i, 0) - 0.5) * v;
                let y = head.y + 30.0 + 26.0 * v * v;
                b.bar(x, y.min(FLOOR - 4.0), 2, 2, CRUST[0]);
            }
        }
    }
    let b = &mut *stage.brush;
    for (from, r) in [(5.42, 7.0), (5.74, 11.0)] {
        // Excuse me. Aside, under the eyes.
        let u = (t - from) / 0.45;
        let burp = Puff {
            r,
            n: 4,
            rise: 8.0,
            ..Puff::SMOKE
        };
        b.puff(
            mouth.x + 10.0 + 46.0 * Out.at(u.clamp(0.0, 1.0)),
            mouth.y + 10.0 - 30.0 * u * u,
            u,
            &burp,
        );
    }
    b.kick(PLACE, FLOOR, (t - 0.4) / 0.35, 44.0, 8);
    let ping = bump(t, 4.9, 5.3);
    if ping > 0.0 {
        b.star(
            PLACE + 14.0,
            FLOOR - 8.0,
            if ping > 0.5 { 3 } else { 2 },
            0xF2BC4B,
        );
    }
}
