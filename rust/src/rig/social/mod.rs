//! What pets do together.
//!
//! Every pet is drawn in its own window and knows nothing about the picture of
//! the other one. Both are pure functions of the same few numbers instead: the
//! clock of the pair, the role, the way they picked and the distance between
//! them. So palms meet and glances cross without a word between two windows.
//!
//! One file per kind. A kind has several ways of being played, both pets play
//! the same one; `rig::variants` picks it.
use super::cast::{Act, Mood, Tracks};
use super::Stage;
use crate::engine::{Pet, State};
use crate::palette::Palette;
use crate::render::{Canvas, FEET_X, FEET_Y};
use crate::rig::draw::{hand, Body, Brush};
use crate::rig::keys::{sample, Ease};
use crate::rig::variants::{variant, Action};
use crate::rig::{facing, scale, Pose, Turn};
use crate::social::{SocialActivity, SocialKind, SocialRole};
use crate::Vec2;

mod comfort;
mod dance;
mod five;
mod gift;
mod greet;
mod laptop;
mod leap;
pub(in crate::rig) mod nod;
mod rough;
mod snow;
mod tag;
#[cfg(test)]
mod tests;
mod tower;
mod train;

pub(crate) use leap::Jump;
pub(crate) use nod::After;
pub(crate) use tag::Tag;
pub(crate) use tower::{Rival, Stack, AGAIN, SHOW};
use Ease::{Both, Out, Over};

/// Everything the acting of one pet depends on.
#[derive(Clone, Copy, Debug)]
pub(in crate::rig) struct Cue {
    kind: SocialKind,
    /// Clock of the pair.
    t: f64,
    /// Began it; the other one answers.
    lead: bool,
    way: usize,
    /// To the partner's feet in own sprite pixels: ahead, and up.
    gap: f64,
    rise: f64,
    /// Size of the partner, as a multiple of the own one.
    peer: f64,
    /// The one that needs comfort.
    low: bool,
    /// Still on the way to each other: one comes, the other waits for it.
    coming: bool,
    /// One of them came running for this game: they have waved already.
    met: bool,
    /// The whole tower this pet is a part of.
    stack: Option<Stack>,
    tag: Tag,
    jump: Jump,
}

/// One kind of play. All of it is seen from a pet that faces its partner.
struct Duet {
    kind: SocialKind,
    pose: fn(&Cue) -> Pose,
    /// The whole pet turned over, in the same sense.
    turn: fn(&Cue) -> Turn,
    /// Props, painted upright whatever the pet does.
    behind: fn(&mut Stage<'_, '_>, &Cue),
    front: fn(&mut Stage<'_, '_>, &Cue),
}

impl Duet {
    const BARE: Self = Self {
        kind: SocialKind::Greeting,
        pose: |_| Pose::NEUTRAL,
        turn: |_| Turn::NONE,
        behind: |_, _| {},
        front: |_, _| {},
    };
}

const DUETS: &[Duet] = &[
    greet::DUET,
    five::DUET,
    dance::DUET,
    comfort::DUET,
    laptop::DUET,
    tower::DUET,
    tag::DUET,
    leap::DUET,
    rough::DUET,
    snow::DUET,
    gift::DUET,
    train::DUET,
];

fn duet(kind: SocialKind) -> Option<&'static Duet> {
    DUETS.iter().find(|duet| duet.kind == kind)
}

/// What the coordinator told this pet about the game it is in.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::rig) struct Play {
    /// Size of the partner on the desktop; 0 if nobody said so.
    peer: f64,
    /// Who needs comfort, as far as anybody said so.
    low: Option<bool>,
    coming: bool,
    met: bool,
    stack: Option<Stack>,
    tag: Option<Tag>,
    jump: Option<Jump>,
    /// How the last game ended, and when.
    after: Option<(After, f64)>,
    /// The last picture of a game, to put its props away if it breaks off.
    shown: Option<(Cue, f64, f64)>,
}

/// Seconds the props of a broken off game take to disappear.
const TUCK: f64 = 0.16;

impl Play {
    /// The tower this pet is a part of, or the last one.
    pub fn stack(&self) -> Option<Stack> {
        self.stack
    }

    /// How long the soles take to come down for good: on a head at once, on the
    /// ground after a leap a little longer, since the legs come from far apart.
    pub fn landing(&self) -> f64 {
        if self.jump.is_some() {
            0.1
        } else {
            0.06
        }
    }

    /// After every step of the simulation.
    pub fn follow(&mut self, p: &Pet) {
        if let Some(cue) = cue(p) {
            self.shown = Some((cue, facing(p), p.time));
        } else {
            if self.shown.is_some_and(|(.., at)| p.time - at > TUCK) {
                self.shown = None;
            }
            self.coming &= p.social.is_some();
        }
        self.forget(p);
    }
}

/// The game this pet is drawn in, unless it only runs or jumps for it.
fn cue(p: &Pet) -> Option<Cue> {
    let social = p.social.filter(|_| !p.dragging)?;
    let posed = match p.state {
        State::Social => true,
        State::Laptop => social.kind == SocialKind::ShareLaptop,
        _ => false,
    };
    posed.then(|| cue_of(p, &social))
}

fn cue_of(p: &Pet, social: &SocialActivity) -> Cue {
    let k = scale(p);
    let play = &p.rig.play;
    Cue {
        kind: social.kind,
        t: social.elapsed,
        lead: social.role == SocialRole::Initiator,
        way: variant(p, action(social.kind)) % WAYS,
        gap: social.partner_offset.x.abs() / k,
        rise: -social.partner_offset.y / k,
        peer: if play.peer > 0.0 { play.peer / k } else { 1.0 },
        low: play.low.unwrap_or(social.role == SocialRole::Partner),
        coming: play.coming,
        met: play.met,
        stack: play.stack,
        tag: play.tag.unwrap_or(Tag::EMPTY),
        jump: play.jump.unwrap_or(Jump::EMPTY),
    }
}

/// Every kind has that many ways.
const WAYS: usize = 3;

fn action(kind: SocialKind) -> Action {
    match kind {
        SocialKind::Greeting => Action::Greet,
        SocialKind::HighFive => Action::Five,
        SocialKind::DanceTogether => Action::Duet,
        SocialKind::ShareLaptop => Action::Share,
        SocialKind::Comfort => Action::Comfort,
        SocialKind::Tag => Action::Tag,
        SocialKind::Tower => Action::Tower,
        SocialKind::Leapfrog => Action::Leapfrog,
        SocialKind::RoughPlay => Action::Shove,
        SocialKind::Snowballs => Action::Snow,
        SocialKind::Train => Action::Train,
        SocialKind::Present => Action::Give,
    }
}

/// How the temperaments like the three ways of a kind.
fn taste(kind: SocialKind, profile: usize) -> [u32; WAYS] {
    match (kind, profile) {
        // Calm, lively, thoughtful, curious.
        (SocialKind::Greeting, 0) => [2, 3, 2],
        (SocialKind::Greeting, 1) => [5, 2, 1],
        (SocialKind::Greeting, 2) => [1, 3, 4],
        (SocialKind::HighFive, 1) => [2, 2, 4],
        (SocialKind::HighFive, 2) => [3, 4, 1],
        _ => [1, 1, 1],
    }
}

/// How far from its feet a pet can paint a small thing in one piece. What flies
/// from one to the other has to be handed over at half the way.
const HALFWAY: f64 = 112.0;

/// Ways in which something flies all the way over to the friend.
fn throws(kind: SocialKind, way: usize) -> bool {
    match kind {
        SocialKind::Comfort => way == comfort::HEART,
        SocialKind::DanceTogether => way == dance::WAVE,
        SocialKind::Snowballs => way != snow::LARGE_ONE,
        _ => false,
    }
}

/// Whether the rig draws this pet because of the game it is in.
pub(in crate::rig) fn plays(p: &Pet) -> bool {
    cue(p).is_some() || !p.dragging && p.state == State::Run && p.social.is_some()
}

pub(in crate::rig) fn pose(p: &Pet) -> Option<Pose> {
    let cue = cue(p)?;
    let mut pose = (duet(cue.kind)?.pose)(&cue);
    crate::rig::acts::bump(p, &mut pose);
    if cue.kind != SocialKind::Tower {
        lift_clear(&mut pose);
        // Down to a small friend, up to a large one.
        let up = (4.0 * (cue.peer - 1.0)).clamp(-3.0, 3.0);
        pose.look.y -= up * (pose.look.x / 7.0).clamp(0.0, 1.0);
    }
    smile_inside(&mut pose);
    Some(pose)
}

/// A smiling eye is wider than an open one: it stays on the body.
fn smile_inside(pose: &mut Pose) {
    if pose.eyes.iter().any(|eye| eye.happy > 0.5) {
        pose.look.x = pose.look.x.clamp(-6.0, 6.0);
    }
}

/// `under_the_eyes` for a finished pose.
fn below_the_eyes(pose: &mut Pose, side: usize) {
    let over = pose.over[side];
    let down = (over / 10.0).clamp(0.0, 1.0);
    let low = -(pose.look.y.max(0.0) + 7.0);
    pose.hands[side].y += (low - pose.hands[side].y).min(0.0) * down;
    pose.over[side] = 2.0 * (over - 10.0).max(0.0);
}

/// A hand on its way over the body goes under the eyes: first down, then in.
fn under_the_eyes(act: &mut Act, side: usize) {
    let over = act.over[side];
    let down = (over / 10.0).clamp(0.0, 1.0);
    let low = -(act.look.y.max(0.0) + 7.0);
    act.up[side] += (low - act.up[side]).min(0.0) * down;
    act.over[side] = 2.0 * (over - 10.0).max(0.0);
    if down > 0.0 {
        // A deep bow brings it to the ground, not under it.
        let pose = act.pose();
        let (_, y, _) = hand(&Body::of(&pose), &pose, side);
        act.up[side] += (f64::from(y + 12) - GROUND).max(0.0);
    }
}

/// A low body that leans keeps its corner on the ground, not under it.
fn lift_clear(pose: &mut Pose) {
    let body = Body::of(pose);
    let low = [body.left, body.right() - 1].map(|x| body.bottom + body.tilt(x));
    let under = low[0].max(low[1]) - crate::rig::draw::GROUND;
    if under > 0 {
        pose.y += f64::from(under);
    }
}

/// What a game adds to a pet that runs or flies for it, or is just out of it.
pub(in crate::rig) fn overlay(p: &Pet, pose: &mut Pose) {
    if p.dragging {
        return;
    }
    let Some(social) = &p.social else {
        nod::overlay(p, pose);
        return;
    };
    let cue = cue_of(p, social);
    let flies = matches!(p.state, State::Jump | State::Fall);
    match social.kind {
        SocialKind::Greeting if cue.coming && p.state == State::Run => greet::run_up(cue.t, pose),
        SocialKind::Tag if p.state == State::Run => tag::overlay(p, &cue, pose),
        SocialKind::RoughPlay if p.state == State::Run => rough::charge(&cue, pose),
        SocialKind::Train if p.state == State::Run => train::overlay(&cue, pose),
        SocialKind::Leapfrog if flies => leap::overlay(&cue, pose),
        SocialKind::Tower if flies => tower::overlay(p, &cue, pose),
        _ => {}
    }
}

/// Whether a game or the end of one may turn this pet over.
pub(in crate::rig) fn turns(p: &Pet) -> bool {
    cue(p).is_some() || leaps(p) || nod::lies(p)
}

/// In the air for a game of leapfrog.
pub(in crate::rig) fn leaps(p: &Pet) -> bool {
    matches!(p.state, State::Jump | State::Fall)
        && !p.dragging
        && p.social.is_some_and(|s| s.kind == SocialKind::Leapfrog)
}

pub(in crate::rig) fn turn(p: &Pet) -> Option<Turn> {
    let flies = matches!(p.state, State::Jump | State::Fall) && !p.dragging;
    let turn = match (&p.social, cue(p)) {
        (_, Some(cue)) => (duet(cue.kind)?.turn)(&cue),
        (Some(social), _) if flies && social.kind == SocialKind::Leapfrog => {
            leap::turn(&cue_of(p, social))
        }
        _ => nod::turn(p)?,
    };
    if turn == Turn::NONE && flies {
        return None;
    }
    let side = facing(p);
    Some(Turn {
        angle: turn.angle * side,
        middle: turn.middle.map(|at| Vec2::new(at.x * side, at.y)),
        ..turn
    })
}

/// Props of the game behind the pet or in front of it.
pub(crate) fn props(p: &Pet, canvas: &mut Canvas, front: bool) {
    if let Some(cue) = cue(p) {
        let pose = crate::rig::pose(p);
        paint(&cue, &pose, facing(p), p.body_color, canvas, front);
    } else if front && (p.rig.play.after.is_some() || train::steams(p)) {
        let pose = crate::rig::pose(p);
        let stage = &mut Stage {
            brush: &mut Brush::melting(canvas, facing(p) < 0.0),
            body: &Body::of(&pose),
            pose: &pose,
            t: p.time,
            palette: &Palette::from_rgb(p.body_color),
        };
        if train::steams(p) {
            train::steam(stage, p.time, p.state_time);
        } else {
            nod::front(p, stage);
        }
    }
}

/// The props of a game that broke off, at full size, and how large they are.
pub(in crate::rig) fn tucked(p: &Pet, canvas: &mut Canvas) -> Option<f64> {
    let (last, side, at) = p.rig.play.shown.filter(|_| cue(p).is_none())?;
    let u = (p.time - at) / TUCK;
    if !(0.0..1.0).contains(&u) || last.t > crate::social::duration(last.kind) - 0.1 {
        return None;
    }
    let pose = (duet(last.kind)?.pose)(&last);
    for front in [false, true] {
        paint(&last, &pose, side, p.body_color, canvas, front);
    }
    Some(1.0 - 0.9 * u)
}

fn paint(cue: &Cue, pose: &Pose, side: f64, color: u32, canvas: &mut Canvas, front: bool) {
    let Some(duet) = duet(cue.kind) else { return };
    let mut stage = Stage {
        brush: &mut Brush::melting(canvas, side < 0.0),
        body: &Body::of(pose),
        pose,
        t: cue.t,
        palette: &Palette::from_rgb(color),
    };
    let part = if front { duet.front } else { duet.behind };
    part(&mut stage, cue);
}

impl Pet {
    /// The coordinator starts a game of two or more. `low` is the one of them
    /// that feels worse.
    pub(crate) fn rig_play(&mut self, kind: SocialKind, way: usize, low: bool) {
        self.cast.take(action(kind), way);
        self.rig.play.low = Some(low);
        self.rig.play.met = self.rig.play.coming;
        self.rig.play.coming = false;
        self.rig.play.stack = None;
        self.rig.play.tag = None;
        self.rig.play.jump = None;
        self.rig.play.after = None;
    }

    /// After every step of a game of tag.
    pub(crate) fn rig_tag(&mut self, tag: Tag) {
        self.rig.play.tag = Some(tag);
    }

    /// When a leap begins and when it ends.
    pub(crate) fn rig_jump(&mut self, jump: Jump) {
        self.rig.play.jump = Some(jump);
    }

    pub(crate) fn rig_landed(&mut self, at: f64) {
        if let Some(jump) = &mut self.rig.play.jump {
            jump.landed = Some(at);
        }
    }

    /// The game is over for this pet.
    pub(crate) fn rig_after(&mut self, after: After) {
        self.rig.play.after = Some((after, self.time));
    }

    /// The way the two take leave after a game.
    pub(crate) fn rig_sign(&mut self, way: usize) {
        self.cast.take(Action::Nod, way);
    }

    pub(crate) fn rig_choose_sign(&self, other: Option<usize>) -> usize {
        let mut weights = [3, 2, 2];
        if let Some(way) = other {
            weights[way % WAYS] = 0;
        }
        let mut cast = self.cast;
        cast.pick(self.id, Action::Nod, &weights);
        cast.last(Action::Nod).unwrap_or(0)
    }

    pub(crate) fn rig_last_sign(&self) -> Option<usize> {
        self.cast.last(Action::Nod)
    }

    /// After every step of a tower.
    /// It is about to catch a friend: who is how large, since when it stands
    /// there, and when the other one comes down.
    pub(crate) fn rig_expect(&mut self, sizes: [f64; 2], now: f64, due: f64) {
        let mut stack = Stack {
            len: 2,
            by_hand: true,
            ..Stack::EMPTY
        };
        stack.scales[..2].copy_from_slice(&sizes.map(|size| size.clamp(0.5, 3.0)));
        stack.landed[0] = 0.0;
        stack.due[1] = due.max(now);
        self.rig_stack(stack);
    }

    pub(crate) fn rig_stack(&mut self, stack: Stack) {
        self.rig.play.stack = Some(stack);
    }

    /// Which way this pet, the one that begins, wants to do it; never the way
    /// that it or the others did last, if that leaves any.
    /// `far` is the distance in sprites of both together.
    pub(crate) fn rig_choose(&self, kind: SocialKind, others: &[Option<usize>], far: f64) -> usize {
        let mut weights = taste(kind, self.motion_profile());
        for (way, weight) in weights.iter_mut().enumerate() {
            if far > HALFWAY && throws(kind, way) {
                *weight = 0;
            }
            if kind == SocialKind::Snowballs && way == snow::LARGE_ONE && far < snow::ROOM {
                *weight = 0;
            }
        }
        let possible = weights;
        for way in others.iter().flatten() {
            weights[way % WAYS] = 0;
        }
        if weights == [0; WAYS] {
            weights = possible;
        }
        let mut cast = self.cast;
        cast.pick(self.id, action(kind), &weights);
        cast.last(action(kind)).unwrap_or(0)
    }

    pub(crate) fn rig_last_way(&self, kind: SocialKind) -> Option<usize> {
        self.cast.last(action(kind))
    }

    /// One pet runs up to the other before the game.
    pub(crate) fn rig_coming(&mut self) {
        self.rig.play.coming = true;
    }

    /// After every step of a game: how large the partner is on the desktop.
    pub(crate) fn rig_meet(&mut self, peer: f64) {
        self.rig.play.peer = if peer.is_finite() {
            peer.clamp(0.5, 3.0)
        } else {
            0.0
        };
    }
}

// ---- gestures that several games use

const GROUND: f64 = FEET_Y;
const CX: f64 = FEET_X;
/// A stiff arm has this much hand over the shoulder at rest, in pixels.
const HIGH: f64 = 25.5;

/// Waves a raised hand between two moments.
fn wave(act: &mut Act, t: f64, side: usize, (from, to): (f64, f64), size: f64, high: f64) {
    let k = sample(
        t,
        &[
            (from, 0.0, Both),
            (from + 0.16, 1.0, Over),
            (to - 0.16, 1.0, Both),
            (to, 0.0, Both),
        ],
    );
    let w = ((t - from) * 15.0).sin();
    act.up[side] += k * (high + 3.3 * size * w);
    act.out[side] += k * (1.1 + 2.7 * size * w);
    act.lean += 0.045 * size * k * w * [-1.0, 1.0][side];
}

/// A hop with its crouch before and the give after it: off the ground between
/// `from` and `to`.
fn hop(act: &mut Act, t: f64, from: f64, to: f64, height: f64) {
    spring(act, t, (from, to), height, 1.0);
}

/// The same with less of a crouch before it: a fright has none.
fn spring(act: &mut Act, t: f64, (from, to): (f64, f64), height: f64, wind_up: f64) {
    let u = ((t - from) / (to - from)).clamp(0.0, 1.0);
    let arc = 4.0 * u * (1.0 - u);
    act.lift += height * arc;
    act.tuck = act.tuck.max(arc);
    let size = (height / 13.0).clamp(0.45, 1.2);
    let load = [
        (from - 0.16, 0.0, Both),
        (from - 0.05, 1.0, Both),
        (from, 0.0, Both),
    ];
    let push = [
        (from, 0.0, Both),
        (from + 0.04, 1.0, Both),
        (from + 0.16, 0.0, Both),
    ];
    let give = [
        (to - 0.01, 0.0, Both),
        (to + 0.04, 1.0, Out),
        (to + 0.22, 0.0, Both),
    ];
    act.sq += size
        * (0.10 * sample(t, &push) - 0.16 * wind_up * sample(t, &load) - 0.20 * sample(t, &give));
}

/// 0 to 1 between two moments, smoothly.
fn rise(t: f64, from: f64, to: f64) -> f64 {
    Both.at(((t - from) / (to - from)).clamp(0.0, 1.0))
}

/// 1 between two moments, with ramps of `edge` seconds inside of them.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    rise(t, from, from + edge) * (1.0 - rise(t, to - edge, to))
}

/// The point where two hands meet, from the feet: ahead and up. Shared by size,
/// so that it is as far ahead for the small one as for the big one, and within
/// reach of both.
fn meeting(cue: &Cue, height: f64) -> Vec2 {
    let up = height * (1.0 + cue.peer) / 2.0;
    let up = up.min(1.25 * height * cue.peer.min(1.0));
    Vec2::new(cue.gap / (1.0 + cue.peer), up + cue.rise / 2.0)
}

/// Furthest point ahead that the hand of a standing pet reaches.
const ARM: f64 = 50.0;

/// Puts the palm of the front hand on a point, seen from the feet: its outer
/// edge touches there. If that is too far, the pet comes closer as well.
fn reach(act: &mut Act, at: Vec2, short: f64, k: f64) {
    let near = k.clamp(0.0, 1.0);
    let closer = (at.x - ARM).max(0.0);
    act.x += closer * near;
    if closer > 3.0 {
        // In steps, there and back.
        act.nearer(closer, near);
    }
    act.touch(1, Vec2::new(CX + at.x - 5.0 - short, GROUND - at.y), k);
}

/// Turns the pet around its own axis, by an angle in radians: the face slides
/// over the body, the back follows.
pub(in crate::rig) fn whirl(pose: &mut Pose, angle: f64) {
    let turned = angle.sin().hypot(1.0 - angle.cos());
    if turned < 1e-6 {
        return;
    }
    // The eyes sit half a body apart, on a round body.
    let at = [-0.5_f64, 0.5].map(|side| {
        let way = angle + side.asin();
        (29.0 * way.sin(), way.cos() > 0.15)
    });
    let home = [-15.0, 15.0];
    let look = pose.look.x * angle.cos().max(0.0);
    for side in [0, 1] {
        let (x, seen) = at[side];
        // Behind the edge it is covered by the other one.
        let x = if seen { x } else { at[1 - side].0 };
        // The glance goes along, but never over the edge.
        pose.eyes[side].roll.x = (x + look).clamp(-20.0, 20.0) - look - home[side];
    }
    pose.look.x = look;
    pose.back = f64::from(!at[0].1 && !at[1].1);
    pose.slim = pose.slim.max(0.55 * angle.sin().abs());
    pose.shine = -angle.cos();
}

const GOLD: u32 = 0xF2BC4B;
const WIND: u32 = 0xA9B0BC;

/// Small stars around the head of a pet that sees them.
fn circling(stage: &mut Stage<'_, '_>, t: f64, k: f64) {
    if k < 0.3 {
        return;
    }
    let head = stage.head();
    for i in 0..3 {
        let a = 9.0 * t + f64::from(i) * std::f64::consts::TAU / 3.0;
        let size = if a.sin() > 0.0 && k > 0.8 { 2 } else { 1 };
        let (x, y) = (head.x + 24.0 * a.cos(), head.y - 9.0 + 5.0 * a.sin());
        stage.brush.star(x, y, size, GOLD);
    }
}

/// Shaken by laughter between two moments.
/// Not in step with the other one, who laughs as `second`.
fn laugh(act: &mut Act, t: f64, from: f64, to: f64, second: bool) {
    let k = hold(t, from, to, 0.12);
    let w = if second {
        (t * 29.0 + 2.0).sin()
    } else {
        (t * 34.0).sin()
    };
    act.sq += 0.045 * k * w;
    act.lift += 1.2 * k * w.max(0.0);
    act.lean -= 0.05 * k;
}
