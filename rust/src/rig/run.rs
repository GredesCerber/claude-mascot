//! Running and stopping. Same pet, other gait: it leaves the ground twice per
//! cycle, leans into the way and lets its arms trail.
use super::acts::{attend, bump, courtesy, ease};
use super::draw::{px, Brush, CX, GROUND};
use super::{facing, scale, HandOff, Pose, LEG, TOES};
use crate::engine::{Pet, State};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

/// Part of the cycle a foot spends on the ground: less than half, so nothing
/// touches the floor between two steps.
const STANCE: f64 = 0.34;
/// Part of the cycle between the two legs of one side.
const TRAIL: f64 = 0.05;
/// What stays visible of a front leg under the body.
const PAW: f64 = 5.0;
/// A run shorter than this has no speed to brake.
pub(super) const RUN_UP: f64 = 24.0;
/// Length of a stop: plant, lean against it, close the stance.
pub(super) const BRAKE: f64 = 0.46;

/// Length of a turn: the hind pair holds, the front pair steps out the other
/// way, and only then the hind pair follows.
pub(super) const TURN: f64 = 0.27;
/// The furthest the holding pair stays behind its resting toes.
const HOLD: f64 = 28.0;
/// Usual speed of a run.
const SPEED: f64 = 150.0;

/// World distance of a full cycle of two strides.
pub(crate) fn cycle(p: &Pet) -> f64 {
    [64.0, 59.0, 71.0, 66.0][p.motion_profile()] * scale(p).powf(0.65)
}

/// Cycles of the run so far, before any shift.
pub(super) fn cycles(p: &Pet) -> f64 {
    p.walk_distance / cycle(p) + (STANCE + TRAIL) / 2.0
}

/// Half the way of a sole under the body.
fn reach(p: &Pet) -> f64 {
    STANCE * cycle(p) / scale(p) / 2.0
}

/// Moment of the step of one foot: on the ground up to `STANCE`.
fn step_of(f: f64, foot: usize) -> f64 {
    let late = if foot.is_multiple_of(2) { TRAIL } else { 0.0 };
    (f + 0.5 * (foot / 2) as f64 - late).rem_euclid(1.0)
}

/// Where a hind foot holds the ground in a turn. `old` is seen from the new
/// side. A sole still in the air may come down a little better placed.
fn spot(old: Vec2) -> f64 {
    let free = ((old.y - 0.3) / 4.0).clamp(0.0, 1.0);
    old.x + (old.x.clamp(-2.0, 10.0) - old.x) * free
}

/// Way of the body until the first front foot is down.
fn way(p: &Pet, old: &Pose) -> f64 {
    let room = spot(old.feet[0]).min(spot(old.feet[1])) + HOLD - late(p);
    room.min(0.085 * SPEED / scale(p)).max(4.0 / scale(p))
}

/// Way of the body between the two feet of a pair.
fn late(p: &Pet) -> f64 {
    TRAIL * cycle(p) / scale(p)
}

/// Where a run goes on after turning round. It leaves the ground twice per
/// cycle, so unlike a walk it cannot just go backwards: a turn needs a push.
/// The front pair is about to touch down.
pub(super) fn reversed(p: &Pet, old: &Pose) -> f64 {
    0.5 - way(p, old) * scale(p) / cycle(p)
}

/// The turn on the run. The engine reverses at once; here the pair that was in
/// front, and is behind now, holds its spot until the other one has landed
/// ahead. So one pair always stands and the two never meet under the belly.
pub(super) fn turn(from: &HandOff, old: &Pose, to: Pose, p: &Pet, t: f64) -> Pose {
    if t <= 0.0 {
        return *old;
    }
    let mix = |a: Vec2, b: Vec2, e: f64| Vec2::new(a.x + (b.x - a.x) * e, a.y + (b.y - a.y) * e);
    let w = ease(t / 0.18);
    let mut pose = old.zip(to, |a, b| a + (b - a) * w);
    let dip = (PI * (t / 0.21).min(1.0)).sin();
    pose.sq -= 0.12 * dip;
    pose.y -= 4.0 * dip;
    // What the body has gone since: the soles stay behind by that much.
    let gone = (p.pos.x - from.x) / scale(p) * facing(p);
    let land = way(p, old);
    let down = ease(t / 0.022);
    // Front feet that still stand wait until the hind ones do.
    let stands = |i: usize| old.feet[i].y <= 0.3;
    let wait = if stands(2) && stands(3) && !(stands(0) && stands(1)) {
        0.022 * SPEED / scale(p)
    } else {
        0.0
    };
    // A slow run may not be through at the end: over to its own steps.
    let end = ease((t / TURN - 0.8) / 0.2);
    for i in 0..4 {
        let (start, goal) = (old.feet[i], to.feet[i]);
        let foot = if i < 2 {
            let held = Vec2::new(
                start.x + (spot(start) - start.x) * down - gone,
                start.y.max(0.0) * (1.0 - down),
            );
            let off = land + late(p) + 0.5;
            mix(held, goal, ease((gone - off) / (0.09 * SPEED / scale(p))))
        } else {
            let at = land + if i == 2 { late(p) } else { 0.0 };
            let held = Vec2::new(start.x - gone, start.y.max(0.0));
            let e = ease((gone - wait) / (at - wait).max(0.1));
            let foot = mix(held, goal, e);
            // Up first, then ahead: a standing sole does not slide off.
            let hop = if stands(i) { 3.0 } else { 0.0 };
            Vec2::new(foot.x, foot.y + hop * (PI * e).sin())
        };
        pose.feet[i] = mix(foot, goal, end);
    }
    pose
}

pub(super) fn run(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let reach = reach(p);
    let middle = (STANCE + TRAIL) / 2.0;
    let f = (cycles(p) + p.rig.phase).rem_euclid(1.0);
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let f = step_of(f, i);
        *foot = if f < STANCE {
            // Exactly the ground's speed under the body.
            Vec2::new(reach * (1.0 - 2.0 * f / STANCE), 0.0)
        } else {
            // Kicked up behind, then thrown forward and already moving back
            // with the ground when it meets it.
            let v = (f - STANCE) / (1.0 - STANCE);
            let with_ground = -2.0 * (1.0 - STANCE) / STANCE;
            let bend = v * (1.0 - v) * (1.0 - 2.0 * v);
            Vec2::new(
                reach * (2.0 * ease(v) - 1.0 + with_ground * bend),
                10.0 * (PI * v.powf(0.8)).sin(),
            )
        };
    }
    // Between two steps everything is thrown a little higher.
    let air = 0.5 - STANCE - TRAIL;
    let v = ((f.rem_euclid(0.5) - STANCE - TRAIL) / air).clamp(0.0, 1.0);
    let fly = 3.5 * 4.0 * v * (1.0 - v);
    for foot in &mut pose.feet {
        foot.y += fly;
    }
    let bounce = [1.0, 1.2, 0.85, 1.05][p.motion_profile()];
    // 1 on the loaded leg, -1 in the middle of the flight.
    let step = 2.0 * TAU * (f - middle);
    pose.y = bounce * (1.6 - 5.0 * step.cos()) + fly;
    pose.sq = 1.0 - 0.065 * bounce * (step - 0.35).cos();
    pose.lean = 0.165 + 0.035 * (step - 1.2).sin();
    pose.x = 4.0 + 1.2 * step.sin();
    // The leaning belly is low in front: a paw passes under it, not behind it.
    for (foot, toe) in pose.feet.iter_mut().zip(TOES).skip(2) {
        let belly = LEG + pose.y - 0.85 * pose.lean * (toe + 2.5);
        foot.y = foot.y.min((belly - PAW).max(0.0));
    }
    // The arms are left behind: the rear one streams, the front one is pressed
    // back against the body. Both come up when the body drops.
    let late = (step - 0.9).cos();
    pose.hands = [
        Vec2::new(3.5 - 1.0 * late, 6.0 + 3.5 * late),
        Vec2::new(-3.5, -2.5 + 2.5 * late),
    ];
    pose.look.x = 3.5;
    if p.state == State::Chase {
        pose.open += 0.12;
    }
    attend(p, &mut pose);
    courtesy(p, &mut pose);
    bump(p, &mut pose);
    pose
}

/// Whether leaving a run for `next` takes a braking step.
pub(super) fn brakes(from: State, distance: f64, next: State) -> bool {
    from == State::Run && next == State::Idle && distance > RUN_UP
}

/// The engine stops at once. The feet are thrown ahead and hold, the body
/// comes down behind them, then both pairs step back under it.
pub(super) fn brake(from: &HandOff, old: &Pose, to: Pose, p: &Pet, t: f64) -> Pose {
    let drift = (from.x - p.pos.x) / scale(p) * facing(p);
    let w = ease(t / 0.13);
    let mut pose = old.zip(to, |a, b| a + (b - a) * w);
    let hold = ease(t / 0.12) * (1.0 - ease((t - 0.19) / 0.20));
    pose.sq -= 0.13 * hold;
    pose.y -= 4.5 * hold;
    pose.lean -= 0.20 * hold;
    pose.x -= 3.0 * hold;
    pose.hands[0].y += 3.0 * hold;
    pose.hands[1].x += 3.0 * hold;
    pose.hands[1].y += 9.0 * hold;
    let lead = from.lead.unwrap_or(1);
    for i in 0..4 {
        let first = i / 2 == lead;
        let limit = super::STRIDE;
        let x = old.feet[i].x + drift;
        let start = Vec2::new(
            x.clamp(old.feet[i].x.min(-limit), old.feet[i].x.max(limit)),
            old.feet[i].y.max(0.0),
        );
        let braced = [5.0, 6.0, 10.0, 11.0][i];
        let step = |from: Vec2, to: Vec2, at: f64, len: f64, height: f64| {
            let u = ((t - at) / len).clamp(0.0, 1.0);
            let e = ease(u);
            Vec2::new(
                from.x + (to.x - from.x) * e,
                from.y + (to.y - from.y) * e + height * (PI * u).sin(),
            )
        };
        let plant = Vec2::new(braced, 0.0);
        pose.feet[i] = if t < 0.24 {
            step(start, plant, if first { 0.0 } else { 0.06 }, 0.10, 2.0)
        } else {
            let at = if i / 2 == 1 { 0.24 } else { 0.33 };
            step(plant, to.feet[i], at, 0.12, 3.0)
        };
    }
    pose
}

/// What the braking soles push ahead of them.
pub(super) fn dust(b: &mut Brush<'_>, p: &Pet) {
    let Some(from) = p.rig.leaving.filter(|from| from.brake) else {
        return;
    };
    if p.state != State::Idle || p.dragging {
        return;
    }
    // It lies where it was kicked up, whichever way the pet looks by now.
    let side = std::mem::replace(&mut b.flip, from.facing < 0.0);
    let t = p.time - from.at;
    for (at, x, far, high) in [
        (0.05, 27.0, 12.0, 5.0),
        (0.08, 33.0, 15.0, 9.0),
        (0.13, 24.0, 8.0, 3.0),
    ] {
        let u = (t - at) / 0.27;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let out = 1.0 - (1.0 - u) * (1.0 - u);
        let size = if u < 0.2 || u > 0.75 { 2 } else { 4 };
        let fade = (150.0 * (1.0 - u * u)) as u32;
        b.rect(
            CX + px(x + far * out),
            GROUND - size - px(high * out),
            size,
            size,
            fade << 24 | 0xA59C8E,
        );
    }
    b.flip = side;
}
