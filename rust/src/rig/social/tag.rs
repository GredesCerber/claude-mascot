//! Tag. The engine runs, catches and swaps the roles; here is what the two make
//! of it: the one in front looks back and laughs, the one behind reaches out,
//! and whoever is caught needs a moment to take it in.
//!
//! Three ways: giggling; as an airplane; and teasing.
use super::super::paint::ALARM;
use super::*;
use std::f64::consts::{PI, TAU};

const GIGGLE: usize = 0;
const PLANE: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Tag,
    pose: |cue| {
        if cue.tag.chasing {
            caught(cue)
        } else {
            cornered(cue)
        }
    },
    behind: |stage, cue| {
        if cue.tag.chasing && cue.way >= PLANE && cue.t > PAUSE {
            // Scraping hooves.
            let t = PAUSE - cue.tag.pause;
            stage
                .brush
                .kick(CX - 34.0, GROUND, (t - 0.42) / 0.28, 18.0, 5);
        }
    },
    front,
    ..Duet::BARE
};

use Mood::{Angry, Dot, Flat, Happy, Squeeze};

/// The state of the game for one of the two.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tag {
    pub chasing: bool,
    /// Seconds until the one who was caught may run; 0 if it runs.
    pub pause: f64,
}

impl Tag {
    pub const EMPTY: Self = Self {
        chasing: true,
        pause: 0.0,
    };
}

/// How long the engine lets the caught one stand.
const PAUSE: f64 = 0.7;
/// Distance of a catch, in sprites of the larger one.
const CATCH: f64 = 84.0;

const LONG: Tracks = Tracks {
    end: 1e6,
    ..Tracks::REST
};

/// Me? Oh. Just you wait.
fn caught(cue: &Cue) -> Pose {
    let t = PAUSE - cue.tag.pause;
    let mut act = Act::at(cue.t.max(1e-6), &LONG);
    act.breath = 0.0;
    hop(&mut act, t, 0.02, 0.22, 13.0);
    let shock = hold(t, 0.0, 0.34, 0.06);
    act.up[0] += 22.0 * shock;
    act.up[1] += 22.0 * shock;
    act.open += 0.35 * shock;
    act.look.x += 7.0;
    act.mood = [Dot; 2];
    // Down into the start, weight behind the front feet.
    let set = rise(t, 0.36, 0.56);
    act.crouch += 6.0 * set;
    act.sq -= 0.12 * set;
    act.lean += 0.20 * set;
    let mut spun = 0.0;
    match cue.way {
        GIGGLE => {
            act.up[0] += 9.0 * set;
            act.up[1] -= 5.0 * set;
            if t > 0.34 {
                act.mood = [Happy; 2];
            }
        }
        PLANE => {
            // Once around from the clap on the shoulder.
            spun = TAU * Both.at(((t - 0.04) / 0.3).clamp(0.0, 1.0));
            if t > 0.38 {
                act.mood = [Angry; 2];
            }
            act.feet[0] += 5.0 * hold(t, 0.4, 0.62, 0.05) * (t * 40.0).sin().max(0.0);
            act.out[0] += 4.0 * set;
            act.out[1] += 4.0 * set;
        }
        _ => {
            // Fingers on the line, like a sprinter.
            act.up[1] -= 13.0 * set;
            act.up[0] += 10.0 * set;
            act.lean += 0.08 * set;
            if t > 0.34 {
                act.mood = [Flat; 2];
            }
        }
    }
    let mut pose = act.pose();
    whirl(&mut pose, spun);
    pose
}

/// No way further: the wall behind, the friend in front.
fn cornered(cue: &Cue) -> Pose {
    let t = cue.t;
    let mut act = Act::at(t.max(1e-6), &LONG);
    act.breath = 0.0;
    // The closer, the worse.
    let near = 1.0 - ((cue.gap - CATCH) / 170.0).clamp(0.0, 1.0);
    // Until then it runs on the spot and looks for a way out.
    let busy = 1.0 - rise(near, 0.35, 0.8);
    let step = t * 21.0;
    act.feet = [0.0, PI, 0.5, PI + 0.5].map(|late| 6.0 * busy * (step + late).sin().max(0.0));
    act.lift += 1.5 * busy * (2.0 * step).sin().max(0.0);
    act.lean -= 0.06 * busy;
    act.up[0] += 7.0 * busy * step.sin();
    act.up[1] -= 7.0 * busy * step.sin();
    act.look.x += 7.0 - 13.0 * busy * hold((t * 0.9) % 1.0, 0.1, 0.5, 0.12);
    act.open += 0.35 * near;
    act.lean -= 0.12 * near;
    act.sq -= 0.10 * near;
    act.shake += 0.9 * near * (t * 60.0).sin();
    match cue.way {
        GIGGLE => {
            act.up[0] += 10.0 * near;
            act.up[1] += 14.0 * near + 3.0 * near * (t * 24.0).sin();
            act.mood = [if near > 0.85 { Squeeze } else { Dot }; 2];
        }
        PLANE => {
            // Wings in front of the eyes: cannot be seen now.
            let hides = rise(near, 0.5, 0.75);
            for side in [0, 1] {
                act.over[side] += 24.0 * hides;
                act.up[side] += (5.0 - act.up[side]) * hides;
            }
            act.lean *= 1.0 - hides;
            act.look.x *= 1.0 - hides;
            act.open -= 0.5 * near;
        }
        _ => {
            act.up[1] += 12.0 * near;
            act.out[1] += 5.0 * near;
            act.mood = [if near > 0.5 { Dot } else { Flat }; 2];
        }
    }
    act.pose()
}

/// Over a running pet.
pub(super) fn overlay(p: &Pet, cue: &Cue, pose: &mut Pose) {
    let t = cue.t;
    let large = cue.peer.max(1.0);
    let far = cue.gap / large - CATCH;
    if cue.tag.chasing {
        // Almost... The hand is on the friend's back when the engine says so.
        let near = 1.0 - rise(far, 0.0, 46.0);
        let long = (cue.gap - 30.0 * cue.peer - 30.0 - pose.x).clamp(10.0, 24.0);
        let ahead = 0.45 + 0.55 * near;
        pose.hands[1].y += (7.0 + 3.0 * (t * 13.0).sin() * (1.0 - near) - pose.hands[1].y) * ahead;
        pose.hands[1].x += (4.0 - pose.hands[1].x) * near;
        pose.arm[1] += (long / 14.0 - 1.0) * near;
        pose.lean += 0.05 * near;
        pose.look.x = 6.0;
        let mood = [Happy, Angry, Dot][cue.way];
        pose.eyes_both(|eye| {
            eye.happy = f64::from(mood == Happy);
            eye.angry = f64::from(mood == Angry);
        });
        return;
    }
    // Looks back over the shoulder at whoever comes.
    let glance = (0.5 + 0.5 * (t * 2.6 + p.id as f64).sin()).powf(0.5);
    pose.look.x += (-7.0 - pose.look.x) * glance;
    let laughing = glance > 0.6;
    match cue.way {
        GIGGLE => {
            for side in [0, 1] {
                let w = (t * 17.0 + PI * side as f64).sin();
                pose.hands[side].y += (18.0 + 6.0 * w - pose.hands[side].y) * 0.9;
            }
            pose.eyes_both(|eye| eye.happy = f64::from(laughing));
        }
        PLANE => {
            // Wings, and the curves that belong to them.
            let bank = (t * 5.0).sin();
            pose.lean += 0.10 * bank;
            for (side, hand) in pose.hands.iter_mut().enumerate() {
                let out = [1.0, -1.0][side];
                *hand = Vec2::new(5.0, 5.0 + 8.0 * bank * out);
                pose.arm[side] = 1.25;
            }
            pose.eyes_both(|eye| eye.happy = f64::from(!laughing));
        }
        _ => {
            // Bye-bye.
            let w = (t * 11.0).sin();
            let wide = 0.5 + 0.5 * w;
            pose.hands[0] = Vec2::new(-3.0 + 9.0 * wide, 25.0 - 11.0 * wide);
            pose.arm[0] = 1.0 + 0.35 * wide;
            // With a wink, and a skip now and then.
            pose.eyes_both(|eye| eye.flat = f64::from(laughing));
            pose.eyes[0].happy = f64::from(laughing && w > 0.0);
        }
    }
    pose.open += 0.1;
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    if !cue.tag.chasing {
        return;
    }
    let t = PAUSE - cue.tag.pause;
    if cue.t < PAUSE {
        return;
    }
    let head = stage.head();
    #[rustfmt::skip]
    let k = sample(t, &[(0.0, 0.0, Both), (0.08, 1.2, Out), (0.3, 1.0, Both), (0.4, 0.0, Both)]);
    stage.brush.bang(head.x, head.y - 5.0, k, ALARM);
    if cue.way == PLANE {
        circling(stage, t, hold(t, 0.2, 0.5, 0.05));
    }
}
