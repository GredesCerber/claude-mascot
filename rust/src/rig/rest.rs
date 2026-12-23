//! Sitting, sleeping and getting up again.
//!
//! A rest can begin low: `Rest` remembers how deep the last picture already
//! was, so a pet that turns over from its seat into sleep never stands up in
//! between. A pet that is only shown, without a past, rests as if for long.
use super::acts::{ambient, attend, bump, courtesy, ease};
use super::keys::{sample, Ease::*};
use super::{Pose, Shown};
use crate::engine::{Pet, State};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

/// How far the hip goes down on the ground: four paws still show.
const SEAT: f64 = 12.0;
/// The same on the rim of a window, where the legs hang over it.
const BENCH: f64 = 15.0;
/// How far they hang.
const HANG: f64 = 14.0;
/// From closing eyes to the first deep breath.
const DOZE: f64 = 2.15;
/// Standing up, awake.
const RISE: f64 = 0.55;

/// What the last change of state left to begin with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rest {
    /// Depth of the hip in the last picture.
    pub(super) depth: f64,
    /// The eyes have to open first.
    pub(super) drowsy: bool,
    /// The state's clock when it began, if not with the state: a pet that has
    /// come over a rim is idle for a while before it gets up.
    pub(super) late: f64,
}

/// States that stay down.
pub(super) fn rests(state: State) -> bool {
    matches!(state, State::Sit | State::Sleep)
}

impl Rest {
    pub fn after(last: &Shown, old: Option<Self>, next: State, held: bool) -> Self {
        let state = last.drawn.state;
        let clock = last.clock - old.map_or(0.0, |rest| rest.late);
        let rising = last.waking || old.is_some_and(|rest| rest.depth > 0.0 && clock < 2.0 * RISE);
        let ground = !last.drawn.held && !super::airborne(state) && state != State::Climb;
        // Some climbs end on the backside.
        let low = !held
            && (ground && (rests(next) || rests(state) || rising)
                || last.finish && super::stands(next));
        Self {
            depth: if low {
                (-last.pose.y).clamp(0.0, BENCH)
            } else {
                0.0
            },
            drowsy: low
                && (state == State::Sleep && last.pose.open < 0.5
                    || rising && old.is_some_and(|rest| rest.drowsy) && clock < 0.4),
            late: 0.0,
        }
    }
}

/// On top of a window the legs find room in front of it.
fn on_a_rim(p: &Pet) -> bool {
    p.surface.is_some()
}

/// Clock of a rest and the depth it started from.
fn since(p: &Pet) -> (f64, f64, bool) {
    match p.rig.rest {
        Some(rest) => (p.state_time - rest.late, rest.depth, rest.drowsy),
        None => (p.state_time + 10.0, SEAT, false),
    }
}

pub(super) fn sit(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let (t, depth, drowsy) = since(p);
    let rim = on_a_rim(p);
    let seat = if rim { BENCH } else { SEAT };
    // A pet that is down already has no weight left to drop.
    let fresh = (1.0 - depth / SEAT).clamp(0.0, 1.0);
    let down = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.11, -0.12, Both),
            (0.37, 1.0, In),
            (0.47, 0.90, Out),
            (0.58, 1.0, In),
        ],
    );
    pose.y = -(depth + (seat - depth) * down);
    let settled = ease(t / 0.4);
    pose.sq = 1.0 - 0.04 * settled
        + fresh
            * sample(
                t,
                &[
                    (0.0, 0.0, Both),
                    (0.11, 0.045, Both),
                    (0.30, 0.055, Both),
                    (0.39, -0.17, Out),
                    (0.53, 0.05, Both),
                    (0.68, -0.02, Both),
                    (0.82, 0.0, Both),
                ],
            );
    pose.lean = fresh
        * sample(
            t,
            &[
                (0.0, 0.0, Both),
                (0.22, 0.05, Both),
                (0.40, -0.02, Both),
                (0.55, 0.0, Both),
            ],
        );
    // The arms float while the seat drops and are the last to come to rest.
    let arms = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.12, -2.0, Both),
            (0.34, 8.0, Both),
            (0.46, -10.0, In),
            (0.60, -5.0, Both),
            (0.74, -7.0, Both),
        ],
    );
    let arms = arms * fresh - 7.0 * settled * (1.0 - fresh);
    pose.hands = [Vec2::new(1.0 * settled, arms); 2];
    pose.look.y = 2.5
        * fresh
        * sample(
            t,
            &[
                (0.0, 0.0, Both),
                (0.15, 1.0, Both),
                (0.36, 1.0, Both),
                (0.60, 0.0, Both),
            ],
        );
    let out = ease((t - 0.08) / 0.28);
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        foot.x = [-3.0, -1.0, 1.0, 3.0][i] * out;
        if rim {
            // Over the rim, one leg after the other.
            let over = ease((t - 0.30 - 0.05 * [0.0, 1.0, 1.0, 2.0][i]) / 0.20);
            foot.y = -HANG * over;
        }
    }
    // Not quite right yet: a shuffle to both sides, each with a small heave.
    let shuffle = ease((t - 0.86) / 0.10) * (1.0 - ease((t - 1.48) / 0.12));
    let side = ((t - 0.86) / 0.62 * TAU).sin() * shuffle;
    pose.x += 2.6 * side;
    pose.lean += 0.05 * side;
    pose.y += 1.3 * side.abs();
    pose.sq += 0.02 * side.abs();
    pose.hands[0].y += 3.0 * side;
    pose.hands[1].y -= 3.0 * side;

    let calm = ease((t - 1.5) / 0.7);
    ambient(
        p,
        &mut pose,
        if p.social.is_none() { calm } else { 0.0 },
        0.6,
    );
    let clock = p.time + p.id.wrapping_sub(1) as f64 % 120.0 * 1.7;
    if rim {
        // The legs swing, sometimes more, sometimes almost not at all.
        let size = calm * (0.25 + 0.75 * (clock * 0.42).sin().powi(2));
        for (i, foot) in pose.feet.iter_mut().enumerate() {
            let beat = clock * 4.6 - 0.55 * i as f64;
            let turn = beat.sin() * size;
            foot.x += 5.5 * turn;
            foot.y += 2.5 * turn * turn;
        }
    } else {
        // A paw beats time to a tune nobody else hears.
        let part = (clock / 7.0).fract() * 7.0;
        let tune = calm * ease((part - 3.0) / 0.2) * (1.0 - ease((part - 4.6) / 0.2));
        let tap = tune * (part * TAU * 1.25).sin().max(0.0);
        pose.feet[3].y += 3.0 * tap;
        pose.feet[3].x += 1.5 * tap;
    }
    pose.cheeks = settled;
    if drowsy {
        pose.open *= blinking_awake(t);
    }
    attend(p, &mut pose);
    courtesy(p, &mut pose);
    bump(p, &mut pose);
    pose
}

/// Eyes that open, fall shut once more and stay open.
fn blinking_awake(t: f64) -> f64 {
    sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.22, 0.0, Both),
            (0.42, 0.6, Both),
            (0.54, 0.0, Both),
            (0.60, 0.0, Both),
            (0.76, 1.0, Both),
        ],
    )
}

/// Seconds of real sleep; none while the pet is still nodding off.
pub(crate) fn asleep(p: &Pet) -> Option<f64> {
    if p.rig.rest.is_none() {
        return Some(p.state_time);
    }
    (p.state_time >= DOZE).then_some(p.state_time - DOZE)
}

/// One slow breath; the letters over the head keep the same time.
pub(crate) fn breath(p: &Pet) -> f64 {
    [3.5, 2.75, 4.5, 3.0][p.motion_profile()]
}

pub(super) fn sleep(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let (t, depth, _) = since(p);
    let fresh = (1.0 - depth / SEAT).clamp(0.0, 1.0);
    // The head sinks, falls, is jerked up: who, me? Then it all melts down.
    let nod = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.45, 0.15, Both),
            (0.60, 0.05, Both),
            (0.97, 1.0, In),
            (1.06, -0.45, Out),
            (1.20, -0.12, Both),
            (1.40, 0.0, Both),
            (1.70, 0.45, Both),
            (1.95, 0.0, Both),
        ],
    );
    let down = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.97, 0.20, In),
            (1.06, -0.05, Out),
            (1.36, 0.0, Both),
            (1.88, 1.0, In),
        ],
    );
    pose.y = -(depth + (SEAT - depth) * down);
    let flat = ease((t - 1.40) / 0.55);
    pose.sq = 1.0 - 0.04 * (1.0 - fresh) * (1.0 - flat) - 0.13 * flat - 0.10 * nod
        + (0.35 + 0.65 * fresh)
            * sample(
                t,
                &[
                    (1.70, 0.0, Both),
                    (1.92, -0.10, Out),
                    (2.12, 0.035, Both),
                    (2.36, 0.0, Both),
                ],
            );
    pose.lean = 0.075 * nod
        + sample(
            t,
            &[
                (1.45, 0.0, Both),
                (1.80, -0.055, Both),
                (2.05, 0.035, Both),
                (2.45, 0.02, Both),
            ],
        );
    pose.x = 2.0 * nod;
    let limp = ease(t / 0.6) * 0.45 + 0.55 * ease((t - 1.45) / 0.40);
    pose.hands = [Vec2::new(2.0 * limp, -8.0 * limp - 5.0 * nod); 2];
    pose.look = Vec2::new(1.0 * nod, 3.0 * nod.max(0.0));
    pose.open = sample(
        t,
        &[
            (0.0, 1.0, Both),
            (0.30, 0.50, Both),
            (0.42, 0.0, Both),
            (0.50, 0.0, Both),
            (0.62, 0.55, Both),
            (0.88, 0.0, Both),
            (1.00, 0.0, Both),
            (1.07, 1.25, Out),
            (1.24, 1.10, Both),
            (1.42, 0.45, Both),
            (1.60, 0.40, Both),
            (1.76, 0.0, Both),
        ],
    );
    pose.feet = std::array::from_fn(|i| Vec2::new([-4.0, -1.0, 1.0, 4.0][i] * flat, 0.0));
    pose.cheeks = (1.0 - fresh) * (1.0 - flat);
    if let Some(slept) = asleep(p) {
        let calm = if p.rig.rest.is_some() {
            ease(slept / 1.2)
        } else {
            1.0
        };
        // Out slowly while the letters rise, a rest, and in again.
        let phase = (slept / breath(p)).fract();
        let full = 1.0 - ease(phase / 0.46) + ease((phase - 0.56) / 0.44);
        pose.sq += calm * 0.085 * full;
        for hand in &mut pose.hands {
            hand.y += calm * 2.0 * full;
        }
        // Somebody is running in a dream.
        let span = 9.6 + 1.9 * p.motion_profile() as f64;
        let q = (slept.rem_euclid(span) - 6.4) / 0.62;
        if (0.0..1.0).contains(&q) {
            let k = (PI * q).sin();
            let kick = k * (q * 3.0 * PI).sin();
            pose.feet[3].x += 4.0 * kick;
            pose.feet[2].x -= 3.0 * kick;
            pose.hands[1].y += 5.0 * kick.abs();
            pose.lean += 0.03 * k;
            pose.sq -= 0.03 * k;
        }
    }
    bump(p, &mut pose);
    pose
}

/// Add getting up to a standing pose: push off, come up a little too far,
/// settle. Out of sleep it takes longer and is half a stretch.
pub(super) fn get_up(p: &Pet, pose: &mut Pose) {
    let Some(rest) = p.rig.rest.filter(|rest| rest.depth > 0.0) else {
        return;
    };
    let moving = super::gait(p.state);
    let pace = match (moving, rest.drowsy) {
        (true, _) => 0.7,
        (false, true) => 1.6,
        (false, false) => 1.0,
    };
    let t = (p.state_time - rest.late) / pace;
    if t >= 2.0 * RISE {
        return;
    }
    let up = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.10, -0.05, Both),
            (0.34, 1.12, Both),
            (0.46, 0.96, Both),
            (RISE, 1.0, Both),
        ],
    );
    let weight = rest.depth / SEAT;
    pose.y -= rest.depth * (1.0 - up);
    pose.sq += weight
        * sample(
            t,
            &[
                (0.0, 0.0, Both),
                (0.11, -0.06, Both),
                (0.30, 0.05, Both),
                (0.44, -0.025, Both),
                (RISE, 0.0, Both),
            ],
        );
    if moving {
        return;
    }
    pose.lean += weight
        * sample(
            t,
            &[(0.0, 0.0, Both), (0.12, 0.05, Both), (0.40, 0.0, Both)],
        );
    let arms = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.10, -4.0, Both),
            (0.34, if rest.drowsy { 17.0 } else { 5.0 }, Both),
            (0.44, if rest.drowsy { 15.0 } else { 0.0 }, Both),
            (RISE, 0.0, Both),
        ],
    );
    for hand in &mut pose.hands {
        hand.y += weight * arms;
    }
    if rest.drowsy {
        pose.open *= blinking_awake(p.state_time);
    }
}
