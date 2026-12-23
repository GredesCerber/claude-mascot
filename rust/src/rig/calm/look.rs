//! Looking around: curious, the eyes first and the body after them; like a
//! sailor in the crow's nest; and like somebody who feels watched. A short
//! glance of the engine has its own three rhythms. Whatever the pet already
//! looks at (`Pet::gaze`) comes first: the acting makes room for it.
use super::*;

use Mood::{Dot, Flat};

pub(super) const LOOK: Calm = Calm {
    action: Action::Look,
    odds: [&[4, 3, 2], &[4, 2, 4], &[3, 4, 3], &[2, 4, 4]],
    length: 2.0,
    pose,
    ..Calm::BARE
};

fn pose(p: &Pet, way: usize, t: f64) -> Pose {
    let axis = |v: f64| if v.is_finite() { v } else { 0.0 };
    let gaze = (axis(p.gaze.x) * crate::rig::facing(p), axis(p.gaze.y));
    let free = 1.0 - (gaze.0.hypot(gaze.1) / 0.35).min(1.0);
    let given = p.state_duration;
    let (mut pose, on) = if given > 0.1 && given < 1.4 {
        glance(way, p.state_time, given, free)
    } else {
        let act = match way {
            1 => sailor(t),
            2 => watched(t),
            _ => curious(t),
        };
        let mut pose = act.pose();
        // With something to look at only the manner stays.
        pose.look.x *= free;
        pose.look.y *= free;
        pose.lean *= 0.3 + 0.7 * free;
        pose.x *= 0.3 + 0.7 * free;
        (pose, hold(t, 0.05, 1.95, 0.25))
    };
    // The body goes after the eyes, and bends over whatever lies below.
    let busy = on * (1.0 - free);
    pose.lean += busy * (0.09 * gaze.0 + 0.05 * gaze.1.max(0.0) * gaze.0.signum());
    pose.x += busy * 4.0 * gaze.0;
    pose.sq -= busy * 0.07 * gaze.1;
    pose
}

/// One look within `d` seconds.
fn glance(way: usize, t: f64, d: f64, free: f64) -> (Pose, f64) {
    let ramp = (0.3 * d).min(0.15);
    let eyes = hold(t, 0.0, d - 0.02, ramp);
    let body = hold(t, 0.12 * d, d, 1.5 * ramp);
    let mut act = Act::at(
        t,
        &Tracks {
            end: d,
            ..Tracks::REST
        },
    );
    act.breath = 0.0;
    let mut side = 1.0;
    match way {
        // Looks, looks back, wait: what was that?
        1 => {
            let again = hold(t, 0.46 * d, d - 0.02, 0.6 * ramp);
            let first = hold(t, 0.0, 0.46 * d, 0.6 * ramp);
            act.look.x = 5.0 * first + 6.0 * again;
            act.open += 0.35 * again * f64::from(d > 0.7);
            act.sq += 0.07 * again;
            act.lean = -0.03 * first + 0.09 * again;
        }
        // Over the shoulder.
        2 => {
            side = -1.0;
            act.look.x = 6.0 * eyes;
            act.lean = 0.1 * body;
            act.shake = 3.0 * body;
            act.sq += 0.03 * body;
        }
        _ => {
            act.look.x = 5.0 * eyes;
            act.lean = 0.07 * body;
            act.shake = 3.5 * body;
            act.up[1] = 4.0 * body;
        }
    }
    act.look.x *= side * free;
    act.lean *= side * free;
    act.shake *= side * free;
    (act.pose(), eyes)
}

fn curious(t: f64) -> Act {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.1, 1.0, Both), (0.22, 0.96, Both), (0.42, 1.04, Both), (0.7, 1.03, Both),
            (0.84, 0.93, Both), (1.04, 1.04, Both), (1.34, 1.03, Both), (1.5, 0.95, Both),
            (1.72, 1.01, Both), (1.9, 1.0, Both)],
        lean: &[(0.14, 0.0, Both), (0.42, 0.13, Both), (0.7, 0.12, Both), (1.02, -0.14, Both),
            (1.36, -0.13, Both), (1.64, 0.02, Both), (1.86, 0.0, Both)],
        up: [
            &[(0.2, 0.0, Both), (0.45, 4.0, Both), (0.78, 2.0, Both), (1.04, 10.0, Both),
                (1.36, 9.0, Both), (1.66, -1.0, Both), (1.9, 0.0, Both)],
            &[(0.2, 0.0, Both), (0.46, 10.0, Both), (0.72, 9.0, Both), (1.04, 2.0, Both),
                (1.36, 3.0, Both), (1.66, -1.0, Both), (1.9, 0.0, Both)],
        ],
        look: [
            &[(0.03, 0.0, Both), (0.13, 6.0, Both), (0.68, 6.0, Both), (0.8, -6.0, Both),
                (1.34, -6.0, Both), (1.46, 0.0, Both)],
            &[(0.03, 0.0, Both), (0.13, -1.0, Both), (0.68, 0.0, Both), (0.8, -2.0, Both),
                (1.34, -2.0, Both), (1.5, 0.0, Both)],
        ],
        blinks: &[0.74, 1.62],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    act.shake = 28.0 * act.lean;
    // On the side it leaves the feet come up a little.
    act.feet[0] = 2.5 * hold(t, 0.24, 0.72, 0.14);
    act.feet[3] = 2.5 * hold(t, 0.88, 1.38, 0.14);
    act
}

fn sailor(t: f64) -> Act {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.0, 1.0, Both), (0.14, 0.92, Both), (0.34, 1.1, Over), (1.2, 1.1, Both),
            (1.3, 1.15, Out), (1.44, 1.1, Both), (1.56, 0.93, Both), (1.7, 1.02, Both),
            (1.9, 1.0, Both)],
        lean: &[(0.14, 0.0, Both), (0.34, -0.09, Both), (0.5, -0.09, Both), (1.16, 0.09, Both),
            (1.3, 0.13, Both), (1.46, 0.1, Both), (1.62, -0.05, Both), (1.88, 0.0, Both)],
        // The hand over the eyes, then both say: nothing.
        up: [
            &[(0.14, 0.0, Both), (0.34, -4.0, Both), (1.44, -4.0, Both), (1.62, 10.0, Over),
                (1.76, 9.0, Both), (1.94, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.14, -4.0, Both), (0.34, 17.0, Both), (1.42, 17.0, Both),
                (1.6, 10.0, Both), (1.76, 9.0, Both), (1.94, 0.0, Both)],
        ],
        out: [
            &[(1.44, 0.0, Both), (1.62, 5.0, Over), (1.76, 5.0, Both), (1.94, 0.0, Both)],
            &[(1.44, 0.0, Both), (1.62, 5.0, Over), (1.76, 5.0, Both), (1.94, 0.0, Both)],
        ],
        over: [
            &[],
            &[(0.12, 0.0, Both), (0.34, 19.0, Both), (1.42, 19.0, Both), (1.56, 0.0, Both)],
        ],
        // In jumps, as eyes do.
        look: [
            &[(0.12, 0.0, Both), (0.24, -6.0, Both), (0.5, -6.0, Both), (0.56, -2.0, Both),
                (0.76, -2.0, Both), (0.82, 2.0, Both), (1.02, 2.0, Both), (1.08, 6.0, Both),
                (1.46, 6.0, Both), (1.58, 0.0, Both)],
            &[],
        ],
        open: &[(1.2, 1.0, Both), (1.28, 1.3, Out), (1.44, 1.2, Both), (1.54, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (1.56, Flat, Flat), (1.8, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    act.shake = 22.0 * act.lean;
    act
}

fn watched(t: f64) -> Act {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: 2.0,
        sq: &[(0.05, 1.0, Both), (0.3, 0.91, Both), (1.12, 0.91, Both), (1.2, 1.12, Out),
            (1.3, 1.06, Both), (1.52, 1.06, Both), (1.66, 0.88, Both), (1.82, 0.97, Both),
            (1.95, 1.0, Both)],
        lean: &[(1.1, 0.0, Both), (1.19, -0.18, Out), (1.52, -0.17, Both), (1.7, 0.03, Both),
            (1.9, 0.0, Both)],
        up: [
            &[(0.05, 0.0, Both), (0.3, -3.0, Both), (1.12, -3.0, Both), (1.2, 12.0, Out),
                (1.52, 10.0, Both), (1.7, -5.0, Both), (1.92, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.3, -3.0, Both), (1.12, -3.0, Both), (1.2, 12.0, Out),
                (1.52, 10.0, Both), (1.7, -5.0, Both), (1.92, 0.0, Both)],
        ],
        look: [
            &[(0.12, 0.0, Both), (0.34, -6.0, Both), (0.6, -6.0, Both), (0.84, 6.0, Both),
                (1.06, 6.0, Both), (1.16, -6.0, Out), (1.54, -6.0, Both), (1.7, 0.0, Both)],
            &[(1.54, 0.0, Both), (1.68, 2.0, Both), (1.86, 0.0, Both)],
        ],
        open: &[(1.1, 1.0, Both), (1.16, 1.35, Out), (1.54, 1.3, Both), (1.66, 0.0, Both),
            (1.78, 0.0, Both), (1.88, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.14, Flat, Flat), (1.1, Dot, Dot)],
        // Not a sound.
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    act.shake = 26.0 * act.lean + 0.8 * hold(t, 1.2, 1.54, 0.05) * (t * 74.0).sin();
    act
}
