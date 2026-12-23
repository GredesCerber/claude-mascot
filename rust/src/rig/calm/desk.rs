//! A laptop of its own. A hand gets it from behind the back, puts it down,
//! opens it, and puts it away again. In between: an evening of quiet work; an
//! error that only goes away by turning it off and on again; and a program
//! that runs at the first try.
use super::*;
use crate::rig::draw::{px, Body, Brush, GROUND};
use crate::rig::keys::{sample, Key};
use crate::rig::scenes::cast::palm;
use crate::rig::scenes::paint::{fan, life, Art, ALARM, QUESTION, TINY_HEART};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::In;
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const DESK: Calm = Calm {
    action: Action::Laptop,
    odds: [&[4, 3, 2], &[2, 3, 5], &[5, 3, 2], &[2, 5, 3]],
    length: END,
    pose: |_, way, t| pose(way, t),
    behind: |stage, way| {
        if behind_the_back(stage.t) {
            laptop(stage, way);
        }
    },
    front,
};

const END: f64 = 10.0;
const QUIET: usize = 0;
const STUCK: usize = 1;

/// Getting it out and putting it away, the same for every evening.
#[rustfmt::skip]
const FRAME: Tracks = Tracks {
    end: END,
    sq: &[(0.05, 1.0, Both), (0.24, 0.93, Both), (0.46, 1.06, Over), (0.72, 0.88, Both),
        (0.95, 1.0, Both), (8.76, 1.0, Both), (8.9, 0.94, Both), (9.06, 0.9, Both),
        (9.26, 1.05, Both), (9.5, 0.95, Both), (9.74, 1.02, Both), (9.9, 1.0, Both)],
    lean: &[(0.05, 0.0, Both), (0.26, -0.12, Both), (0.46, 0.05, Both), (0.7, 0.13, Both),
        (0.95, 0.0, Both), (8.86, 0.0, Both), (9.04, 0.12, Both), (9.26, 0.04, Both),
        (9.52, -0.11, Both), (9.8, 0.0, Both)],
    crouch: &[(0.55, 0.0, Both), (0.95, 3.0, Both), (8.98, 3.0, Both), (9.26, 0.0, Both)],
    spread: &[(0.6, 0.0, Both), (0.9, 4.0, Both), (9.0, 4.0, Both), (9.26, 0.0, Both)],
    up: [
        &[(0.2, 0.0, Both), (0.44, 5.0, Both), (0.72, 7.0, Both), (0.98, -7.0, Both),
            (8.8, -7.0, Both), (9.04, 5.0, Both), (9.3, 3.0, Both), (9.6, 0.0, Both)],
        &[(0.08, 0.0, Both), (0.26, -5.0, Both), (0.46, 1.0, Over), (0.72, -16.0, Both),
            (0.88, -14.0, Both), (1.08, 2.0, Both), (1.24, -7.0, Both), (8.6, -7.0, Both),
            (8.72, 3.0, Both), (8.88, -14.0, In), (9.04, -16.0, Both), (9.26, 1.0, Both),
            (9.5, -5.0, Both), (9.72, 0.0, Both)],
    ],
    over: [
        &[(0.95, 0.0, Both), (1.2, 8.0, Both), (8.7, 8.0, Both), (8.9, 0.0, Both)],
        &[(0.86, 0.0, Both), (0.98, 14.0, Both), (1.1, 14.0, Both), (1.24, 8.0, Both),
            (8.6, 8.0, Both), (8.72, 14.0, Both), (8.9, 14.0, Both), (9.02, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.1, 1.0, Both), (0.27, 0.3, Both), (0.46, 1.2, Over), (0.72, 1.1, Both),
            (0.9, 1.0, Both), (9.0, 1.0, Both), (9.16, 1.2, Both), (9.34, 1.2, Both),
            (9.52, 0.3, Both), (9.6, 0.3, Both), (9.8, 1.0, Both)],
    ],
    look: [
        &[(0.0, 0.0, Both), (0.1, 5.0, Both), (0.5, 5.0, Both), (0.66, 1.0, Both),
            (1.2, 0.0, Both), (8.9, 0.0, Both), (9.1, 2.0, Both), (9.26, 5.0, Both),
            (9.56, 5.0, Both), (9.76, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.4, 1.0, Both), (0.62, 4.0, Both), (1.2, 1.6, Both),
            (8.7, 1.6, Both), (9.1, 4.0, Both), (9.3, 1.0, Both), (9.6, 0.0, Both)],
    ],
    breath: &[(0.9, 0.3, Both), (1.4, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const DRAWN: &[Key] = &[(0.26, 0.0, Both), (0.46, 1.0, Out), (9.34, 1.0, Both), (9.52, 0.0, In)];
#[rustfmt::skip]
const DOWN: &[Key] = &[(0.48, 0.0, Both), (0.72, 1.0, In), (9.04, 1.0, Both), (9.26, 0.0, Both)];

/// Bursts of typing: from, to, force.
type Bursts = &'static [(f64, f64, f64)];
/// Lines read: from, to, how many.
type Lines = &'static [(f64, f64, f64)];

#[rustfmt::skip]
const WORK: Tracks = Tracks {
    end: END,
    sq: &[(4.98, 1.0, Both), (5.14, 1.05, Both), (5.5, 1.02, Both), (6.3, 1.0, Both),
        (6.42, 0.93, Both), (6.56, 1.0, Both), (7.62, 1.0, Both), (7.8, 1.08, Both),
        (7.9, 0.92, Out), (8.08, 1.0, Both)],
    lean: &[(3.5, 0.0, Both), (4.9, 0.09, Both), (5.12, -0.08, Both), (6.2, -0.07, Both),
        (6.4, 0.05, Both), (6.6, 0.03, Both), (7.62, 0.05, Both), (7.8, -0.05, Both),
        (7.9, 0.07, Out), (8.2, 0.0, Both), (8.36, -0.04, Both), (8.6, 0.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.7, Flat, Flat), (4.98, Dot, Dot), (8.08, Happy, Happy),
        (8.62, Dot, Dot)],
    blinks: &[1.34, 2.28, 3.5, 5.1, 6.36, 7.64],
    ..Tracks::REST
};
const WORK_KEYS: Bursts = &[(2.35, 3.3, 0.7), (3.65, 4.95, 0.85), (6.55, 7.6, 1.0)];
const WORK_LINES: Lines = &[(1.36, 2.26, 2.0), (5.16, 6.3, 3.0)];
/// The last key of the day.
const ENTER: f64 = 7.88;

#[rustfmt::skip]
const TROUBLE: Tracks = Tracks {
    end: END,
    sq: &[(ERROR, 1.0, Both), (2.2, 1.1, Out), (2.45, 1.0, Both), (3.2, 0.96, Both),
        (3.45, 1.02, Both), (4.9, 1.0, Both), (5.16, 1.05, Both), (5.42, 0.86, Both),
        (5.7, 0.9, Both), (5.84, 1.07, Over), (6.1, 1.0, Both), (WORKS, 1.0, Both),
        (7.62, 1.12, Out), (7.85, 1.0, Both)],
    lean: &[(ERROR, 0.0, Both), (2.2, -0.1, Out), (2.45, -0.05, Both), (2.75, 0.13, Both),
        (3.2, 0.14, Both), (3.45, -0.1, Both), (4.6, -0.12, Both), (4.85, 0.05, Both),
        (5.16, 0.0, Both), (5.42, 0.1, Both), (5.7, 0.08, Both), (5.84, -0.04, Both),
        (6.1, 0.0, Both), (WORKS, 0.03, Both), (7.62, -0.1, Out), (7.9, 0.0, Both)],
    up: [
        &[(7.9, 0.0, Both), (8.06, 18.0, Over), (8.36, 16.0, Both), (8.56, 0.0, Both)],
        &[(3.2, 0.0, Both), (3.44, 31.0, Both), (4.56, 31.0, Both), (4.72, 14.0, Both),
            (4.84, 0.0, In), (4.9, 7.0, Both), (5.1, 0.0, Both),
            // By the lid: down, and up again.
            (5.9, 0.0, Both), (6.02, 10.0, Both), (6.18, -7.0, In), (6.34, 0.0, Both),
            (7.0, 0.0, Both), (7.06, -7.0, Both), (7.22, 9.0, Both), (7.4, 0.0, Both),
            (7.9, 0.0, Both), (8.06, 18.0, Over), (8.36, 16.0, Both), (8.56, 0.0, Both)],
    ],
    over: [
        &[(7.9, 0.0, Both), (8.02, -8.0, Both), (8.38, -8.0, Both), (8.54, 0.0, Both)],
        &[(3.2, 0.0, Both), (3.34, -8.0, Both), (3.46, 3.0, Both), (4.56, 3.0, Both),
            (4.7, 4.0, Both), (5.1, 0.0, Both), (5.9, 0.0, Both), (6.02, 6.0, Both),
            (6.18, 6.0, Both), (6.34, -8.0, Both), (6.94, -8.0, Both), (7.06, 6.0, Both),
            (7.22, 6.0, Both), (7.4, 0.0, Both), (7.9, 0.0, Both), (8.02, -8.0, Both),
            (8.38, -8.0, Both), (8.54, 0.0, Both)],
    ],
    look: [
        &[(3.2, 0.0, Both), (3.34, -5.0, Both), (4.5, -4.0, Both), (4.66, 1.0, Both),
            (6.24, 0.0, Both), (6.34, 6.0, Both), (6.6, 6.0, Both), (6.7, -6.0, Both),
            (6.92, -6.0, Both), (7.02, 0.0, Both)],
        &[(3.2, 0.0, Both), (3.34, -7.0, Both), (4.5, -7.0, Both), (4.66, 0.0, Both),
            (5.74, 0.0, Both), (5.84, -4.0, Both), (5.96, 0.0, Both), (6.24, 0.0, Both),
            (6.34, -5.0, Both), (6.92, -6.0, Both), (7.02, 0.0, Both)],
    ],
    open: &[(ERROR, 1.0, Both), (2.18, 1.3, Out), (2.5, 1.0, Both), (5.74, 1.0, Both),
        (5.84, 1.3, Out), (6.1, 1.0, Both), (WORKS, 1.0, Both), (7.6, 1.3, Out),
        (7.9, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.66, Flat, Flat), (3.3, Dot, Dot), (5.0, Flat, Flat),
        (5.36, Squeeze, Squeeze), (5.72, Dot, Dot), (7.92, Happy, Happy), (8.6, Dot, Dot)],
    blinks: &[1.7, 3.9, 6.66],
    ..Tracks::REST
};
const TROUBLE_KEYS: Bursts = &[(1.34, 2.08, 0.8)];
const TROUBLE_LINES: Lines = &[(2.7, 3.2, 1.0)];
const ERROR: f64 = 2.1;
const WORKS: f64 = 7.5;

#[rustfmt::skip]
const TRIUMPH: Tracks = Tracks {
    end: END,
    sq: &[(3.4, 1.0, Both), (3.72, 1.14, Both), (3.8, 1.15, Both), (HIT, 0.8, In),
        (4.12, 0.95, Both), (5.3, 0.9, Both), (DONE, 0.9, Both), (5.52, 1.12, Out),
        (5.68, 0.84, Both), (5.8, 1.12, Out), (6.04, 0.84, Both), (6.14, 1.12, Out),
        (6.42, 0.84, Both), (6.62, 1.0, Both)],
    lean: &[(1.3, 0.0, Both), (3.3, 0.09, Both), (3.72, -0.13, Both), (HIT, 0.12, In),
        (4.2, 0.03, Both), (5.3, 0.13, Both), (DONE, 0.13, Both), (5.52, -0.05, Out),
        (5.75, 0.0, Both), (7.7, 0.0, Both), (7.9, 0.09, Both), (8.4, 0.09, Both),
        (8.6, 0.0, Both)],
    up: [
        &[(DONE, 0.0, Both), (5.55, 27.0, Out), (6.3, 27.0, Both), (6.6, 10.0, Both),
            (7.6, 10.0, Both), (7.8, 0.0, Both)],
        &[(3.36, 0.0, Both), (3.7, 33.0, Out), (3.8, 34.0, Both), (HIT, -3.0, In),
            (4.06, 0.0, Both), (DONE, 0.0, Both), (5.55, 27.0, Out), (6.3, 27.0, Both),
            (6.6, 10.0, Both), (7.6, 10.0, Both), (7.8, 12.0, Both), (8.5, 12.0, Both),
            (8.6, 0.0, Both)],
    ],
    over: [
        &[(DONE, 0.0, Both), (5.5, -8.0, Both), (7.62, -8.0, Both), (7.8, 0.0, Both)],
        &[(3.36, 0.0, Both), (3.5, -8.0, Both), (3.86, -8.0, Both), (HIT, 6.0, Both),
            (4.1, 0.0, Both), (DONE, 0.0, Both), (5.5, -8.0, Both), (7.6, -8.0, Both),
            (7.8, 10.0, Both), (8.5, 10.0, Both), (8.6, 0.0, Both)],
    ],
    look: [
        &[(6.4, 0.0, Both)],
        &[(3.4, 0.0, Both), (3.7, -2.0, Both), (HIT, 1.0, Both), (DONE, 0.0, Both),
            (5.5, -6.0, Both), (6.4, -5.0, Both), (6.7, -3.0, Both), (7.6, -3.0, Both),
            (7.8, 0.0, Both)],
    ],
    open: &[(4.0, 1.0, Both), (4.3, 1.2, Both), (5.3, 1.35, Both), (5.6, 1.35, Both),
        (5.8, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.4, Flat, Flat), (3.42, Dot, Dot), (3.84, Squeeze, Squeeze),
        (4.0, Dot, Dot), (5.7, Happy, Happy), (8.62, Dot, Dot)],
    blinks: &[1.32, 2.0, 4.34],
    ..Tracks::REST
};
const TRIUMPH_KEYS: Bursts = &[(1.36, 1.9, 0.6), (2.06, 3.36, 1.25)];
const HIT: f64 = 3.92;
const DONE: f64 = 5.42;

fn typing(act: &mut Act, t: f64, bursts: Bursts) {
    for &(from, to, force) in bursts {
        let on = force * hold(t, from, to, 0.12);
        if on <= 0.0 {
            continue;
        }
        // Never quite even: words, not a drum.
        let beat = TAU * ((t - from) * 3.4 + 0.22 * ((t - from) * 9.0).sin());
        act.up[0] += 9.0 * on * beat.sin().max(0.0);
        act.up[1] += 9.0 * on * (-beat).sin().max(0.0);
        act.sq += 0.016 * on * (2.0 * beat).sin();
        act.lean += 0.022 * on * beat.sin();
        act.look.x += 2.2 * on * ((t - from) * 5.0).sin();
    }
}

/// The eyes run along a line and jump back to the next one.
fn reading(act: &mut Act, t: f64, texts: Lines) {
    for &(from, to, lines) in texts {
        let on = hold(t, from, to, 0.1);
        let line = part(t, from, to) * lines;
        let u = line.fract();
        let along = if u < 0.82 { u / 0.82 } else { (1.0 - u) / 0.18 };
        act.look.x += on * (9.0 * along - 4.5);
        act.look.y += on * (0.9 * line.floor() - 1.0);
        act.lean += on * 0.03 * (along - 0.5);
    }
}

fn pose(way: usize, t: f64) -> Pose {
    let (table, keys, lines): (&Tracks, Bursts, Lines) = match way {
        STUCK => (&TROUBLE, TROUBLE_KEYS, TROUBLE_LINES),
        QUIET => (&WORK, WORK_KEYS, WORK_LINES),
        _ => (&TRIUMPH, TRIUMPH_KEYS, &[]),
    };
    let mut act = Act::at(t, &FRAME);
    let story = Act::at(t, table);
    act.sq += story.sq - 1.0;
    act.lean += story.lean;
    act.look.x += story.look.x;
    act.look.y += story.look.y;
    act.open *= story.open;
    act.mood = story.mood;
    for side in [0, 1] {
        act.up[side] += story.up[side];
        act.over[side] += story.over[side];
    }
    typing(&mut act, t, keys);
    reading(&mut act, t, lines);
    let cheeks = match way {
        STUCK => {
            // Scratching: the nails go over the head, the head goes along.
            let on = hold(t, 3.42, 4.56, 0.12);
            let scratch = on * (TAU * (t - 3.42) * 5.2).sin();
            act.over[1] += 4.0 * scratch;
            act.up[1] += 2.0 * scratch;
            act.shake += 1.3 * scratch;
            // Who, me? A foot whistles along.
            act.shake += 2.2 * hold(t, 6.3, 7.0, 0.14) * (TAU * (t - 6.3) / 0.36).sin();
            hold(t, 7.8, 8.8, 0.2)
        }
        QUIET => {
            let press = bump(t, 7.66, ENTER);
            act.up[1] += 17.0 * press;
            hold(t, 8.0, 8.9, 0.2)
        }
        _ => {
            if (4.2..DONE).contains(&t) {
                // Come on, come on.
                act.shake += (0.3 + 0.8 * part(t, 4.2, DONE)) * (t * 66.0).sin();
            }
            act.hop(&[(5.46, 5.7, 11.0), (5.76, 6.06, 17.0), (6.12, 6.42, 12.0)]);
            act.crouch *= 1.0 - 0.8 * hold(t, 5.44, 6.62, 0.1);
            let dance = hold(t, 6.6, 7.7, 0.16);
            let beat = (TAU * (t - 6.6) / 0.52).sin();
            act.shake += 5.0 * dance * beat;
            act.lean += 0.08 * dance * beat;
            act.up[0] += 7.0 * dance * beat;
            act.up[1] -= 7.0 * dance * beat;
            // Good laptop.
            act.up[1] += 5.0 * hold(t, 7.86, 8.5, 0.1) * (TAU * (t - 7.86) / 0.24).sin();
            hold(t, 5.6, 8.9, 0.2)
        }
    };
    act.over = act.over.map(|over| over.max(0.0));
    let mut pose = act.pose();
    pose.cheeks = cheeks;
    pose
}

const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const SCREEN: u32 = 0x2C3A52;
const INK: u32 = 0x8FE3A5;
const GREEN: u32 = 0x4DB56A;
const AMBER: u32 = 0xE59A3C;
const CENTER: f64 = 140.0;
const FLOOR: f64 = GROUND as f64;

const TICK: [&str; 5] = ["......XX", ".....XX.", "XX..XX..", ".XXXX...", "..XX...."];
const PROMPT: [&str; 5] = ["XX....", ".XX...", "..XX..", ".XX...", "XX....."];

fn behind_the_back(t: f64) -> bool {
    (0.26..0.38).contains(&t) || (9.42..9.52).contains(&t)
}

/// How far the lid is open.
#[rustfmt::skip]
fn lid(way: usize, t: f64) -> f64 {
    let whole = sample(t, &[(0.9, 0.0, Both), (1.12, 1.0, Over), (8.72, 1.0, Both),
        (8.88, 0.0, In)]);
    if way != STUCK {
        return whole;
    }
    whole * sample(t, &[(6.02, 1.0, Both), (6.18, 0.0, In), (7.04, 0.0, Both),
        (7.24, 1.0, Over)])
}

/// Middle of the bottom edge: out from behind the back, onto the floor.
fn place(way: usize, t: f64, body: &Body, pose: &Pose) -> Vec2 {
    let (out, down) = (sample(t, DRAWN), sample(t, DOWN));
    let hand = palm(body, pose, 1);
    let x = 146.0 + (hand.x + 18.0 - 146.0) * out;
    let y = 196.0 + (hand.y + 3.0 - 196.0) * out;
    let knock = |at: f64, height: f64| height * bump(t, at, at + 0.14);
    let jumps = match way {
        QUIET => knock(ENTER, 3.0),
        STUCK => knock(ERROR, 4.0) + knock(4.84, 2.0) + knock(6.18, 2.0),
        _ => knock(HIT, 9.0) + knock(HIT + 0.14, 3.0) + knock(DONE, 4.0),
    };
    Vec2::new(x + (CENTER - x) * down, y + (FLOOR - y) * down - jumps)
}

/// The case seen from behind, its lid open by so much. Returns the height of
/// the lid.
fn case(b: &mut Brush<'_>, x: f64, y: f64, open: f64, alpha: f64) -> i32 {
    let solid = ((255.0 * alpha.clamp(0.0, 1.0)) as u32) << 24;
    let mut bar = |x: f64, y: f64, w: i32, h: i32, rgb: u32| {
        b.rect(px(x), px(y), w, h, solid | rgb);
    };
    let lid = px(10.0 * open) * 2;
    bar(x - 30.0, y - 6.0, 60, 4, CASE_LIGHT);
    bar(x - 28.0, y - 2.0, 56, 2, CASE_DARK);
    if lid <= 4 {
        bar(x - 26.0, y - 10.0, 52, 4, CASE);
        bar(x - 26.0, y - 10.0, 52, 2, CASE_LIGHT);
        return 0;
    }
    let h = f64::from(lid);
    bar(x - 26.0, y - 6.0 - h, 52, lid, CASE);
    bar(x - 26.0, y - 6.0 - h, 52, 2, CASE_LIGHT);
    bar(x + 24.0, y - 4.0 - h, 2, lid - 2, CASE_DARK);
    bar(x - 26.0, y - 8.0, 52, 2, CASE_DARK);
    lid
}

fn laptop(stage: &mut Stage<'_, '_>, way: usize) {
    let t = stage.t;
    let at = place(way, t, stage.body, stage.pose);
    let (x, y) = (f64::from(px(at.x)), f64::from(px(at.y)));
    let b = &mut *stage.brush;
    let lid = case(b, x, y, lid(way, t), 1.0);
    if lid < 16 {
        return;
    }
    // The lamp on the lid tells how things are going.
    let y = y - 6.0 - f64::from(lid) / 2.0;
    let mut lamp = |back: u32, rows: &[&str], ink: u32| {
        b.bar(x - 10.0, y - 7.0, 20, 14, back);
        if !rows.is_empty() {
            b.art(x, y, &Art::new(rows, &[(b'X', ink)]).sign());
        }
    };
    let blink = (t * 2.2).fract() < 0.55;
    match way {
        STUCK if (ERROR..6.1).contains(&t) => {
            let dim = t < 2.7 && ((t - ERROR) * 8.0) as i32 % 2 == 1;
            lamp(if dim { 0xB06F22 } else { AMBER }, &QUESTION, 0xFFFFFF);
        }
        STUCK if t >= WORKS => lamp(GREEN, &TICK, 0xFFFFFF),
        STUCK if t > 7.1 => lamp(CASE_DARK, &[], 0),
        QUIET if t > ENTER => lamp(GREEN, &TICK, 0xFFFFFF),
        2.. if t >= DONE => lamp(GREEN, &TICK, 0xFFFFFF),
        2.. if t > HIT => {
            lamp(SCREEN, &[], 0);
            let n = ((t - HIT) / 0.24) as i32 % 4;
            for k in 0..n {
                b.bar(x - 7.0 + 5.0 * f64::from(k), y - 2.0, 4, 4, INK);
            }
        }
        _ => {
            lamp(SCREEN, &PROMPT, INK);
            if blink {
                b.bar(x + 2.0, y + 3.0, 6, 2, INK);
            }
        }
    }
}

fn front(stage: &mut Stage<'_, '_>, way: usize) {
    let t = stage.t;
    if (0.38..9.42).contains(&t) {
        laptop(stage, way);
    }
    let lids = |from: f64, to: f64| (from..to).contains(&t);
    let holds = lids(0.3, 1.2) || lids(8.64, 9.5);
    let shuts = way == STUCK && (lids(5.92, 6.3) || lids(6.98, 7.36));
    let pats = way > STUCK && lids(7.72, 8.6);
    if holds || shuts || pats {
        stage.arm(1);
    }
    let at = place(way, t, stage.body, stage.pose);
    let b = &mut *stage.brush;
    let ding = [ENTER, WORKS, DONE][way.min(2)];
    if let Some(u) = life(t, ding, 0.4) {
        for k in 0..5 {
            let (angle, r) = (fan(k, 5), 20.0 + 14.0 * Ease::Out.at(u));
            let size = if u < 0.6 { 4 } else { 2 };
            let x = CENTER + r * 1.6 * angle.cos() - f64::from(size) / 2.0;
            b.bar(x, at.y - 22.0 - r * angle.sin() - 2.0, size, size, GREEN);
        }
    }
    if way > STUCK {
        for k in 0..3 {
            let k = f64::from(k);
            if let Some(u) = life(t, 7.9 + 0.17 * k, 0.55) {
                let x = CENTER - 16.0 + 16.0 * k + 3.0 * (PI * (2.0 * u + k)).sin();
                let heart = Art::new(&TINY_HEART, &[(b'X', ALARM)]);
                b.art(x, at.y - 56.0 - 22.0 * u, &heart);
            }
        }
    }
}

/// A laptop whose owner was called away.
#[derive(Clone, Copy, Debug)]
pub(in crate::rig) struct Left {
    /// Top left corner of a picture 16 px high, as other props have it.
    pub at: (i32, i32),
    open: f64,
}

pub(super) fn left(way: usize, t: f64, body: &Body, pose: &Pose) -> Option<Left> {
    (0.3..9.48).contains(&t).then(|| {
        let at = place(way, t, body, pose);
        Left {
            at: (px(at.x) - 30, px(at.y) - 16),
            open: lid(way, t),
        }
    })
}

impl Left {
    /// `t` seconds later the lid has fallen shut.
    pub fn paint(&self, b: &mut Brush<'_>, (x, y): (i32, i32), t: f64, alpha: f64) {
        let open = self.open * (1.0 - Ease::In.at(part(t, 0.05, 0.2)));
        case(b, f64::from(x + 30), f64::from(y + 16), open, alpha);
    }
}
