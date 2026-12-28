//! Runtime ownership of optional exploration: approach, prepare, travel, arrive.
use super::{covered, Pet, Rect, State, Vec2, World, BODY_HALF_WIDTH, GRAVITY, WALK_SPEED};
use crate::exploration::{self, JumpPlan};
use crate::exploration_climb::{self, ClimbPlan};
use crate::exploration_descent;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug)]
enum Phase {
    ApproachClimb(ClimbPlan),
    ApproachDescent {
        x: f64,
        plan: JumpPlan,
    },
    CheckEdge(JumpPlan),
    Crouch(JumpPlan),
    Flight(JumpPlan),
    UiCrouch(UiJumpPlan),
    UiFlight(UiJumpPlan),
    Climbing(ClimbPlan),
    Rollover(ClimbPlan),
    /// Brief crouch below a floating window before hopping to its side edge.
    HopCrouch(ClimbPlan),
    /// Physical standing hop; the hands grab the edge once within reach.
    HopFlight(ClimbPlan),
}
#[derive(Clone, Copy, Debug)]
struct UiJumpPlan {
    owner: usize,
    id: u64,
    owner_rect: Rect,
    target_rect: Rect,
    start: Vec2,
    velocity: Vec2,
    duration: f64,
}

/// One explicit resting place, in memory for this pet only. A change of
/// geometry invalidates it even if the window later moves back.
#[derive(Clone, Copy, Debug)]
pub(super) struct FavoritePerch {
    id: usize,
    rect: Rect,
    x: f64,
    chosen_at: f64,
}

impl FavoritePerch {
    pub(super) fn present(self, world: &World) -> bool {
        world
            .windows
            .iter()
            .any(|w| w.id == self.id && w.rect == self.rect && !w.is_desktop_icon && !w.fullscreen)
    }
}

/// Climbing speed used by `Pet::update_climb`, for route time budgets.
const CLIMB_SPEED: f64 = 65.0;
/// Default ownership limit for short routes.
const ROUTE_BUDGET: f64 = 45.0;
const FAVORITE_REST: f64 = 4.0;
#[derive(Clone, Debug)]
pub(super) struct ExploreRoute {
    phase: Phase,
    rest_on_arrival: bool,
    age: f64,
    /// Seconds this route may own the pet before it is abandoned.
    budget: f64,
    prepared: f64,
    source: Option<usize>,
    destination: Option<Rect>,
    scene: u64,
    scale: f64,
}

impl Pet {
    pub(super) fn clear_exploration(&mut self) {
        if self.exploration_route.take().is_none() {
            return;
        }
        self.target = None;
        if matches!(
            self.state,
            State::Approach | State::Crouch | State::LookAround
        ) {
            self.set_state(State::Idle, 0.0);
        } else if self.state == State::Climb && self.climb_finish().is_none() {
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.vel = Vec2::default();
            self.set_state(State::Fall, 0.0);
        }
    }

    fn abort_exploration(&mut self, world: &World) {
        self.exploration_route = None;
        self.target = None;
        self.explore_cooldown = self.explore_cooldown.max(3.0);
        if self.climb_finish().is_some() {
            // Half over the rim it goes on by itself.
            return;
        }
        if matches!(
            self.state,
            State::Approach | State::Crouch | State::Climb | State::Ledge | State::LookAround
        ) {
            if self.has_support(world) {
                self.vel = Vec2::default();
                self.set_state(State::Idle, 1.5);
            } else {
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                self.vel.y = self.vel.y.max(0.0);
                self.set_state(State::Fall, 0.0);
            }
        }
    }

    pub(super) fn try_start_exploration(&mut self, world: &World) -> bool {
        if self.keeping_clear(world) || !self.choose_exploration(world) {
            return false;
        }
        // A route through the typing zone is dropped before its first step.
        if let Some(goal) = self.route_goal(world) {
            if self.sweeps_typing(world, goal, 100.0 * self.display_scale.clamp(0.5, 3.0)) {
                self.clear_exploration();
                self.target = None;
            }
        }
        true
    }

    fn route_goal(&self, world: &World) -> Option<Vec2> {
        match self.exploration_route.as_ref()?.phase {
            Phase::ApproachClimb(plan) => world
                .windows
                .iter()
                .find(|w| w.id == plan.window_id)
                .map(|w| Vec2::new(plan.approach_x, w.rect.y)),
            Phase::UiCrouch(plan) => Some(Vec2::new(
                plan.target_rect.x + plan.target_rect.w * 0.5,
                plan.target_rect.y,
            )),
            Phase::ApproachDescent { plan, .. } | Phase::CheckEdge(plan) | Phase::Crouch(plan) => {
                Some(plan.target)
            }
            _ => None,
        }
    }

    pub(super) fn start_descent(&mut self, world: &World) -> bool {
        let Some((approach, plan)) = self.plan_way_down(world) else {
            return false;
        };
        match approach {
            None => self.begin_exploration_jump(plan, world),
            Some(x) => self.begin_descent_approach(x, plan, world),
        }
        true
    }

    fn begin_descent_approach(&mut self, x: f64, plan: JumpPlan, world: &World) {
        let mut route = self.jump_route(plan, world);
        route.phase = Phase::ApproachDescent { x, plan };
        self.exploration_route = Some(route);
        self.target = plan.window_id.map(|id| id as u64);
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.set_state(State::Approach, 0.0);
        self.explore_cooldown = 12.0;
    }

    fn choose_exploration(&mut self, world: &World) -> bool {
        if !self.display_scale.is_finite()
            || self.exploration_route.is_some()
            || self.explore_cooldown > 0.0
            || self.behavior_manual_lock > 0.0
            // A settled spacing hold (zero steering velocity) must not starve
            // exploration; only active steering movement owns the pet.
            || (self.behavior_velocity_ttl > 0.0
                && self.behavior_velocity.is_some_and(|v| v.abs() > 3.0))
            || !self.auto_activities
            || self.activity_intensity == 0
            || self.frequencies.exploration == 0
            || self.dragging
            || self.chase
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.peek_goal.is_some()
            || self.state != State::Idle
            || world.fullscreen_active()
            || !self.has_support(world)
        {
            return false;
        }
        let choice = self.random();
        if choice < 0.08 && self.try_start_ui_jump(world) {
            return true;
        }
        // Don't strand an unlucky pet on the floor for minutes. Increase
        // interest only after several eligible decisions, keeping the same
        // random choice of route, landing point and window.
        let on_floor = !world.windows.is_empty()
            && self.ui_surface.is_none()
            && self.current_surface_index(world).is_none();
        let mut chance = 0.17;
        if on_floor {
            chance += f64::from(self.floor_explore_misses.saturating_sub(3)) * 0.14;
            self.floor_explore_misses = (self.floor_explore_misses + 1).min(9);
        }
        if choice < chance {
            if self.random() < 0.6 {
                let roll = self.random();
                if let Some(plan) = exploration_climb::plan_climb(self, world, roll) {
                    if self.begin_climb_route(plan, world) {
                        return true;
                    }
                }
            }
            if self.try_start_window_jump(world) {
                return true;
            }
        }
        if choice < 0.25 && self.current_surface_index(world).is_some() {
            let roll = self.random();
            if let Some(plan) = exploration_descent::plan_descent(self, world, roll) {
                self.begin_exploration_jump(plan, world);
                return true;
            }
            if let Some((x, plan)) = exploration_descent::descent_approach(self, world, roll) {
                self.begin_descent_approach(x, plan, world);
                return true;
            }
        }
        false
    }

    fn try_start_ui_jump(&mut self, world: &World) -> bool {
        if self.ui_surface.is_some()
            || self.current_surface_index(world).is_some()
            || (self.pos.y - self.floor_y(world)).abs() > 3.0
        {
            return false;
        }
        let candidates: Vec<_> = world
            .ui_surfaces
            .iter()
            .filter_map(|surface| ui_plan(self, world, surface))
            .collect();
        if candidates.is_empty() {
            return false;
        }
        let plan = candidates
            [((self.random() * candidates.len() as f64) as usize).min(candidates.len() - 1)];
        self.exploration_route = Some(ExploreRoute {
            phase: Phase::UiCrouch(plan),
            rest_on_arrival: false,
            age: 0.0,
            budget: ROUTE_BUDGET,
            prepared: 0.0,
            source: None,
            destination: None,
            scene: ui_scene_hash(world),
            scale: self.display_scale,
        });
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.vel = Vec2::default();
        self.facing = if plan.velocity.x < 0.0 { -1.0 } else { 1.0 };
        self.set_state(State::Crouch, 0.22);
        self.explore_cooldown = 18.0 + self.random() * 12.0;
        true
    }

    pub(super) fn remember_perch(&mut self, world: &World) {
        self.favorite_perch = self.current_surface_index(world).and_then(|i| {
            let w = &world.windows[i];
            let inset = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.);
            (!w.is_desktop_icon
                && !w.fullscreen
                && !self.is_airborne()
                && !self.dragging
                && self.ui_surface.is_none()
                && self.has_support(world)
                && self.pos.x >= w.rect.x + inset
                && self.pos.x <= w.rect.right() - inset
                && !covered(world, Vec2::new(self.pos.x, w.rect.y + 1.), i))
            .then_some(FavoritePerch {
                id: w.id,
                rect: w.rect,
                x: self.pos.x,
                chosen_at: self.time,
            })
        });
    }

    fn favorite_jump(&self, world: &World) -> Option<JumpPlan> {
        let perch = self.favorite_perch?;
        if self.time - perch.chosen_at < 12.
            || self.ui_surface.is_some()
            || self.current_surface_index(world).is_some()
            || !perch.present(world)
        {
            return None;
        }
        // Use the same visibility, reach and entire arc checks as any other
        // jump. A blocked spot simply leaves normal exploration in charge.
        exploration::jump_to(
            self,
            world,
            Some(perch.id),
            Vec2::new(perch.x, perch.rect.y),
        )
    }

    pub(super) fn try_start_window_jump(&mut self, world: &World) -> bool {
        if !self.has_support(world) {
            return false;
        }
        // Bias only a fraction of already scheduled hops. Never add a new
        // timer, route or reason to move when exploration is suppressed.
        if self.favorite_perch.is_some() && self.random_chance(0.25) {
            if let Some(plan) = self.favorite_jump(world) {
                self.begin_exploration_jump(plan, world);
                if let Some(route) = &mut self.exploration_route {
                    route.rest_on_arrival = true;
                }
                return true;
            }
        }
        let window_roll = self.random();
        let point_roll = self.random();
        let Some(plan) = exploration::plan_jump(self, world, window_roll, point_roll) else {
            return false;
        };
        self.begin_exploration_jump(plan, world);
        true
    }

    fn jump_route(&self, plan: JumpPlan, world: &World) -> ExploreRoute {
        ExploreRoute {
            phase: Phase::Crouch(plan),
            rest_on_arrival: false,
            age: 0.0,
            budget: ROUTE_BUDGET,
            prepared: 0.0,
            source: self
                .current_surface_index(world)
                .map(|i| world.windows[i].id),
            destination: plan
                .window_id
                .and_then(|id| world.windows.iter().find(|w| w.id == id).map(|w| w.rect)),
            scene: scene_hash(world),
            scale: self.display_scale,
        }
    }

    fn begin_exploration_jump(&mut self, plan: JumpPlan, world: &World) {
        let mut route = self.jump_route(plan, world);
        if plan.window_id.is_none() {
            route.phase = self.check_edge(plan);
        } else {
            self.set_state(State::Crouch, 0.22);
        }
        self.exploration_route = Some(route);
        self.target = plan.window_id.map(|id| id as u64);
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.vel = Vec2::default();
        self.facing = if plan.velocity.x < 0.0 { -1.0 } else { 1.0 };
        self.explore_cooldown = 12.0 + self.random() * 6.0;
    }

    // Only a planned descent gets a glance. A jump command, an accidental
    // fall or the loss of a ledge must never wait for this animation.
    fn check_edge(&mut self, plan: JumpPlan) -> Phase {
        self.set_state(State::LookAround, 1.0 / 3.0);
        self.gaze = Vec2::new(plan.velocity.x.signum() * 0.65, 1.);
        Phase::CheckEdge(plan)
    }

    fn begin_climb_route(&mut self, plan: ClimbPlan, world: &World) -> bool {
        let Some(index) = world.windows.iter().position(|w| w.id == plan.window_id) else {
            return false;
        };
        let rect = world.windows[index].rect;
        let area = world.area_at(self.pos);
        let scale = self.display_scale.clamp(0.5, 3.0);
        if rect.y < area.y + self.head_clearance()
            || (0..=32).any(|step| {
                let y = rect.y + 1.0 + (self.pos.y - rect.y - 36.0 * scale) * step as f64 / 32.0;
                covered(world, Vec2::new(plan.grip_x(rect, scale), y), index)
            })
        {
            return false;
        }
        // Tall high-DPI windows take a while to walk to and climb; give the
        // route enough time instead of abandoning it halfway up the side.
        let budget = ROUTE_BUDGET.max(
            12.0 + (plan.approach_x - self.pos.x).abs() / WALK_SPEED
                + (self.pos.y - rect.y).max(0.0) / CLIMB_SPEED,
        );
        self.exploration_route = Some(ExploreRoute {
            phase: Phase::ApproachClimb(plan),
            rest_on_arrival: false,
            age: 0.0,
            budget,
            prepared: 0.0,
            source: None,
            destination: None,
            scene: scene_hash(world),
            scale: self.display_scale,
        });
        self.target = Some(plan.window_id as u64);
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.vel = Vec2::default();
        self.set_state(State::Approach, 0.0);
        self.explore_cooldown = 18.0;
        true
    }

    /// True when the route owns this tick; flight and climbing use normal physics.
    pub(super) fn advance_exploration(&mut self, dt: f64, world: &World) -> bool {
        let Some(mut route) = self.exploration_route.take() else {
            return false;
        };
        route.age += dt;
        if !self.display_scale.is_finite()
            || (self.display_scale - route.scale).abs() > 1e-6
            || route.age > route.budget
            || !self.auto_activities
            || self.activity_intensity == 0
            || self.frequencies.exploration == 0
            || self.dragging
            || self.chase
            || self.social.is_some()
            || self.social_motion.is_some()
            || world.fullscreen_active()
        {
            self.abort_exploration(world);
            return false;
        }
        match route.phase {
            Phase::ApproachClimb(plan) => {
                if self.state != State::Approach {
                    self.abort_exploration(world);
                    return false;
                }
                let Some(plan) = exploration_climb::refresh_climb(self, world, plan) else {
                    self.abort_exploration(world);
                    return false;
                };
                self.walk_route_toward(plan.approach_x, dt);
                if (self.pos.x - plan.approach_x).abs() < 0.01
                    && exploration_climb::can_attach(self, world, plan)
                {
                    let Some(i) = world.windows.iter().position(|w| w.id == plan.window_id) else {
                        self.abort_exploration(world);
                        return false;
                    };
                    if plan.hop > 0.0 {
                        // A floating window: crouch, then hop up to its edge.
                        self.vel = Vec2::default();
                        self.facing = plan.side;
                        self.set_state(State::Crouch, 0.22);
                        route.phase = Phase::HopCrouch(plan);
                        route.prepared = 0.0;
                        self.exploration_route = Some(route);
                        return true;
                    }
                    // Attach at the current feet height: no vertical or horizontal teleport.
                    if self.pos.y
                        > world.windows[i].rect.bottom()
                            + 40.0 * self.display_scale.clamp(0.5, 3.0)
                            + 1e-6
                    {
                        self.abort_exploration(world);
                        return false;
                    }
                    self.surface = Some(i);
                    self.surface_id = Some(plan.window_id);
                    self.surface_prev = Some(world.windows[i].rect);
                    self.facing = plan.side;
                    self.climb_front = plan.face_fraction.is_some();
                    self.climb_face_fraction = plan.face_fraction.unwrap_or(0.5);
                    self.set_state(State::Climb, 0.0);
                    route.phase = Phase::Climbing(plan);
                } else {
                    route.phase = Phase::ApproachClimb(plan);
                }
                self.exploration_route = Some(route);
                true
            }
            Phase::ApproachDescent { x, plan } => {
                if self.state != State::Approach
                    || !self.source_supported(&route, world)
                    || scene_hash(world) != route.scene
                {
                    self.abort_exploration(world);
                    return false;
                }
                self.walk_route_toward(x, dt);
                if (self.pos.x - x).abs() < 0.1 {
                    self.vel = Vec2::default();
                    self.facing = plan.velocity.x.signum();
                    route.phase = self.check_edge(plan);
                    route.prepared = 0.0;
                }
                self.exploration_route = Some(route);
                true
            }
            Phase::CheckEdge(plan) | Phase::Crouch(plan) => {
                let checking = matches!(route.phase, Phase::CheckEdge(_));
                let expected = if checking {
                    State::LookAround
                } else {
                    State::Crouch
                };
                if self.state != expected
                    || !self.source_supported(&route, world)
                    || !destination_exists(plan, route.destination, world)
                    || scene_hash(world) != route.scene
                {
                    self.abort_exploration(world);
                    return false;
                }
                if let Some(i) = self.current_surface_index(world) {
                    self.follow_surface(i, world);
                }
                route.prepared += dt;
                if checking {
                    self.gaze = Vec2::new(self.facing * 0.65, 1.);
                    if route.prepared + 1e-9 >= self.state_duration {
                        self.set_state(State::Crouch, 0.22);
                        route.phase = Phase::Crouch(plan);
                        route.prepared = 0.;
                    }
                } else if route.prepared + 1e-9 >= 0.22 {
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.vel = plan.velocity;
                    self.set_state(State::Jump, 0.0);
                    route.phase = Phase::Flight(plan);
                }
                self.exploration_route = Some(route);
                true
            }
            Phase::UiCrouch(plan) => {
                let target = world.ui_surfaces.iter().find(|s| {
                    s.owner == plan.owner && s.id == plan.id && s.rect == plan.target_rect
                });
                if self.state != State::Crouch
                    || (self.pos.x - plan.start.x).abs() > 0.01
                    || (self.pos.y - plan.start.y).abs() > 0.01
                    || !self.has_support(world)
                    || target.is_none()
                    || plan.target_rect.contains(world.cursor)
                    || (ui_scene_hash(world) != route.scene
                        && target.and_then(|s| ui_plan(self, world, s)).is_none())
                {
                    self.abort_exploration(world);
                    return false;
                }
                route.scene = ui_scene_hash(world);
                route.prepared += dt;
                if route.prepared + 1e-9 >= 0.22 {
                    self.vel = plan.velocity;
                    self.set_state(State::Jump, 0.0);
                    route.phase = Phase::UiFlight(plan);
                }
                self.exploration_route = Some(route);
                true
            }
            Phase::UiFlight(plan) => {
                let target_alive = world.ui_surfaces.iter().any(|s| {
                    s.owner == plan.owner && s.id == plan.id && s.rect == plan.target_rect
                });
                if !matches!(self.state, State::Jump | State::Fall)
                    || !target_alive
                    || (ui_scene_hash(world) != route.scene
                        && !ui_arc_clear(plan, world, self.display_scale))
                {
                    self.exploration_route = None;
                    return false;
                }
                route.scene = ui_scene_hash(world);
                self.exploration_route = Some(route);
                false
            }
            Phase::HopCrouch(plan) => {
                // Re-validate the edge every tick; any change cancels on the floor.
                let Some(plan) = exploration_climb::refresh_climb(self, world, plan)
                    .filter(|fresh| fresh.hop > 0.0)
                    .filter(|fresh| (self.pos.x - fresh.approach_x).abs() <= 3.0)
                else {
                    self.abort_exploration(world);
                    return false;
                };
                if self.state != State::Crouch {
                    self.abort_exploration(world);
                    return false;
                }
                route.prepared += dt;
                if route.prepared + 1e-9 >= 0.22 {
                    let launch = (2.0 * GRAVITY * plan.hop).sqrt();
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.vel = Vec2::new(0.0, -launch);
                    self.set_state(State::Jump, 0.0);
                    route.phase = Phase::HopFlight(plan);
                } else {
                    route.phase = Phase::HopCrouch(plan);
                }
                self.exploration_route = Some(route);
                true
            }
            Phase::HopFlight(plan) => {
                let scale = self.display_scale.clamp(0.5, 3.0);
                let found = world
                    .windows
                    .iter()
                    .position(|w| w.id == plan.window_id)
                    .map(|i| (i, world.windows[i].rect));
                let Some((i, rect)) = found.filter(|(i, rect)| {
                    rect.is_valid()
                        && !world.windows[*i].fullscreen
                        && (self.pos.x
                            - if plan.side < 0.0 {
                                rect.x - BODY_HALF_WIDTH * scale
                            } else {
                                rect.right() + BODY_HALF_WIDTH * scale
                            })
                        .abs()
                            <= 3.0
                }) else {
                    // The window moved or closed: keep the real flight.
                    self.exploration_route = None;
                    self.target = None;
                    self.explore_cooldown = self.explore_cooldown.max(3.0);
                    return false;
                };
                if !matches!(self.state, State::Jump | State::Fall) {
                    // Landed without a grip; the hop simply ends on the floor.
                    self.exploration_route = None;
                    self.target = None;
                    self.explore_cooldown = self.explore_cooldown.max(3.0);
                    return false;
                }
                let grip_y = rect.bottom() + exploration_climb::GRIP_REACH * scale - 1.0;
                let edge = Vec2::new(
                    if plan.side < 0.0 {
                        rect.x - 3.0 * scale
                    } else {
                        rect.right() + 3.0 * scale
                    },
                    rect.bottom() - 1.0,
                );
                if self.pos.y <= grip_y && self.pos.y > rect.y + 1.0 && !covered(world, edge, i) {
                    // Hands reach the edge: attach at the current height, no snap.
                    self.surface = Some(i);
                    self.surface_id = Some(plan.window_id);
                    self.surface_prev = Some(rect);
                    self.vel = Vec2::default();
                    self.facing = plan.side;
                    self.climb_front = plan.face_fraction.is_some();
                    self.climb_face_fraction = plan.face_fraction.unwrap_or(0.5);
                    self.set_state(State::Climb, 0.0);
                    route.phase = Phase::Climbing(plan);
                    self.exploration_route = Some(route);
                    return true;
                }
                if self.vel.y > 0.0 {
                    // Past the apex without reaching: fall back under gravity.
                    self.exploration_route = None;
                    self.target = None;
                    self.explore_cooldown = self.explore_cooldown.max(3.0);
                    return false;
                }
                self.exploration_route = Some(route);
                false
            }
            Phase::Flight(plan) => {
                if route.rest_on_arrival && self.valid_favorite_arrival(plan, &route, world) {
                    // Ordinary landing physics still owns this tick. Preserve
                    // the optional rest until the existing landing has settled.
                    self.target = None;
                    self.exploration_route = Some(route);
                    return false;
                }
                if !matches!(self.state, State::Jump | State::Fall)
                    || !destination_exists(plan, route.destination, world)
                {
                    // Real landing/collision or target changes end ownership. Retain momentum.
                    self.exploration_route = None;
                    self.target = None;
                    return false;
                }
                self.exploration_route = Some(route);
                false
            }
            Phase::Climbing(plan) | Phase::Rollover(plan) => {
                let Some(i) = world.windows.iter().position(|w| w.id == plan.window_id) else {
                    self.abort_exploration(world);
                    return false;
                };
                let rect = world.windows[i].rect;
                let scale = self.display_scale.clamp(0.5, 3.0);
                let edge_point = Vec2::new(
                    plan.grip_x(rect, scale),
                    (self.pos.y - 35.0 * scale).max(rect.y + 1.0),
                );
                let area = world.area_at(self.pos);
                if !rect.is_valid()
                    || world.windows[i].fullscreen
                    || rect.y < area.y + self.head_clearance()
                    || covered(world, edge_point, i)
                    || self.pos.x - BODY_HALF_WIDTH * scale < area.x
                    || self.pos.x + BODY_HALF_WIDTH * scale > area.right()
                    || !matches!(self.state, State::Climb | State::Ledge | State::Approach)
                {
                    self.abort_exploration(world);
                    return false;
                }
                if self.state == State::Climb {
                    self.exploration_route = Some(route);
                    return false;
                }
                if (self.pos.y - rect.y).abs() > 3.0 {
                    self.abort_exploration(world);
                    return false;
                }
                if self.corner_rollover {
                    // The same way over the rim as for any other climb. The
                    // route has nothing left to do once the pet stands on top.
                    if self.rolled_over() {
                        self.target = None;
                        self.arrive_from_route();
                    } else {
                        route.phase = Phase::Rollover(plan);
                        self.exploration_route = Some(route);
                    }
                    return false;
                }
                let x = if let Some(fraction) = plan.face_fraction {
                    rect.x + rect.w * fraction
                } else if plan.side < 0.0 {
                    rect.x + BODY_HALF_WIDTH * scale + 1.0
                } else {
                    rect.right() - BODY_HALF_WIDTH * scale - 1.0
                };
                self.set_state(State::Approach, 0.0);
                self.walk_route_toward(x, dt);
                if (self.pos.x - x).abs() < 0.1 {
                    self.vel = Vec2::default();
                    self.target = None;
                    self.set_state(State::Ledge, 0.45);
                    self.exploration_route = None;
                } else {
                    route.phase = Phase::Rollover(plan);
                    self.exploration_route = Some(route);
                }
                true
            }
        }
    }
    fn valid_favorite_arrival(&self, plan: JumpPlan, route: &ExploreRoute, world: &World) -> bool {
        self.state == State::Land
            && self.pending_ground.is_none()
            && self.ui_surface.is_none()
            && self
                .favorite_perch
                .is_some_and(|perch| Some(perch.id) == plan.window_id)
            && destination_exists(plan, route.destination, world)
            && self.current_surface_index(world).is_some_and(|i| {
                let window = &world.windows[i];
                let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.);
                Some(window.id) == plan.window_id
                    && self.has_support(world)
                    && self.pos.x >= window.rect.x + half
                    && self.pos.x <= window.rect.right() - half
                    && !covered(world, Vec2::new(self.pos.x, window.rect.y + 1.), i)
            })
    }

    pub(super) fn finish_favorite_landing(&mut self) -> bool {
        if !self
            .exploration_route
            .as_ref()
            .is_some_and(|r| r.rest_on_arrival)
        {
            return false;
        }
        // advance_exploration validates the arrival against the current
        // geometry before update_motion can finish the existing Land pose.
        self.clear_exploration();
        self.vel = Vec2::default();
        self.set_state(State::Sit, FAVORITE_REST);
        true
    }

    fn source_supported(&self, route: &ExploreRoute, world: &World) -> bool {
        self.has_support(world)
            && self
                .current_surface_index(world)
                .map(|i| world.windows[i].id)
                == route.source
    }
    fn walk_route_toward(&mut self, x: f64, dt: f64) {
        let dx = x - self.pos.x;
        if dx.abs() > 0.01 {
            self.facing = dx.signum();
        }
        self.pos.x += dx.clamp(-WALK_SPEED * dt, WALK_SPEED * dt);
        self.vel = Vec2::default();
    }
}
// Conservative initial route: the whole ballistic corridor stays inside the
// active owner, with enough space for the pet's full body at every sample.
fn ui_plan(pet: &Pet, world: &World, target: &crate::UiSurface) -> Option<UiJumpPlan> {
    let owner = world
        .windows
        .iter()
        .find(|w| w.id == target.owner && w.active && !w.fullscreen && !w.is_desktop_icon)?;
    let scale = pet.display_scale.clamp(0.5, 3.0);
    let half = BODY_HALF_WIDTH * scale;
    let head = pet.head_clearance();
    let floor = pet.floor_y(world);
    if !target.rect.is_valid()
        || target.rect.contains(world.cursor)
        || target.rect.w < 2.0 * half
        || owner.rect.bottom() < floor - 1.0
        || (pet.pos.y - floor).abs() > 3.0
        || target.rect.y >= floor - 25.0
        || pet.pos.x - half < owner.rect.x
        || pet.pos.x + half > owner.rect.right()
    {
        return None;
    }
    let target_x = (target.rect.x + target.rect.w * 0.5)
        .clamp(target.rect.x + half, target.rect.right() - half);
    let rise = pet.pos.y - target.rect.y + head;
    let vy = -(2.0 * GRAVITY * rise).sqrt();
    if !vy.is_finite() || -vy > 2050.0 {
        return None;
    }
    let disc = vy * vy + 2.0 * GRAVITY * (target.rect.y - pet.pos.y);
    if disc < 0.0 {
        return None;
    }
    let duration = (-vy + disc.sqrt()) / GRAVITY;
    let vx = (target_x - pet.pos.x) / duration;
    if !vx.is_finite() || vx.abs() > 360.0 * scale.sqrt() {
        return None;
    }
    let plan = UiJumpPlan {
        owner: target.owner,
        id: target.id,
        owner_rect: owner.rect,
        target_rect: target.rect,
        start: pet.pos,
        velocity: Vec2::new(vx, vy),
        duration,
    };
    ui_arc_clear(plan, world, pet.display_scale).then_some(plan)
}
fn ui_arc_clear(plan: UiJumpPlan, world: &World, scale: f64) -> bool {
    let Some(index) = world
        .windows
        .iter()
        .position(|w| w.id == plan.owner && w.active && !w.fullscreen && w.rect == plan.owner_rect)
    else {
        return false;
    };
    let half = BODY_HALF_WIDTH * scale.clamp(0.5, 3.0);
    let head = 55.0 * scale.clamp(0.5, 3.0) + 8.0;
    let mut previous_y = plan.start.y;
    for step in 0..=96 {
        let t = plan.duration * f64::from(step) / 96.0;
        let x = plan.start.x + plan.velocity.x * t;
        let y = plan.start.y + plan.velocity.y * t + 0.5 * GRAVITY * t * t;
        let body = Rect::new(x - half, y - head, half * 2.0, head);
        let owner = plan.owner_rect;
        if body.x < owner.x
            || body.right() > owner.right()
            || body.y < owner.y
            || body.bottom() > owner.bottom() + 0.01
            || !world.work_areas.iter().any(|a| {
                a.is_valid()
                    && body.x >= a.x
                    && body.right() <= a.right()
                    && body.y >= a.y
                    && body.bottom() <= a.bottom() + 0.01
            })
            || world.windows[index + 1..].iter().any(|w| {
                !w.is_desktop_icon
                    && w.rect.is_valid()
                    && body.x < w.rect.right()
                    && body.right() > w.rect.x
                    && body.y < w.rect.bottom()
                    && body.bottom() > w.rect.y
            })
        {
            return false;
        }
        // Do not plan through a different known landing surface on descent.
        if y > previous_y
            && world.ui_surfaces.iter().any(|s| {
                (s.owner != plan.owner || s.id != plan.id)
                    && previous_y <= s.rect.y
                    && y >= s.rect.y
                    && x + half > s.rect.x
                    && x - half < s.rect.right()
            })
        {
            return false;
        }
        previous_y = y;
    }
    true
}
fn destination_exists(plan: JumpPlan, expected: Option<Rect>, world: &World) -> bool {
    if let Some(id) = plan.window_id {
        world
            .windows
            .iter()
            .any(|w| w.id == id && Some(w.rect) == expected && !w.fullscreen)
    } else {
        world.work_areas.iter().any(|a| {
            a.is_valid()
                && (a.bottom() - plan.target.y).abs() < 0.01
                && plan.target.x >= a.x
                && plan.target.x <= a.right()
        })
    }
}
fn ui_scene_hash(world: &World) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    scene_hash(world).hash(&mut h);
    for w in &world.windows {
        w.active.hash(&mut h);
    }
    for s in &world.ui_surfaces {
        s.owner.hash(&mut h);
        s.id.hash(&mut h);
        for x in [s.rect.x, s.rect.y, s.rect.w, s.rect.h] {
            x.to_bits().hash(&mut h);
        }
    }
    h.finish()
}
fn scene_hash(world: &World) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for w in &world.windows {
        w.id.hash(&mut h);
        w.fullscreen.hash(&mut h);
        w.is_desktop_icon.hash(&mut h);
        for x in [w.rect.x, w.rect.y, w.rect.w, w.rect.h] {
            x.to_bits().hash(&mut h);
        }
    }
    for a in &world.work_areas {
        for x in [a.x, a.y, a.w, a.h] {
            x.to_bits().hash(&mut h);
        }
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Command, Skin, GRIP};
    use crate::WindowInfo;
    const DT: f64 = 1.0 / 240.0;
    fn window(id: usize, rect: Rect) -> WindowInfo {
        WindowInfo {
            id,
            rect,
            title: String::new(),
            active: false,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: false,
        }
    }
    fn world() -> World {
        World {
            work_areas: vec![Rect::new(0.0, 0.0, 1400.0, 1000.0)],
            windows: vec![window(77, Rect::new(500.0, 400.0, 400.0, 600.0))],
            ..World::default()
        }
    }
    fn pet(pos: Vec2) -> Pet {
        let mut p = Pet::new(19, Skin::Claude, pos);
        p.state = State::Idle;
        p.auto_reactions = false;
        p.auto_activity_cooldown = 1e6;
        p
    }
    fn ui_world() -> World {
        let mut w = world();
        w.windows[0].rect = Rect::new(300.0, 200.0, 800.0, 800.0);
        w.windows[0].active = true;
        w.ui_surfaces.push(crate::UiSurface {
            owner: 77,
            id: 7,
            rect: Rect::new(720.0, 700.0, 180.0, 40.0),
        });
        w
    }
    #[test]
    fn ui_jump_crouches_then_physically_lands() {
        let w = ui_world();
        let mut p = pet(Vec2::new(680.0, 1000.0));
        assert!(p.try_start_ui_jump(&w));
        let mut airborne = false;
        for _ in 0..2000 {
            p.update(DT, &w);
            airborne |= matches!(p.state, State::Jump | State::Fall);
            if p.ui_surface.as_ref().is_some_and(|s| s.id == 7) {
                break;
            }
        }
        assert!(airborne);
        assert_eq!(p.ui_surface.as_ref().map(|s| s.id), Some(7));
        assert!((p.pos.y - 700.0).abs() < 0.01);
    }
    #[test]
    fn ui_jump_avoids_input_under_cursor_even_if_pointer_arrives_in_flight() {
        let mut w = ui_world();
        let mut p = pet(Vec2::new(680.0, 1000.0));
        w.cursor = Vec2::new(800.0, 720.0);
        assert!(!p.try_start_ui_jump(&w));
        w.cursor = Vec2::new(0.0, 0.0);
        assert!(p.try_start_ui_jump(&w));
        for _ in 0..100 {
            p.update(DT, &w);
            if p.state == State::Jump {
                break;
            }
        }
        assert_eq!(p.state, State::Jump);
        w.cursor = Vec2::new(800.0, 720.0);
        p.activity_intensity = 0;
        for _ in 0..2000 {
            p.update(DT, &w);
            assert!(p.ui_surface.is_none());
        }
        assert!((p.pos.y - 1000.0).abs() < 0.01);
    }
    #[test]
    fn cursor_arrival_during_ui_crouch_cancels_jump() {
        let mut w = ui_world();
        let mut p = pet(Vec2::new(680.0, 1000.0));
        w.cursor = Vec2::new(0.0, 0.0);
        assert!(p.try_start_ui_jump(&w));
        p.advance_exploration(0.10, &w);
        assert_eq!(p.state, State::Crouch);
        w.cursor = Vec2::new(800.0, 720.0);
        p.advance_exploration(0.12, &w);
        assert_eq!(p.state, State::Idle);
        assert!(p.exploration_route.is_none());
    }
    #[test]
    fn ui_jump_cancels_when_destination_disappears() {
        let mut w = ui_world();
        let mut p = pet(Vec2::new(680.0, 1000.0));
        assert!(p.try_start_ui_jump(&w));
        w.ui_surfaces.clear();
        p.update(DT, &w);
        assert!(p.exploration_route.is_none());
        assert_eq!(p.state, State::Idle);
        assert_eq!(p.pos.y, 1000.0);
        w = ui_world();
        assert!(p.try_start_ui_jump(&w));
        for _ in 0..100 {
            p.update(DT, &w);
            if p.state == State::Jump {
                break;
            }
        }
        assert_eq!(p.state, State::Jump);
        w.ui_surfaces.clear();
        let before = p.pos;
        p.update(DT, &w);
        assert!(p.exploration_route.is_none());
        assert!(p.pos.y < before.y);
        assert!(p.ui_surface.is_none());
    }
    #[test]
    fn ui_jump_rejects_occluded_corridor() {
        let mut w = ui_world();
        w.windows
            .push(window(88, Rect::new(650.0, 600.0, 200.0, 400.0)));
        let mut p = pet(Vec2::new(680.0, 1000.0));
        assert!(!p.try_start_ui_jump(&w));
    }
    #[test]
    fn face_route_climbs_inside_window_and_arrives_without_side_snap() {
        let mut w = world();
        let mut p = pet(Vec2::new(300.0, 1000.0));
        let plan = exploration_climb::plan_climb(&p, &w, 0.99).unwrap();
        assert!(plan.face_fraction.is_some());
        assert!(p.begin_climb_route(plan, &w));
        let mut saw_climb = false;
        let mut reached = false;
        for _ in 0..6000 {
            let before = p.pos;
            p.update(DT, &w);
            assert!((p.pos.x - before.x).abs() < 2.0);
            if p.state == State::Climb {
                saw_climb = true;
                assert!(p.climb_front);
                assert!(p.pos.x > w.windows[0].rect.x + 24.0);
                assert!(p.pos.x < w.windows[0].rect.right() - 24.0);
            }
            if saw_climb && p.state == State::Ledge && p.exploration_route.is_none() {
                reached = true;
                break;
            }
        }
        assert!(saw_climb && reached);
        assert!((p.pos.y - w.windows[0].rect.y).abs() < 0.1);
        // An opaque front window invalidates the face route before reserving it.
        let p = pet(Vec2::new(300.0, 1000.0));
        w.windows
            .push(window(88, Rect::new(500.0, 350.0, 400.0, 650.0)));
        for roll in [0.0, 0.25, 0.5, 0.99] {
            if let Some(plan) = exploration_climb::plan_climb(&p, &w, roll) {
                assert_ne!(plan.window_id, 77);
            }
        }
    }
    fn with_favorite(w: &World, command: Command) -> Pet {
        let mut p = pet(Vec2::new(612., 400.));
        p.surface = Some(0);
        p.surface_id = Some(77);
        p.surface_prev = Some(w.windows[0].rect);
        p.command(command, w);
        p.command(Command::Wander, w);
        // Stage the end of an outing. Only geometry is available to the planner.
        p.surface = None;
        p.surface_id = None;
        p.surface_prev = None;
        p.pos = Vec2::new(430., 1000.);
        p.time += 30.;
        p.behavior_manual_lock = 0.;
        p.rng = 1;
        p
    }

    #[test]
    fn favorite_perch_reuses_a_chosen_rest_point_via_a_real_jump() {
        let mut w = world();
        for command in [Command::Sit, Command::Sleep] {
            let mut p = with_favorite(&w, command);
            w.windows[0].title = "different".into();
            let mut disabled = p.clone();
            disabled.frequencies.exploration = 0;
            assert!(!disabled.try_start_exploration(&w));
            assert!(p.try_start_window_jump(&w));
            assert_eq!(p.state, State::Crouch);
            assert_eq!(p.pos, Vec2::new(430., 1000.));
            for _ in 0..600 {
                p.update(DT, &w);
                if p.state == State::Land {
                    break;
                }
            }
            assert_eq!(p.state, State::Land);
            assert_eq!(p.surface_id, Some(77));
            assert!((p.pos.x - 612.).abs() < 6.);
        }
    }

    #[test]
    fn favorite_arrival_respects_interruption_and_requires_current_support() {
        let w = world();
        let mut p = with_favorite(&w, Command::Sit);
        assert!(p.try_start_window_jump(&w));
        for _ in 0..600 {
            p.update(DT, &w);
            if p.state == State::Land {
                break;
            }
        }
        assert_eq!(p.surface_id, Some(77));
        let mut normal = p.clone();
        for _ in 0..140 {
            normal.update(DT, &w);
        }
        assert_eq!(normal.state, State::Sit);
        assert_eq!(normal.state_duration, FAVORITE_REST);
        assert!(normal.exploration_route.is_none());
        for _ in 0..960 {
            normal.update(DT, &w);
            if normal.state == State::Idle {
                break;
            }
        }
        assert_eq!(
            normal.state,
            State::Idle,
            "rest with an active user is finite"
        );

        for (cmd, expected) in [(Command::Sit, State::Sit), (Command::Sleep, State::Sleep)] {
            let mut manual = p.clone();
            manual.command(cmd, &w);
            for _ in 0..140 {
                manual.update(DT, &w);
            }
            assert_eq!(manual.state, expected);
            assert_eq!(manual.state_duration, 0.);
            assert!(manual.exploration_route.is_none());
        }

        let mut dragged = p.clone();
        dragged.frequencies.wandering = 0;
        dragged.auto_activities = false;
        let place = Vec2::new(350., 995.);
        dragged.drag_to(place);
        dragged.update(DT, &w);
        assert_eq!(dragged.pos, place);
        assert!(dragged.exploration_route.is_none());
        dragged.release_from_pointer(Vec2::default());
        for _ in 0..220 {
            dragged.update(DT, &w);
        }
        assert_eq!(dragged.state, State::Idle);
        assert_eq!(dragged.surface, None);
        assert_eq!(dragged.pos.y, 1000.);

        for remove in [false, true] {
            let mut invalidated = p.clone();
            let mut changed = w.clone();
            if remove {
                changed.windows.clear();
            } else {
                changed.windows[0].rect.x += 1.;
            }
            invalidated.update(DT, &changed);
            assert!(invalidated.exploration_route.is_none());
            assert!(invalidated.favorite_perch.is_none());
            for _ in 0..140 {
                invalidated.update(DT, &changed);
                assert!(
                    invalidated.state != State::Sit || invalidated.state_duration != FAVORITE_REST
                );
            }
        }
    }

    // Measured over seeds 1 to 1600 at eb5f446, before the engine followed the
    // finish of a climb: home after 957 s on average, 82.4% within the 1600 s
    // that this test always allowed, the last after 6718 s; off again 19 s
    // after the nap, 95.3% within the 60 s allowed, the last after 143 s.
    const LONGEST_TRIP: f64 = 10_000.;
    const LONGEST_STAY: f64 = 300.;

    /// What is wrong with a pet whose round trip must not count.
    #[derive(Clone, Copy, PartialEq)]
    enum Flaw {
        None,
        NeverComesHome,
        NeverNaps,
        NeverLeavesAgain,
    }

    /// From its perch down to the floor and home again, a nap, and off once
    /// more. Seconds until it was home and until it had enough of its perch
    /// after the nap, or what it did not do.
    fn round_trip(seed: u64, flaw: Flaw) -> Result<(f64, f64), String> {
        let must = |done: bool, what: &str, p: &Pet| {
            let at = format!("{what}; pet {seed} is {:?} at {:?}", p.state, p.pos);
            done.then_some(()).ok_or(at)
        };
        // No direct route or state assignments: the window, inputs and
        // frame clock stand in for the desktop host.
        let mut w = World {
            work_areas: vec![Rect::new(0., 0., 1080., 1000.)],
            windows: vec![window(77, Rect::new(350., 400., 380., 600.))],
            cursor: Vec2::new(0., 0.),
            ..World::default()
        };
        let dt = 1. / 60.;
        let mut p = Pet::new(seed, Skin::Claude, Vec2::new(520., 390.));
        p.auto_reactions = false;
        for _ in 0..60 {
            p.update(dt, &w);
            if p.state == State::Land {
                break;
            }
        }
        must(p.surface_id == Some(77), "did not land on the window", &p)?;
        p.command(Command::Sit, &w);
        must(p.favorite_perch.is_some(), "has no perch", &p)?;
        p.command(Command::Wander, &w);
        let mut walked_on_floor = false;
        let mut went_home = false;
        while !went_home && p.time < LONGEST_TRIP {
            if flaw == Flaw::NeverComesHome {
                p.favorite_perch = None;
            }
            let before = p.pos;
            p.update(dt, &w);
            walked_on_floor |= matches!(p.state, State::Walk | State::Run)
                && (p.pos.y - 1000.).abs() < 0.01
                && (p.pos.x - before.x).abs() > 0.1;
            went_home = walked_on_floor
                && p.state == State::Sit
                && p.state_duration == FAVORITE_REST
                && p.surface_id == Some(77);
        }
        must(walked_on_floor, "never roamed", &p)?;
        must(went_home, "never came home", &p)?;
        let returned_at = p.time;
        let rest_point = p.pos;
        for _ in 0..20 {
            p.update(dt, &w);
            let rests = p.state == State::Sit && p.pos == rest_point;
            must(rests, "did not rest", &p)?;
        }
        w.idle_seconds = 61.;
        if flaw == Flaw::NeverNaps {
            w.idle_seconds = 0.;
        }
        for _ in 0..150 {
            p.update(dt, &w);
            let naps = p.state == State::Sleep && p.pos == rest_point;
            must(naps, "did not nap", &p)?;
        }
        w.idle_seconds = 0.;
        for _ in 0..45 {
            p.update(dt, &w);
            let wakes = p.state == State::Stretch && p.pos == rest_point;
            must(wakes, "did not wake with a stretch", &p)?;
        }
        if flaw == Flaw::NeverLeavesAgain {
            (p.frequencies.wandering, p.frequencies.exploration) = (0, 0);
        }
        let mut left_rest = false;
        let woke_at = p.time;
        while !left_rest && p.time < woke_at + LONGEST_STAY {
            p.update(dt, &w);
            // Any other stretch is a gesture it may make whenever it is idle.
            let again = p.state == State::Stretch && p.state_time < dt && p.wake_stretch;
            must(!again, "woke twice", &p)?;
            left_rest = matches!(p.state, State::Walk | State::Run | State::Approach)
                && (p.pos.x - rest_point.x).abs() > 1.;
        }
        must(left_rest, "never roamed again", &p)?;
        Ok((returned_at, p.time - woke_at))
    }

    #[test]
    fn life_cycle_roams_rests_naps_and_roams_again() {
        // When they come home is up to their dice, so one seed says little.
        // Each of them has to do it all, and as many in time as before: with
        // the measured shares 1 choice of 24 seeds in 700 would fail.
        let trips: Vec<_> = (1..=24).map(|n| round_trip(n, Flaw::None)).collect();
        let trips: Vec<(f64, f64)> = trips.into_iter().collect::<Result<_, _>>().unwrap();
        let home = trips.iter().filter(|trip| trip.0 <= 1600.).count();
        let off = trips.iter().filter(|trip| trip.1 <= 60.).count();
        assert!(home >= 14 && off >= 18, "{home} {off}: {trips:?}");
    }

    #[test]
    fn the_life_cycle_check_notices_what_a_pet_does_not_do() {
        for (flaw, what) in [
            (Flaw::NeverComesHome, "never came home"),
            (Flaw::NeverNaps, "did not nap"),
            (Flaw::NeverLeavesAgain, "never roamed again"),
        ] {
            for seed in 1..=2 {
                let error = round_trip(seed, flaw).unwrap_err();
                assert!(error.starts_with(what), "{error}");
            }
        }
    }

    #[test]
    fn favorite_perch_forgets_geometry_changes_and_never_bypasses_occlusion() {
        let w = world();
        let mut p = with_favorite(&w, Command::Sit);
        for change in 0..4 {
            let mut changed = w.clone();
            match change {
                0 => changed.windows.clear(),
                1 => changed.windows[0].rect.x += 1.,
                2 => changed.windows[0].rect.h -= 2.,
                _ => changed.windows[0].id += 1,
            }
            let mut q = p.clone();
            q.update(DT, &changed);
            q.update(DT, &w);
            assert!(q.favorite_perch.is_none());
        }
        let mut covered = w.clone();
        covered
            .windows
            .push(window(78, Rect::new(570., 350., 100., 100.)));
        assert!(p.favorite_jump(&covered).is_none());
        p.command(Command::Sit, &w);
        assert!(p.favorite_perch.is_none());
    }

    #[test]
    fn prepared_jump_holds_pose_then_reaches_actual_window() {
        let w = world();
        let mut p = pet(Vec2::new(430.0, 1000.0));
        assert!(p.try_start_window_jump(&w));
        let before = p.pos;
        for _ in 0..50 {
            p.update(DT, &w);
            assert_eq!(p.state, State::Crouch);
            assert_eq!(p.pos, before);
        }
        for _ in 0..4 {
            p.update(DT, &w);
        }
        assert_eq!(p.state, State::Jump);
        assert!(p.vel.y < 0.0);
        let mut landed = false;
        for _ in 0..600 {
            p.update(DT, &w);
            if p.state == State::Land {
                landed = true;
                break;
            }
        }
        assert!(landed);
        assert_eq!(p.surface_id, Some(77));
        assert!((p.pos.y - 400.0).abs() < 0.1);
    }
    #[test]
    fn moved_or_closed_destination_cancels_preparation_on_current_support() {
        for remove in [true, false] {
            let mut w = world();
            let mut p = pet(Vec2::new(430.0, 1000.0));
            assert!(p.try_start_window_jump(&w));
            if remove {
                w.windows.clear();
            } else {
                w.windows[0].rect.x += 10.0;
            }
            p.update(DT, &w);
            assert!(p.exploration_route.is_none());
            assert_eq!(p.state, State::Idle);
            assert_eq!(p.pos.y, 1000.0);
            assert_eq!(p.vel, Vec2::default());
        }
    }
    #[test]
    fn lost_support_during_crouch_falls_from_real_position() {
        let mut w = world();
        let mut p = pet(Vec2::new(650.0, 400.0));
        p.surface = Some(0);
        p.surface_id = Some(77);
        p.surface_prev = Some(w.windows[0].rect);
        let (_, plan) = exploration_descent::descent_approach(&p, &w, 0.0).unwrap();
        p.begin_exploration_jump(plan, &w);
        w.windows.clear();
        p.update(DT, &w);
        assert_eq!(p.state, State::Fall);
        assert!(p.pos.y < 405.0);
        assert!(p.exploration_route.is_none());
    }
    #[test]
    fn drag_and_manual_commands_cancel_pending_routes() {
        let w = world();
        for cmd in [Command::Sit, Command::Sleep] {
            let mut p = pet(Vec2::new(430.0, 1000.0));
            assert!(p.try_start_window_jump(&w));
            p.command(cmd, &w);
            for _ in 0..100 {
                p.update(DT, &w);
            }
            assert!(p.exploration_route.is_none());
            assert_eq!(
                p.state,
                if cmd == Command::Sit {
                    State::Sit
                } else {
                    State::Sleep
                }
            );
        }
        let mut p = pet(Vec2::new(430.0, 1000.0));
        assert!(p.try_start_window_jump(&w));
        p.drag_to(Vec2::new(700.0, 700.0));
        p.update(DT, &w);
        assert!(p.exploration_route.is_none());
        assert_eq!(p.pos, Vec2::new(700.0, 700.0));
    }
    #[test]
    fn changed_settings_cancel_preparation_instead_of_launching_a_stale_arc() {
        for condition in 0..4 {
            let mut w = world();
            let mut p = pet(Vec2::new(430.0, 1000.0));
            assert!(p.try_start_window_jump(&w));
            match condition {
                0 => p.auto_activities = false,
                1 => p.activity_intensity = 0,
                2 => p.display_scale = 1.5,
                _ => {
                    w.windows[0].active = true;
                    w.windows[0].fullscreen = true;
                }
            }
            p.update(DT, &w);
            assert!(p.exploration_route.is_none());
            assert_eq!(p.state, State::Idle);
            assert_eq!(p.pos.y, 1000.0);
            assert_eq!(p.vel, Vec2::default());
        }
    }
    /// Pets on a route up either side of a window, with the edge and the side.
    fn side_routes(w: &World) -> Vec<(Pet, f64, f64)> {
        [
            (7, 1350., 1250., 1.),
            (11, 1350., 1250., 1.),
            (11, 400., 600., -1.),
        ]
        .into_iter()
        .map(|(seed, start, edge, side)| {
            let mut p = Pet::new(seed, Skin::Claude, Vec2::new(start, 1000.));
            p.state = State::Idle;
            let plan = ClimbPlan {
                window_id: 77,
                side,
                approach_x: edge + side * BODY_HALF_WIDTH,
                hop: 0.,
                face_fraction: None,
            };
            assert!(p.begin_climb_route(plan, w));
            (p, edge, side)
        })
        .collect()
    }

    #[test]
    fn a_route_cleared_or_aborted_mid_finish_ends_in_the_same_place() {
        let mut w = world();
        w.windows[0].rect = Rect::new(600., 690., 650., 310.);
        for after in [0.0, 0.1, 0.2, 0.35, 0.5, 1.0] {
            for (start, edge, side) in side_routes(&w) {
                for way in 0..5 {
                    let mut p = start.clone();
                    p.show_variant(Some(way));
                    while p.climb_finish().is_none_or(|f| p.time - f.at < after) {
                        p.update(DT, &w);
                        if p.state == State::Idle {
                            break;
                        }
                    }
                    if p.state == State::Idle {
                        continue; // This way was over before.
                    }
                    let (mut cleared, mut aborted) = (p.clone(), p.clone());
                    cleared.clear_exploration();
                    // Turned off in the settings.
                    aborted.auto_activities = false;
                    while p.state != State::Idle {
                        for p in [&mut p, &mut cleared, &mut aborted] {
                            p.update(DT, &w);
                        }
                        assert!(cleared.exploration_route.is_none());
                        assert!(aborted.exploration_route.is_none());
                        assert_eq!((p.pos, p.state), (cleared.pos, cleared.state));
                        assert_eq!((p.pos, p.state), (aborted.pos, aborted.state));
                    }
                    assert_eq!(p.pos.y, 690.);
                    assert!((p.pos.x - edge + side * BODY_HALF_WIDTH).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn a_route_goes_over_either_rim_in_one_movement_and_ends_on_top() {
        let mut w = world();
        w.windows[0].rect = Rect::new(600., 690., 650., 310.);
        for (mut p, edge, side) in side_routes(&w) {
            let mut states = vec![p.state];
            let mut held = false;
            for _ in 0..4000 {
                p.update(DT, &w);
                if states.last() != Some(&p.state) {
                    states.push(p.state);
                }
                let inside = (edge - p.pos.x) * side;
                if p.state == State::Ledge {
                    assert_eq!((p.pos.y, p.facing), (690., side));
                    assert!(p.corner_grip().is_some());
                    held |= inside <= 0.;
                    // Until it stands there, the route owns the pet.
                    let on_top = (inside - BODY_HALF_WIDTH).abs() < 1e-6;
                    assert!(on_top || p.exploration_route.is_some());
                }
                if p.state == State::Idle {
                    break;
                }
            }
            assert!(held && p.exploration_route.is_none() && p.target.is_none());
            assert_eq!(
                states,
                [State::Approach, State::Climb, State::Ledge, State::Idle]
            );
            // After the flourish it turns to the window it came for; a pet
            // that was sent up by hand has nothing to look for there.
            assert_eq!(p.facing, side);
            let mut sent = p.clone();
            sent.turn_inwards_at = None;
            let mut decided = p.clone();
            decided.turn_inwards();
            assert_eq!(decided.facing, -side);
            let (at, until) = (p.pos, p.turn_inwards_at.unwrap());
            while p.time < until + 0.1 {
                for p in [&mut p, &mut sent] {
                    p.behavior_manual_lock = 1.0;
                    p.update(DT, &w);
                    assert_eq!((p.state, p.pos), (State::Idle, at));
                }
                let turned = p.time >= until;
                assert_eq!(p.facing, if turned { -side } else { side });
                assert_eq!(sent.facing, side);
            }
            assert!(p.turn_inwards_at.is_none());
        }
    }
    #[test]
    fn approach_climb_and_rollover_have_no_position_snap_at_any_scale() {
        for (scale, gap) in [
            (0.75, 0.0),
            (1.0, 0.0),
            (1.5, 0.0),
            (0.75, 30.0),
            (1.0, 30.0),
            (1.5, 30.0),
        ] {
            let mut w = world();
            w.windows[0].rect.h -= gap * scale;
            let mut p = pet(Vec2::new(300.0, 1000.0));
            p.display_scale = scale;
            let plan = exploration_climb::plan_climb(&p, &w, 0.0).unwrap();
            assert!(p.begin_climb_route(plan, &w));
            let mut saw_climb = false;
            let mut arrived = false;
            for _ in 0..6000 {
                let old = p.pos;
                p.update(DT, &w);
                // Over the rim it is as quick as its picture, but on the way.
                let finish = p.climb_finish().map(|f| f.pace());
                let (across, up) = finish.map_or((WALK_SPEED, 65.0), |pace| {
                    let across = 1.5 * 48.0 * scale / (pace.land - pace.up);
                    (across, 1.5 * GRIP * scale / (pace.up - pace.hold))
                });
                assert!(
                    (p.pos.x - old.x).abs() <= across * DT + 1e-6,
                    "horizontal teleport at {scale}: {:?}",
                    p.state
                );
                assert!(
                    (p.pos.y - old.y).abs() <= up * DT + 1e-6,
                    "vertical teleport at {scale}: {:?}",
                    p.state
                );
                saw_climb |= p.state == State::Climb;
                if p.exploration_route.is_none() {
                    arrived = true;
                    break;
                }
            }
            assert!(saw_climb && arrived);
            assert_eq!(p.surface_id, Some(77));
            assert_eq!(p.state, State::Ledge);
            assert!(p.pos.x > 500.0 && p.pos.x < 900.0);
            assert!((p.pos.y - 400.0).abs() < 0.1);
        }
    }
    #[test]
    fn closing_climbed_window_drops_pet_without_floor_teleport() {
        let mut w = world();
        let mut p = pet(Vec2::new(480.0, 1000.0));
        let plan = exploration_climb::plan_climb(&p, &w, 0.0).unwrap();
        assert!(p.begin_climb_route(plan, &w));
        for _ in 0..1500 {
            p.update(DT, &w);
            if p.state == State::Climb && p.pos.y < 800.0 {
                break;
            }
        }
        let y = p.pos.y;
        assert!(y < 800.0);
        w.windows.clear();
        p.update(DT, &w);
        assert!(p.exploration_route.is_none());
        assert!(p.pos.y < y + 1.0);
        assert_eq!(p.state, State::Fall);
    }
    #[test]
    fn voluntary_descent_walks_to_edge_crouches_and_lands_on_floor() {
        let w = world();
        let mut p = pet(Vec2::new(700.0, 400.0));
        p.surface = Some(0);
        p.surface_id = Some(77);
        p.surface_prev = Some(w.windows[0].rect);
        let (x, plan) = exploration_descent::descent_approach(&p, &w, 0.0).unwrap();
        let mut route = p.jump_route(plan, &w);
        route.phase = Phase::ApproachDescent { x, plan };
        p.exploration_route = Some(route);
        p.state = State::Approach;
        let mut checked_edge = false;
        let mut crouched = false;
        let mut jumped = false;
        let mut landed = false;
        for _ in 0..4000 {
            p.update(DT, &w);
            checked_edge |= p.state == State::LookAround && p.gaze.y > 0.8;
            crouched |= p.state == State::Crouch;
            jumped |= p.state == State::Jump;
            if jumped && p.state == State::Land {
                landed = true;
                break;
            }
        }
        assert!(checked_edge && crouched && jumped && landed);
        assert_eq!(p.surface_id, None);
        assert!((p.pos.y - 1000.0).abs() < 0.1);
    }
    #[test]
    fn edge_check_holds_feet_then_crouches_and_can_be_interrupted() {
        let w = world();
        for dt in [1.0 / 30.0, DT] {
            for x in [528., 872.] {
                let mut p = pet(Vec2::new(x, 400.));
                p.surface = Some(0);
                p.surface_id = Some(77);
                p.surface_prev = Some(w.windows[0].rect);
                let plan = exploration_descent::plan_descent(&p, &w, 0.).unwrap();
                p.begin_exploration_jump(plan, &w);
                let start = p.pos;
                while p.time < 0.25 {
                    p.update(dt, &w);
                    assert_eq!(p.state, State::LookAround);
                    assert_eq!(p.pos, start);
                    assert!(p.gaze.y > 0.8 && p.gaze.x * plan.velocity.x > 0.);
                }
                let mut stopped = p.clone();
                stopped.command(Command::Sit, &w);
                stopped.update(dt, &w);
                assert_eq!(stopped.state, State::Sit);
                assert!(!stopped.has_exploration_route());
                let mut moved = w.clone();
                moved.windows[0].rect.x += 1.;
                let mut cancelled = p.clone();
                cancelled.update(dt, &moved);
                assert_eq!(cancelled.state, State::Idle);
                assert!(!cancelled.has_exploration_route());

                while p.time < 0.42 {
                    p.update(dt, &w);
                }
                assert_eq!(p.state, State::Crouch);
                assert_eq!(p.pos, start);
                while p.time < 0.65 {
                    p.update(dt, &w);
                }
                assert_eq!(p.state, State::Jump);
            }
        }
    }
    #[test]
    fn moving_target_cannot_keep_route_owned_forever() {
        let mut w = world();
        w.work_areas[0].w = 8000.0;
        let mut p = pet(Vec2::new(100.0, 1000.0));
        w.windows[0].rect.x = 1000.0;
        let plan = exploration_climb::plan_climb(&p, &w, 0.0).unwrap();
        assert!(p.begin_climb_route(plan, &w));
        for _ in 0..11000 {
            w.windows[0].rect.x += 56.0 * DT;
            p.update(DT, &w);
            if p.exploration_route.is_none() {
                break;
            }
        }
        assert!(p.exploration_route.is_none());
        assert_eq!(p.state, State::Idle);
    }
}
