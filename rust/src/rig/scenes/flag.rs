//! Scene 75, flag: it asked for wind and got it.
use super::cast::{chance, Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::{grid, life, pop, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::FRAC_PI_2;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 75,
    pose,
    // The hand on the pole.
    holds: |t| [(3.98..LOOSE).contains(&t), false],
    behind: |stage| flag(stage.brush, stage.t),
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.34, 0.0, Both), (0.44, 4.0, Out), (4.16, 4.0, Both), (4.18, 10.0, Both),
        (6.4, 10.0, Both), (6.7, 0.0, Both)],
    sq: &[(0.34, 1.0, Both), (0.4, 0.92, Out), (0.6, 1.0, Both), (1.2, 0.98, Both),
        (1.6, 1.16, Both), (1.68, 0.84, Out), (2.0, 0.92, Both), (2.2, 1.0, Both),
        (2.45, 0.88, Both), (2.8, 0.88, Both), (3.1, 1.06, Over), (3.6, 1.0, Both),
        (3.84, 0.92, Both), (4.1, 0.96, Both), (4.3, 1.08, Both), (5.1, 1.08, Both),
        (5.4, 1.0, Both), (5.86, 1.0, Both), (6.02, 1.12, Both), (6.06, 0.66, Out),
        (6.3, 0.92, Both), (6.45, 1.0, Both)],
    lean: &[(0.6, 0.0, Both), (0.8, -0.1, Both), (1.2, -0.1, Both), (1.6, 0.1, Both),
        (1.68, -0.18, Out), (2.0, -0.1, Both), (2.3, 0.0, Both), (2.5, 0.05, Both),
        (2.86, 0.05, Both), (3.0, 0.12, Out), (3.3, -0.08, Both), (3.7, -0.1, Both),
        (3.86, -0.2, Both), (4.14, -0.26, Both), (6.02, 0.0, Both)],
    spread: &[(3.6, 0.0, Both), (3.84, 6.0, Both), (4.14, 6.0, Both), (5.9, 0.0, Both)],
    up: [
        &[(0.36, 0.0, Both), (0.44, 14.25, Out), (0.7, 0.0, Both), (1.0, 3.75, Both),
            (1.6, 6.75, Both), (1.7, 9.75, Both), (2.1, 0.0, Both), (2.5, -5.25, Both),
            (2.86, -5.25, Both), (3.05, 20.25, Out), (3.2, 12.75, Both), (3.35, 21.75, Both),
            (3.5, 12.75, Both), (3.66, 21.75, Both), (3.84, 8.25, Both), (4.14, 12.75, Both),
            (4.36, 31.5, Both), (5.9, 32.25, Both), (6.06, 21.75, Both), (6.3, -2.25, Both),
            (6.6, 0.0, Both)],
        &[(0.36, 0.0, Both), (0.44, 14.25, Out), (0.7, 0.0, Both), (1.0, 3.75, Both),
            (1.6, 6.75, Both), (1.7, 9.75, Both), (2.1, 0.0, Both), (2.5, -5.25, Both),
            (2.86, -5.25, Both), (3.05, 20.25, Out), (3.2, 12.75, Both), (3.35, 21.75, Both),
            (3.5, 12.75, Both), (3.66, 21.75, Both), (3.84, 15.75, Both), (4.14, 23.25, Both),
            (4.36, 31.5, Both), (5.9, 32.25, Both), (6.06, 21.75, Both), (6.3, -2.25, Both),
            (6.6, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, -4.5, Both), (2.2, -4.5, Both), (2.4, 0.0, Both),
            (2.84, 0.0, Both), (2.92, -5.0, Out), (3.7, -4.5, Both), (4.2, -3.0, Both),
            (4.4, 0.0, Both), (5.44, 0.0, Both), (5.52, -6.0, Out), (5.86, -6.0, Both),
            (6.0, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (1.6, -4.8, Both), (2.1, -4.4, Both),
            (2.4, 2.8, Both), (2.84, 2.8, Both), (2.96, -4.0, Both), (3.7, -4.0, Both),
            (4.2, -1.2, Both), (6.3, 0.0, Both), (6.42, -4.4, Both),
            (6.6, -4.4, Both), (6.76, 0.0, Both)],
    ],
    open: &[(1.3, 1.0, Both), (1.6, 1.2, Both), (2.4, 0.7, Both), (2.84, 0.7, Both),
        (2.92, 1.35, Out), (3.1, 1.2, Both), (3.84, 1.0, Both), (4.4, 0.7, Both),
        (5.8, 0.7, Both), (6.1, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.62, Squeeze, Squeeze), (2.0, Dot, Dot), (3.15, Happy, Happy),
        (3.74, Dot, Dot), (3.92, Squeeze, Squeeze), (5.36, Dot, Dot), (6.02, Squeeze, Squeeze),
        (6.2, Flat, Flat), (6.62, Dot, Dot)],
    blinks: &[0.95, 2.62, 5.5, 6.9],
    ..Tracks::REST
};
#[rustfmt::skip]
const DROP: &[Key] = &[(0.02, -230.0, Both), (0.38, 0.0, In), (6.3, 0.0, Both),
    (6.4, 3.0, Both), (6.72, -240.0, In)];
#[rustfmt::skip]
const WIND: &[Key] = &[(2.86, 0.0, Both), (3.2, 0.75, Over), (3.6, 0.7, Both), (4.0, 1.0, Both),
    (5.1, 1.0, Both), (5.36, 0.0, Both)];
#[rustfmt::skip]
const BREATH: &[Key] = &[(1.72, 0.0, Both), (1.82, 0.22, Out), (2.05, 0.0, Both)];
/// The feet leave the ground, and come back to it.
const LOOSE: f64 = 4.16;
const LANDS: f64 = 6.02;

const FLOOR: f64 = 216.0;
const POLE: f64 = 98.0;
/// Where the hands hold on.
const GRIP: Vec2 = Vec2 { x: POLE, y: 162.0 };
const WOOD: [u32; 2] = [0xA9784A, 0xC99A6A];
const TEAL: [u32; 3] = [0x3BAF93, 0x7FDCC4, 0x2A8A74];
const AIR: [u32; 2] = [0xB4BAC6, 0x969DAC];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.34, 0.46, 4.0)]);
    act.steps(&[(6.38, 6.72)]);
    let hold = [
        (3.84, 0.0, Both),
        (3.98, 1.0, Both),
        (LOOSE, 1.0, Both),
        (4.2, 0.0, Both),
    ];
    act.touch(0, Vec2::new(POLE + 1.0, 178.0), sample(t, &hold));
    if (3.86..LOOSE).contains(&t) {
        act.shake = 1.2 * (t * 80.0).sin();
    }
    act.hidden = (LOOSE..LANDS).contains(&t);
    act.pose()
}

/// Streams from the pole like the cloth above it.
fn pet(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(LOOSE..LANDS).contains(&t) {
        return;
    }
    let up = sample(
        t,
        &[
            (LOOSE, 0.0, Both),
            (4.44, 1.03, Both),
            (4.54, 1.0, Both),
            (5.84, 1.0, Both),
            (LANDS, 0.0, In),
        ],
    );
    let wind = sample(t, WIND).min(1.0);
    // It goes on from the lean it had, and hangs level when the wind stops.
    let first = if t < 5.0 { 0.2 * (1.0 - up) } else { 0.0 };
    let turn = up * (FRAC_PI_2 - wind * (0.12 - 0.16 * (t * 15.0).sin())) + first;
    let (sin, cos) = turn.sin_cos();
    let k = up.clamp(0.0, 1.0);
    // Both hands are on the pole: how far each arm goes over the head.
    let level = 32.0;
    let hands = [-35.0, 35.0].map(|x| level + x * cos / sin.max(0.5));
    let arms = if t < 5.0 { [k, 1.0] } else { [k; 2] };
    let at = if t < 5.0 {
        // The lower hand never lets go, the rest swings up around it.
        let hand = Vec2::new(-35.0, 5.0 + (hands[0] - 5.0) * k);
        let grip = Vec2::new(POLE + 1.0 - k, 178.0 + (GRIP.y + 35.0 - 178.0) * k);
        let off = 1.0 - k;
        Vec2::new(
            grip.x - hand.x * cos + hand.y * sin + 7.0 * off,
            grip.y + hand.x * sin + hand.y * cos + 10.0 * off,
        )
    } else {
        let hung = Vec2::new(GRIP.x + level * sin, GRIP.y + level * cos);
        let stood = Vec2::new(150.0, FLOOR - 30.0);
        Vec2::new(
            stood.x + (hung.x - stood.x) * k,
            stood.y + (hung.y - stood.y) * k,
        )
    };
    stage.doll(&Doll {
        at,
        turn,
        size: (1.0 - 0.05 * wind, 1.0 + 0.05 * wind),
        arms,
        reach: hands.map(|up| k * (up - 20.0).clamp(0.0, 26.0)),
        swing: 7.0 * wind * k * (t * 24.0).sin(),
        mood: if t < 5.36 { Squeeze } else { Dot },
        ..Doll::STANDING
    });
    if k > 0.97 && t < 5.84 {
        // The hands once more, closed around the pole.
        for (x, up) in [(-35.0, hands[0]), (35.0, hands[1])] {
            let hand = Vec2::new(at.x + x * cos - up * sin, at.y - x * sin - up * cos);
            let rgb = stage.palette.body & 0xFF_FFFF;
            stage.brush.bar(hand.x - 5.0, hand.y - 5.0, 10, 10, rgb);
        }
    }
}

fn flag(b: &mut Brush<'_>, t: f64) {
    let y = FLOOR + f64::from(px(sample(t, DROP).min(0.0)));
    if y < 4.0 {
        return;
    }
    b.bar(POLE - 2.0, y - 152.0, 4, 152, WOOD[0]);
    b.bar(POLE - 2.0, y - 152.0, 2, 152, WOOD[1]);
    b.disc(POLE, y - 154.0, 5.0, 0xF2BC4B);
    if (0.38..6.5).contains(&t) {
        // The heap falls in as soon as the pole is pulled out.
        let half = px(12.0 * part(6.5 - t, 0.0, 0.14));
        b.bar(POLE - f64::from(half), FLOOR - 4.0, 2 * half, 4, 0x8A5C3C);
        let half = half - 6;
        b.bar(POLE - f64::from(half), FLOOR - 6.0, 2 * half, 2, 0x8A5C3C);
    }
    let wind = sample(t, WIND) + sample(t, BREATH);
    let swing = if t > 0.38 {
        6.0 * (-5.0 * (t - 0.38)).exp() * (t * 40.0).sin()
    } else {
        0.0
    };
    // Column by column: limp it folds down along the pole, in the wind it streams.
    for i in 0..29_i32 {
        let v = f64::from(i) / 29.0;
        let x = grid(POLE + 2.0 + 58.0 * v * (0.32 + 0.68 * wind));
        let wave = (v * 8.0 - t * (10.0 + 12.0 * wind)).sin();
        let hang = (1.0 - wind) * (34.0 * v.powf(0.7) + 2.0 * (v * 9.0).sin());
        let stream = (3.0 + 5.0 * v) * wave * (wind * 1.6).min(1.0) * (v * 3.0).min(1.0);
        let y = grid(y - 146.0 + hang + stream + swing * v);
        let shade = if wind > 0.3 {
            wave
        } else {
            f64::from(2 * i).sin()
        };
        let w = if wind > 0.85 { 2 } else { 4 };
        b.bar(x, y, w, 34, TEAL[if shade > 0.6 { 2 } else { 0 }]);
        b.bar(x, y, w, 2, TEAL[1]);
        let q = 10 - (2 * i - 30).abs();
        if wind > 0.5 && q > 0 {
            b.bar(x, y + 17.0 - f64::from(q), 2, 2 * q, 0xFFF0D2);
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (3.86..LOOSE).contains(&t) {
        stage.arm(0);
    }
    pet(stage);
    let b = &mut *stage.brush;
    b.soil(POLE, FLOOR, (t - 0.38) / 0.35, 26.0, 6);
    b.soil(POLE, FLOOR, (t - 6.34) / 0.35, 20.0, 5);
    for i in 0..26 {
        // Streaks of wind.
        if let Some(u) = life(t, 2.7 + 0.095 * i as f64, 0.42) {
            let y = grid(60.0 + 148.0 * chance(i, 9));
            let long = 20.0 + 26.0 * (std::f64::consts::PI * u).sin();
            let x = 310.0 * u - 20.0;
            b.bar(x, y, px(long), 2, AIR[i % 2]);
            if i % 4 == 0 {
                b.bar(x + long, y - 2.0, 4, 2, AIR[i % 2]);
            }
        }
    }
    if let Some(u) = life(t, 1.66, 0.4) {
        // Its own breath.
        for k in 0..3 {
            let far = f64::from(5 * k);
            let r = (6.0 - f64::from(k)) * (1.0 - u) + 2.0;
            let x = head.x - 8.0 - 30.0 * u - far;
            b.disc(x, head.y + 2.0 - 40.0 * u - far, r, AIR[k as usize % 2]);
        }
    }
    b.kick(150.0, FLOOR, (t - 6.03) / 0.4, 44.0, 8);
    b.bang(128.0, 122.0, pop(t, 5.52, 5.84), ALARM);
}
