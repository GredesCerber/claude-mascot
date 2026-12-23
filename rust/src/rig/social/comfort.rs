//! Comfort: one is low, the other one does something about it, from afar.
//!
//! Three ways: blows the little rain cloud away; throws a heart over; plays the
//! clown, without success, until it falls on its nose by accident.
use super::super::cast::palm;
use super::super::paint::{life, Art, ALARM, TINY_HEART};
use super::*;
use crate::rig::draw::px;
use crate::rig::keys::bump;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use Ease::{In, Lin};
use Mood::{Dot, Flat, Happy, Sad, Squeeze};

const CLOUD: usize = 0;
pub(super) const HEART: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Comfort,
    pose,
    turn,
    behind,
    front,
};

const END: f64 = 4.0;

/// The comforter first, then the one who needs it.
#[rustfmt::skip]
const CLOUDY: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(0.95, 1.0, Both), (1.35, 1.12, Both), (1.45, 1.12, Both), (1.53, 0.88, Out),
            (2.05, 0.92, Both), (2.25, 1.03, Both), (2.4, 1.0, Both)],
        lean: &[(0.35, 0.0, Both), (0.6, 0.07, Both), (0.95, 0.05, Both), (1.35, -0.14, Both),
            (1.45, -0.14, Both), (1.55, 0.2, Out), (2.05, 0.17, Both), (2.3, -0.03, Both),
            (2.5, 0.0, Both)],
        up: [
            &[(0.95, 0.0, Both), (1.35, 7.0, Both), (1.5, 7.0, Both), (1.6, -5.0, Both),
                (2.05, -5.0, Both), (2.3, 0.0, Both)],
            &[(0.95, 0.0, Both), (1.35, 7.0, Both), (1.5, 7.0, Both), (1.6, -5.0, Both),
                (2.05, -5.0, Both), (2.3, 0.0, Both)],
        ],
        look: [
            &[(0.05, 0.0, Both), (0.16, 7.0, Both), (3.5, 7.0, Both), (3.75, 0.0, Both)],
            &[(0.3, 0.0, Both), (0.45, -3.6, Both), (0.85, -3.6, Both), (0.95, 0.0, Both),
                (1.55, -2.0, Both), (2.0, -4.0, Both), (2.2, -3.0, Both), (2.45, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (1.05, Squeeze, Squeeze), (1.42, Flat, Flat), (2.1, Dot, Dot),
            (2.86, Happy, Happy), (3.6, Dot, Dot)],
        blinks: &[0.75],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.4, 0.86, Both), (1.66, 0.84, Both), (1.78, 0.96, Out),
            (2.1, 0.94, Both), (2.35, 1.06, Over), (2.6, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.45, 0.06, Both), (1.66, 0.06, Both), (1.8, -0.17, Out),
            (2.05, -0.13, Both), (2.3, 0.0, Over)],
        up: [
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (1.66, -7.0, Both), (1.8, 9.0, Out),
                (2.05, 5.0, Both), (2.3, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (1.66, -7.0, Both), (1.8, 4.0, Out),
                (2.05, 2.0, Both), (2.3, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.4, -2.0, Both), (1.55, -2.0, Both), (2.1, -2.0, Both),
                (2.3, -5.0, Both), (2.5, -5.0, Both), (2.62, 7.0, Both), (3.55, 7.0, Both),
                (3.8, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.4, 4.0, Both), (1.6, 4.0, Both), (2.1, 2.0, Both),
                (2.3, -4.0, Both), (2.5, -4.0, Both), (2.62, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.25, Sad, Sad), (1.72, Squeeze, Squeeze), (2.12, Dot, Dot),
            (2.62, Happy, Happy), (3.6, Dot, Dot)],
        blinks: &[0.9, 2.2],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const HEARTY: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(0.85, 1.0, Both), (1.15, 0.88, Both), (1.24, 1.1, In), (1.42, 0.95, Out),
            (1.6, 1.0, Both)],
        lean: &[(0.85, 0.0, Both), (1.15, -0.17, Both), (1.24, 0.17, In), (1.45, 0.08, Both),
            (1.8, 0.05, Both), (2.1, 0.0, Both)],
        out: [
            &[],
            &[(0.3, 0.0, Both), (0.42, -4.0, Both), (0.6, 2.0, Both), (1.05, 0.0, Both),
                (1.24, 5.0, In), (1.6, 0.0, Both)],
        ],
        up: [
            &[(1.0, 0.0, Both), (1.15, 9.0, Both), (1.26, -5.0, Both), (1.55, 0.0, Both)],
            &[(0.3, 0.0, Both), (0.42, -5.0, Both), (0.62, 12.0, Over), (0.85, 10.0, Both),
                (1.13, 21.0, Both), (1.24, 15.0, In), (1.5, 3.0, Both), (1.7, 0.0, Both)],
        ],
        look: [
            &[(0.05, 0.0, Both), (0.16, 7.0, Both), (0.36, 7.0, Both), (0.62, 5.0, Both),
                (3.5, 7.0, Both), (3.75, 0.0, Both)],
            &[(0.45, 0.0, Both), (0.6, -1.5, Both), (0.85, -1.5, Both), (1.24, -3.0, Both),
                (1.6, -4.0, Both), (1.95, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.62, Happy, Happy), (0.95, Dot, Dot), (2.55, Happy, Happy),
            (3.6, Dot, Dot)],
        blinks: &[0.3, 2.1],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.4, 0.87, Both), (1.83, 0.87, Both), (1.9, 0.76, Out),
            (2.05, 1.05, Both), (2.25, 1.0, Both), (2.5, 0.95, Both), (3.2, 0.97, Both),
            (3.5, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.45, 0.06, Both), (1.85, 0.05, Both), (2.0, -0.04, Both),
            (2.3, 0.0, Both), (2.6, 0.06, Both), (2.9, -0.06, Both), (3.2, 0.05, Both),
            (3.4, 0.0, Both)],
        up: [
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (1.86, -7.0, Both), (1.98, 6.0, Out),
                (2.15, 1.0, Both), (2.45, -5.0, Both), (3.3, -5.0, Both), (3.5, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (1.86, -7.0, Both), (1.98, 6.0, Out),
                (2.15, 1.0, Both), (2.45, -5.0, Both), (3.3, -5.0, Both), (3.5, 0.0, Both)],
        ],
        over: [
            &[(2.05, 0.0, Both), (2.25, 22.0, Both), (3.3, 22.0, Both), (3.48, 0.0, Both)],
            &[(2.05, 0.0, Both), (2.25, 22.0, Both), (3.3, 22.0, Both), (3.48, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.4, -2.0, Both), (1.35, -2.0, Both), (1.5, 6.0, Both),
                (1.72, 4.0, Both), (1.84, 0.0, Both), (2.7, 0.0, Both), (2.85, 3.0, Both),
                (3.3, 3.0, Both), (3.42, 6.0, Both), (3.6, 6.0, Both), (3.8, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.4, 4.0, Both), (1.35, 4.0, Both), (1.5, -3.0, Both),
                (1.84, -4.0, Both), (2.0, -4.0, Both), (2.2, 2.0, Both), (2.6, 1.0, Both),
                (2.85, 0.0, Both)],
        ],
        open: &[(1.4, 1.0, Both), (1.52, 1.25, Both), (1.8, 1.25, Both), (2.1, 1.1, Both),
            (2.4, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.25, Sad, Sad), (1.4, Dot, Dot), (1.86, Squeeze, Squeeze),
            (2.0, Dot, Dot), (2.4, Happy, Happy), (3.6, Dot, Dot)],
        blinks: &[0.9],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const CLOWNING: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(1.95, 1.0, Both), (2.12, 0.94, Both), (2.3, 1.05, Both), (2.42, 0.82, Out),
            (2.6, 1.0, Both), (3.12, 1.0, Both), (3.2, 0.9, Both), (3.3, 1.08, Both),
            (3.46, 0.84, Out), (3.62, 1.0, Both)],
        lean: &[(1.2, 0.0, Both), (1.86, 0.0, Both), (2.0, 0.17, Both), (2.12, -0.17, Both),
            (2.24, 0.2, Both), (2.5, 0.0, Both)],
        up: [
            &[(0.15, 0.0, Both), (0.3, HIGH, Over), (0.95, HIGH, Both), (1.1, 0.0, Both),
                (1.9, 0.0, Both), (2.0, 20.0, Both), (2.12, -5.0, Both), (2.24, 24.0, Both),
                (2.45, 14.0, Both), (3.1, 12.0, Both), (3.34, 18.0, Both), (3.7, 0.0, Both)],
            &[(0.15, 0.0, Both), (0.3, HIGH, Over), (0.95, HIGH, Both), (1.1, 0.0, Both),
                (1.9, 0.0, Both), (2.0, -5.0, Both), (2.12, 20.0, Both), (2.24, 24.0, Both),
                (2.45, 14.0, Both), (3.1, 12.0, Both), (3.34, 18.0, Both), (3.7, 0.0, Both)],
        ],
        look: [
            &[(0.05, 0.0, Both), (0.15, 7.0, Both), (1.2, 7.0, Both), (1.3, 0.0, Both),
                (1.86, 0.0, Both), (1.95, 7.0, Both), (2.2, 7.0, Both), (2.4, 0.0, Both),
                (3.3, 0.0, Both), (3.42, 7.0, Both), (3.7, 7.0, Both), (3.88, 0.0, Both)],
            &[],
        ],
        open: &[(1.9, 1.0, Both), (2.0, 1.35, Both), (2.35, 1.35, Both), (2.45, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.28, Squeeze, Dot), (0.62, Dot, Squeeze), (0.95, Happy, Happy),
            (1.9, Dot, Dot), (2.4, Squeeze, Squeeze), (2.72, Flat, Flat), (3.3, Happy, Happy),
            (3.8, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.35, 0.87, Both), (2.42, 0.87, Both), (2.5, 1.08, Out),
            (2.66, 1.0, Both), (3.5, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.4, 0.05, Both), (0.95, 0.05, Both), (1.15, -0.06, Both),
            (2.3, -0.06, Both), (2.5, 0.08, Out), (2.7, -0.08, Both), (3.4, -0.05, Both),
            (3.6, 0.0, Both)],
        up: [
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (2.4, -7.0, Both), (2.6, -2.0, Both),
                (3.4, -2.0, Both), (3.6, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.4, -7.0, Both), (2.4, -7.0, Both), (2.52, 8.0, Both),
                (2.75, -2.0, Both), (3.4, -2.0, Both), (3.6, 0.0, Both)],
        ],
        over: [
            &[(2.55, 0.0, Both), (2.72, 20.0, Both), (3.4, 20.0, Both), (3.58, 0.0, Both)],
            &[(2.6, 0.0, Both), (2.78, 20.0, Both), (3.4, 20.0, Both), (3.58, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.35, -2.0, Both), (0.6, -2.0, Both), (0.7, 7.0, Both),
                (0.98, 7.0, Both), (1.15, -6.0, Both), (1.6, -6.0, Both), (1.7, 7.0, Both),
                (1.82, 7.0, Both), (1.95, -6.0, Both), (2.28, -6.0, Both), (2.42, 7.0, Both),
                (3.6, 7.0, Both), (3.85, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.35, 4.0, Both), (0.6, 4.0, Both), (0.7, 0.0, Both),
                (2.4, 0.0, Both), (2.5, 2.0, Both), (2.9, 0.0, Both)],
        ],
        open: &[(2.38, 1.0, Both), (2.46, 1.35, Both), (2.62, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.22, Sad, Sad), (0.72, Flat, Flat), (2.4, Dot, Dot),
            (2.62, Happy, Happy), (3.65, Dot, Dot)],
        blinks: &[1.4],
        ..Tracks::REST
    },
];

fn pose(cue: &Cue) -> Pose {
    let t = cue.t;
    let table = [&CLOUDY, &HEARTY, &CLOWNING][cue.way];
    let mut act = Act::at(t, &table[usize::from(cue.low)]);
    let (mut cheeks, mut spun) = (0.0, 0.0);
    match (cue.way, cue.low) {
        (CLOUD, false) => {
            // Full of air, then empty.
            let air = sample(
                t,
                &[
                    (0.95, 0.0, Both),
                    (1.38, 1.0, Both),
                    (1.45, 1.0, Both),
                    (2.0, 0.0, Lin),
                ],
            );
            act.fat = 1.0 + 0.24 * air;
            cheeks = hold(t, 1.05, 2.05, 0.15);
            if (1.45..2.0).contains(&t) {
                act.shake = 0.8 * (t * 70.0).sin();
            }
            hop(&mut act, t, 2.96, 3.18, 9.0);
        }
        (CLOUD, true) => {
            if t < 1.6 {
                // Wet through and shivering.
                act.shake = 0.5 * (t * 45.0).sin() * hold(t, 0.5, 1.6, 0.2);
            }
            hop(&mut act, t, 2.68, 2.92, 12.0);
            hop(&mut act, t, 3.06, 3.24, 7.0);
        }
        (HEART, false) => {
            hop(&mut act, t, 2.55, 2.74, 8.0);
        }
        (HEART, true) => {
            cheeks = hold(t, 2.1, 3.75, 0.25);
            under_the_eyes(&mut act, 0);
            under_the_eyes(&mut act, 1);
        }
        (_, false) => {
            // Long ears, then a pirouette, then too much of it.
            let ears = hold(t, 0.25, 0.98, 0.12);
            let w = (t * 19.0).sin();
            act.up[0] += 5.0 * ears * w;
            act.up[1] -= 5.0 * ears * w;
            act.lean += 0.06 * ears * (t * 9.5).sin();
            hop(&mut act, t, 1.24, 1.5, 11.0);
            spun = 2.0 * TAU * sample(t, &[(1.24, 0.0, Both), (1.86, 1.0, Both)]);
            let k = hold(t, 2.72, 3.12, 0.08);
            let w = (t * 26.0).sin();
            act.feet[0] += 5.0 * k * w.max(0.0);
            act.feet[2] += 5.0 * k * (-w).max(0.0);
        }
        (_, true) => {
            under_the_eyes(&mut act, 0);
            under_the_eyes(&mut act, 1);
            laugh(&mut act, t, 2.7, 3.5, true);
            hop(&mut act, t, 2.46, 2.6, 6.0);
        }
    }
    let mut pose = act.pose();
    whirl(&mut pose, spun);
    pose.cheeks = pose.cheeks.max(cheeks);
    pose
}

/// The clown lies on its nose.
fn turn(cue: &Cue) -> Turn {
    if cue.way <= HEART || cue.low {
        return Turn::NONE;
    }
    let over = sample(
        cue.t,
        &[
            (2.16, 0.0, Both),
            (2.42, 1.0, In),
            (3.2, 1.0, Both),
            (3.42, 0.0, Over),
        ],
    );
    let lift = 5.0 * bump(cue.t, 2.42, 2.54) + 12.0 * bump(cue.t, 3.2, 3.44);
    greet::tipped(over * FRAC_PI_2, lift)
}

const GREY: [u32; 3] = [0x8D97A8, 0xB3BBC8, 0x727C8E];
#[rustfmt::skip]
const RAIN_CLOUD: [&str; 9] = [
    "........LLLL............",
    ".....LLLXXXXLL..........",
    "....LXXXXXXXXXL..LLL....",
    "..LLXXXXXXXXXXXLLXXXL...",
    ".LXXXXXXXXXXXXXXXXXXXLL.",
    "LXXXXXXXXXXXXXXXXXXXXXXL",
    "XXXXXXXXXXXXXXXXXXXXXXXX",
    ".DXXXXXXXXXXXXXXXXXXXXD.",
    "..DDDDDDDDDDDDDDDDDDDD..",
];
/// The gust arrives.
const GUST: f64 = 1.66;

/// Middle of the cloud and its size.
fn cloud(t: f64) -> (Vec2, f64, f64) {
    #[rustfmt::skip]
    let grown = sample(t, &[(0.05, 0.0, Both), (0.42, 1.0, Over), (2.14, 1.0, Both),
        (2.42, 0.0, In)]);
    let away = sample(t, &[(GUST, 0.0, Both), (2.45, 1.0, In)]);
    let bob = 1.5 * (t * 3.0).sin();
    // Pushed out of shape before it gives way, away from the one who blows.
    let squeeze = bump(t, GUST - 0.01, GUST + 0.32);
    let at = Vec2::new(-4.0 - 101.0 * away, 93.0 + bob + 26.0 * away);
    (
        at,
        grown * (1.0 - 0.28 * squeeze),
        grown * (1.0 + 0.22 * squeeze),
    )
}

fn behind(stage: &mut Stage<'_, '_>, cue: &Cue) {
    if cue.way == CLOUD && cue.low {
        let t = cue.t;
        // Rain on the way down behind the head.
        rain(stage, t, false);
    }
}

fn rain(stage: &mut Stage<'_, '_>, t: f64, near: bool) {
    let (at, ..) = cloud(t);
    for i in 0..9 {
        if (i % 3 == 0) != near {
            continue;
        }
        let k = f64::from(i);
        // Every drop starts its fall while the cloud still stands there.
        let period = 0.52;
        let since = t - 0.4 - 0.058 * k;
        if since < 0.0 {
            continue;
        }
        let born = t - since % period;
        let u = (t - born) / 0.42;
        if u >= 1.0 || born > GUST - 0.05 {
            continue;
        }
        let x = CX - 22.0 + 4.5 * ((k * 3.7) % 9.0);
        let floor = if near || !(-28.0..24.0).contains(&(x - CX)) {
            GROUND - 4.0
        } else {
            f64::from(stage.body.top) - 3.0
        };
        let from = GROUND - at.y + 8.0;
        let y = from + (floor - from) * u * (0.4 + 0.6 * u);
        stage.brush.bar(x, y - 4.0, 2, 5, 0x6DB9E4);
    }
    if near && (0.8..GUST + 0.25).contains(&t) {
        // Splashes on the head.
        for (i, x) in [-18.0, 3.0, 15.0].into_iter().enumerate() {
            let u = ((t + 0.17 * i as f64) % 0.5) / 0.2;
            if u < 1.0 {
                let y = f64::from(stage.body.top) - 2.0 - 5.0 * u * (2.0 - u);
                for side in [-1.0, 1.0] {
                    stage
                        .brush
                        .bar(CX + x + side * (2.0 + 5.0 * u), y, 2, 2, 0x9AD2F0);
                }
            }
        }
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    match (cue.way, cue.low) {
        (CLOUD, true) => {
            rain(stage, t, true);
            let (at, wide, high) = cloud(t);
            if t < 2.45 && wide > 0.05 {
                let colors = [(b'X', GREY[0]), (b'L', GREY[1]), (b'D', GREY[2])];
                let art = Art::new(&RAIN_CLOUD, &colors).size(wide, high);
                stage.brush.art(CX + at.x, GROUND - at.y, &art);
            }
            gust(stage, cue);
            hearts(stage, t, 2.7, 22.0);
            sun(stage, t);
        }
        (CLOUD, false) => gust(stage, cue),
        (HEART, low) => heart(stage, cue, low),
        (_, true) => {
            if let Some(u) = life(t, 2.72, 0.5).or_else(|| life(t, 3.02, 0.5)) {
                // Tears of laughter.
                for side in [0, 1] {
                    let eye = stage.eye(side);
                    let out = [-1.0, 1.0][side];
                    let y = eye.y + 6.0 - 16.0 * u * (1.0 - u) + 14.0 * u * u;
                    stage.brush.drop(eye.x + 2.0 + out * (6.0 + 12.0 * u), y);
                }
            }
        }
        (_, false) => {
            stage
                .brush
                .kick(CX + 34.0, GROUND, (t - 2.42) / 0.4, 28.0, 7);
            circling(stage, t, hold(t, 1.9, 2.3, 0.1));
        }
    }
}

/// Wind across the gap. Both paint the same strokes, each as far as its window
/// goes; there they run out instead of being cut.
fn gust(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let (from, to) = if cue.low {
        (cue.gap - 38.0 * cue.peer, 0.0)
    } else {
        (38.0, cue.gap)
    };
    let way = (to - from).signum();
    for i in 0..9 {
        let k = f64::from(i);
        let Some(u) = life(cue.t, 1.46 + 0.065 * k, 0.24) else {
            continue;
        };
        // Two of three go for the cloud, the others into the face.
        let high = i % 3 != 2;
        let to = if high { to } else { to - 32.0 * way };
        let aim = if high { 97.0 - 5.0 * (k % 2.0) } else { 52.0 };
        let x = from + (to - from) * u;
        let up = 42.0 + (aim - 42.0) * u;
        let end = x - 26.0 * way;
        let left = 1.0 - rise(x.abs().max(end.abs()), 92.0, 122.0);
        let long = 26.0 * (4.0 * u * (1.0 - u)).max(0.2) * left;
        let start = if way > 0.0 { x - long } else { x };
        let y = GROUND - up;
        for (dx, dy, w, rgb) in [(0.0, 0.0, long, WIND), (8.0, -2.0, long / 2.0, 0xD5DAE2)] {
            if w >= 2.0 {
                stage
                    .brush
                    .bar(CX + start + dx * left, y + dy, px(w / 2.0) * 2, 2, rgb);
            }
        }
    }
}

/// Behind the cloud there was a sun all the time.
fn sun(stage: &mut Stage<'_, '_>, t: f64) {
    let k = sample(
        t,
        &[
            (2.1, 0.0, Both),
            (2.4, 1.0, Over),
            (3.45, 1.0, Both),
            (3.7, 0.0, In),
        ],
    );
    if k < 0.1 {
        return;
    }
    let (x, y) = (CX - 4.0, GROUND - 96.0);
    stage.brush.disc(x, y, 9.0 * k, 0xF6B23C);
    stage.brush.disc(x - 1.0, y - 1.0, 5.0 * k, 0xFFD97A);
    for i in 0..8 {
        let a = PI * f64::from(i) / 4.0 + 0.9 * t;
        let r = 14.0 + 2.0 * (t * 9.0 + f64::from(i % 2) * PI).sin();
        let at = |r: f64| Vec2::new(x + r * k * a.cos(), y + r * k * a.sin());
        stage.brush.line(at(r), at(r + 4.0), 2, 0xF6B23C);
    }
}

fn hearts(stage: &mut Stage<'_, '_>, t: f64, from: f64, x: f64) {
    for i in 0..3 {
        let k = f64::from(i);
        if let Some(u) = life(t, from + 0.13 * k, 0.5) {
            let ink = [ALARM, 0xF58AA0][i as usize % 2];
            let at = CX + x + 6.0 * (u * 5.0 + k).sin() + 7.0 * (k - 1.0);
            let colors = [(b'X', ink)];
            let art = Art::new(&TINY_HEART, &colors);
            stage.brush.art(at, GROUND - 68.0 - 30.0 * u, &art);
        }
    }
}

#[rustfmt::skip]
pub(super) const BIG_HEART: [&str; 9] = [
    ".XXX...XXX.",
    "XLLXX.XXXXX",
    "XLXXXXXXXXD",
    "XXXXXXXXXXD",
    ".XXXXXXXXD.",
    "..XXXXXXD..",
    "...XXXXD...",
    "....XXD....",
    ".....D.....",
];
const THROWN: f64 = 1.24;
const LANDS: f64 = 1.88;

/// Half the height of the heart.
const HALF: f64 = 9.0;

/// Where the heart is while the comforter holds it, in its pixels.
fn held(body: &Body, pose: &Pose) -> Vec2 {
    let palm = palm(body, pose, 1);
    Vec2::new(palm.x - CX + 3.0, GROUND - palm.y + 11.0)
}

/// The moment of the throw or of the landing, for one of the two.
fn moment(cue: &Cue, low: bool, t: f64) -> Pose {
    pose(&Cue { low, t, ..*cue })
}

/// Out of the front hand, over to the friend, onto its head, into its arms.
/// Both paint it, as far as their windows go.
fn heart(stage: &mut Stage<'_, '_>, cue: &Cue, low: bool) {
    let t = cue.t;
    if low {
        hearts(stage, t, 3.24, 0.0);
    }
    let head = |body: &Body| GROUND - f64::from(body.top) + HALF;
    let (at, size) = if t < THROWN {
        if low || t < 0.4 {
            return;
        }
        let grown = sample(t, &[(0.4, 0.0, Both), (0.66, 1.0, Over)]);
        (held(stage.body, stage.pose), grown)
    } else if t < LANDS {
        // From the hand of one to the head of the other, seen from either.
        let u = (t - THROWN) / (LANDS - THROWN);
        let throws = moment(cue, false, THROWN - 1e-6);
        let hand = held(&Body::of(&throws), &throws);
        let top = head(&Body::of(&moment(cue, true, LANDS)));
        let (from, to) = if low {
            let from = Vec2::new(cue.gap - hand.x * cue.peer, hand.y * cue.peer + cue.rise);
            (from, Vec2::new(0.0, top))
        } else {
            (hand, Vec2::new(cue.gap, top * cue.peer + cue.rise))
        };
        let arc = 44.0 * 4.0 * u * (1.0 - u);
        let at = Vec2::new(
            from.x + (to.x - from.x) * u,
            from.y + (to.y - from.y) * u + arc,
        );
        (at, 1.0)
    } else if low && t < 3.4 {
        // Presses the head down, bounces off it and is caught.
        let u = ((t - LANDS - 0.06) / 0.34).clamp(0.0, 1.0);
        let hug = 1.0 + 0.10 * (t * 9.0).sin() * hold(t, 2.4, 3.3, 0.2);
        let gone = 1.0 - rise(t, 3.22, 3.4);
        let top = head(stage.body);
        let up = top + (30.0 - top) * u * u + 20.0 * 4.0 * u * (1.0 - u);
        (Vec2::new(0.0, up), hug * gone)
    } else {
        return;
    };
    if at.x.abs() > 115.0 || size < 0.05 {
        return;
    }
    // The light comes from the same side in both windows.
    let colors = [(b'X', ALARM), (b'L', 0xFFB3BF), (b'D', 0xB5284A)];
    let art = Art::new(&BIG_HEART, &colors).size(size, size).flip(low);
    stage.brush.art(CX + at.x, GROUND - at.y, &art);
    if low && t > 2.24 {
        // Hugged: the hands lie over it.
        stage.arm(0);
        stage.arm(1);
    }
    if !low && t < THROWN {
        stage.arm(1);
    }
}
