//! The animated body: a pose per state, hand-offs between poses, inertia, drawing.
//!
//! `target` is a pure function of the pet, so a pet that is only scrubbed through
//! time (Gallery, previews, tests) shows exactly that pose. `Memory` adds what a
//! living pet needs on top: the pose it is leaving and two small springs. Pins
//! (the cursor grip, a prop in the hands) are applied last and never see either.
//!
//! Units are sprite pixels at 100%, x forward (the drawer mirrors), y up.
//! Values stay fractional; only `draw` rounds.
use crate::activities::ActivityId;
use crate::engine::{corner_ease, ClimbFinish, Pet, State};
use crate::social::SocialKind;
use crate::Vec2;

mod acts;
mod air;
mod climb;
mod coffee;
mod draw;
mod drop;
mod finish;
mod keys;
mod rest;
mod run;
mod scenes;
#[cfg(test)]
mod soak;
#[cfg(test)]
mod tests;
mod variants;

#[cfg(test)]
pub(crate) use acts::cycle;
pub(crate) use air::{righted, turn, Turn};
pub(crate) use draw::draw;
pub(crate) use drop::{fallen, tucked};
pub(crate) use rest::{asleep, breath};
#[cfg(test)]
pub(crate) use run::cycle as run_cycle;
use scenes::calm;
pub(crate) use scenes::social::{props, After, Jump, Stack, Tag};
pub(crate) use variants::{variant, Action, Cast};

/// Resting toes from the feet anchor, left to right.
pub(crate) const TOES: [f64; 4] = [-25.0, -15.0, 10.0, 20.0];
/// Hip height over the floor in the neutral pose.
const LEG: f64 = 15.0;
const BODY_W: f64 = 60.0;
const BODY_H: f64 = 40.0;
/// The furthest a planted foot may trail its resting toe in a hand-off.
const STRIDE: f64 = 18.0;

/// One eye. The shapes are weights: the strongest wish above one half wins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Eye {
    /// This lid alone, on top of `Pose::open`.
    pub open: f64,
    pub happy: f64,
    pub squeeze: f64,
    /// Cut towards the nose.
    pub angry: f64,
    /// Half closed: unimpressed, focused.
    pub flat: f64,
    /// Cut away from the nose, under a low lid.
    pub sad: f64,
    /// This eye alone, off its place: x forward, y down.
    pub roll: Vec2,
}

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
    /// Sideways shear: positive moves the head forward. The same `lean` and
    /// `skew` together are a turn of the whole body.
    pub skew: f64,
    /// Offset of every foot from its resting toe.
    pub feet: [Vec2; 4],
    /// Offset of every hand from rest: x outwards, y up.
    pub hands: [Vec2; 2],
    pub look: Vec2,
    /// Both eyelids: 0 closed, 1 neutral, above 1 wide.
    pub open: f64,
    pub eyes: [Eye; 2],
    pub cheeks: f64,
    /// Which end carries the highlight, -1 (behind) to 1. Slides during a turn.
    pub shine: f64,
    /// Front hand held under the face.
    pub chin: f64,
    /// How far a hand reaches over the body from its side, in front of it.
    /// 0 is an arm at the side.
    pub over: [f64; 2],
    /// Arm length factor; a short arm is a hand behind the back.
    pub arm: [f64; 2],
    /// Part of the body covered with soot, from the feet up.
    pub soot: f64,
    /// Above one half only the props are drawn.
    pub hidden: f64,
    /// Turned to a wall: 1 is a narrow side view.
    pub slim: f64,
    /// Above one half the pet shows its back: no face.
    pub back: f64,
}

impl Pose {
    pub const NEUTRAL: Self = Self {
        x: 0.0,
        y: 0.0,
        sq: 1.0,
        lean: 0.0,
        skew: 0.0,
        feet: [Vec2 { x: 0.0, y: 0.0 }; 4],
        hands: [Vec2 { x: 0.0, y: 0.0 }; 2],
        look: Vec2 { x: 0.0, y: 0.0 },
        open: 1.0,
        eyes: [Eye {
            open: 1.0,
            happy: 0.0,
            squeeze: 0.0,
            angry: 0.0,
            flat: 0.0,
            sad: 0.0,
            roll: Vec2 { x: 0.0, y: 0.0 },
        }; 2],
        cheeks: 0.0,
        shine: -1.0,
        chin: 0.0,
        over: [0.0; 2],
        arm: [1.0; 2],
        soot: 0.0,
        hidden: 0.0,
        slim: 0.0,
        back: 0.0,
    };

    /// No change in any channel.
    const ZERO: Self = Self {
        sq: 0.0,
        open: 0.0,
        eyes: [Eye {
            open: 0.0,
            ..Self::NEUTRAL.eyes[0]
        }; 2],
        shine: 0.0,
        arm: [0.0; 2],
        ..Self::NEUTRAL
    };

    fn zip(self, o: Self, f: impl Fn(f64, f64) -> f64) -> Self {
        let v = |a: Vec2, b: Vec2| Vec2::new(f(a.x, b.x), f(a.y, b.y));
        let eye = |a: Eye, b: Eye| Eye {
            open: f(a.open, b.open),
            happy: f(a.happy, b.happy),
            squeeze: f(a.squeeze, b.squeeze),
            angry: f(a.angry, b.angry),
            flat: f(a.flat, b.flat),
            sad: f(a.sad, b.sad),
            roll: v(a.roll, b.roll),
        };
        Self {
            x: f(self.x, o.x),
            y: f(self.y, o.y),
            sq: f(self.sq, o.sq),
            lean: f(self.lean, o.lean),
            skew: f(self.skew, o.skew),
            feet: std::array::from_fn(|i| v(self.feet[i], o.feet[i])),
            hands: std::array::from_fn(|i| v(self.hands[i], o.hands[i])),
            look: v(self.look, o.look),
            open: f(self.open, o.open),
            eyes: std::array::from_fn(|i| eye(self.eyes[i], o.eyes[i])),
            cheeks: f(self.cheeks, o.cheeks),
            shine: f(self.shine, o.shine),
            chin: f(self.chin, o.chin),
            over: std::array::from_fn(|i| f(self.over[i], o.over[i])),
            arm: std::array::from_fn(|i| f(self.arm[i], o.arm[i])),
            soot: f(self.soot, o.soot),
            hidden: f(self.hidden, o.hidden),
            slim: f(self.slim, o.slim),
            back: f(self.back, o.back),
        }
    }

    fn eyes_both(&mut self, set: impl Fn(&mut Eye)) {
        self.eyes.iter_mut().for_each(set);
    }

    /// The same picture described by a pet that faces the other way.
    fn mirrored(self) -> Self {
        let flip = |v: Vec2| Vec2::new(-v.x, v.y);
        Self {
            x: -self.x,
            lean: -self.lean,
            skew: -self.skew,
            feet: std::array::from_fn(|i| flip(self.feet[3 - i])),
            hands: [self.hands[1], self.hands[0]],
            look: flip(self.look),
            shine: -self.shine,
            chin: 0.0,
            eyes: [1, 0].map(|i| Eye {
                roll: flip(self.eyes[i].roll),
                ..self.eyes[i]
            }),
            over: [self.over[1], self.over[0]],
            arm: [self.arm[1], self.arm[0]],
            ..self
        }
    }
}

/// A palm held to a point. Nothing may move it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pin {
    /// From the feet anchor: x forward, y down.
    pub at: Vec2,
    /// 0 is the free hand of the pose, 1 the pinned one.
    pub reach: f64,
    /// Closed around something: no arm is too short for it.
    pub firm: bool,
}

/// Points of the picture that are given, not posed: applied last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pins {
    pub hands: [Option<Pin>; 2],
    /// Middle of a sole.
    pub feet: [Option<Vec2>; 4],
    /// Middle of the top of the head.
    pub head: Option<Vec2>,
    /// The other hand at a wall, behind the body. With it both arms belong to
    /// the wall side: `hands[0]` is the near one.
    pub far: Option<Pin>,
}

impl Pins {
    pub const NONE: Self = Self {
        hands: [None; 2],
        feet: [None; 4],
        head: None,
        far: None,
    };

    /// Put feet and head where they belong; the drawer places the hands.
    fn hold(&self, pose: &mut Pose) {
        for (i, pin) in self.feet.iter().enumerate() {
            if let Some(at) = pin {
                pose.feet[i] = Vec2::new(at.x - TOES[i] - 2.5, -at.y);
            }
        }
        if let Some(at) = self.head {
            // The body stretches as far as it can, the legs do the rest.
            pose.x = at.x;
            pose.sq = ((-at.y - LEG - pose.y) / BODY_H).clamp(0.6, 1.4);
            pose.y = -at.y - BODY_H * pose.sq - LEG;
        }
    }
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

    /// A body on a short string whose upper end is moved by `way`. Here
    /// `speed` is that of the body in the world: a hand moves in jumps of a
    /// host frame, the body does not.
    fn tow(&mut self, dt: f64, way: f64, omega: f64, damping: f64) {
        const STRING: f64 = 48.0;
        const FAST: f64 = 700.0;
        let n = (dt * 240.0 - 1e-6).ceil().clamp(1.0, 24.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.speed -= (omega * omega * self.offset + 2.0 * damping * omega * self.speed) * h;
            self.speed = self.speed.clamp(-FAST, FAST);
            self.offset = (self.offset + self.speed * h - way / n).clamp(-STRING, STRING);
        }
    }
}

/// What a picture shows. A change of any part is a hand-off.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    state: State,
    activity: Option<ActivityId>,
    /// Drawn by the rig; the old drawing is only known roughly.
    owned: bool,
    /// Carried by the pointer.
    held: bool,
    /// Flies over a friend.
    leaps: bool,
}

impl Drawn {
    fn of(p: &Pet) -> Self {
        Self {
            state: match p.state {
                // One movement, whatever the engine calls its halves.
                _ if finish::current(p).is_some() => State::Climb,
                _ if creeping(p) => State::Walk,
                _ if calm::waking(p).is_some() => State::Stretch,
                state => drawn_as(state),
            },
            activity: p.activity.filter(|_| p.state == State::Activity),
            owned: owns(p),
            held: p.dragging,
            leaps: scenes::social::leaps(p),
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
    /// World position at that moment: planted feet stay there, not with the
    /// body. Moves along with whatever carries the pet.
    x: f64,
    /// The pair of legs that steps first; settled by the first step.
    lead: Option<usize>,
    /// Turned round within this gait, which goes on.
    about: Option<State>,
    /// Out of a run into a stand.
    brake: bool,
    /// Swung over the rim of a window: the weight comes down on top.
    settle: bool,
    /// Sat on a rim: the soles are below the ground they will stand on.
    hung: bool,
    /// Came down onto something in a game: no time to float. How long it takes.
    alight: Option<f64>,
    /// Up in the air from far off its feet, out of a scene or a leap over a
    /// friend that is none any more: this is no push-off.
    adrift: bool,
}

/// The pair that is in the air anyway steps first.
fn leading_pair(old: &Pose, to: &Pose) -> usize {
    let lifted = |pose: &Pose| pose.feet.iter().position(|foot| foot.y > 0.5);
    lifted(old).or_else(|| lifted(to)).unwrap_or(0) / 2
}

/// The last picture of a finished step.
#[derive(Clone, Copy, Debug)]
struct Shown {
    pose: Pose,
    drawn: Drawn,
    facing: f64,
    /// The pet has turned around since.
    turned: bool,
    time: f64,
    /// The state's own clock: it runs backwards when a scene restarts.
    clock: f64,
    x: f64,
    y: f64,
    gaze: Vec2,
    /// How far the gait has gone, and how many of its cycles that is.
    distance: f64,
    cycles: f64,
    /// On the way over a rim.
    rim: bool,
    /// The same, drawn by `finish`: at its end the pet is on top.
    finish: bool,
    /// Turn of the whole picture meanwhile.
    turn: air::Turned,
    /// Not quite awake yet.
    waking: bool,
    /// The laptop it was working on.
    desk: Option<calm::Left>,
}

impl HandOff {
    fn length(&self, state: State) -> f64 {
        if self.brake {
            run::BRAKE
        } else if self.about == Some(State::Run) {
            run::TURN
        } else if let Some(time) = self.alight {
            time
        } else if self.adrift {
            0.16
        } else if self.settle {
            0.34
        } else {
            handoff_time(state)
        }
    }
}

/// The clock of what a pet shows: a game has its own, whatever its states do.
fn clock(p: &Pet) -> f64 {
    match &p.social {
        Some(social) if p.state == State::Social => social.elapsed,
        _ => p.state_time,
    }
}

/// States with one and the same drawing.
fn drawn_as(state: State) -> State {
    match state {
        State::Approach => State::Walk,
        State::Chase => State::Run,
        other => other,
    }
}

/// No support under the feet.
fn airborne(state: State) -> bool {
    matches!(
        state,
        State::Jump | State::Fall | State::Thrown | State::Hold
    )
}

/// The feet carry the pet or lie on the ground.
fn stands(state: State) -> bool {
    matches!(state, State::Idle | State::Crouch | State::Social)
        || gait(state)
        || rest::rests(state)
        || calm::tells(state)
}

/// States that run on distance.
fn gait(state: State) -> bool {
    matches!(
        state,
        State::Walk | State::Approach | State::Run | State::Chase
    )
}

impl Shown {
    fn of(p: &Pet) -> Self {
        let pose = pose(p);
        Self {
            pose,
            desk: calm::left(p, &pose),
            waking: calm::waking(p).is_some(),
            drawn: Drawn::of(p),
            facing: facing(p),
            turned: false,
            time: p.time,
            clock: clock(p),
            x: p.pos.x,
            y: p.pos.y,
            gaze: p.gaze,
            distance: p.walk_distance,
            cycles: match drawn_as(p.state) {
                _ if creeping(p) => acts::cycles(p, p.rig.crept),
                State::Run => run::cycles(p),
                _ => acts::cycles(p, p.walk_distance),
            },
            rim: p.state == State::Ledge && p.corner_grip().is_some(),
            finish: finish::current(p).is_some(),
            turn: air::Turned::of(p),
        }
    }

    /// Whether the pet now shows something this picture does not lead to.
    fn outdated(&self, p: &Pet) -> bool {
        // A gait runs on distance and has no clock to restart.
        let now = Drawn::of(p);
        let one =
            self.finish && finish::current(p).is_some() || self.waking && calm::waking(p).is_some();
        let restarted = clock(p) < self.clock && !gait(now.state) && !one;
        self.drawn != now || restarted
    }
}

/// Presentation history of one pet. Never read by the simulation.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Memory {
    last: Option<Shown>,
    leaving: Option<HandOff>,
    /// `leaving` was started from `last` by a state change in this step.
    handed: bool,
    /// Nothing moved by itself since the last step: the pet was paused.
    paused: bool,
    pos: Option<Vec2>,
    /// Part of this step's displacement that came from the support.
    carried: Vec2,
    velocity: Option<Vec2>,
    /// Horizontal lag of the body behind its support, x forward.
    sway: Spring,
    /// The same for the legs of a carried pet: a longer pendulum.
    trail: Spring,
    /// Vertical lag under the cursor, y up.
    dip: Spring,
    /// The chase only follows a slow pointer: until when, and how far it went.
    creep: Option<f64>,
    crept: f64,
    /// When the pointer took hold of the body.
    taken: Option<f64>,
    /// How the present state began, for a rest and for getting up from one.
    /// None: the pet has no past, it is only shown.
    rest: Option<rest::Rest>,
    /// Since when it has been waking up.
    wake: Option<calm::Waking>,
    /// The engine's way over a rim, kept until the flourish after it ends.
    finish: Option<ClimbFinish>,
    /// Interrupted while the whole picture was turned.
    roll: Option<air::Roll>,
    /// The game it plays with others.
    play: scenes::social::Play,
    /// The prop of an interrupted scene.
    lost: Option<drop::Lost>,
    /// Shift of the gait in cycles, so that a turn goes on from the same soles.
    phase: f64,
    /// When and at what height the ground threw the falling body back up.
    bounce: Option<(f64, f64)>,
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

/// After a pointer that moves slower than a run the engine alternates between
/// a step of the chase and standing. That is one slow walk, not a hundred runs.
fn creeping(p: &Pet) -> bool {
    p.rig.creep.is_some_and(|until| p.time < until)
        && !p.dragging
        && match p.state {
            State::Idle => p.chase,
            State::Chase => p.walk_distance < run::RUN_UP,
            _ => false,
        }
}

/// Whether the rig draws this pet. Everything else keeps its old drawing.
pub(crate) fn owns(p: &Pet) -> bool {
    if p.dragging {
        return true;
    }
    if scenes::social::plays(p) {
        return true;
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
        State::Idle
        | State::Walk
        | State::Approach
        | State::Run
        | State::Chase
        | State::Crouch
        | State::Jump
        | State::Fall
        | State::Thrown
        | State::Land
        | State::Dizzy
        | State::Climb
        | State::Ledge
        | State::Hold
        | State::Sit
        | State::Sleep => true,
        State::Activity => scenes::of(p).is_some(),
        state => calm::tells(state),
    }
}

fn target(p: &Pet) -> Pose {
    if !owns(p) {
        return acts::outgoing(p);
    }
    if creeping(p) {
        return acts::walk(p, p.rig.crept);
    }
    if p.dragging {
        return air::carried(p);
    }
    if let Some(pose) = finish::pose(p).or_else(|| scenes::social::pose(p)) {
        return pose;
    }
    if calm::waking(p).is_some() {
        return calm::pose(p).unwrap_or(Pose::NEUTRAL);
    }
    let mut pose = match p.state {
        State::Idle => acts::idle(p),
        State::Walk | State::Approach => acts::walk(p, p.walk_distance),
        State::Run | State::Chase => run::run(p),
        State::Crouch => acts::crouch(p),
        State::Fall if air::turning(p) => air::thrown(p),
        State::Jump | State::Fall => acts::flight(p),
        State::Thrown => air::thrown(p),
        State::Dizzy => air::dizzy(p),
        State::Climb => climb::climb(p),
        State::Ledge => climb::ledge(p),
        State::Land => acts::land(p),
        State::Hold => acts::hold(p),
        State::Sit => rest::sit(p),
        State::Sleep => rest::sleep(p),
        State::Activity => scenes::of(p).map_or(Pose::NEUTRAL, |s| (s.pose)(p.state_time)),
        _ => calm::pose(p).unwrap_or(Pose::NEUTRAL),
    };
    if stands(p.state) && !rest::rests(p.state) {
        rest::get_up(p, &mut pose);
    }
    scenes::social::overlay(p, &mut pose);
    pose
}

/// `v` as long as it is small, never more than `limit`.
fn soft(v: f64, limit: f64) -> f64 {
    limit * (v / limit).tanh()
}

/// How the springs show in a state.
fn inertia(state: State, held: bool, m: &Memory) -> Pose {
    if held {
        return air::swing(m.sway, m.trail, m.dip);
    }
    let mut d = Pose::ZERO;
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
        // Too low to tip: only the head gives way.
        State::Sit | State::Sleep => d.skew = soft(m.sway.offset, 8.0) * 0.012,
        _ if state == State::Land || stands(state) => {
            // Standing: the feet hold and the weight carries on.
            let s = soft(m.sway.offset, 8.0);
            d.x = s;
            d.lean = s * 0.012;
        }
        State::Jump | State::Fall | State::Thrown => d.lean = soft(m.sway.offset, 8.0) * 0.010,
        _ => {}
    }
    d
}

fn handoff_time(state: State) -> f64 {
    match state {
        State::Jump => 0.04,
        State::Fall | State::Crouch => 0.10,
        State::Thrown => 0.11,
        State::Dizzy => 0.14,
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
    if from.brake {
        return run::brake(from, &old, to, p, p.time - from.at);
    }
    if from.about == Some(State::Run) {
        return run::turn(from, &old, to, p, p.time - from.at);
    }
    let w = corner_ease(u);
    let mut pose = old.zip(to, |a, b| a + (b - a) * w);
    let running = matches!(p.state, State::Run | State::Chase) && !creeping(p);
    let grounded = stands(p.state) && from.alight.is_none();
    if from.turned && grounded {
        pose.sq += 0.05 * (std::f64::consts::PI * u).sin();
    }
    let landed = matches!(p.state, State::Land | State::Dizzy);
    if from.settle {
        let sink = (std::f64::consts::PI * (u * 1.35).min(1.0)).sin();
        pose.sq -= 0.12 * sink;
        pose.y -= 4.0 * sink;
    }
    if landed {
        // The way the body came in goes on into the compression of the landing;
        // only the limbs trail behind it.
        let left = (1.0 - (p.time - from.at) / acts::sink(p)).max(0.0).powi(2);
        pose.sq = to.sq + (old.sq - 1.0) * left;
        pose.y = to.y + old.y * left;
        pose.eyes = to.eyes;
        for (side, hand) in pose.hands.iter_mut().enumerate() {
            // Raised hands come down with the head they are next to.
            let above = (old.hands[side].y - 14.0 * old.sq).max(0.0);
            hand.y = hand.y.min(14.0 * pose.sq + above * left);
        }
    }
    if from.about.is_some() {
        // The gait itself goes on from these soles, see `acts::reversed`.
        pose.feet = if u > 0.0 { to.feet } else { old.feet };
    } else if grounded || landed {
        // Feet that carried weight stay where they are in the world, then
        // step to the new stance one pair after the other. Never a slide.
        let drift = (from.x - p.pos.x) / scale(p) * facing(p);
        // A foot left too far behind is dragged along by its leg.
        // A runner leaves the ground under it too fast to wait for its turn.
        let (limit, wait) = if running {
            (24.0, 0.12)
        } else {
            (STRIDE, 0.42)
        };
        let trail = |x: f64| (x + drift).clamp(x.min(-limit), x.max(limit));
        for i in 0..4 {
            // Touching down means touching: no sole above or under the floor.
            let height = if landed {
                0.0
            } else if from.hung {
                old.feet[i].y
            } else {
                old.feet[i].y.max(0.0)
            };
            let start = Vec2::new(trail(old.feet[i].x), height);
            let goal = to.feet[i];
            let t = ((u - if i / 2 == from.lead.unwrap_or(0) {
                0.0
            } else {
                wait
            }) / (1.0 - wait))
                .clamp(0.0, 1.0);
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
    if !owns(p) {
        return pose;
    }
    let mut now = p.rig;
    // Only for a change since the last step: a pet that is scrubbed by hand
    // shows the target of any moment, and turned around its mirror image.
    if now
        .last
        .is_some_and(|last| last.time == p.time && last.outdated(p))
    {
        now.catch_up(p);
    }
    if let Some(from) = &now.leaving {
        let u = (p.time - from.at) / from.length(p.state);
        if (0.0..1.0).contains(&u) {
            pose = blend(from, pose, p, u);
        }
    }
    let mut pose = pose.zip(inertia(p.state, p.dragging, &now), |a, b| a + b);
    if p.dragging {
        air::hang(p, &mut pose);
    }
    pose
}

/// The pinned points, taken from the engine or the scene, never from the pose.
pub(crate) fn pins(p: &Pet) -> Pins {
    let mut pins = scenes::of(p).map_or_else(|| climb::pins(p), |s| (s.pins)(p.state_time));
    if let Some((aim, reach, attached)) = p.cursor_arm_pose() {
        // One palm on each side of the pointer, which stays visible.
        let (aside, below) = if attached { (10.0, 0.0) } else { (12.0, 4.75) };
        pins.hands = [-aside, aside].map(|dx| {
            Some(Pin {
                at: Vec2::new(aim.x * facing(p) + dx, aim.y + below),
                reach,
                firm: attached,
            })
        });
    }
    pins
}

impl Pet {
    /// Called with the old state still in place.
    pub(crate) fn rig_leave(&mut self, next: State) {
        if creeping(self) && matches!(next, State::Idle | State::Chase) {
            return;
        }
        if finish::goes_on(self, next) {
            return;
        }
        if next == State::Idle && self.state == State::Stretch && calm::waking(self).is_some() {
            // Still at it; `Stretch` was only its first second.
            return;
        }
        if drawn_as(next) == drawn_as(self.state) && !self.dragging && gait(next) {
            return;
        }
        // Prefer the picture that was really shown: on a landing the engine has
        // already stopped the fall when it changes the state, and a pair scene
        // may have set another state since.
        let mut last = self
            .rig
            .last
            .filter(|last| last.time <= self.time)
            .unwrap_or_else(|| Shown::of(self));
        self.rig.turn(&mut last, facing(self));
        self.rig.last = Some(last);
        self.rig.start(&last, self.time, next, self.dragging);
        self.rig.handed = true;
        if matches!(next, State::Land | State::Dizzy) {
            self.rig.impact = self.squash;
        }
        calm::begin(self, next);
    }

    /// The support moved under the pet and took it along, soles included.
    pub(crate) fn rig_carry(&mut self, dx: f64, dy: f64) {
        self.rig.carry(dx, dy);
        self.rig.carried.x += dx;
        self.rig.carried.y += dy;
    }

    /// The ground at this height throws the falling body back up.
    pub(crate) fn rig_bounce(&mut self, ground: f64) {
        self.rig.bounce = Some((self.time, ground));
    }

    /// The host shows the pet without simulating it, or does not show it.
    pub(crate) fn rig_pause(&mut self) {
        self.rig.paused = true;
    }

    /// Start of a simulation step.
    pub(crate) fn rig_resume(&mut self) {
        self.rig.carried = Vec2::default();
        if self.rig.last.is_none() {
            // The very first step may already change the state.
            self.rig.last = Some(Shown::of(self));
        }
        if !std::mem::take(&mut self.rig.paused) {
            return;
        }
        // Whatever moved the pet meanwhile was not a movement of its body.
        if let Some(from) = self.rig.pos.replace(self.pos) {
            if from != self.pos {
                self.rig.carry(self.pos.x - from.x, self.pos.y - from.y);
                self.rig.velocity = None;
            }
        }
    }

    /// End of a simulation step.
    pub(crate) fn rig_advance(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        // Real displacement: walks and the cursor grip store no velocity.
        let from = self.rig.pos.replace(self.pos).unwrap_or(self.pos);
        let moved = Vec2::new(self.pos.x - from.x, self.pos.y - from.y);
        let carried = self.rig.carried;
        let own = (moved.x - carried.x).hypot(moved.y - carried.y);
        // First of all: the end of a flourish is a hand-off like any other.
        self.rig.finish = finish::follow(self, own > 1e-6);
        if calm::waking(self).is_none() {
            self.rig.wake = None;
        }
        let mut rig = self.rig;
        let stopped =
            |last: Shown| last.drawn.state == State::Run && self.state == State::Idle && self.chase;
        if creeping(self)
            || rig
                .last
                .is_some_and(|l| stopped(l) && l.distance < run::RUN_UP)
        {
            if !creeping(self) {
                rig.crept = 0.0;
            }
            // Renewed by every step of the chase.
            if !creeping(self) || self.state == State::Chase {
                rig.creep = Some(self.time + 0.25);
            }
        }
        self.rig.creep = rig.creep;
        rig.catch_up(self);
        self.rig = rig;
        let before = self.rig.last.take();
        self.rig.handed = false;
        let k = scale(self) * dt;
        if creeping(self) {
            self.rig.crept += moved.x.abs().min(400.0 * dt);
        }
        let now = Vec2::new(moved.x * facing(self) / k, -moved.y / k);
        let jump = |v: f64| !v.is_finite() || v.abs() > 6000.0;
        if self.dragging {
            if self.rig.taken.is_none() {
                self.rig.taken = Some(self.time - dt);
                (self.rig.sway.speed, self.rig.dip) = (0.0, Spring::REST);
                self.rig.trail = self.rig.sway;
            }
            self.rig.velocity = None;
            let (x, y) = (now.x * dt, now.y * dt);
            self.rig.sway.tow(dt, x, 8.5, 0.24);
            self.rig.trail.tow(dt, x, 6.0, 0.30);
            self.rig.dip.tow(dt, y, 15.0, 0.30);
        } else {
            if self.rig.taken.take().is_some() {
                // Let go: what is left of the swing calms down in the flight.
                self.rig.sway.speed = 0.0;
                self.rig.trail = Spring::REST;
            }
            // Moved by the desktop rather than by itself: no push from that.
            let teleported = jump(now.x) || jump(now.y);
            let now = if teleported { Vec2::default() } else { now };
            let old = self.rig.velocity.replace(now);
            let old = old.filter(|_| !teleported).unwrap_or(now);
            let (omega, damping) = match self.state {
                State::Hold => (6.4, 0.19),
                State::Jump | State::Fall | State::Thrown => (9.0, 0.5),
                _ => (13.0, 0.40),
            };
            self.rig.sway.step(dt, now.x - old.x, omega, damping);
            if self.state == State::Hold {
                self.rig.dip.step(dt, now.y - old.y, 17.0, 0.28);
            } else {
                self.rig.dip = Spring::REST;
            }
            // Its old soles are somewhere else. In the air there are none, and
            // a quick pointer or a screen edge may move the pet as far.
            if !airborne(self.state)
                && (jump((moved.x - carried.x) / k) || jump((moved.y - carried.y) / k))
            {
                self.rig.leaving = None;
            }
            if self.rig.finish.is_some() {
                // The tracks have the whole weight in them already.
                (self.rig.sway, self.rig.velocity) = (Spring::REST, None);
            }
        }
        if self
            .rig
            .leaving
            .is_some_and(|from| self.time - from.at > from.length(self.state) + 0.05)
        {
            self.rig.leaving = None;
        }
        if let Some(before) = &before {
            self.rig.roll = air::Roll::after(before, self);
        }
        self.rig.roll = self.rig.roll.filter(|roll| !roll.over(self.time));
        if self
            .rig
            .lost
            .is_some_and(|lost| lost.over(self.time) || drop::gone(&lost, self))
        {
            self.rig.lost = None;
        }
        if self.rig.leaving.is_some_and(|from| from.lead.is_none()) {
            let to = target(self);
            if let Some(from) = &mut self.rig.leaving {
                from.lead = Some(leading_pair(&from.from, &to));
            }
        }
        let mut shown = Shown::of(self);
        if let Some(before) = before.filter(|_| shown.clock == 0.0 && !shown.drawn.owned) {
            // A pair scene may replace this state before anybody sees it.
            shown.pose = before.pose;
        }
        self.rig.last = Some(shown);
        let mut play = self.rig.play;
        play.follow(self);
        self.rig.play = play;
    }
}

impl Memory {
    /// A state, scene or side that changed without `rig_leave`, for example by
    /// a pair scene: leave the last picture now.
    fn catch_up(&mut self, p: &Pet) {
        let Some(mut last) = self.last else { return };
        self.turn(&mut last, facing(p));
        if !self.handed && (last.turned || last.outdated(p)) {
            let phase = self.phase;
            self.start(&last, last.time, p.state, p.dragging);
            self.turn_gait(&last, phase, p);
            if let Some(rest) = self.rest.as_mut().filter(|_| last.finish) {
                rest.late = p.state_time;
            }
        }
        self.last = Some(last);
    }

    /// A pet that turns round while it walks or runs keeps a pair of soles on
    /// the ground: its new gait starts at the step the old one was in.
    fn turn_gait(&mut self, last: &Shown, phase: f64, p: &Pet) {
        let gait = last.drawn.state;
        let Some(from) = self.leaving.as_mut() else {
            return;
        };
        if !last.turned || from.brake || Drawn::of(p) != last.drawn {
            return;
        }
        let (begin, goes_on) = match gait {
            State::Walk => acts::reversed(p, last.cycles + phase, &from.from),
            State::Run => (run::reversed(p, &from.from), true),
            _ => return,
        };
        self.phase = begin - last.cycles;
        from.about = goes_on.then_some(gait);
    }

    fn turn(&mut self, last: &mut Shown, side: f64) {
        if last.facing == side {
            return;
        }
        last.pose = last.pose.mirrored();
        last.facing = side;
        last.turned = !last.turned;
        self.sway.offset *= -1.0;
        self.sway.speed *= -1.0;
        self.trail.offset *= -1.0;
        self.trail.speed *= -1.0;
        if let Some(v) = &mut self.velocity {
            v.x *= -1.0;
        }
    }

    fn carry(&mut self, dx: f64, dy: f64) {
        if let Some(lost) = &mut self.lost {
            lost.carry(dx, dy);
        }
        if let Some(from) = &mut self.leaving {
            from.x += dx;
        }
        if let Some(last) = &mut self.last {
            last.x += dx;
        }
    }

    fn start(&mut self, last: &Shown, at: f64, next: State, held: bool) {
        let leaves = held || airborne(next) || next == State::Climb;
        self.rest = Some(rest::Rest::after(last, self.rest, next, held));
        self.phase = 0.0;
        self.lost = drop::lost(last, at, leaves).or(self.lost);
        // The springs go on underneath: leave their share out of the old pose.
        let from = last.pose.zip(inertia(next, held, self), |a, b| a - b);
        self.leaving = Some(HandOff {
            from,
            facing: last.facing,
            turned: last.turned,
            at,
            x: last.x,
            lead: None,
            about: None,
            brake: run::brakes(last.drawn.state, last.distance, next),
            settle: last.rim && !last.finish && next == State::Idle,
            hung: last.drawn.state == State::Sit,
            adrift: airborne(next)
                && (last.drawn.leaps || last.pose.x.hypot(last.pose.y.max(0.0)) > 12.0),
            alight: (next == State::Social && airborne(last.drawn.state))
                .then(|| self.play.landing()),
        });
    }
}
