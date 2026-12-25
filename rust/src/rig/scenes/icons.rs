//! At other icons of the desktop: it knocks on a program like on a door, tries
//! to push an icon along, and measures a new one.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM, QUESTION};
use super::{Scene, Stage};
use crate::rig::keys::{bump, part, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Out};
use Mood::{Dot, Flat, Happy, Squeeze};

const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
const GOLD: u32 = 0xF6C343;
const GOLD_DARK: u32 = 0xB9821F;
const YELLOW: u32 = 0xFFD23F;
const DARK: u32 = 0x3A3F4C;
const PAPER: u32 = 0xFFFDF5;
const INK: u32 = 0x5F6880;

fn at(t: f64, end: f64) -> Act {
    let tracks = Tracks {
        end,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

/// From 0 to 1 between two moments.
fn go(t: f64, from: f64, to: f64) -> f64 {
    Both.at(part(t, from, to))
}

fn mix(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn question(stage: &mut Stage<'_, '_>, from: f64, to: f64) {
    let size = pop(stage.t, from, to);
    if size > 0.1 {
        let head = stage.head();
        let up = 20.0 + 2.0 * (stage.t * 5.0).sin();
        let art = Art::new(&QUESTION, &[(b'X', 0x5AA9F0)])
            .size(1.4 * size, 1.4 * size)
            .sign();
        stage.brush.art(head.x + 24.0, head.y - up, &art);
    }
}

// ------------------------------------------------------------------- the door

pub(super) static DOOR: Scene = Scene {
    pose: knocks,
    front: door,
    ..Scene::BARE
};
const DOOR_END: f64 = 6.0;
/// When the foot comes down.
const RAPS: [f64; 5] = [0.7, 1.0, 2.6, 2.82, 3.04];
/// The bell is up between these moments.
const BELL: (f64, f64) = (3.35, 4.65);

fn knocks(t: f64) -> Pose {
    let mut act = at(t, DOOR_END);
    let mut kicked = 0.0;
    for from in RAPS {
        // Up slowly, down at once.
        let raised =
            Out.at(part(t, from - 0.2, from - 0.06)) * (1.0 - In.at(part(t, from - 0.06, from)));
        act.feet[3] += 13.0 * raised;
        kicked += 7.0 * raised;
        act.sq -= 0.035 * bump(t, from - 0.03, from + 0.12);
    }
    let polite = hold(t, 0.25, 1.25, 0.2) + hold(t, 2.3, 3.2, 0.2);
    act.lean -= 0.07 * polite;
    act.look.y += 3.0 * polite;
    act.over[0] += 8.0 * polite;
    // An ear down to the ground.
    let listens = hold(t, 1.2, 2.3, 0.3);
    act.lean += 0.4 * listens;
    act.crouch += 9.0 * listens;
    act.look.x -= 6.0 * hold(t, 1.4, 2.15, 0.15);
    act.up[0] += 24.0 * listens;
    let rings = hold(t, BELL.0 - 0.1, BELL.1, 0.2);
    act.up[1] += 24.0 * rings + 4.0 * rings * (t * 22.0).sin();
    act.out[1] += 4.0 * rings;
    act.look.x += 5.0 * rings;
    let shrugs = hold(t, 4.7, 5.75, 0.18);
    act.up[0] += 15.0 * shrugs;
    act.up[1] += 15.0 * shrugs;
    act.out[0] += 4.0 * shrugs;
    act.out[1] += 4.0 * shrugs;
    act.sq += 0.07 * shrugs;
    act.lean += 0.08 * shrugs;
    act.mood = [match t {
        _ if (BELL.0 + 0.2..BELL.1 - 0.2).contains(&t) => Happy,
        _ if (4.75..5.75).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    let mut pose = act.pose();
    pose.feet[3].x += kicked;
    pose
}

fn door(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for from in RAPS {
        if let Some(u) = life(t, from, 0.32) {
            // Knock marks around the sole.
            for (side, angle) in [(1.0, 0.15), (1.0, 0.32), (-1.0, 0.2), (1.0, 0.5)] {
                let angle = PI * angle;
                let on = |r: f64| {
                    let x = CX + 22.0 + side * r * angle.cos();
                    Vec2::new(x, FLOOR - 4.0 - r * angle.sin())
                };
                let near = 8.0 + 10.0 * u;
                let long = 12.0 * (1.0 - u) + 3.0;
                stage.brush.line(on(near), on(near + long), 4, YELLOW);
            }
        }
    }
    let size = pop(t, BELL.0, BELL.1);
    if size > 0.15 {
        const BELL_ART: [&str; 9] = [
            "...DD...", "..GGGG..", ".GLGGGG.", ".GLGGGG.", ".GLGGGG.", "GGGGGGGG", "DDDDDDDD",
            "...DD...", "........",
        ];
        let colors = [(b'G', GOLD), (b'D', GOLD_DARK), (b'L', 0xFFF3C4)];
        let palm = stage.palm(1);
        let swing = 0.3 * (t * 22.0).sin();
        let art = Art::new(&BELL_ART, &colors)
            .row(0.0)
            .turn(swing)
            .size(2.0 * size, 2.0 * size);
        stage.brush.art(palm.x + 6.0, palm.y - 24.0, &art);
        stage.arm(1);
        for i in 0..3 {
            if let Some(u) = life(t, BELL.0 + 0.2 + 0.3 * f64::from(i), 0.4) {
                for side in [-1.0, 1.0] {
                    let x = palm.x + 6.0 + side * (22.0 + 8.0 * u);
                    let from = Vec2::new(x, palm.y - 20.0);
                    let to = Vec2::new(x + side * 6.0, palm.y - 26.0);
                    stage.brush.line(from, to, 2, GOLD);
                    let from = Vec2::new(x, palm.y - 6.0);
                    let to = Vec2::new(x + side * 6.0, palm.y - 4.0);
                    stage.brush.line(from, to, 2, GOLD);
                }
            }
        }
    }
    question(stage, 4.75, 5.75);
}

// ------------------------------------------------------------ pushes it along

pub(super) static NUDGE: Scene = Scene {
    pose: nudges,
    front: nudged,
    ..Scene::BARE
};
const NUDGE_END: f64 = 5.0;
const PUSH: (f64, f64) = (0.8, 2.6);
const SLIPS: f64 = 2.6;

/// Where it stands to push, and where it slips to.
const FROM: f64 = -14.0;
const TO: f64 = 10.0;

fn nudges(t: f64) -> Pose {
    let mut act = at(t, NUDGE_END);
    let slips = Out.at(part(t, SLIPS, SLIPS + 0.3));
    act.x += FROM * go(t, 0.15, 0.6) + (TO - FROM) * slips - TO * go(t, 4.35, 4.8);
    act.stride((0.15, 0.6), (0.0, FROM));
    act.stride((4.35, 4.8), (TO, 0.0));
    let pushes = hold(t, PUSH.0 - 0.2, PUSH.1 + 0.15, 0.2);
    // Twice as hard the second time.
    let hard = 1.0 + 0.35 * go(t, 1.6, 1.9);
    act.lean += 0.27 * pushes * hard;
    act.crouch += 4.0 * pushes * hard;
    act.sq -= 0.05 * pushes;
    act.spread += 7.0 * pushes;
    act.up[1] -= 9.0 * pushes;
    act.out[1] += 5.0 * pushes;
    act.up[0] += 8.0 * pushes;
    act.shake += 1.7 * pushes * (t * 41.0).sin();
    act.feet[0] += 5.0 * pushes * (t * 13.0).sin().max(0.0);
    // Whoops.
    act.hop(&[(SLIPS, SLIPS + 0.26, 6.0)]);
    let sits = hold(t, SLIPS + 0.16, 4.4, 0.18);
    act.crouch += 11.0 * sits;
    act.spread += 8.0 * sits;
    act.sq -= 0.14 * bump(t, SLIPS + 0.24, SLIPS + 0.55);
    let fright = hold(t, SLIPS, SLIPS + 0.45, 0.1);
    act.up[0] += 22.0 * fright;
    act.up[1] += 22.0 * fright;
    act.open += 0.3 * fright;
    // Phew: the back of the hand over its forehead.
    let wipes = hold(t, 3.35, 4.3, 0.2);
    let way = go(t, 3.55, 4.1);
    act.over[1] += wipes * mix(6.0, 34.0, way);
    act.up[1] += 11.0 * wipes;
    act.lean -= 0.06 * wipes;
    act.mood = [match t {
        _ if (PUSH.0..PUSH.1).contains(&t) => Squeeze,
        _ if (3.4..4.25).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    act.pose()
}

fn nudged(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    // Sweat.
    for i in 0..7 {
        let from = 1.0 + 0.24 * f64::from(i);
        if let Some(u) = life(t, from, 0.5) {
            if from < SLIPS {
                let side = if i % 2 == 0 { -1.0 } else { 0.4 };
                let x = head.x + side * (32.0 + 14.0 * u);
                stage.brush.drop(x, head.y + 4.0 - 16.0 * u + 30.0 * u * u);
            }
        }
    }
    // The strain at the place where it pushes.
    if (PUSH.0 + 0.1..PUSH.1).contains(&t) && (t * 9.0).fract() < 0.6 {
        let x = 176.0;
        for (dx, dy) in [(12.0, -6.0), (14.0, 2.0), (10.0, -14.0)] {
            let from = Vec2::new(x + 0.4 * dx, FLOOR - 14.0 + 0.4 * dy);
            let to = Vec2::new(x + dx, FLOOR - 14.0 + dy);
            stage.brush.line(from, to, 2, GOLD);
        }
    }
    if let Some(u) = life(t, SLIPS + 0.2, 0.5) {
        stage.brush.kick(head.x, FLOOR, u, 40.0, 8);
    }
    for (i, from) in [3.0, 3.2].into_iter().enumerate() {
        if let Some(u) = life(t, from, 0.6) {
            let x = head.x + if i == 0 { -36.0 } else { 34.0 };
            stage.brush.drop(x, head.y + 8.0 + 24.0 * u * u);
        }
    }
    if let Some(u) = life(t, 4.05, 0.4) {
        let palm = stage.palm(1);
        stage.brush.drop(palm.x + 6.0 + 12.0 * u, palm.y - 8.0 * u);
    }
}

// --------------------------------------------------------------- measures it

pub(super) static MEASURE: Scene = Scene {
    pose: measures,
    front: tape,
    ..Scene::BARE
};
const MEASURE_END: f64 = 6.0;
const SNAP: f64 = 4.55;
/// The two ends of the icon.
const LEFT: f64 = 108.0;
const RIGHT: f64 = 170.0;

/// How far the tape is out, 0 to 1.
fn out(t: f64) -> f64 {
    go(t, 0.9, 1.6) * (1.0 - In.at(part(t, SNAP, SNAP + 0.14)))
}

fn measures(t: f64) -> Pose {
    let mut act = at(t, MEASURE_END);
    let bends = hold(t, 0.35, 2.55, 0.3);
    act.crouch += 8.0 * bends;
    // The case in one hand, the end of the tape in the other.
    let case = hold(t, 0.35, 2.6, 0.25);
    act.touch(0, Vec2::new(LEFT, 207.0), case);
    let pulls = hold(t, 0.65, 2.55, 0.25);
    let end = mix(LEFT + 52.0, RIGHT + 4.0, out(t));
    act.touch(1, Vec2::new(end, 207.0), pulls);
    // Close up.
    let looks = hold(t, 1.65, 2.55, 0.2);
    act.crouch += 3.0 * looks;
    act.lean += 0.1 * looks * (t * 4.5).sin();
    act.look.x += 7.0 * looks * (t * 4.5).sin();
    act.look.y += 5.0 * hold(t, 1.0, 2.55, 0.15);
    act.open -= 0.3 * looks;
    // Hm.
    let scratches = hold(t, 2.55, 3.15, 0.18);
    act.up[1] += scratches * (24.0 + 4.0 * (t * 24.0).sin());
    act.lean -= 0.08 * scratches;
    act.look.y -= 4.0 * scratches;
    // Onto the pad with it.
    let notes = hold(t, 3.1, 4.5, 0.18);
    act.up[0] += 10.0 * notes;
    act.over[1] += notes * (9.0 + 3.0 * (t * 22.0).sin());
    act.up[1] += notes * (3.0 + 2.0 * (t * 31.0).sin());
    act.look.x -= 5.0 * notes;
    act.look.y += 3.0 * notes;
    // Yes. Yes.
    let nods = hold(t, 4.05, SNAP, 0.08);
    act.sq -= 0.08 * nods * (PI * (t - 4.05) / 0.22).sin().abs();
    act.hop(&[(SNAP + 0.1, SNAP + 0.4, 14.0)]);
    let fright = hold(t, SNAP + 0.08, 5.5, 0.1);
    act.up[0] += 17.0 * fright;
    act.up[1] += 17.0 * fright;
    act.open += 0.35 * fright;
    act.lean -= 0.12 * fright;
    act.mood = [match t {
        _ if (2.6..3.1).contains(&t) => Flat,
        _ if (4.05..SNAP).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

fn tape(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.45, 5.3);
    if size > 0.15 {
        let y = FLOOR - 6.0;
        let end = mix(LEFT + 8.0, RIGHT, out(t));
        let b = &mut *stage.brush;
        if end > LEFT + 8.0 {
            let long = (end - LEFT) as i32 / 2 * 2;
            b.bar(LEFT, y - 2.0, long, 8, 0x7A5B00);
            b.bar(LEFT, y, long, 4, YELLOW);
            let mut x = LEFT + 14.0;
            while x < end - 4.0 {
                b.bar(x, y, 2, 2, DARK);
                x += 6.0;
            }
            // The hook at its end.
            b.bar(end - 2.0, y - 4.0, 4, 10, DARK);
        }
        let s = (9.0 * size) as i32 / 2 * 2;
        let x = LEFT - 2.0;
        let mid = FLOOR - 10.0;
        b.bar(x - f64::from(s), mid - f64::from(s), 2 * s, 2 * s, 0x7A5B00);
        b.bar(
            x - f64::from(s) + 2.0,
            mid - f64::from(s) + 2.0,
            2 * s - 4,
            2 * s - 4,
            YELLOW,
        );
        b.disc(x, mid, 4.0 * size, DARK);
        if (0.65..2.55).contains(&t) {
            stage.arm(0);
        }
    }
    // Where it reads.
    if (1.75..2.5).contains(&t) && (t * 5.0).fract() < 0.65 {
        for x in [LEFT + 8.0, RIGHT] {
            stage.brush.bar(x - 1.0, FLOOR - 18.0, 2, 6, ALARM);
        }
    }
    question(stage, 2.6, 3.1);
    let size = pop(t, 3.05, 5.6);
    if size > 0.15 {
        let palm = stage.palm(0);
        let at = Vec2::new(palm.x - 2.0, palm.y - 10.0);
        const PAD: [&str; 12] = [
            "DDDDDDDDDDD",
            "DRRRRRRRRRD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DPPPPPPPPPD",
            "DDDDDDDDDDD",
        ];
        let colors = [(b'D', INK), (b'P', PAPER), (b'R', ALARM)];
        let art = Art::new(&PAD, &colors).size(size, size);
        stage.brush.art(at.x, at.y, &art);
        // "48", a stroke at a time.
        const NUMBER: [&str; 5] = ["X.X.XXX", "X.X.X.X", "XXX.XXX", "..X.X.X", "..X.XXX"];
        let written = (go(t, 3.3, 4.1) * 7.0).ceil() as usize;
        if size > 0.95 {
            for (j, row) in NUMBER.iter().enumerate() {
                for (i, key) in row.bytes().enumerate().take(written) {
                    if key == b'X' {
                        // Reads the same whichever way the pet faces.
                        let i = if stage.brush.flip { 6 - i } else { i };
                        let x = at.x - 7.0 + 2.0 * i as f64;
                        stage.brush.bar(x, at.y - 4.0 + 2.0 * j as f64, 2, 2, DARK);
                    }
                }
            }
        }
        stage.arm(0);
        if (3.2..4.3).contains(&t) {
            // The pencil.
            let palm = stage.palm(1);
            let tip = Vec2::new(palm.x - 10.0, palm.y - 2.0);
            let top = Vec2::new(palm.x + 4.0, palm.y - 20.0);
            stage.brush.line(tip, top, 4, YELLOW);
            stage.brush.bar(tip.x - 2.0, tip.y - 2.0, 4, 4, DARK);
            stage.arm(1);
        }
    }
    let head = stage.head();
    let bang = pop(t, SNAP + 0.1, 5.3);
    stage.brush.bang(head.x, head.y - 8.0, bang, ALARM);
    if let Some(u) = life(t, SNAP + 0.1, 0.4) {
        let puff = Puff {
            r: 9.0,
            rise: 6.0,
            ..Puff::SMOKE
        };
        stage.brush.puff(LEFT, FLOOR - 14.0, u, &puff);
    }
}
