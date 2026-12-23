//! Watching the user's film from the rim of its window: stretched out in the
//! front row, where one gets the best frights; or secretly, ducking whenever
//! somebody might be looking.
use super::*;
use crate::rig::facing;
use crate::rig::keys::sample;
use std::f64::consts::{PI, TAU};

use Ease::In;
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const PEEK: Calm = Calm {
    action: Action::Peek,
    odds: [&[3, 2], &[2, 2], &[3, 1], &[1, 2]],
    length: END,
    pose,
    ..Calm::BARE
};

const END: f64 = 8.0;

fn pose(p: &Pet, way: usize, t: f64) -> Pose {
    let act = if way == 1 { secretly } else { front_row };
    let mut pose = act(t);
    // Bent forward it cannot lie as low: the nose stays on the rim.
    pose.y = pose.y.max(28.0 * pose.lean.abs() - 14.0);
    // The film is where the window is, whichever way the pet came from.
    let ahead = p.surface_prev.map_or(1.0, |window| {
        (window.x + window.w / 2.0 - p.pos.x) * facing(p)
    });
    if ahead < 0.0 {
        return Pose {
            shine: pose.shine,
            ..pose.mirrored()
        };
    }
    pose
}

/// The engine leaves the pet beside the corner. This far in it has the rim
/// under its belly, and only the hind feet hang over the edge.
const IN: f64 = 46.0;

/// The fright, and how long the hands stay before the eyes.
const FRIGHT: f64 = 4.9;

fn front_row(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        x: &[(0.12, 0.0, Both), (0.38, IN, Both), (7.62, IN, Both), (7.88, 0.0, Both)],
        sq: &[(0.0, 1.0, Both), (0.11, 0.9, Both), (0.22, 1.08, Out), (0.46, 0.8, In), (0.6, 0.92, Both),
            (3.6, 0.92, Both), (FRIGHT, 0.86, Both), (4.98, 1.14, Out), (5.16, 0.8, Both),
            (5.4, 0.84, Both), (6.6, 0.88, Both), (7.36, 0.92, Both), (7.6, 0.88, Both),
            (7.7, 1.08, Both), (7.88, 0.9, Both), (7.97, 1.0, Both)],
        lean: &[(0.05, 0.0, Both), (0.46, 0.14, Both), (3.6, 0.13, Both), (4.7, 0.24, Both),
            (FRIGHT, 0.24, Both), (4.98, -0.12, Out), (5.4, -0.06, Both), (6.5, 0.02, Both),
            (6.9, 0.13, Both), (7.4, 0.13, Both), (7.76, -0.02, Both), (7.94, 0.0, Both)],
        // The chin in both hands.
        up: [
            &[(0.2, 0.0, Both), (0.5, -7.0, Both), (FRIGHT, -7.0, Both), (5.04, 5.0, Out),
                (6.6, 5.0, Both), (6.9, -7.0, Both), (7.4, -7.0, Both), (7.8, 0.0, Both)],
            &[(0.2, 0.0, Both), (0.5, -7.0, Both), (FRIGHT, -7.0, Both), (5.04, 5.0, Out),
                (5.76, 5.0, Both), (5.9, -4.0, Both), (6.24, -4.0, Both), (6.32, 5.0, Out),
                (6.6, 5.0, Both), (6.9, -7.0, Both), (7.4, -7.0, Both), (7.8, 0.0, Both)],
        ],
        over: [
            &[(0.2, 0.0, Both), (0.5, 15.0, Both), (FRIGHT, 15.0, Both), (5.02, 22.0, Both),
                (6.6, 22.0, Both), (6.9, 15.0, Both), (7.4, 15.0, Both), (7.7, 0.0, Both)],
            &[(0.2, 0.0, Both), (0.5, 15.0, Both), (FRIGHT, 15.0, Both), (5.02, 22.0, Both),
                (6.6, 22.0, Both), (6.9, 15.0, Both), (7.4, 15.0, Both), (7.7, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.12, 5.0, Both), (1.1, 5.0, Both), (1.2, 2.0, Both),
                (1.7, 2.0, Both), (1.8, 6.0, Both), (3.7, 5.0, Both), (3.8, 3.0, Both),
                (4.3, 3.0, Both), (4.4, 6.0, Both), (7.4, 5.0, Both), (7.6, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.12, 3.0, Both), (FRIGHT, 4.0, Both), (5.0, 0.0, Both),
                (5.3, 2.0, Both), (7.4, 3.0, Both), (7.6, 0.0, Both)],
        ],
        open: &[(3.7, 1.0, Both), (4.6, 1.3, Both), (5.3, 1.35, Both), (5.5, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.2, Happy, Happy), (3.2, Dot, Dot), (5.12, Squeeze, Squeeze),
            (5.8, Squeeze, Dot), (6.3, Squeeze, Squeeze), (6.7, Dot, Dot)],
        blinks: &[0.9, 1.75, 3.5, 7.1],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    laugh(&mut act, t, 2.25, 3.2);
    act.hop(&[(0.12, 0.38, 11.0), (4.92, 5.18, 9.0), (7.62, 7.88, 9.0)]);
    act.shake += 0.8 * hold(t, 5.1, 6.6, 0.15) * (t * 62.0).sin();
    let mut pose = act.pose();
    let down = lying(t, 0.28, 7.3);
    let start = bump(t, 4.92, 5.18);
    pose.y -= 12.0 * down * (1.0 - 0.7 * start) + pose.y.min(0.0) * down;
    // The hind feet swing for joy, one after the other; not during a fright.
    let calm = hold(t, 0.7, 4.4, 0.3) + hold(t, 6.9, 7.45, 0.2);
    for foot in [0, 1] {
        let beat = (PI * (1.9 * t + 0.5 * foot as f64)).sin().max(0.0);
        pose.feet[foot].y += 9.0 * calm * beat;
        pose.feet[foot].x -= 5.0 * calm * beat;
    }
    pose
}

fn secretly(t: f64) -> Pose {
    /// Seen? Down, and not a breath.
    #[rustfmt::skip]
    const LOW: &[(f64, f64, Ease)] = &[(0.05, 0.0, Both), (0.3, 0.45, Both), (0.8, 0.45, Both), (0.95, 1.0, Both),
        (1.2, 1.0, Both), (1.55, 0.35, Both), (2.1, 0.35, Both), (2.2, 1.0, In), (2.9, 1.0, Both),
        (3.6, 0.2, Both), (4.2, 0.0, Both), (5.3, 0.0, Both), (5.4, 1.0, In),
        (6.2, 1.0, Both), (6.5, 0.6, Both), (7.0, 0.6, Both), (7.2, 0.45, Both),
        (7.7, 0.45, Both), (7.95, 0.0, Both)];
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        x: &[(0.15, 0.0, Both), (0.85, IN, Both), (7.15, IN, Both), (7.85, 0.0, Both)],
        sq: &[(0.1, 1.0, Both), (0.5, 0.84, Both), (0.9, 0.84, Both), (1.5, 0.95, Both),
            (2.1, 0.95, Both), (2.2, 0.76, In), (2.36, 0.82, Both), (2.9, 0.82, Both),
            (3.6, 1.02, Both), (4.3, 1.1, Both), (5.2, 1.1, Both), (5.29, 1.14, Both),
            (5.4, 0.74, In), (5.56, 0.82, Both), (6.2, 0.82, Both), (6.5, 0.9, Both),
            (7.4, 0.9, Both), (7.8, 1.0, Both)],
        lean: &[(0.1, 0.0, Both), (0.5, 0.05, Both), (1.5, 0.1, Both), (2.1, 0.1, Both),
            (2.2, 0.0, Both), (2.9, 0.0, Both), (3.6, 0.1, Both), (4.6, 0.18, Both),
            (5.2, 0.18, Both), (5.4, 0.0, Both), (6.5, 0.06, Both), (7.4, 0.06, Both),
            (7.8, 0.0, Both)],
        up: [
            &[(0.1, 0.0, Both), (0.5, -5.0, Both), (3.6, -4.0, Both), (4.2, 2.0, Both),
                (5.25, 2.0, Both), (5.32, 12.0, Out), (5.42, -6.0, In), (7.4, -5.0, Both),
                (7.8, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.5, -5.0, Both), (3.6, -4.0, Both), (4.2, 2.0, Both),
                (5.25, 2.0, Both), (5.32, 12.0, Out), (5.42, -6.0, In), (7.4, -5.0, Both),
                (7.8, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 4.0, Both), (0.6, 4.0, Both), (0.7, -5.0, Both),
                (0.9, -5.0, Both), (1.0, 5.0, Both), (2.0, 5.0, Both), (2.08, -5.0, Both),
                (2.4, -5.0, Both), (2.5, 5.0, Both), (2.7, 5.0, Both), (2.8, 0.0, Both),
                (3.2, 5.0, Both), (5.16, 5.0, Both), (5.24, -6.0, Out), (5.7, -6.0, Both),
                (5.8, 6.0, Both), (6.1, 6.0, Both), (6.2, 5.0, Both), (7.4, 5.0, Both),
                (7.6, 0.0, Both)],
            &[(0.9, 0.0, Both), (1.0, 3.0, Both), (2.0, 3.0, Both), (2.08, 0.0, Both),
                (3.1, 0.0, Both), (3.2, 3.0, Both), (5.16, 4.0, Both), (5.24, 0.0, Both),
                (6.2, 0.0, Both), (6.3, 3.0, Both), (7.4, 3.0, Both), (7.6, 0.0, Both)],
        ],
        open: &[(3.8, 1.0, Both), (4.4, 1.25, Both), (5.6, 1.35, Both), (6.1, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.55, Flat, Flat), (1.0, Dot, Dot), (2.3, Flat, Flat),
            (3.1, Dot, Dot), (4.5, Happy, Happy), (5.16, Dot, Dot), (6.4, Dot, Dot)],
        blinks: &[1.75, 3.7, 6.9],
        breath: &[(0.4, 1.0, Both), (0.5, 0.2, Both), (7.4, 0.2, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // It gets carried away: laughs out loud, and hears itself.
    laugh(&mut act, t, 4.5, 5.16);
    // On tiptoe there and back.
    act.steps(&[(0.15, 0.85), (7.15, 7.85)]);
    let mut pose = act.pose();
    let low = sample(t, LOW);
    pose.y = pose.y.max(0.0) * (1.0 - low) - 12.0 * low;
    // On the tips of its toes for the best part.
    pose.y += 3.0 * hold(t, 4.0, 5.3, 0.25);
    pose
}

/// How far down on its belly.
fn lying(t: f64, from: f64, to: f64) -> f64 {
    sample(t, &[(from, 0.0, Both), (from + 0.22, 1.0, In)]) * (1.0 - part(t, to, to + 0.3).powi(2))
}

fn laugh(act: &mut Act, t: f64, from: f64, to: f64) {
    let on = hold(t, from, to, 0.15);
    let beat = (TAU * (t - from) / 0.19).sin();
    act.sq += 0.05 * on * beat;
    act.lean -= 0.05 * on * (1.0 - 0.4 * beat);
}
