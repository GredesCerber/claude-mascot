//! Three ways to say hello: like to an old friend; from behind its own hands;
//! and like somebody who has been waiting for this all day.
use super::*;
use std::f64::consts::TAU;

use Mood::{Dot, Happy, Squeeze};

pub(super) const WAVE: Calm = Calm {
    action: Action::Wave,
    odds: [&[5, 2, 2], &[3, 1, 5], &[4, 5, 1], &[3, 2, 4]],
    length: 2.0,
    pose: |_, way, t| match way {
        1 => shy(t),
        2 => excited(t),
        _ => friendly(t),
    },
    ..Calm::BARE
};

/// The whole body is behind the hand: it winds up, swings against it and
/// comes to rest after it.
fn friendly(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.0, 1.0, Both), (0.2, 0.88, Both), (0.42, 1.12, Over), (0.6, 1.06, Both),
            (1.34, 1.06, Both), (1.5, 0.92, Both), (1.64, 1.03, Both), (1.8, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.2, 0.08, Both), (0.44, -0.1, Over), (1.32, -0.08, Both),
            (1.52, 0.07, Both), (1.7, -0.01, Both), (1.85, 0.0, Both)],
        up: [
            &[(0.05, 0.0, Both), (0.22, 5.0, Both), (0.46, -5.0, Both), (1.36, -4.0, Both),
                (1.56, 4.0, Both), (1.8, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.2, -8.0, Both), (0.42, 26.0, Over), (1.34, 24.0, Both),
                (1.54, -6.0, Both), (1.68, 2.0, Both), (1.82, 0.0, Both)],
        ],
        out: [
            &[(0.2, 0.0, Both), (0.46, 3.0, Both), (1.36, 2.0, Both), (1.6, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.2, -2.0, Both), (0.42, 3.0, Both), (1.34, 3.0, Both),
                (1.6, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 5.0, Both), (1.4, 5.0, Both), (1.6, 0.0, Both)],
            &[(0.16, 0.0, Both), (0.3, -3.0, Both), (1.3, -2.0, Both), (1.5, 0.0, Both)],
        ],
        open: &[(0.1, 1.0, Both), (0.24, 1.25, Both), (0.5, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.52, Happy, Happy), (1.62, Dot, Dot)],
        blinks: &[1.8],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    let on = hold(t, 0.44, 1.36, 0.14);
    let swing = |t: f64| on * (TAU * (t - 0.46) / 0.29).sin();
    act.out[1] += 5.0 * swing(t);
    act.up[1] -= 5.0 * swing(t).abs();
    act.lean -= 0.045 * swing(t - 0.04);
    act.shake = -2.2 * swing(t - 0.04) - 2.0 * on;
    act.up[0] -= 2.5 * swing(t - 0.08);
    let mut pose = act.pose();
    pose.skew = 0.05 * swing(t - 0.02);
    pose
}

/// Wants to, does not dare, does it after all, and is glad when it is over.
fn shy(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.05, 1.0, Both), (0.14, 1.05, Out), (0.4, 0.87, Both), (0.78, 0.88, Both),
            (0.96, 0.94, Both), (1.4, 0.95, Both), (1.52, 0.83, Out), (1.76, 0.92, Both),
            (1.94, 1.0, Both)],
        lean: &[(0.1, 0.0, Both), (0.38, -0.15, Both), (0.76, -0.15, Both), (0.96, -0.05, Both),
            (1.4, -0.05, Both), (1.54, -0.17, Out), (1.75, -0.1, Both), (1.95, 0.0, Both)],
        up: [
            &[(0.1, 0.0, Both), (0.36, 1.0, Both), (1.7, 1.0, Both), (1.9, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.34, 5.0, Both), (0.82, 5.0, Both), (0.98, 7.0, Both),
                (1.38, 7.0, Both), (1.52, 6.0, Both), (1.72, 3.0, Both), (1.92, 0.0, Both)],
        ],
        over: [
            &[(0.14, 0.0, Both), (0.36, 17.0, Both), (1.66, 17.0, Both), (1.86, 0.0, Both)],
            &[(0.14, 0.0, Both), (0.34, 22.0, Both), (0.82, 22.0, Both), (0.94, 0.0, Both),
                (1.4, 0.0, Both), (1.52, 22.0, Out), (1.68, 20.0, Both), (1.86, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.08, 5.0, Both), (0.18, 5.0, Both), (0.32, -6.0, Both),
                (0.66, -6.0, Both), (0.78, 6.0, Both), (1.4, 6.0, Both), (1.5, -6.0, Both),
                (1.72, -4.0, Both), (1.9, 0.0, Both)],
            &[(0.2, 0.0, Both), (0.34, 3.0, Both), (0.66, 3.0, Both), (0.78, 0.0, Both),
                (1.4, 0.0, Both), (1.52, 3.0, Both), (1.72, 2.0, Both), (1.9, 0.0, Both)],
        ],
        open: &[(0.02, 1.0, Both), (0.12, 1.3, Out), (0.34, 0.8, Both), (0.68, 0.8, Both),
            (0.84, 1.1, Both), (1.4, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (1.46, Squeeze, Squeeze), (1.74, Dot, Dot)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // Two flicks of the wrist, nobody must see them.
    let on = hold(t, 0.94, 1.4, 0.1);
    let flick = on * (TAU * (t - 0.94) / 0.22).sin();
    act.out[1] += 4.0 * flick;
    act.up[1] += 2.5 * flick;
    if (0.36..0.72).contains(&t) {
        act.shake = 0.7 * (t * 55.0).sin();
    }
    let mut pose = act.pose();
    pose.cheeks = hold(t, 0.2, 1.9, 0.25);
    pose
}

/// Both hands, both feet.
fn excited(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.0, 1.0, Both), (0.14, 0.78, Both), (0.22, 1.16, Out), (0.4, 1.04, Both),
            (0.49, 0.8, Out), (0.57, 1.15, Out), (0.76, 1.04, Both), (0.85, 0.79, Out),
            (0.93, 1.16, Out), (1.14, 1.04, Both), (1.23, 0.72, Out), (1.38, 1.08, Both),
            (1.6, 1.03, Both), (1.72, 0.95, Both), (1.88, 1.0, Both)],
        spread: &[(1.14, 0.0, Both), (1.2, 5.0, Out)],
        look: [
            &[(0.0, 0.0, Both), (0.08, 4.0, Both), (1.5, 4.0, Both), (1.75, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.1, 2.0, Both), (0.24, -3.0, Both), (1.5, -2.0, Both),
                (1.75, 0.0, Both)],
        ],
        open: &[(0.0, 1.0, Both), (0.1, 1.35, Both), (0.8, 1.3, Both), (1.0, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.86, Happy, Happy), (1.76, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.18, 0.46, 13.0), (0.53, 0.82, 16.0), (0.89, 1.2, 19.0)]);
    let on = hold(t, 0.1, 1.66, 0.14);
    for side in [0, 1] {
        // Against each other, and all the way up.
        let beat = TAU * (t - 0.2) / 0.18 + side as f64 * 2.6;
        act.up[side] += on * (20.0 + 5.0 * beat.sin());
        act.out[side] += on * (2.0 + 3.5 * beat.cos());
    }
    act.up[0] -= 7.0 * hold(t, 0.0, 0.2, 0.09);
    act.up[1] -= 7.0 * hold(t, 0.0, 0.2, 0.09);
    // The body goes from side to side with the hops.
    act.lean += 0.09 * hold(t, 0.2, 1.5, 0.14) * (TAU * (t - 0.36) / 0.72).cos();
    let mut pose = act.pose();
    gather(&mut pose, (t, 2.0), 1.68, 5.0);
    pose.cheeks = hold(t, 0.8, 1.85, 0.2);
    pose
}
