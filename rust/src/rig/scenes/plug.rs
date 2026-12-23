//! Scene 27, plug and socket: the cord is one step too short, because the pet
//! is standing on it.
use super::cast::{Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art, Colors};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 27,
    pose,
    holds: |t| [false, (1.1..PLUGGED).contains(&t)],
    behind: |stage| socket(stage.brush, stage.t),
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(1.12, 0.0, Both), (1.8, 12.0, Lin), (1.86, 12.0, Both), (2.02, 16.0, Out),
        (2.6, 16.0, Both), (2.76, 12.0, Both), (3.02, 4.0, Both), (3.2, 18.0, In),
        (3.26, 19.0, Out), (3.44, 4.0, Out), (4.7, 4.0, Both), (5.08, 22.0, Lin),
        (6.26, 22.0, Both), (6.9, 0.0, Lin)],
    sq: &[(0.36, 1.0, Both), (0.42, 0.92, Out), (0.6, 1.0, Both), (0.86, 0.9, Both),
        (1.06, 1.03, Both), (1.8, 1.0, Both), (1.9, 1.05, Both), (2.05, 0.92, Both),
        (2.55, 0.9, Both), (2.7, 0.8, Both), (2.85, 0.97, Both), (3.02, 0.84, Both),
        (3.2, 1.05, Both), (3.27, 0.9, Out), (3.46, 0.7, Out), (3.62, 0.92, Over),
        (3.8, 0.9, Both), (4.15, 0.92, Both), (4.24, 1.1, Out), (4.5, 1.02, Both),
        (4.7, 0.95, Both), (5.1, 1.0, Both), (5.18, 1.1, Out), (5.4, 0.97, Both),
        (5.6, 1.05, Both), (5.8, 0.97, Both), (6.0, 1.02, Both), (6.2, 1.0, Both)],
    lean: &[(0.8, 0.0, Both), (0.9, 0.08, Both), (1.08, -0.03, Both), (1.2, 0.06, Both),
        (1.78, 0.06, Both), (1.86, -0.04, Out), (2.02, 0.26, Over), (2.58, 0.29, Both),
        (2.74, 0.0, Both), (2.98, -0.14, Both), (3.18, 0.3, In), (3.26, 0.1, Both),
        (3.4, -0.28, Out), (3.62, 0.0, Over), (3.8, -0.05, Both), (4.1, -0.14, Both),
        (4.4, -0.1, Both), (4.7, 0.0, Both), (4.95, 0.08, Both), (5.14, 0.16, In),
        (5.4, 0.0, Both), (6.2, 0.0, Both), (6.34, -0.1, Both), (6.8, -0.1, Both),
        (7.0, 0.0, Both)],
    feet: [
        &[(0.0, 0.0, Both)],
        &[(4.3, 0.0, Both), (4.44, 11.0, Over), (4.6, 11.0, Both), (4.7, 0.0, In)],
        &[],
        &[],
    ],
    out: [
        &[],
        &[(1.86, 0.0, Both), (2.02, 3.87, Both), (2.6, 3.87, Both), (2.74, 0.0, Both),
            (3.0, 0.0, Both), (3.2, 3.87, Both), (3.4, 0.0, Both)],
    ],
    up: [
        &[(1.86, 0.0, Both), (2.05, 14.25, Both), (2.6, 15.75, Both), (2.74, -3.75, Both),
            (3.0, 11.25, Both), (3.2, -3.75, Both), (3.36, 21.75, Out), (3.6, -3.75, Both),
            (4.2, -0.75, Both), (4.26, 14.25, Out), (4.6, 0.0, Both), (5.4, 11.25, Both),
            (5.55, 17.25, Both), (5.7, 24.75, Both), (5.85, 17.25, Both), (6.05, 0.0, Both)],
        &[(0.8, 0.0, Both), (0.88, -15.75, Both), (1.08, 2.25, Over), (1.8, 2.25, Both),
            (2.02, 8.25, Both), (2.6, 8.25, Both), (2.74, -3.75, Both), (3.0, -2.25, Both),
            (3.2, 9.75, In), (3.44, -5.25, Out), (3.7, -2.25, Both), (4.24, 3.75, Both),
            (4.8, 5.25, Both), (5.4, 11.25, Both), (5.55, 24.75, Both), (5.7, 17.25, Both),
            (5.85, 24.75, Both), (6.05, 0.0, Both)],
    ],
    look: [
        &[(0.06, 0.0, Both), (0.16, 4.0, Both), (0.44, 4.5, Both), (0.52, -5.0, Out),
            (0.7, -3.0, Both), (0.84, 4.0, Both), (1.86, 5.0, Both), (2.7, 4.0, Both),
            (3.0, 5.0, Both), (3.5, 4.5, Both), (3.72, 4.5, Both), (3.86, 2.5, Both),
            (4.1, -4.5, Both), (4.6, -4.0, Both), (4.72, 4.5, Both), (6.0, 5.0, Both),
            (6.16, 5.0, Both), (6.3, -3.0, Both), (6.85, -3.0, Both), (7.0, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.24, -4.0, Both), (0.4, 0.0, Both),
            (0.6, 3.2, Both), (0.9, 3.2, Both), (1.1, -1.2, Both), (1.8, 0.0, Both),
            (3.5, 0.4, Both), (3.72, 1.6, Both), (3.86, 3.6, Both), (4.6, 4.0, Both),
            (4.74, -0.8, Both), (6.1, 0.0, Both), (6.2, -3.6, Both), (6.36, -4.4, Both),
            (6.5, 0.0, Both)],
    ],
    open: &[(1.84, 1.0, Both), (1.9, 1.3, Out), (2.0, 1.0, Both), (4.18, 1.0, Both),
        (4.26, 1.35, Out), (4.5, 1.2, Both), (4.7, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.0, Squeeze, Squeeze), (2.66, Flat, Flat), (2.98, Angry, Angry),
        (3.24, Squeeze, Squeeze), (3.56, Dot, Dot), (4.52, Flat, Flat), (4.74, Dot, Dot),
        (5.24, Happy, Happy), (6.06, Dot, Dot)],
    blinks: &[1.3, 3.72, 5.0, 6.9],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -230.0, Both), (0.38, 0.0, In), (0.46, -7.0, Out),
    (0.54, 0.0, In), (6.1, 0.0, Both), (6.18, 5.0, Out), (6.42, -230.0, In)];
#[rustfmt::skip]
const TUG: &[Key] = &[(1.86, 0.0, Both), (2.0, 1.0, Out), (2.6, 1.0, Both), (3.3, 1.0, Both),
    (3.5, 0.0, Both)];
/// From here on it stands on the cord.
const STANDS: f64 = 1.82;
/// The foot leaves the cord; the plug is in.
const FREE: f64 = 4.4;
const PLUGGED: f64 = 5.14;
const LAMP_OFF: f64 = 5.98;
/// The socket lets the plug go and the cord is pulled home.
const HOME: f64 = 6.02;

const FLOOR: f64 = 216.0;
const SOCKET: f64 = 246.0;
/// The cord lies on the floor.
const LIES: f64 = FLOOR - 5.0;
const CORD: u32 = 0x74849C;
const PLUG: [&str; 7] = [
    "...KKKK...",
    ".KKKKKKKSS",
    "KKKKKKKK..",
    "KKLLLLKK..",
    "KKKKKKKK..",
    ".KKKKKKKSS",
    "...KKKK...",
];
const PLASTIC: Colors = &[(b'K', 0xF0803C), (b'L', 0xFFD0A0), (b'S', 0x5D6A80)];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[
        (1.1, 1.82),
        (1.86, 2.03),
        (2.6, 3.02),
        (3.02, 3.26),
        (4.7, 5.09),
        (6.25, 6.92),
    ]);
    // Thrown back by its own pull.
    act.hop(&[(3.26, 3.44, 5.0)]);
    if (1.95..2.6).contains(&t) {
        // The front feet scrabble for a hold.
        act.shake = 0.9 * (t * 80.0).sin();
        let beat = (t - 1.95) * 22.0;
        act.feet[3] = 5.0 * beat.sin().max(0.0);
        act.feet[2] = 5.0 * (-beat.sin()).max(0.0);
    }
    let reach = sample(
        t,
        &[
            (5.0, 0.0, Both),
            (5.14, 1.0, Both),
            (5.3, 1.0, Both),
            (5.42, 0.0, Both),
        ],
    );
    if (STANDS..3.44).contains(&t) {
        // The hind feet stay where they are, on the cord, until the hop.
        let there = 12.0 - 8.0 * part(t, 3.26, 3.44);
        for foot in &mut act.walk[..2] {
            *foot = Vec2::new(there - act.x, 0.0);
        }
    }
    act.touch(1, Vec2::new(SOCKET - 41.0, FLOOR - 39.0), reach);
    act.pose()
}

fn socket(b: &mut Brush<'_>, t: f64) {
    let y = FLOOR + f64::from(px(sample(t, FALL).min(0.0)));
    if y < 5.0 {
        return;
    }
    let on = (PLUGGED..LAMP_OFF).contains(&t);
    b.bar(SOCKET - 12.0, y - 4.0, 24, 4, 0x5D6A80);
    b.bar(SOCKET - 3.0, y - 26.0, 6, 22, 0x8390A6);
    let x = if (PLUGGED..5.34).contains(&t) {
        SOCKET + f64::from(px(2.0 * (t * 90.0).sin()))
    } else {
        SOCKET
    };
    b.bar(x - 15.0, y - 54.0, 30, 30, 0xE1E8F0);
    b.bar(x - 15.0, y - 54.0, 30, 2, 0xFFFFFF);
    b.bar(x - 15.0, y - 26.0, 30, 2, 0x8594AB);
    b.bar(x + 13.0, y - 52.0, 2, 26, 0xB9C5D6);
    b.disc(x, y - 39.0, 11.0, 0xB9C5D6);
    if !on {
        // It watches, and blinks now and then.
        let blink = [0.95, 2.9, 3.9].iter().any(|at| (t - at).abs() < 0.05);
        for side in [-1.0, 1.0] {
            let h = if blink { 2 } else { 6 };
            b.bar(
                x + 5.0 * side - 2.0,
                y - 39.0 - f64::from(h / 2),
                4,
                h,
                0x1B1B1B,
            );
        }
    }
    b.disc(x, y - 58.0, 9.0, if on { 0xFFD24A } else { 0xA9B8CC });
    b.bar(x - 9.0, y - 58.0, 18, 4, 0x5D6A80);
    if on {
        b.bar(x - 4.0, y - 65.0, 4, 2, 0xFFF6CF);
        for from in [5.16, 5.46, 5.76] {
            b.rays(Vec2::new(x, y - 58.0), (t - from) / 0.32, 14.0, 7);
        }
    }
}

/// Middle of the plug.
fn plug(stage: &Stage<'_, '_>) -> Vec2 {
    let t = stage.t;
    let hand = stage.palm(1);
    let held = Vec2::new(hand.x + 17.0, hand.y);
    if t < 0.84 {
        // It comes hopping along the floor.
        let x = -16.0 + 176.0 * Ease::Out.at(part(t, 0.5, 0.84));
        Vec2::new(x, FLOOR - 10.0 - 12.0 * bump(t, 0.5, 0.84))
    } else if t < 1.1 {
        let u = Ease::Over.at(part(t, 0.86, 1.06));
        let from = Vec2::new(160.0, FLOOR - 10.0);
        Vec2::new(
            from.x + (held.x - from.x) * u,
            from.y + (held.y - from.y) * u,
        )
    } else if t < PLUGGED {
        held
    } else {
        let gone = Ease::In.at(part(t, HOME, 6.36));
        let y = FLOOR - 39.0 + 29.0 * (gone * 6.0).min(1.0);
        Vec2::new(SOCKET - 26.0 - 300.0 * gone, y)
    }
}

fn cord(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(0.5..6.36).contains(&t) {
        return;
    }
    let at = plug(stage);
    // Under the sole of the second foot.
    let foot = 130.0 + stage.pose.feet[1].x;
    let (tail, tight) = (at.x - 16.0, sample(t, TUG));
    let (side, low) = (f64::from(stage.body.right()), stage.head().y + 25.0);
    let b = &mut *stage.brush;
    // The foot gets hold of it and lets it go, neither at once.
    let stood_on = part(t, 1.14, 1.4) * (1.0 - part(t, FREE - 0.04, FREE + 0.12));
    let wave = if t > FREE {
        sample(t, &[(FREE + 0.04, 1.0, Both), (5.1, 0.0, Both)])
    } else {
        0.0
    };
    for i in 0..=((tail + 2.0) / 2.0).max(0.0) as i32 {
        let x = f64::from(2 * i);
        let free = {
            let v = part(x, tail - 60.0, tail);
            let v = v * v * (3.0 - 2.0 * v);
            let slack = part(x, 0.0, 20.0) * (1.0 - v);
            let lies = part(t, 0.9, 1.2) * (3.0 + 3.0 * (x * 0.1 + 0.6).sin());
            let rolls = 16.0 * wave * (x * 0.05 - t * 14.0).sin().max(0.0);
            (LIES - at.y) * v + slack * (lies + rolls)
        };
        let held = if x < foot {
            // Left of the foot it lies slack, right of it is a string.
            (5.0 + 5.0 * (x * 0.11 + 0.6).sin()) * part(foot - x, 0.0, 26.0)
        } else {
            let v = part(x, foot, tail);
            let hum = 1.3 * tight * (t * 110.0).sin() * (PI * v).sin();
            (LIES - at.y) * v.powf(1.0 + 1.6 * (1.0 - tight)) + hum
        };
        let lift = free + (held - free) * stood_on;
        // Never over the eyes.
        let lift = if x < side { lift.min(LIES - low) } else { lift };
        b.bar(grid(x), grid(LIES - lift.max(0.0)), 4, 4, CORD);
    }
    let turn = if t < 0.84 {
        -0.3 * bump(t, 0.5, 0.84)
    } else {
        0.0
    };
    b.art(
        at.x,
        at.y,
        &Art::new(&PLUG, PLASTIC).turn(turn).size(1.4, 1.4),
    );
    if (1.32..4.34).contains(&t) {
        // The sole on the cord.
        let lift = f64::from(px(stage.pose.feet[1].y));
        b.bar(
            foot - 5.0,
            FLOOR - 7.0 - lift,
            5,
            7,
            stage.palette.shadow & 0xFF_FFFF,
        );
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    cord(stage);
    if (1.0..5.42).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(SOCKET - 4.0, FLOOR, (t - 0.38) / 0.35, 16.0, 6);
    for (from, side) in [(2.05, -1.0), (2.3, 1.0), (2.5, -1.0)] {
        if let Some(u) = life(t, from, 0.4) {
            let y = head.y + 6.0 - 40.0 * u * (1.0 - u) + 24.0 * u * u;
            b.drop(head.x + side * (32.0 + 14.0 * u), y);
        }
    }
    if (PLUGGED..5.3).contains(&t) {
        let r = if t < 5.22 { 18.0 } else { 12.0 };
        let colors = [0xF2BC4B, 0xFFE07A, 0xFFF6CF];
        b.burst(SOCKET - 14.0, FLOOR - 39.0, r, 8.0, colors);
    }
    b.bang(head.x, head.y - 6.0, pop(t, 4.2, 4.6), 0xF2A93B);
    b.kick(152.0, FLOOR, (t - 3.28) / 0.4, 20.0, 6);
}
