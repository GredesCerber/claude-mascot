//! Greeting: the partner answers `REPLY_DELAY` later, from a distance.
//!
//! Three ways: with a hop, answered twice as loud; bow against bow, until one
//! falls on its nose; shy, who would like to wave and would rather not.
use super::super::paint::{life, pop, Art, ALARM, TINY_HEART};
use super::*;
use crate::rig::keys::bump;
use std::f64::consts::FRAC_PI_2;

use Ease::In;
use Mood::{Dot, Happy, Squeeze};

const HOP: usize = 0;
const BOW: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Greeting,
    pose,
    turn,
    front,
    ..Duet::BARE
};

#[rustfmt::skip]
const HOPS: [Tracks; 2] = [
    Tracks {
        end: 4.0,
        sq: &[(2.9, 1.0, Both), (3.02, 0.92, Both), (3.2, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.12, -0.08, Both), (0.3, 0.1, Out), (0.7, 0.05, Both),
            (0.85, -0.07, Out), (1.5, 0.0, Both), (2.9, 0.0, Both), (3.02, 0.1, Both),
            (3.2, 0.0, Both)],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (3.3, 7.0, Both), (3.5, 0.0, Both)],
            &[(0.7, 0.0, Both), (0.8, -3.2, Both), (1.3, -1.2, Both), (1.6, 0.0, Both)],
        ],
        open: &[(0.7, 1.0, Both), (0.78, 1.25, Both), (1.2, 1.2, Both), (1.4, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.42, Happy, Happy), (0.74, Dot, Dot), (1.4, Happy, Happy),
            (2.6, Dot, Dot), (2.9, Happy, Happy), (3.3, Dot, Dot)],
        blinks: &[3.6],
        ..Tracks::REST
    },
    Tracks {
        end: 4.0,
        sq: &[(0.2, 1.0, Both), (0.32, 1.07, Out), (0.56, 0.98, Both), (0.9, 1.0, Both)],
        lean: &[(0.2, 0.0, Both), (0.34, -0.1, Out), (0.6, 0.0, Both), (3.1, 0.0, Both),
            (3.22, 0.12, Both), (3.42, 0.0, Both)],
        look: [
            &[(0.12, 0.0, Both), (0.22, 7.0, Both), (3.45, 7.0, Both), (3.65, 0.0, Both)],
            &[],
        ],
        open: &[(0.2, 1.0, Both), (0.3, 1.3, Out), (0.6, 1.2, Both), (0.8, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.76, Happy, Happy), (2.1, Dot, Dot), (2.6, Happy, Happy),
            (3.35, Dot, Dot)],
        blinks: &[0.45, 3.7],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const BOWS: [Tracks; 2] = [
    Tracks {
        end: 4.0,
        sq: &[(0.0, 1.0, Both), (0.3, 0.93, Both), (0.5, 0.93, Both), (0.8, 1.0, Both),
            (1.25, 1.04, Both), (1.6, 0.84, Both), (1.84, 0.84, Both), (2.1, 1.0, Both),
            (2.6, 1.0, Both), (2.7, 1.1, Out), (3.1, 1.02, Both), (3.4, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.08, -0.05, Both), (0.3, 0.22, Both),
            (0.53, 0.22, Both), (0.81, 0.0, Over), (1.2, -0.05, Both), (1.58, 0.38, Both),
            (1.84, 0.38, Both), (2.12, 0.0, Over), (2.6, 0.0, Both), (2.7, -0.13, Out),
            (3.1, -0.05, Both), (3.4, 0.0, Both)],
        crouch: &[(1.3, 0.0, Both), (1.6, 5.0, Both), (1.84, 5.0, Both), (2.1, 0.0, Both)],
        up: [
            &[(1.25, 0.0, Both), (1.55, 17.25, Both), (1.86, 17.25, Both), (2.1, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.22, -6.75, Both), (0.55, -6.75, Both), (0.76, 0.0, Both),
                (1.25, 0.0, Both), (1.5, -6.75, Both), (1.86, -6.75, Both), (2.1, 0.0, Both),
                (2.6, 0.0, Both), (2.72, 18.75, Out), (3.1, 14.25, Both), (3.4, 0.0, Both)],
        ],
        over: [
            &[],
            &[(0.0, 0.0, Both), (0.22, 20.0, Both), (0.55, 20.0, Both), (0.76, 0.0, Both),
                (1.25, 0.0, Both), (1.5, 20.0, Both), (1.86, 20.0, Both), (2.1, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (3.5, 7.0, Both), (3.7, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.3, 4.0, Both), (0.6, 4.0, Both), (0.76, -1.2, Both),
                (1.2, 0.0, Both), (1.5, 5.2, Both), (1.9, 4.8, Both), (2.1, -1.2, Both),
                (2.55, 2.4, Both), (3.1, 3.2, Both), (3.4, 0.0, Both)],
        ],
        open: &[(0.2, 1.0, Both), (0.3, 0.2, Both), (0.5, 0.2, Both), (0.6, 1.0, Both),
            (2.6, 1.0, Both), (2.7, 1.35, Both), (3.2, 1.2, Both), (3.4, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (3.36, Happy, Happy), (3.8, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: 4.0,
        sq: &[(0.62, 1.0, Both), (0.92, 0.88, Both), (1.12, 0.88, Both), (1.4, 1.02, Both),
            (2.1, 1.06, Both), (2.45, 0.8, Both), (2.62, 1.1, Both), (2.7, 0.86, Out),
            (2.9, 1.0, Both), (3.1, 0.86, Both), (3.2, 1.1, Both), (3.42, 0.84, Out),
            (3.6, 1.0, Both)],
        lean: &[(0.5, 0.0, Both), (0.55, -0.05, Both), (0.888, 0.3, Both), (1.13, 0.3, Both),
            (1.41, 0.0, Over), (1.95, 0.0, Both), (2.1, -0.08, Both), (2.45, 0.4, Both),
            (2.6, 0.4, Both), (2.9, 0.0, Both)],
        crouch: &[(0.65, 0.0, Both), (0.9, 3.0, Both), (1.12, 3.0, Both), (1.4, 0.0, Both),
            (2.1, 0.0, Both), (2.4, 6.0, Both), (2.6, 0.0, Both)],
        up: [
            &[(2.1, 0.0, Both), (2.4, 21.75, Both), (2.7, 12.75, Both), (3.1, 11.25, Both),
                (3.4, 15.75, Both), (3.7, 0.0, Both)],
            &[(0.62, 0.0, Both), (0.86, -6.75, Both), (1.16, -6.75, Both), (1.4, 0.0, Both),
                (2.1, 0.0, Both), (2.3, -6.75, Both), (2.52, 21.75, Both), (2.7, 12.75, Both),
                (3.1, 11.25, Both), (3.4, 15.75, Both), (3.7, 0.0, Both)],
        ],
        over: [
            &[],
            &[(0.62, 0.0, Both), (0.86, 20.0, Both), (1.16, 20.0, Both), (1.4, 0.0, Both),
                (2.1, 0.0, Both), (2.3, 20.0, Both), (2.5, 0.0, Both)],
        ],
        look: [
            &[(0.1, 0.0, Both), (0.22, 7.0, Both), (3.55, 7.0, Both), (3.75, 0.0, Both)],
            &[(0.7, 0.0, Both), (0.95, 4.0, Both), (1.2, 4.0, Both), (1.45, 0.0, Both),
                (2.0, 0.0, Both), (2.4, 5.2, Both), (3.2, 0.0, Both)],
        ],
        open: &[(0.85, 1.0, Both), (0.95, 0.2, Both), (1.12, 0.2, Both), (1.25, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.5, Squeeze, Squeeze), (2.86, Dot, Dot),
            (3.36, Happy, Happy), (3.8, Dot, Dot)],
        blinks: &[0.35, 2.95],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const SHY: [Tracks; 2] = [
    Tracks {
        end: 4.0,
        sq: &[(0.6, 1.0, Both), (0.78, 0.85, Both), (1.3, 0.87, Both), (1.42, 0.92, Both),
            (1.68, 0.86, Both), (1.9, 0.88, Both), (2.1, 1.05, Over), (2.4, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.3, 0.05, Both), (0.62, 0.02, Both), (0.8, -0.13, Over),
            (1.8, -0.1, Both), (2.05, 0.07, Both), (3.2, 0.04, Both), (3.4, 0.0, Both)],
        feet: [
            &[(1.0, 0.0, Both), (1.06, 3.0, Both), (1.12, 0.0, Both), (1.18, 3.0, Both),
                (1.24, 0.0, Both), (1.3, 3.0, Both), (1.36, 0.0, Both)],
            &[],
            &[],
            &[],
        ],
        up: [
            &[(0.6, 0.0, Both), (0.74, 5.0, Both), (1.9, 5.0, Both), (2.1, 0.0, Both)],
            // Both eyes are gone behind the hands, but one hand has to look.
            &[(0.0, 0.0, Both), (0.3, 9.75, Both), (0.44, 10.5, Both), (0.62, 5.0, Both),
                (1.3, 5.0, Both), (1.38, -8.0, Out), (1.66, -8.0, Both), (1.74, 5.0, Out),
                (1.9, 5.0, Both), (2.15, 6.75, Over), (3.05, 7.5, Both), (3.3, 0.0, Both)],
        ],
        over: [
            &[(0.6, 0.0, Both), (0.76, 24.0, Both), (1.9, 24.0, Both), (2.06, 0.0, Both)],
            &[(0.6, 0.0, Both), (0.76, 24.0, Both), (1.9, 24.0, Both), (2.04, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.62, 7.0, Both), (0.72, 0.0, Both),
                (1.3, 0.0, Both), (1.4, 5.0, Both), (1.64, 5.0, Both), (1.72, 0.0, Both),
                (1.9, 0.0, Both), (2.05, 6.3, Both), (3.3, 6.3, Both), (3.5, 0.0, Both)],
            &[],
        ],
        open: &[(0.7, 1.0, Both), (0.8, 0.8, Both), (1.3, 0.8, Both), (1.4, 1.2, Out),
            (1.66, 1.2, Both), (1.74, 0.8, Both), (1.9, 0.8, Both), (2.05, 1.0, Both)],
        // Only one eye peeps.
        lids: [
            &[(1.28, 1.0, Both), (1.36, 0.5, Both), (1.68, 0.5, Both), (1.76, 1.0, Both)],
            &[],
        ],
        mood: &[(0.0, Dot, Dot), (2.25, Happy, Happy), (3.25, Dot, Dot)],
        blinks: &[0.5, 3.7],
        ..Tracks::REST
    },
    Tracks {
        end: 4.0,
        sq: &[(1.8, 1.0, Both), (2.0, 0.9, Both), (2.5, 0.92, Both), (2.8, 1.03, Both),
            (3.0, 1.0, Both)],
        lean: &[(1.7, 0.0, Both), (2.0, 0.14, Both), (2.3, 0.12, Both), (2.9, 0.0, Both)],
        up: [
            &[],
            &[(1.95, 0.0, Both), (2.2, 5.25, Both), (2.9, 5.25, Both), (3.1, 0.0, Both)],
        ],
        look: [
            &[(0.2, 0.0, Both), (0.32, 7.0, Both), (3.4, 7.0, Both), (3.6, 0.0, Both)],
            &[(1.8, 0.0, Both), (2.0, 1.6, Both), (2.8, 0.0, Both)],
        ],
        open: &[(0.3, 1.0, Both), (0.42, 1.2, Both), (0.6, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.92, Happy, Happy), (1.6, Dot, Dot), (2.2, Happy, Happy),
            (3.3, Dot, Dot)],
        blinks: &[0.5, 3.65],
        ..Tracks::REST
    },
];

fn pose(cue: &Cue) -> Pose {
    if cue.coming {
        return waiting(cue.t);
    }
    let t = cue.t;
    let table = [&HOPS, &BOWS, &SHY][cue.way];
    let mut act = Act::at(t, &table[usize::from(!cue.lead)]);
    let mut cheeks = 0.0;
    match (cue.way, cue.lead) {
        (HOP, true) => {
            wave(&mut act, t, 1, (0.1, 1.35), 1.0, HIGH);
            hop(&mut act, t, 0.16, 0.42, 13.0);
            hop(&mut act, t, 2.3, 2.52, 9.0);
        }
        (HOP, false) => {
            for side in [0, 1] {
                wave(&mut act, t, side, (0.7, 1.95), 1.2, HIGH + 2.0);
            }
            if cue.met && t < 0.72 {
                // Seen long ago; it only waits for its turn.
                act.mood = [Happy; 2];
                (act.open, act.lean, act.sq) = (1.0, 0.0, 1.0);
            }
            hop(&mut act, t, 0.72, 0.98, 20.0);
            hop(&mut act, t, 1.08, 1.3, 13.0);
            hop(&mut act, t, 2.62, 2.86, 11.0);
        }
        (BOW, _) => {
            // A deep bow needs a wide stand.
            act.spread += 14.0 * (act.lean - 0.1).max(0.0);
            under_the_eyes(&mut act, 1);
            if !cue.lead {
                paddle(&mut act, t);
            }
        }
        (_, true) => {
            // The hand that would not come up now waves on its own, small.
            let k = hold(t, 2.0, 3.25, 0.2);
            let w = (t * 17.0).sin();
            act.up[1] += 2.4 * k * w;
            act.out[1] += 2.0 * k * w;
            act.lean += 0.05 * hold(t, 2.3, 3.2, 0.1) * (t * 9.0).sin();
            if (0.62..1.5).contains(&t) {
                act.shake = 0.6 * (t * 60.0).sin();
            }
            cheeks = hold(t, 0.7, 3.5, 0.25);
        }
        (_, false) => {
            wave(&mut act, t, 1, (0.62, 1.9), 1.1, HIGH + 1.0);
            hop(&mut act, t, 0.66, 0.9, 12.0);
        }
    }
    let mut pose = act.pose();
    pose.cheeks = cheeks;
    pose
}

/// On its nose, with all limbs in the air.
fn paddle(act: &mut Act, t: f64) {
    if !(2.74..3.08).contains(&t) {
        return;
    }
    let k = hold(t, 2.74, 3.08, 0.06);
    let w = (t * 38.0).sin();
    act.up[0] += 13.0 * w * k;
    act.up[1] -= 13.0 * w * k;
    act.feet[0] += 6.0 * w.max(0.0) * k;
    act.feet[3] += 6.0 * (-w).max(0.0) * k;
}

fn turn(cue: &Cue) -> Turn {
    if cue.way != BOW || cue.lead || cue.coming {
        return Turn::NONE;
    }
    let t = cue.t;
    let over = sample(
        t,
        &[
            (2.3, 0.0, Both),
            (2.62, 1.0, In),
            (3.12, 1.0, Both),
            (3.36, 0.0, Over),
        ],
    );
    let lift = 6.0 * bump(t, 2.62, 2.74) + 13.0 * bump(t, 3.1, 3.38);
    tipped(over * FRAC_PI_2, lift)
}

/// Turned forward around the middle of the body, `lift` over the ground.
pub(super) fn tipped(angle: f64, lift: f64) -> Turn {
    const STEP: f64 = std::f64::consts::PI / 24.0;
    let angle = (angle / STEP).round() * STEP;
    if angle == 0.0 && lift <= 0.0 {
        return Turn::NONE;
    }
    Turn {
        angle,
        middle: Some(Vec2::new(0.0, -34.0)),
        ground: Some((-lift, 1.0)),
        ..Turn::NONE
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    if cue.way != BOW || cue.coming {
        return;
    }
    let (t, head) = (cue.t, stage.head());
    if cue.lead {
        stage
            .brush
            .bang(head.x, head.y - 6.0, pop(t, 2.62, 3.0), ALARM);
    } else {
        stage
            .brush
            .kick(CX + 34.0, GROUND, (t - 2.62) / 0.35, 26.0, 6);
        // Friends for life: the hearts rise between the two.
        let middle = CX + cue.gap / 2.0;
        for i in 0..3 {
            let k = f64::from(i) - 1.0;
            if let Some(u) = life(t, 3.36 + 0.09 * f64::from(i), 0.45) {
                let ink = [ALARM, 0xF58AA0][i as usize % 2];
                let colors = [(b'X', ink)];
                let heart = Art::new(&TINY_HEART, &colors);
                let up = GROUND - 42.0 - 26.0 * u;
                stage
                    .brush
                    .art(middle.min(CX + 110.0) + 14.0 * k, up, &heart);
            }
        }
    }
}

/// The friend is on its way: seen, waved to, awaited with impatience.
fn waiting(t: f64) -> Pose {
    const END: f64 = 60.0;
    let table = Tracks {
        end: END,
        lean: &[(0.1, 0.0, Both), (0.24, -0.08, Out), (0.5, 0.0, Both)],
        sq: &[(0.1, 1.0, Both), (0.22, 1.07, Out), (0.5, 1.0, Both)],
        look: [&[(0.05, 0.0, Both), (0.16, 7.0, Both)], &[]],
        open: &[(0.1, 1.0, Both), (0.2, 1.3, Out), (0.55, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.7, Happy, Happy), (1.7, Dot, Dot)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &table);
    wave(&mut act, t, 1, (0.55, 1.75), 1.0, HIGH);
    if t > 1.9 {
        // Two little hops, a look, again.
        let beat = (t - 1.9) % 2.2;
        hop(&mut act, beat, 0.2, 0.38, 6.0);
        hop(&mut act, beat, 0.48, 0.66, 6.0);
        act.lean += 0.06 * hold(beat, 1.0, 1.9, 0.2);
    }
    act.pose()
}

/// The one that runs up waves on the way.
pub(super) fn run_up(t: f64, pose: &mut Pose) {
    let k = hold(t, 0.1, 1.5, 0.18);
    pose.hands[1].y += k * (HIGH + 3.0 * (t * 15.0).sin());
    pose.hands[1].x += k * (3.0 + 2.0 * (t * 15.0).sin());
    pose.eyes_both(|eye| eye.happy = eye.happy.max(f64::from(k > 0.5)));
}
