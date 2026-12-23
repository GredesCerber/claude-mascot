//! Three stretches: up to the ceiling, long like a cat, and the neck, which
//! cracks a little louder than expected.
use super::*;
use crate::rig::keys::sample;
use crate::rig::scenes::paint::life;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::In;
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const STRETCH: Calm = Calm {
    action: Action::Stretch,
    odds: [&[3, 3, 2], &[3, 5, 1], &[3, 2, 4], &[2, 4, 3]],
    length: END,
    pose: |_, way, t| match way {
        1 => cat(t),
        2 => neck(t),
        _ => ceiling(t),
    },
    front: |stage, way| {
        if way == 2 {
            cracks(stage);
        }
    },
    ..Calm::BARE
};

const END: f64 = 2.5;

fn ceiling(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.32, 0.86, Both), (0.85, 1.24, Both), (1.05, 1.26, Both),
            (1.6, 1.24, Both), (1.74, 0.82, In), (1.9, 0.97, Both), (2.04, 0.94, Both),
            (2.3, 1.0, Both)],
        lean: &[(0.8, 0.0, Both), (1.08, -0.13, Both), (1.2, -0.13, Both), (1.46, 0.13, Both),
            (1.56, 0.12, Both), (1.7, 0.0, Both)],
        up: [
            &[(0.0, 0.0, Both), (0.3, -8.0, Both), (0.78, 24.0, Both), (1.6, 27.0, Both),
                (1.78, -10.0, In), (1.92, -5.0, Both), (2.3, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.34, -8.0, Both), (0.86, 24.0, Both), (1.6, 28.0, Both),
                (1.78, -10.0, In), (1.92, -5.0, Both), (2.3, 0.0, Both)],
        ],
        out: [
            &[(0.0, 0.0, Both), (0.3, 2.0, Both), (0.8, -2.0, Both), (1.6, -2.0, Both),
                (1.74, 4.0, Both), (2.1, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.34, 2.0, Both), (0.84, -2.0, Both), (1.6, -2.0, Both),
                (1.74, 4.0, Both), (2.1, 0.0, Both)],
        ],
        look: [
            &[(0.8, 0.0, Both), (1.05, -3.0, Both), (1.46, 3.0, Both), (1.7, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.3, 3.0, Both), (0.7, -4.0, Both), (1.6, -4.0, Both),
                (1.76, 3.0, Both), (2.2, 0.0, Both)],
        ],
        open: &[(0.05, 1.0, Both), (0.35, 0.5, Both), (0.7, 0.5, Both), (1.66, 0.4, Both),
            (2.0, 0.6, Both), (2.24, 1.15, Out), (2.45, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.76, Squeeze, Squeeze), (1.68, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    let strain = hold(t, 0.86, 1.62, 0.12);
    act.shake = 0.8 * strain * (t * 58.0).sin();
    // On the tips of the toes: the legs get longer as well.
    let tips = 3.5 * strain;
    // Then everything is shaken into place.
    let shake = hold(t, 1.94, 2.32, 0.1);
    act.lean += 0.07 * shake * (TAU * (t - 1.94) / 0.15).sin();
    act.up[0] += 5.0 * shake * (TAU * (t - 1.94) / 0.15).sin();
    act.up[1] -= 5.0 * shake * (TAU * (t - 1.94) / 0.15).sin();
    let mut pose = act.pose();
    pose.y += tips;
    // Sideways the whole body bends, not only the head.
    pose.skew = -0.9 * act.lean * strain;
    pose
}

fn cat(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.4, 0.92, Both), (0.6, 0.86, Both), (1.18, 0.84, Both),
            (1.5, 1.08, Both), (1.95, 1.08, Both), (2.1, 0.95, Both), (2.3, 1.0, Both)],
        lean: &[(0.1, 0.0, Both), (0.55, 0.36, Both), (0.8, 0.41, Both), (1.18, 0.4, Both),
            (1.5, -0.2, Both), (1.95, -0.2, Both), (2.12, 0.03, Both), (2.3, 0.0, Both)],
        up: [
            &[(0.2, 0.0, Both), (0.6, -2.0, Both), (1.18, -2.0, Both), (1.5, -7.0, Both),
                (1.95, -6.0, Both), (2.2, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.32, 6.0, Both), (0.56, -9.0, Both), (1.18, -9.0, Both),
                (1.46, 2.0, Both), (1.95, 0.0, Both)],
        ],
        out: [
            &[],
            &[(0.2, 0.0, Both), (0.56, 6.0, Both), (1.18, 6.0, Both), (1.4, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 4.0, Both), (1.2, 5.0, Both), (1.5, 2.0, Both),
                (2.2, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.1, 3.0, Both), (1.18, 2.0, Both), (1.45, -4.0, Both),
                (1.95, -4.0, Both), (2.2, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.62, Happy, Happy), (1.3, Dot, Dot), (1.5, Squeeze, Squeeze),
            (2.0, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // The other end is up and enjoys itself.
    let wag = hold(t, 0.68, 1.2, 0.12);
    act.shake = 2.4 * wag * (TAU * (t - 0.68) / 0.17).sin();
    let mut pose = act.pose();
    pose.y -= sample(
        t,
        &[
            (0.1, 0.0, Both),
            (0.6, 1.5, Both),
            (1.18, 1.5, Both),
            (1.5, 0.0, Both),
        ],
    );
    // The front paws go ahead one after the other and come back so.
    let step = |foot: usize, from: f64, to: f64, far: f64, pose: &mut Pose| {
        let there = part(t, from, from + 0.2);
        let back = part(t, to, to + 0.2);
        pose.feet[foot].x += far * (ease(there) - ease(back));
        pose.feet[foot].y += 4.0 * ((PI * there).sin().max(0.0) + (PI * back).sin().max(0.0));
    };
    step(3, 0.12, 1.24, 11.0, &mut pose);
    step(2, 0.26, 1.34, 11.0, &mut pose);
    // Then a hind leg: far out, and it shivers.
    let out = hold(t, 1.42, 2.04, 0.18);
    pose.feet[0].x -= 9.0 * out;
    pose.feet[0].y += out * (7.0 + 1.6 * (t * 64.0).sin());
    pose
}

/// To one side, crack; to the other side, CRACK.
const CRACKS: [f64; 2] = [0.62, 1.34];

fn neck(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.2, 0.96, Both), (0.6, 0.98, Both), (0.64, 0.92, Out),
            (0.8, 1.0, Both), (1.3, 0.98, Both), (1.37, 1.13, Out), (1.6, 1.08, Both),
            (1.86, 0.9, Both), (2.1, 0.94, Both), (2.34, 1.0, Both)],
        lean: &[(0.05, 0.0, Both), (0.52, 0.15, Both), (0.62, 0.17, Both), (0.65, 0.25, Out),
            (0.8, 0.22, Both), (1.2, -0.15, Both), (1.34, -0.17, Both), (1.37, -0.27, Out),
            (1.64, -0.23, Both), (1.9, 0.0, Both)],
        up: [
            &[(0.05, 0.0, Both), (0.4, -4.0, Both), (1.32, -4.0, Both), (1.38, 9.0, Out),
                (1.64, 7.0, Both), (1.9, -5.0, Both), (2.3, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.4, -4.0, Both), (1.32, -4.0, Both), (1.38, 9.0, Out),
                (1.64, 7.0, Both), (1.9, -5.0, Both), (2.3, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.2, 4.0, Both), (0.8, 4.0, Both), (1.0, -4.0, Both),
                (1.34, -4.0, Both), (1.4, 0.0, Both), (1.52, 0.0, Both), (1.58, 5.0, Both),
                (1.72, 5.0, Both), (1.84, 0.0, Both)],
            &[(1.34, 0.0, Both), (1.4, -2.0, Both), (1.7, 0.0, Both)],
        ],
        open: &[(1.33, 1.0, Both), (1.38, 1.35, Out), (1.74, 1.3, Both), (1.86, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.24, Flat, Flat), (0.62, Squeeze, Squeeze), (0.86, Flat, Flat),
            (1.34, Dot, Dot), (1.88, Happy, Happy), (2.32, Dot, Dot)],
        breath: &[(0.0, 0.0, Both), (1.7, 0.0, Both), (2.0, 1.0, Both)],
        ..Tracks::REST
    };
    let act = Act::at(t, &ACT);
    let mut pose = act.pose();
    // The head tips over, the hips stay.
    pose.skew = 0.8 * act.lean;
    // Shoulders: up, back and down.
    let roll = part(t, 1.9, 2.3);
    for (side, hand) in pose.hands.iter_mut().enumerate() {
        let turn = TAU * roll + side as f64 * 0.5;
        hand.y += 5.0 * (turn.sin()) * bump(roll, 0.0, 1.0);
        hand.x += 2.0 * turn.cos() * bump(roll, 0.0, 1.0);
    }
    pose
}

/// Three strokes where it cracked; the second time it is louder.
fn cracks(stage: &mut Stage<'_, '_>) {
    for (k, at) in CRACKS.into_iter().enumerate() {
        let Some(u) = life(stage.t, at, 0.2 + 0.08 * k as f64) else {
            continue;
        };
        let loud = 1.0 + 0.7 * k as f64;
        let side = if k == 0 { -1.0 } else { 1.0 };
        let head = stage.head();
        let from = Vec2::new(head.x + side * 26.0, head.y + 2.0);
        for (dx, dy) in [(0.15, -1.0), (0.75, -0.75), (1.0, -0.12)] {
            let on = |r: f64| Vec2::new(from.x + side * dx * r, from.y + dy * r);
            let near = 5.0 + 9.0 * Ease::Out.at(u) * loud;
            let long = 6.0 * loud * (1.0 - u);
            stage.brush.line(on(near), on(near + long), 2, 0x8A7F72);
        }
    }
}
