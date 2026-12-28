//! Small, deterministic personal-space and context coordinator.
use crate::{
    engine::{Pet, State},
    World,
};
use serde::{Deserialize, Serialize};

const CAP: usize = 8;
const BODY_HALF: f64 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpacingPolicy {
    pub min_free_gap_px: f64,
    pub max_free_gap_px: f64,
}
impl Default for SpacingPolicy {
    fn default() -> Self {
        Self {
            min_free_gap_px: 24.0,
            max_free_gap_px: 96.0,
        }
    }
}
impl SpacingPolicy {
    fn sanitized(self) -> Self {
        let min = if self.min_free_gap_px.is_finite() {
            self.min_free_gap_px.clamp(8.0, 256.0)
        } else {
            24.0
        };
        let raw_max = if self.max_free_gap_px.is_finite() {
            self.max_free_gap_px.clamp(16.0, 512.0)
        } else {
            96.0
        };
        Self {
            min_free_gap_px: min,
            max_free_gap_px: raw_max.max(min + 8.0).min(512.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BehaviorSettings {
    pub enabled: bool,
    pub spacing: SpacingPolicy,
    pub decision_interval_s: f64,
    pub cooldown_s: f64,
}
impl Default for BehaviorSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            spacing: SpacingPolicy::default(),
            decision_interval_s: 0.15,
            cooldown_s: 7.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BehaviorReason {
    #[default]
    NoChange,
    Crowded,
    CrossingPath,
    JumpOverFriend,
    VoluntaryCompany,
    ExplorerNearby,
    FriendNearby,
    LowMood,
    BusyDesktop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BehaviorIntent {
    #[default]
    Hold,
    YieldLeft,
    YieldRight,
    FollowBriefly,
    Observe,
    Rest,
    CalmActivity,
    JumpOver,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BehaviorEvent {
    pub pet_id: u64,
    pub reason: BehaviorReason,
    pub intent: BehaviorIntent,
}

#[derive(Clone, Copy)]
struct Entry {
    id: u64,
    x: f64,
    half: f64,
    scale: f64,
    key: (Option<usize>, u64, i64),
    movable: bool,
    active: bool,
    /// Walks because it makes room, not on its own account.
    steered: bool,
    /// Runs for the fun of it.
    runs: bool,
    /// Px a second at which it goes where it faces.
    pace: f64,
    /// Plays tag, which passes others by itself.
    tag: bool,
    facing: f64,
}
impl Entry {
    /// Stands on the same thing at the same height.
    fn level_with(&self, other: &Self) -> bool {
        self.key.0 == other.key.0
            && self.key.1 == other.key.1
            && (self.key.2 - other.key.2).abs() <= 6
    }
}
#[derive(Clone, Copy, Default)]
struct Stored {
    id: u64,
    cooldown: f64,
    intent: BehaviorIntent,
    reason: BehaviorReason,
    active: bool,
    steering: bool,
    hop_cooldown: f64,
    context_cooldown: f64,
}

/// A pet that makes room needs up to 7 px to stop, which changes both
/// distances. Before it starts again they have to differ by twice as much.
const BRAKES: f64 = 14.0;

/// Whether somebody stands as near on the other side of `a` as `b` does, at the
/// distance `d`.
fn between(a: Entry, d: f64, b: Entry, all: &[Option<Entry>; CAP]) -> bool {
    all.iter().flatten().any(|c| {
        c.id != a.id
            && c.id != b.id
            && c.key.0 == a.key.0
            && c.key.1 == a.key.1
            && (c.key.2 - a.key.2).abs() <= 6
            && (c.x - a.x) * (b.x - a.x) < 0.0
            && (c.x - a.x).abs() < d + BRAKES * if a.steered { 1.0 } else { 2.0 }
    })
}

/// Whether a friend stands right in front of `a` on its way.
fn blocked(a: Entry, way: f64, all: &[Option<Entry>; CAP]) -> bool {
    all.iter().flatten().any(|c| {
        c.id != a.id
            && !c.tag
            && !c.runs
            && c.level_with(&a)
            && (0.0..a.half + c.half).contains(&((c.x - a.x) * way))
            && c.x != a.x
    })
}

/// How far ahead a runner looks: a leap takes it over a friend from here.
const RUN_UP: f64 = 55.0;
/// Any nearer, and it would hit the friend's side on the way up.
const TAKE_OFF: f64 = 20.0;
/// Time in the air over a friend, who may walk on meanwhile; at scale 1.
const LEAP: f64 = 0.71;
/// What it leaves free behind the one it has leapt over.
const LANDING: f64 = 24.0;

/// Whom a runner is about to run into.
fn in_the_way(a: Entry, all: &[Option<Entry>; CAP]) -> Option<Entry> {
    let ahead = |b: &Entry| (b.x - a.x) * a.facing;
    all.iter()
        .flatten()
        .copied()
        .filter(|b| b.id != a.id && !b.tag && b.level_with(&a) && ahead(b) > 0.0)
        // Two that run the same way keep their distance.
        .filter(|b| b.pace < 150.0 || b.facing != a.facing || ahead(b) < a.half + b.half)
        .filter(|b| ahead(b) - a.half - b.half < RUN_UP * a.scale)
        .min_by(|b, c| ahead(b).total_cmp(&ahead(c)))
}

/// Where the runner comes down behind `b`, if it can leap at all and nobody
/// stands there.
fn landing(a: Entry, b: Entry, all: &[Option<Entry>; CAP]) -> Option<f64> {
    if (b.x - a.x).abs() - a.half - b.half < TAKE_OFF * a.scale {
        return None;
    }
    let then = |e: &Entry| e.x + e.facing * e.pace * LEAP * a.scale.sqrt();
    let x = then(&b) + a.facing * (a.half + b.half + LANDING * a.scale);
    let free = all.iter().flatten().all(|c| {
        c.id == a.id || c.id == b.id || !c.level_with(&a) || (then(c) - x).abs() > a.half + c.half
    });
    free.then_some(x)
}

/// Send the pets that cover the typing zone to clear spots, by stable id.
fn make_way(slots: &mut [Option<&mut Pet>], world: &World) {
    for i in 0..slots.len() {
        if !slots[i].as_deref().is_some_and(|p| p.wants_aside(world)) {
            continue;
        }
        let mut taken = [(crate::Vec2::default(), 1.0); CAP];
        let mut len = 0;
        for (j, other) in slots.iter().enumerate() {
            let Some(other) = other.as_deref().filter(|_| j != i) else {
                continue;
            };
            // Those that still have to leave are no obstacle.
            if other.aside.is_none() && other.wants_aside(world) {
                continue;
            }
            let x = other.aside.unwrap_or(other.pos.x);
            taken[len] = (
                crate::Vec2::new(x, other.pos.y),
                other.display_scale.clamp(0.5, 3.0),
            );
            len += 1;
        }
        if let Some(pet) = slots[i].as_deref_mut() {
            pet.step_aside(world, &taken[..len]);
        }
    }
}

pub struct BehaviorCoordinator {
    settings: BehaviorSettings,
    accumulator: f64,
    entries: [Option<Entry>; CAP],
    stored: [Stored; CAP],
    events: [Option<BehaviorEvent>; CAP],
    pub decision_count: u64,
    pub steering_count: u64,
}
impl BehaviorCoordinator {
    pub fn new(settings: BehaviorSettings) -> Self {
        Self {
            settings,
            accumulator: 0.0,
            entries: [None; CAP],
            stored: [Stored::default(); CAP],
            events: [None; CAP],
            decision_count: 0,
            steering_count: 0,
        }
    }
    pub fn settings(&self) -> BehaviorSettings {
        self.settings
    }
    pub fn set_settings(&mut self, settings: BehaviorSettings) {
        self.settings = settings;
    }
    pub fn events(&self) -> impl Iterator<Item = &BehaviorEvent> {
        self.events.iter().flatten()
    }
    pub fn last_intent(&self, pet_id: u64) -> Option<(BehaviorReason, BehaviorIntent)> {
        self.stored
            .iter()
            .find(|s| s.active && s.id == pet_id)
            .map(|s| (s.reason, s.intent))
    }

    pub fn update<'a, I>(&mut self, dt: f64, pets: I, world: &World)
    where
        I: IntoIterator<Item = &'a mut Pet>,
    {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        self.accumulator = (self.accumulator + dt).min(0.5);
        let decision = self.accumulator >= self.settings.decision_interval_s.clamp(0.1, 0.2);
        let spacing = self.settings.spacing.sanitized();
        if decision {
            self.accumulator = 0.0;
            self.events.fill(None);
            self.decision_count = self.decision_count.saturating_add(1);
        }
        let mut slots: [Option<&mut Pet>; CAP] = std::array::from_fn(|_| None);
        let mut count = 0;
        for pet in pets {
            if count == CAP {
                break;
            }
            slots[count] = Some(pet);
            count += 1;
        }
        // Resolve lower-id jumpers before their yielding partners, even
        // after the desktop list has been reordered.
        slots[..count].sort_unstable_by_key(|slot| slot.as_deref().unwrap().id);
        if world.typing.is_some() {
            make_way(&mut slots[..count], world);
        }
        crate::stage::direct(&mut slots[..count], world);
        for state in &mut self.stored {
            if state.active && !slots.iter().take(count).flatten().any(|p| p.id == state.id) {
                *state = Stored::default();
            }
        }
        self.entries.fill(None);
        for (i, slot) in slots.iter().enumerate().take(count) {
            let p = slot.as_deref().unwrap();
            let Some(key) = p.behavior_support_key(world) else {
                continue;
            };
            let state_owned = p.social.is_some()
                || p.social_motion.is_some()
                || p.dragging
                || p.chase
                || p.auto_pursuit
                || p.activity.is_some()
                || p.keeping_clear(world)
                || p.forced_sleep
                || p.behavior_manual_lock > 0.0
                || p.pending_ground.is_some()
                || !matches!(p.state, State::Idle | State::Walk);
            let active = matches!(p.state, State::Walk | State::Approach);
            self.entries[i] = Some(Entry {
                id: p.id,
                x: p.pos.x,
                half: BODY_HALF * p.display_scale.clamp(0.5, 3.0),
                scale: p.display_scale.clamp(0.5, 3.0),
                key,
                movable: !state_owned,
                active,
                steered: p.behavior_velocity.is_some(),
                runs: p.runs_freely(),
                pace: match p.state {
                    State::Run => 150.0,
                    State::Walk | State::Approach => 55.0,
                    _ => 0.0,
                },
                tag: p
                    .social
                    .is_some_and(|s| s.kind == crate::social::SocialKind::Tag),
                facing: p.facing,
            });
        }
        // Age timers and keep slots associated with stable IDs despite input reordering.
        for state in &mut self.stored {
            if state.active {
                state.cooldown = (state.cooldown - dt).max(0.0);
                state.hop_cooldown = (state.hop_cooldown - dt).max(0.0);
                state.context_cooldown = (state.context_cooldown - dt).max(0.0);
            }
        }
        for i in 0..count {
            let Some(a) = self.entries[i] else {
                continue;
            };
            if slots[i].as_deref().unwrap().yield_time > 0.0 {
                continue;
            }
            if a.runs && self.settings.enabled {
                self.clear_the_run(a, &mut slots[..count], i, world);
                continue;
            }
            let mut vx = 0.0;
            let mut steer = false;
            let mut jumped = false;
            if a.movable {
                let mut nearest: Option<(f64, Entry)> = None;
                for b in self.entries.iter().flatten().copied() {
                    if a.id == b.id
                        || a.key.0 != b.key.0
                        || a.key.1 != b.key.1
                        || (a.key.2 - b.key.2).abs() > 6
                    {
                        continue;
                    }
                    let d = (b.x - a.x).abs();
                    if nearest.is_none_or(|n| d < n.0) {
                        nearest = Some((d, b));
                    }
                }
                if let Some((d, b)) = nearest {
                    let min_gap = spacing.min_free_gap_px * (a.scale + b.scale) * 0.5;
                    let center_gap = a.half + b.half + min_gap;
                    let max_gap = spacing.max_free_gap_px * (a.scale + b.scale) * 0.5;
                    let preferred = a.half + b.half + (min_gap + max_gap) * 0.5;
                    let was_steering = self
                        .stored
                        .iter()
                        .any(|s| s.active && s.id == a.id && s.steering);
                    let free_gap = d - a.half - b.half;
                    let dx = b.x - a.x;
                    let a_approach = a.active
                        && a.facing * dx > 0.0
                        && (!b.active || (a.facing - b.facing) * dx > 0.0);
                    let b_approach = b.active
                        && b.facing * (-dx) > 0.0
                        && (!a.active || (b.facing - a.facing) * (-dx) > 0.0);
                    let both = a_approach && b_approach;
                    let hop_window = free_gap
                        >= spacing.min_free_gap_px * (a.scale + b.scale) * 0.5
                        && free_gap
                            <= spacing.max_free_gap_px.min(70.0) * (a.scale + b.scale) * 0.5;
                    let hop_ready = !self
                        .stored
                        .iter()
                        .any(|s| s.active && s.id == a.id && s.hop_cooldown > 0.0);
                    let friend_can_be_crossed = b.active || b.movable;
                    let selected = a_approach && (!both || a.id < b.id);
                    if self.settings.enabled
                        && hop_window
                        && selected
                        && hop_ready
                        && friend_can_be_crossed
                    {
                        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
                        let target = b.x
                            + dir
                                * (a.half
                                    + b.half
                                    + spacing.min_free_gap_px * (a.scale + b.scale) * 0.5);
                        let free = self.entries.iter().flatten().all(|c| {
                            c.id == a.id
                                || c.id == b.id
                                || !c.level_with(&a)
                                || (c.x - target).abs() > a.half + c.half
                        });
                        let success = free
                            && slots[i]
                                .as_deref_mut()
                                .is_some_and(|p| p.behavior_jump_over(target, world));
                        if success {
                            jumped = true;
                            // Only ask for right of way after a safe launch.
                            // On a short ledge both keep the spacing fallback.
                            if both && b.movable && a.key.0.is_some() {
                                if let Some(peer) = slots.iter_mut().flatten().find(|p| {
                                    p.id == b.id
                                        && p.state == State::Walk
                                        && !p.has_exploration_route()
                                        && p.yield_time == 0.0
                                }) {
                                    let pause = 0.36 * a.scale.sqrt();
                                    peer.behavior_steer(None, dt);
                                    peer.yield_time = pause;
                                    if peer.state_duration > 0.0 {
                                        peer.state_duration += pause;
                                    }
                                    peer.attention_time = pause;
                                    peer.attention_target =
                                        Some(crate::Vec2::new(a.x, peer.pos.y - 140.0 * a.scale));
                                    self.record(
                                        b.id,
                                        BehaviorReason::CrossingPath,
                                        BehaviorIntent::Hold,
                                        pause,
                                    );
                                }
                            }
                            self.steering_count = self.steering_count.saturating_add(1);
                            let idx = self
                                .stored
                                .iter()
                                .position(|s| s.active && s.id == a.id)
                                .or_else(|| self.stored.iter().position(|s| !s.active))
                                .unwrap_or(0);
                            self.stored[idx].id = a.id;
                            self.stored[idx].active = true;
                            self.stored[idx].hop_cooldown = 3.0 + (a.id % 6) as f64;
                            self.record(
                                a.id,
                                BehaviorReason::JumpOverFriend,
                                BehaviorIntent::JumpOver,
                                3.0 + (a.id % 6) as f64,
                            );
                        } else {
                            steer = true;
                            vx = -a.facing * 25.0;
                            if decision {
                                self.record(
                                    a.id,
                                    BehaviorReason::CrossingPath,
                                    if vx < 0.0 {
                                        BehaviorIntent::YieldLeft
                                    } else {
                                        BehaviorIntent::YieldRight
                                    },
                                    2.0,
                                );
                            }
                        }
                    } else if hop_window && both && a.id > b.id {
                        steer = true;
                        vx = -a.facing * 25.0;
                        if decision {
                            self.record(
                                a.id,
                                BehaviorReason::CrossingPath,
                                if vx < 0.0 {
                                    BehaviorIntent::YieldLeft
                                } else {
                                    BehaviorIntent::YieldRight
                                },
                                2.0,
                            );
                        }
                    } else if between(a, d, b, &self.entries) {
                        // Just as near to the one behind it: away from one is
                        // towards the other, so it stays, or comes to a halt.
                        steer = a.steered && a.active;
                    } else if d < center_gap || (was_steering && d < preferred - 2.0) {
                        steer = true;
                        let side = if a.x < b.x {
                            -1.0
                        } else if a.x > b.x {
                            1.0
                        } else if a.id < b.id {
                            -1.0
                        } else {
                            1.0
                        };
                        // Release near the target. The easing velocity tends to
                        // zero here, so waiting for max_gap would hold forever.
                        // Remain above the 3 px/s walk-to-idle threshold until
                        // we enter the release band, even with a tiny gap.
                        vx = side * ((preferred - d) * 1.2).clamp(5.0, 55.0);
                        if decision {
                            self.record(
                                a.id,
                                BehaviorReason::Crowded,
                                if side < 0.0 {
                                    BehaviorIntent::YieldLeft
                                } else {
                                    BehaviorIntent::YieldRight
                                },
                                self.settings.cooldown_s,
                            );
                        }
                    }
                }
            }
            if let Some(p) = slots[i].as_deref_mut() {
                // Making room never leads into the typing zone or onto a stage.
                if steer && vx != 0.0 && p.typing_ahead(world, vx, 12.0) {
                    vx = 0.0;
                }
                // Between two friends, or a friend and the edge of the screen,
                // it stops. It would walk on the spot and push.
                let way = if steer { vx } else { a.facing };
                if a.movable
                    && !jumped
                    && way != 0.0
                    && (steer && p.wall_ahead(world, way)
                        || (steer || a.active) && blocked(a, way.signum(), &self.entries))
                {
                    steer = true;
                    vx = 0.0;
                }
                if a.movable && !jumped && steer {
                    p.behavior_steer(Some(vx), dt);
                } else if a.movable
                    && !jumped
                    && self
                        .stored
                        .iter()
                        .any(|s| s.active && s.id == a.id && s.steering)
                {
                    p.behavior_steer(Some(0.0), dt);
                } else if a.movable && !jumped {
                    p.behavior_steer(None, dt);
                }
            }
            if steer
                && !self
                    .stored
                    .iter()
                    .any(|s| s.active && s.id == a.id && s.steering)
            {
                self.steering_count = self.steering_count.saturating_add(1);
            }
            if let Some(s) = self.stored.iter_mut().find(|s| s.active && s.id == a.id) {
                s.steering = steer;
            }
            if decision {
                self.context_event(i, a, &mut slots, count, world);
            }
        }
    }

    /// A runner leaps over whoever is in its way, or stops in front.
    fn clear_the_run(&mut self, a: Entry, slots: &mut [Option<&mut Pet>], i: usize, world: &World) {
        let Some(feet) = slots[i].as_deref().map(|p| p.pos.y) else {
            return;
        };
        // Someone in the air stands nowhere yet, but is about to come down.
        let falls_in_front = slots.iter().flatten().any(|q| {
            let half = BODY_HALF * q.display_scale.clamp(0.5, 3.0);
            let gap = (q.pos.x - a.x) * a.facing - a.half - half;
            q.id != a.id
                && matches!(q.state, State::Jump | State::Fall | State::Thrown)
                && (0.0..160.0 * a.scale).contains(&(feet - q.pos.y))
                && (-a.half..RUN_UP * a.scale).contains(&gap)
        });
        let ahead = in_the_way(a, &self.entries);
        let Some(p) = slots[i].as_deref_mut() else {
            return;
        };
        if falls_in_front {
            p.pull_up();
            return;
        }
        let Some(b) = ahead else {
            return;
        };
        // Of two that run at each other only one leaps.
        let leaps = !(b.runs && b.id < a.id)
            && landing(a, b, &self.entries).is_some_and(|x| p.behavior_jump_over(x, world));
        if leaps {
            self.steering_count = self.steering_count.saturating_add(1);
            self.record(
                a.id,
                BehaviorReason::JumpOverFriend,
                BehaviorIntent::JumpOver,
                3.0,
            );
        } else {
            p.pull_up();
            self.record(
                a.id,
                BehaviorReason::CrossingPath,
                BehaviorIntent::Hold,
                1.0,
            );
        }
    }

    fn record(&mut self, id: u64, reason: BehaviorReason, intent: BehaviorIntent, cooldown: f64) {
        let idx = self
            .stored
            .iter()
            .position(|s| s.active && s.id == id)
            .or_else(|| self.stored.iter().position(|s| !s.active))
            .unwrap_or(0);
        let steering = self.stored[idx].steering && intent != BehaviorIntent::Hold;
        let hop_cooldown = self.stored[idx].hop_cooldown;
        let context_cooldown = self.stored[idx].context_cooldown;
        let remaining = if self.stored[idx].active
            && self.stored[idx].reason == reason
            && self.stored[idx].cooldown > 0.0
        {
            self.stored[idx].cooldown
        } else {
            cooldown
        };
        self.stored[idx] = Stored {
            id,
            cooldown: remaining,
            intent,
            reason,
            active: true,
            steering,
            hop_cooldown,
            context_cooldown,
        };
        let out = self.events.iter().position(Option::is_none).unwrap_or(0);
        self.events[out] = Some(BehaviorEvent {
            pet_id: id,
            reason,
            intent,
        });
    }
    fn context_event(
        &mut self,
        i: usize,
        a: Entry,
        pets: &mut [Option<&mut Pet>; CAP],
        count: usize,
        world: &World,
    ) {
        let Some(p) = pets[i].as_deref() else { return };
        if !a.movable || !p.auto_reactions || p.state != State::Idle || p.attention_time > 0.0 {
            return;
        }
        let state = self
            .stored
            .iter()
            .find(|s| s.active && s.id == a.id)
            .copied()
            .unwrap_or_default();
        if state.context_cooldown > 0.0 {
            return;
        }
        let explorer_window = world.windows.iter().find(|w| {
            w.is_file_manager
                && w.active
                && w.rect.is_valid()
                && (w.rect.x + w.rect.w * 0.5 - p.pos.x).abs() < 260.0
        });
        // Spread glances across decision ticks. A group shouldn't turn in
        // unison whenever one new friend walks onto the same surface.
        let glance_due = self.decision_count % 9 == (a.id % 9 * 5) % 9;
        let friend = pets
            .iter()
            .take(count)
            .flatten()
            .filter(|q| {
                glance_due
                    && q.id != a.id
                    && !q.dragging
                    && (q.pos.x - p.pos.x).abs() < 300.0
                    && q.behavior_support_key(world) == Some(a.key)
            })
            .min_by(|q, r| {
                (q.pos.x - p.pos.x)
                    .abs()
                    .total_cmp(&(r.pos.x - p.pos.x).abs())
                    .then(q.id.cmp(&r.id))
            })
            .map(|q| q.eye_position());
        let visible = world
            .windows
            .iter()
            .filter(|w| w.rect.is_valid() && !w.is_desktop_icon)
            .count();
        let busy = visible >= 6 && world.area_at(p.pos).w < 500.0 && world.idle_seconds < 20.0;
        let (reason, intent) = if p.satisfaction < 32.0 {
            (BehaviorReason::LowMood, BehaviorIntent::Rest)
        } else if explorer_window.is_some() {
            (BehaviorReason::ExplorerNearby, BehaviorIntent::Observe)
        } else if friend.is_some() {
            (BehaviorReason::FriendNearby, BehaviorIntent::CalmActivity)
        } else if busy && p.satisfaction < 50.0 {
            (BehaviorReason::BusyDesktop, BehaviorIntent::Rest)
        } else {
            return;
        };
        let target = explorer_window
            .map(|w| crate::Vec2::new(w.rect.x + w.rect.w * 0.5, w.rect.y + 30.0))
            .or(friend);
        if let Some(pet) = pets[i].as_deref_mut() {
            pet.behavior_context(intent, target);
        }
        self.record(
            a.id,
            reason,
            intent,
            self.settings.cooldown_s.clamp(10.0, 24.0) + (a.id % 5) as f64 * 0.7,
        );
        if let Some(stored) = self.stored.iter_mut().find(|s| s.active && s.id == a.id) {
            stored.context_cooldown =
                self.settings.cooldown_s.clamp(10.0, 24.0) + (a.id % 5) as f64 * 0.7;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine::Skin, Vec2};

    fn row(scale: f64, pets: &[(u64, f64, State)]) -> Vec<Pet> {
        pets.iter()
            .map(|&(id, x, state)| {
                let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, 1040.0));
                (p.state, p.display_scale, p.facing) = (state, scale, 1.0);
                p
            })
            .collect()
    }

    /// Its first decision about these pets.
    fn decided(pets: &mut [Pet]) -> BehaviorCoordinator {
        let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
        c.accumulator = 0.15;
        c.update(0.01, pets, &World::default());
        c
    }

    #[test]
    fn nobody_leaps_over_a_friend_onto_another() {
        for (third, expected) in [
            (600.0, BehaviorIntent::JumpOver),
            (424.0, BehaviorIntent::YieldLeft),
        ] {
            let mut pets = row(
                1.0,
                &[
                    (1, 200.0, State::Walk),
                    (2, 320.0, State::Idle),
                    (3, third, State::Idle),
                ],
            );
            assert_eq!(decided(&mut pets).last_intent(1).unwrap().1, expected);
        }
    }

    #[test]
    fn what_is_told_of_a_pet_is_what_it_does() {
        // Wide enough apart for the setting, though not by much.
        let mut pets = row(0.75, &[(1, 200.0, State::Walk), (2, 279.0, State::Walk)]);
        let c = decided(&mut pets);
        assert_eq!(c.steering_count, 0);
        assert!([1, 2].iter().all(|&id| c.last_intent(id).is_none()));
    }
}
