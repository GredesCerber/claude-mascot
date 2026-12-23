//! Waking up: from the first eyelid to standing there, in one go. The engine
//! calls it `Stretch` and then `Idle`, or only `Idle`; the picture runs on its
//! own clock through both and ends as soon as the pet has something to do.
//!
//! Three mornings: one eye after the other and a long stretch; an alarm clock
//! nobody else heard; and up, no, not yet.
use super::*;
use crate::rig::draw::Brush;
use crate::rig::keys::sample;
use crate::rig::scenes::paint::{pop, ALARM};
use std::f64::consts::TAU;

use Ease::In;
use Mood::{Dot, Flat, Squeeze};

const STARTLED: usize = 1;
const LENGTHS: [f64; 3] = [2.5, 1.55, 3.1];
const ODDS: [&[u32]; 4] = [&[3, 2, 3], &[2, 4, 1], &[4, 1, 4], &[2, 3, 4]];

/// When it woke up, and how deep it lay.
#[derive(Clone, Copy, Debug)]
pub(in crate::rig) struct Waking {
    at: f64,
    depth: f64,
}

impl Waking {
    /// Called when a sleeper is about to do nothing in particular.
    pub(super) fn begin(p: &mut Pet, depth: f64) -> Self {
        let odds = ODDS[p.motion_profile()];
        p.cast.pick(p.id, Action::Wake, odds);
        Self { at: p.time, depth }
    }
}

/// Seconds since the pet woke up, as long as it is still at it.
pub(in crate::rig) fn waking(p: &Pet) -> Option<f64> {
    let t = p.time - p.rig.wake?.at;
    let way = variant(p, Action::Wake).min(2);
    let still = p.state == State::Idle || p.state == State::Stretch && p.wake_stretch;
    (still && !p.dragging && p.social.is_none() && !p.chase && (0.0..LENGTHS[way]).contains(&t))
        .then_some(t)
}

#[rustfmt::skip]
const SLEEPY: Tracks = Tracks {
    end: LENGTHS[0],
    sq: &[(0.0, 0.84, Both), (0.5, 0.88, Both), (0.62, 0.85, Both), (0.95, 0.97, Both),
        (1.36, 1.2, Both), (1.62, 1.21, Both), (1.78, 0.84, In), (1.94, 0.98, Both),
        (2.1, 0.96, Both), (2.3, 1.0, Both)],
    lean: &[(0.0, 0.02, Both), (0.5, 0.0, Both), (0.78, 0.1, Both), (1.3, -0.08, Both),
        (1.6, -0.07, Both), (1.8, 0.06, Both), (2.1, 0.0, Both)],
    up: [
        &[(0.0, -8.0, Both), (0.72, -8.0, Both), (1.16, 23.0, Both), (1.6, 26.0, Both),
            (1.8, -9.0, In), (2.2, 0.0, Both)],
        &[(0.0, -8.0, Both), (0.92, -8.0, Both), (1.36, 23.0, Both), (1.62, 27.0, Both),
            (1.82, -9.0, In), (2.2, 0.0, Both)],
    ],
    look: [
        &[(0.3, 0.0, Both), (0.44, 3.0, Both), (0.6, 3.0, Both), (0.9, -2.0, Both),
            (1.1, 0.0, Both)],
        &[(0.0, 2.0, Both), (0.9, 1.0, Both), (1.3, -4.0, Both), (1.62, -4.0, Both),
            (1.8, 3.0, Both), (2.1, 0.0, Both)],
    ],
    // First one, and it was a mistake; then the other one tries.
    lids: [
        &[(0.0, 0.0, Both), (0.62, 0.0, Both), (0.84, 0.6, Both), (1.7, 0.45, Both),
            (1.9, 0.5, Both), (1.98, 0.0, Both), (2.16, 1.1, Out), (2.4, 1.0, Both)],
        &[(0.0, 0.0, Both), (0.22, 0.0, Both), (0.38, 0.55, Both), (0.52, 0.5, Both),
            (0.62, 0.0, Both), (0.78, 0.0, Both), (0.95, 0.55, Both), (1.7, 0.45, Both),
            (1.9, 0.5, Both), (1.98, 0.0, Both), (2.16, 1.1, Out), (2.4, 1.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (1.14, Squeeze, Squeeze), (1.72, Dot, Dot)],
    breath: &[(0.0, 0.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const JUMPY: Tracks = Tracks {
    end: LENGTHS[1],
    sq: &[(0.0, 0.84, Both), (0.05, 0.7, Out), (0.13, 1.24, Out), (0.3, 1.05, Both),
        (0.4, 0.74, Out), (0.54, 0.93, Both), (0.95, 0.96, Both), (1.08, 1.07, Both),
        (1.24, 0.9, Both), (1.45, 1.0, Both)],
    lean: &[(0.36, 0.0, Both), (0.5, -0.06, Both), (0.68, -0.06, Both), (0.76, 0.06, Both),
        (0.94, 0.05, Both), (1.1, 0.0, Both)],
    spread: &[(0.1, 4.0, Both), (0.34, 8.0, Out)],
    up: [
        &[(0.0, -8.0, Both), (0.05, -8.0, Both), (0.15, 26.0, Out), (0.34, 24.0, Both),
            (0.44, 6.0, Both), (0.95, 7.0, Both), (1.08, 10.0, Both), (1.26, -5.0, Both),
            (1.46, 0.0, Both)],
        &[(0.0, -8.0, Both), (0.05, -8.0, Both), (0.15, 26.0, Out), (0.34, 24.0, Both),
            (0.44, 6.0, Both), (0.95, 7.0, Both), (1.08, 10.0, Both), (1.26, -5.0, Both),
            (1.46, 0.0, Both)],
    ],
    out: [
        &[(0.05, 2.0, Both), (0.15, 4.0, Both), (1.0, 4.0, Both), (1.3, 0.0, Both)],
        &[(0.05, 2.0, Both), (0.15, 4.0, Both), (1.0, 4.0, Both), (1.3, 0.0, Both)],
    ],
    look: [
        &[(0.4, 0.0, Both), (0.46, -6.0, Both), (0.66, -6.0, Both), (0.73, 6.0, Both),
            (0.94, 6.0, Both), (1.04, 0.0, Both)],
        &[(1.02, 0.0, Both), (1.12, -2.0, Both), (1.26, 2.0, Both), (1.44, 0.0, Both)],
    ],
    open: &[(0.0, 0.0, Both), (0.03, 0.0, Both), (0.07, 1.35, Out), (0.98, 1.35, Both),
        (1.06, 1.0, Both), (1.16, 0.0, Both), (1.3, 0.0, Both), (1.42, 1.0, Both)],
    breath: &[(0.0, 0.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const LAZY: Tracks = Tracks {
    end: LENGTHS[2],
    sq: &[(0.0, 0.84, Both), (0.25, 0.84, Both), (0.62, 0.92, Both), (0.7, 0.88, Both),
        (0.95, 1.02, Both), (1.08, 0.98, Both), (1.24, 0.7, In), (1.34, 0.86, Out),
        (1.5, 0.82, Both), (1.75, 0.89, Both), (2.02, 0.82, Both), (2.36, 0.93, Both),
        (2.62, 1.05, Both), (2.74, 0.98, Both), (2.95, 1.0, Both)],
    lean: &[(0.0, 0.02, Both), (0.6, 0.08, Both), (0.95, 0.12, Both), (1.1, 0.1, Both),
        (1.24, 0.03, In), (2.05, 0.02, Both), (2.3, 0.14, Both), (2.62, 0.05, Both),
        (2.7, 0.0, Both)],
    up: [
        &[(0.0, -8.0, Both), (1.08, -6.0, Both), (1.2, 7.0, Both), (1.28, -10.0, In),
            (1.4, -8.0, Both), (2.6, -9.0, Both), (2.95, 0.0, Both)],
        &[(0.0, -8.0, Both), (0.5, -8.0, Both), (0.8, -3.0, Both), (1.08, -6.0, Both),
            (1.2, 9.0, Both), (1.28, -10.0, In), (1.4, -8.0, Both), (2.6, -9.0, Both),
            (2.95, 0.0, Both)],
    ],
    look: [
        &[(0.26, 0.0, Both), (0.36, 5.0, Both), (0.5, 5.0, Both), (0.62, -4.0, Both),
            (0.76, -4.0, Both), (0.9, 0.0, Both), (2.14, 0.0, Both), (2.24, 5.0, Both),
            (2.44, 5.0, Both), (2.6, 0.0, Both)],
        &[(0.0, 2.0, Both), (1.1, 3.0, Both), (2.1, 2.0, Both), (2.6, 1.0, Both),
            (2.9, 0.0, Both)],
    ],
    lids: [
        &[(0.0, 0.0, Both), (0.66, 0.0, Both), (0.76, 0.5, Both), (0.92, 0.5, Both),
            (1.1, 0.0, Both), (2.12, 0.0, Both), (2.24, 0.7, Both), (2.8, 0.9, Both),
            (2.95, 1.0, Both)],
        &[(0.0, 0.0, Both), (0.16, 0.0, Both), (0.3, 0.6, Both), (0.9, 0.5, Both),
            (1.06, 0.0, Both), (1.96, 0.0, Both), (2.08, 0.7, Both), (2.8, 0.9, Both),
            (2.95, 1.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (2.3, Flat, Flat), (2.88, Dot, Dot)],
    breath: &[(0.0, 0.0, Both)],
    ..Tracks::REST
};

/// How much of the sleeper's depth is left.
#[rustfmt::skip]
const DEPTHS: [&[(f64, f64, Ease)]; 3] = [
    &[(0.0, 1.0, Both), (0.56, 1.0, Both), (0.82, 0.72, Both), (0.94, 0.78, Both),
        (1.36, 0.0, Both)],
    &[(0.0, 1.0, Both), (0.05, 1.0, Both), (0.13, 0.0, In)],
    &[(0.0, 1.0, Both), (0.5, 0.95, Both), (0.7, 0.8, Both), (0.95, 0.35, Both),
        (1.08, 0.42, Both), (1.24, 1.0, In), (1.32, 0.86, Out), (1.42, 1.0, In),
        (2.05, 1.0, Both), (2.34, 0.55, Both), (2.42, 0.6, Both), (2.62, 0.0, Both)],
];

pub(in crate::rig) fn pose(p: &Pet) -> Option<Pose> {
    let t = waking(p)?.max(1e-6);
    let depth = p.rig.wake.map_or(0.0, |wake| wake.depth);
    let way = variant(p, Action::Wake).min(2);
    let mut pose = act(way, t, depth);
    finish(p, &mut pose);
    Some(pose)
}

fn act(way: usize, t: f64, depth: f64) -> Pose {
    let mut act = Act::at(t, [&SLEEPY, &JUMPY, &LAZY][way]);
    let down = sample(t, DEPTHS[way]);
    let mut tips = 0.0;
    match way {
        0 => {
            let strain = hold(t, 1.3, 1.64, 0.1);
            act.shake = 0.7 * strain * (t * 58.0).sin();
            tips = 3.0 * strain;
        }
        STARTLED => {
            act.hop(&[(0.06, 0.38, 24.0)]);
            act.shake = 1.4 * hold(t, 0.42, 0.98, 0.1) * (t * 78.0).sin();
        }
        _ => {
            // The way up is hard work.
            act.shake = 1.0 * hold(t, 0.62, 1.0, 0.1) * (t * 50.0).sin();
            // Brr, and the last of it is shaken off.
            let off = hold(t, 2.62, 2.96, 0.1);
            act.lean += 0.08 * off * (TAU * (t - 2.62) / 0.13).sin();
            act.shake += 1.5 * off * (TAU * (t - 2.62) / 0.13).sin();
        }
    }
    let mut pose = act.pose();
    if way == STARTLED {
        gather(&mut pose, (t, LENGTHS[1]), 1.1, 8.0);
    }
    // Lying down there are no knees left to give way.
    pose.y = pose.y * (1.0 - down) - depth * down + tips;
    for (foot, out) in pose.feet.iter_mut().zip([-4.0, -1.0, 1.0, 4.0]) {
        foot.x += out * down;
    }
    pose
}

/// Who? Where?
pub(super) fn paint(p: &Pet, stage: &mut Stage<'_, '_>) {
    if let Some(t) = waking(p).filter(|_| variant(p, Action::Wake) == STARTLED) {
        let head = stage.head();
        let brush: &mut Brush<'_> = stage.brush;
        brush.bang(head.x, head.y - 8.0, pop(t, 0.07, 0.62), ALARM);
    }
}
