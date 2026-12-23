//! Scene 74, writing code: ten lines, a long look, and one line is left.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, pop, Art, Colors};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out};
use Mood::{Angry, Dot, Flat, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 74,
    pose,
    holds: |t| [(2.8..4.2).contains(&t) || (4.7..4.98).contains(&t); 2],
    behind,
    mid: |stage| {
        if (0.6..6.2).contains(&stage.t) {
            keyboard(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.24, 0.0, Both), (0.5, -42.0, Out), (2.86, -42.0, Both), (3.05, -46.0, Both),
        (3.9, -46.0, Both), (4.1, -42.0, Both), (6.3, -42.0, Both), (6.62, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.24, 0.86, Both), (0.32, 1.08, Out), (0.52, 0.9, Out),
        (0.7, 1.0, Both), (2.7, 0.96, Both), (2.78, 1.08, Out), (3.0, 1.0, Both),
        (3.5, 0.97, Both), (3.9, 1.03, Both), (4.3, 1.0, Both), (4.46, 1.06, Both),
        (4.56, 0.84, In), (4.7, 1.0, Both), (4.95, 1.02, Both), (5.55, 1.0, Both),
        (5.7, 0.92, Both), (5.84, 1.08, Out), (6.0, 1.0, Both), (6.27, 0.9, Both),
        (6.4, 1.06, Both), (6.62, 0.94, Both), (6.75, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.34, -0.12, Both), (0.56, 0.0, Both), (1.0, 0.05, Both),
        (1.8, 0.09, Both), (2.7, 0.14, Both), (2.8, -0.08, Out), (3.05, -0.05, Both),
        (3.3, -0.13, Both), (3.6, 0.1, Both), (3.86, 0.1, Both), (4.0, 0.0, Both),
        (4.4, 0.02, Both), (4.56, 0.1, In), (4.72, 0.0, Both), (5.0, 0.05, Both),
        (5.6, 0.05, Both), (5.84, -0.08, Out), (6.2, 0.0, Both), (6.3, 0.1, Both),
        (6.6, 0.0, Both)],
    up: [
        &[(0.24, 0.0, Both), (0.36, 14.25, Out), (0.6, 0.0, Both), (0.92, -13.05, Both),
            (6.0, -13.05, Both), (6.2, 0.0, Both)],
        &[(0.24, 0.0, Both), (0.36, 14.25, Out), (0.6, -9.0, Both), (0.7, -13.05, Both),
            (4.3, -13.05, Both), (4.44, 9.75, Both), (4.56, -16.05, In), (4.8, -13.05, Both),
            (6.18, -13.05, Both), (6.4, 0.0, Both)],
    ],
    over: [
        &[(0.74, 0.0, Both), (0.92, 14.0, Both), (2.72, 14.0, Both), (2.82, 8.0, Both),
            (3.9, 8.0, Both), (4.0, 14.0, Both), (5.7, 14.0, Both), (6.0, 10.0, Both),
            (6.1, 0.0, Both)],
        &[(0.8, 0.0, Both), (0.94, 14.0, Both), (2.76, 14.0, Both), (2.9, 8.0, Both),
            (3.9, 8.0, Both), (4.0, 14.0, Both), (4.3, 14.0, Both), (4.38, 0.0, Both),
            (4.48, 0.0, Both), (4.56, 14.0, In), (5.7, 14.0, Both), (5.98, 0.0, Both)],
    ],
    look: [
        &[(0.06, 0.0, Both), (0.2, 4.5, Both), (0.6, 5.0, Both), (3.1, 5.0, Both),
            (6.2, 5.0, Both), (6.5, 4.0, Both), (6.75, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.12, -4.8, Both), (0.4, -2.4, Both), (1.0, -3.6, Both),
            (2.7, -0.4, Both), (2.86, -0.8, Both), (3.0, -4.4, Both), (3.7, -0.4, Both),
            (3.96, -1.2, Both), (4.4, -1.2, Both), (4.6, -2.4, Both), (5.5, -2.0, Both),
            (6.2, -2.0, Both), (6.42, -4.8, Both), (6.7, 0.0, Both)],
    ],
    lids: [
        &[(3.24, 1.0, Both), (3.3, 0.55, Both), (3.6, 0.55, Both), (3.68, 1.0, Both)],
        &[(3.6, 1.0, Both), (3.68, 0.55, Both), (3.9, 0.55, Both), (3.98, 1.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (1.5, Flat, Flat), (1.95, Angry, Angry), (2.74, Dot, Dot),
        (4.4, Angry, Angry), (4.6, Dot, Dot), (5.7, Happy, Happy), (6.16, Dot, Dot)],
    blinks: &[0.78, 1.4, 2.96, 4.82, 6.74],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -230.0, Both), (0.4, 0.0, In), (0.47, -7.0, Out), (0.54, 0.0, In),
    (6.2, 0.0, Both), (6.27, 4.0, Out), (6.54, -240.0, In)];
#[rustfmt::skip]
const TYPED: &[Key] = &[(1.0, 0.0, Both), (1.5, 1.6, Lin), (1.9, 4.0, Lin), (2.7, 10.0, Lin)];
#[rustfmt::skip]
const SELECT: &[Key] = &[(3.98, 0.0, Both), (4.26, 10.0, Lin)];
#[rustfmt::skip]
const AGAIN: &[Key] = &[(4.98, 0.0, Both), (5.1, 0.3, Lin), (5.2, 0.3, Both), (5.34, 0.7, Lin),
    (5.42, 0.7, Both), (5.52, 1.0, Lin)];
#[rustfmt::skip]
const HELD: &[Key] = &[(0.66, 0.0, Both), (0.92, 1.0, Both), (5.98, 1.0, Both), (6.2, 0.0, In)];
#[rustfmt::skip]
const REACH: &[Key] = &[(0.52, 0.0, Both), (0.64, 1.0, Both), (0.69, 1.0, Both), (0.78, 0.0, Both),
    (6.0, 0.0, Both), (6.12, 1.0, Both), (6.22, 1.0, Both), (6.3, 0.0, Both)];
/// The moment the ten lines go.
const DELETE: f64 = 4.56;
/// They break up from the first to the last, one after the other.
const PIECES: f64 = 0.012;

const FLOOR: f64 = 216.0;
/// Middle of the monitor.
const DESK: f64 = 208.0;
/// Its side towards the pet.
const SIDE: f64 = DESK - 58.0;
const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const SCREEN: u32 = 0x232C3F;
const BAR: u32 = 0x35425C;
const GREEN: u32 = 0x4DB56A;
const SYNTAX: [u32; 6] = [0xE98A6A, 0x8FD3A5, 0xE8C56A, 0x8FB4F0, 0xC79BF0, 0xC3CEDC];
/// Indent and the words of a line, in pixels.
const LINES: [(f64, &[f64]); 10] = [
    (0.0, &[18.0, 26.0]),
    (4.0, &[10.0, 22.0, 14.0]),
    (4.0, &[26.0, 12.0]),
    (8.0, &[14.0, 8.0, 24.0]),
    (8.0, &[20.0, 30.0]),
    (12.0, &[12.0, 18.0, 10.0]),
    (8.0, &[30.0, 10.0]),
    (4.0, &[8.0, 24.0, 16.0]),
    (0.0, &[6.0]),
    (0.0, &[22.0, 14.0]),
];
const TICK: [&str; 5] = ["......XX", ".....XX.", "XX..XX..", ".XXXX...", "..XX...."];
const WHITE: Colors = &[(b'X', 0xFFFFFF)];

fn typing(t: f64) -> bool {
    (1.0..2.72).contains(&t)
        || (4.98..5.1).contains(&t)
        || (5.2..5.34).contains(&t)
        || (5.42..5.52).contains(&t)
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (1.0..2.72).contains(&t) {
        // Faster and faster.
        let beat = PI * sample(t, &[(1.0, 0.0, Both), (1.5, 5.0, Lin), (2.7, 22.0, Lin)]);
        act.up[0] += 7.5 * (beat / 2.0).sin().abs();
        act.up[1] += 7.5 * (beat / 2.0).cos().abs();
        act.sq += 0.018 * beat.sin();
    } else if typing(t) {
        act.up[0] += 6.0 * (t * 30.0).sin().abs();
        act.up[1] += 6.0 * (t * 30.0).cos().abs();
    }
    act.hop(&[(0.24, 0.5, 12.0), (6.3, 6.62, 9.0)]);
    act.steps(&[(2.86, 3.05), (3.9, 4.1)]);
    // It draws the keyboard out from behind the monitor and pushes it back.
    act.touch(1, Vec2::new(SIDE + 2.0, FLOOR - 25.0), sample(t, REACH));
    act.pose()
}

/// Words appear up to `length` pixels; returns the length of the whole line.
fn words(
    b: &mut Brush<'_>,
    x: f64,
    y: f64,
    h: i32,
    words: &[f64],
    length: f64,
    tint: usize,
) -> f64 {
    let mut at = 0.0;
    for (k, word) in words.iter().enumerate() {
        let seen = px((length - at).min(*word) / 2.0) * 2;
        b.bar(x + at, y, seen, h, SYNTAX[(tint + k) % 6]);
        at += word + 4.0;
    }
    at - 4.0
}

fn whole(words: &[f64]) -> f64 {
    words.iter().sum::<f64>() + 4.0 * (words.len() as f64 - 1.0)
}

fn monitor(b: &mut Brush<'_>, t: f64) {
    let foot = FLOOR + f64::from(px(sample(t, FALL).min(0.0)));
    if foot < 4.0 {
        return;
    }
    let (x, y) = (SIDE, foot - 122.0);
    b.bar(DESK - 22.0, foot - 4.0, 44, 4, CASE_DARK);
    b.bar(DESK - 5.0, foot - 16.0, 10, 12, CASE_DARK);
    b.bar(x, y, 116, 108, CASE);
    b.bar(x, y, 116, 3, CASE_LIGHT);
    b.bar(x + 4.0, y + 4.0, 108, 98, SCREEN);
    b.bar(x + 4.0, y + 4.0, 108, 8, BAR);
    for (k, color) in [0xE5405E, 0xF2BC4B, GREEN].into_iter().enumerate() {
        b.bar(x + 8.0 + 7.0 * k as f64, y + 6.0, 4, 4, color);
    }
    if !(0.7..6.18).contains(&t) {
        return;
    }
    if t > 6.06 {
        // Shuts to a line and is off.
        let h = f64::from(px(43.0 * part(6.18 - t, 0.0, 0.1))) * 2.0 + 2.0;
        b.bar(x + 4.0, y + 57.0 - h / 2.0, 108, h as i32, 0xDDF3F7);
        return;
    }
    let mut caret = (x + 18.0, y + 17.0, 8);
    if t < DELETE + 10.0 * PIECES {
        let (typed, selected) = (sample(t, TYPED), sample(t, SELECT));
        for (i, (indent, line)) in LINES.into_iter().enumerate() {
            if t >= DELETE + PIECES * i as f64 {
                continue;
            }
            let share = (typed - i as f64).min(1.0);
            if share <= 0.0 {
                break;
            }
            let (x, y) = (x + 16.0 + indent, y + 17.0 + 8.0 * i as f64);
            if selected > i as f64 {
                b.bar(DESK - 46.0, y - 2.0, 96, 8, 0x4666A8);
            }
            let length = whole(line) * share;
            words(b, x, y, 4, line, length, 2 * i);
            caret = (x + 2.0 + length, y, 8);
        }
    } else {
        let line = [18.0, 30.0, 18.0];
        let length = whole(&line) * sample(t, AGAIN);
        words(b, x + 18.0, y + 50.0, 6, &line, length, 1);
        caret = (x + 20.0 + length, y + 50.0, 10);
    }
    if typing(t) || (t * 3.4) as i32 % 2 == 0 {
        b.bar(caret.0, caret.1 - 2.0, 2, caret.2, 0xF6F1E7);
    }
    let k = pop(t, 5.66, 9.0);
    if k > 0.0 {
        b.disc(DESK, y + 78.0, 13.0 * k, GREEN);
    }
    if k > 0.6 {
        b.art(DESK, y + 78.0, &Art::new(&TICK, WHITE).size(k, k).sign());
    }
}

/// Out from behind the monitor, then in front of the belly, along its tilt.
fn keyboard(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let k = sample(t, HELD);
    let body = stage.body;
    let hidden = Vec2::new(SIDE + 39.0, FLOOR - 26.0);
    let x = hidden.x + (f64::from(body.center) - hidden.x) * k;
    let y = hidden.y + (f64::from(body.bottom) + 1.0 - hidden.y) * k;
    let b = &mut *stage.brush;
    let drop = |x: f64| {
        if k > 0.9 {
            f64::from(body.slope(px(x)))
        } else {
            0.0
        }
    };
    // What is still behind the monitor does not show.
    let shown = |x: f64, w: f64| px((SIDE - x).min(w));
    for i in -38..38 {
        let x = x + f64::from(i);
        let y = (y - 5.0 + drop(x)).min(FLOOR - 13.0);
        let w = shown(x, 1.0);
        b.bar(x, y, w, 13, CASE_DARK);
        b.bar(x, y, w, 2, CASE);
        b.bar(x, y + 11.0, w, 2, BAR);
    }
    for i in 0..11 {
        let hit = typing(t) && chance((t * 14.0) as usize, i) > 0.72;
        let x = x - 34.0 + 6.0 * i as f64 + if i > 7 { 4.0 } else { 0.0 };
        let y = (y - 1.0 + drop(x)).min(FLOOR - 9.0) + f64::from(u8::from(hit));
        b.bar(
            x,
            y,
            shown(x, 4.0),
            2,
            if hit { 0x8FB4F0 } else { 0xA9B4C4 },
        );
    }
    let x = x - 12.0;
    let y = (y + 3.0 + drop(x + 12.0)).min(FLOOR - 5.0);
    b.bar(x, y, shown(x, 24.0), 2, 0xA9B4C4);
}

fn behind(stage: &mut Stage<'_, '_>) {
    monitor(stage.brush, stage.t);
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let b = &mut *stage.brush;
    b.kick(DESK, FLOOR, (t - 0.4) / 0.35, 36.0, 7);
    for i in 0..24 {
        // Ten lines fall apart and pile up nowhere.
        if let Some(u) = life(t, DELETE + PIECES * (i % 10) as f64 - 0.02, 0.5) {
            let x = DESK - 44.0 + 84.0 * chance(i, 0) + 20.0 * (chance(i, 1) - 0.5) * u;
            let y = FLOOR - 105.0 + 8.0 * (i % 10) as f64 + 60.0 * u * u - 12.0 * u;
            let (w, h) = if u < 0.5 { (6, 4) } else { (4, 2) };
            if y < FLOOR - 28.0 {
                b.bar(x, y, w, h, SYNTAX[i % 6]);
            }
        }
    }
    for i in 0..3 {
        // Hm...
        let i = f64::from(i);
        let r = 3.6 * pop(t, 3.0 + 0.24 * i, 3.86);
        if r > 0.0 {
            b.disc(
                head.x + 4.0 + 11.0 * i,
                head.y - 12.0 - 3.0 * i,
                r,
                0x9FAABC,
            );
        }
    }
}
