//! Snowballs. Both paint every ball, each as far as its window goes; hand and
//! face are the same points seen from either side.
//!
//! Three ways: one each and then two that meet in the air; one that ducks, is
//! very pleased with itself and gets the second one; and a ball so large that
//! it comes down on whoever rolled it.
use super::super::cast::{chance, palm};
use super::super::paint::{life, ALARM};
use super::*;
use crate::rig::draw::px;
use std::f64::consts::PI;

use Ease::In;
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

const VOLLEY: usize = 0;
const DUCK: usize = 1;
pub(super) const LARGE_ONE: usize = 2;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Snowballs,
    pose,
    front,
    ..Duet::BARE
};

pub(super) const SNOW: u32 = 0xEEF5FF;
const SHADE: u32 = 0xB9CFEA;
const LIGHT: u32 = 0xFFFFFF;

/// Radius of a ball for the hand, in pixels of the one who throws it.
const BALL: f64 = 7.0;
/// Height of the eyes over the floor.
const FACE: f64 = 44.0;
/// From the hand to the friend.
const FLIGHT: f64 = 0.4;
/// Scooped up so long before it is thrown.
const SCOOP: f64 = 1.0;

/// Where a ball goes.
#[derive(Clone, Copy, PartialEq)]
enum Aim {
    Face,
    /// Over the head of the friend and onto the floor behind.
    Past,
    /// Against the other ball, half the way.
    Middle,
}

struct Throw {
    /// The one who began throws it.
    lead: bool,
    at: f64,
    aim: Aim,
}

const fn throw(lead: bool, at: f64, aim: Aim) -> Throw {
    Throw { lead, at, aim }
}

const VOLLEYS: [Throw; 4] = [
    throw(true, 1.2, Aim::Face),
    throw(false, 2.75, Aim::Face),
    throw(true, 4.2, Aim::Middle),
    throw(false, 4.2, Aim::Middle),
];
const DUCKED: [Throw; 2] = [throw(true, 1.2, Aim::Past), throw(true, 3.0, Aim::Face)];

/// The large ball: rolled, lifted, too heavy, on the head, and off again.
const ROLLS: (f64, f64) = (0.3, 1.8);
const LIFTS: (f64, f64) = (2.0, 2.45);
const SLIPS: f64 = 3.15;
const BURIED: f64 = 3.32;
const FREE: f64 = 4.6;
const LARGE: f64 = 18.0;
/// The friend has to stand so far away for it, in sprites of both together.
pub(super) const ROOM: f64 = 60.0;

fn throws(way: usize) -> &'static [Throw] {
    match way {
        VOLLEY => &VOLLEYS,
        DUCK => &DUCKED,
        _ => &[],
    }
}

impl Throw {
    fn lands(&self) -> f64 {
        self.at
            + match self.aim {
                Aim::Face => FLIGHT,
                Aim::Past => 1.5 * FLIGHT,
                Aim::Middle => 0.6 * FLIGHT,
            }
    }
}

fn pose(cue: &Cue) -> Pose {
    let t = cue.t;
    let tracks = Tracks {
        end: crate::social::duration(SocialKind::Snowballs),
        ..Tracks::REST
    };
    let mut act = Act::at(t, &tracks);
    act.look.x += 7.0 * hold(t, if cue.lead { 0.02 } else { 0.12 }, 5.8, 0.12);
    for ball in throws(cue.way) {
        if ball.lead == cue.lead {
            scoop(&mut act, t - ball.at);
        } else if ball.aim == Aim::Face {
            hit(&mut act, t - ball.lands());
        }
    }
    match (cue.way, cue.lead) {
        (VOLLEY, lead) => {
            // Each is glad about a hit of its own.
            let own = if lead { 1.75 } else { 3.3 };
            glee(&mut act, t, own);
            laugh(&mut act, t, 4.65, 5.6, !lead);
            if (4.62..5.65).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        (DUCK, true) => {
            let puzzled = hold(t, 1.9, 2.3, 0.1);
            act.sq += 0.05 * puzzled;
            if puzzled > 0.5 {
                act.mood = [Flat; 2];
            }
            glee(&mut act, t, 3.55);
            laugh(&mut act, t, 4.5, 5.5, false);
            if (4.5..5.6).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        (DUCK, false) => {
            let down = hold(t, 1.16, 1.9, 0.16);
            act.crouch += 9.0 * down;
            act.sq -= 0.24 * down;
            act.look.y += 2.0 * down;
            if down > 0.4 {
                act.mood = [Squeeze; 2];
            }
            // La la la. Missed me.
            let proud = hold(t, 2.05, 3.36, 0.14);
            let sway = (t * 11.0).sin();
            act.sq += 0.05 * proud;
            act.lean += 0.07 * proud * sway;
            for (side, way) in [(0, 1.0), (1, -1.0)] {
                act.up[side] += proud * (16.0 + 4.0 * way * sway);
            }
            if proud > 0.5 {
                act.mood = [Happy; 2];
            }
            laugh(&mut act, t, 4.7, 5.5, true);
            if (4.7..5.6).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        (_, true) => roller(&mut act, t),
        (_, false) => looks_on(&mut act, t),
    }
    act.pose()
}

/// Down for the snow, pressed into shape, back with the arm and away with it.
/// `t` counts from the throw.
fn scoop(act: &mut Act, t: f64) {
    let down = hold(t, -SCOOP, -0.42, 0.18);
    let pat = (t * 26.0).sin();
    act.lean += 0.22 * down;
    act.crouch += 5.0 * down;
    act.sq -= 0.07 * down + 0.02 * down * pat;
    act.look.y += 4.0 * down;
    act.up[1] -= (5.0 + 2.0 * pat) * down;
    act.up[0] -= 4.0 * down;
    #[rustfmt::skip]
    let swing = [
        (-0.42, 0.0, Both), (-0.12, 1.0, Both), (-0.03, 1.0, Both), (0.0, 0.55, In),
        (0.1, -0.35, Out), (0.4, 0.0, Both),
    ];
    let k = sample(t, &swing);
    act.lean -= 0.18 * k;
    act.up[1] += 24.0 * k.max(0.0) - 8.0 * k.min(0.0).abs();
    act.sq += 0.05 * k;
    if (-0.4..0.06).contains(&t) {
        act.mood = [Angry; 2];
    }
}

/// Right in the face. It is shaken off again. `t` counts from the hit.
pub(super) fn hit(act: &mut Act, t: f64) {
    let push = sample(t, &[(0.0, 0.0, Out), (0.07, 1.0, Out), (0.5, 0.0, Both)]);
    act.lean -= 0.22 * push;
    act.sq -= 0.13 * push;
    act.up[0] += 13.0 * push;
    act.up[1] += 13.0 * push;
    let shaken = hold(t, 0.55, 0.98, 0.1);
    act.shake += 2.6 * shaken * (t * 38.0).sin();
    act.sq += 0.04 * shaken;
    if (0.0..0.98).contains(&t) {
        act.mood = [Squeeze; 2];
    }
}

/// Two small hops with the arms up.
pub(super) fn glee(act: &mut Act, t: f64, from: f64) {
    let up = hold(t, from, from + 0.56, 0.12);
    act.up[0] += 19.0 * up;
    act.up[1] += 19.0 * up;
    hop(act, t, from + 0.06, from + 0.26, 6.0);
    hop(act, t, from + 0.32, from + 0.52, 6.0);
    if up > 0.4 {
        act.mood = [Happy; 2];
    }
}

/// Both hands on the ball, up with it, and then it is too heavy.
fn roller(act: &mut Act, t: f64) {
    let way = 12.0;
    act.x += way * (rise(t, ROLLS.0, ROLLS.1) - rise(t, 5.1, 5.6));
    act.stride(ROLLS, (0.0, way));
    act.stride((5.1, 5.6), (way, 0.0));
    let push = hold(t, 0.15, LIFTS.0 - 0.02, 0.15);
    act.lean += 0.14 * push;
    act.crouch += 3.0 * push;
    act.up[1] -= 2.0 * push;
    act.look.y += 3.0 * push;
    let under = hold(t, LIFTS.0 - 0.1, LIFTS.1 - 0.1, 0.16);
    act.crouch += 7.0 * under;
    act.sq -= 0.12 * under;
    let lifted = rise(t, LIFTS.0 + 0.1, LIFTS.1) * (1.0 - rise(t, SLIPS, BURIED));
    let sway = (t * 9.0).sin() * hold(t, LIFTS.1, SLIPS, 0.15);
    act.up[0] += 26.0 * lifted;
    act.up[1] += 26.0 * lifted;
    act.lean += 0.10 * sway * lifted;
    act.sq -= 0.05 * lifted;
    act.look.y -= 3.0 * lifted;
    if t > LIFTS.0 && t < SLIPS {
        act.mood = [Squeeze; 2];
    }
    // Under all of it only the eyes are left.
    let below = rise(t, BURIED - 0.04, BURIED + 0.06) * (1.0 - rise(t, FREE, FREE + 0.12));
    act.crouch += 6.0 * below;
    act.sq -= 0.2 * below;
    if (BURIED..FREE).contains(&t) {
        act.mood = [Flat; 2];
        act.look.y -= 2.0 * below;
    }
    let out = hold(t, FREE, FREE + 0.5, 0.12);
    act.up[0] += 20.0 * out;
    act.up[1] += 20.0 * out;
    hop(act, t, FREE + 0.02, FREE + 0.3, 9.0);
    if (FREE..5.6).contains(&t) {
        act.mood = [Happy; 2];
    }
}

/// Sees the ball grow, and then sees where it goes.
fn looks_on(act: &mut Act, t: f64) {
    let grown = rise(t, 0.9, 1.7) * (1.0 - rise(t, BURIED, BURIED + 0.1));
    let afraid = rise(t, LIFTS.0 + 0.1, LIFTS.1) * (1.0 - rise(t, BURIED, BURIED + 0.12));
    act.open += 0.3 * grown;
    act.lean -= 0.13 * afraid;
    act.sq -= 0.09 * afraid;
    act.look.y -= 4.0 * afraid;
    act.up[0] += 14.0 * afraid;
    act.up[1] += 14.0 * afraid;
    act.shake += 0.9 * afraid * (t * 41.0).sin();
    laugh(act, t, BURIED + 0.3, 5.5, true);
    hop(act, t, BURIED + 0.5, BURIED + 0.74, 6.0);
    if (BURIED + 0.26..5.6).contains(&t) {
        act.mood = [Happy; 2];
    } else if t < 0.3 {
        act.mood = [Dot; 2];
    }
}

// ---- the snow

/// Nothing is painted further out than this; a ball with its middle up to
/// there, the rim of the window takes the rest softly.
const EDGE: f64 = 116.0;

/// A ball at a place from the feet: ahead and up.
fn ball(stage: &mut Stage<'_, '_>, at: Vec2, r: f64) {
    if r < 2.0 || at.x.abs() > EDGE {
        return;
    }
    let up = at.y.max(r);
    let (x, y) = (CX + at.x, GROUND - up);
    if r <= 6.0 {
        stage.brush.disc(x, y, r, SNOW);
    } else {
        stage.brush.disc(x, y, r, SHADE);
        stage.brush.disc(x, y - 2.0, r - 2.0, SNOW);
        let light = (r / 6.0).round() as i32 * 2;
        stage
            .brush
            .bar(x - f64::from(light / 2), y - r * 0.6, light, 2, LIGHT);
    }
}

/// A ball falls apart. `way` is where most of it goes: ahead or back.
fn bits(stage: &mut Stage<'_, '_>, at: Vec2, u: f64, way: f64, n: usize) {
    for i in 0..n {
        let aside = 34.0 * (chance(i, 1) - 0.35) * way;
        let up = 26.0 * chance(i, 2) + 4.0;
        let x = at.x + aside * u;
        let y = at.y + up * u - 70.0 * u * u * (0.7 + 0.6 * chance(i, 3));
        let size = if i % 3 == 0 && u < 0.7 { 4 } else { 2 };
        if y > f64::from(size) && x.abs() < EDGE - 4.0 {
            let color = [SNOW, SHADE, LIGHT][i % 3];
            stage.brush.bar(CX + x, GROUND - y, size, size, color);
        }
    }
}

/// The hand of one of the two, in its own pixels: ahead and up.
fn grip(cue: &Cue, lead: bool, t: f64) -> Vec2 {
    let pose = pose(&Cue { lead, t, ..*cue });
    let palm = palm(&Body::of(&pose), &pose, 1);
    Vec2::new(palm.x - CX + 2.0, GROUND - palm.y + 5.0)
}

fn fly(stage: &mut Stage<'_, '_>, cue: &Cue, throw: &Throw) {
    let t = cue.t;
    let own = throw.lead == cue.lead;
    let from = throw.at - SCOOP;
    if (from + 0.3..throw.at).contains(&t) {
        if own {
            let grown = rise(t, from + 0.3, from + 0.55);
            let at = grip(cue, cue.lead, t);
            ball(stage, at, BALL * grown);
            stage.arm(1);
        }
        return;
    }
    // Everything of the friend's in the pixels of the one who paints.
    let size = if own { 1.0 } else { cue.peer };
    let there = |at: Vec2| Vec2::new(cue.gap - at.x * cue.peer, at.y * cue.peer + cue.rise);
    let start = grip(cue, throw.lead, throw.at - 1e-6);
    let start = if own { start } else { there(start) };
    let end = match throw.aim {
        Aim::Middle => meeting(cue, 62.0),
        aim => {
            let at = if aim == Aim::Face {
                Vec2::new(16.0, FACE)
            } else {
                Vec2::new(-92.0, 6.0)
            };
            if own {
                there(at)
            } else {
                at
            }
        }
    };
    let lands = throw.lands();
    if (throw.at..lands).contains(&t) {
        let u = (t - throw.at) / (lands - throw.at);
        let high = match throw.aim {
            Aim::Face => 14.0,
            Aim::Middle => 8.0,
            Aim::Past => 40.0,
        } * (1.0 + cue.peer)
            / 2.0;
        let at = Vec2::new(
            start.x + (end.x - start.x) * u,
            start.y + (end.y - start.y) * u + high * 4.0 * u * (1.0 - u),
        );
        // Of a small friend it is still a ball, not a dot.
        ball(stage, at, (BALL * size).max(5.0));
    } else if let Some(u) = life(t, lands, 0.5) {
        match throw.aim {
            // Whoever is hit has all of it.
            Aim::Face if !own => bits(stage, end, u, 1.0, 14),
            Aim::Past if !own => bits(stage, end, u, -1.0, 9),
            Aim::Middle if own => bits(stage, end, u, -1.0, 14),
            _ => {}
        }
    }
}

/// What sticks to the face until it is shaken off.
fn plaster(stage: &mut Stage<'_, '_>, t: f64) {
    if !(0.0..0.62).contains(&t) {
        return;
    }
    let slid = 7.0 * In.at((t / 0.62).clamp(0.0, 1.0));
    let eye = stage.eye(1);
    for (dx, dy, w, h) in [
        (-10.0, -4.0, 20, 6),
        (-14.0, 0.0, 26, 8),
        (-8.0, 8.0, 16, 4),
    ] {
        let (x, y) = (eye.x + dx, eye.y + dy + slid);
        stage.brush.bar(x, y, w, h, SNOW);
        stage
            .brush
            .bar(x + 2.0, y + f64::from(h) - 2.0, w - 4, 2, SHADE);
    }
}

/// The large ball while there is one: its middle and its radius.
fn large(stage: &Stage<'_, '_>, t: f64) -> Option<(Vec2, f64)> {
    if !(ROLLS.0..BURIED).contains(&t) {
        return None;
    }
    let r = 5.0 + (LARGE - 5.0) * rise(t, ROLLS.0, ROLLS.1);
    let ahead = f64::from(stage.body.right()) - CX + 5.0 + r;
    let head = stage.head();
    let top = GROUND - head.y + r + 3.0;
    let k = rise(t, LIFTS.0 + 0.1, LIFTS.1);
    let arc = 6.0 * (PI * k).sin();
    let fall = 1.0 - 0.45 * In.at(((t - SLIPS) / (BURIED - SLIPS)).clamp(0.0, 1.0));
    let over = head.x - CX;
    Some((
        Vec2::new(ahead + (over - ahead) * k, (r + (top - r) * k) * fall + arc),
        r,
    ))
}

fn heap(stage: &mut Stage<'_, '_>, t: f64) {
    if !(BURIED..FREE + 0.02).contains(&t) {
        return;
    }
    let size = sample(t, &[(BURIED, 0.7, Out), (BURIED + 0.1, 1.0, Over)]);
    let middle = stage.head().x;
    let rows = (27.0 * size) as i32;
    for j in 0..rows {
        let v = f64::from(j) / f64::from(rows);
        let half = px(23.0 * (1.0 - v * v).sqrt()).max(2) * 2;
        let y = GROUND - 2.0 - f64::from(2 * j);
        let left = middle - f64::from(half);
        stage.brush.bar(left, y, 2 * half, 2, SNOW);
        stage.brush.bar(left, y, 4, 2, SHADE);
        if j % 7 == 3 {
            let x = middle + 26.0 * (chance(j as usize, 4) - 0.5);
            stage.brush.bar(2.0 * (x / 2.0).floor(), y, 8, 2, SHADE);
        }
    }
    // Two holes to look out of.
    for side in [0, 1] {
        let eye = stage.eye(side);
        let body = stage.palette.body;
        stage.brush.bar(eye.x - 4.0, eye.y - 4.0, 18, 18, body);
    }
    stage.face();
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    for throw in throws(cue.way) {
        if throw.lead != cue.lead && throw.aim == Aim::Face {
            plaster(stage, t - throw.lands());
        }
        fly(stage, cue, throw);
    }
    if cue.way <= DUCK {
        return;
    }
    if cue.lead {
        if let Some((at, r)) = large(stage, t) {
            ball(stage, at, r);
            stage.arm(1);
            if t > LIFTS.0 {
                stage.arm(0);
            }
        }
        heap(stage, t);
        for (from, high) in [(BURIED, 40.0), (FREE, 34.0)] {
            if let Some(u) = life(t, from, 0.5) {
                bits(stage, Vec2::new(12.0, high), u, 1.0, 10);
                bits(stage, Vec2::new(12.0, high), u, -1.0, 10);
            }
        }
    } else {
        let size = hold(t, LIFTS.1 - 0.1, SLIPS, 0.1);
        let head = stage.head();
        stage.brush.bang(head.x, head.y - 14.0, size, ALARM);
    }
}
