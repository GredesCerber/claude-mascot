//! Target poses of the base states. Pure functions of the pet.
use super::keys::{
    sample,
    Ease::{Both, Out},
};
use super::{facing, scale, variant, Action, Pose};
pub(super) use crate::engine::corner_ease as ease;
use crate::engine::{BalancePace, Pet, State, GRAVITY};
use crate::social::{SocialRole, SIGN_OFF_DURATION};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

/// Smooth 0-1-0: rises from `from`, holds for `len`, then falls.
fn pulse(t: f64, from: f64, len: f64, ramp: f64) -> f64 {
    ease((t - from) / ramp) * (1.0 - ease((t - from - len) / ramp))
}

/// Eyelids: the pet's own blink schedule, closing and opening within a beat.
fn lids(p: &Pet) -> f64 {
    let t = if p.time.is_finite() {
        p.time.max(0.0) * 12.0 + 1e-8
    } else {
        0.0
    };
    if !crate::render::blinks(p.id, t.floor() as u64) {
        return 1.0;
    }
    let phase = t.fract();
    1.0 - ease(phase / 0.25) * (1.0 - ease((phase - 0.72) / 0.28))
}

fn gaze(p: &Pet) -> Vec2 {
    let axis = |v: f64| {
        if v.is_finite() {
            v.clamp(-1.0, 1.0)
        } else {
            0.0
        }
    };
    Vec2::new(axis(p.gaze.x) * facing(p), axis(p.gaze.y))
}

/// Eyes and head follow the engine's gaze in every state.
pub(super) fn attend(p: &Pet, pose: &mut Pose) {
    let g = gaze(p);
    pose.look.x = (pose.look.x + g.x * 4.0).clamp(-6.0, 6.0);
    pose.look.y = (pose.look.y + g.y * 3.0).clamp(-4.0, 5.0);
    pose.open *= lids(p);
}

/// The palm or nod that ends a pair scene, and the nod on returning.
pub(super) fn courtesy(p: &Pet, pose: &mut Pose) {
    let mut nod = 0.0;
    if let Some(age) = p.returning_nod_age() {
        nod = 0.35 + 0.65 * (PI * age / (2.0 / 12.0)).sin();
    }
    if let Some(cue) = p.sign_off.filter(|_| p.social.is_none()) {
        let t = p.time - cue.started;
        if (0.0..SIGN_OFF_DURATION).contains(&t) {
            if cue.role == SocialRole::Partner {
                let u = (t - 2.0 / 12.0) / (SIGN_OFF_DURATION - 2.0 / 12.0);
                if u >= 0.0 {
                    nod = (PI * u).sin().max(0.2);
                    pose.eyes_both(|eye| eye.happy = 1.0);
                }
            } else {
                let up = (PI * t / SIGN_OFF_DURATION).sin();
                let front = usize::from(cue.direction * facing(p) >= 0.0);
                pose.hands[front].y += 24.0 * up;
                pose.hands[front].x += 2.0 * up;
                pose.look.x += if front == 1 { 3.0 } else { -3.0 } * up;
            }
        }
    }
    pose.sq -= 0.11 * nod;
    pose.y -= 1.5 * nod;
}

/// Compression left over from bumps and strokes, outside of a landing.
pub(super) fn bump(p: &Pet, pose: &mut Pose) {
    let s = p.squash.clamp(0.0, 1.0);
    pose.sq *= 1.0 - 0.24 * s;
    pose.y -= 5.0 * s;
}

pub(super) fn idle(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    // Everything ambient fades in after the neutral pose has been shown.
    let calm = if p.social.is_none() {
        ease((p.state_time - 0.5) / 0.7)
    } else {
        0.0
    };
    ambient(p, &mut pose, calm, 1.0);
    balance(p, &mut pose);
    attend(p, &mut pose);
    courtesy(p, &mut pose);
    bump(p, &mut pose);
    pose
}

/// A pet that has nothing to do: it breathes and looks around, each in its own
/// way. `room` is how far the body may follow the eyes.
pub(super) fn ambient(p: &Pet, pose: &mut Pose, calm: f64, room: f64) {
    let profile = p.motion_profile();
    let clock = p.time * 12.0 + (p.id.wrapping_sub(1) % 120 * 17) as f64;
    let period = [40.0, 29.0, 51.0, 34.0][profile];
    let phase = clock / period * TAU;
    let mut breath = calm * (0.5 - 0.5 * phase.cos());
    let mut arms = calm * (0.5 - 0.5 * (phase - 0.8).cos());
    if p.catching_breath() {
        let gasp = pulse(p.state_time, 0.12, 0.16, 0.11);
        breath += 1.9 * gasp;
        arms += 2.0 * gasp;
    }
    pose.sq += 0.042 * breath;
    for hand in &mut pose.hands {
        hand.y += 2.2 * arms;
    }

    let g = gaze(p);
    let free = calm * (1.0 - (g.x.hypot(g.y) / 0.25).min(1.0));
    let span = [111.0, 85.0, 144.0, 67.0][profile];
    let beat = clock.rem_euclid(span);
    // Every third time the pet has its own way of passing the time instead.
    let habit = room >= 1.0 && (clock / span).floor().rem_euclid(3.0) == 2.0;
    if habit {
        fidget(profile, (beat - 9.0) / 12.0, free, pose);
    }
    let free = if habit { 0.0 } else { free };
    let ahead = free * pulse(beat, 9.0, [8.0, 5.0, 13.0, 9.0][profile], 1.9);
    let back = free * pulse(beat, span / 2.0, [6.0, 7.0, 9.0, 11.0][profile], 1.9);
    let side = ahead - back;
    // Eyes go first, the body follows and settles later.
    let follow = free
        * (pulse(beat, 10.2, [8.0, 5.0, 13.0, 9.0][profile], 3.0)
            - pulse(beat, span / 2.0 + 1.2, [6.0, 7.0, 9.0, 11.0][profile], 3.0));
    let (tilt, travel) = [(0.055, 3.0), (0.045, 2.5), (0.035, 2.0), (0.085, 4.0)][profile];
    let (tilt, travel) = (tilt * room, travel * room);
    pose.look.x += 4.5 * side;
    pose.lean += tilt * follow;
    pose.x += travel * follow;
    match profile {
        0 => pose.look.y -= 2.0 * back,
        1 => {
            // Two quick bounces on the spot while looking behind.
            let hop = back * (beat * PI / 3.0).sin().powi(2);
            pose.sq += 0.075 * hop - 0.03 * back;
            pose.y += 1.5 * hop;
            for hand in &mut pose.hands {
                hand.y += 7.0 * hop;
            }
        }
        2 => {
            pose.chin = ahead.max(back);
            pose.look.y -= 3.0 * pose.chin;
        }
        _ => {
            let front = usize::from(follow > 0.0);
            pose.hands[front].y += 15.0 * follow.abs();
            pose.sq += 0.04 * follow.abs();
            pose.open += 0.12 * side.abs();
        }
    }
    // A body that wants to see leans after its eyes.
    pose.lean += 0.022 * g.x * calm * room;
    pose.x += 1.5 * g.x * calm * room;
    pose.sq -= 0.02 * g.y * calm;
}

/// Two seconds of idleness: a tilted head over something curious, a foot that
/// cannot wait, a deep dreamy breath, a tune.
fn fidget(profile: usize, t: f64, size: f64, pose: &mut Pose) {
    let on = size * pulse(t, 0.0, 1.7, 0.16);
    if on <= 0.0 {
        return;
    }
    match profile {
        0 => {
            // The eyes first; the head thinks about it for a moment.
            let tilt = size * pulse(t, 0.4, 1.1, 0.25);
            pose.look.x += 4.0 * on;
            pose.look.y -= 2.5 * on;
            pose.lean += 0.10 * tilt;
            pose.skew += 0.08 * tilt;
            pose.x += 1.5 * tilt;
        }
        1 => {
            // Tap. Tap, tap.
            for from in [0.35, 0.80, 1.05] {
                let u = ((t - from) / 0.19).clamp(0.0, 1.0);
                pose.feet[3].y += 5.0 * size * (PI * u).sin();
            }
            pose.look.x += 3.5 * on;
            pose.look.y += 1.5 * on;
            pose.eyes_both(|eye| eye.flat = on);
            pose.sq -= 0.02 * on;
        }
        2 => {
            let deep = size * (0.5 - 0.5 * (TAU * (t / 1.8).clamp(0.0, 1.0)).cos());
            pose.sq += 0.05 * deep;
            pose.look.y -= 2.0 * deep;
            pose.open *= 1.0 - size * pulse(t, 0.45, 0.85, 0.3);
            for hand in &mut pose.hands {
                hand.y += 3.0 * deep;
            }
        }
        _ => {
            let beat = (TAU * t / 0.62).sin();
            pose.lean += 0.045 * on * beat;
            pose.x += 1.6 * on * beat;
            pose.eyes_both(|eye| eye.happy = on);
        }
    }
}

/// The window was pulled away underneath: the body stays behind, the arms
/// paddle and the free pair steps off the ground. The other pair never moves.
fn balance(p: &Pet, pose: &mut Pose) {
    let Some((side, t, length, pace)) = p.balance_cue() else {
        return;
    };
    let (size, step) = match pace {
        BalancePace::Slow => (0.5, 0.0),
        BalancePace::Medium => (0.85, 1.0),
        BalancePace::Fast => (1.25, 1.5),
    };
    let u = t / length;
    let side = side * facing(p);
    // Over at once, back slowly and a little past upright.
    let tip = size
        * sample(
            u,
            &[
                (0.0, 0.0, Both),
                (0.28, 1.0, Both),
                (0.50, 0.75, Both),
                (0.84, -0.22, Both),
                (1.0, 0.0, Both),
            ],
        );
    pose.x += 7.0 * side * tip;
    pose.lean += 0.11 * side * tip;
    pose.skew += 0.10 * side * tip;
    pose.sq -= 0.07 * tip.max(0.0);
    let live = pulse(u, 0.0, 0.68, 0.16) * size;
    let paddle = (t * 19.0).sin();
    let low = usize::from(side > 0.0);
    // The arm on the low side reaches out, the other one is thrown up.
    pose.hands[low].x += 5.0 * live;
    pose.hands[low].y += live * (-3.0 + 5.0 * paddle);
    pose.hands[1 - low].x += 2.0 * live;
    pose.hands[1 - low].y += live * (13.0 + 5.0 * paddle);
    if step > 0.0 {
        let lift = pulse(u, 0.02, 0.62, 0.17);
        let free = if side > 0.0 { [0, 1] } else { [2, 3] };
        for i in free {
            let late = [0.0, 0.12][i % 2];
            pose.feet[i].x += 5.0 * side * step * lift;
            pose.feet[i].y += (6.0 + 3.0 * step) * lift * (1.0 - late * paddle);
        }
    }
    pose.look.x += 2.5 * side * live;
    pose.open += 0.22 * live;
}

/// Part of the cycle a foot spends on the ground.
const STANCE: f64 = 0.60;
/// Part of the cycle between the two legs of one side.
const TRAIL: f64 = 0.06;

/// World distance of a full step cycle. A big pet takes longer, slower steps.
pub(crate) fn cycle(p: &Pet) -> f64 {
    [33.0, 31.0, 38.0, 35.0][p.motion_profile()] * scale(p).powf(0.8)
}

/// Cycles of the walk after this distance, before any shift.
pub(super) fn cycles(p: &Pet, distance: f64) -> f64 {
    // Start at mid-stance: one side already stands right, the other is passing.
    distance / cycle(p) + (STANCE + TRAIL) / 2.0
}

/// Half the way of a sole under the body.
fn reach(p: &Pet) -> f64 {
    STANCE * cycle(p) / scale(p) / 2.0
}

/// The four feet at one moment of the cycle.
fn steps(f: f64, reach: f64) -> [Vec2; 4] {
    std::array::from_fn(|i| {
        // The two legs of a side step together, the rear one just behind.
        let late = if i % 2 == 0 { TRAIL } else { 0.0 };
        let f = (f + 0.5 * (i / 2) as f64 - late).rem_euclid(1.0);
        if f < STANCE {
            // Exactly the ground's speed under the body.
            Vec2::new(reach * (1.0 - 2.0 * f / STANCE), 0.0)
        } else {
            let v = (f - STANCE) / (1.0 - STANCE);
            Vec2::new(reach * (2.0 * ease(v) - 1.0), 6.5 * (PI * v).sin())
        }
    })
}

/// Where a walk goes on after turning round, and whether `old`, the last
/// picture seen from the new side, really was a step of it. A mirrored step is
/// the same step backwards with the pairs swapped, so every sole has its place
/// in the new cycle too, the planted ones on the spot.
pub(super) fn reversed(p: &Pet, cycles: f64, old: &Pose) -> (f64, bool) {
    let begin = STANCE + TRAIL - 0.5 - cycles;
    let same = steps(begin, reach(p))
        .iter()
        .zip(&old.feet)
        .all(|(a, b)| (a.x - b.x).hypot(a.y - b.y) < 0.5);
    (begin, same)
}

pub(super) fn walk(p: &Pet, distance: f64) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let length = cycle(p);
    let f = (cycles(p, distance) + p.rig.phase).rem_euclid(1.0);
    pose.feet = steps(f, reach(p));
    let bounce = [1.0, 1.35, 0.8, 1.05][p.motion_profile()];
    // Two weight transfers per cycle: sink on the contact, rise on passing.
    let step = 2.0 * TAU * f;
    pose.y = bounce * (0.4 - 1.7 * (step - 0.55).cos());
    pose.sq = 1.0 - 0.032 * bounce * (step - 0.25).cos();
    pose.lean = 0.075 + 0.022 * (step - 0.9).sin();
    pose.x = 1.5 + 0.8 * (step + 0.6).sin();
    let swing = (TAU * f).cos();
    pose.hands = [
        Vec2::new(-3.5 * swing, 1.0 + 3.0 * swing),
        Vec2::new(-3.5 * swing, 1.0 - 3.0 * swing),
    ];
    pose.look.x = 3.0;
    if p.motion_profile() == 3 {
        pose.look.x += 1.5 * (TAU * distance / length / 3.0).sin();
    }
    attend(p, &mut pose);
    courtesy(p, &mut pose);
    bump(p, &mut pose);
    pose
}

/// Anticipation: sink over the feet, arms back, eyes on the target.
pub(super) fn crouch(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let k = ease(p.state_time / 0.17);
    pose.sq = 1.0 - 0.19 * k;
    pose.y = -7.0 * k;
    pose.lean = 0.045 * k;
    pose.x = -1.5 * k;
    pose.hands = [Vec2::new(1.0 * k, -5.0 * k); 2];
    pose.look = Vec2::new(2.0 * k, -3.0 * k);
    pose.feet = std::array::from_fn(|i| Vec2::new([-2.0, -1.0, 1.0, 2.0][i] * k, 0.0));
    attend(p, &mut pose);
    pose
}

pub(super) fn flight(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let t = p.state_time;
    let k = scale(p);
    let vy = if p.vel.y.is_finite() { p.vel.y } else { 0.0 };
    let vx = if p.vel.x.is_finite() {
        p.vel.x * facing(p)
    } else {
        0.0
    };
    let up = (-vy / 720.0).clamp(0.0, 1.25);
    let down = (vy / 900.0).clamp(0.0, 1.3);
    // Weightless for a moment around the apex: the legs gather up.
    let apex = 1.0 - ease(vy.abs() / 420.0);
    let jumping = p.state == State::Jump;

    pose.sq = 1.0 + 0.17 * up.min(1.0) + 0.11 * down.min(1.0) - 0.05 * apex;
    // Falling, the body draws the legs out from above: the soles are never
    // lower than the point that is going to touch the ground.
    pose.y = 2.0 * apex + 2.0 * down;
    let tuck = Vec2::new(4.0, 5.0);
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let out = [-1.0, -0.35, 0.35, 1.0][i];
        let uneven = [1.0, 0.45, 0.75, 0.2][i];
        *foot = Vec2::new(
            out * (tuck.x * apex + 3.0 * down) - vx.clamp(-300.0, 300.0) * 0.012 * up,
            (tuck.y * apex + 2.0 * (up + down).min(1.0)) * uneven,
        );
    }
    // The arc's own direction: nose up while rising, down while falling.
    let run = (vx / 100.0).clamp(-1.0, 1.0);
    pose.lean = 0.07 * run * (vy / 620.0).clamp(-1.0, 1.0);

    let flutter = down.min(1.0) * (t * 26.0).sin();
    let raise = if jumping {
        // Thrown up by the push, still up when the fall takes over.
        21.0 * ease(t / 0.11) * (0.55 + 0.45 * (up + apex + down).min(1.0))
    } else {
        24.0 * ease((vy - 60.0) / 700.0)
    };
    pose.hands = [
        Vec2::new(1.5 + 1.5 * apex, raise + 2.5 * flutter),
        Vec2::new(1.5 + 1.5 * apex, raise - 2.5 * flutter),
    ];
    pose.look = Vec2::new(1.5 * run, -3.5 * up.min(1.0) + 3.5 * down.min(1.0));
    pose.open = 1.0 + 0.1 * up.min(1.0) + 0.25 * ease((vy - 350.0) / 700.0);

    if jumping {
        // Push off: the body leaves first and the soles stay on the floor for
        // as long as the legs can reach it, then they are pulled along. Only on
        // the way up: coming down the floor is reached by falling.
        let rising = ease(-vy / 260.0);
        let start = vy - GRAVITY * t;
        let risen = (-(start * t + 0.5 * GRAVITY * t * t) / k).max(0.0);
        let ground = risen.min(22.0);
        let hold = rising * (1.0 - ease((risen - 16.0) / 26.0));
        if start < 0.0 && hold > 0.0 {
            for foot in &mut pose.feet {
                foot.x *= 1.0 - hold;
                foot.y += (-ground - foot.y) * hold;
            }
            // The engine leaves at full speed. Seen from the floor the body
            // first sinks onto its legs, then shoots after the real position.
            let load = rising * (1.0 - ease((risen - 7.0) / 19.0));
            pose.sq += (0.80 - pose.sq) * load;
            pose.y += (-ground - 7.0 - pose.y) * load;
            pose.sq += 0.08 * hold * (1.0 - load);
        }
    }
    attend(p, &mut pose);
    bump(p, &mut pose);
    pose
}

/// Seconds a landing takes to press the body down. A big pet falls slowly for
/// its size, so it also sinks slower.
pub(super) fn sink(p: &Pet) -> f64 {
    0.06 * scale(p).powf(0.35)
}

pub(super) fn land(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let t = p.state_time;
    // `squash` drains at 2/s from the touchdown value; the memory keeps it
    // for the rebound. A scrubbed pet only has the draining value.
    let seen = if p.squash > 0.0 {
        p.squash + 2.0 * t.min(0.45)
    } else {
        0.0
    };
    let hit = (p.rig.impact.max(seen).clamp(0.0, 1.0) / 0.85).min(1.0);
    // Compress as fast as the fall was, over three pictures. Then hold the
    // weight for a moment, overshoot, settle; or stay down and heave it up
    // again; or bounce on the knees, less and less.
    let down = sink(p);
    let way = variant(p, Action::Land);
    // It takes a real fall to be flattened.
    let (heavy, rubber) = (way == 1 && hit > 0.5, way == 2);
    let c = if heavy {
        sample(
            t,
            &[
                (0.0, 0.0, Both),
                (down, 1.12, Out),
                (0.18, 1.04, Both),
                (0.36, 0.30, Both),
                (0.47, -0.10, Both),
                (0.54, 0.0, Both),
            ],
        )
    } else if rubber {
        sample(
            t,
            &[
                (0.0, 0.0, Both),
                (down, 1.0, Out),
                (0.17, -0.62, Both),
                (0.26, 0.48, Both),
                (0.35, -0.26, Both),
                (0.44, 0.12, Both),
                (0.52, 0.0, Both),
            ],
        )
    } else {
        sample(
            t,
            &[
                (0.0, 0.0, Both),
                (down, 1.0, Out),
                (down + 0.035, 0.94, Both),
                (0.21, -0.42, Both),
                (0.33, 0.14, Both),
                (0.45, 0.0, Both),
            ],
        )
    };
    let press = c.max(0.0);
    pose.sq = 1.0 - hit * if c > 0.0 { 0.23 } else { 0.20 } * c;
    pose.y = hit * (-9.5 * press + 1.5 * (-c).max(0.0));
    pose.feet = std::array::from_fn(|i| Vec2::new([-5.0, -2.0, 2.0, 5.0][i] * hit * press, 0.0));
    let vx = if p.vel.x.is_finite() {
        p.vel.x * facing(p)
    } else {
        0.0
    };
    pose.lean = 0.05 * (vx / 100.0).clamp(-1.0, 1.0) * hit * press;
    // Arms arrive last: still up at the touch, slapped down, then a small lift.
    let arm = if heavy {
        sample(
            t,
            &[
                (0.0, 0.9, Both),
                (0.10, -0.55, Both),
                (0.34, -0.50, Both),
                (0.52, 0.0, Both),
            ],
        )
    } else if rubber {
        sample(
            t,
            &[
                (0.0, 0.9, Both),
                (0.09, -0.40, Both),
                (0.20, 0.85, Both),
                (0.30, -0.20, Both),
                (0.39, 0.35, Both),
                (0.50, 0.0, Both),
            ],
        )
    } else {
        sample(
            t,
            &[
                (0.0, 0.9, Both),
                (0.10, -0.42, Both),
                (0.17, -0.38, Both),
                (0.29, 0.42, Both),
                (0.42, 0.0, Both),
            ],
        )
    };
    let wide = 4.0 * press;
    pose.hands = [Vec2::new(wide * hit, 13.0 * arm * hit); 2];
    let shut = f64::from(hit > 0.55 && t < if heavy { 0.34 } else { 0.15 });
    pose.eyes_both(|eye| eye.squeeze = shut);
    pose.look.y = hit
        * sample(
            t,
            &[
                (0.0, 3.0, Both),
                (0.12, 3.0, Both),
                (0.26, -2.0, Both),
                (0.42, 0.0, Both),
            ],
        );
    pose.open = 1.0 - 0.5 * hit * pulse(t, -0.05, 0.12, 0.05);
    attend(p, &mut pose);
    pose
}

/// Hanging from the cursor. The hands are pinned by `grip`, not by the pose.
pub(super) fn hold(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let t = p.state_time;
    let hang = ease(t / 0.25);
    let calm = ease((t - 0.3) / 0.8);
    let clock = p.time + p.id as f64 * 0.7;
    // Never quite still on two hands.
    let sway = calm * (clock * 2.1).sin();
    pose.x = 1.6 * sway;
    pose.lean = -0.022 * sway;
    pose.sq = 1.0 + 0.055 * hang + 0.012 * calm * (clock * 3.4).sin();
    pose.y = -hang;
    let kick = calm * (0.35 + 0.65 * (clock * 0.9).sin().powi(2));
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let turn = clock * 6.0 + [0.0, 2.6, 1.2, 3.9][i];
        *foot = Vec2::new(
            2.4 * sway + 2.0 * kick * turn.sin(),
            -2.0 * hang + 1.6 * kick * turn.cos(),
        );
    }
    pose.look.y = -2.0 * hang;
    pose.open = 1.0 + 0.12 * (1.0 - calm) * hang;
    attend(p, &mut pose);
    pose
}

/// Rough shape of a state that still has its old drawing, so that the first
/// new pose can grow out of it.
pub(super) fn outgoing(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    match p.state {
        State::Run | State::Chase if !p.dragging => {
            pose.feet = crate::render::run_feet(p).map(|(x, y)| Vec2::new(x, y));
        }
        _ => {}
    }
    pose
}
