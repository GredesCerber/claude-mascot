//! The calm states of a single pet: dancing, waving and the like, each with a
//! few ways to do it (`rig::variants`).
//!
//! A way is a table of tracks (`scenes::cast`) plus whatever is easier to
//! write as a rhythm. It is told in its own seconds; `clock` stretches it to
//! the time the engine gives. Every way begins and ends on the neutral pose.
use super::super::acts::{attend, bump as bumped, ease};
use super::super::draw::Body;
use super::super::keys::{bump, part, Ease};
use super::super::{Action, Pet, Pose, State};
use super::cast::{Act, Mood, Tracks};
use super::Stage;

mod dance;
mod desk;
mod happy;
mod look;
mod peek;
mod stretch;
#[cfg(test)]
mod tests;
mod wake;
mod wave;

use super::super::variant;
pub(in crate::rig) use desk::Left;
pub(in crate::rig) use wake::{waking, Waking};
use Ease::{Both, Out, Over};

/// What a state does, if it is told here.
struct Calm {
    action: Action,
    /// How likely each way is, by temperament.
    odds: [&'static [u32]; 4],
    /// Seconds the ways are written for.
    length: f64,
    pose: fn(&Pet, usize, f64) -> Pose,
    behind: fn(&mut Stage<'_, '_>, usize),
    front: fn(&mut Stage<'_, '_>, usize),
}

impl Calm {
    const BARE: Self = Self {
        action: Action::Dance,
        odds: [&[1]; 4],
        length: 1.0,
        pose: |_, _, _| Pose::NEUTRAL,
        behind: |_, _| {},
        front: |_, _| {},
    };
}

fn told(state: State) -> Option<&'static Calm> {
    Some(match state {
        State::Dance => &dance::DANCE,
        State::Wave => &wave::WAVE,
        State::Laptop => &desk::DESK,
        State::Stretch => &stretch::STRETCH,
        State::LookAround => &look::LOOK,
        State::Happy => &happy::HAPPY,
        State::Peek => &peek::PEEK,
        _ => return None,
    })
}

/// Whether the pose of this state is told here.
pub(in crate::rig) fn tells(state: State) -> bool {
    told(state).is_some()
}

/// Choose the way when the state begins. Called with the old one in place.
pub(in crate::rig) fn begin(p: &mut Pet, next: State) {
    let woken = p.state == State::Sleep && matches!(next, State::Idle | State::Stretch);
    p.rig.wake = p
        .rig
        .rest
        .filter(|rest| woken && rest.drowsy)
        .map(|rest| Waking::begin(p, rest.depth));
    if next == State::Land {
        // Softly; like a sack; on rubber legs.
        let odds: [&[u32]; 4] = [&[4, 2, 2], &[2, 1, 4], &[4, 3, 1], &[2, 3, 3]];
        p.cast.pick(p.id, Action::Land, odds[p.motion_profile()]);
    }
    if let Some(calm) = told(next) {
        let odds = calm.odds[p.motion_profile()];
        p.cast.pick(p.id, calm.action, odds);
    }
}

/// Time in the way's own seconds. A pet that is only shown has no duration.
fn clock(p: &Pet, length: f64) -> f64 {
    let given = p.state_duration;
    let t = if p.state_time.is_finite() {
        p.state_time.max(0.0)
    } else {
        0.0
    };
    if given > 0.1 {
        t * length / given
    } else {
        t
    }
}

pub(in crate::rig) fn pose(p: &Pet) -> Option<Pose> {
    if let Some(pose) = wake::pose(p) {
        return Some(pose);
    }
    let calm = told(p.state)?;
    let t = clock(p, calm.length);
    let mut pose = (calm.pose)(p, variant(p, calm.action), t);
    finish(p, &mut pose);
    Some(pose)
}

/// What any pose gets on top: the gaze, blinks, a pat on the head.
fn finish(p: &Pet, pose: &mut Pose) {
    let wide = pose.open;
    if p.state != State::Happy {
        // Whoever is petted has no eyes for anything else.
        attend(p, pose);
    }
    if wide > 1.1 {
        // Nobody blinks in the middle of a surprise.
        pose.open = wide;
    }
    bumped(p, pose);
}

/// The laptop, if the pet has one in this picture.
pub(in crate::rig) fn left(p: &Pet, pose: &Pose) -> Option<Left> {
    // The one shared laptop belongs to the game, see `scenes::social`.
    if p.state != State::Laptop || !super::super::owns(p) || super::social::plays(p) {
        return None;
    }
    let t = clock(p, desk::DESK.length);
    desk::left(variant(p, Action::Laptop), t, &Body::of(pose), pose)
}

/// The props: what lies behind the body, or in front of it.
pub(in crate::rig) fn props(p: &Pet, stage: &mut Stage<'_, '_>, front: bool) {
    if front {
        wake::paint(p, stage);
    }
    if super::social::plays(p) {
        return;
    }
    let Some(calm) = told(p.state).filter(|_| !p.dragging && waking(p).is_none()) else {
        return;
    };
    stage.t = clock(p, calm.length);
    let paint = if front { calm.front } else { calm.behind };
    paint(stage, variant(p, calm.action));
}

/// 0-1-0 with soft shoulders: there from `from` to `to`.
fn hold(t: f64, from: f64, to: f64, ramp: f64) -> f64 {
    ease((t - from) / ramp) * (1.0 - ease((t - to + ramp) / ramp))
}

/// Out of a stance `wide` back to the neutral one, a pair after the other.
/// The track of the stance itself stays wide to the end.
fn gather(pose: &mut Pose, (t, end): (f64, f64), from: f64, wide: f64) {
    if t >= end {
        return;
    }
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let u = part(t, from, from + 0.13);
        let u = if i < 2 {
            u
        } else {
            part(t, from + 0.1, from + 0.23)
        };
        foot.x -= [-1.0, -0.4, 0.4, 1.0][i] * wide * ease(u);
        foot.y += 3.0 * (std::f64::consts::PI * u).sin().max(0.0);
    }
}
