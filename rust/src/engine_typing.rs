//! Keeping clear of the place where the user types (`World::typing`).
//!
//! A soft constraint: everything here answers "no" while there is no zone, so a
//! world without one simulates exactly as before and draws no random numbers.
//! A pet that covers the zone takes one committed walk to a clear spot, and no
//! walk, route or scene of its own leads back in.
//!
//! The stage of a friend's scene (`crate::stage`) is such a zone too, for those
//! on the same support.

use super::{Pet, State, BODY_HALF_WIDTH};
use crate::activities::{self, ActivityId, Answer};
use crate::{exploration_descent, Rect, Vec2, World};

/// The body as contacts see it, arms included.
const HALF: f64 = 38.0;
const HEIGHT: f64 = 55.0;
/// Free room between the body and the zone after a step aside.
const CLEARANCE: f64 = 6.0;
/// Free room to another pet, enough for the spacing coordinator to leave both.
const NEIGHBOUR_GAP: f64 = 30.0;
/// Pause after a step aside before the next one.
const REST: f64 = 2.0;
/// Before looking again for room that was not there.
const RETRY: f64 = 1.5;
/// A pet the user has just put down stays where it was put.
pub(super) const PLACED_REST: f64 = 5.0;
/// Time for a climb down to get out of the way.
const DESCENT_REST: f64 = 8.0;
/// A short gesture this close to its end is finished first.
const FINISH: f64 = 2.0;
/// Until the next try when there was no room for a scene.
const NO_ROOM_REST: f64 = 8.0;
/// How often an idle friend turns to a scene.
const WATCHES: f64 = 0.8;
/// How far ahead a walk looks before it sets off.
const LOOKAHEAD: f64 = 40.0;

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

impl Pet {
    fn size(&self) -> f64 {
        self.display_scale.clamp(0.5, 3.0)
    }

    /// The box that the body fills with its feet at `at`.
    fn body_at(&self, at: Vec2) -> Rect {
        let s = self.size();
        Rect::new(
            at.x - HALF * s,
            at.y - HEIGHT * s,
            2.0 * HALF * s,
            HEIGHT * s,
        )
    }

    pub(crate) fn covers_typing(&self, world: &World) -> bool {
        world
            .typing
            .is_some_and(|zone| zone.is_valid() && overlap(self.body_at(self.pos), zone))
    }

    fn zones<'a>(&'a self, world: &'a World) -> impl Iterator<Item = Rect> + 'a {
        let stages = self.stages.iter().flatten();
        world
            .typing
            .iter()
            .chain(stages)
            .copied()
            .filter(|zone| zone.is_valid())
    }

    pub(crate) fn has_zones(&self, world: &World) -> bool {
        self.zones(world).next().is_some()
    }

    /// In a zone or on the way out of it: no time for anything else.
    pub(crate) fn keeping_clear(&self, world: &World) -> bool {
        let body = self.body_at(self.pos);
        self.aside.is_some() || self.zones(world).any(|zone| overlap(body, zone))
    }

    /// The box that the body needs on the way to `to`, rising `rise` px.
    fn path_box(&self, to: Vec2, rise: f64) -> Rect {
        let (a, b) = (self.body_at(self.pos), self.body_at(to));
        let x = a.x.min(b.x);
        let y = a.y.min(b.y) - rise;
        Rect::new(
            x,
            y,
            a.right().max(b.right()) - x,
            a.bottom().max(b.bottom()) - y,
        )
    }

    /// Whether going from here to `to`, rising `rise` px on the way, would pass
    /// through a zone.
    pub(crate) fn sweeps_typing(&self, world: &World, to: Vec2, rise: f64) -> bool {
        if !self.has_zones(world) {
            return false;
        }
        let path = self.path_box(to, rise);
        self.zones(world).any(|zone| overlap(path, zone))
    }

    /// Whether a few steps that way would lead into a zone that the pet is not
    /// in yet.
    pub(crate) fn typing_ahead(&self, world: &World, direction: f64, distance: f64) -> bool {
        if !self.has_zones(world) {
            return false;
        }
        let here = self.body_at(self.pos);
        let to = Vec2::new(self.pos.x + direction.signum() * distance, self.pos.y);
        let path = self.path_box(to, 0.0);
        self.zones(world)
            .any(|zone| !overlap(here, zone) && overlap(path, zone))
    }

    pub(super) fn facing_typing(&self, world: &World) -> bool {
        self.typing_ahead(world, self.facing, LOOKAHEAD * self.size())
    }

    /// Pets that do what they were told, or are not their own masters just now.
    fn stays_put(&self, world: &World) -> bool {
        self.dragging
            || self.chase
            || self.behavior_manual_lock > 0.0
            || self.forced_sleep
            || self.pending_ground.is_some()
            || self.ordered == Some(self.state)
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.manual_climb.is_some()
            || self.peek_goal.is_some()
            || !self.has_support(world)
    }

    pub(crate) fn wants_aside(&self, world: &World) -> bool {
        if self.aside.is_some()
            || self.aside_rest > 0.0
            || !self.covers_typing(world)
            || self.stays_put(world)
        {
            return false;
        }
        self.can_leave_it()
    }

    /// Whether what the pet does just now can be left for a walk.
    fn can_leave_it(&self) -> bool {
        match self.state {
            State::Wave | State::Dance | State::LookAround | State::Stretch | State::Happy => {
                let left = self.state_duration - self.state_time;
                !(left > 0.0 && left <= FINISH)
            }
            State::Idle
            | State::Walk
            | State::Run
            | State::Sit
            | State::Sleep
            | State::Laptop
            | State::Activity
            | State::Watch
            | State::Approach => true,
            // Its own short game with the pointer.
            State::Chase => self.auto_pursuit,
            _ => false,
        }
    }

    /// Where the feet may be on what the pet stands on.
    pub(crate) fn surface_span(&self, world: &World) -> (f64, f64) {
        let area = world.area_at(self.pos);
        let s = self.size();
        let (mut left, mut right) = (area.x + HALF * s, area.right() - HALF * s);
        let edge = BODY_HALF_WIDTH * s;
        if let Some(surface) = &self.ui_surface {
            left = left.max(surface.rect.x + edge);
            right = right.min(surface.rect.right() - edge);
        } else if let Some(window) = self
            .current_surface_index(world)
            .and_then(|i| world.windows.get(i))
        {
            left = left.max(window.rect.x + edge);
            right = right.min(window.rect.right() - edge);
        }
        (left, right)
    }

    /// Set off for the nearer clear spot. `taken` holds the other pets on the
    /// desktop as the place each one has or heads for.
    pub(crate) fn step_aside(&mut self, world: &World, taken: &[(Vec2, f64)]) {
        let Some(zone) = world.typing else { return };
        let s = self.size();
        let half = HALF * s;
        let (left, right) = self.surface_span(world);
        let mut goal: Option<f64> = None;
        // The nearer way out of the zone first: a longer walk on that side is
        // better than one across the whole line being typed.
        let nearer = if self.pos.x < zone.x + zone.w * 0.5 {
            -1.0
        } else {
            1.0
        };
        for side in [nearer, -nearer] {
            let mut x = if side < 0.0 {
                zone.x - half - CLEARANCE
            } else {
                zone.right() + half + CLEARANCE
            };
            // Each pet in the way moves the spot on, once at most.
            for _ in 0..=taken.len() {
                let Some(&(other, size)) = taken.iter().find(|&&(other, size)| {
                    (other.y - self.pos.y).abs() < HEIGHT * s
                        && (other.x - x).abs() < half + HALF * size + NEIGHBOUR_GAP * s - 1e-6
                }) else {
                    break;
                };
                x = other.x + side * (half + HALF * size + NEIGHBOUR_GAP * s);
            }
            let free = !taken.iter().any(|&(other, size)| {
                (other.y - self.pos.y).abs() < HEIGHT * s
                    && (other.x - x).abs() < half + HALF * size + NEIGHBOUR_GAP * s - 1e-6
            });
            let there = self.body_at(Vec2::new(x, self.pos.y));
            let free = free && !self.stages.iter().flatten().any(|s| overlap(there, *s));
            if free && x >= left && x <= right {
                goal = Some(x);
                break;
            }
        }
        if let Some(x) = goal {
            self.walk_aside(x);
        } else if self.climb_down_from_typing(world) {
            self.aside_rest = DESCENT_REST;
        } else {
            self.aside_rest = RETRY;
        }
    }

    /// Set off on one committed walk to `x` on the same support.
    pub(crate) fn walk_aside(&mut self, x: f64) {
        self.cancel_auto_pursuit();
        self.clear_exploration();
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.vel = Vec2::default();
        self.facing = if x < self.pos.x { -1.0 } else { 1.0 };
        self.set_state(State::Walk, 0.0);
        self.aside = Some(x);
    }

    /// The same at a run, for a longer way to something it looks forward to.
    pub(super) fn run_aside(&mut self, x: f64) {
        self.walk_aside(x);
        self.set_state(State::Run, 0.0);
    }

    /// Nothing to do but wait.
    pub(crate) fn no_way_aside(&mut self) {
        self.aside_rest = RETRY;
    }

    /// Stands or strolls about, and may be asked to make room for a friend.
    pub(crate) fn has_time_to_move(&self, world: &World) -> bool {
        matches!(self.state, State::Idle | State::Walk) && !self.stays_put(world)
    }

    /// On a stage that is in use the pet leaves other things for later, too.
    pub(crate) fn may_step_aside(&self, world: &World) -> bool {
        self.aside.is_none()
            && self.aside_rest <= 0.0
            && !self.stays_put(world)
            && self.can_leave_it()
    }

    pub(crate) fn plays_on_request(&self) -> bool {
        self.ordered == Some(State::Activity)
    }

    /// The scene the pet has chosen, then others it would like as well.
    pub(crate) fn scenes_like(&self, wish: ActivityId) -> Vec<ActivityId> {
        let group = self.recent_activities[0].map(|id| id.spec().group);
        let all = || activities::visible().map(|spec| spec.id);
        all()
            .skip_while(move |&id| id != wish)
            .chain(all().take_while(move |&id| id != wish))
            .filter(|&id| {
                id == wish
                    || Some(id.spec().group) != group && !self.recent_activities.contains(&Some(id))
            })
            .collect()
    }

    pub(crate) fn play_wish(&mut self, id: ActivityId) {
        self.begin_activity(id);
    }

    /// Too crowded for a scene: something small now, and soon another try.
    pub(crate) fn no_room_for_scene(&mut self) {
        self.auto_activity_cooldown = NO_ROOM_REST;
        self.small_gesture();
    }

    /// Whether the pet, standing about, would turn to a friend's scene now. A
    /// "no" holds for a while.
    pub(crate) fn cares_to_watch(&mut self, world: &World) -> bool {
        if self.invited > 0.0 && self.state == State::Idle && self.aside.is_none() {
            self.invited = 0.0;
            return true;
        }
        if self.state != State::Idle
            || self.watch_cooldown > 0.0
            || self.aside.is_some()
            || !self.auto_reactions
            || !self.auto_activities
            || self.quiet_mode
            || self.activity_intensity == 0
            || self.stays_put(world)
            || self.keeping_clear(world)
            || self.has_exploration_route()
        {
            return false;
        }
        let cares = self.random_chance(WATCHES);
        self.watch_cooldown = if cares { 1.0 } else { 8.0 };
        cares
    }

    pub(crate) fn begin_watch(&mut self, friend: u64, at: Vec2, answer: Option<Answer>) {
        self.facing = if at.x < self.pos.x { -1.0 } else { 1.0 };
        self.vel = Vec2::default();
        self.watch_cooldown = 14.0 + self.random() * 14.0;
        let Some(answer) = answer else {
            self.attention_target = Some(at);
            self.attention_time = 2.5;
            return;
        };
        self.set_state(State::Watch, answer.duration());
        self.watch = Some((friend, answer));
    }

    /// The same for something that is not about a friend. It looks where it
    /// looked, and remembers no friend for it.
    pub(crate) fn answer_by_itself(&mut self, answer: Answer) {
        self.vel = Vec2::default();
        self.set_state(State::Watch, answer.duration());
        self.watch = Some((self.id, answer));
    }

    /// The scene broke off, and with it the reason to watch.
    pub(crate) fn end_watch(&mut self) {
        self.set_state(State::Idle, 1.0);
    }

    /// A friend's scene has the right of way.
    pub(crate) fn end_scene_early(&mut self) {
        self.auto_activity_cooldown = self.auto_activity_cooldown.min(NO_ROOM_REST);
        self.set_state(State::Idle, 2.0);
    }

    /// No room along a window's top: the ordinary way down to the floor.
    fn climb_down_from_typing(&mut self, world: &World) -> bool {
        if self.ui_surface.is_some()
            || self.exploration_route.is_some()
            || !self.auto_activities
            || self.activity_intensity == 0
            || self.frequencies.exploration == 0
            || self.current_surface_index(world).is_none()
        {
            return false;
        }
        self.start_descent(world)
    }

    pub(super) fn plan_way_down(
        &self,
        world: &World,
    ) -> Option<(Option<f64>, crate::exploration::JumpPlan)> {
        exploration_descent::plan_descent(self, world, 0.5)
            .map(|plan| (None, plan))
            .or_else(|| {
                exploration_descent::descent_approach(self, world, 0.5)
                    .map(|(x, plan)| (Some(x), plan))
            })
    }

    /// Walks a step aside. True while it owns this tick.
    pub(super) fn advance_aside(&mut self, dt: f64, world: &World) -> bool {
        let Some(x) = self.aside else { return false };
        if !matches!(self.state, State::Walk | State::Run) || self.stays_put_on_the_way() {
            self.aside = None;
            self.aside_rest = REST;
            return false;
        }
        if self.ui_surface.is_none() {
            if let Some(i) = self.current_surface_index(world) {
                self.follow_surface(i, world);
            } else {
                let floor = self.floor_y(world);
                if self.pos.y < floor - 2.0 {
                    self.aside = None;
                    self.surface = None;
                    self.set_state(State::Fall, 0.0);
                    return true;
                }
                self.pos.y = floor;
            }
            if !matches!(self.state, State::Walk | State::Run) {
                self.aside = None;
                return true;
            }
        }
        // The zone has moved onto the spot: stop and choose again.
        let there = self.body_at(Vec2::new(x, self.pos.y));
        let stale = self.zones(world).any(|zone| overlap(there, zone));
        let step = self.speed() * dt;
        let arrived = (x - self.pos.x).abs() <= step;
        let next = if arrived {
            x
        } else {
            self.pos.x + (x - self.pos.x).signum() * step
        };
        if stale || self.enters_typing(next, world) || !self.platform_under(next, world) {
            self.end_aside(RETRY);
            return true;
        }
        self.pos.x = next;
        self.vel = Vec2::default();
        if arrived {
            self.end_aside(REST);
        }
        true
    }

    /// The user has begun to type where the walk leads. The stage of a friend
    /// may be crossed: otherwise there could be no way out of the user's.
    fn enters_typing(&self, x: f64, world: &World) -> bool {
        let next = self.body_at(Vec2::new(x, self.pos.y));
        world
            .typing
            .is_some_and(|zone| zone.is_valid() && overlap(next, zone))
            && !self.covers_typing(world)
    }

    fn stays_put_on_the_way(&self) -> bool {
        self.dragging
            || self.chase
            || self.behavior_manual_lock > 0.0 && !self.runs_for_order()
            || self.pending_ground.is_some()
            || self.social.is_some()
            || self.social_motion.is_some()
    }

    fn end_aside(&mut self, rest: f64) {
        self.aside = None;
        self.aside_rest = rest;
        // Stand a moment before the next idea of its own.
        self.set_state(State::Idle, 3.0);
    }
}
