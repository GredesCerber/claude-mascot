//! Leapfrog. The jumper is thrown over by the engine; the friend below makes
//! itself small and follows it with its eyes.
//!
//! Three ways to fly: legs apart; rolled up, once around; and on the belly.
use super::*;
use crate::rig::keys::part;
use std::f64::consts::{PI, TAU};

const STRADDLE: usize = 0;
const ROLL: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Leapfrog,
    pose,
    front,
    ..Duet::BARE
};

use Mood::{Dot, Happy, Squeeze};

/// The latest jump of the game, on its clock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Jump {
    /// This pet jumps.
    pub mine: bool,
    /// Its start on the ground, and how long it is in the air.
    pub at: f64,
    pub flight: f64,
    pub landed: Option<f64>,
}

impl Jump {
    pub const EMPTY: Self = Self {
        mine: false,
        at: 0.0,
        flight: 1.0,
        landed: None,
    };
}

/// The crouch before the engine throws it.
const LOAD: f64 = 0.16;

/// How much of the flight is over.
fn flown(cue: &Cue) -> f64 {
    ((cue.t - cue.jump.at - LOAD) / cue.jump.flight.max(0.1)).clamp(0.0, 1.0)
}

fn pose(cue: &Cue) -> Pose {
    let tracks = Tracks {
        end: 1e6,
        ..Tracks::REST
    };
    let mut act = Act::at(cue.t.max(1e-6), &tracks);
    act.breath = 0.0;
    let mut cheeks = 0.0;
    if cue.jump.mine {
        let Some(at) = cue.jump.landed else {
            return act.pose();
        };
        // Down, up, done it.
        let t = cue.t - at;
        let press = sample(
            t,
            &[
                (0.0, 0.0, Both),
                (0.07, 1.0, Out),
                (0.18, -0.35, Both),
                (0.28, 0.0, Both),
            ],
        );
        act.sq -= 0.24 * press;
        act.crouch += 4.0 * press.max(0.0);
        act.spread += 5.0 * press.max(0.0);
        let joy = hold(t, 0.12, 0.42, 0.1);
        for side in [0, 1] {
            act.up[side] += (HIGH - 2.0) * joy - 6.0 * press;
        }
        act.mood = [if t < 0.11 { Squeeze } else { Happy }; 2];
        if cue.way > ROLL {
            // Not quite as planned.
            act.lean += 0.17 * hold(t, 0.08, 0.42, 0.1) * (t * 21.0).sin();
        }
    } else {
        let t = cue.t - cue.jump.at;
        let over = LOAD + cue.jump.flight;
        let up = cue
            .jump
            .landed
            .map_or(0.0, |at| rise(cue.t, at + 0.06, at + 0.3));
        let down = rise(t, 0.0, 0.15) * (1.0 - up);
        let u = flown(cue);
        // Lowest when the friend is right above.
        let fear = hold(u, 0.12, 0.85, 0.2);
        act.crouch += (9.0 + 3.0 * fear) * down;
        act.sq -= (0.17 + 0.09 * fear) * down;
        act.spread += 6.0 * down;
        // Eyes: from the front, over the head, to the other side.
        let way = 1.0 - 2.0 * rise(u, 0.15, 0.85);
        act.look.x += 7.0 * way * down;
        act.look.y -= 4.0 * (PI * u).sin() * down;
        match cue.way {
            STRADDLE => {
                // Hands over the head.
                for side in [0, 1] {
                    act.up[side] += 13.0 * fear * down;
                    act.over[side] += 9.0 * fear * down;
                }
                act.mood = [if fear * down > 0.8 { Squeeze } else { Dot }; 2];
            }
            ROLL => {
                act.open += 0.35 * fear * down;
                act.up[0] -= 4.0 * down;
                act.up[1] -= 4.0 * down;
            }
            _ => {
                act.shake += 0.8 * fear * down * (t * 58.0).sin();
                act.open += 0.25 * down;
                act.up[0] += 6.0 * fear;
                act.up[1] += 6.0 * fear;
                act.mood = [if (0.4..0.7).contains(&u) {
                    Squeeze
                } else {
                    Dot
                }; 2];
            }
        }
        if up > 0.0 {
            act.mood = [Happy; 2];
        }
        // A moment of being proud of a broad back.
        cheeks = hold(t, over + 0.05, over + 0.4, 0.1);
    }
    let mut pose = act.pose();
    pose.cheeks = cheeks;
    pose
}

/// Over the flight of the rig.
pub(super) fn overlay(cue: &Cue, pose: &mut Pose) {
    let u = flown(cue);
    if !cue.jump.mine || u <= 0.0 {
        return;
    }
    let t = cue.t;
    let k = hold(u, 0.10, 0.92, 0.22);
    match cue.way {
        STRADDLE => {
            for (foot, (x, y)) in
                pose.feet
                    .iter_mut()
                    .zip([(-19.0, 9.0), (-12.0, 4.0), (12.0, 4.0), (19.0, 9.0)])
            {
                foot.x += (x - foot.x) * k;
                foot.y += (y - foot.y) * k;
            }
            // Both hands down between them, as if there were a back to push.
            for hand in &mut pose.hands {
                hand.x += (1.0 - hand.x) * k;
                hand.y += (-9.0 - hand.y) * k;
            }
            pose.sq += 0.05 * k;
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
        }
        _ => {
            // A hero, for as long as it goes up.
            let hero = hold(u, 0.08, 0.6, 0.15);
            let doubt = hold(u, 0.55, 0.97, 0.12);
            pose.lean += 0.22 * hero + 0.10 * doubt;
            pose.hands[1].x += 6.0 * hero;
            pose.hands[1].y += (15.0 - pose.hands[1].y) * hero;
            pose.hands[0].y += (-8.0 - pose.hands[0].y) * hero;
            for (i, foot) in pose.feet.iter_mut().enumerate() {
                foot.x -= 13.0 * hero;
                foot.y += (7.0 - 2.0 * (i % 2) as f64) * hero;
                let w = (t * 30.0 + [0.0, 2.0, PI, PI + 2.0][i]).sin();
                foot.x += 6.0 * doubt * w;
                foot.y += 3.0 * doubt * w;
            }
            for side in [0, 1] {
                let w = (t * 32.0 + PI * side as f64).sin();
                pose.hands[side].y += (12.0 + 12.0 * w - pose.hands[side].y) * doubt;
            }
            pose.open += 0.3 * doubt;
            if hero > 0.5 {
                pose.eyes_both(|eye| eye.flat = 1.0);
            }
        }
    }
}

/// The roll: once around, forwards.
pub(super) fn turn(cue: &Cue) -> Turn {
    if cue.way != ROLL || !cue.jump.mine {
        return Turn::NONE;
    }
    const STEP: f64 = PI / 24.0;
    let angle = TAU * Both.at(part(flown(cue), 0.14, 0.88));
    let angle = (angle / STEP).round() * STEP;
    if angle == 0.0 || angle >= TAU - 0.5 * STEP {
        return Turn::NONE;
    }
    Turn {
        angle,
        middle: Some(Vec2::new(0.0, -36.0)),
        ..Turn::NONE
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let Some(at) = cue.jump.landed else { return };
    if cue.jump.mine {
        stage.brush.kick(CX, GROUND, (cue.t - at) / 0.35, 30.0, 7);
        if cue.way > ROLL {
            circling(stage, cue.t, hold(cue.t - at, 0.1, 0.6, 0.1));
        }
    }
}
