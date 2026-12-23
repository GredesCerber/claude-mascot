//! Scene 61, sound sleep: the alarm clock gives up first.
use super::cast::{palm, Act, Mood, Tracks};
use super::paint::{Art, Colors};
use super::{Scene, Stage};
use crate::rig::draw::{Body, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Lin, Out};
use Mood::{Dot, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 61,
    pose,
    holds: |t| [false, (4.1..THROWN).contains(&t)],
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    sq: &[(0.05, 1.0, Both), (0.3, 1.14, Both), (0.5, 1.16, Both), (0.66, 1.02, Both),
        (0.72, 0.84, Out), (0.9, 1.0, Both), (1.3, 0.84, Both), (5.9, 0.84, Both),
        (5.98, 1.14, Out), (6.2, 1.04, Both), (6.5, 1.0, Both)],
    lean: &[(0.05, 0.0, Both), (0.3, -0.06, Both), (0.6, 0.04, Both), (0.9, 0.0, Both),
        (1.05, 0.06, Both), (1.35, -0.05, Both), (4.0, -0.05, Both), (4.14, -0.1, Both),
        (4.3, 0.1, Both), (4.6, 0.06, Both), (4.9, -0.05, Both), (5.9, -0.05, Both),
        (6.0, 0.04, Both), (6.3, 0.0, Both)],
    crouch: &[(0.9, 0.0, Both), (1.3, 9.0, Both), (5.9, 9.0, Both), (5.98, 0.0, Both)],
    spread: &[(0.9, 0.0, Both), (1.3, 6.0, Both), (5.97, 6.0, Both), (6.08, 0.0, Both)],
    up: [
        &[(0.05, 0.0, Both), (0.3, 23.25, Both), (0.52, 24.75, Both), (0.66, 5.25, Both),
            (0.9, 0.0, Both), (1.3, -5.25, Both), (5.9, -5.25, Both), (6.0, 12.75, Out),
            (6.35, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.3, 23.25, Both), (0.52, 24.75, Both), (0.66, 5.25, Both),
            (0.9, 0.0, Both), (1.3, -5.25, Both), (4.3, -0.75, Both), (4.62, -0.75, Both),
            (4.9, -5.25, Both), (5.9, -5.25, Both), (6.0, 12.75, Out), (6.35, 0.0, Both)],
    ],
    arm: [
        &[],
        &[],
    ],
    look: [
        &[(5.96, 0.0, Both), (6.04, 5.5, Both), (6.6, 5.5, Both), (6.8, 0.0, Both)],
        &[(5.94, 0.0, Both), (6.05, 0.0, Both), (6.6, -0.4, Both), (6.8, 0.0, Both)],
    ],
    open: &[(0.8, 1.0, Both), (1.0, 0.55, Both), (1.1, 0.7, Both), (1.28, 0.0, Both),
        (5.92, 0.0, Both), (5.98, 1.35, Out), (6.4, 1.2, Both), (6.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.18, Squeeze, Squeeze), (0.6, Dot, Dot)],
    blinks: &[6.72],
    ..Tracks::REST
};
#[rustfmt::skip]
const CLOCK: &[Key] = &[(2.0, 312.0, Both), (2.75, 210.0, Lin), (5.98, 210.0, Both),
    (6.62, 320.0, Lin)];
#[rustfmt::skip]
const CAP: &[Key] = &[(0.3, 190.0, Both), (0.66, 0.0, In), (0.72, 7.0, Out), (0.8, 0.0, In)];
/// The cap leaves the hand and comes down on the clock.
const THROWN: f64 = 4.28;
const COVERED: f64 = 4.62;
/// The bubble bursts.
const WAKES: f64 = 5.94;

const FLOOR: f64 = 216.0;
const INK: u32 = 0x211A1C;
const RED: [u32; 2] = [0xE5405E, 0xB2324A];
const NIGHTCAP: [&str; 11] = [
    "...........PPPPPPP............",
    "........PPPPPPPPPPPPP.........",
    "......PPLLPPPPPPPPPPPPPP......",
    ".....PLLPPPPPPPPPPPPPPPPPP....",
    "....PPLPPPPPPPPPPPDDPPPPPPPP..",
    "....PPPPPPPPPPPPPPPP.DDPPPPPP.",
    "...PPPPPPPPPPPPPPPPPP...DPPPP.",
    "...PPPPPPPPPPPPPPPPPP....YYYY.",
    "..WWWWWWWWWWWWWWWWWWWW..YYYYYY",
    "..WWWWWWWWWWWWWWWWWWWW..YYYYYY",
    "..WWWWWWWWWWWWWWWWWWWW...YYYY.",
];
const NIGHT: Colors = &[
    (b'P', 0x5B6FC4),
    (b'L', 0x93A5E8),
    (b'D', 0x45569E),
    (b'W', 0xAAB8F0),
    (b'Y', 0xF2BC4B),
];
/// From the middle of the brim to the pompom.
const POMPOM: Vec2 = Vec2 { x: 24.0, y: -4.0 };

fn snore(t: f64) -> f64 {
    0.5 - 0.5 * (TAU * (t - 1.3) / 1.5).cos()
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (1.3..6.0).contains(&t) {
        let sleeps = part(t, 1.3, 1.6) * (1.0 - part(t, 5.9, 6.0));
        act.sq += 0.07 * (snore(t) - 0.5) * sleeps;
        act.breath = 1.0 - sleeps;
    }
    if (2.95..COVERED).contains(&t) {
        act.shake = 0.7 * (t * 90.0).sin();
    }
    act.hop(&[(5.96, 6.14, 6.0)]);
    if (3.9..4.5).contains(&t) {
        // Takes the cap by the pompom and swings it over.
        let body = Body::of(&act.pose());
        let pompom = Vec2::new(
            f64::from(body.center) + POMPOM.x,
            f64::from(body.top) + 4.0 + POMPOM.y,
        );
        let swing = sample(t, &[(4.12, 0.0, Both), (THROWN, 1.0, In)]);
        let at = Vec2::new(
            pompom.x + 6.0 + 16.0 * swing,
            pompom.y - 22.0 * (PI * 0.7 * swing).sin(),
        );
        let hold = [
            (3.9, 0.0, Both),
            (4.08, 1.0, Both),
            (4.3, 1.0, Both),
            (4.5, 0.0, Both),
        ];
        act.touch(1, at, sample(t, &hold));
    }
    act.pose()
}

fn clock(b: &mut Brush<'_>, t: f64) {
    let x = sample(t, CLOCK);
    if x > 300.0 {
        return;
    }
    let walks = !(2.75..5.98).contains(&t);
    let rings = (2.95..COVERED).contains(&t);
    // Under the cap it runs down, then dozes off as well.
    let muffled = if t < COVERED {
        0.0
    } else {
        1.0 - part(t, COVERED, 5.1)
    };
    let asleep = t >= 5.1;
    let step = (t * 13.0).sin();
    let mut y = FLOOR - 22.0;
    if walks {
        y -= 8.0 * step.abs();
    } else if rings {
        y -= (3.0 * (t * 38.0).sin().abs()).round();
    } else if asleep {
        y += 1.0 * (t * 4.0).sin();
    }
    let ringing = f64::from(rings);
    let x = x + 2.5 * (t * 90.0).sin() * (ringing + 0.6 * muffled);
    let rock = 0.12 * (t * 45.0).sin() * ringing;
    for side in [-1.0, 1.0] {
        let foot = 11.0 + if walks { 2.0 * step } else { 0.0 };
        let sole = if walks { y + 18.0 } else { FLOOR - 4.0 };
        b.line(
            Vec2::new(x + 8.0 * side, y + 12.0),
            Vec2::new(x + foot * side, sole),
            4,
            RED[1],
        );
        b.disc(
            x + 11.0 * side + 6.0 * rock,
            y - 14.0 - 12.0 * rock * side,
            6.0,
            0xF2BC4B,
        );
    }
    if rings {
        b.bar(x - 2.0 + 7.0 * (t * 60.0).sin(), y - 21.0, 4, 5, 0x7C889B);
    }
    b.disc(x, y, 17.0, RED[0]);
    b.disc(x, y, 13.0, 0xF6F1E7);
    if t > COVERED {
        for side in [-1.0, 1.0] {
            if asleep {
                b.bar(x + 5.0 * side - 3.0, y - 1.0, 6, 2, INK);
            } else {
                b.bar(x + 5.0 * side - 2.0, y - 4.0, 4, 8, INK);
            }
        }
    } else {
        b.bar(x - 1.0, y - 9.0, 2, 10, INK);
        b.bar(x - 1.0, y - 1.0, 8, 2, INK);
        b.bar(x - 1.0, y - 1.0, 2, 2, RED[0]);
    }
    if rings {
        for side in [-1.0, 1.0] {
            for k in 0..3 {
                let r = 24.0 + 6.0 * f64::from(k) + 6.0 * (t * 5.0).fract();
                let from = Vec2::new(x + side * r * 0.8, y - 8.0 - r * 0.55);
                let to = Vec2::new(from.x + side * 4.4, from.y + 7.0);
                b.line(from, to, 2, 0xF2A93B);
            }
        }
    }
    if t >= THROWN {
        cap_on_clock(b, t, Vec2::new(x, y));
    }
}

/// The pompom at the moment the hand lets go.
fn thrown_from() -> Vec2 {
    let pose = pose(THROWN);
    palm(&Body::of(&pose), &pose, 1)
}

fn cap_on_clock(b: &mut Brush<'_>, t: f64, clock: Vec2) {
    let u = part(t, THROWN, COVERED);
    let from = thrown_from();
    let from = Vec2::new(from.x - POMPOM.x, from.y - POMPOM.y);
    let to = Vec2::new(clock.x + 4.0, clock.y - 5.0);
    let bounce = if t > COVERED {
        5.0 * (PI * part(t, COVERED, 4.76)).sin()
    } else {
        0.0
    };
    let x = from.x + (to.x - from.x) * u;
    let y = from.y + (to.y - from.y) * u - 34.0 * (PI * u).sin() - bounce;
    let art = Art::new(&NIGHTCAP, NIGHT).row(11.0);
    b.art(x, y, &art.turn(-0.3 * (PI * u).sin()));
}

fn bubble(b: &mut Brush<'_>, x: f64, y: f64, r: f64) {
    if r > 1.0 {
        b.disc(x, y, r, 0x6DB9E4);
    }
    if r > 4.0 {
        b.disc(x, y, r - 2.0, 0xD5ECF5);
    }
    if r > 6.0 {
        b.bar(x - r * 0.5, y - r * 0.6, 4, 2, 0xFFFFFF);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    clock(stage.brush, t);
    if (0.3..4.08).contains(&t) {
        stage.hat(&NIGHTCAP, NIGHT, sample(t, CAP), 0.0, 0.0);
    } else if (4.08..THROWN).contains(&t) {
        // Hangs from the hand.
        let hand = stage.palm(1);
        let k = part(t, 4.08, 4.14);
        let swing = part(t, 4.12, THROWN);
        let on_head = Vec2::new(head.x, head.y + 4.0);
        let held = Vec2::new(hand.x - POMPOM.x, hand.y - POMPOM.y);
        let x = on_head.x + (held.x - on_head.x) * k;
        let y = on_head.y + (held.y - on_head.y) * k;
        let art = Art::new(&NIGHTCAP, NIGHT).row(11.0);
        stage.brush.art(x, y, &art.turn(-0.1 * swing));
        stage.arm(1);
    }
    let nose = Vec2::new(head.x, stage.eye(1).y + 17.0);
    let b = &mut *stage.brush;
    if (1.3..WAKES).contains(&t) {
        let r = (3.0 + 7.0 * snore(t)) * part(t, 1.3, 1.9);
        bubble(b, nose.x + r * 0.2, nose.y + 1.0 - r * 0.2, r);
    }
    if (WAKES..6.12).contains(&t) {
        let u = (t - WAKES) / 0.18;
        for k in 0..6 {
            let (sin, cos) = (TAU * f64::from(k) / 6.0).sin_cos();
            let at = |r: f64| Vec2::new(nose.x + 4.0 + r * cos, nose.y - 4.0 - r * sin);
            b.line(at(9.0 + 8.0 * u), at(13.0 + 8.0 * u), 2, 0x6DB9E4);
        }
    }
    if (5.1..6.0).contains(&t) {
        let r = 2.0 + 4.0 * (0.5 - 0.5 * (TAU * (t - 5.1) / 0.9).cos());
        bubble(b, sample(t, CLOCK) + 3.0 + r * 0.4, FLOOR - 15.0, r);
    }
}
