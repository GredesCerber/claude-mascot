//! One laptop for two. It stands between them, the screen towards whoever
//! looks at the desktop, and belongs to the one who began: only this one paints
//! it. Both hold it by its near edge.
//!
//! Three ways: a film that is funny until it is not; a mistake that four eyes
//! find; and a quarrel about who has it.
use super::super::paint::{life, Art, ALARM};
use super::*;
use crate::rig::draw::px;
use crate::rig::keys::{bump, part};
use std::f64::consts::PI;

use Ease::{In, Lin};
use Mood::{Dot, Flat, Happy, Squeeze};

const FILM: usize = 0;
const HELP: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::ShareLaptop,
    pose,
    behind: |stage, cue| {
        if cue.lead && !in_front(cue.t) {
            laptop(stage, cue);
        }
    },
    front: |stage, cue| {
        if cue.lead && in_front(cue.t) {
            laptop(stage, cue);
            // The hand that holds it lies on it.
            stage.arm(1);
        }
        extras(stage, cue);
    },
    ..Duet::BARE
};

const END: f64 = 10.0;
/// A hand goes behind the back, comes out with the case and puts it down.
const OUT: [f64; 3] = [0.2, 0.46, 0.76];
/// And the other way round.
const AWAY: [f64; 3] = [9.18, 9.46, 9.72];
/// Half the width of the case, and where a hand takes it.
const HALF: f64 = 25.0;
const EDGE: f64 = 7.0;

/// The moments of the stories.
const SLIP: f64 = 2.3;
const SCARE: f64 = 5.7;
const SHUT: f64 = 6.27;
const WRONG: [f64; 2] = [2.3, 3.4];
const RIGHT: f64 = 5.1;
const SNAP: f64 = 5.9;

fn in_front(t: f64) -> bool {
    (OUT[1]..AWAY[1]).contains(&t)
}

/// Middle of the case, ahead of the feet of its owner, and its height: behind
/// the back, held out in the hand, on the floor.
fn carried(cue: &Cue) -> Vec2 {
    let t = cue.t;
    let out = rise(t, OUT[0], OUT[1]) - rise(t, AWAY[1], AWAY[2]);
    let down = rise(t, OUT[1], OUT[2]) - rise(t, AWAY[0], AWAY[1]);
    let mix = |a: Vec2, b: Vec2, k: f64| Vec2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k);
    let held = mix(Vec2::new(2.0, 26.0), Vec2::new(59.0, 27.0), out);
    mix(held, Vec2::new(spot(cue), 0.0), down)
}

/// How far the lid is open.
#[rustfmt::skip]
fn lid(cue: &Cue) -> f64 {
    let t = cue.t;
    let open = sample(t, &[(0.86, 0.0, Both), (1.14, 1.0, Over), (8.88, 1.0, Both),
        (9.12, 0.0, Both)]);
    let shut = match cue.way {
        FILM => sample(t, &[(SHUT - 0.1, 1.0, Both), (SHUT, 0.0, In), (9.0, 0.0, Both)]),
        HELP => 1.0,
        _ => sample(t, &[(SNAP, 1.0, Both), (SNAP + 0.1, 0.0, Both), (7.62, 0.0, Both),
            (7.9, 1.0, Over)]),
    };
    open.min(shut)
}

/// Whether the hand of the owner moves it: 0 to 1.
fn on_the_lid(cue: &Cue) -> f64 {
    let t = cue.t;
    let own = match cue.way {
        FILM => hold(t, SHUT - 0.17, 7.3, 0.07),
        HELP => 0.0,
        _ => hold(t, 7.55, 8.1, 0.08),
    };
    let closes = if cue.way == FILM {
        0.0
    } else {
        hold(t, 8.7, 9.2, 0.12)
    };
    hold(t, 0.8, 1.34, 0.08).max(own).max(closes)
}

/// Seated from here to there; a jump of fright lifts them off it.
fn seat(cue: &Cue) -> f64 {
    let late = if cue.lead { 0.0 } else { 0.12 };
    hold(cue.t, 0.45 + late, 9.25 + late, 0.35)
}

#[rustfmt::skip]
const WATCHING: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(1.1, 1.0, Both), (3.9, 1.0, Both), (5.4, 0.92, Both), (SCARE, 0.92, Both),
            (5.78, 1.2, Out), (6.0, 1.08, Both), (6.12, 0.8, Out), (6.3, 0.9, Both),
            (7.2, 0.92, Both), (7.5, 1.0, Both)],
        lean: &[(1.0, 0.0, Both), (1.3, 0.05, Both), (3.8, 0.05, Both), (5.3, 0.19, Both),
            (SCARE, 0.19, Both), (5.8, -0.16, Out), (6.2, -0.1, Both), (7.0, -0.06, Both),
            (7.4, 0.0, Both), (8.9, 0.03, Both), (9.3, 0.0, Both)],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.9, 7.0, Both), (1.1, 5.0, Both),
                (2.7, 5.0, Both), (2.8, 7.0, Both), (3.1, 7.0, Both), (3.3, 5.0, Both),
                (7.05, 5.0, Both), (7.2, 7.0, Both), (8.9, 7.0, Both), (9.1, 5.0, Both),
                (9.7, 0.0, Both)],
            &[(0.25, 0.0, Both), (0.5, 4.0, Both), (2.7, 4.0, Both), (2.8, 0.0, Both),
                (3.1, 0.0, Both), (3.3, 4.0, Both), (SCARE, 5.0, Both), (5.8, 0.0, Both),
                (6.3, 4.0, Both), (7.05, 4.0, Both), (7.2, 0.0, Both), (8.9, 0.0, Both),
                (9.1, 4.0, Both), (9.6, 0.0, Both)],
        ],
        open: &[(3.8, 1.0, Both), (4.6, 1.3, Both), (SCARE, 1.35, Both), (6.1, 1.35, Both),
            (6.2, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.36, Happy, Happy), (3.5, Dot, Dot), (6.1, Squeeze, Squeeze),
            (6.7, Dot, Squeeze), (7.1, Dot, Dot), (7.45, Happy, Happy), (8.85, Dot, Dot)],
        blinks: &[1.7, 4.9, 7.3, 9.4],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(4.1, 1.0, Both), (5.5, 0.88, Both), (5.74, 0.88, Both), (5.92, 1.14, Both),
            (6.06, 1.06, Both), (6.24, 0.78, Both), (6.42, 0.84, Both), (7.25, 0.86, Both),
            (7.6, 1.0, Both)],
        lean: &[(1.0, 0.0, Both), (1.4, 0.06, Both), (4.0, 0.06, Both), (5.4, 0.16, Both),
            (5.74, 0.16, Both), (5.86, -0.2, Out), (6.3, -0.12, Both), (7.1, -0.08, Both),
            (7.5, 0.0, Both)],
        look: [
            &[(0.06, 0.0, Both), (0.18, 7.0, Both), (0.9, 7.0, Both), (1.15, 5.0, Both),
                (7.15, 5.0, Both), (7.3, 7.0, Both), (8.95, 7.0, Both), (9.15, 5.0, Both),
                (9.75, 0.0, Both)],
            &[(0.4, 0.0, Both), (0.6, 4.0, Both), (5.74, 5.0, Both), (5.84, 0.0, Both),
                (6.4, 4.0, Both), (7.15, 4.0, Both), (7.3, 0.0, Both), (8.95, 0.0, Both),
                (9.15, 4.0, Both), (9.65, 0.0, Both)],
        ],
        open: &[(0.3, 1.0, Both), (0.4, 1.2, Both), (0.7, 1.0, Both), (4.0, 1.0, Both),
            (4.9, 1.35, Both), (6.15, 1.35, Both), (6.25, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.44, Happy, Happy), (3.62, Dot, Dot), (6.18, Squeeze, Squeeze),
            (6.95, Dot, Dot), (7.6, Happy, Happy), (8.95, Dot, Dot)],
        blinks: &[1.5, 5.2, 9.5],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const HELPING: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(2.3, 1.0, Both), (2.42, 0.93, Out), (2.6, 0.98, Both), (3.4, 0.96, Both),
            (3.5, 0.86, Out), (3.9, 0.93, Both), (5.0, 0.95, Both), (5.3, 1.06, Both),
            (5.6, 1.0, Both)],
        lean: &[(1.0, 0.0, Both), (1.3, 0.06, Both), (2.3, 0.07, Both), (2.42, -0.05, Out),
            (2.6, 0.1, Both), (3.4, 0.14, Both), (3.55, -0.12, Out), (4.6, -0.1, Both),
            (5.1, 0.0, Both), (5.3, 0.06, Both), (7.2, 0.05, Both), (9.1, 0.04, Both),
            (9.4, 0.0, Both)],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.9, 7.0, Both), (1.1, 5.0, Both),
                (3.6, 5.0, Both), (3.75, -4.0, Both), (4.0, -4.0, Both), (4.15, 6.0, Both),
                (5.35, 5.0, Both), (5.5, 7.0, Both), (6.9, 7.0, Both), (7.1, 5.0, Both),
                (9.7, 0.0, Both)],
            &[(0.25, 0.0, Both), (0.5, 4.0, Both), (3.6, 4.0, Both), (3.75, -2.0, Both),
                (4.0, -2.0, Both), (4.15, 3.0, Both), (5.35, 4.0, Both), (5.5, 0.0, Both),
                (6.9, 0.0, Both), (7.1, 4.0, Both), (9.6, 0.0, Both)],
        ],
        open: &[(5.1, 1.0, Both), (5.2, 1.35, Out), (5.5, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.36, Flat, Flat), (3.42, Squeeze, Squeeze), (3.6, Flat, Flat),
            (4.2, Dot, Dot), (5.45, Happy, Happy), (6.95, Dot, Dot), (8.1, Happy, Happy),
            (8.9, Dot, Dot)],
        blinks: &[1.6, 4.5, 7.6, 9.3],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(3.7, 1.0, Both), (4.0, 1.06, Both), (4.9, 1.02, Both), (5.0, 0.93, In),
            (5.14, 1.0, Both)],
        lean: &[(1.0, 0.0, Both), (1.4, 0.05, Both), (3.6, 0.05, Both), (4.0, 0.17, Both),
            (5.2, 0.15, Both), (5.5, 0.04, Both), (9.0, 0.04, Both), (9.4, 0.0, Both)],
        look: [
            &[(0.06, 0.0, Both), (0.18, 7.0, Both), (0.9, 7.0, Both), (1.15, 5.0, Both),
                (2.5, 5.0, Both), (2.6, 7.0, Both), (2.95, 7.0, Both), (3.05, 5.0, Both),
                (5.4, 5.0, Both), (5.55, 7.0, Both), (7.0, 7.0, Both), (7.2, 5.0, Both),
                (9.75, 0.0, Both)],
            &[(0.4, 0.0, Both), (0.6, 4.0, Both), (2.5, 4.0, Both), (2.6, 0.0, Both),
                (2.95, 0.0, Both), (3.05, 4.0, Both), (3.9, 2.0, Both), (4.6, 2.0, Both),
                (4.9, 4.0, Both), (5.4, 4.0, Both), (5.55, 0.0, Both), (7.0, 0.0, Both),
                (7.2, 4.0, Both), (9.65, 0.0, Both)],
        ],
        open: &[(3.62, 1.0, Both), (3.75, 1.3, Out), (4.1, 1.1, Both), (4.5, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (5.35, Happy, Happy), (7.05, Dot, Dot), (8.2, Happy, Happy),
            (8.95, Dot, Dot)],
        blinks: &[1.9, 3.3, 7.9, 9.4],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const PULLING: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(5.0, 1.0, Both), (5.3, 0.9, Both), (SNAP, 0.88, Both), (5.98, 1.14, Out),
            (6.2, 0.76, Out), (6.45, 0.95, Both), (6.7, 1.0, Both)],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.9, 7.0, Both), (1.1, 5.0, Both),
                (2.3, 5.0, Both), (2.45, 7.0, Both), (2.9, 7.0, Both), (3.3, 5.0, Both),
                (6.7, 5.0, Both), (6.85, 7.0, Both), (7.15, 7.0, Both), (7.3, 5.0, Both),
                (8.2, 5.0, Both), (8.3, 7.0, Both), (8.9, 7.0, Both), (9.1, 5.0, Both),
                (9.7, 0.0, Both)],
            &[(0.25, 0.0, Both), (0.5, 4.0, Both), (2.3, 4.0, Both), (2.45, 0.0, Both),
                (2.9, 0.0, Both), (3.1, 4.0, Both), (SNAP, 4.0, Both), (6.1, -4.0, Both),
                (6.3, -4.0, Both), (6.55, 4.0, Both), (6.7, 4.0, Both), (6.85, 0.0, Both),
                (7.15, 0.0, Both), (7.3, 4.0, Both), (8.2, 4.0, Both), (8.3, 0.0, Both),
                (8.9, 0.0, Both), (9.1, 4.0, Both), (9.6, 0.0, Both)],
        ],
        open: &[(5.95, 1.0, Both), (6.05, 1.35, Both), (6.6, 1.3, Both), (6.8, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.36, Flat, Flat), (4.0, Squeeze, Squeeze), (4.3, Flat, Flat),
            (5.1, Squeeze, Squeeze), (6.02, Dot, Dot), (6.9, Flat, Flat), (7.2, Dot, Dot),
            (7.95, Happy, Happy), (8.95, Dot, Dot)],
        blinks: &[1.7, 6.75, 7.5, 9.4],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(5.0, 1.0, Both), (5.3, 0.9, Both), (SNAP, 0.88, Both), (5.98, 1.14, Out),
            (6.24, 0.74, Out), (6.5, 0.95, Both), (6.75, 1.0, Both)],
        look: [
            &[(0.06, 0.0, Both), (0.18, 7.0, Both), (0.9, 7.0, Both), (1.15, 5.0, Both),
                (3.2, 5.0, Both), (3.35, 7.0, Both), (3.7, 7.0, Both), (3.9, 5.0, Both),
                (6.75, 5.0, Both), (6.92, 7.0, Both), (7.2, 7.0, Both), (7.35, 5.0, Both),
                (8.25, 5.0, Both), (8.36, 7.0, Both), (8.95, 7.0, Both), (9.15, 5.0, Both),
                (9.75, 0.0, Both)],
            &[(0.4, 0.0, Both), (0.6, 4.0, Both), (3.2, 4.0, Both), (3.35, 0.0, Both),
                (3.7, 0.0, Both), (3.9, 4.0, Both), (SNAP, 4.0, Both), (6.1, -4.0, Both),
                (6.3, -4.0, Both), (6.55, 4.0, Both), (6.75, 4.0, Both), (6.92, 0.0, Both),
                (7.2, 0.0, Both), (7.35, 4.0, Both), (8.25, 4.0, Both), (8.36, 0.0, Both),
                (8.95, 0.0, Both), (9.15, 4.0, Both), (9.65, 0.0, Both)],
        ],
        open: &[(5.95, 1.0, Both), (6.05, 1.35, Both), (6.6, 1.3, Both), (6.8, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (2.0, Happy, Happy), (3.1, Dot, Dot), (3.35, Flat, Flat),
            (3.95, Happy, Happy), (4.25, Squeeze, Squeeze), (4.5, Flat, Flat),
            (5.1, Squeeze, Squeeze), (6.02, Dot, Dot), (6.95, Flat, Flat), (7.25, Dot, Dot),
            (8.02, Happy, Happy), (9.0, Dot, Dot)],
        blinks: &[1.5, 6.8, 9.5],
        ..Tracks::REST
    },
];

/// How far the case is pulled towards the partner, and how much longer it is.
#[rustfmt::skip]
fn tugged(t: f64) -> (f64, f64) {
    let off = sample(t, &[(1.9, 0.0, Both), (2.25, 11.0, Out), (2.95, 11.0, Both),
        (3.25, -11.0, Out), (3.75, -11.0, Both), (3.98, 9.0, Out), (4.22, 9.0, Both),
        (4.42, -9.0, Out), (4.6, -9.0, Both), (4.76, 7.0, Both), (4.92, -5.0, Both),
        (5.08, 0.0, Both)]);
    let long = sample(t, &[(5.1, 1.0, Both), (5.6, 1.28, Both), (SNAP, 1.38, Both),
        (SNAP + 0.05, 0.85, Out), (SNAP + 0.16, 1.0, Both)]);
    (off, long)
}

/// Middle of the laptop from the feet, ahead, for either of the two.
fn spot(cue: &Cue) -> f64 {
    cue.gap / (1.0 + cue.peer)
}

fn pose(cue: &Cue) -> Pose {
    let (t, lead) = (cue.t, cue.lead);
    let table = [&WATCHING, &HELPING, &PULLING][cue.way];
    // After the crash one of them needs a little longer for everything.
    let slow = if cue.way > HELP && !lead {
        0.24 * hold(t, 6.35, 8.8, 0.3)
    } else {
        0.0
    };
    let mut act = Act::at(t - slow, &table[usize::from(!lead)]);
    let sits = seat(cue);
    // In a hop up to the laptop, in a hop back.
    let late = if lead { 0.0 } else { 0.12 };
    let size = if lead { 1.0 } else { cue.peer };
    let near = (spot(cue) - HALF * size - 44.0).max(0.0);
    act.x += near * (rise(t, 0.3 + late, 0.52 + late) - rise(t, 9.4 + late, 9.62 + late));
    if near > 0.5 {
        hop(&mut act, t, 0.3 + late, 0.52 + late, 6.0);
        hop(&mut act, t, 9.4 + late, 9.62 + late, 6.0);
    }
    act.crouch += 11.0 * sits;
    act.spread += 3.0 * sits;

    let (mut off, mut long) = (0.0, 1.0);
    // How firmly the front hand holds the edge.
    let mut grip = if lead {
        hold(t, 0.12, 9.8, 0.16)
    } else {
        hold(t, 1.0, 9.25, 0.3)
    };
    let mut high = EDGE;
    let mut inside = 0.0;
    let mut cheeks = 0.0;
    match cue.way {
        FILM => {
            laugh(&mut act, t, 2.4 + 1.5 * late, 3.4 + late, !lead);
            laugh(&mut act, t, 7.5 + 1.5 * late, 8.8, !lead);
            let fright = SCARE + 0.3 * late;
            let high = if lead { 19.0 } else { 23.0 };
            spring(&mut act, t, (fright + 0.03, fright + 0.38), high, 0.0);
            let shock = hold(t, fright, 6.5, 0.07);
            act.crouch *= 1.0 - 0.8 * bump(t, fright, fright + 0.42);
            act.up[0] +=
                24.0 * shock * (1.0 - rise(t, 6.05, 6.3)) - 4.0 * rise(t, 6.05, 6.3) * shock;
            act.up[1] += 24.0 * shock * (1.0 - rise(t, 6.05, 6.3));
            grip *= 1.0 - hold(t, fright - 0.02, if lead { 6.2 } else { 7.6 }, 0.1);
            if (6.2..7.05).contains(&t) {
                act.shake += 0.9 * (t * 62.0).sin();
            }
        }
        HELP => {
            if lead {
                let busy = hold(t, 1.2, WRONG[0], 0.1)
                    + 1.5 * hold(t, 2.65, WRONG[1], 0.1)
                    + 0.8 * hold(t, 7.2, 8.9, 0.15);
                high += 4.5 * busy * (t * 24.0).sin().abs();
                act.up[0] += 5.0 * busy * (t * 24.0).cos().abs() - 3.0 * busy;
                act.lean += 0.012 * busy * (t * 24.0).sin();
                inside += 9.0 * busy.min(1.0);
                // No idea.
                let think = hold(t, 3.62, 4.95, 0.2);
                grip *= 1.0 - think;
                act.over[1] += (18.0 + 1.5 * (t * 6.0).sin()) * think;
                under_the_eyes(&mut act, 1);
                // Hands off my keys.
                let miffed = hold(t, 7.72, 8.12, 0.07);
                act.look.x += 3.0 * miffed;
                act.look.y -= 3.0 * miffed;
                if miffed > 0.4 {
                    act.mood = [Flat; 2];
                }
                hop(&mut act, t, 5.42, 5.66, 13.0);
                hop(&mut act, t, 5.86, 6.06, 9.0);
            } else {
                // There! And one key.
                let shows = hold(t, 3.85, 4.72, 0.18);
                high += 17.0 * shows + 1.5 * shows * (t * 13.0).sin();
                inside += 6.0 * shows;
                let press = sample(
                    t,
                    &[
                        (4.72, 0.0, Both),
                        (4.86, 13.0, Out),
                        (5.0, 0.0, In),
                        (5.3, 0.0, Both),
                        (7.4, 0.0, Both),
                        (7.54, 13.0, Out),
                        (7.66, 0.0, In),
                    ],
                );
                high += press;
                inside += 9.0 * (hold(t, 4.7, 5.35, 0.12) + hold(t, 7.3, 7.95, 0.12));
                hop(&mut act, t, 5.5, 5.72, 10.0);
                hop(&mut act, t, 5.92, 6.12, 12.0);
            }
            let joy = hold(t, 5.38 + 0.6 * late, 6.6 + late, 0.12);
            grip *= 1.0 - joy;
            act.up[0] += 23.0 * joy;
            act.up[1] += 23.0 * joy;
            act.crouch *= 1.0 - 0.6 * joy;
            // A nod to each other.
            let nod = bump(t, 6.72, 7.0) + bump(t, 7.0, 7.24);
            act.sq -= 0.07 * nod;
        }
        _ => {
            (off, long) = tugged(t);
            let mine = if lead { -off } else { off };
            let pull = (mine / 11.0).clamp(-1.0, 1.0);
            // Backwards with it, or dragged along by it.
            act.lean -= if pull > 0.0 { 0.17 } else { 0.13 } * pull;
            act.up[0] += 7.0 * pull.abs();
            let both = rise(t, 5.1, 5.6) * (1.0 - rise(t, SNAP, SNAP + 0.03));
            act.lean -= 0.25 * both;
            act.shake += 0.9 * both * (t * 66.0).sin();
            act.up[0] += 8.0 * both;
            // Nothing left to hold on to.
            hop(&mut act, t, SNAP + 0.02, SNAP + 0.3, 9.0);
            #[rustfmt::skip]
            let thrown = sample(t - slow, &[(SNAP, 0.0, Both), (SNAP + 0.3, -17.0, Out),
                (7.2, -17.0, Both), (7.5, 0.0, Both)]);
            act.x += thrown;
            act.lean -= 0.3 * hold(t, SNAP, SNAP + 0.55, 0.1);
            act.stride(
                (7.2 + slow, 7.5 + slow),
                (act.x - thrown - 17.0, act.x - thrown),
            );
            grip *= 1.0 - hold(t, SNAP - 0.01, 7.62, 0.06);
            for side in [0, 1] {
                act.up[side] += 22.0 * hold(t, SNAP, SNAP + 0.5, 0.1);
            }
            // Sorry. No, me.
            cheeks = hold(t, 6.95, 8.9, 0.25);
        }
    }
    let ahead = if lead { off } else { -off * cue.peer };
    let mut middle = Vec2::new(spot(cue), 0.0);
    if lead {
        middle = carried(cue);
        // Opened and closed by hand, at the upper corner of the lid.
        let lifts = on_the_lid(cue);
        high += (EDGE + 28.0 * lid(cue) + 1.0 - high) * lifts;
        inside += 5.0 * lifts;
        // Behind the back a hand is short.
        let hidden = 1.0 - rise(t, 0.3, OUT[1]) + rise(t, AWAY[1], 9.62);
        act.arm[1] *= 1.0 - 0.7 * hold(t, 0.06, 0.4, 0.12).max(hold(t, 9.52, 9.9, 0.1));
        grip *= 1.0 - hidden.clamp(0.0, 1.0);
    }
    let edge = middle.x + ahead - HALF * long * size + 3.0 + inside * size;
    let at = Vec2::new(CX + edge, GROUND - middle.y - high * size);
    act.touch(1, at, grip.clamp(0.0, 1.0));
    let mut pose = act.pose();
    pose.cheeks = cheeks;
    pose
}

const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const NIGHT: u32 = 0x1F2A3E;
const SKY: u32 = 0x9FD4E8;
const GREEN: u32 = 0x4DB56A;

/// The case with its lid, wherever the story has taken it.
fn laptop(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    if !(OUT[0]..AWAY[2]).contains(&t) {
        return;
    }
    let at = carried(cue);
    let (mut x, mut y) = (CX + at.x, GROUND - at.y);
    let lid = lid(cue);
    let (mut long, mut turn) = (1.0, 0.0);
    match cue.way {
        FILM => {
            y -= 5.0 * bump(t, SCARE, SCARE + 0.16) + 3.0 * bump(t, SHUT, SHUT + 0.12);
        }
        HELP => y -= 3.0 * bump(t, RIGHT, RIGHT + 0.14),
        _ => {
            let (off, longer) = tugged(t);
            x += off;
            long = longer;
            let u = part(t, SNAP, 6.55);
            if u > 0.0 && u < 1.0 {
                y -= 68.0 * 4.0 * u * (1.0 - u);
                turn = 2.0 * PI * Lin.at(u);
            }
            y -= 9.0 * bump(t, 6.55, 6.73) + 3.0 * bump(t, 6.73, 6.83);
        }
    }
    let half = f64::from(px(HALF * long));
    let b = &mut *stage.brush;
    if turn != 0.0 {
        // Closed, turning in the air.
        let row = "X".repeat(half as usize);
        let light = "L".repeat(half as usize);
        let art = [light.as_str(), row.as_str(), row.as_str()];
        let colors = [(b'X', CASE), (b'L', CASE_LIGHT)];
        b.art(x, y - 6.0, &Art::new(&art, &colors).turn(turn));
        return;
    }
    let (x, y) = (f64::from(px(x)), f64::from(px(y)));
    let high = px(15.0 * lid) * 2;
    if high > 2 {
        let wide = 2 * (half as i32 - 2);
        let top = y - 6.0 - f64::from(high);
        b.bar(x - half + 2.0, top, wide, high, CASE_DARK);
        b.bar(x - half + 2.0, top, wide, 2, CASE);
        if high >= 24 {
            screen(b, cue, x, top + 2.0, wide - 4, high - 4);
        }
    } else {
        b.bar(x - half, y - 8.0, 2 * half as i32, 4, CASE);
        b.bar(x - half, y - 8.0, 2 * half as i32, 2, CASE_LIGHT);
    }
    b.bar(x - half, y - 6.0, 2 * half as i32, 4, CASE_LIGHT);
    b.bar(x - half + 2.0, y - 4.0, 2 * half as i32 - 4, 2, CASE);
    b.bar(x - half + 1.0, y - 2.0, 2 * half as i32 - 2, 2, CASE_DARK);
}

#[rustfmt::skip]
const HERO: [&str; 5] = [".XXXXX.", ".XIXIX.", "XXXXXXX", ".XXXXX.", ".X...X."];
const GHOST: [&str; 8] = [
    "..XXXXXXX..",
    ".XXXXXXXXX.",
    "XXIIXXXIIXX",
    "XXIIXXXIIXX",
    "XXXXXXXXXXX",
    "XXXIIIIIXXX",
    ".XXIIIIIXX.",
    "..XXIIIXX..",
];
const TICK: [&str; 5] = ["......XX", ".....XX.", "XX..XX..", ".XXXX...", "..XX...."];
const CROSS: [&str; 5] = ["XX..XX", ".XXXX.", "..XX..", ".XXXX.", "XX..XX"];

/// What is on: `x` is the middle of the picture, `y` its upper edge.
fn screen(b: &mut Brush<'_>, cue: &Cue, x: f64, y: f64, w: i32, h: i32) {
    let t = cue.t;
    let left = x - f64::from(w) / 2.0;
    let floor = y + f64::from(h) - 4.0;
    match cue.way {
        FILM if t < 3.75 => {
            b.bar(left, y, w, h, SKY);
            b.bar(left, floor, w, 4, 0x6BB37A);
            // A hero, and a banana skin.
            let go = part(t, 1.2, SLIP);
            let hx = x - 15.0 + 20.0 * go;
            b.bar(x + 6.0, floor - 2.0, 4, 2, 0xF6D34B);
            let colors = [(b'X', 0xD97757), (b'I', 0x1B1B1B)];
            let hero = Art::new(&HERO, &colors);
            if t < SLIP {
                let step = 4.0 * (go * 5.0 * PI).sin().abs();
                b.art(hx, floor - 5.0 - step, &hero);
            } else {
                let u = part(t, SLIP, 2.72);
                let up = 11.0 * 4.0 * u * (1.0 - u);
                let spin = hero.turn(-1.5 * PI * Out.at(u));
                b.art(hx + 6.0 * u, floor - 5.0 - up, &spin);
                if let Some(u) = life(t, 2.72, 0.8) {
                    for i in 0..3 {
                        let a = 7.0 * u + 2.1 * f64::from(i);
                        b.star(
                            hx + 6.0 + 8.0 * a.cos(),
                            floor - 13.0 + 2.0 * a.sin(),
                            1,
                            GOLD,
                        );
                    }
                }
            }
        }
        FILM => {
            // Night falls. Something looks out of it.
            b.bar(left, y, w, h, NIGHT);
            b.disc(x + 13.0, y + 6.0, 4.0, 0xF3E7B0);
            if t < SCARE {
                let near = part(t, 4.2, SCARE);
                if near > 0.0 && !(4.75..4.85).contains(&t) {
                    let wide = 3.0 + 2.0 * near;
                    for side in [-1.0, 1.0] {
                        b.bar(
                            x + side * wide - 1.0,
                            floor - 8.0 - 3.0 * near,
                            2,
                            2,
                            0xF2D46B,
                        );
                    }
                }
            } else {
                let grown = 0.5 + 0.7 * Out.at(part(t, SCARE, SCARE + 0.1));
                let back = if (t * 16.0) as i64 % 2 == 0 {
                    ALARM
                } else {
                    NIGHT
                };
                b.bar(left, y, w, h, back);
                let colors = [(b'X', 0xF3F1EA), (b'I', 0x1B1B1B)];
                let art = Art::new(&GHOST, &colors).size(grown, grown);
                b.art(x, y + f64::from(h) / 2.0, &art);
            }
        }
        HELP => {
            let good = t >= RIGHT;
            let bad = WRONG.iter().any(|at| (*at..at + 0.32).contains(&t));
            let back = match () {
                () if bad => 0x8E2438,
                () if (RIGHT..RIGHT + 0.12).contains(&t) => 0xBFEFCB,
                () => NIGHT,
            };
            b.bar(left, y, w, h, back);
            // Lines of code; the third one is wrong.
            #[rustfmt::skip]
            let written = sample(t, &[(1.2, 0.0, Lin), (WRONG[0], 3.0, Lin), (2.65, 2.4, Lin),
                (WRONG[1], 3.0, Lin), (7.2, 3.0, Lin), (8.8, 5.0, Lin)]);
            for (i, (long, ink)) in [
                (26.0, 0x8FE3A5),
                (18.0, 0x9FD4E8),
                (30.0, 0xE9C46A),
                (22.0, 0x8FE3A5),
                (14.0, 0x9FD4E8),
            ]
            .into_iter()
            .enumerate()
            {
                let done = (written - i as f64).clamp(0.0, 1.0);
                let indent = [0.0, 4.0, 4.0, 4.0, 0.0][i];
                let at = (left + 4.0 + indent, y + 3.0 + 4.0 * i as f64);
                b.bar(at.0, at.1, px(long * done / 2.0) * 2, 2, ink);
                if i == 2 && (WRONG[0]..RIGHT).contains(&t) {
                    for n in 0..5 {
                        let up = f64::from(n % 2) * 2.0;
                        b.bar(
                            at.0 + 8.0 + 4.0 * f64::from(n),
                            at.1 + 2.0 + up,
                            4,
                            2,
                            ALARM,
                        );
                    }
                }
            }
            if bad {
                let ink = [(b'X', 0xFFFFFF)];
                b.art(x, y + 13.0, &Art::new(&CROSS, &ink));
            }
            if good && t < 7.1 {
                b.bar(x - 11.0, y + 5.0, 22, 16, GREEN);
                let ink = [(b'X', 0xFFFFFF)];
                b.art(x, y + 13.0, &Art::new(&TICK, &ink).sign());
            }
        }
        _ if t < SNAP => {
            // The ball does not care who holds the laptop.
            b.bar(left, y, w, h, 0x24323F);
            b.bar(left, floor + 2.0, w, 2, 0x4C6070);
            let fall = ((t * 1.45) % 1.0 * 2.0 - 1.0).powi(2);
            let bx = x + 14.0 * (t * 1.3).sin();
            b.disc(bx, y + 5.0 + 15.0 * fall, 4.0, 0xF2BC4B);
            b.bar(bx - 7.0, floor, 14, 2, 0x9FD4E8);
        }
        _ => {
            b.bar(left, y, w, h, 0xF7E3E6);
            let beat = 2.0 * (t * 8.0).sin().max(0.0);
            let ink = [(b'X', ALARM), (b'L', 0xFFB3BF), (b'D', 0xB5284A)];
            b.art(x, y + 13.0 - beat, &Art::new(&comfort::BIG_HEART, &ink));
        }
    }
}

fn extras(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    let head = stage.head();
    match cue.way {
        FILM => {
            let fright = SCARE + if cue.lead { 0.0 } else { 0.04 };
            #[rustfmt::skip]
            let k = sample(t, &[(fright, 0.0, Both), (fright + 0.08, 1.2, Out),
                (6.0, 1.0, Both), (6.1, 0.0, Both)]);
            stage.brush.bang(head.x, head.y - 5.0, k, ALARM);
        }
        HELP if cue.lead => {
            // Out of the screen and all over the place.
            let x = CX + spot(cue);
            for i in 0..12 {
                let k = f64::from(i);
                if let Some(u) = life(t, RIGHT + 0.03 * k, 1.1) {
                    let side = (k * 2.4).sin();
                    let at = x + side * (8.0 + 36.0 * Out.at(u));
                    let up = 30.0 + (46.0 + 18.0 * (k * 1.7).cos()) * 2.6 * u * (1.25 - u);
                    if up > 3.0 {
                        let ink = [GOLD, ALARM, GREEN, 0x609BD5][i as usize % 4];
                        let flat = if (t * 9.0 + k) as i64 % 2 == 0 { 4 } else { 2 };
                        stage.brush.bar(at, GROUND - up, 4, flat, ink);
                    }
                }
            }
        }
        HELP => {
            #[rustfmt::skip]
            let k = sample(t, &[(3.66, 0.0, Both), (3.78, 1.0, Over), (4.2, 1.0, Both),
                (4.3, 0.0, Both)]);
            stage.brush.bang(head.x, head.y - 5.0, k, GOLD);
        }
        _ => {
            if cue.lead {
                let x = CX + spot(cue);
                five::spark(stage, x, GROUND - 14.0, (t - SNAP) / 0.45, 8, 34.0);
                stage.brush.kick(x, GROUND, (t - 6.55) / 0.4, 30.0, 6);
            }
            if (5.2..SNAP).contains(&t) || (4.0..4.2).contains(&t) {
                let u = (t * 3.1 + if cue.lead { 0.0 } else { 0.4 }).fract();
                let back = f64::from(stage.body.left);
                stage
                    .brush
                    .drop(back - 4.0 - 10.0 * u, head.y + 4.0 - 8.0 * u + 18.0 * u * u);
            }
        }
    }
}
