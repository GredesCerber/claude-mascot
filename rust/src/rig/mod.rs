//! The animated body: a pose per state, hand-offs between poses, inertia, drawing.
//!
//! `target` is a pure function of the pet, so a pet that is only scrubbed through
//! time (Gallery, previews, tests) shows exactly that pose. `Memory` adds what a
//! living pet needs on top: the pose it is leaving and two small springs. Pins
//! (the cursor grip) are applied last and never see either of them.
//!
//! Units are sprite pixels at 100%, x forward (the drawer mirrors), y up.
//! Values stay fractional; only `draw` rounds.
use crate::engine::{corner_ease, Pet, State};
use crate::social::SocialKind;
use crate::Vec2;

mod acts;
mod coffee;
mod draw;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use acts::cycle;
pub(crate) use draw::draw;

/// Resting toes from the feet anchor, left to right.
pub(crate) const TOES: [f64; 4] = [-25.0, -15.0, 10.0, 20.0];
/// Hip height over the floor in the neutral pose.
const LEG: f64 = 15.0;
const BODY_W: f64 = 60.0;
const BODY_H: f64 = 40.0;

/// Index of the redrawn coffee scene in the catalog.
const COFFEE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pose {
    /// Body shift over the feet; the legs slant to follow it.
    pub x: f64,
    /// Hip height above neutral.
    pub y: f64,
    /// Body height factor; the width answers it.
    pub sq: f64,
    /// Forward tilt: positive lowers the leading side.
    pub lean: f64,
    /// Offset of every foot from its resting toe.
    pub feet: [Vec2; 4],
    /// Offset of every hand from rest: x outwards, y up.
    pub hands: [Vec2; 2],
    pub look: Vec2,
    /// Eyelids: 0 closed, 1 neutral, above 1 wide.
    pub open: f64,
    pub happy: f64,
    pub squeeze: f64,
    pub cheeks: f64,
    /// Which end carries the highlight, -1 (behind) to 1. Slides during a turn.
    pub shine: f64,
    /// Front hand held under the face.
    pub chin: f64,
}

impl Pose {
    pub const NEUTRAL: Self = Self {
        x: 0.0,
        y: 0.0,
        sq: 1.0,
        lean: 0.0,
        feet: [Vec2 { x: 0.0, y: 0.0 }; 4],
        hands: [Vec2 { x: 0.0, y: 0.0 }; 2],
        look: Vec2 { x: 0.0, y: 0.0 },
        open: 1.0,
        happy: 0.0,
        squeeze: 0.0,
        cheeks: 0.0,
        shine: -1.0,
        chin: 0.0,
    };

    fn zip(self, o: Self, f: impl Fn(f64, f64) -> f64) -> Self {
        let v = |a: Vec2, b: Vec2| Vec2::new(f(a.x, b.x), f(a.y, b.y));
        Self {
            x: f(self.x, o.x),
            y: f(self.y, o.y),
            sq: f(self.sq, o.sq),
            lean: f(self.lean, o.lean),
            feet: std::array::from_fn(|i| v(self.feet[i], o.feet[i])),
            hands: std::array::from_fn(|i| v(self.hands[i], o.hands[i])),
            look: v(self.look, o.look),
            open: f(self.open, o.open),
            happy: f(self.happy, o.happy),
            squeeze: f(self.squeeze, o.squeeze),
            cheeks: f(self.cheeks, o.cheeks),
            shine: f(self.shine, o.shine),
            chin: f(self.chin, o.chin),
        }
    }

    /// The same picture described by a pet that faces the other way.
    fn mirrored(self) -> Self {
        let flip = |v: Vec2| Vec2::new(-v.x, v.y);
        Self {
            x: -self.x,
            lean: -self.lean,
            feet: std::array::from_fn(|i| flip(self.feet[3 - i])),
            hands: [self.hands[1], self.hands[0]],
            look: flip(self.look),
            shine: -self.shine,
            chin: 0.0,
            ..self
        }
    }
}

/// Where the engine holds the hands. Drawn as given; nothing may move it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Grip {
    /// Hotspot from the feet anchor, x forward, y down.
    pub aim: Vec2,
    pub reach: f64,
    pub attached: bool,
}

#[derive(Clone, Copy, Debug)]
struct Spring {
    offset: f64,
    speed: f64,
}

impl Spring {
    const REST: Self = Self {
        offset: 0.0,
        speed: 0.0,
    };

    /// A body that lags behind an anchor whose speed just changed by `kick`.
    fn step(&mut self, dt: f64, kick: f64, omega: f64, damping: f64) {
        let n = (dt * 240.0 - 1e-6).ceil().clamp(1.0, 24.0);
        let h = dt / n;
        self.speed -= kick;
        for _ in 0..n as usize {
            self.speed -= (omega * omega * self.offset + 2.0 * damping * omega * self.speed) * h;
            self.offset += self.speed * h;
        }
    }
}

/// The pose a pet is leaving, seen from `facing`.
#[derive(Clone, Copy, Debug)]
struct HandOff {
    from: Pose,
    facing: f64,
    turned: bool,
    at: f64,
    /// World position at that moment: planted feet stay there, not with the body.
    x: f64,
}

#[derive(Clone, Copy, Debug)]
struct Shown {
    pose: Pose,
    state: State,
    facing: f64,
    time: f64,
    pos: Vec2,
}

/// Presentation history of one pet. Never read by the simulation.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Memory {
    last: Option<Shown>,
    leaving: Option<HandOff>,
    pos: Option<Vec2>,
    velocity: Option<Vec2>,
    /// Horizontal lag of the body behind its support, x forward.
    sway: Spring,
    /// Vertical lag under the cursor, y up.
    dip: Spring,
    /// `squash` at touchdown; the landing outlives the decaying value.
    pub(crate) impact: f64,
}

impl Default for Spring {
    fn default() -> Self {
        Self::REST
    }
}

fn facing(p: &Pet) -> f64 {
    if p.facing < 0.0 {
        -1.0
    } else {
        1.0
    }
}

fn scale(p: &Pet) -> f64 {
    if p.display_scale.is_finite() {
        p.display_scale.clamp(0.5, 3.0)
    } else {
        1.0
    }
}

/// Whether the rig draws this pet. Everything else keeps its old drawing.
pub(crate) fn owns(p: &Pet) -> bool {
    if p.dragging {
        return false;
    }
    if let Some(social) = &p.social {
        // The other pair scenes draw their gestures over any state.
        if !matches!(
            social.kind,
            SocialKind::Tag | SocialKind::Leapfrog | SocialKind::Tower
        ) {
            return false;
        }
    }
    match p.state {
        State::Idle => {
            p.balance_pose().is_none() && !p.chase_plant.is_some_and(|plant| plant.active(p.time))
        }
        // The first moments after a carry still show the draped body.
        State::Fall => p.pointer_drag_appearance().is_none(),
        State::Walk | State::Crouch | State::Jump | State::Land | State::Hold => true,
        State::Activity => p.activity.is_some_and(|id| id.index() == COFFEE),
        _ => false,
    }
}

fn target(p: &Pet) -> Pose {
    if !owns(p) {
        return acts::outgoing(p);
    }
    match p.state {
        State::Idle => acts::idle(p),
        State::Walk => acts::walk(p),
        State::Crouch => acts::crouch(p),
        State::Jump | State::Fall => acts::flight(p),
        State::Land => acts::land(p),
        State::Hold => acts::hold(p),
        State::Activity => coffee::pose(p.state_time),
        _ => Pose::NEUTRAL,
    }
}

/// How the springs show in a state.
fn inertia(state: State, m: &Memory) -> Pose {
    let soft = |v: f64, limit: f64| limit * (v / limit).tanh();
    let mut d = Pose {
        sq: 0.0,
        open: 0.0,
        shine: 0.0,
        ..Pose::NEUTRAL
    };
    match state {
        State::Hold => {
            // Hanging: the whole body trails under fixed hands, legs furthest.
            let s = soft(m.sway.offset, 26.0);
            d.x = s;
            d.lean = -s * 0.011;
            d.y = soft(m.dip.offset, 8.0);
            d.sq = -d.y * 0.012;
            for (i, foot) in d.feet.iter_mut().enumerate() {
                let late = soft(m.sway.speed, 160.0) * 0.016;
                *foot = Vec2::new(
                    s * 1.22 - late * [1.0, 0.7, 1.0, 0.7][i],
                    d.y + s.abs() * 0.08,
                );
            }
        }
        State::Idle | State::Walk | State::Crouch | State::Land => {
            // Standing: the feet hold and the weight carries on.
            let s = soft(m.sway.offset, 8.0);
            d.x = s;
            d.lean = s * 0.012;
        }
        State::Jump | State::Fall => d.lean = soft(m.sway.offset, 8.0) * 0.010,
        _ => {}
    }
    d
}

fn handoff_time(state: State) -> f64 {
    match state {
        State::Jump => 0.04,
        // A carried pet must be a plain falling one once its drape is gone.
        State::Fall | State::Crouch => 0.10,
        State::Land => 0.12,
        State::Hold => 0.16,
        _ => 0.20,
    }
}

fn blend(from: &HandOff, to: Pose, p: &Pet, u: f64) -> Pose {
    let old = if from.facing != facing(p) {
        from.from.mirrored()
    } else {
        from.from
    };
    let w = corner_ease(u);
    let mut pose = old.zip(to, |a, b| a + (b - a) * w);
    let grounded = matches!(p.state, State::Idle | State::Walk | State::Crouch);
    if from.turned && grounded {
        pose.sq += 0.05 * (std::f64::consts::PI * u).sin();
    }
    if p.state == State::Land {
        // Touchdown compresses at once; only the limbs trail behind it.
        (pose.sq, pose.y) = (to.sq, to.y);
        pose.squeeze = to.squeeze;
        for hand in &mut pose.hands {
            // Raised hands come down with the head they are next to.
            hand.y = hand.y.min(14.0 * pose.sq);
        }
    }
    if grounded || p.state == State::Land {
        // Feet that carried weight stay where they are in the world, then
        // step to the new stance one pair after the other. Never a slide.
        let drift = (from.x - p.pos.x) / scale(p) * facing(p);
        let lead = (0..4)
            .find(|&i| old.feet[i].y > 0.5)
            .or_else(|| (0..4).find(|&i| to.feet[i].y > 0.5))
            .unwrap_or(0)
            / 2;
        for i in 0..4 {
            // Touching down means touching: no sole above or under the floor.
            let height = if p.state == State::Land {
                0.0
            } else {
                old.feet[i].y.max(0.0)
            };
            let start = Vec2::new(old.feet[i].x + drift, height);
            let goal = to.feet[i];
            let t = ((u - if i / 2 == lead { 0.0 } else { 0.42 }) / 0.58).clamp(0.0, 1.0);
            let e = corner_ease(t);
            let step = (goal.x - start.x).abs();
            let hop = if step > 0.5 {
                (step * 0.6).min(4.0) * (std::f64::consts::PI * t).sin()
            } else {
                0.0
            };
            pose.feet[i] = Vec2::new(
                start.x + (goal.x - start.x) * e,
                start.y + (goal.y - start.y) * e + hop,
            );
        }
    }
    pose
}

/// The free pose on screen: target, hand-off, inertia.
pub(crate) fn pose(p: &Pet) -> Pose {
    let mut pose = target(p);
    if let Some(from) = &p.rig.leaving {
        let u = (p.time - from.at) / handoff_time(p.state);
        if (0.0..1.0).contains(&u) {
            pose = blend(from, pose, p, u);
        }
    }
    if p.state == State::Idle && owns(p) {
        acts::get_up(p, &mut pose);
    }
    pose.zip(inertia(p.state, &p.rig), |a, b| a + b)
}

/// The pinned points, taken from the engine and never from the pose.
pub(crate) fn grip(p: &Pet) -> Option<Grip> {
    let (aim, reach, attached) = p.cursor_arm_pose()?;
    Some(Grip {
        aim: Vec2::new(aim.x * facing(p), aim.y),
        reach,
        attached,
    })
}

impl Pet {
    /// Called with the old state still in place.
    pub(crate) fn rig_leave(&mut self, next: State) {
        // Prefer the picture that was really shown: on a landing the engine has
        // already stopped the fall when it changes the state.
        let shown = self
            .rig
            .last
            .filter(|last| last.state == self.state && last.time <= self.time);
        let (pose, facing, pos) = shown.map_or_else(
            || (pose(self), facing(self), self.pos),
            |s| (s.pose, s.facing, s.pos),
        );
        let side = if self.facing < 0.0 { -1.0 } else { 1.0 };
        self.rig.start((pose, facing), side, self.time, pos.x, next);
        self.rig.last = None;
        if next == State::Land {
            self.rig.impact = self.squash;
        }
    }

    /// End of a simulation step.
    pub(crate) fn rig_advance(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        let side = facing(self);
        if let Some(last) = self.rig.last {
            if last.facing != side {
                self.rig.sway.offset *= -1.0;
                self.rig.sway.speed *= -1.0;
                if let Some(v) = &mut self.rig.velocity {
                    v.x *= -1.0;
                }
            }
            if last.state != self.state || last.facing != side {
                self.rig.start(
                    (last.pose, last.facing),
                    side,
                    last.time,
                    last.pos.x,
                    self.state,
                );
            }
        }
        // Real displacement: walks and the cursor grip store no velocity.
        let from = self.rig.pos.replace(self.pos).unwrap_or(self.pos);
        let k = scale(self) * dt;
        let now = Vec2::new((self.pos.x - from.x) * side / k, -(self.pos.y - from.y) / k);
        let jump = |v: f64| !v.is_finite() || v.abs() > 6000.0;
        if self.dragging {
            (self.rig.sway, self.rig.dip) = (Spring::REST, Spring::REST);
            self.rig.velocity = None;
        } else {
            // Moved by the desktop rather than by itself: no push from that.
            let teleported = jump(now.x) || jump(now.y);
            let now = if teleported { Vec2::default() } else { now };
            let was = self.rig.velocity.replace(now);
            let was = was.filter(|_| !teleported).unwrap_or(now);
            let (omega, damping) = match self.state {
                State::Hold => (6.4, 0.19),
                State::Jump | State::Fall => (9.0, 0.5),
                _ => (13.0, 0.40),
            };
            self.rig.sway.step(dt, now.x - was.x, omega, damping);
            if self.state == State::Hold {
                self.rig.dip.step(dt, now.y - was.y, 17.0, 0.28);
            } else {
                self.rig.dip = Spring::REST;
            }
        }
        if self
            .rig
            .leaving
            .is_some_and(|from| self.time - from.at > 0.25)
        {
            self.rig.leaving = None;
        }
        self.rig.last = Some(Shown {
            pose: pose(self),
            state: self.state,
            facing: side,
            time: self.time,
            pos: self.pos,
        });
    }
}

impl Memory {
    fn start(&mut self, old: (Pose, f64), facing: f64, at: f64, x: f64, next: State) {
        let turned = old.1 != facing;
        let pose = if turned { old.0.mirrored() } else { old.0 };
        // The springs go on underneath: leave their share out of the old pose.
        let from = pose.zip(inertia(next, self), |a, b| a - b);
        self.leaving = Some(HandOff {
            from,
            facing,
            turned,
            at,
            x,
        });
    }
}
