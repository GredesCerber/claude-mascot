//! High five. Whatever the way, two palms meet once at `meeting`, edge to edge,
//! and the weight of both goes into it.
//!
//! Three ways: clean; past each other first and then very carefully; and with
//! so much heart that the partner goes for a spin.
use super::super::paint::life;
use super::*;
use std::f64::consts::{PI, TAU};

use Ease::In;
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

const CLEAN: usize = 0;
const MISS: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::HighFive,
    pose,
    behind,
    front,
    ..Duet::BARE
};

/// Height of the palms over the floor.
const HIGH_FIVE: f64 = 61.5;
/// From the first touch until the hands part, per way.
pub(super) const TOUCH: [(f64, f64); WAYS] = [(HIT, OFF), (1.417, 1.52), (HIT, OFF)];
const HIT: f64 = 8.0 / 12.0;
const OFF: f64 = 9.0 / 12.0;

#[rustfmt::skip]
const CLEANLY: [Tracks; 2] = [
    Tracks {
        end: 2.0,
        sq: &[(0.1, 1.0, Both), (0.3, 0.95, Both), (0.56, 0.9, Both), (HIT, 1.07, In),
            (0.8, 0.88, Out), (1.05, 1.06, Both), (1.3, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.4, 0.03, Both), (0.56, -0.13, Both), (HIT, 0.13, In),
            (OFF, 0.12, Both), (0.92, -0.12, Out), (1.3, 0.03, Both), (1.6, 0.0, Both)],
        up: [
            &[(0.3, 0.0, Both), (0.56, 9.75, Both), (HIT, -3.75, In), (0.95, 18.75, Out),
                (1.5, 0.0, Both)],
            &[],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (1.75, 7.0, Both), (1.93, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.25, -3.2, Both), (0.8, -3.6, Both), (1.2, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (HIT, Squeeze, Squeeze), (0.86, Happy, Happy), (1.7, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: 2.0,
        sq: &[(0.1, 1.0, Both), (0.3, 0.95, Both), (0.56, 0.9, Both), (HIT, 1.07, In),
            (0.8, 0.86, Out), (1.05, 1.06, Both), (1.3, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.4, 0.03, Both), (0.56, -0.13, Both), (HIT, 0.13, In),
            (OFF, 0.12, Both), (0.94, -0.15, Out), (1.32, 0.03, Both), (1.6, 0.0, Both)],
        up: [
            &[(0.3, 0.0, Both), (0.56, 9.75, Both), (HIT, -3.75, In), (0.97, 21.0, Out),
                (1.5, 0.0, Both)],
            &[],
        ],
        look: [
            &[(0.03, 0.0, Both), (0.12, 7.0, Both), (1.78, 7.0, Both), (1.95, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.25, -3.2, Both), (0.8, -3.6, Both), (1.2, 0.0, Both)],
        ],
        open: &[(0.05, 1.0, Both), (0.14, 1.25, Both), (0.4, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (HIT, Squeeze, Squeeze), (0.9, Happy, Happy), (1.75, Dot, Dot)],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const MISSED: [Tracks; 2] = [
    Tracks {
        end: 2.0,
        sq: &[(0.3, 1.0, Both), (0.56, 0.9, Both), (0.7, 1.1, Both), (0.84, 0.85, Both),
            (1.05, 1.03, Both), (1.2, 1.0, Both), (1.46, 0.97, Both), (1.56, 1.06, Both),
            (1.75, 1.0, Both)],
        lean: &[(0.3, 0.0, Both), (0.56, -0.15, Both), (0.72, 0.3, In), (0.84, 0.34, Out),
            (1.02, -0.05, Both), (1.2, 0.0, Both), (1.42, 0.04, Both), (1.7, 0.0, Both)],
        feet: [
            &[(0.66, 0.0, Both), (0.78, 9.0, Both), (0.9, 8.0, Both), (1.02, 0.0, Both)],
            &[(0.68, 0.0, Both), (0.8, 6.0, Both), (0.9, 5.0, Both), (1.02, 0.0, Both)],
            &[],
            &[],
        ],
        up: [
            &[(0.5, 0.0, Both), (0.72, 21.75, Both), (0.86, 24.75, Both), (1.1, 0.0, Both)],
            &[],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.7, 7.0, Both), (0.84, 1.4, Both),
                (1.0, 7.0, Both), (1.78, 7.0, Both), (1.95, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.25, -3.6, Both), (0.68, -2.0, Both), (0.8, 4.0, Both),
                (1.0, 0.0, Both), (1.2, -2.8, Both), (1.6, -2.4, Both), (1.8, 0.0, Both)],
        ],
        open: &[(0.72, 1.0, Both), (0.8, 1.35, Both), (1.05, 1.2, Both), (1.2, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.56, Happy, Happy), (0.72, Dot, Dot), (1.22, Flat, Flat),
            (1.46, Happy, Happy), (1.85, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: 2.0,
        sq: &[(0.3, 1.0, Both), (0.56, 0.88, Both), (0.7, 1.06, Both), (0.88, 0.88, Both),
            (1.08, 1.03, Both), (1.2, 1.0, Both), (1.46, 0.97, Both), (1.58, 1.06, Both),
            (1.8, 1.0, Both)],
        lean: &[(0.3, 0.0, Both), (0.56, -0.1, Both), (0.72, 0.2, In), (0.86, 0.24, Both),
            (1.06, -0.05, Both), (1.2, 0.0, Both), (1.42, 0.04, Both), (1.7, 0.0, Both)],
        up: [
            &[(0.5, 0.0, Both), (0.74, 15.75, Both), (0.88, 18.75, Both), (1.12, 0.0, Both)],
            &[],
        ],
        look: [
            &[(0.03, 0.0, Both), (0.12, 7.0, Both), (1.8, 7.0, Both), (1.96, 0.0, Both)],
            &[(0.12, 0.0, Both), (0.25, -2.0, Both), (0.7, -2.0, Both), (0.8, -4.8, Both),
                (0.95, 0.0, Both), (1.2, -2.8, Both), (1.6, -2.4, Both), (1.8, 0.0, Both)],
        ],
        open: &[(0.74, 1.0, Both), (0.84, 1.35, Both), (1.05, 1.2, Both), (1.2, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.56, Squeeze, Squeeze), (0.74, Dot, Dot), (1.26, Flat, Flat),
            (1.5, Happy, Happy), (1.87, Dot, Dot)],
        ..Tracks::REST
    },
];
/// Two turns, then the world goes on turning for a while.
const SPIN: (f64, f64) = (0.75, 1.24);
#[rustfmt::skip]
const HARD: [Tracks; 2] = [
    Tracks {
        end: 2.0,
        sq: &[(0.1, 1.0, Both), (0.54, 0.84, Both), (HIT, 1.14, In), (0.82, 0.9, Out),
            (1.1, 1.05, Both), (1.4, 1.0, Both)],
        lean: &[(0.1, 0.0, Both), (0.56, -0.26, Out), (HIT, 0.26, In), (0.8, 0.22, Both),
            (1.05, -0.06, Both), (1.4, 0.0, Both)],
        spread: &[(0.4, 0.0, Both), (0.56, 5.0, Both), (0.9, 5.0, Both), (1.2, 0.0, Both)],
        feet: [
            &[(0.4, 0.0, Both), (0.5, 8.0, Both), (HIT, 0.0, In)],
            &[],
            &[],
            &[],
        ],
        up: [
            &[(0.2, 0.0, Both), (0.54, -5.25, Both), (HIT, 23.25, In), (0.95, 14.25, Both),
                (1.1, 5.25, Both), (1.5, 0.75, Both), (1.7, 0.0, Both)],
            &[(0.95, 0.0, Both), (1.1, 3.0, Both), (1.56, 3.0, Both), (1.72, 0.0, Both)],
        ],
        over: [
            &[],
            &[(0.95, 0.0, Both), (1.1, 20.0, Both), (1.56, 20.0, Both), (1.72, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (1.8, 7.0, Both), (1.96, 0.0, Both)],
            &[(0.1, 0.0, Both), (0.25, -3.2, Both), (0.8, -2.0, Both), (1.0, -1.0, Both),
                (1.6, -1.0, Both), (1.75, 0.0, Both)],
        ],
        open: &[(0.84, 1.0, Both), (0.92, 1.35, Both), (1.4, 1.3, Both), (1.6, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.3, Angry, Angry), (HIT, Squeeze, Squeeze),
            (0.84, Dot, Dot), (1.66, Happy, Happy), (1.88, Dot, Dot)],
        blinks: &[1.36],
        ..Tracks::REST
    },
    Tracks {
        end: 2.0,
        x: &[(OFF, 0.0, Both), (1.0, -22.0, Out), (1.56, -22.0, Both), (1.9, 0.0, Both)],
        sq: &[(0.2, 1.0, Both), (0.56, 0.92, Both), (HIT, 1.0, Both), (0.72, 0.86, Both),
            (0.86, 1.12, Both), (1.16, 1.08, Both), (1.28, 0.84, Out), (1.42, 1.02, Both),
            (1.54, 1.0, Both)],
        lean: &[(0.4, 0.0, Both), (HIT, 0.08, Both), (0.78, -0.22, Out), (0.96, 0.0, Both)],
        out: [
            &[(0.86, 0.0, Both), (0.94, 3.4, Both), (1.2, 3.4, Both), (1.34, 0.0, Both)],
            &[(0.86, 0.0, Both), (0.94, 3.4, Both), (1.2, 3.4, Both), (1.34, 0.0, Both)],
        ],
        up: [
            &[(0.7, 0.0, Both), (0.8, 21.75, Out), (0.92, 9.75, Both), (1.2, 9.75, Both),
                (1.34, 0.0, Both)],
            &[(0.86, 0.0, Both), (0.94, 9.75, Both), (1.2, 9.75, Both), (1.34, 0.0, Both)],
        ],
        look: [
            &[(0.03, 0.0, Both), (0.12, 7.0, Both), (0.74, 7.0, Both), (0.78, 0.0, Both),
                (1.5, 0.0, Both), (1.62, 7.0, Both), (1.84, 7.0, Both), (1.97, 0.0, Both)],
            &[],
        ],
        open: &[(0.05, 1.0, Both), (0.14, 1.25, Both), (0.5, 1.25, Both), (0.8, 1.3, Both),
            (1.2, 1.3, Both), (1.3, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (HIT, Squeeze, Squeeze), (0.76, Dot, Dot),
            (1.28, Squeeze, Dot), (1.5, Dot, Dot), (1.64, Happy, Happy), (1.9, Dot, Dot)],
        ..Tracks::REST
    },
];

fn pose(cue: &Cue) -> Pose {
    let t = cue.t;
    let table = [&CLEANLY, &MISSED, &HARD][cue.way];
    let mut act = Act::at(t, &table[usize::from(!cue.lead)]);
    let meet = meeting(cue, HIGH_FIVE);
    // The partner needs a moment to understand, and lets go a moment later.
    let late = if cue.lead { 0.0 } else { 0.17 };
    let slow = if cue.lead { 0.0 } else { 1.0 };
    let mut spun = 0.0;
    match cue.way {
        CLEAN => {
            #[rustfmt::skip]
            let k = sample(t, &[(0.02 + late, 0.0, Both), (0.3 + late, 1.0, Over),
                (0.83 + 0.08 * slow, 1.0, Both), (1.2 + 0.1 * slow, 0.0, Both)]);
            #[rustfmt::skip]
            let short = sample(t, &[(0.45, 9.0, Both), (0.56, 15.0, Both), (HIT, 0.0, In),
                (OFF, 0.0, Both), (0.95, 8.0, Out)]);
            hop(&mut act, t, 1.24 + 0.08 * slow, 1.42 + 0.08 * slow, 7.0);
            reach(&mut act, meet, short, k);
        }
        MISS => {
            // One aims high, the other one low.
            #[rustfmt::skip]
            let k = sample(t, &[(0.02 + 0.12 * slow, 0.0, Both), (0.26 + 0.12 * slow, 1.0, Over),
                (0.71 - 0.01 * slow, 1.0, Both), (0.88 - 0.1 * slow, 0.0, Both)]);
            #[rustfmt::skip]
            let past = sample(t, &[(0.46, 9.0, Both), (0.56, 14.0, Both), (HIT, -9.0, In),
                (0.8, -14.0, Out)]);
            let fall = sample(t, &[(HIT, 0.0, Both), (0.86, 26.0, In)]);
            // The low hand is back before the high one comes down on it.
            let off = if cue.lead { 13.0 - fall } else { -12.0 };
            let wide = Vec2::new(meet.x, meet.y + off);
            reach(&mut act, wide, past, k);
            // Now slowly, and look at the hands.
            #[rustfmt::skip]
            let k = sample(t, &[(1.08 + 0.06 * slow, 0.0, Both), (1.28 + 0.04 * slow, 1.0, Both),
                (1.56, 1.0, Both), (1.8, 0.0, Both)]);
            #[rustfmt::skip]
            let short = sample(t, &[(1.3, 6.0, Both), (TOUCH[MISS].0, 0.0, Both),
                (TOUCH[MISS].1, 0.0, Both), (1.62, 4.0, Both)]);
            reach(&mut act, meet, short, k);
        }
        _ => {
            #[rustfmt::skip]
            let k = sample(t, &[(0.02 + late, 0.0, Both), (0.24 + late, 1.0, Over),
                (0.83 - 0.03 * slow, 1.0, Both), (1.15 - 0.23 * slow, 0.0, Both)]);
            let swing = if cue.lead { 26.0 } else { 6.0 };
            #[rustfmt::skip]
            let short = sample(t, &[(0.4, 6.0, Both), (0.56, swing, Both), (HIT, 0.0, In),
                (OFF, 0.0, Both)]);
            if !cue.lead {
                // Knocked off its feet.
                hop(&mut act, t, OFF, 0.99, 7.0);
                let u = ((t - SPIN.0) / (SPIN.1 - SPIN.0)).clamp(0.0, 1.0);
                spun = 2.0 * TAU * Out.at(u);
                if u > 0.0 && u < 1.0 {
                    // On tiptoe, one pair after the other.
                    let q = (spun / 2.0).sin().abs();
                    act.feet = [4.0 * q, 4.0 * (1.0 - q), 4.0 * q, 4.0 * (1.0 - q)];
                }
                let daze = sample(
                    t,
                    &[(1.24, 0.0, Both), (1.32, 1.0, Both), (1.62, 0.0, Both)],
                );
                act.lean += 0.18 * daze * ((t - 1.24) * 15.0).sin();
                act.steps(&[(1.56, 1.9)]);
            }
            reach(&mut act, meet, short, k);
            if cue.lead && t > 0.9 {
                under_the_eyes(&mut act, 1);
            }
        }
    }
    let mut pose = act.pose();
    whirl(&mut pose, spun);
    pose
}

fn behind(stage: &mut Stage<'_, '_>, cue: &Cue) {
    if cue.way > MISS && !cue.lead {
        stage
            .brush
            .kick(stage.pose.x + CX, GROUND, (cue.t - 0.76) / 0.5, 34.0, 8);
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    let meet = meeting(cue, HIGH_FIVE);
    let (x, y) = (CX + meet.x, GROUND - meet.y);
    if cue.lead {
        match cue.way {
            CLEAN => spark(stage, x, y, (t - HIT) / 0.42, 6, 26.0),
            MISS => {
                for (side, dy) in [(1.0, -8.0), (-1.0, 14.0)] {
                    whoosh(stage, x + 12.0 * side, y + dy, side, (t - 0.64) / 0.24);
                }
                if let Some(u) = life(t, TOUCH[MISS].0, 0.35) {
                    let size = if u < 0.6 { 2 } else { 1 };
                    stage.brush.star(x, y - 14.0 * u, size, GOLD);
                }
            }
            _ => spark(stage, x, y, (t - HIT) / 0.5, 9, 38.0),
        }
    } else if cue.way > MISS {
        let feet = CX + stage.pose.x;
        if (SPIN.0 + 0.04..SPIN.1 - 0.04).contains(&t) {
            // Air dragged along.
            for i in 0..3 {
                let a = t * 14.0 + 2.1 * f64::from(i);
                let up = 18.0 + 14.0 * f64::from(i) - 5.0 * a.sin();
                stage
                    .brush
                    .bar(feet + 46.0 * a.cos() - 9.0, GROUND - up, 18, 2, WIND);
            }
        }
        circling(stage, t, hold(t, SPIN.1, 1.72, 0.1));
    }
}

/// Stars that fly apart from a hit; `u` is their life.
pub(super) fn spark(stage: &mut Stage<'_, '_>, x: f64, y: f64, u: f64, n: u32, far: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let grown = Ease::Out3.at(u);
    if u < 0.75 {
        let size = if u < 0.45 { 3 } else { 2 };
        stage.brush.star(x, y, size, GOLD);
    }
    for i in 0..n {
        // Upwards and aside: not into the faces.
        let a = PI * (1.2 * (f64::from(i) + 0.5) / f64::from(n) - 0.1);
        let r = 8.0 + far * grown;
        if y - r * a.sin() > GROUND - 4.0 {
            continue;
        }
        let rgb = [GOLD, 0xFFE9A8][i as usize % 2];
        let size = if u < 0.5 { 2 } else { 1 };
        stage
            .brush
            .star(x + r * a.cos(), y - r * a.sin(), size, rgb);
    }
}

/// Three strokes behind a hand that went past.
fn whoosh(stage: &mut Stage<'_, '_>, x: f64, y: f64, side: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in [-1.0, 0.0, 1.0] {
        let (x, y) = (x + 5.0 * i, y + 5.0 * i);
        let far = 26.0 * side * (1.0 - u);
        stage.brush.line(
            Vec2::new(x - 0.2 * far, y),
            Vec2::new(x - far, y - 8.0 * (1.0 - u)),
            2,
            WIND,
        );
    }
}
