//! Being petted: melting away under the hand, jumping for joy, or scratched on
//! just the right spot, so that a hind leg starts to drum by itself.
use super::*;
use std::f64::consts::{PI, TAU};

use Mood::{Dot, Happy};

pub(super) const HAPPY: Calm = Calm {
    action: Action::Happy,
    odds: [&[4, 2, 3], &[2, 5, 3], &[5, 1, 3], &[2, 3, 4]],
    length: END,
    pose: |_, way, t| match way {
        1 => jump(t),
        2 => drum(t),
        _ => melt(t),
    },
    ..Calm::BARE
};

const END: f64 = 1.1;

fn warm(act: &Act, t: f64) -> Pose {
    let mut pose = act.pose();
    pose.cheeks = hold(t, 0.0, END, 0.16);
    pose
}

fn melt(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.1, 1.06, Out), (0.4, 0.88, Both), (0.86, 0.87, Both),
            (1.0, 1.02, Both), (1.08, 1.0, Both)],
        lean: &[(0.08, 0.0, Both), (0.34, 0.16, Both), (0.5, 0.15, Both), (0.78, -0.13, Both),
            (0.9, -0.1, Both), (1.05, 0.0, Both)],
        crouch: &[(0.12, 0.0, Both), (0.42, 2.0, Both), (0.86, 2.0, Both), (1.02, 0.0, Both)],
        up: [
            &[(0.08, 0.0, Both), (0.34, -3.0, Both), (0.88, -3.0, Both), (1.05, 0.0, Both)],
            &[(0.08, 0.0, Both), (0.34, -3.0, Both), (0.88, -3.0, Both), (1.05, 0.0, Both)],
        ],
        over: [
            &[(0.1, 0.0, Both), (0.34, 15.0, Both), (0.86, 15.0, Both), (1.02, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.34, 15.0, Both), (0.86, 15.0, Both), (1.02, 0.0, Both)],
        ],
        look: [&[], &[(0.0, 0.0, Both), (0.1, -3.0, Both), (0.9, -2.0, Both), (1.05, 0.0, Both)]],
        mood: &[(0.0, Dot, Dot), (0.07, Happy, Happy), (1.04, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // It purrs.
    act.shake = 12.0 * act.lean + 0.7 * hold(t, 0.2, 0.95, 0.12) * (t * 120.0).sin();
    warm(&act, t)
}

fn jump(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.09, 0.8, Both), (0.16, 1.15, Out), (0.34, 1.02, Both),
            (0.43, 0.78, Out), (0.51, 1.16, Out), (0.72, 1.03, Both), (0.82, 0.76, Out),
            (0.95, 1.06, Both), (1.06, 1.0, Both)],
        lean: &[(0.1, 0.0, Both), (0.25, 0.08, Both), (0.42, 0.0, Both), (0.6, -0.09, Both),
            (0.8, 0.0, Both)],
        up: [
            &[(0.0, 0.0, Both), (0.09, -8.0, Both), (0.2, 21.0, Out), (0.36, 14.0, Both),
                (0.43, 6.0, Both), (0.55, 24.0, Out), (0.76, 14.0, Both), (0.88, -5.0, Both),
                (1.06, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.09, -8.0, Both), (0.2, 21.0, Out), (0.36, 14.0, Both),
                (0.43, 6.0, Both), (0.55, 24.0, Out), (0.76, 14.0, Both), (0.88, -5.0, Both),
                (1.06, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.12, Happy, Happy), (1.04, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.12, 0.4, 13.0), (0.47, 0.79, 18.0)]);
    warm(&act, t)
}

fn drum(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.12, 1.06, Out), (0.28, 0.95, Both), (0.9, 0.95, Both),
            (1.05, 1.0, Both)],
        lean: &[(0.05, 0.0, Both), (0.26, 0.14, Both), (0.86, 0.13, Both), (1.05, 0.0, Both)],
        up: [
            &[(0.05, 0.0, Both), (0.26, 7.0, Both), (0.86, 6.0, Both), (1.05, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.26, -6.0, Both), (0.86, -6.0, Both), (1.05, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 4.0, Both), (0.9, 3.0, Both), (1.05, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.1, -3.0, Both), (0.9, -2.0, Both), (1.05, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.1, Happy, Happy), (1.02, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    let on = hold(t, 0.2, 1.0, 0.14);
    // Faster and faster, then the hand is gone.
    let beat = TAU * (6.0 * (t - 0.2) + 2.0 * (t - 0.2).powi(2));
    let kick = on * (0.5 - 0.5 * beat.cos());
    act.feet[0] = 11.0 * kick;
    act.shake = 3.0 * on + 1.2 * on * beat.sin();
    act.sq += 0.018 * on * beat.sin();
    act.up[0] += 2.0 * on * (beat + PI / 2.0).sin();
    let mut pose = warm(&act, t);
    pose.feet[0].x -= 7.0 * kick;
    pose
}
