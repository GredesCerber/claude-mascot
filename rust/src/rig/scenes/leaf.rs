//! Scene 37, leaf in the wind: it comes to those who stopped chasing it.
use super::cast::{chance, palm, Act, Mood, Tracks};
use super::paint::{life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 37,
    pose,
    holds: |t| [false, (IN_HAND..GONE).contains(&t)],
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(1.5, 0.0, Both), (1.84, 16.0, Lin), (2.35, 16.0, Both), (2.68, -22.0, Lin),
        (3.22, -22.0, Both), (3.6, -28.0, Lin), (6.2, -28.0, Both), (6.7, 0.0, Lin)],
    sq: &[(1.2, 1.0, Both), (1.48, 0.8, Both), (1.58, 1.14, Out), (1.84, 1.0, Both),
        (1.9, 0.84, Out), (2.05, 0.98, Both), (2.28, 0.8, Both), (2.4, 1.14, Out),
        (2.7, 1.0, Both), (2.76, 0.82, Out), (2.92, 0.95, Both), (3.15, 0.66, Both),
        (3.26, 1.24, Out), (3.58, 1.05, Both), (3.7, 0.56, Out), (3.9, 0.7, Both),
        (4.06, 0.9, Both), (4.2, 0.78, Both), (4.8, 0.84, Both), (5.18, 0.85, Both),
        (5.24, 0.8, Out), (5.4, 0.87, Over), (5.9, 0.92, Both), (6.2, 1.0, Both),
        (6.4, 1.03, Both), (6.6, 1.0, Both)],
    lean: &[(0.3, 0.0, Both), (0.5, 0.05, Both), (0.9, -0.03, Both), (1.3, 0.08, Both),
        (1.5, 0.16, Both), (1.7, 0.06, Both), (2.0, 0.02, Both), (2.28, 0.1, Both),
        (2.46, -0.16, Both), (2.7, -0.06, Both), (3.15, -0.06, Both), (3.4, -0.16, Both),
        (3.64, 0.0, Both), (4.1, 0.0, Both), (4.3, 0.05, Both), (4.7, 0.0, Both),
        (5.4, 0.0, Both), (5.54, 0.13, Both), (5.8, 0.04, Both), (6.0, 0.02, Both),
        (6.2, -0.09, Both), (6.5, 0.0, Both)],
    crouch: &[(3.8, 0.0, Both), (4.2, 5.0, Both), (5.6, 5.0, Both), (6.1, 0.0, Both)],
    spread: &[(3.4, 0.0, Both), (3.6, 8.0, Out), (3.66, 8.0, Both), (4.0, 5.0, Both),
        (5.6, 4.0, Both), (6.1, 0.0, Both)],
    out: [
        &[(2.28, 0.0, Both), (2.44, 3.87, Both), (2.7, 0.0, Both)],
        &[(1.48, 0.0, Both), (1.6, 3.87, Both), (1.8, 0.0, Both), (5.4, 0.0, Both),
            (5.66, 5.67, Both), (6.0, 5.67, Both), (6.2, 1.17, Both), (6.7, 0.0, Both)],
    ],
    up: [
        &[(2.28, 0.0, Both), (2.44, 21.75, Out), (2.56, 11.25, In), (2.8, 0.0, Both),
            (3.15, -5.25, Both), (3.28, 30.75, Out), (3.5, 30.75, Both), (3.64, 14.25, Both),
            (3.9, -5.25, Both), (5.6, -6.0, Both), (6.1, 0.0, Both)],
        &[(1.3, 0.0, Both), (1.48, -3.75, Both), (1.6, 18.75, Out), (1.72, 11.25, In),
            (1.9, 2.25, Both), (2.28, -2.25, Both), (2.44, 17.25, Out), (2.6, 9.75, In),
            (2.8, 0.0, Both), (3.15, -5.25, Both), (3.28, 30.75, Out), (3.5, 30.75, Both),
            (3.64, 14.25, Both), (3.9, -5.25, Both), (5.3, -5.25, Both), (5.52, 5.25, Both),
            (5.72, 3.75, Both), (5.8, 5.25, Both), (6.0, 6.75, Both), (6.16, 20.25, Over),
            (6.3, 14.25, Both), (6.42, 20.25, Both), (6.54, 14.25, Both), (6.75, 0.0, Both)],
    ],
    look: [
        &[(5.24, 0.0, Both), (5.52, 1.5, Both), (5.62, 5.0, Both), (5.96, 5.0, Both),
            (6.2, -4.5, Both), (6.6, -4.5, Both), (6.8, 0.0, Both)],
        &[(3.62, 0.0, Both), (3.8, 3.6, Both), (4.5, 3.6, Both), (4.8, 2.0, Both),
            (5.22, 0.8, Both), (5.3, -4.8, Out), (5.5, -4.8, Both), (5.64, -0.4, Both),
            (5.96, -0.4, Both), (6.2, -2.8, Both), (6.6, -2.0, Both), (6.8, 0.0, Both)],
    ],
    open: &[(1.7, 1.0, Both), (1.76, 1.3, Out), (2.0, 1.0, Both), (3.5, 1.0, Both),
        (3.76, 0.6, Both), (5.18, 0.6, Both), (5.28, 1.35, Out), (5.55, 1.2, Both),
        (5.9, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.58, Squeeze, Squeeze), (3.8, Dot, Dot), (4.1, Flat, Flat),
        (5.2, Dot, Dot), (5.7, Happy, Happy), (5.98, Dot, Dot)],
    blinks: &[1.1, 2.06, 4.0, 6.85],
    ..Tracks::REST
};
#[rustfmt::skip]
const LEAF_X: &[Key] = &[(0.05, 262.0, Both), (0.5, 226.0, Both), (0.9, 246.0, Both),
    (1.3, 212.0, Both), (1.6, 206.0, Both), (1.74, 236.0, Out), (2.1, 214.0, Both),
    (2.36, 176.0, Both), (2.56, 96.0, Both), (2.8, 74.0, Both), (3.1, 92.0, Both),
    (3.3, 96.0, Both), (3.5, 66.0, Out), (3.95, 96.0, Both), (4.4, 140.0, Both),
    (4.85, 98.0, Both), (5.2, 112.0, Both)];
#[rustfmt::skip]
const LEAF_Y: &[Key] = &[(0.05, -20.0, Both), (0.5, 92.0, Both), (0.9, 118.0, Both),
    (1.3, 150.0, Both), (1.6, 156.0, Both), (1.74, 116.0, Out), (2.1, 130.0, Both),
    (2.36, 148.0, Both), (2.5, 118.0, Both), (2.8, 132.0, Both), (3.1, 146.0, Both),
    (3.3, 134.0, Both), (3.5, 78.0, Out), (3.95, 96.0, Both), (4.4, 122.0, Both),
    (4.85, 140.0, Both), (5.2, 162.0, In)];
/// Down on the head, off it into the hand, and on with the wind.
const LANDS: f64 = 5.2;
const SLIPS: f64 = 5.52;
const IN_HAND: f64 = 5.7;
const GONE: f64 = 6.02;

const FLOOR: f64 = 216.0;
const MAPLE: [&str; 11] = [
    "......R......",
    "..R..RRR..R..",
    "..RR.RLR.RR..",
    "R..RRRLRRR..R",
    "RRRRLRLRLRRRR",
    ".RRRRLLLRRRR.",
    "..RRRRLRRRR..",
    ".RRRRLLLRRRR.",
    "...RRRLRRR...",
    "......D......",
    "......D......",
];
const GREEN: Colors = &[(b'R', 0x4FA65A), (b'L', 0xB4E39A), (b'D', 0x7A5A2C)];
const AIR: [u32; 2] = [0xB4BAC6, 0x969DAC];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(1.52, 1.84, 12.0), (2.32, 2.7, 16.0), (3.2, 3.62, 34.0)]);
    act.steps(&[(6.18, 6.72)]);
    if act.lift > 2.0 {
        act.tuck = 1.0;
    }
    // The eyes never leave the leaf.
    let watches = [
        (0.05, 0.0, Both),
        (0.25, 1.0, Both),
        (3.5, 1.0, Both),
        (3.62, 0.0, Both),
    ];
    let k = sample(t, &watches);
    let away = (sample(t, LEAF_X) - 140.0 - act.x) / 60.0;
    let up = (165.0 - sample(t, LEAF_Y)) / 45.0;
    act.look.x += 5.0 * k * away.clamp(-1.1, 1.1);
    act.look.y -= 4.0 * k * up.clamp(-1.0, 1.2);
    act.pose()
}

fn held(hand: Vec2) -> Vec2 {
    Vec2::new(hand.x + 5.0, hand.y - 3.0)
}

fn leaf(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(0.05..6.8).contains(&t) {
        return;
    }
    let head = stage.head();
    let on_head = Vec2::new(head.x, head.y - 5.0);
    let turn;
    let at = if t < LANDS {
        let (x, y) = (sample(t, LEAF_X), sample(t, LEAF_Y));
        let speed = sample(t + 0.06, LEAF_X) - sample(t - 0.06, LEAF_X);
        turn = (-0.05 * speed).clamp(-0.9, 0.9);
        // Down to the head, wherever that is by then.
        let k = In.at(part(t, 4.8, LANDS));
        let y = y + (on_head.y - y) * k;
        Vec2::new(x + (on_head.x - x) * k, y.min(on_head.y + 4.0))
    } else if t < IN_HAND {
        let u = part(t, SLIPS, IN_HAND);
        let to = held(stage.palm(1));
        let rocking = t - LANDS;
        turn = -0.2 * (-5.0 * rocking).exp() * (rocking * 16.0).cos() - 0.9 * (PI * u).sin();
        Vec2::new(
            on_head.x + (to.x - on_head.x) * Out.at(u),
            on_head.y + (to.y - on_head.y) * In.at(u) - 6.0 * (PI * u).sin(),
        )
    } else if t < GONE {
        // The wind is already pulling at it.
        turn = 0.35 * part(t, 5.86, GONE) + 0.12 * (t * 50.0).sin() * part(t, 5.8, GONE);
        held(stage.palm(1))
    } else {
        let u = part(t, GONE, 6.66);
        let from = pose(GONE);
        let from = held(palm(&Body::of(&from), &from, 1));
        turn = 0.35 + 5.0 * u;
        let up = 84.0 * Out.at(u) - 12.0 * bump(t, 6.2, 6.6);
        Vec2::new(from.x - 190.0 * u * (0.4 + 0.6 * u), from.y - up)
    };
    // It flutters, and then it shows its whole face.
    let flat = (part(t, 5.0, LANDS) - part(t, GONE, 6.1)).max(0.0);
    let wide = 0.55 + 0.45 * (t * 5.3).cos().abs();
    let wide = wide + (1.0 - wide) * flat;
    let art = Art::new(&MAPLE, GREEN).row(9.0).turn(turn);
    stage.brush.art(at.x, at.y, &art.size(1.5 * wide, 1.5));
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    leaf(stage);
    if (IN_HAND - 0.04..GONE).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(head.x, FLOOR, (t - 3.62) / 0.4, 54.0, 8);
    let sigh = Puff {
        r: 8.0,
        n: 4,
        rise: 3.0,
        ..Puff::SMOKE
    };
    let u = (t - 4.06) / 0.55;
    let x = head.x + 12.0 + 38.0 * Out.at(u.clamp(0.0, 1.0));
    b.puff(x, head.y + 28.0, u, &sigh);
    for i in 0..18 {
        let from = if i < 6 {
            0.1 + 0.1 * i as f64
        } else {
            5.74 + 0.07 * (i - 6) as f64
        };
        if let Some(u) = life(t, from, 0.45) {
            // Over the eyes, not through them.
            let y = 50.0 + 106.0 * chance(i, 4) + 6.0 * (u * 5.0).sin();
            b.bar(
                290.0 - 320.0 * u,
                y,
                px(14.0 + 18.0 * (PI * u).sin()),
                2,
                AIR[i % 2],
            );
        }
    }
}
