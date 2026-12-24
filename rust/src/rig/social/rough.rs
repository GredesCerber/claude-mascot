//! Rough play: both square up, one runs in, two hands push, the other one
//! rolls. The engine does the pushing; here is how they mean it.
//!
//! Three ways: a boxing match; a bull and its matador; and out of the blue,
//! from somebody who only happened to pass by.
use super::super::paint::{life, Puff, ALARM};
use super::*;
use std::f64::consts::PI;

const BOX: usize = 0;
const BULL: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::RoughPlay,
    pose: |cue| if cue.lead { ready(cue) } else { awaits(cue) },
    front,
    ..Duet::BARE
};

use Mood::{Angry, Dot, Flat, Happy, Squeeze};

/// The charge starts here.
const GO: f64 = 0.8;

fn blank(t: f64) -> Act {
    let tracks = Tracks {
        end: 1e6,
        ..Tracks::REST
    };
    let mut act = Act::at(t.max(1e-6), &tracks);
    act.breath = 0.0;
    act
}

/// Fists up, on tiptoe.
fn guard(act: &mut Act, t: f64, k: f64, late: f64) {
    let beat = (t * 8.4 + late).sin();
    act.lift += 3.0 * k * beat.max(0.0);
    act.sq -= 0.05 * k * (-beat).max(0.0);
    act.out[1] += 5.0 * k;
    act.up[1] += (9.0 + 3.0 * beat) * k;
    act.over[0] += 13.0 * k;
    act.up[0] += (6.0 - 3.0 * beat) * k;
    act.lean += 0.05 * k * (t * 4.2 + late).sin();
}

fn ready(cue: &Cue) -> Pose {
    let t = cue.t;
    let mut act = blank(t);
    let k = rise(t, 0.02, 0.2);
    let set = rise(t, 0.56, 0.76);
    act.look.x = 7.0 * k;
    match cue.way {
        BOX => {
            guard(&mut act, t, k * (1.0 - set), 0.0);
            act.mood = [if t < 0.12 { Dot } else { Angry }; 2];
        }
        BULL => {
            // Scrapes the ground, head down, steam.
            act.lean += 0.17 * k;
            act.crouch += 3.0 * k;
            let scrape = hold(t, 0.12, 0.74, 0.08) * (t * 17.0).sin();
            act.feet[1] += 6.0 * scrape.max(0.0);
            act.up[0] += 7.0 * k;
            act.up[1] += 7.0 * k;
            act.mood = [if t < 0.12 { Dot } else { Angry }; 2];
        }
        _ => {
            // Nothing to see here. La la la.
            let away = hold(t, 0.05, 0.6, 0.1);
            act.look.x -= 13.0 * away;
            act.look.y -= 3.0 * away;
            act.sq += 0.05 * away;
            act.lean -= 0.05 * away;
            act.mood = [if set > 0.3 { Happy } else { Dot }; 2];
        }
    }
    // Wind-up.
    act.crouch += 5.0 * set;
    act.sq -= 0.10 * set;
    act.lean -= 0.10 * set;
    act.pose()
}

fn awaits(cue: &Cue) -> Pose {
    let t = cue.t;
    let mut act = blank(t);
    let k = rise(t, 0.06, 0.26);
    // How close the push is.
    let near = 1.0 - rise(cue.gap / cue.peer.max(1.0), 92.0, 165.0);
    let mut near = near * rise(t, GO, GO + 0.1);
    if cue.way > BULL {
        // Only what it has seen can frighten it.
        near *= rise(t, GO + 0.2, GO + 0.28);
    }
    act.look.x = 7.0 * k;
    match cue.way {
        BOX => {
            guard(&mut act, t, k * (1.0 - near), 2.2);
            act.mood = [if t < 0.2 { Dot } else { Angry }; 2];
        }
        BULL => {
            // Come on then. The hand waves the cloth.
            act.up[1] += (13.0 + 6.0 * (t * 12.0).sin()) * k;
            act.out[1] += 4.0 * k;
            act.lean -= 0.10 * k;
            act.sq += 0.05 * k;
            act.mood = [if t < 0.25 { Dot } else { Flat }; 2];
        }
        _ => {
            // A nice day.
            let late = rise(t, GO + 0.16, GO + 0.24);
            act.look.x = 7.0 * (2.0 * late - 1.0) * k;
            act.look.y -= 2.0 * k * (1.0 - late);
            act.up[0] += 2.0 * k * (t * 5.0).sin();
            act.open += 0.35 * late;
            act.sq += 0.08 * late;
            act.up[0] += 15.0 * late;
            act.up[1] += 15.0 * late;
        }
    }
    act.sq -= 0.13 * near;
    act.lean -= 0.17 * near;
    if near > 0.6 {
        act.mood = [Squeeze; 2];
    }
    act.pose()
}

/// Both hands ahead while it runs; at the push they are on the friend's side.
pub(super) fn charge(cue: &Cue, pose: &mut Pose) {
    let k = rise(cue.t, GO, GO + 0.12);
    if cue.way == BULL {
        // Head first, with two horns.
        pose.lean += 0.17 * k;
        let left = cue.gap - 30.0 * cue.peer - 30.0;
        pose.x += (left - pose.x).clamp(0.0, 24.0) * (1.0 - rise(left, 20.0, 60.0));
        for hand in &mut pose.hands {
            hand.x += (-2.0 - hand.x) * k;
            hand.y += (21.0 - hand.y) * k;
        }
    } else {
        pose.lean += 0.06 * k;
        push(cue.gap, cue.peer, k, pose);
    }
    let angry = f64::from(cue.way != 2);
    pose.eyes_both(|eye| {
        eye.angry = angry;
        eye.happy = 1.0 - angry;
    });
}

pub(super) fn push(gap: f64, peer: f64, k: f64, pose: &mut Pose) {
    let long = (gap - 30.0 * peer - 30.0 - pose.x).clamp(14.0, 24.0);
    pose.hands[1].y += (6.0 - pose.hands[1].y) * k;
    pose.hands[1].x += (4.0 - pose.hands[1].x) * k;
    pose.arm[1] += (long / 14.0 - pose.arm[1]) * k;
    pose.over[0] += 14.0 * k;
    pose.hands[0].y += (2.0 - pose.hands[0].y) * k;
}

/// What the one who pushed does afterwards, `t` seconds later.
pub(super) fn done(t: f64, way: usize, pose: &mut Pose) {
    // The hands stay where they hit, and come back with the body.
    let push = if way == BULL {
        0.0
    } else {
        1.0 - rise(t, 0.02, 0.2)
    };
    pose.lean += 0.20 * push;
    pose.x += 5.0 * push;
    pose.hands[1].y += 3.0 * push;
    pose.hands[1].x += 4.0 * push;
    pose.arm[1] += 0.7 * push;
    pose.over[0] += 14.0 * push;
    let laughs = hold(t, 1.45, 2.4, 0.12);
    let w = (t * 34.0).sin();
    pose.sq += 0.045 * laughs * w;
    match way {
        BOX => {
            // The winner. Or...
            let won = hold(t, 0.3, 0.95, 0.12);
            let pump = (t * 15.0).sin();
            for (side, hand) in pose.hands.iter_mut().enumerate() {
                hand.y += won * (HIGH - 3.0 + 4.0 * pump * [1.0, -1.0][side]);
            }
            pose.y += 3.0 * won * pump.max(0.0);
            pose.eyes_both(|eye| eye.happy = f64::from(won > 0.5));
        }
        BULL => {
            // Rears up once more.
            let proud = hold(t, 0.3, 0.95, 0.12);
            pose.sq += 0.09 * proud;
            pose.lean -= 0.10 * proud;
            pose.eyes_both(|eye| eye.flat = f64::from(proud > 0.5));
        }
        _ => {
            // It was not me.
            let away = hold(t, 0.35, 1.05, 0.12);
            pose.look.x -= 8.0 * away;
            pose.look.y -= 3.0 * away;
            pose.sq += 0.04 * away;
        }
    }
    // Oh. A hand before the mouth.
    let oops = hold(t, 1.0, 1.5, 0.12);
    pose.over[1] += 19.0 * oops;
    below_the_eyes(pose, 1);
    pose.open += 0.3 * oops;
    pose.look.x += 6.0 * oops + 6.0 * laughs;
    if laughs > 0.4 {
        pose.eyes_both(|eye| {
            eye.happy = 1.0;
            eye.flat = 0.0;
        });
        for hand in &mut pose.hands {
            hand.y -= 3.0 * laughs;
        }
        for (i, foot) in pose.feet.iter_mut().enumerate() {
            let step = (t * 15.0 + PI * (i / 2) as f64).sin();
            foot.y += 3.0 * laughs * step.max(0.0);
        }
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    let head = stage.head();
    if cue.lead && cue.way == BULL {
        stage
            .brush
            .kick(CX - 30.0, GROUND, ((t - 0.2) % 0.37) / 0.3, 16.0, 4);
        for (i, from) in [0.3, 0.52].into_iter().enumerate() {
            for side in [-1.0, 1.0] {
                let steam = Puff {
                    r: 7.0,
                    n: 4,
                    rise: 7.0,
                    seed: i,
                    ..Puff::SMOKE
                };
                let u = (t - from) / 0.4;
                let far = 34.0 + 16.0 * u.clamp(0.0, 1.0);
                stage
                    .brush
                    .puff(head.x + side * far, head.y + 14.0, u, &steam);
            }
        }
    }
    if !cue.lead && cue.way == BULL {
        cloth(stage, t);
    }
    if cue.lead && cue.way > BULL {
        if let Some(u) = life(t, 0.12, 0.55) {
            // A tune, whistled.
            let x = head.x - 30.0 - 12.0 * u;
            let y = head.y - 2.0 - 16.0 * u;
            stage.brush.bar(x, y, 4, 4, 0x7B6BD6);
            stage.brush.bar(x + 2.0, y - 8.0, 2, 10, 0x7B6BD6);
            stage.brush.bar(x + 4.0, y - 8.0, 2, 4, 0x7B6BD6);
        }
    }
    if !cue.lead && cue.way > BULL && t > GO {
        #[rustfmt::skip]
        let k = sample(t, &[(GO + 0.16, 0.0, Both), (GO + 0.26, 1.1, Out), (GO + 0.8, 1.0, Both)]);
        stage.brush.bang(head.x, head.y - 5.0, k, ALARM);
    }
}

/// Red, held out in the front hand; it waves, and the bull comes.
fn cloth(stage: &mut Stage<'_, '_>, t: f64) {
    let long = 13.0 * rise(t, 0.12, 0.34);
    if long < 1.0 {
        return;
    }
    let palm = stage.palm(1);
    for row in 0..long as i32 {
        let far = f64::from(row);
        let sway = 0.55 * far.sqrt() * 2.4 * (t * 11.0 - 0.42 * far).sin();
        let half = 7.0 + 0.25 * far;
        let y = palm.y + 2.0 + 2.0 * far;
        let x = palm.x + 4.0 + sway;
        stage.brush.bar(x - half, y, 2 * half as i32, 2, 0xD7263D);
        // One fold.
        stage.brush.bar(x - half * 0.2 + sway, y, 4, 2, 0xA51B2E);
    }
    stage.brush.bar(palm.x - 5.0, palm.y, 18, 2, 0x8A5C3C);
    stage.arm(1);
}
