//! Scene 0, the angry laptop: typing harder does not help, sulking does.
use super::cast::{Act, Mood, Tracks};
use super::paint::{fan, life, Art, Puff, ALARM, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 0,
    pose,
    holds: |t| {
        [
            false,
            (0.55..0.66).contains(&t) || (6.74..6.86).contains(&t),
        ]
    },
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.4,
    x: &[(4.0, 0.0, Both), (4.24, -24.0, Out), (5.42, -24.0, Both), (5.66, 0.0, Out)],
    sq: &[(0.2, 1.0, Both), (0.34, 0.92, Both), (0.55, 1.05, Both), (0.8, 0.9, Both),
        (0.95, 1.0, Both), (1.3, 1.0, Both), (3.0, 0.95, Both), (3.06, 1.14, Out),
        (3.3, 1.1, Both), (3.42, 0.95, Both), (3.66, 1.16, Both), (3.74, 1.18, Both),
        (3.82, 0.72, In), (3.98, 0.84, Both), (4.2, 1.0, Both), (4.33, 1.07, Both),
        (4.42, 0.93, Out), (4.6, 0.97, Both), (5.2, 0.97, Both), (5.3, 1.04, Both),
        (5.6, 0.97, Both), (5.72, 1.1, Both), (5.9, 0.97, Both), (6.1, 0.97, Both),
        (6.3, 1.0, Both), (6.9, 1.0, Both), (7.0, 0.95, Both), (7.15, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.34, -0.08, Both), (0.6, 0.1, Both), (0.85, 0.02, Both),
        (1.1, 0.0, Both), (3.03, 0.02, Both), (3.1, -0.1, Out), (3.4, -0.08, Both),
        (3.74, -0.05, Both), (3.84, 0.05, Both), (4.0, 0.0, Both), (4.24, -0.16, Over),
        (5.0, -0.13, Both), (5.3, -0.13, Both), (5.44, -0.02, Both), (5.6, 0.08, Over),
        (5.75, 0.0, Both), (6.1, 0.05, Both), (6.4, 0.05, Both), (6.45, 0.05, Both),
        (6.58, 0.12, Both), (6.76, 0.08, Both), (6.92, -0.06, Both), (7.1, 0.0, Both)],
    up: [
        &[(0.6, 0.0, Both), (1.1, -0.75, Both), (1.3, -6.0, Both), (3.02, -6.0, Both),
            (3.1, 20.25, Out), (3.38, 17.25, Both), (3.45, 2.25, Both), (3.72, 24.75, Out),
            (3.82, -3.75, In), (4.0, -0.75, Both), (4.24, -3.75, Both), (5.25, -3.75, Both),
            (5.7, 21.75, Over), (6.1, 15.75, Both), (6.3, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.34, -5.25, Both), (0.56, 0.75, Over), (0.78, -15.75, Both),
            (0.95, -5.25, Both), (1.3, -6.0, Both), (3.02, -6.0, Both), (3.1, 20.25, Out),
            (3.38, 17.25, Both), (3.45, 2.25, Both), (3.72, 24.75, Out), (3.82, -3.75, In),
            (4.0, -0.75, Both), (4.24, -3.75, Both), (5.25, -3.75, Both), (5.7, 21.75, Over),
            (5.94, 21.75, Both), (6.06, -8.0, Both), (6.12, -3.0, Both), (6.2, -8.0, Both),
            (6.27, -3.0, Both), (6.38, -8.0, In), (6.48, -14.25, In), (6.58, -17.25, Both),
            (6.76, 0.75, Out), (6.92, -3.75, Both), (7.15, 0.0, Both)],
    ],
    over: [
        &[(1.1, 0.0, Both), (1.3, 8.0, Both), (3.02, 8.0, Both), (3.1, 0.0, Both),
            (3.72, 0.0, Both), (3.8, 18.0, Both), (3.98, 14.0, Both), (4.1, 0.0, Both)],
        &[(1.1, 0.0, Both), (1.3, 8.0, Both), (3.02, 8.0, Both), (3.1, 0.0, Both),
            (3.72, 0.0, Both), (3.8, 18.0, Both), (3.98, 14.0, Both), (4.1, 0.0, Both),
            (5.95, 0.0, Both), (6.06, 18.0, Both), (6.42, 18.0, Both), (6.52, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.2, 1.0, Both), (0.36, 0.3, Both), (0.54, 1.2, Over), (0.8, 1.0, Both),
            (6.5, 1.0, Both), (6.6, 1.2, Both), (6.76, 1.2, Both), (6.94, 0.3, Both),
            (7.02, 0.3, Both), (7.2, 1.0, Both)],
    ],
    look: [
        &[(0.12, 0.0, Both), (0.22, 4.0, Both), (0.6, 4.0, Both), (0.8, 0.0, Both),
            (3.95, 0.0, Both), (4.1, -6.0, Both), (4.62, -6.0, Both), (4.72, 3.0, Both),
            (4.86, 3.0, Both), (4.94, -6.0, Both), (5.22, -6.0, Both), (5.3, 6.0, Out),
            (5.6, 3.0, Both), (5.72, 0.0, Both), (6.5, 0.0, Both), (6.6, 4.0, Both),
            (6.95, 4.0, Both), (7.1, 0.0, Both)],
        &[(0.6, 0.0, Both), (0.8, 2.8, Both), (1.1, 1.2, Both), (3.02, 0.8, Both),
            (3.08, -2.4, Both), (3.35, -2.4, Both), (3.45, -0.8, Both), (4.0, -0.8, Both),
            (4.2, -1.2, Both), (5.2, -1.2, Both), (5.3, 2.0, Both), (5.7, 1.2, Both),
            (6.0, 0.0, Both), (6.1, 2.0, Both), (6.5, 2.4, Both), (6.7, 0.0, Both)],
    ],
    open: &[(3.02, 1.0, Both), (3.08, 1.35, Out), (3.4, 1.35, Both), (3.46, 1.0, Both),
        (5.24, 1.0, Both), (5.3, 1.35, Both), (5.68, 1.35, Both), (5.75, 1.0, Both)],
    lids: [
        &[(5.22, 1.0, Both), (5.23, 0.0, Both), (5.38, 0.0, Both), (5.44, 1.0, Both)],
        &[],
    ],
    mood: &[(0.0, Dot, Dot), (1.9, Flat, Flat), (2.35, Angry, Angry), (3.03, Dot, Dot),
        (3.42, Angry, Angry), (3.8, Squeeze, Squeeze), (3.96, Angry, Angry), (4.2, Flat, Flat),
        (5.26, Dot, Dot), (5.7, Happy, Happy), (6.45, Dot, Dot)],
    blinks: &[0.7, 1.22, 1.7, 7.05],
    breath: &[(3.0, 1.0, Both), (3.04, 0.0, Both), (3.4, 0.0, Both), (3.6, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const DRAWN: &[Key] = &[(0.36, 0.0, Both), (0.6, 1.0, Both), (6.78, 1.0, Both), (6.94, 0.0, In)];
#[rustfmt::skip]
const DOWN: &[Key] = &[(0.62, 0.0, Both), (0.8, 1.0, In), (6.56, 1.0, Both), (6.76, 0.0, Both)];
#[rustfmt::skip]
const LID: &[Key] = &[(0.88, 0.0, Both), (1.12, 1.0, Over), (6.36, 1.0, Both), (6.5, 0.0, In)];
#[rustfmt::skip]
const PHASE: &[Key] = &[(1.3, 0.0, Both), (2.0, 4.0, Lin), (2.5, 10.0, Lin), (3.02, 19.0, Lin)];
/// Keys that fly off: when, to which side, how far.
const KEYS: [(f64, f64, f64); 10] = [
    (2.3, -1.0, 0.5),
    (2.52, 1.0, 0.7),
    (2.68, -1.0, 0.8),
    (2.8, 1.0, 0.5),
    (2.9, -1.0, 1.0),
    (2.98, 1.0, 0.9),
    (3.82, 1.0, 1.2),
    (3.82, -1.0, 1.1),
    (3.84, 1.0, 0.4),
    (3.84, -1.0, 0.5),
];
/// The program fails, the lamp goes out, and everything works.
const FAIL: f64 = 3.04;
const FIXED: f64 = 5.2;

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const GREEN: u32 = 0x4DB56A;

const CROSS: [&str; 5] = ["XX..XX", ".XXXX.", "..XX..", ".XXXX.", "XX..XX"];
const TICK: [&str; 5] = ["......XX", ".....XX.", "XX..XX..", ".XXXX...", "..XX...."];
const PROMPT: [&str; 5] = ["XX....", ".XX...", "..XX..", ".XX...", "XX.XXX"];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (1.3..FAIL).contains(&t) {
        // The hands hammer in turn, harder and harder.
        let beat = sample(t, PHASE) * PI;
        let force = 0.55 + 0.75 * part(t, 1.6, 2.9);
        act.up[0] += 15.0 * force * (beat / 2.0).sin().abs().powf(1.5);
        act.up[1] += 15.0 * force * (beat / 2.0).cos().abs().powf(1.5);
        act.sq += 0.025 * force * beat.sin();
        act.lean += 0.03 * force * (beat / 2.0).sin();
    }
    if (3.42..3.72).contains(&t) {
        act.shake = 1.5 * (t * 80.0).sin();
    }
    if (4.25..4.98).contains(&t) {
        // An impatient foot.
        act.feet[0] = 5.0 * ((t - 4.25) * 13.0).sin().abs();
    }
    act.hop(&[
        (4.0, 4.24, 6.0),
        (5.42, 5.66, 6.0),
        (5.72, 5.9, 7.0),
        (5.92, 6.1, 7.0),
    ]);
    act.pose()
}

/// Middle of the bottom edge: out from behind the back, onto the floor.
fn place(stage: &Stage<'_, '_>) -> Vec2 {
    let t = stage.t;
    let (out, down) = (sample(t, DRAWN), sample(t, DOWN));
    let hand = stage.palm(1);
    let x = CENTER + (hand.x + 33.0 - CENTER) * out;
    let y = 196.0 + (hand.y + 3.0 - 196.0) * out;
    let jumps = 5.0 * bump(t, FAIL, 3.2)
        + 13.0 * bump(t, 3.8, 4.0)
        + 5.0 * bump(t, 4.0, 4.1)
        + 4.0 * bump(t, FIXED, 5.34);
    Vec2::new(x + (CENTER - x) * down, y + (FLOOR - y) * down - jumps)
}

/// Seen from behind: the lamp on the lid tells how the program is doing.
fn laptop(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let at = place(stage);
    let (x, y) = (f64::from(px(at.x)), f64::from(px(at.y)));
    let lid = px(12.0 * sample(t, LID)) * 2;
    let b = &mut *stage.brush;
    // Shut it is no wider than the back that hides it.
    let more = f64::from(px(4.0 * part(sample(t, LID), 0.0, 0.5)));
    let w = 60 + 2 * px(more);
    b.bar(x - 30.0 - more, y - 6.0, w, 4, CASE_LIGHT);
    b.bar(x - 28.0 - more, y - 2.0, w - 4, 2, CASE_DARK);
    if lid <= 4 {
        b.bar(x - 30.0, y - 10.0, 60, 4, CASE);
        b.bar(x - 30.0, y - 10.0, 60, 2, CASE_LIGHT);
        return;
    }
    let h = f64::from(lid);
    b.bar(x - 30.0, y - 6.0 - h, 60, lid, CASE);
    b.bar(x - 30.0, y - 6.0 - h, 60, 2, CASE_LIGHT);
    b.bar(x + 28.0, y - 4.0 - h, 2, lid - 2, CASE_DARK);
    b.bar(x - 30.0, y - 8.0, 60, 2, CASE_DARK);
    if lid < 20 {
        return;
    }
    let y = y - 6.0 - h / 2.0;
    let mut lamp = |back: u32, rows: &[&str], ink: u32| {
        b.bar(x - 12.0, y - 8.0, 24, 16, back);
        if !rows.is_empty() {
            b.art(x, y, &Art::new(rows, &[(b'X', ink)]).sign());
        }
    };
    if (1.2..FAIL).contains(&t) {
        lamp(0x2C3A52, &PROMPT, 0x8FE3A5);
    } else if (1.08..1.2).contains(&t) {
        lamp(0x2C3A52, &[], 0);
    } else if (FAIL..5.0).contains(&t) {
        let dim = t < 4.2 && ((t - FAIL) * 9.0) as i32 % 2 == 1;
        lamp(if dim { 0xA82742 } else { ALARM }, &CROSS, 0xFFFFFF);
    } else if (FIXED..=6.4).contains(&t) {
        lamp(GREEN, &TICK, 0xFFFFFF);
    } else {
        lamp(CASE_DARK, &[], 0);
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    if (0.36..0.6).contains(&stage.t) || (6.79..6.94).contains(&stage.t) {
        laptop(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.6..6.79).contains(&t) {
        laptop(stage);
    }
    if (0.4..0.8).contains(&t) || (5.95..6.94).contains(&t) {
        stage.arm(1);
    }
    let (at, head) = (place(stage), stage.head());
    let b = &mut *stage.brush;
    for (i, (from, side, far)) in KEYS.into_iter().enumerate() {
        if let Some(u) = life(t, from, 0.75) {
            let x = at.x + side * (10.0 + 62.0 * far * u);
            let y = at.y - 40.0 - 180.0 * far * u * (1.0 - u) + 45.0 * u * u;
            if y < FLOOR - 8.0 {
                b.bar(x - 1.0, y - 1.0, 8, 8, CASE_DARK);
                b.bar(x, y, 6, 6, [CASE_LIGHT, 0xE9EDF3, CASE][i % 3]);
                b.bar(x, y + 4.0, 6, 2, CASE_DARK);
            }
        }
    }
    let shock = sample(
        t,
        &[
            (FAIL, 0.0, Both),
            (3.12, 1.3, Out),
            (3.20, 1.0, Both),
            (3.40, 1.0, Both),
            (3.44, 0.0, Both),
        ],
    );
    b.bang(head.x, head.y - 5.0, shock, ALARM);
    // Steam out of both ears.
    for (k, (from, side)) in [
        (3.45, -1.0),
        (3.5, 1.0),
        (3.62, -1.0),
        (3.66, 1.0),
        (4.36, -1.0),
        (4.4, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let u = (t - from) / 0.5;
        let way = u.clamp(0.0, 1.0);
        let steam = Puff {
            r: 9.0,
            n: 4,
            rise: 8.0,
            seed: k,
            ..Puff::SMOKE
        };
        let x = head.x + side * (22.0 + 34.0 * way);
        b.puff(x, head.y - 2.0 - 8.0 * way, u, &steam);
    }
    if let Some(u) = life(t, FIXED, 0.4) {
        // Ding.
        for k in 0..5 {
            let (angle, r) = (fan(k, 5), 22.0 + 16.0 * Ease::Out.at(u));
            let size = if u < 0.6 { 4 } else { 2 };
            let x = CENTER + r * 1.5 * angle.cos() - f64::from(size) / 2.0;
            b.bar(x, at.y - 26.0 - r * angle.sin() - 2.0, size, size, GREEN);
        }
    }
    for k in 0..3 {
        let k = f64::from(k);
        if let Some(u) = life(t, 6.02 + 0.13 * k, 0.5) {
            let x = CENTER - 16.0 + 16.0 * k + 4.0 * (u * 6.0 + k).sin();
            let heart = Art::new(&TINY_HEART, &[(b'X', ALARM)]);
            b.art(x, at.y - 48.0 - 26.0 * u, &heart);
        }
    }
}
