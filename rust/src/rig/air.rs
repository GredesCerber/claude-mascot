//! Off the ground against one's will: carried by the pointer, thrown,
//! tumbling, and the dizzy spell afterwards.
use super::acts::{attend, bump, ease};
use super::draw::{px, Body, Brush};
use super::keys::{
    sample,
    Ease::{Both, Out},
};
use super::{facing, soft, Pose, Shown, Spring, BODY_H, BODY_W, LEG};
use crate::engine::Pet;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

/// Seconds until the body hangs from the grabbed point and nowhere else.
const TAKE_UP: f64 = 0.12;
/// Middle of the body over the floor in the neutral pose.
const MIDDLE: f64 = LEG + BODY_H / 2.0;

/// The grabbed point of the body: forward of its middle and above it. A leg
/// or a hand gives way, so there it is the nearest point of the trunk.
fn grabbed(p: &Pet) -> Vec2 {
    let grip = p
        .pointer_drag_appearance()
        .map_or(Vec2::new(0.0, -50.0), |(grip, _, _)| grip);
    Vec2::new(
        (grip.x * facing(p)).clamp(-BODY_W / 2.0, BODY_W / 2.0),
        (-grip.y - MIDDLE).clamp(-BODY_H / 2.0, BODY_H / 2.0),
    )
}

/// Hanging still: the heavy side is down, arms and legs dangle.
pub(super) fn carried(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let clock = p.time + p.id as f64 * 0.7;
    let at = grabbed(p);
    // The middle wants to be under the hand; how far depends on the arm it has.
    let rest = -soft(0.6 * at.x.atan2(at.y.max(0.0) + 26.0), 0.26);
    pose.lean = rest;
    pose.skew = rest;
    pose.sq = 1.06;
    // Now and then it paddles, as if there were a floor.
    let kick = 0.3 + 0.7 * (clock * 0.8).sin().powi(2);
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let turn = clock * 7.0 + [0.0, 2.6, 1.2, 3.9][i];
        *foot = Vec2::new(2.2 * kick * turn.sin(), 1.8 * kick * turn.cos());
    }
    let idle = (clock * 3.1).sin();
    pose.hands = [
        Vec2::new(-1.5, -7.0 + 1.5 * idle),
        Vec2::new(-1.5, -7.0 - 1.5 * idle),
    ];
    pose.open = 1.12;
    attend(p, &mut pose);
    pose
}

/// What the hand's movement adds: the body is a pendulum under the grabbed
/// point, the legs are a longer one.
pub(super) fn swing(sway: Spring, trail: Spring, dip: Spring) -> Pose {
    let mut d = Pose::ZERO;
    let turn = -soft(sway.offset / 42.0, 0.34);
    d.lean = turn;
    d.skew = turn;
    let drop = soft(dip.offset, 10.0);
    d.sq = -0.016 * drop;
    let late = soft(sway.offset - trail.offset, 40.0) * 0.4;
    for (i, foot) in d.feet.iter_mut().enumerate() {
        let part = [1.0, 0.75, 1.0, 0.75][i];
        *foot = Vec2::new(-turn * 14.0 - late * part, 0.35 * drop * part);
    }
    // The hands stay behind as well: up when the body is jerked down.
    d.hands = [
        Vec2::new(-late * 0.3, 0.8 * drop - 12.0 * turn),
        Vec2::new(late * 0.3, 0.8 * drop + 12.0 * turn),
    ];
    d
}

/// The pin of a carried pet: put the grabbed point under the pointer, then
/// hang the legs on the body wherever that took it.
pub(super) fn hang(p: &Pet, pose: &mut Pose) {
    // Between the grab and the next step the old picture stays.
    let fresh = p
        .rig
        .last
        .filter(|last| !last.drawn.held)
        .map(|last| last.time);
    let w = match p.rig.taken.or(fresh) {
        Some(started) => ease((p.time - started) / TAKE_UP),
        None => 1.0,
    };
    let at = grabbed(p);
    let own = Vec2::new(at.x * pose.sq.powf(-0.55), at.y * pose.sq);
    let x = at.x - own.x - pose.skew * own.y;
    let middle = MIDDLE + at.y - own.y + pose.lean * own.x;
    let y = middle - BODY_H * pose.sq / 2.0 - LEG;
    pose.x += (x - pose.x) * w;
    pose.y += (y - pose.y) * w;
    let below = LEG + BODY_H * pose.sq / 2.0;
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let out = super::TOES[i] + 2.5;
        foot.x += w * (pose.x - pose.skew * below);
        foot.y = (foot.y + w * (pose.y - pose.lean * out)).max(-20.0);
    }
}

fn velocity(p: &Pet) -> Vec2 {
    let axis = |v: f64| if v.is_finite() { v } else { 0.0 };
    Vec2::new(axis(p.vel.x) * facing(p), axis(p.vel.y))
}

/// Thrown: drawn out along the flight, limbs left behind.
pub(super) fn thrown(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let v = velocity(p);
    let speed = v.x.hypot(v.y);
    let k = ease((speed - 60.0) / 900.0);
    let (dx, dy) = (v.x / speed.max(1.0), v.y / speed.max(1.0));
    let flutter = [
        (p.time * 27.0).sin(),
        (p.time * 27.0 + 2.2).sin(),
        (p.time * 23.0 + 1.0).sin(),
        (p.time * 23.0 + 3.6).sin(),
    ];
    let curled = if turning(p) { 1.0 } else { 0.0 };
    let free = 1.0 - curled;
    // A stretch along the way is one part height and one part shear.
    pose.sq = 1.0 + free * k * (0.22 * dy * dy - 0.14 * dx * dx);
    let shear = free * 0.30 * k * dx * dy;
    pose.lean = shear + free * 0.05 * k * dx;
    pose.skew = -shear;
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let out = [-1.0, -0.4, 0.4, 1.0][i];
        *foot = Vec2::new(
            free * (-13.0 * k * dx + 3.0 * k * out) + curled * 5.0 * out + 1.5 * k * flutter[i],
            free * (6.0 * k * dy.max(0.0) - 4.0 * k * (-dy).max(0.0) + 5.0 * k * dx.abs())
                + curled * [1.0, 4.0, 3.0, 0.0][i]
                + 1.2 * k * flutter[3 - i],
        );
    }
    let up = if dy > 0.0 { 20.0 * dy } else { 9.0 * dy };
    for (side, hand) in pose.hands.iter_mut().enumerate() {
        let back = [1.0, -1.0][side];
        *hand = Vec2::new(
            free * 4.5 * k * dx * back + 2.0,
            free * (up * k + 6.0 * k * dx.abs() * back)
                + curled * [11.0, -5.0][side]
                + 2.5 * k * flutter[side],
        );
    }
    pose.look = Vec2::new(4.0 * k * dx, 3.5 * k * dy);
    pose.open = 1.0 + 0.3 * k;
    pose.eyes_both(|eye| eye.squeeze = curled);
    attend(p, &mut pose);
    if curled == 0.0 {
        bump(p, &mut pose);
    }
    pose
}

/// Whether the engine turns the body over.
pub(super) fn turning(p: &Pet) -> bool {
    p.is_tumbling() || p.tilt.abs() > 0.05
}

/// How the finished picture is turned and set down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Turn {
    /// Clockwise.
    pub angle: f64,
    /// Height left by an impact.
    pub press: f64,
    /// The point to turn around, from the feet, if it is not the usual one.
    pub middle: Option<Vec2>,
    /// 1 leaves the picture where the turn puts it. 0 lifts it so far that
    /// nothing gets under the feet.
    pub free: f64,
    /// The ground under the picture: how far below the feet anchor, and how
    /// firmly (0 to 1) the lowest point of the outline stays on it.
    pub ground: Option<(f64, f64)>,
}

impl Turn {
    pub const NONE: Self = Self {
        angle: 0.0,
        press: 1.0,
        middle: None,
        free: 0.0,
        ground: None,
    };
}

/// Steps of 7.5 degrees keep the cells crisp; they follow the engine's angle
/// at the moment of drawing.
const STEP: f64 = PI / 24.0;

/// Who turns the picture over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// The engine, or nobody.
    Engine,
    /// The way over a rim.
    Finish,
    Game,
}

/// How a finished picture was turned.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turned {
    by: By,
    turn: Turn,
    /// What an earlier turn added to that.
    rest: f64,
}

impl Turned {
    pub fn of(p: &Pet) -> Self {
        let (turn, by) = own(p);
        let rest = match p.rig.roll {
            Some(roll) if by != By::Finish => roll.angle * roll.left(p.time),
            _ => 0.0,
        };
        Self { by, turn, rest }
    }
}

/// Rows of the canvas under the feet anchor.
const ROOM: f64 = 22.0;

/// What is left of a turn that was interrupted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Roll {
    /// Clockwise in the world, the short way to what follows.
    angle: f64,
    at: f64,
    /// Where it turned around, if that does not go along with the body.
    middle: Option<Vec2>,
    /// The ground it lay on.
    ground: Option<(f64, f64)>,
    free: f64,
}

impl Roll {
    /// From the picture of the last step to what the pet does now. A turn that
    /// goes on in other hands is none.
    pub fn after(last: &Shown, p: &Pet) -> Option<Self> {
        let (now, by) = own(p);
        let was = last.turn;
        if by == was.by && !last.outdated(p) {
            return p.rig.roll;
        }
        let short = |angle: f64| (angle + PI).rem_euclid(TAU) - PI;
        // The engine keeps its angle from state to state, unless it drops it.
        let shows = p.tilt != 0.0 && short(now.angle - p.tilt).abs() <= STEP;
        let most = crate::engine::MAX_SPIN * (p.time - last.time).max(1.0 / 240.0) + STEP;
        let goes_on = shows && short(was.turn.angle - now.angle).abs() <= most;
        let kept = by == By::Engine && was.by == By::Engine && goes_on;
        // Off the ground in a hop, or down on it while the engine is up again.
        let off = |turn: &Turn| turn.ground.map_or(0.0, |(low, firm)| low * firm);
        let falls = off(&was.turn).abs() > 1.0 && (off(&was.turn) - off(&now)).abs() > 1.0;
        if kept || !falls && short(was.turn.angle - now.angle).abs() <= STEP / 2.0 {
            return p.rig.roll;
        }
        let angle = short(was.turn.angle + was.rest - now.angle);
        let usual = Vec2::new(0.0, -crate::render::BODY_PIVOT_Y);
        (falls || angle.abs() > STEP / 2.0).then_some(Self {
            angle,
            at: last.time,
            middle: (was.by != By::Finish).then(|| was.turn.middle.unwrap_or(usual)),
            ground: was.turn.ground,
            free: was.turn.free,
        })
    }

    /// How much of it is left, 1 to 0: about as fast as it was turning.
    fn left(self, now: f64) -> f64 {
        let length = 0.07 + 0.13 * self.angle.abs() / PI;
        1.0 - ease((now - self.at) / length)
    }

    pub fn over(self, now: f64) -> bool {
        self.left(now) <= 0.0
    }
}

pub(crate) fn turn(p: &Pet) -> Turn {
    match own(p) {
        (turn, By::Finish) => turn,
        (turn, _) => righted(p, turn),
    }
}

/// The turn that belongs to what the pet does.
fn own(p: &Pet) -> (Turn, By) {
    if super::finish::current(p).is_some() {
        let turned = super::finish::turn(p).map_or(Turn::NONE, |(angle, middle)| {
            let side = facing(p);
            Turn {
                angle: angle * side,
                middle: Some(Vec2::new(middle.x * side, middle.y)),
                free: 1.0,
                ..Turn::NONE
            }
        });
        if turned != Turn::NONE {
            return (turned, By::Finish);
        }
        return (tumble(p), By::Finish);
    }
    let by = if super::scenes::social::turns(p) {
        By::Game
    } else {
        By::Engine
    };
    (tumble(p), by)
}

/// Adds what is left of an interrupted turn. The body comes upright around
/// its own middle and passes over to the pivot of what follows.
pub(crate) fn righted(p: &Pet, mut turn: Turn) -> Turn {
    // Interrupted since the last step, by a contact for example.
    let fresh = p.rig.last.filter(|last| last.time == p.time);
    let roll = fresh.map_or(p.rig.roll, |last| Roll::after(&last, p));
    let Some(roll) = roll else {
        return turn;
    };
    let left = roll.left(p.time);
    if left <= 0.0 {
        return turn;
    }
    // Up in the air nothing has to be kept over the feet meanwhile.
    let bare = turn == Turn::NONE && super::airborne(p.state);
    let from = roll.middle.unwrap_or_else(|| {
        let middle = super::finish::middle(&super::pose(p));
        Vec2::new(middle.x * facing(p), middle.y)
    });
    let usual = Vec2::new(0.0, -crate::render::BODY_PIVOT_Y);
    let to = turn.middle.unwrap_or(usual);
    turn.middle = Some(Vec2::new(
        to.x + (from.x - to.x) * left,
        to.y + (from.y - to.y) * left,
    ));
    let free = if bare { 1.0 } else { turn.free };
    turn.free = free + (roll.free - free) * left;
    turn.angle = ((turn.angle + roll.angle * left) / STEP).round() * STEP;
    turn.ground = match (roll.ground, turn.ground) {
        // The ground lets go of it; in the air there is the room of the canvas.
        (Some((low, firm)), None) => {
            let to = if super::airborne(p.state) { ROOM } else { 0.0 };
            Some((to + (low - to) * left, firm * left))
        }
        (Some(from), Some(to)) => {
            Some((to.0 + (from.0 - to.0) * left, to.1 + (from.1 - to.1) * left))
        }
        (None, ground) => ground,
    };
    if turn.angle == 0.0 && turn.press == 1.0 && turn.ground.is_none() {
        return Turn::NONE;
    }
    turn
}

/// The engine's own turn.
fn tumble(p: &Pet) -> Turn {
    use crate::engine::State;
    if let Some(turn) = super::scenes::social::turn(p) {
        return turn;
    }
    if p.dragging || !p.tilt.is_finite() {
        return Turn::NONE;
    }
    match p.state {
        State::Thrown | State::Fall | State::Jump | State::Dizzy => {}
        _ => return Turn::NONE,
    }
    let angle = (p.tilt / STEP).round() * STEP;
    if p.state == State::Dizzy {
        // Flattened towards the ground, whichever side is down.
        return Turn {
            angle,
            press: 1.0 - 0.26 * blow(p) * (1.0 - upright(p)),
            ground: (angle != 0.0).then_some((0.0, 1.0)),
            ..Turn::NONE
        };
    }
    let press = if turning(p) {
        1.0 - 0.5 * p.squash.clamp(0.0, 0.6)
    } else {
        touch(p).map_or(1.0, |(t, _)| 0.8 + 0.2 * ease((t - 0.03) / 0.08))
    };
    Turn {
        angle,
        press,
        ground: contact(p),
        ..Turn::NONE
    }
}

/// Seconds since the ground threw the falling body back up, and its height.
fn touch(p: &Pet) -> Option<(f64, f64)> {
    let (at, ground) = p.rig.bounce.filter(|_| super::airborne(p.state))?;
    let t = p.time - at;
    (0.0..0.2).contains(&t).then_some((t, ground))
}

/// The engine turns a fall into a bounce within one step, so no picture would
/// show the touch. The outline stays on the ground for two of them, flattened,
/// and then goes after the real position.
fn contact(p: &Pet) -> Option<(f64, f64)> {
    let (t, ground) = touch(p)?;
    let below = ((ground - p.pos.y) / super::scale(p)).max(0.0);
    let firm = 1.0 - ease((t - 0.035) / 0.06);
    Some((below, firm * (ROOM / below.max(ROOM))))
}

/// How much of the dizziness is left.
fn daze(p: &Pet) -> f64 {
    let total = if p.state_duration > 0.0 {
        p.state_duration
    } else {
        1.8
    };
    1.0 - ease((p.state_time - total * 0.35) / (total * 0.55))
}

/// The last landing of a tumble: over three pictures down, then slowly up.
fn blow(p: &Pet) -> f64 {
    let hit = sample(
        p.state_time,
        &[
            (0.0, 0.0, Both),
            (0.055, 1.0, Out),
            (0.12, 0.85, Both),
            (0.30, 0.0, Both),
        ],
    );
    hit * (p.rig.impact / 0.6).clamp(0.0, 1.0)
}

/// How far the engine has set the body back on its feet. On its side a lower
/// hip would be a jump to the side.
fn upright(p: &Pet) -> f64 {
    1.0 - ease((p.tilt.abs() - 0.15) / 0.95)
}

/// Legs apart, the weight goes round in circles, then a shake of the head.
pub(super) fn dizzy(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let t = p.state_time;
    let k = daze(p);
    let up = upright(p);
    let hit = blow(p) * up;
    let round = t * 6.2;
    pose.x = k * 6.5 * round.sin();
    pose.lean = k * 0.12 * (round - 0.5).sin();
    pose.skew = k * 0.12 * (round + 0.4).sin();
    pose.y = up * k * (-4.0 + 1.2 * (2.0 * round).cos()) - 7.0 * hit;
    pose.sq = 1.0 - 0.20 * hit + 0.03 * k * (2.0 * round + 0.8).cos();
    pose.feet = [-9.0, -4.0, 4.0, 9.0].map(|x| Vec2::new(x * k, 0.0));
    pose.hands = [0.0, PI]
        .map(|side| Vec2::new(2.0 * k, k * (4.0 + 7.0 * (round + side).sin()) - 5.0 * hit));
    // The eyes roll on their own.
    for (side, eye) in pose.eyes.iter_mut().enumerate() {
        let a = t * 9.0 + side as f64 * 2.4;
        eye.roll = Vec2::new(3.5 * k * a.cos(), 3.0 * k * a.sin());
        eye.squeeze = f64::from(p.rig.impact > 0.45 && t < 0.17);
    }
    // Shaken off at the end.
    let left = (p.state_duration - t).max(0.0);
    if p.state_duration > 0.0 && left < 0.42 {
        let u = 1.0 - left / 0.42;
        let shake = (PI * u).sin() * (u * 3.0 * TAU).sin();
        pose.look.x += 4.0 * shake;
        pose.skew += 0.07 * shake;
        pose.open *= 1.0 - 0.9 * (PI * u).sin();
    }
    attend(p, &mut pose);
    pose
}

/// Three stars on a flat orbit around the head; the far half is behind it.
pub(super) fn stars(b: &mut Brush<'_>, body: &Body, p: &Pet, near: bool) {
    // They circle over the head, not beside or under a body that still rolls.
    let k = ease(p.state_time / 0.15) * ease(daze(p) / 0.35) * upright(p);
    if k < 0.1 {
        return;
    }
    for n in 0..3 {
        let a = p.state_time * 5.2 + f64::from(n) * TAU / 3.0;
        if (a.sin() > 0.0) != near {
            continue;
        }
        let x = body.center + px(34.0 * a.cos()) + body.slide(body.top);
        let y = body.top - 9 + px(6.0 * a.sin());
        let size = px((3.6 + 0.9 * a.sin()) * k);
        let color = if near { 0xFFF2D46B } else { 0xFFC9A94A };
        b.rect(x - size, y - 1, 2 * size, 2, color);
        b.rect(x - 1, y - size, 2, 2 * size, color);
        if size > 2 {
            b.rect(x - 2, y - 2, 4, 4, color);
        }
    }
}
