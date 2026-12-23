//! Leapfrog. The jumper is thrown over by the engine, as low as it goes; the
//! friend below makes a broad back, and for a moment one is on the other.
//!
//! Three ways to fly: legs astride, seated on the back; rolled up, over it like
//! a ball; and flat on the belly, which is also how that one lands.
use super::*;
use crate::rig::keys::{bump, part};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const STRADDLE: usize = 0;
const ROLL: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Leapfrog,
    pose,
    turn: |cue| match landed(cue) {
        Some(at) if cue.jump.mine => flop(cue.t - at, cue.way),
        _ => Turn::NONE,
    },
    front: |stage, cue| {
        if let Some(at) = cue.jump.landed.filter(|_| cue.jump.mine) {
            dust(stage, cue.t - at, cue.way);
        }
        if !cue.jump.mine {
            // The touch.
            let u = (cue.t - over(cue)) / 0.3;
            let head = stage.head();
            five::spark(stage, head.x, head.y - 6.0, u, 5, 24.0);
        }
    },
    ..Duet::BARE
};

use Mood::{Dot, Happy, Squeeze};

/// The latest jump of the game, on its clock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Jump {
    /// This pet jumps.
    pub mine: bool,
    /// Its start on the ground, how long it is in the air, and when it is right
    /// above the friend.
    pub at: f64,
    pub flight: f64,
    pub over: f64,
    pub landed: Option<f64>,
}

impl Jump {
    pub const EMPTY: Self = Self {
        mine: false,
        at: 0.0,
        flight: 1.0,
        over: 0.5,
        landed: None,
    };
}

/// The crouch before the engine throws it.
const LOAD: f64 = 0.16;
/// How far a jumper can let itself down in its window.
const DOWN: f64 = 21.0;
/// Height of the back that waits, and how far it comes up at most.
const BACK: (f64, f64) = (46.0, 62.0);
/// Length of a landing.
pub(super) const LANDING: f64 = 0.42;

/// How much of the flight is over.
fn flown(cue: &Cue) -> f64 {
    ((cue.t - cue.jump.at - LOAD) / cue.jump.flight.max(0.1)).clamp(0.0, 1.0)
}

/// When it came down. The coordinator hears of it one step later.
fn landed(cue: &Cue) -> Option<f64> {
    let down = cue.jump.mine && flown(cue) > 0.5;
    cue.jump.landed.or(down.then_some(cue.t))
}

/// The moment one is above the other, on the clock of the game.
fn over(cue: &Cue) -> f64 {
    cue.jump.at + LOAD + cue.jump.over
}

/// 0 to 1 and back while the jumper passes over the back.
fn meets(cue: &Cue) -> f64 {
    let t = cue.t - over(cue);
    hold(t, -0.13, 0.13, 0.09)
}

/// Height of the back, in pixels of the friend; `height` is that of the soles
/// over it, `size` that of the jumper, as a multiple.
fn back(cue: &Cue, height: f64, size: f64) -> f64 {
    let wanted = (height - DOWN * size).clamp(BACK.0, BACK.1);
    let gives = 5.0
        * sample(
            cue.t - over(cue),
            &[
                (0.02, 0.0, Both),
                (0.09, 1.0, Out),
                (0.2, -0.4, Both),
                (0.32, 0.0, Both),
            ],
        );
    BACK.0 + (wanted - BACK.0) * meets(cue) - gives
}

/// How far the jumper lets itself down to touch the back.
fn reach_down(cue: &Cue) -> f64 {
    let height = -cue.rise;
    let back = back(cue, height / cue.peer, 1.0 / cue.peer) * cue.peer;
    (height - back).clamp(0.0, DOWN) * meets(cue)
}

fn blank(t: f64) -> Act {
    let tracks = Tracks {
        end: 1e6,
        ..Tracks::REST
    };
    let mut act = Act::at(t.max(1e-6), &tracks);
    act.breath = 0.0;
    act
}

fn pose(cue: &Cue) -> Pose {
    if cue.jump.mine {
        return match landed(cue) {
            Some(at) => landing(cue.t - at, cue.way),
            None => blank(cue.t).pose(),
        };
    }
    let t = cue.t - cue.jump.at;
    let mut act = blank(cue.t);
    let up = cue
        .jump
        .landed
        .map_or(0.0, |at| rise(cue.t, at + 0.06, at + 0.3));
    let down = rise(t, 0.0, 0.15) * (1.0 - up);
    let u = flown(cue);
    let near = meets(cue) * down;
    // A broad back, that comes up to meet whoever is above it.
    let high = 55.0 + (back(cue, cue.rise.max(0.0), cue.peer) - 55.0) * down;
    act.crouch += 5.0 * down;
    act.sq = 1.0 + (high - 50.0 - 5.0 * (1.0 - down)) / 40.0;
    // What the legs take of a compression comes back.
    act.crouch += ((act.sq - 1.0).min(0.0) * 21.0).max(-10.0);
    act.spread += 7.0 * down;
    for side in [0, 1] {
        act.up[side] -= 6.0 * down;
    }
    // Eyes: from the front, over the head, to the other side.
    let way = 1.0 - 2.0 * rise(cue.t, over(cue) - 0.12, over(cue) + 0.12);
    act.look.x += 7.0 * way * down;
    act.look.y -= 4.0 * (PI * u).sin() * down;
    act.open += 0.25 * down;
    if near > 0.5 || (0.0..0.2).contains(&(cue.t - over(cue))) {
        act.mood = [Squeeze; 2];
    } else if up > 0.0 || cue.t > over(cue) && cue.way != ROLL {
        act.mood = [Happy; 2];
    }
    if cue.way > ROLL {
        act.shake += 0.7 * down * (1.0 - near) * (t * 58.0).sin();
    }
    let mut pose = act.pose();
    // Proud of it afterwards.
    pose.cheeks = hold(cue.t - over(cue), 0.2, 0.7, 0.1);
    pose
}

/// Down, up, done it; or flat on the belly, a look, and up again.
pub(super) fn landing(t: f64, way: usize) -> Pose {
    let mut act = blank(1.0);
    act.sq = 1.0;
    let press = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.07, 1.0, Out),
            (0.18, -0.35, Both),
            (0.28, 0.0, Both),
        ],
    );
    if way > ROLL {
        let lies = 1.0 - rise(t, 0.24, 0.38);
        for side in [0, 1] {
            act.up[side] += HIGH * lies - 4.0 * press.max(0.0);
        }
        act.sq -= 0.16 * press;
        act.mood = [if t < 0.14 { Squeeze } else { Dot }; 2];
        act.look.x += 5.0 * hold(t, 0.12, 0.4, 0.06);
        act.open += 0.3 * hold(t, 0.12, 0.42, 0.06);
        return act.pose();
    }
    act.sq -= 0.24 * press;
    act.crouch += 4.0 * press.max(0.0);
    act.spread += 5.0 * press.max(0.0);
    let joy = hold(t, 0.12, LANDING, 0.1);
    for side in [0, 1] {
        act.up[side] += (HIGH - 2.0) * joy - 6.0 * press;
    }
    act.mood = [if t < 0.11 { Squeeze } else { Happy }; 2];
    act.pose()
}

/// Lying on the belly, and the hop back onto the feet.
pub(super) fn flop(t: f64, way: usize) -> Turn {
    if way <= ROLL {
        return Turn::NONE;
    }
    let over = sample(
        t,
        &[
            (0.0, 0.9, Both),
            (0.06, 1.0, Out),
            (0.23, 1.0, Both),
            (0.38, 0.0, Both),
        ],
    );
    greet::tipped(over * FRAC_PI_2, 9.0 * bump(t, 0.22, 0.4))
}

pub(super) fn dust(stage: &mut Stage<'_, '_>, t: f64, way: usize) {
    stage.brush.kick(CX, GROUND, t / 0.35, 32.0, 8);
    if way > ROLL {
        circling(stage, t, hold(t, 0.1, 0.62, 0.1));
    }
}

/// Over the flight of the rig.
pub(super) fn overlay(cue: &Cue, pose: &mut Pose) {
    let u = flown(cue);
    if !cue.jump.mine || u <= 0.0 {
        return;
    }
    let k = hold(u, 0.08, 0.94, 0.2);
    let near = meets(cue);
    let lower = reach_down(cue);
    match cue.way {
        STRADDLE => {
            // Seated with the legs to both sides, hands on the back.
            for (foot, (x, y)) in
                pose.feet
                    .iter_mut()
                    .zip([(-18.0, 7.0), (-13.0, 3.0), (13.0, 3.0), (18.0, 7.0)])
            {
                foot.x += (x - foot.x) * k;
                foot.y += (y - foot.y) * k;
            }
            pose.y += (-LEG_ROOM - pose.y) * near;
            for hand in &mut pose.hands {
                hand.x += (1.0 - hand.x) * k;
                hand.y += (-9.0 - hand.y) * k;
            }
            pose.sq += (1.02 - pose.sq) * k;
            pose.lean *= 1.0 - 0.7 * k;
            pose.look.y += 3.0 * k;
            pose.eyes_both(|eye| eye.happy = f64::from(k > 0.5));
        }
        ROLL => {
            for (foot, (x, y)) in
                pose.feet
                    .iter_mut()
                    .zip([(7.0, 9.0), (2.0, 7.0), (-2.0, 8.0), (-7.0, 6.0)])
            {
                foot.x += (x - foot.x) * k;
                foot.y += (y - foot.y) * k;
            }
            for hand in &mut pose.hands {
                hand.x += (-2.0 - hand.x) * k;
                hand.y += (-6.0 - hand.y) * k;
            }
            pose.sq += (0.86 - pose.sq) * k;
            pose.lean *= 1.0 - k;
            pose.eyes_both(|eye| eye.squeeze = f64::from(k > 0.5));
            return;
        }
        _ => {
            // Both hands ahead, legs behind: the picture is turned later.
            for (i, foot) in pose.feet.iter_mut().enumerate() {
                let w = (cue.t * 27.0 + [0.0, 2.0, PI, PI + 2.0][i]).sin();
                foot.x += (3.0 * w - foot.x) * k;
                foot.y += (-3.0 + 2.0 * w - foot.y) * k;
            }
            for hand in &mut pose.hands {
                hand.x += (1.0 - hand.x) * k;
                hand.y += (HIGH - hand.y) * k;
            }
            pose.sq += (1.08 - pose.sq) * k;
            pose.lean *= 1.0 - k;
            pose.look.y -= 3.0 * k;
            pose.eyes_both(|eye| eye.flat = f64::from(k > 0.5 && u < 0.55));
            pose.open += 0.3 * rise(u, 0.55, 0.65);
            return;
        }
    }
    pose.y -= lower;
    for foot in &mut pose.feet {
        foot.y -= lower;
    }
}

/// The hip of a seated pet is where its soles would be.
const LEG_ROOM: f64 = 13.0;

/// The turn in the flight: once around, or onto the belly. At the back the
/// lowest point of the picture is let down onto it.
pub(super) fn turn(cue: &Cue) -> Turn {
    if cue.way == STRADDLE || !cue.jump.mine {
        return Turn::NONE;
    }
    const STEP: f64 = PI / 24.0;
    let u = flown(cue);
    let angle = if cue.way == ROLL {
        TAU * Both.at(part(u, 0.1, 0.9))
    } else {
        0.9 * FRAC_PI_2 * Both.at(part(u, 0.04, 0.34))
    };
    let angle = (angle / STEP).round() * STEP;
    if angle == 0.0 || angle >= TAU - 0.5 * STEP {
        return Turn::NONE;
    }
    let near = meets(cue);
    Turn {
        angle,
        middle: Some(Vec2::new(0.0, -36.0)),
        ground: (near > 0.0).then(|| (reach_down(cue) / near.max(0.05), near)),
        ..Turn::NONE
    }
}
