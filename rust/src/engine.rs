//! Deterministic, platform-independent mascot simulation.
//!
//! Coordinates are desktop physical pixels and `pos` is the point between the
//! character's feet. The engine deliberately has no windowing or rendering
//! dependencies; callers provide a snapshot of the desktop once per frame.

use std::{collections::VecDeque, time::Instant};

#[path = "engine_exploration.rs"]
mod exploration_runtime;
use exploration_runtime::ExploreRoute;
#[path = "engine_climb.rs"]
mod climb_runtime;
pub(crate) use climb_runtime::{ClimbFinish, CHIN_UPS, GRIP, PULL, SALTO, VAULT};

#[path = "engine_impact.rs"]
mod impact_runtime;
pub use impact_runtime::Knock;
pub(crate) use impact_runtime::MAX_SPIN;

#[path = "engine_computer.rs"]
mod computer_runtime;
#[path = "engine_edges.rs"]
mod edges_runtime;
#[path = "engine_grab.rs"]
mod grab_runtime;
#[path = "engine_icons.rs"]
mod icons_runtime;
#[path = "engine_sight.rs"]
mod sight_runtime;
#[path = "engine_typing.rs"]
mod typing_runtime;
#[path = "engine_windows.rs"]
mod windows_runtime;

use serde::{de, Deserialize, Deserializer, Serialize};

use crate::activities::{self, ActivityId, Answer, CATALOG};
use crate::dialogue::{Dialogue, SpeechEvent};
use crate::social::SocialMotion;
use crate::{Rect, Vec2, WindowInfo, World};

#[derive(Clone, Copy, Debug)]
struct ManualClimb {
    id: usize,
    rect: Rect,
    side: f64,
}

impl ManualClimb {
    fn grip(self, scale: f64) -> f64 {
        let edge = if self.side < 0. {
            self.rect.x
        } else {
            self.rect.right()
        };
        edge + self.side * BODY_HALF_WIDTH * scale.clamp(0.5, 3.)
    }
}

const BODY_HALF_WIDTH: f64 = 24.0;
/// Where the point of a mouse is, from the feet, for a pet that plays with it,
/// and how far before them the edge of a window it hides behind. In px of a pet
/// at 100 %, the first towards the side it faces.
pub const POINTER_AT: (f64, f64) = (36.0, -30.0);
pub const EDGE_AT: f64 = 42.0;
// Distance to the top at which a side-climber can hook a raised paw.
const CORNER_REACH: f64 = 79.0;
const CORNER_ROLLOVER_TIME: f64 = 0.52;
const MAX_SUPPORT_STEP: f64 = 45.0;
pub(crate) const GRAVITY: f64 = 2_200.0;
const WALK_SPEED: f64 = 55.0;
const RUN_SPEED: f64 = 150.0;
const IDLE_SLEEP: f64 = 60.0;
const SHAKE_WINDOW: f64 = 1.5;
/// Turns of the pointer within that time that let go of it: a hand shakes at
/// two to six strokes there and back a second.
const SHAKE_HITS: usize = 5;
/// Shorter strokes are the trembling of a hand.
const SHAKE_STROKE: f64 = 35.0;
/// A shake-off throws with the pointer's speed over this window, so the
/// throw does not depend on the frame rate or on how often Windows reports
/// pointer motion.
const HOLD_FLICK_WINDOW: f64 = 1.0 / 30.0;
const MAX_COORD: f64 = 10_000_000.0;
const WALL_BOUNCE_MIN_SPEED: f64 = 280.0;
const WALL_RESTITUTION: f64 = 0.62;
pub const CURSOR_HOLD_DY: f64 = 70.0;
const CURSOR_HOLD_SETTLE: f64 = 0.24;
const CURSOR_ARM_REACH: f64 = 55.0;
const CURSOR_RELEASE_POSE: f64 = 0.095;
const BODY_DRAG_ENTRY_POSE: f64 = 0.065;
const BODY_DRAG_RELEASE_POSE: f64 = 0.11;
/// Velocity change needed to tumble a pet owned by a social coordinator.
const COORDINATED_TUMBLE_DV: f64 = 800.0;
pub(crate) const TUMBLE_HEADROOM: f64 = 110.0;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Skin {
    #[default]
    Claude,
}

impl<'de> Deserialize<'de> for Skin {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let skin = String::deserialize(deserializer)?;
        match skin.as_str() {
            // This retired value is read-only compatibility for old saves.
            "Claude" | "Tagilla" => Ok(Self::Claude),
            _ => Err(de::Error::unknown_variant(&skin, &["Claude"])),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Approach,
    Crouch,
    Run,
    Sit,
    Sleep,
    Happy,
    Fall,
    Jump,
    Thrown,
    Land,
    Climb,
    Ledge,
    Chase,
    Hold,
    Peek,
    Dance,
    Wave,
    Laptop,
    Stretch,
    LookAround,
    Social,
    Activity,
    /// Answers a friend's scene; `Pet::watch` tells how.
    Watch,
    /// Brief grounded recovery after a knock-back tumble.
    Dizzy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Wander,
    Sit,
    Sleep,
    Climb,
    Chase,
    Dance,
    Wave,
    Laptop,
    Stretch,
    LookAround,
    Activity(crate::activities::ActivityId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BalancePace {
    Slow,
    Medium,
    Fast,
}

impl BalancePace {
    fn ticks(self) -> u8 {
        match self {
            Self::Slow => 4,
            Self::Medium => 6,
            Self::Fast => 7,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct WindowMotionSample {
    id: usize,
    rect: Rect,
    at: Instant,
    dx: f64,
}

#[derive(Clone, Copy, Debug)]
struct Counterbalance {
    window: usize,
    started: f64,
    offset: f64,
    pace: BalancePace,
}

#[derive(Clone, Copy, Debug)]
struct PointerDragPose {
    grip: Vec2,
    lean: Vec2,
    target: Vec2,
    sampled_at: f64,
    started_at: f64,
}

#[derive(Clone, Debug)]
pub struct Pet {
    pub id: u64,
    pub skin: Skin,
    pub body_color: u32,
    pub activity_intensity: u8,
    pub(crate) quiet_mode: bool,
    window_play: windows_runtime::WindowPlay,
    icon_play: icons_runtime::IconPlay,
    computer_play: computer_runtime::ComputerPlay,
    edge_play: edges_runtime::EdgePlay,
    grab: grab_runtime::Grab,
    /// What they dress up for today, if hats are on.
    pub holiday: Option<crate::holidays::Holiday>,
    pub frequencies: crate::settings::Frequencies,
    pub pos: Vec2,
    pub vel: Vec2,
    pub state: State,
    pub facing: f64,
    pub time: f64,
    pub state_time: f64,
    pub surface: Option<usize>,
    pub bubble: Option<String>,
    pub bubble_time: f64,
    pub(crate) dialogue: Dialogue,
    /// The line of the present scene that is still to be said.
    scene_line: Option<(ActivityId, usize)>,
    /// Its own last words, unlike a message of the program in the same bubble.
    said: &'static str,
    pub hearts: f64,
    // Per-instance presentation history; never stored in a saved group.
    was_presented: bool,
    awaiting_return: bool,
    return_nod_started: Option<f64>,
    pub dragging: bool,
    release_pending: bool,
    pointer_drag_pose: Option<PointerDragPose>,
    placement_look: bool,
    pub chase: bool,
    pub squash: f64,
    /// A small, transient mood signal for animation and gentle feedback.
    pub satisfaction: f64,
    /// Current coordinated interaction, when one is active.
    pub social: Option<crate::social::SocialActivity>,
    /// Movement contract issued by the social coordinator.
    pub social_motion: Option<SocialMotion>,
    /// Render-only handoff. It never reserves a partner or blocks input.
    pub(crate) sign_off: Option<crate::social::SignOff>,
    /// Current render scale, mirrored into vertical social spacing.
    pub display_scale: f64,
    /// Normalized gaze direction in world axes, smoothed toward the cursor.
    pub gaze: Vec2,
    /// Front-surface climbing uses a back view; edge climbing hugs the rim.
    pub climb_front: bool,
    pub(crate) climb_face_fraction: f64,
    manual_climb: Option<ManualClimb>,
    climbing_from_below: bool,
    corner_rollover: bool,
    /// Over the rim of the climbed window, in one of several ways.
    climb_finish: Option<ClimbFinish>,
    /// A route brought the pet up: when it turns to the window it came for.
    turn_inwards_at: Option<f64>,
    /// When the climbed window last moved.
    pub(crate) climb_shaken: Option<f64>,
    /// Which way the pet does things that can be done in several.
    pub(crate) cast: crate::rig::Cast,
    previous_floor_area: Option<Rect>,
    floor_bounce_cooldown: f64,
    leapfrog_arc: Option<crate::leapfrog::Arc>,
    /// Told by the tower it belongs to: it has jumped off already.
    pub(crate) left_tower: bool,
    /// On its way down from a tower, by a jump or because that fell.
    pub(crate) from_tower: bool,
    /// Put down by the user, not thrown, and still in the air.
    pub(crate) set_down: bool,
    /// Thrown by the user, and still in the air.
    pub(crate) tossed: bool,
    /// Where and when the user last let go of it in a throw.
    pub(crate) thrown_from: Option<(Vec2, f64)>,
    /// Its speed at the last step.
    pub(crate) flight: Vec2,
    /// Stands in a tower that the user has built.
    pub(crate) stacked: bool,
    /// The user has pulled it out of a tower and is still near that.
    pub(crate) taken: bool,
    /// Put down next to a scene: it watches that, for so many seconds.
    pub(crate) invited: f64,
    /// The friend that the user holds over its head.
    pub(crate) awaits: Option<u64>,
    /// Short lived point of interest for the renderer (for example, a newly opened file manager).
    pub attention_target: Option<Vec2>,
    /// Enables gentle reactions to visible desktop activity.
    pub auto_reactions: bool,
    pub activity: Option<crate::activities::ActivityId>,
    pub auto_activities: bool,
    pub(crate) auto_activity_cooldown: f64,
    post_run_until: f64,
    last_idle_gesture: Option<usize>,
    pub(crate) walk_distance: f64,
    /// Presentation-only: begin the natural wake stretch low, on planted paws.
    pub(crate) wake_stretch: bool,
    /// Pose hand-offs and inertia of the drawing. Never read by the simulation.
    pub(crate) rig: crate::rig::Memory,
    settling_to_sleep: bool,
    pub(crate) reaction_scan: f64,
    pub(crate) reaction_cooldown: f64,
    pub(crate) cursor_dwell: f64,
    pub(crate) cursor_play_cooldown: f64,
    cursor_greeting: CursorGreeting,
    cursor_greeting_cooldown: f64,
    pub(crate) cursor_interest: bool,
    pub(crate) cursor_motion_recent: f64,
    pub(crate) auto_pursuit_time: f64,
    pub(crate) pursuit_stationary: f64,
    pub(crate) auto_pursuit: bool,
    cursor_play_runs_left: u8,
    cursor_play_pause: f64,
    cursor_play_remaining: f64,
    pub(crate) attention_time: f64,
    pub(crate) prior_reaction_windows: Vec<(usize, bool, bool, u64)>,
    pub(crate) current_reaction_windows: Vec<(usize, bool, bool, u64)>,
    pub(crate) reaction_baselined: bool,
    recent_activities: [Option<ActivityId>; 8],
    pub(crate) pending_activity: Option<crate::activities::ActivityId>,
    pub(crate) rng: u64,
    pub(crate) forced_sleep: bool,
    pub(crate) forced_sleep_armed: bool,
    pub(crate) pending_ground: Option<State>,
    pub(crate) state_duration: f64,
    pub(crate) prior_windows: Vec<(usize, Rect)>,
    pub(crate) surface_prev: Option<Rect>,
    counterbalance: Option<Counterbalance>,
    window_motion_sample: Option<WindowMotionSample>,
    ui_surface: Option<crate::UiSurface>,
    pub(crate) surface_id: Option<usize>,
    pub(crate) shake: Shake,
    hold_trail: VecDeque<(f64, Vec2)>,
    pub(crate) hold_offset: Option<Vec2>,
    cursor_air_aim: Option<Vec2>,
    cursor_release_point: Option<Vec2>,
    pub(crate) last_cursor: Vec2,
    pub(crate) initialized: bool,
    pub(crate) frame: u64,
    pub(crate) target: Option<u64>,
    pub(crate) cooldown: f64,
    pub(crate) grab_cooldown: f64,
    pub(crate) explore_cooldown: f64,
    floor_explore_misses: u8,
    favorite_perch: Option<exploration_runtime::FavoritePerch>,
    pub(crate) peek_goal: Option<(usize, Vec2)>,
    pub(crate) peek_route_age: f64,
    pub(crate) behavior_velocity: Option<f64>,
    pub(crate) behavior_velocity_ttl: f64,
    pub(crate) behavior_manual_lock: f64,
    /// Where a step aside out of the typing zone leads.
    pub(crate) aside: Option<f64>,
    aside_rest: f64,
    /// Written by the behavior coordinator: whether friends share the support,
    /// and the nearest running scene of a friend on each side.
    pub(crate) company: bool,
    pub(crate) stages: [Option<Rect>; 2],
    /// Where its friends on the same support stand: the middle, and half a body.
    pub(crate) friends: [Option<(f64, f64)>; 8],
    /// A scene that waits for the coordinator to find room for it.
    pub(crate) wish: Option<ActivityId>,
    /// On its way to where all of a scene can be seen.
    scene_walk: Option<sight_runtime::Walk>,
    /// While it watches: the friend's id and the answer to the scene.
    pub watch: Option<(u64, Answer)>,
    pub(crate) watch_cooldown: f64,
    /// The state the user told the pet to be in, for as long as it lasts.
    ordered: Option<State>,
    /// Short, interruptible pause while another walker crosses overhead.
    pub(crate) yield_time: f64,
    exploration_route: Option<ExploreRoute>,
    /// Visual body rotation in radians (clockwise on screen). Zero when upright.
    pub tilt: f64,
    pub(crate) spin: f64,
    pub(crate) impact_bounces: u8,
    pub(crate) dizzy_next: bool,
    pub(crate) dizzy_time: f64,
    pub(crate) impact_cooldown: f64,
    pub(crate) play_tumble: bool,
}

/// Distance hysteresis makes the gesture independent of render/update FPS.
#[derive(Clone, Debug, Default)]
struct CursorGreeting {
    extreme: Option<f64>,
    direction: f64,
    reversals: u8,
    elapsed: f64,
    since_turn: f64,
}
impl CursorGreeting {
    fn sample(&mut self, dt: f64, x: f64) -> bool {
        self.elapsed += dt;
        self.since_turn += dt;
        if !x.is_finite() || self.elapsed > 1.8 || self.since_turn > 0.65 {
            *self = Self::default();
        }
        let Some(extreme) = self.extreme else {
            self.extreme = Some(x);
            return false;
        };
        let delta = x - extreme;
        if self.direction == 0.0 {
            if delta.abs() >= 20.0 {
                self.direction = delta.signum();
                self.extreme = Some(x);
                self.since_turn = 0.0;
            }
        } else if delta * self.direction > 0.0 {
            self.extreme = Some(x);
        } else if delta.abs() >= 20.0 {
            self.direction = delta.signum();
            self.extreme = Some(x);
            self.reversals += 1;
            self.since_turn = 0.0;
            if self.reversals >= 3 {
                *self = Self::default();
                return true;
            }
        }
        false
    }
}

impl Pet {
    /// Cosmetic personality derived from stable identity, not from simulation RNG.
    pub(crate) fn motion_profile(&self) -> usize {
        self.id.wrapping_sub(1) as usize % 4
    }

    pub fn new(id: u64, skin: Skin, pos: Vec2) -> Self {
        let pos = if valid_vec(pos) {
            pos
        } else {
            Vec2::new(0.0, 0.0)
        };
        Self {
            id,
            skin,
            body_color: crate::palette::DEFAULT_BODY_COLOR,
            activity_intensity: 50,
            quiet_mode: false,
            window_play: windows_runtime::WindowPlay::NEW,
            icon_play: icons_runtime::IconPlay::NEW,
            computer_play: computer_runtime::ComputerPlay::NEW,
            edge_play: edges_runtime::EdgePlay::NEW,
            grab: grab_runtime::Grab::default(),
            holiday: None,
            frequencies: crate::settings::Frequencies::default(),
            pos,
            vel: Vec2::default(),
            state: State::Fall,
            facing: 1.0,
            time: 0.0,
            state_time: 0.0,
            surface: None,
            bubble: None,
            bubble_time: 0.0,
            dialogue: Dialogue::new(id),
            scene_line: None,
            said: "",
            hearts: 0.0,
            was_presented: false,
            awaiting_return: false,
            return_nod_started: None,
            dragging: false,
            release_pending: false,
            pointer_drag_pose: None,
            placement_look: false,
            chase: false,
            squash: 0.0,
            satisfaction: 75.0,
            social: None,
            social_motion: None,
            sign_off: None,
            display_scale: 1.0,
            gaze: Vec2::default(),
            climb_front: false,
            climb_face_fraction: 0.5,
            manual_climb: None,
            climbing_from_below: false,
            corner_rollover: false,
            climb_finish: None,
            turn_inwards_at: None,
            climb_shaken: None,
            cast: crate::rig::Cast::default(),
            previous_floor_area: None,
            floor_bounce_cooldown: 0.0,
            leapfrog_arc: None,
            left_tower: false,
            from_tower: false,
            set_down: false,
            tossed: false,
            thrown_from: None,
            flight: Vec2::default(),
            stacked: false,
            taken: false,
            invited: 0.0,
            awaits: None,
            attention_target: None,
            auto_reactions: true,
            activity: None,
            auto_activities: true,
            auto_activity_cooldown: 12.0,
            post_run_until: 0.0,
            last_idle_gesture: None,
            walk_distance: 0.0,
            wake_stretch: false,
            rig: crate::rig::Memory::default(),
            settling_to_sleep: false,
            reaction_scan: 0.0,
            reaction_cooldown: 0.0,
            cursor_dwell: 0.0,
            cursor_play_cooldown: 25.0 + (id.wrapping_mul(37) % 26) as f64,
            cursor_greeting: CursorGreeting::default(),
            cursor_greeting_cooldown: 0.0,
            cursor_interest: false,
            cursor_motion_recent: 0.0,
            auto_pursuit_time: 0.0,
            pursuit_stationary: 0.0,
            auto_pursuit: false,
            cursor_play_runs_left: 0,
            cursor_play_pause: 0.0,
            cursor_play_remaining: 0.0,
            attention_time: 0.0,
            prior_reaction_windows: Vec::with_capacity(256),
            current_reaction_windows: Vec::with_capacity(256),
            reaction_baselined: false,
            recent_activities: [None; 8],
            pending_activity: None,
            rng: id.wrapping_mul(0x9e3779b97f4a7c15).max(1),
            forced_sleep: false,
            forced_sleep_armed: false,
            pending_ground: None,
            state_duration: 0.0,
            prior_windows: Vec::new(),
            surface_prev: None,
            counterbalance: None,
            window_motion_sample: None,
            ui_surface: None,
            surface_id: None,
            shake: Shake::default(),
            hold_trail: VecDeque::new(),
            hold_offset: None,
            cursor_air_aim: None,
            cursor_release_point: None,
            last_cursor: Vec2::default(),
            initialized: false,
            frame: 0,
            target: None,
            cooldown: 0.0,
            grab_cooldown: 0.0,
            explore_cooldown: 0.0,
            floor_explore_misses: 0,
            favorite_perch: None,
            peek_goal: None,
            peek_route_age: 0.0,
            behavior_velocity: None,
            behavior_velocity_ttl: 0.0,
            behavior_manual_lock: 0.0,
            aside: None,
            aside_rest: 0.0,
            company: false,
            stages: [None; 2],
            friends: [None; 8],
            wish: None,
            scene_walk: None,
            watch: None,
            watch_cooldown: 0.0,
            ordered: None,
            yield_time: 0.0,
            exploration_route: None,
            tilt: 0.0,
            spin: 0.0,
            impact_bounces: 0,
            dizzy_next: false,
            dizzy_time: 0.0,
            impact_cooldown: 0.0,
            play_tumble: false,
        }
    }

    /// Advance by a bounded frame step. Large delays are clamped to 50 ms so
    /// dropped frames cannot tunnel through a platform or produce huge forces.
    pub fn update(&mut self, dt: f64, world: &World) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        self.rig_resume();
        let gait = |p: &Pet| {
            !p.dragging
                && matches!(
                    p.state,
                    State::Walk | State::Run | State::Approach | State::Chase
                )
        };
        let before = gait(self);
        let x = self.pos.x;
        self.update_frame(dt, world);
        if self.dragging {
            if let Some(pose) = &mut self.pointer_drag_pose {
                // A brief inertial follow-through, not a second velocity
                // source. When input stops, only the silhouette relaxes.
                let weight = 1.0 - (-dt / 0.055).exp();
                let recent =
                    (1.0 - ((self.time - pose.sampled_at - 0.04) / 0.10).clamp(0.0, 1.0)).powi(2);
                pose.lean.x += (pose.target.x * recent - pose.lean.x) * weight;
                pose.lean.y += (pose.target.y * recent - pose.lean.y) * weight;
            }
        } else if self
            .pointer_drag_pose
            .is_some_and(|pose| !self.in_drag_release(pose))
        {
            self.pointer_drag_pose = None;
        }
        self.cursor_air_aim = (self.state == State::Jump && self.chase && valid_vec(world.cursor))
            .then_some(world.cursor);
        if self.counterbalance.is_some() && self.balance_pose().is_none() {
            self.counterbalance = None;
        }
        // Overlay the existing landing only: never own motion or queue a
        // pose. A bounce, lost support or new command cancels the glance.
        if self.placement_look {
            match self.state {
                State::Fall if self.auto_reactions => {}
                State::Land if self.auto_reactions && self.has_support(world) => {
                    if (0.10..0.48).contains(&self.state_time) {
                        let side = if self.state_time < 0.29 { -1. } else { 1. };
                        self.gaze = Vec2::new(self.facing * side, 0.);
                    }
                    self.placement_look = self.state_time < 0.48;
                }
                _ => self.placement_look = false,
            }
        }
        if self.sign_off.is_some_and(|cue| {
            self.time - cue.started >= crate::social::SIGN_OFF_DURATION
                || self.social.is_some()
                || !matches!(self.state, State::Idle | State::Walk)
        }) {
            self.sign_off = None;
        }
        if !before || !gait(self) {
            self.walk_distance = 0.0;
        } else if dt > 0.0 {
            // Ground motion is often kinematic with zero stored velocity.
            // Sample actual travel and reject large monitor-layout jumps.
            self.walk_distance += (self.pos.x - x).abs().min(400.0 * dt);
        }
        self.rig_advance(dt);
    }

    fn update_frame(&mut self, dt: f64, world: &World) {
        self.time += dt;
        self.behavior_manual_lock = (self.behavior_manual_lock - dt).max(0.0);
        self.aside_rest = (self.aside_rest - dt).max(0.0);
        self.watch_cooldown = (self.watch_cooldown - dt).max(0.0);
        self.invited = (self.invited - dt).max(0.0);
        self.yield_time = if self.state == State::Walk && self.social.is_none() {
            (self.yield_time - dt).max(0.0)
        } else {
            0.0
        };
        self.behavior_velocity_ttl = (self.behavior_velocity_ttl - dt).max(0.0);
        if self.behavior_velocity_ttl == 0.0 {
            self.behavior_velocity = None;
        }
        self.state_time += dt;
        self.frame = self.frame.wrapping_add(1);
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.grab_cooldown = (self.grab_cooldown - dt).max(0.0);
        self.explore_cooldown = (self.explore_cooldown - dt).max(0.0);
        if self
            .favorite_perch
            .is_some_and(|perch| !perch.present(world))
        {
            self.favorite_perch = None;
        }
        if self.explore_cooldown > 0.0 || world.windows.is_empty() {
            self.floor_explore_misses = 0;
        }
        self.auto_activity_cooldown = (self.auto_activity_cooldown - dt).max(0.0);
        self.reaction_scan = (self.reaction_scan - dt).max(0.0);
        self.reaction_cooldown = (self.reaction_cooldown - dt).max(0.0);
        self.cursor_play_cooldown = (self.cursor_play_cooldown - dt).max(0.0);
        self.cursor_play_pause = (self.cursor_play_pause - dt).max(0.0);
        self.cursor_play_remaining = (self.cursor_play_remaining - dt).max(0.0);
        if self.cursor_play_remaining == 0.0 && !self.auto_pursuit {
            self.cursor_play_runs_left = 0;
        }
        self.cursor_greeting_cooldown = (self.cursor_greeting_cooldown - dt).max(0.0);
        self.attention_time = (self.attention_time - dt).max(0.0);
        if self.attention_time == 0.0 {
            self.attention_target = None;
        }
        self.bubble_time = (self.bubble_time - dt).max(0.0);
        if self.bubble_time == 0.0 {
            self.bubble = None;
        }
        self.say_scene_line();
        self.hearts = (self.hearts - dt).max(0.0);
        self.squash = (self.squash - dt * 2.0).max(0.0);
        self.advance_tumble(dt);
        if !self.satisfaction.is_finite() {
            self.satisfaction = 75.0;
        } else if self.satisfaction < 75.0 {
            self.satisfaction = (self.satisfaction + dt).clamp(0.0, 75.0);
        } else {
            self.satisfaction = self.satisfaction.clamp(0.0, 100.0);
        }
        self.update_gaze(dt, world);
        if !valid_vec(self.pos) || !valid_vec(self.vel) {
            self.recover(world);
            return;
        }
        self.update_floor_motion(dt, world);
        self.keeps_size(dt, world);

        if (self.social.is_some() || self.social_motion.is_some())
            && self.exploration_route.is_some()
        {
            self.exploration_route = None;
            self.target = None;
        }
        if self.update_social_motion(dt, world) {
            self.snapshot_windows(world);
            self.last_cursor = world.cursor;
            return;
        }

        if self.social.is_some() && self.state == State::Social {
            if self.dragging {
                return;
            }
            if let Some(i) = self.current_surface_index(world) {
                if self.drop_support_if_hidden(i, world) {
                    self.snapshot_windows(world);
                    return;
                }
                self.follow_surface(i, world);
            } else {
                let area = world.area_at(self.pos);
                let floor = self.floor_y(world);
                if self.surface_id.is_some()
                    || (self.pos.y - floor).abs() > 3.0
                    || !(area.x..=area.right()).contains(&self.pos.x)
                {
                    self.social = None;
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.vel.y = self.vel.y.max(0.0);
                    self.set_state(State::Fall, 0.0);
                }
            }
            self.snapshot_windows(world);
            return;
        }

        if !self.initialized {
            self.last_cursor = world.cursor;
            self.initialized = true;
            self.prior_reaction_windows.clear();
            self.prior_reaction_windows.extend(
                world
                    .windows
                    .iter()
                    .filter(|w| !w.is_desktop_icon)
                    .take(256)
                    .map(|w| {
                        (
                            w.id,
                            w.is_file_manager,
                            w.active,
                            if w.is_file_manager {
                                title_hash(&w.title)
                            } else {
                                0
                            },
                        )
                    }),
            );
            self.reaction_baselined = true;
        }

        self.update_reactions(dt, world);
        self.follow_window_play(dt, world);
        self.follow_icon_play(dt, world);
        self.follow_computer(dt, world);
        self.follow_edge_play(dt, world);

        self.update_ui_surface(world);
        self.update_window_motion(world);
        if self.social.is_some()
            || self.social_motion.is_some()
            || self.dragging
            || !matches!(self.state, State::Walk | State::Run)
        {
            self.manual_climb = None;
        } else if let Some(goal) = self.manual_climb {
            self.advance_manual_climb(goal, dt, world);
            self.snapshot_windows(world);
            self.last_cursor = world.cursor;
            return;
        }
        let walks = self.advance_aside(dt, world);
        self.ends_scene_walk(world);
        if walks {
            self.snapshot_windows(world);
            self.last_cursor = world.cursor;
            return;
        }
        self.update_idle_sleep(world);
        self.update_idle_animation(dt, world);

        if self.dragging {
            self.looks_for_edge(world);
            self.last_cursor = world.cursor;
            self.snapshot_windows(world);
            return;
        }
        if self.release_pending {
            self.release_pending = false;
            let area = world.area_at(self.pos);
            if valid_rect(area) {
                let inset = BODY_HALF_WIDTH.min(area.w * 0.5);
                self.pos.x = self.pos.x.clamp(area.x + inset, area.right() - inset);
                if self.pos.y > area.bottom() {
                    self.pos.y = area.bottom();
                    self.vel.y = 0.0;
                    self.vel.x *= 0.7;
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.set_state(State::Land, 0.55);
                } else if self.pos.y < area.y {
                    // Start a dragged pet at the top edge, then let gravity
                    // handle it as an ordinary fall after release.
                    self.pos.y = area.y;
                } else {
                    // A point in a monitor gap is moved to the nearest usable
                    // vertical span rather than left unsupported indefinitely.
                    self.pos.y = self.pos.y.clamp(area.y, area.bottom());
                }
            }
        }
        if self.grabs(world) {
            self.last_cursor = world.cursor;
            self.snapshot_windows(world);
            return;
        }
        // A zone that appeared on the way to a climb ends that walk at its edge.
        if self.state == State::Approach && self.facing_typing(world) {
            self.clear_exploration();
        }
        if self.advance_exploration(dt, world) {
            self.snapshot_windows(world);
            self.last_cursor = world.cursor;
            return;
        }
        if self.state == State::Sleep && self.forced_sleep {
            // Not at the next move of the mouse: that would be no sleep. It wakes
            // up when the user has been away and is back.
            if world.idle_seconds >= IDLE_SLEEP {
                self.forced_sleep_armed = true;
            } else if self.forced_sleep_armed {
                self.forced_sleep = false;
                self.forced_sleep_armed = false;
                self.speak(SpeechEvent::Wake, 2.0);
                self.set_state(State::Idle, 0.0);
            }
        } else if self.state == State::Sleep && world.idle_seconds < IDLE_SLEEP {
            self.speak(SpeechEvent::Wake, 2.0);
            // Two beats of the existing stretch, once, at the natural wake
            // transition. Ignore brief idle-threshold flicker and manual wakes.
            if self.state_time >= 2.0
                && self.auto_activities
                && self.activity_intensity > 0
                && self.hearts <= 0.0
                && !self.chase
                && self.pending_ground.is_none()
                && self.ui_surface.is_none()
                && self.has_support(world)
                && !world.fullscreen_active()
            {
                self.set_state(State::Stretch, 1.0);
                self.wake_stretch = true;
            } else {
                self.set_state(State::Idle, 0.0);
            }
        }
        if self.state == State::Sleep {
            // Sleeping pets still stand on the desktop floor. The early
            // return below skips update_motion, so keep floor support in sync
            // when the taskbar or monitor work area changes.
            if self.ui_surface.is_some() {
                // UI support was refreshed before this early return.
            } else if let Some(i) = self.current_surface_index(world) {
                self.follow_surface(i, world);
            } else {
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                self.pos.y = self.floor_y(world);
                self.clamp_to_area(world);
            }
            self.snapshot_windows(world);
            return;
        }

        if self.state == State::Hold {
            if self.chase {
                self.track_hold(world, dt);
            } else {
                self.cooldown = self.cooldown.max(1.0);
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                self.vel = Vec2::default();
                self.set_state(State::Fall, 0.0);
            }
            self.snapshot_windows(world);
            return;
        }
        if self.state == State::Peek {
            if world.video_window.is_none() || self.state_time > 8.0 {
                self.set_state(State::Idle, 0.0);
            }
            self.snapshot_windows(world);
            return;
        }

        // Only a confirmed media session enables peeking; a title match alone
        // never creates a video target in the engine.
        if let Some(video_id) = world.video_window {
            if !self.quiet_mode
                && matches!(self.state, State::Idle | State::Walk | State::Sit)
                && world.windows.iter().any(|w| w.id == video_id)
                && self.peek_goal.is_none()
                && self.random_chance(0.0005)
            {
                self.start_peek_route(video_id, world);
            }
        }

        self.update_motion(dt, world);
        self.advance_peek_route(dt, world);
        self.snapshot_windows(world);
        self.last_cursor = world.cursor;
    }

    /// Only a pet previously presented on the desktop may greet a return.
    /// Hidden at startup is not a return. Repeated hidden ticks are idempotent.
    pub fn note_desktop_hidden(&mut self) {
        self.rig_pause();
        self.counterbalance = None;
        self.window_motion_sample = None;
        if self.was_presented {
            self.return_nod_started = None;
            self.awaiting_return = true;
        }
    }

    /// Called after a successful presentation, never by gallery previews.
    pub fn note_desktop_presented(&mut self, paused: bool) {
        self.was_presented = true;
        if paused {
            self.rig_pause();
        }
        if std::mem::take(&mut self.awaiting_return) && !paused && self.can_nod() {
            self.return_nod_started = Some(self.time);
        }
        if paused || !self.can_nod() {
            self.return_nod_started = None;
        }
    }

    fn can_nod(&self) -> bool {
        self.auto_reactions
            && !self.quiet_mode
            && matches!(self.state, State::Idle | State::Walk | State::Sit)
            && !self.dragging
            && !self.chase
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.sign_off.is_none()
    }

    pub(crate) fn returning_nod(&self) -> bool {
        self.return_nod_started.is_some_and(|start| {
            (2.0 / 12.0..4.0 / 12.0).contains(&(self.time - start)) && self.can_nod()
        })
    }

    /// Seconds since the start of the visible return nod.
    pub(crate) fn returning_nod_age(&self) -> Option<f64> {
        let start = self.return_nod_started.filter(|_| self.returning_nod())?;
        Some(self.time - start - 2.0 / 12.0)
    }

    pub fn command(&mut self, command: Command, world: &World) {
        // Already on the requested top. Preserve the current pose and route.
        if command == Command::Climb
            && self.nearest_edge(world).is_some_and(|(_, w, _)| {
                !w.is_desktop_icon && self.pos.y == w.rect.y && self.overlaps_x(w.rect)
            })
        {
            return;
        }
        if self.manual_climb.take().is_some() {
            self.set_state(State::Idle, 0.);
        }
        self.wake_stretch = false;
        self.counterbalance = None;
        self.window_motion_sample = None;
        self.placement_look = false;
        self.return_nod_started = None;
        self.clear_exploration();
        self.behavior_manual_lock = 3.0;
        self.aside = None;
        self.scene_walk = None;
        self.ordered = None;
        self.yield_time = 0.0;
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.cancel_leapfrog();
        self.social_motion = None;
        self.cancel_auto_pursuit();
        self.cursor_dwell = 0.0;
        self.cursor_interest = false;
        self.attention_target = None;
        self.attention_time = 0.0;
        self.social = None;
        self.activity = None;
        self.pending_activity = None;
        self.pending_ground = None;
        self.sign_off = None;
        self.interrupt_tumble();
        if matches!(
            self.state,
            State::Laptop
                | State::Stretch
                | State::LookAround
                | State::Social
                | State::Crouch
                | State::Activity
                | State::Watch
                | State::Dizzy
        ) {
            self.set_state(
                if self.has_support(world) {
                    State::Idle
                } else {
                    State::Fall
                },
                0.0,
            );
        }
        self.settling_to_sleep = false;
        if matches!(command, Command::Sit | Command::Sleep) {
            self.remember_perch(world);
        }
        if command != Command::Sleep {
            self.forced_sleep = false;
            self.forced_sleep_armed = false;
        }
        match command {
            Command::Wander => {
                self.chase = false;
                if !self.has_support(world) {
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.set_state(State::Fall, 0.0);
                } else {
                    self.set_state(State::Idle, 0.0);
                }
                self.speak(SpeechEvent::Wander, 1.6);
            }
            Command::Sit => {
                if !self.has_support(world) {
                    self.pending_ground = Some(State::Sit);
                    if !self.is_airborne() {
                        self.vel = Vec2::default();
                        self.set_state(State::Fall, 0.0);
                    }
                } else {
                    self.vel = Vec2::default();
                    self.set_state(State::Sit, 0.0);
                }
            }
            Command::Sleep => {
                self.forced_sleep = true;
                self.forced_sleep_armed = false;
                if !self.has_support(world) {
                    self.pending_ground = Some(State::Sleep);
                    if !self.is_airborne() {
                        self.vel = Vec2::default();
                        self.set_state(State::Fall, 0.0);
                    }
                } else {
                    self.vel = Vec2::default();
                    self.set_state(State::Sleep, 0.0);
                }
            }
            Command::Climb => {
                self.climb_front = false;
                if let Some((i, w, dir)) = self.nearest_edge(world) {
                    if w.is_desktop_icon {
                        let edge_x = if dir < 0.0 { w.rect.x } else { w.rect.right() };
                        if distance(self.pos, Vec2::new(edge_x, w.rect.y)) > 60.0 {
                            let _ = self.start_icon_jump(i, world);
                            return;
                        }
                    }
                    let mut goal = ManualClimb {
                        id: w.id,
                        rect: w.rect,
                        side: dir,
                    };
                    let seen = |goal: ManualClimb| {
                        let x = goal.grip(self.display_scale);
                        let across = |area: &Rect| (area.x..=area.right()).contains(&x);
                        world.work_areas.iter().any(across)
                    };
                    let other = ManualClimb { side: -dir, ..goal };
                    if !w.is_desktop_icon && !seen(goal) {
                        // The near side is off the screen.
                        if !seen(other) {
                            return;
                        }
                        goal = other;
                    }
                    let dx = goal.grip(self.display_scale) - self.pos.x;
                    if !w.is_desktop_icon && (self.pos.y <= w.rect.y || w.fullscreen) {
                        return;
                    }
                    self.peek_goal = None;
                    self.chase = false;
                    if w.is_desktop_icon || dx.abs() <= 2. {
                        if w.is_desktop_icon {
                            self.pos.y = self.pos.y.min(w.rect.bottom() - 10.);
                        }
                        self.attach_manual_climb(goal, i);
                    } else if self.has_support(world) && !self.dragging {
                        self.vel = Vec2::default();
                        self.facing = dx.signum();
                        let gait = if dx.abs() > WALK_SPEED {
                            State::Run
                        } else {
                            State::Walk
                        };
                        self.set_state(gait, 0.);
                        self.manual_climb = Some(goal);
                    }
                }
            }
            Command::Chase => {
                self.chase = !self.chase;
                // A seated pet gets up for it.
                let before = if self.chase { State::Sit } else { State::Chase };
                if self.state == before {
                    self.set_state(State::Idle, 0.0);
                }
            }
            Command::Dance => self.command_pose(State::Dance, 3.0, world),
            Command::Wave => self.command_pose(State::Wave, 2.0, world),
            Command::Laptop => self.command_pose(State::Laptop, 10.0, world),
            Command::Stretch => self.command_pose(State::Stretch, 2.5, world),
            Command::LookAround => self.command_pose(State::LookAround, 2.0, world),
            Command::Activity(id) => {
                let id = id.shown();
                self.chase = false;
                self.peek_goal = None;
                self.target = None;
                if self.has_support(world) {
                    self.vel = Vec2::default();
                    self.plays_order(id, world);
                } else {
                    self.pending_activity = Some(id);
                    self.pending_ground = Some(State::Activity);
                    self.chase = false;
                    self.peek_goal = None;
                    self.target = None;
                    self.hold_offset = None;
                    if !self.is_airborne() {
                        self.surface = None;
                        self.surface_id = None;
                        self.surface_prev = None;
                        self.vel.x = 0.0;
                        self.set_state(State::Fall, 0.0);
                    }
                }
            }
        }
        self.ordered = match command {
            Command::Sit => Some(State::Sit),
            Command::Sleep => Some(State::Sleep),
            Command::Dance => Some(State::Dance),
            Command::Wave => Some(State::Wave),
            Command::Laptop => Some(State::Laptop),
            Command::Stretch => Some(State::Stretch),
            Command::LookAround => Some(State::LookAround),
            Command::Activity(_) => Some(State::Activity),
            Command::Wander | Command::Climb | Command::Chase => None,
        };
        match command {
            Command::Sit => self.speak(SpeechEvent::Rest, 2.0),
            Command::Sleep => self.speak(SpeechEvent::Sleep, 2.0),
            Command::Climb => self.speak(SpeechEvent::Climb, 2.0),
            Command::Dance => self.speak(SpeechEvent::Dance, 2.0),
            Command::Wave => self.speak(SpeechEvent::Wave, 2.0),
            Command::Chase if self.chase => self.speak(SpeechEvent::Chase, 2.0),
            Command::Laptop => self.speak(SpeechEvent::Laptop, 2.0),
            Command::Stretch => self.speak(SpeechEvent::Stretch, 2.0),
            Command::LookAround => self.speak(SpeechEvent::LookAround, 2.0),
            _ => {}
        }
    }

    /// Window ID targeted by the current autonomous window hop, if any.
    pub fn target_id(&self) -> Option<u64> {
        self.target
    }

    /// Move the held body exactly as in drag_to. The hit point and the
    /// already sampled motion are only for the drawn drape, never the throw.
    pub fn drag_from_pointer(&mut self, pos: Vec2, pointer: Vec2, sample: Vec2) {
        let previous = if self.dragging {
            self.pointer_drag_pose
        } else {
            None
        };
        self.drag_to(pos);
        if !valid_vec(pos) || !valid_vec(pointer) {
            return;
        }
        let sample = if valid_vec(sample) {
            sample
        } else {
            Vec2::default()
        };
        let scale = self.display_scale.clamp(0.75, 3.0);
        let target = Vec2::new(
            (-sample.x / (50.0 * scale)).clamp(-11.0, 11.0),
            (-sample.y / (90.0 * scale)).clamp(-7.0, 7.0),
        );
        self.pointer_drag_pose = Some(PointerDragPose {
            grip: Vec2::new((pointer.x - pos.x) / scale, (pointer.y - pos.y) / scale),
            lean: previous.map_or(Vec2::default(), |pose| pose.lean),
            target,
            sampled_at: self.time,
            started_at: previous.map_or(self.time, |pose| pose.started_at),
        });
    }

    fn in_drag_release(&self, pose: PointerDragPose) -> bool {
        matches!(self.state, State::Fall | State::Thrown)
            && !self.is_tumbling()
            && self.time - pose.sampled_at < BODY_DRAG_RELEASE_POSE
    }

    pub(crate) fn pointer_drag_appearance(&self) -> Option<(Vec2, Vec2, f64)> {
        let pose = self.pointer_drag_pose?;
        let weight = if self.dragging {
            corner_ease((self.time - pose.started_at) / BODY_DRAG_ENTRY_POSE)
        } else if self.in_drag_release(pose) {
            let held_weight =
                corner_ease((pose.sampled_at - pose.started_at) / BODY_DRAG_ENTRY_POSE);
            let elapsed = self.time - pose.sampled_at;
            held_weight * (1.0 - corner_ease(elapsed / BODY_DRAG_RELEASE_POSE))
        } else {
            return None;
        };
        Some((pose.grip, pose.lean, weight))
    }

    pub fn drag_to(&mut self, pos: Vec2) {
        self.counterbalance = None;
        self.window_motion_sample = None;
        self.return_nod_started = None;
        self.sign_off = None;
        self.clear_exploration();
        if !valid_vec(pos) {
            return;
        }
        self.dragging = true;
        self.taken |= std::mem::take(&mut self.stacked);
        self.set_down = false;
        self.tossed = false;
        self.aside = None;
        self.ordered = None;
        self.pointer_drag_pose = None;
        self.placement_look = false;
        self.cancel_auto_pursuit();
        self.attention_target = None;
        self.attention_time = 0.0;
        self.cursor_dwell = 0.0;
        self.cancel_leapfrog();
        self.social_motion = None;
        self.social = None;
        self.activity = None;
        self.pending_activity = None;
        self.pending_ground = None;
        self.release_pending = false;
        self.forced_sleep = false;
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.pos = pos;
        self.vel = Vec2::default();
        self.reset_tumble();
        self.set_state(State::Thrown, 0.0);
    }

    /// A real drag ending in pointer-up, not a programmatic relocation.
    pub fn release_from_pointer(&mut self, velocity: Vec2) {
        let placed = self.dragging && valid_vec(velocity);
        self.release(velocity);
        self.set_down = placed && Self::puts_down(self.vel);
        self.may_grab(self.set_down);
        self.tossed = placed && !self.set_down;
        if self.tossed {
            self.thrown_from = Some((self.pos, self.time));
        }
        self.placement_look = placed && self.state == State::Fall && self.auto_reactions;
    }

    pub fn release(&mut self, velocity: Vec2) {
        self.placement_look = false;
        self.return_nod_started = None;
        self.clear_exploration();
        self.cancel_auto_pursuit();
        self.attention_target = None;
        self.attention_time = 0.0;
        self.cancel_leapfrog();
        self.social_motion = None;
        self.social = None;
        self.activity = None;
        self.pending_activity = None;
        let drape = self.pointer_drag_pose.take().filter(|_| self.dragging);
        self.dragging = false;
        self.aside_rest = typing_runtime::PLACED_REST;
        self.release_pending = true;
        self.reset_tumble();
        self.vel = if valid_vec(velocity) {
            Vec2::new(
                velocity.x.clamp(-1800.0, 1800.0),
                velocity.y.clamp(-1800.0, 1800.0),
            )
        } else {
            Vec2::default()
        };
        let speed = self.vel.x.hypot(self.vel.y);
        if speed > 400.0 {
            self.satisfaction =
                (self.satisfaction - (speed / 2500.0 * 18.0).clamp(6.0, 18.0)).max(0.0);
            if self.satisfaction < 30.0 {
                self.speak(SpeechEvent::RoughThrow, 1.8);
            }
        }
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.set_state(
            if self.vel.y.abs() + self.vel.x.abs() > 80.0 {
                State::Thrown
            } else {
                State::Fall
            },
            0.0,
        );
        // Dragging already uses Thrown, so state_time may include the entire
        // carry. Timestamp the final sample without resetting the physics clock.
        self.pointer_drag_pose = drape.map(|pose| PointerDragPose {
            sampled_at: self.time,
            ..pose
        });
    }

    pub fn pet(&mut self) {
        if self.stacked || self.hangs_before_icon() {
            // It enjoys that where it stands.
            self.satisfaction = (self.satisfaction + 12.0).min(100.0);
            self.hearts = 1.5;
            self.speak(SpeechEvent::Petted, 1.8);
            return;
        }
        self.return_nod_started = None;
        self.clear_exploration();
        self.cancel_auto_pursuit();
        self.attention_target = None;
        self.attention_time = 0.0;
        self.cancel_leapfrog();
        let perched = matches!(self.social_motion, Some(SocialMotion::Perch { .. }));
        if matches!(self.social_motion, Some(SocialMotion::Run { .. })) && self.state == State::Run
        {
            // It ran for a game, and nobody would tell it to stop.
            self.set_state(State::Idle, 0.0);
        }
        self.social_motion = None;
        self.social = None;
        self.activity = None;
        self.pending_activity = None;
        self.pending_ground = None;
        self.forced_sleep = false;
        self.satisfaction = (self.satisfaction + 12.0).min(100.0);
        self.hearts = 1.5;
        self.squash = 0.35;
        self.speak(SpeechEvent::Petted, 1.8);
        if perched {
            // Down from the tower first.
            self.set_state(State::Fall, 0.0);
            self.pending_ground = Some(State::Happy);
        } else if matches!(
            self.state,
            State::Idle
                | State::Walk
                | State::Sit
                | State::Social
                | State::Crouch
                | State::Activity
                | State::Watch
                | State::Dizzy
        ) {
            self.set_state(State::Happy, 1.1);
        }
    }

    pub fn jump(&mut self) {
        self.return_nod_started = None;
        self.clear_exploration();
        self.cancel_auto_pursuit();
        self.attention_target = None;
        self.attention_time = 0.0;
        self.cancel_leapfrog();
        self.social_motion = None;
        self.social = None;
        self.activity = None;
        self.pending_activity = None;
        if self.pending_ground == Some(State::Activity) {
            self.pending_ground = None;
        }
        if self.surface.is_some()
            || matches!(
                self.state,
                State::Idle
                    | State::Walk
                    | State::Approach
                    | State::Crouch
                    | State::Run
                    | State::Sit
                    | State::Sleep
                    | State::Land
                    | State::Ledge
                    | State::Happy
                    | State::Dance
                    | State::Wave
                    | State::Laptop
                    | State::Stretch
                    | State::LookAround
                    | State::Activity
                    | State::Watch
                    | State::Social
                    | State::Hold
                    | State::Chase
                    | State::Dizzy
            )
        {
            self.pending_ground = None;
            self.forced_sleep = false;
            self.forced_sleep_armed = false;
            if self.state == State::Hold {
                self.grab_cooldown = 1.0;
            }
            self.chase = false;
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.vel.y = -720.0;
            self.vel.x = self.facing * 100.0;
            self.set_state(State::Jump, 0.0);
            self.speak(SpeechEvent::Jump, 1.6);
        }
    }

    fn update_motion(&mut self, dt: f64, world: &World) {
        if self.state == State::Climb {
            self.update_climb(dt, world);
            return;
        }
        if matches!(
            self.state,
            State::Dance
                | State::Wave
                | State::Laptop
                | State::Stretch
                | State::LookAround
                | State::Activity
                | State::Watch
        ) {
            if self.state_time >= self.state_duration.max(0.1) {
                if self.state == State::Activity {
                    self.activity = None;
                }
                self.set_state(State::Idle, 0.0);
            } else if let Some(i) = self.current_surface_index(world) {
                self.follow_surface(i, world);
            } else if self.hangs_on_icon(dt) {
                // Before an icon at the top of the screen.
            } else {
                let floor = self.floor_y(world);
                if self.pos.y < floor - 2.0 {
                    self.surface = None;
                    self.set_state(State::Fall, 0.0);
                } else {
                    self.stays_on_floor(world);
                }
            }
            return;
        }
        if self.state == State::Ledge {
            if let Some(i) = self.current_surface_index(world) {
                if self.corner_rollover {
                    let rect = world.windows[i].rect;
                    let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.);
                    let inset = half.min(rect.w / 2.);
                    let edge = if self.facing < 0. {
                        rect.x
                    } else {
                        rect.right()
                    };
                    let next = edge + self.facing * (half - (half + inset) * self.rollover_share());
                    if world.windows[i].fullscreen
                        || covered(
                            world,
                            Vec2::new(next.clamp(rect.x, rect.right()), rect.y + 1.),
                            i,
                        )
                    {
                        self.detach_lost_support();
                        return;
                    }
                    self.pos.x = next;
                }
                self.follow_surface(i, world);
            }
            let least = if self.climb_finish().is_some() {
                0.0
            } else {
                0.35
            };
            if self.state_time > self.state_duration.max(least) {
                self.set_state(State::Idle, 0.0);
            }
            return;
        }
        // Dizzy recovery shares the grounded slide of an ordinary landing, so
        // knock-back momentum is preserved and friction brings it to rest.
        if matches!(self.state, State::Land | State::Dizzy) {
            let minimum = if self.state == State::Dizzy {
                0.5
            } else {
                0.55
            };
            if self.state_time > self.state_duration.max(minimum) {
                if self.state == State::Dizzy {
                    self.finish_dizzy();
                }
                if self.state == State::Land && self.finish_favorite_landing() {
                    return;
                }
                let next = self.pending_ground.take().unwrap_or(State::Idle);
                if next == State::Activity {
                    if let Some(id) = self.pending_activity.take() {
                        self.plays_order(id, world);
                    } else {
                        self.set_state(State::Idle, 0.0);
                    }
                } else {
                    self.set_state(next, pose_duration(next));
                }
            } else {
                // Preserve horizontal impact momentum and let ground friction
                // bring the pet to rest instead of snapping it to a stop.
                if self.ui_surface.is_some() {
                    // `update_ui_surface` keeps it on its button.
                } else if let Some(i) = self.current_surface_index(world) {
                    self.follow_surface(i, world);
                } else {
                    self.pos.y = self.floor_y(world);
                }
                self.pos.x += self.vel.x * dt;
                self.vel.x *= (-5.0 * dt).exp();
                if self.vel.x.abs() < 2.0 {
                    self.vel.x = 0.0;
                }
                // A horizontal throw may land before it reaches the wall.
                // Keep the same rebound while its landing momentum slides.
                self.bounce_from_screen_wall(world);
                return;
            }
        }
        if self.state == State::Happy {
            if self.state_time > self.state_duration.max(0.55) {
                let next = self.pending_ground.take().unwrap_or(State::Idle);
                self.set_state(next, pose_duration(next));
            } else {
                self.vel = Vec2::default();
                self.stays_on_floor(world);
                return;
            }
        }
        if self.state == State::Sit {
            // By its id: the order of the windows changes with every click.
            if let Some(i) = self.current_surface_index(world) {
                self.follow_surface(i, world);
            } else if self.ui_surface.is_none() {
                let area = world.area_at(self.pos);
                let above = self.pos.y < area.bottom() - 3.0;
                if above && (area.x..=area.right()).contains(&self.pos.x) {
                    // A friend has pushed it over to a lower floor.
                    self.detach_lost_support();
                    return;
                }
            }
            self.stays_on_floor(world);
            if self.state_duration > 0.0 && self.state_time >= self.state_duration {
                self.set_state(State::Idle, 0.0);
            }
            return;
        }

        // Autonomous walking and running happen in short, bounded bouts.
        // Keep duration-zero movement available to explicit routes and social
        // motion, which own their own completion conditions.
        if matches!(self.state, State::Walk | State::Run)
            && self.state_duration > 0.0
            && self.state_time >= self.state_duration
            && self.social_motion.is_none()
            && self.behavior_velocity_ttl <= 0.0
        {
            let frequency = self.activity_intensity.clamp(10, 100) as f64 / 50.0;
            let pause = (1.5 + self.random() * 2.5) / frequency;
            let sustained_run = self.state == State::Run
                && self.state_duration >= 1.5
                && self.social.is_none()
                && !self.chase
                && !self.auto_pursuit
                && self.behavior_manual_lock <= 0.0
                && self.has_support(world);
            self.set_state(State::Idle, pause);
            if sustained_run {
                // Animate the existing pause. Don't add a lock, a second pause
                // or an extra RNG draw, even at maximum activity.
                self.post_run_until = self.time + 0.75;
            }
            return;
        }

        if self.state == State::Chase || (self.chase && !self.is_airborne()) {
            self.update_chase(dt, world);
            return;
        }

        if self.state == State::Fall || self.state == State::Jump || self.state == State::Thrown {
            if self.state == State::Jump && self.chase && self.skin == Skin::Claude {
                self.try_catch_cursor(world);
                if self.state == State::Hold {
                    return;
                }
            }
            // A drag can release the pet below the desktop, where the normal
            // floor-crossing test cannot catch it (old_y is already past it).
            // Recover to the nearest remaining monitor's floor before applying
            // gravity so it cannot fall forever after a monitor change either.
            let floor = self.floor_y(world);
            if self.pos.y > floor {
                if matches!(self.social_motion, Some(SocialMotion::Leap { .. })) {
                    self.social_motion = None;
                    self.social = None;
                }
                self.pos.y = floor;
                self.vel.y = 0.0;
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                self.clamp_to_area(world);
                if self.dizzy_next {
                    self.vel.x *= 0.6;
                    self.enter_dizzy();
                } else {
                    self.set_state(State::Land, 0.55);
                }
                return;
            }
            let old = self.pos;
            self.vel.y = (self.vel.y + GRAVITY * dt).clamp(-2050.0, 2200.0);
            self.pos.x += self.vel.x * dt;
            self.pos.y += self.vel.y * dt;
            if self.state == State::Thrown {
                self.bounce_from_screen_wall(world);
            } else {
                self.clamp_to_area(world);
            }
            self.screen_ceiling(old, world);
            if let Some(SocialMotion::Leap { target, owner_id }) = self.social_motion {
                if self.vel.y >= 0.0
                    && old.y <= target.y
                    && self.pos.y >= target.y
                    && (self.pos.x - target.x).abs() <= BODY_HALF_WIDTH + 8.0
                    && (self.pos.y - target.y).abs() <= 80.0
                {
                    self.pos = target;
                    self.vel = Vec2::default();
                    self.social_motion = Some(SocialMotion::Perch { target, owner_id });
                    self.state = State::Social;
                    self.state_time = 0.0;
                    return;
                }
            }
            if self.vel.y >= 0.0 {
                let ordinary = self.find_landing(old.y, world);
                let ui = world
                    .ui_surfaces
                    .iter()
                    .filter(|s| {
                        old.y <= s.rect.y + 2.0
                            && !s.rect.contains(world.cursor)
                            && self.pos.y >= s.rect.y
                            && self.pos.x - BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0)
                                >= s.rect.x
                            && self.pos.x + BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0)
                                <= s.rect.right()
                            && world
                                .windows
                                .iter()
                                .find(|w| w.id == s.owner)
                                .is_some_and(|w| s.rect.y - w.rect.y >= self.head_clearance())
                    })
                    .min_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
                let ui = ui.filter(|s| ordinary.is_none_or(|(y, _)| s.rect.y < y));
                let landing = ui.map(|s| (s.rect.y, None)).or(ordinary);
                if let Some((ground_y, surface)) = landing {
                    self.ui_surface = ui.cloned();
                    if matches!(self.social_motion, Some(SocialMotion::Leap { .. })) {
                        self.social_motion = None;
                        self.social = None;
                    }
                    self.pos.y = ground_y;
                    self.surface = surface;
                    self.surface_id = surface.and_then(|i| world.windows.get(i).map(|w| w.id));
                    self.surface_prev = surface.and_then(|i| world.windows.get(i).map(|w| w.rect));
                    let impact = self.vel.y;
                    // A knock-back may spend a bounce or begin recovering here.
                    let consumed = self.tumble_landing(impact);
                    if consumed {
                        self.squash = self.squash.max(0.5);
                    } else if impact > 1_300.0 && self.state != State::Jump {
                        let thrown = self.state == State::Thrown;
                        self.vel.y = -impact * 0.35;
                        self.vel.x *= 0.6;
                        self.squash = 0.45;
                        self.surface = None;
                        self.surface_id = None;
                        self.surface_prev = None;
                        self.ui_surface = None;
                        self.set_state(State::Thrown, 0.0);
                        if thrown {
                            // A hard thrown landing rolls over its leading edge.
                            let direction = if self.vel.x.abs() > 1.0 {
                                self.vel.x
                            } else {
                                self.facing
                            };
                            self.start_tumble(
                                Knock {
                                    direction,
                                    strength: impact * 0.5,
                                },
                                false,
                                false,
                            );
                        }
                    } else {
                        self.vel.y = 0.0;
                        self.vel.x *= 0.7;
                        // Visual compression follows the speed of this
                        // contact. A small step down is not a full jump's
                        // landing; state, support and friction are unchanged.
                        self.squash = (impact / 900.0).clamp(0.10, 0.85);
                        self.set_state(State::Land, 0.55);
                    }
                    if self.vel.y < 0.0 {
                        self.rig_bounce(ground_y);
                    }
                }
            }
            self.facing = if self.vel.x < -1.0 {
                -1.0
            } else if self.vel.x > 1.0 {
                1.0
            } else {
                self.facing
            };
            return;
        }

        if self.ui_surface.is_some() {
            // Position follows the validated UI surface in update_ui_surface.
        } else if let Some(i) = self.current_surface_index(world) {
            self.surface = Some(i);
            self.follow_surface(i, world);
        } else {
            let floor = self.floor_y(world);
            if self.pos.y < floor - 2.0
                && !matches!(self.state, State::Idle | State::Sit | State::Sleep)
            {
                self.set_state(State::Fall, 0.0);
                self.surface = None;
                self.vel.y = self.vel.y.max(0.0);
                return;
            }
            // Idle floor support is positional, not a one-time crossing test:
            // the taskbar can resize the work area while the pet is standing.
            self.pos.y = floor;
        }
        if self.state == State::Walk || self.state == State::Run {
            if self.has_zones(world)
                && self.social.is_none()
                && self.social_motion.is_none()
                && self.behavior_manual_lock <= 0.0
            {
                let way = self
                    .behavior_velocity
                    .filter(|_| self.state == State::Walk && self.behavior_velocity_ttl > 0.0)
                    .unwrap_or(self.facing);
                // Stop at the edge of the zone or the stage, not inside it.
                if self.typing_ahead(world, way, 2.0) {
                    self.vel.x = 0.0;
                    self.behavior_velocity = None;
                    self.behavior_velocity_ttl = 0.0;
                    self.set_state(State::Idle, 2.0);
                    return;
                }
            }
            if self.state == State::Walk {
                // Support and contacts still run. Only pause this walk's own
                // horizontal step; never queue an action to resume later.
                if self.yield_time > 0.0 {
                    self.vel.x = 0.0;
                    return;
                }
                if let Some(vx) = self
                    .behavior_velocity
                    .filter(|_| self.behavior_velocity_ttl > 0.0)
                {
                    self.pos.x += vx * dt;
                    self.facing = if vx.abs() > 2.0 {
                        vx.signum()
                    } else {
                        self.facing
                    };
                    if !self.platform_under(self.pos.x, world) {
                        self.vel.x = self.facing * self.speed();
                        self.vel.y = 20.0;
                        self.surface = None;
                        self.set_state(State::Fall, 0.0);
                    } else {
                        self.vel.x = 0.0;
                        if vx.abs() < 2.0 {
                            self.set_state(State::Idle, 0.0);
                        }
                    }
                    self.clamp_to_area(world);
                    return;
                }
            }
            let cue_speed = match self.social_motion {
                Some(SocialMotion::Run { speed, .. }) if speed.is_finite() => {
                    speed.clamp(0.0, 280.0)
                }
                _ => self.speed(),
            };
            self.pos.x += self.facing * cue_speed * dt;
            if !self.platform_under(self.pos.x, world) {
                self.vel.x = self.facing * self.speed();
                self.vel.y = 20.0;
                self.surface = None;
                self.set_state(State::Fall, 0.0);
            } else {
                self.vel.x = 0.0;
                if self.social_motion.is_none()
                    && self.state_duration <= 0.0
                    && self.random_chance(dt * 0.12)
                {
                    self.set_state(State::Idle, 0.0);
                }
            }
        } else if self.state == State::Idle {
            if self.turn_inwards_at.is_some_and(|at| self.time >= at) {
                self.turn_inwards();
            }
            if self.behavior_manual_lock > 0.0
                || self.behavior_velocity_ttl > 0.0
                || self.social_motion.is_some()
            {
                // A settled spacing hold (steering at zero) keeps friends from
                // wandering into each other, but must not starve exploration
                // of reachable windows for as long as they stand together.
                let settled = self.behavior_manual_lock <= 0.0
                    && self.social_motion.is_none()
                    && self.behavior_velocity.is_some_and(|v| v.abs() <= 3.0)
                    && !world.windows.is_empty();
                if settled
                    && self.random_chance(
                        dt * 0.16 * self.activity_intensity.min(100) as f64 / 50.0
                            * self.frequencies.exploration as f64
                            / 50.0,
                    )
                    && self.try_start_exploration(world)
                {
                    return;
                }
                self.clamp_to_area(world);
                return;
            }
            // Still in the zone because there is no way out: stay as it is.
            if self.covers_typing(world) {
                self.clamp_to_area(world);
                return;
            }
            let scheduled_decision = self.state_duration > 0.0
                && self.activity_intensity > 0
                && self.frequencies.wandering > 0
                && self.social_motion.is_none()
                && self.behavior_velocity_ttl <= 0.0;
            if scheduled_decision && self.state_time < self.state_duration {
                self.clamp_to_area(world);
                return;
            }
            let decision_due = scheduled_decision
                || (self.frequencies.wandering > 0
                    && self.random_chance(
                        dt * 0.16 * self.activity_intensity.min(100) as f64 / 50.0
                            * self.frequencies.wandering as f64
                            / 50.0,
                    ));
            let explore_due =
                if self.frequencies.wandering == 50 && self.frequencies.exploration == 50 {
                    decision_due
                } else {
                    self.frequencies.exploration > 0
                        && self.random_chance(
                            dt * 0.16 * self.activity_intensity.min(100) as f64 / 50.0
                                * self.frequencies.exploration as f64
                                / 50.0,
                        )
                };
            if explore_due && self.try_start_exploration(world) {
                return;
            }
            if decision_due {
                self.turn_inwards();
                if scheduled_decision {
                    self.facing = if self.random() < 0.5 { -1.0 } else { 1.0 };
                }
                let choice = self.random();
                if choice < 0.12 && self.satisfaction >= 30.0 && self.auto_activities {
                    self.set_state(State::Dance, 2.6);
                    self.speak(SpeechEvent::Dance, 2.0);
                } else if choice < 0.22 && self.satisfaction >= 30.0 && self.auto_activities {
                    self.set_state(State::LookAround, 1.8);
                } else if choice < 0.42 {
                    let sit_duration = 4.0 + self.random() * 5.0;
                    self.set_state(State::Sit, sit_duration);
                } else {
                    self.facing *= -1.0;
                    // Set off the other way rather than into the typing zone.
                    if self.facing_typing(world) {
                        self.facing *= -1.0;
                    }
                    let hop = Vec2::new(self.pos.x + self.facing * 60.0, self.pos.y);
                    if choice > 0.86 && !self.sweeps_typing(world, hop, 90.0) {
                        self.vel = Vec2::new(self.facing * 90.0, -620.0);
                        self.squash = 0.25;
                        self.set_state(State::Jump, 0.0);
                        return;
                    }
                    let (state, duration) = if choice > 0.67 {
                        (State::Run, 1.0 + self.random() * 1.5)
                    } else {
                        (State::Walk, 3.0 + self.random() * 5.0)
                    };
                    self.set_state(state, duration);
                }
            }
        }
        self.clamp_to_area(world);
    }

    fn find_landing(&self, old_y: f64, world: &World) -> Option<(f64, Option<usize>)> {
        let mut best: Option<(f64, Option<usize>)> = None;
        // Windows are ordered bottom-to-top. Iterate in reverse so the topmost
        // visible candidate wins at equal height.
        for i in (0..world.windows.len()).rev() {
            let w = &world.windows[i];
            let icon = w.is_desktop_icon && w.rect.w >= 10.0 && w.rect.h >= 10.0;
            if !valid_rect(w.rect) || (!icon && (w.rect.w < 40.0 || w.rect.h < 30.0)) {
                continue;
            }
            let y = w.rect.y;
            // An icon holds the pet only where it would be looked for afterwards.
            let probe = if icon {
                icon_probe(w.rect, Vec2::new(self.pos.x, y))
            } else {
                Vec2::new(self.pos.x, y - 1.0)
            };
            if old_y <= y + 2.0
                && self.pos.y >= y
                && self.overlaps_x(w.rect)
                && !covered(world, probe, i)
                && best.is_none_or(|b| y < b.0)
            {
                best = Some((y, Some(i)));
            }
        }
        let floor = self.floor_y(world);
        if old_y <= floor && self.pos.y >= floor && best.is_none_or(|b| floor <= b.0) {
            best = Some((floor, None));
        }
        best
    }

    fn update_floor_motion(&mut self, dt: f64, world: &World) {
        self.floor_bounce_cooldown = (self.floor_bounce_cooldown - dt).max(0.0);
        let area = world.area_at(self.pos);
        let previous = self.previous_floor_area.replace(area);
        let Some(old) = previous else {
            return;
        };
        let rise = old.bottom() - area.bottom();
        let same_monitor = (old.x - area.x).abs() < 0.5
            && (old.y - area.y).abs() < 0.5
            && (old.w - area.w).abs() < 0.5;
        if !same_monitor
            || !area.is_valid()
            || rise.abs() > 160.0
            || self.dragging
            || self.release_pending
            || self.surface.is_some()
            || self.surface_id.is_some()
            || self.social.is_some()
            || self.social_motion.is_some()
        {
            return;
        }
        // An animated bar may rise through several snapshots. Keep the upward
        // velocity when it catches the feet, rather than relaunching every tick.
        if rise > 0.0
            && self.floor_bounce_cooldown > 0.0
            && self.state == State::Jump
            && self.vel.y < 0.0
            && self.pos.y > area.bottom()
        {
            self.pos.y = area.bottom();
            return;
        }
        if rise.abs() < 0.5
            || (self.pos.y - old.bottom()).abs() > 3.0
            || self.floor_bounce_cooldown > 0.0
            || self.activity.is_some()
            || self.chase
            || !matches!(
                self.state,
                State::Idle
                    | State::Walk
                    | State::Run
                    | State::Sit
                    | State::Happy
                    | State::LookAround
            )
        {
            return;
        }
        // A pet told to sit does so again after the landing.
        self.pending_ground = self.pending_ground.or(self.told_to_rest());
        if rise > 0.0 {
            self.pos.y = area.bottom();
            let bounce_height = 24.0 * self.display_scale.clamp(0.5, 3.0);
            self.vel.y = -(2.0 * GRAVITY * bounce_height).sqrt();
            self.squash = 0.3;
            self.floor_bounce_cooldown = 0.8;
            self.set_state(State::Jump, 0.0);
        } else {
            // When the bar retracts, gravity takes over from the old height.
            self.vel.y = 0.0;
            self.set_state(State::Fall, 0.0);
        }
    }

    fn floor_y(&self, world: &World) -> f64 {
        // area_at also chooses the nearest valid monitor when a work-area
        // resize temporarily puts the pet just outside its previous bounds.
        let a = world.area_at(self.pos);
        if valid_rect(a) {
            a.bottom()
        } else {
            1040.0
        }
    }

    /// A pet that keeps still on the floor goes where the floor goes: a monitor
    /// may be unplugged or change its size. One on a window or a button stays.
    fn stays_on_floor(&mut self, world: &World) {
        if self.is_airborne()
            || self.ui_surface.is_some()
            || self.current_surface_index(world).is_some()
        {
            return;
        }
        self.pos.y = self.floor_y(world);
        self.clamp_to_area(world);
    }

    fn overlaps_x(&self, r: Rect) -> bool {
        let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0);
        self.pos.x + half > r.x && self.pos.x - half < r.right()
    }

    fn platform_under(&self, x: f64, world: &World) -> bool {
        let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0);
        if let Some(s) = &self.ui_surface {
            return x + half > s.rect.x && x - half < s.rect.right();
        }
        if let Some(i) = self.current_surface_index(world) {
            return world.windows.get(i).is_some_and(|w| {
                valid_rect(w.rect) && x + half > w.rect.x && x - half < w.rect.right()
            });
        }
        x >= world.area_at(self.pos).x - half && x <= world.area_at(self.pos).right() + half
    }

    /// Under a pet that is told to rest a window may shrink or slip away as well
    /// as close: it rests again after the landing.
    fn follow_surface(&mut self, index: usize, world: &World) {
        let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0);
        if let Some(w) = world.windows.get(index) {
            if valid_rect(w.rect)
                && self.pos.x >= w.rect.x - half
                && self.pos.x <= w.rect.right() + half
            {
                self.pos.y = w.rect.y;
                self.surface_prev = Some(w.rect);
            } else {
                self.pending_ground = self.pending_ground.or(self.told_to_rest());
                self.surface = None;
                self.surface_prev = None;
                self.set_state(State::Fall, 0.0);
            }
        } else {
            self.pending_ground = self.pending_ground.or(self.told_to_rest());
            self.surface = None;
            self.surface_prev = None;
            self.set_state(State::Fall, 0.0);
        }
    }

    fn update_ui_surface(&mut self, world: &World) {
        let Some(old) = self.ui_surface.take() else {
            return;
        };
        if self.dragging || self.is_airborne() {
            return;
        }
        let current = world
            .ui_surfaces
            .iter()
            .find(|s| s.owner == old.owner && s.id == old.id);
        if let Some(current) = current {
            let dx = current.rect.x - old.rect.x;
            let dy = current.rect.y - old.rect.y;
            let half = BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0);
            let next_x = self.pos.x + dx;
            if dx.abs() <= 20.0
                && dy.abs() <= 20.0
                && current.rect.is_valid()
                && next_x - half >= current.rect.x
                && next_x + half <= current.rect.right()
            {
                self.pos.x += dx;
                self.pos.y += dy;
                self.rig_carry(dx, dy);
                self.ui_surface = Some(current.clone());
                self.yield_ui_surface_to_cursor(world);
                return;
            }
        }
        self.detach_lost_support();
    }

    fn yield_ui_surface_to_cursor(&mut self, world: &World) {
        let Some(surface) = self.ui_surface.as_ref() else {
            return;
        };
        if !surface.rect.contains(world.cursor)
            || self.behavior_manual_lock > 0.0
            || self.dragging
            || self.chase
            || self.social.is_some()
            || self.activity.is_some()
            || !matches!(
                self.state,
                State::Idle
                    | State::Walk
                    | State::Run
                    | State::Sit
                    | State::LookAround
                    | State::Land
            )
        {
            return;
        }
        let scale = self.display_scale.clamp(0.5, 3.0);
        let area = world.area_at(self.pos);
        let half = BODY_HALF_WIDTH * scale;
        let preferred = if world.cursor.x >= self.pos.x {
            -1.0
        } else {
            1.0
        };
        let fits = |direction: f64| {
            let x = if direction < 0.0 {
                surface.rect.x - half - 8.0 * scale
            } else {
                surface.rect.right() + half + 8.0 * scale
            };
            x >= area.x + half && x <= area.right() - half
        };
        let direction = if fits(preferred) || !fits(-preferred) {
            preferred
        } else {
            -preferred
        };
        let rise = (self.pos.y - area.y - self.head_clearance())
            .max(0.0)
            .min(70.0 * scale);
        self.ui_surface = None;
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.exploration_route = None;
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.facing = direction;
        self.vel = Vec2::new(direction * 220.0 * scale, -(2.0 * GRAVITY * rise).sqrt());
        self.explore_cooldown = self.explore_cooldown.max(8.0);
        self.set_state(if rise > 1.0 { State::Jump } else { State::Fall }, 0.0);
    }

    // A visual reaction only: the physics code still follows the window exactly.
    fn can_balance(&self) -> bool {
        self.state == State::Idle
            && self.auto_reactions
            && !self.quiet_mode
            && !self.dragging
            && !self.chase
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.sign_off.is_none()
            && !self.catching_breath()
            && self.surface.is_some()
            && self.ui_surface.is_none()
            && self
                .return_nod_started
                .is_none_or(|start| self.time - start >= 0.4)
    }

    /// One recovery beat on the sprite clock; no RNG or simulation motion.
    /// Direction is in desktop coordinates, independent of facing.
    pub(crate) fn balance_pose(&self) -> Option<(f64, u8, BalancePace)> {
        let cue = self.counterbalance?;
        if self.surface_id != Some(cue.window) || !self.can_balance() {
            return None;
        }
        let elapsed = self.time - cue.started;
        let ticks = cue.pace.ticks();
        if !(0.0..f64::from(ticks) / 12.0).contains(&elapsed) {
            return None;
        }
        let beat = ((elapsed * 12.0 + 1e-8).floor() as u8).min(ticks - 1);
        Some((cue.offset, beat, cue.pace))
    }

    /// The same reaction without the sprite clock: side, seconds since the
    /// shift, length.
    pub(crate) fn balance_cue(&self) -> Option<(f64, f64, f64, BalancePace)> {
        let (side, _, pace) = self.balance_pose()?;
        let elapsed = self.time - self.counterbalance?.started;
        Some((side, elapsed, f64::from(pace.ticks()) / 12.0, pace))
    }

    #[cfg(test)]
    fn balance_offset(&self) -> f64 {
        self.balance_pose()
            .map_or(0.0, |(direction, _, _)| direction)
    }

    /// A pose classifier only; the existing displacement and toss paths
    /// continue to use the previous physics rectangle below.
    fn sample_window_pace(&mut self, world: &World, index: usize) -> Option<BalancePace> {
        let window = &world.windows[index];
        let Some(at) = world.windows_sampled_at.filter(|_| !window.is_desktop_icon) else {
            self.window_motion_sample = None;
            return None;
        };
        let previous = self.window_motion_sample.filter(|s| s.id == window.id);
        if previous.is_some_and(|s| at <= s.at) {
            return None; // Physics may read a single snapshot many times.
        }
        let mut sample = WindowMotionSample {
            id: window.id,
            rect: window.rect,
            at,
            dx: 0.0,
        };
        let pace = previous.and_then(|prev| {
            let dt = at.duration_since(prev.at).as_secs_f64();
            if !(0.012..=0.160).contains(&dt)
                || window.rect.w != prev.rect.w
                || window.rect.h != prev.rect.h
            {
                return None;
            }
            let dx = window.rect.x - prev.rect.x;
            let distance = dx.abs();
            if distance < 1.0 || distance > 40.0 || (window.rect.y - prev.rect.y).abs() > distance {
                return None;
            }
            sample.dx = dx;
            // Small hops only count after two consecutive samples in one
            // direction. Alternating one-pixel wobble is not deliberate motion.
            if distance < 6.0 && (prev.dx == 0.0 || dx.signum() != prev.dx.signum()) {
                return None;
            }
            match distance / dt {
                v if v >= 700.0 => Some(BalancePace::Fast),
                v if v >= 240.0 => Some(BalancePace::Medium),
                v if v >= 28.0 => Some(BalancePace::Slow),
                _ => None,
            }
        });
        self.window_motion_sample = Some(sample);
        pace
    }

    fn update_window_motion(&mut self, world: &World) {
        if self.surface.is_none() {
            self.window_motion_sample = None;
            return;
        }
        let Some(i) = self.current_surface_index(world) else {
            self.detach_lost_support();
            return;
        };
        let Some(current) = world
            .windows
            .get(i)
            .filter(|w| valid_rect(w.rect))
            .map(|w| w.rect)
        else {
            self.detach_lost_support();
            return;
        };
        self.surface_id = Some(world.windows[i].id);
        if self.drop_support_if_hidden(i, world) {
            return;
        }
        let pace = self.sample_window_pace(world, i);
        if let Some(old) = self.surface_prev {
            let dx = current.x - old.x;
            let dy = current.y - old.y;
            if world.windows[i].is_desktop_icon && current != old {
                if icons_runtime::same_place(old, current) {
                    self.pos.y += dy;
                    self.rig_carry(0.0, dy);
                    self.surface_prev = Some(current);
                } else {
                    // Explorer moves an icon when the user lets go of it: at
                    // once, to anywhere. Nobody rides along with that.
                    self.loses_icon(world.windows[i].id);
                    self.detach_lost_support();
                }
                return;
            }
            if (self.state == State::Climb && !self.climb_front
                || (self.state == State::Ledge && self.corner_rollover))
                && !world.windows[i].is_desktop_icon
            {
                // Follow the *gripped edge*, not the top-left of a resizable
                // window. Release at our last position before a distant jump.
                let (travel, inside) = if self.facing < 0. {
                    (dx, current.x + 1.)
                } else {
                    (current.right() - old.right(), current.right() - 1.)
                };
                let scale = self.display_scale.clamp(0.5, 3.);
                let height = crate::exploration_climb::GRIP_REACH * scale;
                let grip_y = (self.pos.y + dy - height).max(current.y + 1.);
                let x = self.pos.x + travel;
                let area = world.area_at(Vec2::new(x, self.pos.y));
                if world.windows[i].fullscreen
                    || travel != 0.0 && !(area.x..=area.right()).contains(&x)
                    || dy > 0.0 && self.pos.y + dy > area.bottom()
                    || travel.abs() + dy.abs() > MAX_SUPPORT_STEP
                    || (grip_y > current.bottom()
                        && (!self.climbing_from_below || current.h < old.h))
                    || covered(
                        world,
                        Vec2::new(inside, grip_y.min(current.bottom() - 1.)),
                        i,
                    )
                    || (self.pos.y + dy - current.y <= CORNER_REACH * scale
                        && covered(world, Vec2::new(inside, current.y + 1.), i))
                {
                    self.detach_lost_support();
                    return;
                }
                self.pos.x += travel;
                self.pos.y += dy;
                if travel != 0.0 || dy != 0.0 {
                    self.climb_shaken = Some(self.time);
                }
                self.surface_prev = Some(current);
                return;
            }
            if dx.abs() > 0.01 || dy.abs() > 0.01 {
                let from = self.pos;
                self.pos.x += dx;
                self.pos.y += dy;
                // A window may leave the screen, its passenger does not: to
                // the side it stays where it is, and below it is the floor.
                self.clamp_to_area(world);
                let floor = self.floor_y(world);
                if from.y <= floor && self.pos.y > floor {
                    self.pos.y = floor;
                    self.rig_carry(self.pos.x - from.x, floor - from.y);
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.window_motion_sample = None;
                    return;
                }
                self.rig_carry(self.pos.x - from.x, dy);
                if (dx.abs() + dy.abs()) > MAX_SUPPORT_STEP {
                    // Preserve explicit rest across lost support, just as
                    // when the supporting window disappears.
                    self.detach_lost_support();
                    self.vel = Vec2::new(dx * 8.0, -180.0 - dy.abs() * 2.0);
                    self.set_state(State::Thrown, 0.0);
                } else {
                    if let Some(pace) = pace.filter(|_| {
                        dx != 0.0 && self.can_balance() && self.balance_pose().is_none()
                    }) {
                        self.counterbalance = Some(Counterbalance {
                            window: world.windows[i].id,
                            started: self.time,
                            offset: -dx.signum(),
                            pace,
                        });
                    }
                    self.surface_prev = Some(current);
                }
            }
        } else {
            self.surface_prev = Some(current);
        }
    }

    /// Desktop icons sit below every real window. When another window now
    /// covers the part of an occupied icon under Claude (for example after
    /// Alt+Tab), that support is no longer visible: drop only this support,
    /// keep the real position and horizontal speed, and let gravity find a
    /// visible landing. A manual sit or sleep resumes after landing. Exposed
    /// icons and ordinary window tops are left untouched.
    fn drop_support_if_hidden(&mut self, index: usize, world: &World) -> bool {
        let Some(w) = world.windows.get(index) else {
            return false;
        };
        if !w.is_desktop_icon || !valid_rect(w.rect) {
            return false;
        }
        if !covered(world, icon_probe(w.rect, self.pos), index) {
            return false;
        }
        self.detach_lost_support();
        true
    }

    /// The rest that has no end of its own.
    fn told_to_rest(&self) -> Option<State> {
        match self.state {
            State::Sleep if self.forced_sleep => Some(State::Sleep),
            State::Sit if self.state_duration <= 0.0 => Some(State::Sit),
            _ => None,
        }
    }

    fn detach_lost_support(&mut self) {
        self.placement_look = false;
        self.pending_ground = self.pending_ground.or(self.told_to_rest());
        self.exploration_route = None;
        self.target = None;
        self.peek_goal = None;
        self.social = None;
        self.social_motion = None;
        self.activity = None;
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.window_motion_sample = None;
        self.vel.y = self.vel.y.max(0.0);
        self.set_state(State::Fall, 0.0);
    }

    /// Local rim coordinates in pixels before display scaling, with a single
    /// marker for the naturally blended exit from the side profile.
    pub(crate) fn corner_grip(&self) -> Option<(f64, f64, f64)> {
        if self.climb_front || self.dragging || self.surface.is_none() {
            return None;
        }
        let rect = self.surface_prev?;
        let scale = self.display_scale.clamp(0.5, 3.);
        let edge = if self.facing < 0. {
            rect.x
        } else {
            rect.right()
        };
        let gap = (self.pos.y - rect.y) / scale;
        let distance = (self.pos.x - edge) * self.facing / scale;
        if self.state == State::Ledge && self.corner_rollover {
            let open = corner_ease((self.state_time - 0.15) / 0.27);
            Some((0., -distance, open))
        } else {
            (self.state == State::Climb
                && (0.0..=CORNER_REACH).contains(&gap)
                && (distance - BODY_HALF_WIDTH).abs() <= 1.)
                .then_some((gap, -distance, 0.))
        }
    }

    pub(crate) fn cancel_manual_climb(&mut self) {
        self.manual_climb = None;
    }

    fn attach_manual_climb(&mut self, goal: ManualClimb, index: usize) {
        self.ui_surface = None;
        self.surface = Some(index);
        self.surface_id = Some(goal.id);
        self.surface_prev = Some(goal.rect);
        self.facing = goal.side;
        self.pos.x = goal.grip(self.display_scale);
        self.set_state(State::Climb, 0.);
        // Extend the side down to the starting height only until the hands reach it.
        self.climbing_from_below = self.pos.y
            > goal.rect.bottom()
                + crate::exploration_climb::GRIP_REACH * self.display_scale.clamp(0.5, 3.);
    }

    fn advance_manual_climb(&mut self, goal: ManualClimb, dt: f64, world: &World) {
        if !self.has_support(world) {
            self.detach_lost_support();
            return;
        }
        let Some(index) = world.windows.iter().position(|w| {
            w.id == goal.id && w.rect == goal.rect && !w.fullscreen && !w.is_desktop_icon
        }) else {
            self.set_state(State::Idle, 0.);
            return;
        };
        self.behavior_manual_lock = self.behavior_manual_lock.max(0.2);
        let dx = goal.grip(self.display_scale) - self.pos.x;
        let speed = if self.state == State::Run {
            RUN_SPEED
        } else {
            WALK_SPEED
        };
        let next = self.pos.x + dx.clamp(-speed * dt, speed * dt);
        if !self.platform_under(next, world) {
            self.set_state(State::Idle, 0.);
            return;
        }
        if self.surface.is_none() && self.ui_surface.is_none() {
            // The next monitor may have its floor elsewhere: no step up a
            // wall, and down only by falling.
            let from = std::mem::replace(&mut self.pos.x, next);
            let down = self.floor_y(world) - self.pos.y;
            if down < -3.0 {
                self.pos.x = from;
                self.set_state(State::Idle, 0.);
                return;
            }
            if down > 3.0 {
                self.detach_lost_support();
                return;
            }
            self.pos.y += down;
        }
        self.pos.x = next;
        if dx.abs() <= speed * dt {
            self.attach_manual_climb(goal, index);
        }
    }

    fn update_climb(&mut self, dt: f64, world: &World) {
        let Some(i) = self.current_surface_index(world) else {
            self.detach_lost_support();
            return;
        };
        let Some(w) = world.windows.get(i).filter(|w| valid_rect(w.rect)) else {
            self.detach_lost_support();
            return;
        };
        let side = if self.facing < 0.0 {
            w.rect.x
        } else {
            w.rect.right()
        };
        self.pos.x = if self.climb_front {
            w.rect.x + w.rect.w * self.climb_face_fraction
        } else {
            side + self.facing * BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0)
        };
        let corner = !self.climb_front && !w.is_desktop_icon;
        let scale = self.display_scale.clamp(0.5, 3.0);
        let gap = (self.pos.y - w.rect.y) / scale;
        self.surface = Some(i);
        if self.hangs_still(w.rect, world) {
            // Not yet.
        } else if let Some(finish) = self.climb_finish() {
            self.rise_to_rim(finish, w.rect);
        } else {
            // A rim below the reach of raised hands is not swung over: there
            // the pet just steps up, at a speed that fits its size.
            let low = corner && gap < GRIP;
            let speed = if low { 65. * scale } else { 65. };
            self.pos.y -= speed * dt;
            let past = (GRIP * scale - (self.pos.y - w.rect.y)) / speed;
            if corner && !low && past > 0.0 {
                let room = (w.rect.y - world.area_at(self.pos).y) / scale;
                let finish = self.take_rim(past, room);
                self.rise_to_rim(finish, w.rect);
            } else if self.pos.y <= w.rect.y {
                self.pos.y = w.rect.y;
                self.set_state(
                    State::Ledge,
                    if corner { CORNER_ROLLOVER_TIME } else { 0.45 },
                );
                self.corner_rollover = corner;
            }
        }
        // Hands can grip a window whose bottom is slightly above the floor.
        // Keep the feet at their physical height instead of snapping them up.
        if self.pos.y <= w.rect.bottom() + crate::exploration_climb::GRIP_REACH * scale {
            self.climbing_from_below = false;
        } else if !self.climbing_from_below {
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.set_state(State::Fall, 0.0);
        }
    }

    pub(crate) fn has_exploration_route(&self) -> bool {
        self.exploration_route.is_some()
    }

    fn update_chase(&mut self, dt: f64, world: &World) {
        if !valid_vec(world.cursor) {
            if self.auto_pursuit {
                self.finish_cursor_game();
            }
            return;
        }
        let dx = world.cursor.x - self.pos.x;
        if self.auto_pursuit {
            self.auto_pursuit_time = (self.auto_pursuit_time - dt).max(0.0);
            let area = world.area_at(self.pos);
            if distance(world.cursor, self.last_cursor) <= 32.0 * dt {
                self.pursuit_stationary += dt;
            } else {
                self.pursuit_stationary = 0.0;
            }
            let reachable = valid_rect(area)
                && world.cursor.y >= area.y
                && world.cursor.y <= area.bottom()
                && world.cursor.x >= area.x
                && world.cursor.x <= area.right();
            let radius = 34.0 * self.display_scale.clamp(0.75, 3.0);
            if !reachable
                || distance(world.cursor, self.pos) > 480.0
                || self.cursor_play_remaining <= 0.0
                || self.frequencies.cursor == 0
                || self.activity_intensity == 0
            {
                self.finish_cursor_game();
                return;
            }
            if self.auto_pursuit_time <= 0.0 || self.pursuit_stationary >= 0.75 || dx.abs() < radius
            {
                self.finish_cursor_run();
                return;
            }
            self.facing = if dx < 0.0 { -1.0 } else { 1.0 };
            if self.typing_ahead(world, self.facing, RUN_SPEED * dt) {
                self.finish_cursor_game();
                return;
            }
            if !self.platform_under(self.pos.x + self.facing * RUN_SPEED * dt, world) {
                self.cancel_auto_pursuit();
                self.set_state(State::Idle, 0.0);
                return;
            }
            self.pos.x += self.facing * RUN_SPEED * dt;
            self.clamp_to_area(world);
            self.set_state(State::Chase, 0.0);
            return;
        }
        if self.skin == Skin::Claude && self.try_catch_cursor(world) {
            return;
        }
        // Hop toward a cursor that is well above us. The grounded check and
        // cooldown keep the chase from repeatedly launching in midair.
        let above_grip = self.pos.y - self.grip_height() - world.cursor.y;
        if self.cooldown <= 0.0 && self.has_support(world) && above_grip > 40.0 {
            let rise = above_grip.clamp(45.0, 650.0);
            let launch = (2.0 * GRAVITY * rise).sqrt();
            self.vel = Vec2::new((dx * GRAVITY / launch).clamp(-320.0, 320.0), -launch);
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.cooldown = 1.25;
            self.squash = 0.25;
            self.set_state(State::Jump, 0.0);
            return;
        }
        let speed = RUN_SPEED * self.skin_speed();
        let start = self.pos.x;
        if dx.abs() > 1.0 {
            self.facing = dx.signum();
            self.pos.x += dx.clamp(-speed * dt, speed * dt);
            self.clamp_to_area(world);
        }
        if !self.has_support(world) {
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.vel = Vec2::new(self.facing * speed, 20.0);
            self.set_state(State::Fall, 0.0);
        } else if self.pos.x == start {
            // Keep watching the pointer without running in place or rapidly
            // flipping direction under an unreachable stationary cursor.
            self.set_state(State::Idle, 0.0);
        } else {
            self.set_state(State::Chase, 0.0);
        }
    }

    fn grip_height(&self) -> f64 {
        CURSOR_HOLD_DY * self.display_scale.clamp(0.75, 3.0)
    }

    /// Unscaled vector from the body anchor to the actual captured hotspot.
    /// The gallery's posed Hold has no real pointer and uses the rest offset.
    fn cursor_hold_point(&self) -> Vec2 {
        if self.hold_offset.is_some() {
            let scale = self.display_scale.clamp(0.75, 3.0);
            Vec2::new(
                (self.last_cursor.x - self.pos.x) / scale,
                (self.last_cursor.y - self.pos.y) / scale,
            )
        } else {
            Vec2::new(0.0, -CURSOR_HOLD_DY)
        }
    }

    /// Only the Hold state owns the cursor. The surrounding poses never
    /// move the body, claim the pointer, or prolong a physical release.
    pub(crate) fn cursor_arm_pose(&self) -> Option<(Vec2, f64, bool)> {
        if self.dragging {
            return None;
        }
        match self.state {
            State::Hold => Some((self.cursor_hold_point(), 1.0, true)),
            State::Jump if self.chase => {
                let cursor = self.cursor_air_aim?;
                let scale = self.display_scale.clamp(0.75, 3.0);
                let point = Vec2::new(
                    (cursor.x - self.pos.x) / scale,
                    (cursor.y - self.pos.y) / scale,
                );
                let distance = point.x.hypot(point.y + CURSOR_HOLD_DY);
                let toward = corner_ease((85.0 - distance) / 32.0);
                (toward > 0.0 && point.y < -37.0).then_some((point, toward, false))
            }
            State::Fall if self.state_time < CURSOR_RELEASE_POSE => {
                let point = self.cursor_release_point?;
                let reach = 1.0 - corner_ease(self.state_time / CURSOR_RELEASE_POSE);
                Some((point, reach, false))
            }
            _ => None,
        }
    }

    fn track_hold(&mut self, world: &World, dt: f64) {
        let cursor = world.cursor;
        if valid_vec(cursor) {
            let offset = self.hold_offset.unwrap_or_default();
            let time = (self.state_time / CURSOR_HOLD_SETTLE).clamp(0.0, 1.0);
            let remaining = (1.0 - time).powi(2) * (1.0 + 2.0 * time);
            // Follow actual pointer movement immediately. Ease only the
            // body-to-pointer distance acquired on the contact tick.
            self.pos = Vec2::new(
                cursor.x + offset.x * remaining,
                cursor.y + self.grip_height() + offset.y * remaining,
            );
        } else {
            return;
        }
        let delta = Vec2::new(cursor.x - self.last_cursor.x, cursor.y - self.last_cursor.y);
        self.last_cursor = cursor;
        // Record when the pointer moved, not every step: between host
        // samples the pointer only looks still.
        if self.hold_trail.back().is_none_or(|(_, p)| *p != cursor) {
            self.hold_trail.push_back((self.time, cursor));
        }
        while self
            .hold_trail
            .get(1)
            .is_some_and(|(t, _)| self.time - *t >= HOLD_FLICK_WINDOW)
        {
            self.hold_trail.pop_front();
        }
        if self.shake.follow(self.time, cursor) >= SHAKE_HITS {
            self.surface = None;
            self.cancel_auto_pursuit();
            let (delta, elapsed) = match self.hold_trail.front() {
                Some(&(at, from)) if self.time - at > dt => (
                    Vec2::new(cursor.x - from.x, cursor.y - from.y),
                    self.time - at,
                ),
                _ => (delta, dt.max(1.0 / 1000.0)),
            };
            self.vel = Vec2::new(
                (delta.x / elapsed).clamp(-1800.0, 1800.0),
                (delta.y / elapsed).clamp(-1800.0, 1800.0),
            );
            self.shake = Shake::default();
            self.hold_trail.clear();
            self.grab_cooldown = 1.0;
            self.set_state(State::Thrown, 0.0);
            self.speak(SpeechEvent::Falling, 1.5);
        } else if dt > 0.0 {
            self.state = State::Hold;
        }
    }

    fn update_idle_sleep(&mut self, world: &World) {
        const SETTLE_TIME: f64 = 0.65;
        if self.settling_to_sleep
            && (self.state != State::Sit
                || world.idle_seconds < IDLE_SLEEP
                || self.has_something_on(world))
        {
            self.settling_to_sleep = false;
            if self.state == State::Sit {
                self.set_state(State::Idle, 0.0);
            }
        }
        // Wait for a natural break. In particular, replacing Land here
        // would strand a scene requested while the pet was airborne.
        if !self.forced_sleep
            && world.idle_seconds >= IDLE_SLEEP
            && !self.has_something_on(world)
            && !self.dragging
            && self.pending_ground.is_none()
            && self.social.is_none()
            && self.social_motion.is_none()
            && !self.has_exploration_route()
            && matches!(
                self.state,
                State::Idle | State::Walk | State::Run | State::Sit | State::Chase
            )
            && self.has_support(world)
        {
            if matches!(self.state, State::Walk | State::Run | State::Chase) {
                if self.behavior_manual_lock > 0.0 {
                    return;
                }
                self.cancel_auto_pursuit();
                self.vel = Vec2::default();
                self.set_state(State::Sit, SETTLE_TIME);
                self.settling_to_sleep = true;
                return;
            }
            if self.settling_to_sleep && self.state_time < SETTLE_TIME {
                return;
            }
            self.settling_to_sleep = false;
            self.cancel_auto_pursuit();
            self.vel = Vec2::default();
            self.set_state(State::Sleep, 0.0);
        }
    }

    fn begin_activity(&mut self, id: ActivityId) {
        // A manual replay counts once. Cancelled requests in mid-air don't
        // displace activities the user actually saw.
        let end = self
            .recent_activities
            .iter()
            .position(|&v| v == Some(id))
            .unwrap_or(self.recent_activities.len() - 1);
        self.recent_activities[..=end].rotate_right(1);
        self.recent_activities[0] = Some(id);
        self.activity = Some(id);
        let duration = id.spec().duration;
        self.set_state(State::Activity, duration);
        // Words about what it did before do not belong to this scene.
        self.hush();
        self.scene_line = None;
        if self.dialogue.allow_frequency(self.frequencies.speech) {
            let line = self.dialogue.scene_line(id, self.time);
            self.scene_line = line.map(|line| (id, line));
        }
    }

    /// A scene for a user who wants to see one: none of the last few.
    pub fn surprise(&mut self) -> ActivityId {
        self.next_activity()
    }

    fn next_activity(&mut self) -> ActivityId {
        let roll = self.random();
        let previous_group = self.recent_activities[0].map(|id| id.spec().group);
        let mut available = activities::visible().filter(|spec| {
            Some(spec.group) != previous_group && !self.recent_activities.contains(&Some(spec.id))
        });
        let index = (roll * available.clone().count() as f64) as usize;
        available.nth(index).unwrap_or(&CATALOG[0]).id
    }

    fn pick_idle_gesture(&mut self, roll: f64) -> usize {
        // Laptop, stretch, look around. Steady, bouncy, thoughtful, curious.
        let mut weights = [[3, 3, 3], [1, 5, 2], [5, 2, 1], [1, 2, 5]][self.motion_profile()];
        if let Some(previous) = self.last_idle_gesture {
            weights[previous] = 0;
        }
        let mut target = (roll * f64::from(weights.iter().sum::<i32>())) as i32;
        let selected = weights
            .iter()
            .position(|&weight| {
                target -= weight;
                target < 0
            })
            .unwrap_or_else(|| weights.iter().rposition(|&weight| weight > 0).unwrap());
        self.last_idle_gesture = Some(selected);
        selected
    }

    pub(crate) fn catching_breath(&self) -> bool {
        self.time < self.post_run_until
            && self.state == State::Idle
            && self.social.is_none()
            && self.social_motion.is_none()
            && !self.dragging
            && !self.chase
            && self.behavior_manual_lock <= 0.0
    }

    fn update_idle_animation(&mut self, dt: f64, world: &World) {
        if self.ends_errand(world) || self.ends_edge_errand(world) {
            return;
        }
        if self.state != State::Idle
            || !self.auto_activities
            || self.behavior_manual_lock > 0.0
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.has_exploration_route()
            || self.dragging
            || self.chase
            || self.cursor_play_runs_left > 0
            || self.keeping_clear(world)
            || !self.has_support(world)
        {
            return;
        }
        if self.plays_with_computer(dt, world)
            || self.plays_with_icon(dt, world)
            || self.plays_with_edge(dt, world)
            || self.plays_with_window(dt, world)
        {
            return;
        }
        if self.auto_activity_cooldown <= 0.0
            && self.random_chance(dt * 0.1 * self.activity_intensity.min(100) as f64 / 50.0)
        {
            self.turn_inwards();
            let id = self.next_activity();
            self.auto_activity_cooldown = 20.0 + self.random() * 15.0;
            self.has_idea(id, world);
            return;
        }
        if !self.random_chance(dt * 0.01 * self.activity_intensity.min(100) as f64 / 50.0) {
            return;
        }
        self.turn_inwards();
        self.small_gesture();
    }

    fn small_gesture(&mut self) {
        let roll = self.random();
        match self.pick_idle_gesture(roll) {
            0 => {
                self.set_state(State::Laptop, 10.0);
                self.speak(SpeechEvent::Laptop, 2.0);
            }
            1 => {
                self.set_state(State::Stretch, 2.5);
                self.speak(SpeechEvent::Stretch, 2.0);
            }
            _ => {
                self.set_state(State::LookAround, 2.0);
                self.speak(SpeechEvent::LookAround, 2.0);
            }
        }
    }

    fn current_surface_index(&self, world: &World) -> Option<usize> {
        let index = self.surface?;
        if let Some(id) = self.surface_id {
            world.windows.iter().position(|w| w.id == id)
        } else {
            world.windows.get(index).map(|_| index)
        }
    }

    /// The user has told it what to do, and it does that.
    pub(crate) fn has_orders(&self) -> bool {
        self.ordered == Some(self.state)
    }

    /// On its way to a window that the user has chosen.
    pub(crate) fn climbs_on_request(&self) -> bool {
        self.manual_climb.is_some()
    }

    pub(crate) fn is_airborne(&self) -> bool {
        matches!(self.state, State::Fall | State::Jump | State::Thrown)
    }

    fn head_clearance(&self) -> f64 {
        55.0 * self.display_scale.clamp(0.5, 3.0) + 8.0
    }

    fn has_support(&self, world: &World) -> bool {
        if let Some(s) = &self.ui_surface {
            return (self.pos.y - s.rect.y).abs() <= 3.0
                && self.overlaps_x(s.rect)
                && world
                    .ui_surfaces
                    .iter()
                    .any(|v| v.owner == s.owner && v.id == s.id);
        }
        if let Some(i) = self.current_surface_index(world) {
            return world.windows.get(i).is_some_and(|w| {
                valid_rect(w.rect)
                    && (self.pos.y - w.rect.y).abs() <= 3.0
                    && self.overlaps_x(w.rect)
            });
        }
        (self.pos.y - self.floor_y(world)).abs() <= 3.0
    }

    /// Jumped off a finished tower that is still coming down.
    /// Onto somebody's head, or somebody onto its own.
    pub(crate) fn stand_in_tower(&mut self, on_a_head: bool) {
        self.placement_look = false;
        if on_a_head {
            self.reset_tumble();
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.ui_surface = None;
        }
        // The coordinator ends it.
        self.set_state(State::Social, 3600.0);
    }

    /// Out of a tower that the user has built: over the edge, if nobody has
    /// taken it away.
    pub(crate) fn leave_tower(&mut self, direction: f64) {
        if self
            .social
            .is_some_and(|s| s.kind == crate::social::SocialKind::Tower)
        {
            self.social = None;
        }
        if matches!(self.social_motion, Some(SocialMotion::Perch { .. })) {
            self.social_motion = None;
        }
        self.stacked = false;
        if !self.dragging && self.surface.is_none() && !matches!(self.state, State::Thrown) {
            self.set_state(State::Fall, 0.0);
            self.vel = Vec2::new(direction * 260.0, -200.0);
        }
    }

    /// The user holds a friend over its head: it waits and looks up.
    pub(crate) fn await_friend(&mut self, id: u64, at: Vec2) {
        self.awaits = Some(id);
        if self.stacked || matches!(self.state, State::Sleep | State::Activity) {
            return;
        }
        self.attention_target = Some(at);
        self.attention_time = 0.3;
        if self.state == State::Walk {
            self.yield_time = 0.3;
        }
    }

    pub(crate) fn has_left_tower(&self) -> bool {
        self.left_tower
            && self
                .social
                .is_some_and(|s| s.kind == crate::social::SocialKind::Tower)
    }

    pub(crate) fn socially_supported(&self, world: &World) -> bool {
        !self.dragging && self.ui_surface.is_none() && self.has_support(world)
    }

    pub(crate) fn behavior_support_key(&self, world: &World) -> Option<(Option<usize>, u64, i64)> {
        if !self.has_support(world) || self.dragging || self.is_airborne() {
            return None;
        }
        let surface = self.current_surface_index(world);
        let surface_id = if let Some(i) = surface {
            world.windows.get(i).map(|w| w.id as u64).unwrap_or(0)
        } else {
            let monitor = world
                .work_areas
                .iter()
                .position(|r| r.is_valid() && r.contains(self.pos))
                .unwrap_or(usize::MAX);
            (u64::MAX / 2).wrapping_add(monitor as u64)
        };
        let y = (self.pos.y * 2.0).round() as i64;
        Some((surface, surface_id, y))
    }

    /// Smooth, bounded horizontal steering owned by the behavior coordinator.
    pub(crate) fn behavior_steer(&mut self, desired_vx: Option<f64>, dt: f64) {
        if self.dragging
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.chase
            || self.activity.is_some()
            || self.forced_sleep
            || self.behavior_manual_lock > 0.0
            || !matches!(self.state, State::Idle | State::Walk)
        {
            return;
        }
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        let Some(desired_vx) = desired_vx else {
            self.behavior_velocity = None;
            self.behavior_velocity_ttl = 0.0;
            return;
        };
        let goal = if desired_vx.is_finite() {
            desired_vx.clamp(-55.0, 55.0)
        } else {
            0.0
        };
        let current = self.behavior_velocity.unwrap_or(0.0);
        let change = (goal - current).clamp(-220.0 * dt, 220.0 * dt);
        let velocity = (current + change).clamp(-55.0, 55.0);
        self.behavior_velocity = Some(velocity);
        self.behavior_velocity_ttl = 0.3;
        if velocity.abs() > 3.0 {
            self.facing = velocity.signum();
            self.set_state(State::Walk, 0.0);
        } else {
            if self.state == State::Walk {
                self.set_state(State::Idle, 0.0);
            }
        }
    }

    pub(crate) fn behavior_context(
        &mut self,
        intent: crate::behavior::BehaviorIntent,
        target: Option<Vec2>,
    ) {
        if self.behavior_manual_lock > 0.0
            || self.dragging
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.chase
            || self.activity.is_some()
            || self.forced_sleep
            || self.state != State::Idle
        {
            return;
        }
        match intent {
            crate::behavior::BehaviorIntent::CalmActivity => {
                // A passing glance doesn't take over the walking scheduler.
                self.attention_target = target;
                self.attention_time = 0.65 + (self.id % 4) as f64 * 0.12;
            }
            crate::behavior::BehaviorIntent::Observe => {
                self.attention_target = target;
                self.attention_time = 1.8;
                self.set_state(State::LookAround, 1.0);
            }
            crate::behavior::BehaviorIntent::Rest => self.set_state(State::Sit, 3.0),
            _ => {}
        }
    }

    pub(crate) fn contact_position(&mut self, position: Vec2, world: &World, body_half_width: f64) {
        if !self.dragging && position.x.is_finite() && position.y.is_finite() {
            // Overlap correction happens after the physics step. It can push
            // the lower of two airborne pets through the floor in a pile-up.
            let from = self.pos.x;
            self.pos.x = position.x;
            let area = world.area_at(self.pos);
            self.pos.y = position.y;
            if valid_rect(area) {
                self.pos.y = self.pos.y.min(area.bottom());
                let inset = body_half_width.max(0.0).min(area.w * 0.5);
                let (left_connected, right_connected) =
                    horizontal_neighbors(area, self.pos.y, world);
                let left = if left_connected {
                    area.x
                } else {
                    area.x + inset
                };
                let right = if right_connected {
                    area.right()
                } else {
                    area.right() - inset
                };
                // A body that is nearer to the wall already is not put aside.
                let (left, right) = (
                    left.min(from.max(area.x)),
                    right.max(from.min(area.right())),
                );
                self.pos.x = self.pos.x.clamp(left, right);
            }
        }
    }

    /// Pushed aside a little, but never off the place it stands on.
    pub(crate) fn shift_on_support(&mut self, dx: f64, world: &World, body_half_width: f64) {
        let from = self.pos.x;
        self.contact_position(Vec2::new(from + dx, self.pos.y), world, body_half_width);
        let place = match (&self.ui_surface, self.current_surface_index(world)) {
            (Some(s), _) => s.rect,
            (None, Some(i)) => world.windows[i].rect,
            (None, None) => return,
        };
        // Both feet on it; one that is over the edge already stays where it is.
        let half = body_half_width.min(place.w / 2.0);
        let (left, right) = (place.x + half, place.right() - half);
        self.pos.x = self.pos.x.clamp(left.min(from), right.max(from));
    }

    /// Apply a resolved body contact. `knock` is present only for genuinely
    /// hard hits; ordinary bumps keep the plain translational response.
    pub(crate) fn contact_impact(&mut self, velocity: Vec2, strong: bool, knock: Option<Knock>) {
        if self.dragging {
            return;
        }
        // Social arcs, perches and leaps stay with their coordinator unless the
        // hit is far stronger than anything the coordinator itself produces.
        let coordinated = self.social.is_some() || self.social_motion.is_some();
        let grounded = !self.is_airborne();
        if velocity.x.is_finite() && velocity.y.is_finite() {
            self.vel = Vec2::new(
                velocity.x.clamp(-2_200.0, 2_200.0),
                velocity.y.clamp(-2_200.0, 2_200.0),
            );
        }
        if strong {
            self.social = None;
            self.social_motion = None;
            self.activity = None;
            self.pending_activity = None;
            self.cancel_auto_pursuit();
            self.behavior_velocity = None;
            self.behavior_velocity_ttl = 0.0;
            self.exploration_route = None;
            self.target = None;
            self.peek_goal = None;
            self.surface = None;
            self.surface_id = None;
            self.surface_prev = None;
            self.climb_finish = None;
            self.state = State::Thrown;
            self.state_time = 0.0;
        }
        if let Some(knock) = knock {
            if !coordinated || knock.strength >= COORDINATED_TUMBLE_DV {
                self.start_tumble(knock, grounded, false);
            }
        }
    }

    /// Runs for the fun of it: no game, no goal and nobody's order.
    pub(crate) fn runs_freely(&self) -> bool {
        self.state == State::Run
            && self.social.is_none()
            && self.social_motion.is_none()
            && !self.dragging
            && !self.chase
            && !self.auto_pursuit
            && self.manual_climb.is_none()
            && self.exploration_route.is_none()
            && self.behavior_manual_lock <= 0.0
    }

    /// Ends a run in front of a friend.
    pub(crate) fn pull_up(&mut self) {
        self.vel.x = 0.0;
        self.set_state(State::Idle, 1.2);
    }

    pub(crate) fn behavior_jump_over(&mut self, target_x: f64, world: &World) -> bool {
        if self.dragging
            || self.social.is_some()
            || self.social_motion.is_some()
            || self.chase
            || self.activity.is_some()
            || self.forced_sleep
            || self.behavior_manual_lock > 0.0
            || !matches!(self.state, State::Walk | State::Run | State::Idle)
            || !self.has_support(world)
        {
            return false;
        }
        let scale = self.display_scale.clamp(0.5, 3.0);
        let rise = 140.0 * scale;
        let area = world.area_at(self.pos);
        if !valid_rect(area) || self.pos.y - area.y < rise + self.head_clearance() {
            return false;
        }
        let inset = 40.0 * scale;
        if area.w < 2.0 * inset {
            return false;
        }
        let target_x = target_x.clamp(area.x + inset, area.right() - inset);
        if (target_x - self.pos.x).abs() < 1.0
            || !self.platform_under(target_x, world)
            || self.sweeps_typing(world, Vec2::new(target_x, self.pos.y), rise)
        {
            return false;
        }
        let runway = 80.0 * scale;
        if let Some(index) = self.current_surface_index(world) {
            if !world.windows.get(index).is_some_and(|w| {
                target_x - runway >= w.rect.x && target_x + runway <= w.rect.right()
            }) {
                return false;
            }
        } else if target_x - runway < area.x || target_x + runway > area.right() {
            return false;
        }
        let lo = self.pos.x.min(target_x) - inset;
        let hi = self.pos.x.max(target_x) + inset;
        if world.windows.iter().any(|w| {
            valid_rect(w.rect)
                && w.rect.x < hi
                && w.rect.right() > lo
                && w.rect.bottom() > self.pos.y - rise
                && w.rect.y < self.pos.y - 45.0 * scale
        }) {
            return false;
        }
        let launch = (2.0 * GRAVITY * rise).sqrt();
        let flight = 2.0 * launch / GRAVITY;
        let vx = (target_x - self.pos.x) / flight;
        if !vx.is_finite() || vx.abs() > 400.0 * scale.sqrt() {
            return false;
        }
        self.behavior_velocity = None;
        self.behavior_velocity_ttl = 0.0;
        self.facing = vx.signum();
        self.vel = Vec2::new(vx, -launch);
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.set_state(State::Jump, 0.0);
        true
    }

    pub(crate) fn eye_position(&self) -> Vec2 {
        let low = matches!(
            self.state,
            State::Sit | State::Sleep | State::Ledge | State::Laptop | State::Crouch
        );
        let height = if low { 25.0 } else { 40.0 };
        Vec2::new(
            self.pos.x,
            self.pos.y - height * self.display_scale.clamp(0.75, 3.0),
        )
    }

    fn update_gaze(&mut self, dt: f64, world: &World) {
        let eye = self.eye_position();
        let dx = world.cursor.x - eye.x;
        let dy = world.cursor.y - eye.y;
        let length = dx.hypot(dy);
        let target =
            if self.state == State::Sleep || !length.is_finite() || !valid_vec(world.cursor) {
                Vec2::default()
            } else if length > 6.0 && length < 240.0 {
                let amount = if length < 140.0 {
                    1.0
                } else {
                    (240.0 - length) / 100.0
                };
                Vec2::new(
                    (dx / length * amount).clamp(-1.0, 1.0),
                    (dy / length * amount).clamp(-1.0, 1.0),
                )
            } else if length >= 240.0 && self.attention_time > 0.0 {
                self.attention_target.map_or(Vec2::default(), |target| {
                    let ax = target.x - eye.x;
                    let ay = target.y - eye.y;
                    let al = ax.hypot(ay);
                    if al > 1.0 && al.is_finite() {
                        Vec2::new(ax / al, ay / al)
                    } else {
                        Vec2::default()
                    }
                })
            } else {
                Vec2::default()
            };
        let blend = 1.0 - (-12.0 * dt).exp();
        self.gaze.x = if self.gaze.x.is_finite() {
            self.gaze.x
        } else {
            0.0
        };
        self.gaze.y = if self.gaze.y.is_finite() {
            self.gaze.y
        } else {
            0.0
        };
        self.gaze.x = (self.gaze.x + (target.x - self.gaze.x) * blend).clamp(-1.0, 1.0);
        self.gaze.y = (self.gaze.y + (target.y - self.gaze.y) * blend).clamp(-1.0, 1.0);
    }

    fn update_reactions(&mut self, dt: f64, world: &World) {
        if !self.auto_reactions {
            self.cursor_greeting = CursorGreeting::default();
            self.reaction_baselined = false;
            self.prior_reaction_windows.clear();
            self.attention_target = None;
            self.attention_time = 0.0;
            self.cancel_auto_pursuit();
            self.cursor_dwell = 0.0;
            return;
        }
        if self.dragging || !valid_vec(world.cursor) {
            self.cursor_greeting = CursorGreeting::default();
            self.reaction_baselined = false;
            self.cancel_auto_pursuit();
            self.cursor_dwell = 0.0;
            return;
        }
        // A greeting is deliberate horizontal back-and-forth near the pet,
        // not normal pointer travel or small mouse jitter. Busy pets stay busy.
        let can_greet = self.eligible_for_reaction(world)
            && self.behavior_manual_lock <= 0.0
            && self.social_motion.is_none()
            && self.activity_intensity > 0
            && self.cursor_greeting_cooldown <= 0.0
            && self.reaction_cooldown <= 0.0
            && !world.fullscreen_active()
            && distance(world.cursor, self.pos) < 210.0;
        if !can_greet {
            self.cursor_greeting = CursorGreeting::default();
        } else if self.cursor_greeting.sample(dt, world.cursor.x) {
            self.cursor_greeting_cooldown = 45.0;
            self.reaction_cooldown = 8.0;
            self.cursor_dwell = 0.0;
            self.facing = if world.cursor.x < self.pos.x {
                -1.0
            } else {
                1.0
            };
            self.set_state(State::Wave, 1.8);
            self.speak(SpeechEvent::Wave, 2.0);
            return;
        }
        self.cursor_motion_recent = (self.cursor_motion_recent - dt).max(0.0);
        if distance(world.cursor, self.last_cursor) > 32.0 * dt {
            self.cursor_motion_recent = 0.2;
        }
        if self.reaction_scan <= 0.0 {
            self.reaction_scan = 0.1;
            self.current_reaction_windows.clear();
            self.current_reaction_windows.extend(
                world
                    .windows
                    .iter()
                    .filter(|w| !w.is_desktop_icon)
                    .take(256)
                    .map(|w| {
                        (
                            w.id,
                            w.is_file_manager,
                            w.active,
                            if w.is_file_manager {
                                title_hash(&w.title)
                            } else {
                                0
                            },
                        )
                    }),
            );
            if !self.reaction_baselined {
                std::mem::swap(
                    &mut self.prior_reaction_windows,
                    &mut self.current_reaction_windows,
                );
                self.reaction_baselined = true;
            } else {
                let explorer_event =
                    self.current_reaction_windows
                        .iter()
                        .any(|&(id, explorer, active, title)| {
                            explorer
                                && active
                                && !self.prior_reaction_windows.iter().any(
                                    |&(old_id, old_explorer, old_active, old_title)| {
                                        id == old_id
                                            && old_explorer
                                            && old_active
                                            && old_title == title
                                    },
                                )
                        });
                let new_window = self.current_reaction_windows.iter().any(|&(id, _, _, _)| {
                    !self
                        .prior_reaction_windows
                        .iter()
                        .any(|&(old_id, _, _, _)| id == old_id)
                });
                if self.reaction_cooldown <= 0.0 && self.eligible_for_reaction(world) {
                    if explorer_event {
                        if let Some(w) =
                            world.windows.iter().find(|w| w.is_file_manager && w.active)
                        {
                            let id = w.id;
                            self.attention_target =
                                Some(Vec2::new(w.rect.x + w.rect.w * 0.5, w.rect.y + 30.0));
                            self.attention_time = 1.5;
                            let new = !self
                                .prior_reaction_windows
                                .iter()
                                .any(|(old, ..)| *old == id);
                            let opened_or_navigated = self
                                .prior_reaction_windows
                                .iter()
                                .find(|(id, _, _, _)| *id == w.id)
                                .is_none_or(|(_, _, _, old_title)| {
                                    *old_title != title_hash(&w.title)
                                });
                            if opened_or_navigated && self.looks_into_folder(id, new, world) {
                                self.reaction_cooldown = 12.0;
                                std::mem::swap(
                                    &mut self.prior_reaction_windows,
                                    &mut self.current_reaction_windows,
                                );
                                return;
                            }
                            self.speak(
                                if opened_or_navigated {
                                    SpeechEvent::FolderOpened
                                } else {
                                    SpeechEvent::FolderFocused
                                },
                                2.0,
                            );
                            self.set_state(State::LookAround, 1.0);
                            self.reaction_cooldown = 12.0;
                        }
                    } else if new_window && self.random_chance(0.35) {
                        self.speak(SpeechEvent::NewWindow, 1.5);
                        self.set_state(State::LookAround, 0.8);
                        self.reaction_cooldown = 12.0;
                    }
                }
                std::mem::swap(
                    &mut self.prior_reaction_windows,
                    &mut self.current_reaction_windows,
                );
            }
        }
        let near = distance(world.cursor, self.pos) < 210.0;
        let eligible = self.eligible_for_reaction(world);
        if near && self.cursor_motion_recent > 0.0 && eligible {
            self.cursor_dwell += dt;
            self.cursor_interest = true;
        } else if !near || !eligible || self.cursor_motion_recent <= 0.0 {
            self.cursor_dwell = 0.0;
            self.cursor_interest = false;
        }
        let ready = eligible
            && !self.sweeps_typing(world, Vec2::new(world.cursor.x, self.pos.y), 0.0)
            && self.behavior_manual_lock <= 0.0
            && self.social_motion.is_none()
            && !world.fullscreen_active()
            && self.activity_intensity > 0
            && self.frequencies.cursor > 0;
        let moving_nearby = near
            && self.cursor_motion_recent > 0.0
            && (world.cursor.x - self.pos.x).abs() > 34.0 * self.display_scale.clamp(0.75, 3.0);
        if self.cursor_play_runs_left > 0 {
            if ready && moving_nearby && self.cursor_play_pause <= 0.0 {
                self.cursor_play_runs_left -= 1;
                self.start_cursor_run();
            }
            return;
        }
        // Rare short games, with a separate long cooldown between whole games.
        if self.cursor_dwell >= 0.35
            && self.reaction_cooldown <= 0.0
            && ready
            && moving_nearby
            && self.cursor_play_cooldown <= 0.0
            && self.random_chance(
                dt / 18.0
                    * (self.activity_intensity.min(100) as f64 / 50.0)
                    * self.frequencies.cursor as f64
                    / 50.0,
            )
        {
            self.cursor_play_runs_left = (self.random() * 3.0) as u8;
            self.cursor_play_remaining = 20.0;
            self.cursor_play_cooldown = (120.0 + self.random() * 120.0) * 50.0
                / f64::from(self.frequencies.cursor.clamp(25, 100));
            self.reaction_cooldown = 20.0;
            self.cursor_dwell = 0.0;
            self.speak(SpeechEvent::Chase, 2.0);
            self.start_cursor_run();
        }
    }

    fn start_cursor_run(&mut self) {
        self.auto_pursuit = true;
        self.pursuit_stationary = 0.0;
        self.auto_pursuit_time = 2.5;
        self.set_state(State::Chase, 0.0);
    }

    fn finish_cursor_run(&mut self) {
        if self.cursor_play_runs_left > 0 && self.cursor_play_remaining > 0.0 {
            self.auto_pursuit = false;
            self.auto_pursuit_time = 0.0;
            self.pursuit_stationary = 0.0;
            self.vel = Vec2::default();
            self.cursor_play_pause = 0.8 + self.random() * 0.6;
            self.set_state(State::Sit, self.cursor_play_pause);
        } else {
            self.finish_cursor_game();
        }
    }

    fn finish_cursor_game(&mut self) {
        self.cancel_auto_pursuit();
        self.vel = Vec2::default();
        self.set_state(State::Sit, 3.0);
        self.speak(SpeechEvent::Rest, 2.0);
    }

    fn eligible_for_reaction(&self, world: &World) -> bool {
        matches!(self.state, State::Idle | State::Walk)
            && !self.chase
            && self.social.is_none()
            && self.activity.is_none()
            && !self.keeping_clear(world)
            && self.has_support(world)
            && self.satisfaction >= 35.0
    }

    fn cancel_auto_pursuit(&mut self) {
        let was_automatic = self.auto_pursuit;
        self.auto_pursuit = false;
        self.auto_pursuit_time = 0.0;
        self.pursuit_stationary = 0.0;
        self.cursor_play_runs_left = 0;
        self.cursor_play_pause = 0.0;
        self.cursor_play_remaining = 0.0;
        if was_automatic && !self.chase && self.state == State::Chase {
            self.set_state(State::Idle, 0.0);
        }
    }

    pub(crate) fn cancel_leapfrog(&mut self) {
        self.leapfrog_arc = None;
    }

    pub(crate) fn prepare_leapfrog(
        &mut self,
        target: Vec2,
        owner_id: u64,
        arc: crate::leapfrog::Arc,
    ) {
        self.leapfrog_arc = Some(arc);
        self.state = State::Crouch;
        self.state_time = 0.0;
        self.vel = Vec2::default();
        self.social_motion = Some(SocialMotion::Leap { target, owner_id });
    }
    fn update_social_motion(&mut self, dt: f64, world: &World) -> bool {
        match self.social_motion {
            Some(SocialMotion::Perch { target, .. }) => {
                if !valid_vec(target) || distance(self.pos, target) > 80.0 || self.dragging {
                    self.social_motion = None;
                    self.social = None;
                    self.surface = None;
                    self.surface_id = None;
                    self.vel = Vec2::default();
                    self.set_state(State::Fall, 0.0);
                    return false;
                }
                self.pos = target;
                self.vel = Vec2::default();
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                if self.state != State::Social {
                    self.state = State::Social;
                    self.state_time = 0.0;
                }
                true
            }
            Some(SocialMotion::Leap { target, .. }) => {
                if !valid_vec(target) || self.dragging {
                    self.social_motion = None;
                    return false;
                }
                if self
                    .social
                    .is_some_and(|s| s.kind == crate::social::SocialKind::Leapfrog)
                {
                    if let Some(arc) = self.leapfrog_arc {
                        if self.state == State::Crouch {
                            if self.state_time < 0.16 {
                                return true;
                            }
                            self.vel = Vec2::new(0.0, -arc.launch);
                            self.state = State::Jump;
                            self.state_time = 0.0;
                            self.surface = None;
                            self.surface_id = None;
                            self.surface_prev = None;
                        } else if self.state == State::Jump && self.pos.y <= arc.start_y {
                            // By the time that is left in steps like this one, so
                            // that it comes down on the spot and is not put there.
                            let down = self.vel.y + GRAVITY * dt / 2.0;
                            let fall = 2.0 * GRAVITY * (target.y - self.pos.y);
                            let left = (down * down + fall).max(0.0).sqrt() - down;
                            let left = (left / GRAVITY).max(1e-3);
                            let wanted = (target.x - self.pos.x) / left / arc.vx;
                            self.vel.x = arc.vx * wanted.clamp(0.8, 1.2);
                            self.facing = arc.vx.signum();
                            self.leapfrog_arc = None;
                        }
                    }
                    return false;
                }
                if self.state != State::Jump && !self.is_airborne() {
                    let rise = (self.pos.y - target.y + self.head_clearance()).clamp(80.0, 900.0);
                    let area = world.area_at(self.pos);
                    let available_rise = (self.pos.y - area.y - self.head_clearance()).max(0.0);
                    if rise > available_rise {
                        self.social_motion = None;
                        self.social = None;
                        self.set_state(State::Fall, 0.0);
                        return false;
                    }
                    let launch = (2.0 * GRAVITY * rise).sqrt();
                    let dy = target.y - self.pos.y;
                    let disc = (launch * launch + 2.0 * GRAVITY * dy).max(0.0);
                    let flight = (launch + disc.sqrt()) / GRAVITY;
                    if !flight.is_finite() || flight <= 0.0 {
                        self.social_motion = None;
                        return false;
                    }
                    self.facing = if target.x < self.pos.x { -1.0 } else { 1.0 };
                    self.vel = Vec2::new(
                        ((target.x - self.pos.x) / flight).clamp(-420.0, 420.0),
                        -launch,
                    );
                    self.surface = None;
                    self.surface_id = None;
                    self.surface_prev = None;
                    self.state = State::Jump;
                    self.state_time = 0.0;
                }
                false
            }
            Some(SocialMotion::Run { target_x, speed }) => {
                if self.dragging
                    || !target_x.is_finite()
                    || !speed.is_finite()
                    || !self.has_support(world)
                {
                    self.break_off_run(world);
                    return false;
                }
                let area = world.area_at(self.pos);
                // Match clamp_to_area: an unscaled goal beyond a large pet's
                // reachable edge leaves it running in place until the catch.
                let inset =
                    (BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0)).min(area.w * 0.5);
                let target_x = target_x.clamp(area.x + inset, area.right() - inset);
                let dx = target_x - self.pos.x;
                if dx.abs() <= 8.0 {
                    self.vel = Vec2::default();
                    self.state = State::Social;
                    self.state_time = 0.0;
                    return true;
                }
                self.facing = dx.signum();
                if self.state != State::Run {
                    self.state = State::Run;
                    self.state_time = 0.0;
                }
                false
            }
            None => false,
        }
    }

    /// The game is over for a pet that runs in it, or catches its breath.
    /// Without a game nothing would ever end the state of one.
    fn break_off_run(&mut self, world: &World) {
        self.social_motion = None;
        self.social = None;
        if self.dragging || !matches!(self.state, State::Social | State::Run) {
            return;
        }
        // A window that has moved takes the pet along in this same step, or
        // throws it off.
        let on_window = self.current_surface_index(world).is_some();
        if on_window || self.has_support(world) {
            self.vel = Vec2::default();
            self.set_state(State::Idle, 0.0);
        } else {
            self.detach_lost_support();
        }
    }

    fn nearest_edge<'a>(&self, world: &'a World) -> Option<(usize, &'a WindowInfo, f64)> {
        world
            .windows
            .iter()
            .enumerate()
            .filter(|(_, w)| {
                valid_rect(w.rect)
                    && ((w.is_desktop_icon && w.rect.w >= 16.0 && w.rect.h >= 16.0)
                        || (w.rect.w >= 80.0 && w.rect.h >= 60.0))
            })
            .min_by(|(_, a), (_, b)| {
                distance_sq(self.pos, Vec2::new(a.rect.x, a.rect.y))
                    .total_cmp(&distance_sq(self.pos, Vec2::new(b.rect.x, b.rect.y)))
            })
            .map(|(i, w)| {
                (
                    i,
                    w,
                    if self.pos.x < w.rect.x + w.rect.w * 0.5 {
                        -1.0
                    } else {
                        1.0
                    },
                )
            })
    }

    fn start_icon_jump(&mut self, index: usize, world: &World) -> bool {
        let Some(icon) = world.windows.get(index).filter(|w| w.is_desktop_icon) else {
            return false;
        };
        if !self.has_support(world) || !valid_rect(icon.rect) {
            return false;
        }
        let target = Vec2::new(icon.rect.x + icon.rect.w * 0.5, icon.rect.y);
        let area = world.area_at(self.pos);
        let head_clearance = self.head_clearance();
        let rise = self.pos.y - target.y + head_clearance;
        let available = (self.pos.y - area.y - head_clearance).clamp(0.0, 900.0);
        if !area.contains(target)
            || rise <= head_clearance
            || rise > available
            || covered(world, Vec2::new(target.x, target.y - 1.0), index)
        {
            return false;
        }
        let launch = (2.0 * GRAVITY * rise).sqrt().min(2_050.0);
        let dy = target.y - self.pos.y;
        let disc = launch * launch + 2.0 * GRAVITY * dy;
        if disc < 0.0 {
            return false;
        }
        let flight = (launch + disc.sqrt()) / GRAVITY;
        let vx = (target.x - self.pos.x) / flight;
        if !flight.is_finite() || flight <= 0.0 || vx.abs() > 360.0 {
            return false;
        }
        self.facing = if vx < 0.0 { -1.0 } else { 1.0 };
        self.vel = Vec2::new(vx, -launch);
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.set_state(State::Jump, 0.0);
        self.target = Some(icon.id as u64);
        self.explore_cooldown = 5.0;
        true
    }

    fn start_peek_route(&mut self, video_id: usize, world: &World) {
        let Some((index, window)) = world
            .windows
            .iter()
            .enumerate()
            .find(|(_, w)| w.id == video_id)
        else {
            return;
        };
        if !valid_rect(window.rect) || window.rect.h < 100.0 {
            return;
        }
        let left = self.pos.x <= window.rect.x + window.rect.w * 0.5;
        let goal = Vec2::new(
            if left {
                window.rect.x - BODY_HALF_WIDTH * 0.7
            } else {
                window.rect.right() + BODY_HALF_WIDTH * 0.7
            },
            window.rect.y,
        );
        if self.sweeps_typing(world, goal, 0.0) {
            return;
        }
        let dy = goal.y - self.pos.y;
        if dy > 2.0 || dy < -390.0 {
            return;
        }
        if dy.abs() <= 2.0 && self.has_support(world) {
            self.peek_goal = Some((video_id, goal));
            self.peek_route_age = 0.0;
            self.set_state(State::Walk, 0.0);
            return;
        }
        const PEEK_LAUNCH: f64 = 1_350.0;
        let disc = PEEK_LAUNCH * PEEK_LAUNCH + 2.0 * GRAVITY * dy;
        if disc < 0.0 {
            return;
        }
        let flight = (PEEK_LAUNCH + disc.sqrt()) / GRAVITY;
        let vx = (goal.x - self.pos.x) / flight;
        if !flight.is_finite() || flight <= 0.0 || vx.abs() > 360.0 {
            return;
        }
        self.peek_goal = Some((video_id, goal));
        self.peek_route_age = 0.0;
        self.facing = if vx < 0.0 { -1.0 } else { 1.0 };
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.vel = Vec2::new(vx, -PEEK_LAUNCH);
        self.set_state(State::Jump, 0.0);
        let _ = index;
    }

    fn advance_peek_route(&mut self, dt: f64, world: &World) {
        let Some((window_id, goal)) = self.peek_goal else {
            return;
        };
        self.peek_route_age += dt;
        let Some(index) = world
            .windows
            .iter()
            .position(|w| w.id == window_id && valid_rect(w.rect))
        else {
            self.peek_goal = None;
            return;
        };
        if self.peek_route_age > 8.0 || world.video_window != Some(window_id) {
            self.peek_goal = None;
            return;
        }
        if self.surface_id == Some(window_id)
            && (self.pos.x - goal.x).abs() <= 22.0
            && (self.pos.y - goal.y).abs() <= 3.0
        {
            self.surface = Some(index);
            self.pos = goal;
            self.vel = Vec2::default();
            self.peek_goal = None;
            self.set_state(State::Peek, 8.0);
            self.speak(SpeechEvent::VideoPeek, 2.0);
            return;
        }
        if !self.is_airborne() && self.surface_id == Some(window_id) {
            self.facing = if goal.x < self.pos.x { -1.0 } else { 1.0 };
            self.pos.x += self.facing * self.speed() * dt;
            self.set_state(State::Walk, 0.0);
        }
    }

    fn snapshot_windows(&mut self, world: &World) {
        self.prior_windows.clear();
        self.prior_windows
            .extend(world.windows.iter().map(|window| (window.id, window.rect)));
    }
    fn set_state(&mut self, state: State, duration: f64) {
        if self.state != state {
            self.rig_leave(state);
            self.manual_climb = None;
            if self.ordered == Some(self.state) {
                self.ordered = None;
            }
            self.watch = None;
        }
        self.post_run_until = 0.0;
        if matches!(state, State::Jump | State::Fall | State::Thrown) {
            self.ui_surface = None;
        }
        if self.state == State::Activity && state != State::Activity {
            self.activity = None;
        }
        if self.state == State::Social && state != State::Social {
            self.social = None;
        }
        if self.state != state {
            self.cursor_release_point =
                (self.state == State::Hold && state == State::Fall && self.hold_offset.is_some())
                    .then(|| self.cursor_hold_point());
            if self.state == State::Hold {
                self.hold_offset = None;
            }
            self.climbing_from_below = false;
            self.corner_rollover = false;
            self.climb_finish = None;
            self.turn_inwards_at = self.turn_inwards_at.filter(|_| state == State::Idle);
            self.state = state;
            self.state_time = 0.0;
            self.wake_stretch = false;
        }
        self.state_duration = duration;
    }
    #[cfg(test)]
    pub(crate) fn set_state_for_test(&mut self, state: State) {
        self.set_state(state, 0.0);
    }
    pub fn reseed_speech(&mut self, seed: u64) {
        self.dialogue = Dialogue::new(seed);
    }
    pub fn speak(&mut self, event: SpeechEvent, duration: f64) {
        if event.explicit_feedback() || self.dialogue.allow_frequency(self.frequencies.speech) {
            if let Some(text) = self.dialogue.event(event, self.time) {
                self.said = text;
                self.bubble = Some(text.to_owned());
                self.bubble_time = if duration.is_finite() {
                    duration.clamp(0.6, 4.0)
                } else {
                    2.0
                };
            }
        }
    }
    /// Stop talking. A message of the program stays.
    pub(crate) fn hush(&mut self) {
        if self.bubble.as_deref() == Some(self.said) {
            self.bubble = None;
            self.bubble_time = 0.0;
        }
    }
    /// The line of a scene comes when the picture shows what it is about.
    fn say_scene_line(&mut self) {
        let Some((id, line)) = self.scene_line else {
            return;
        };
        let moment = crate::activity_dialogue::moment(id, line);
        let playing = self.state == State::Activity && self.activity == Some(id);
        let (Some((from, to)), true) = (moment, playing) else {
            self.scene_line = None;
            return;
        };
        if self.state_time < from {
            return;
        }
        self.hush();
        let left = to - self.state_time;
        if left < 0.6 {
            // A message of the program took all its time.
            self.scene_line = None;
        } else if self.bubble.is_none() {
            self.scene_line = None;
            self.said = crate::activity_dialogue::lines()[id.index()][line];
            self.bubble = Some(self.said.to_owned());
            self.bubble_time = left.min(4.0);
        }
    }
    fn speed(&self) -> f64 {
        if self.state == State::Run || self.state == State::Chase {
            RUN_SPEED * self.skin_speed()
        } else {
            WALK_SPEED * self.skin_speed()
        }
    }
    fn skin_speed(&self) -> f64 {
        1.0
    }
    fn random(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / ((1u64 << 53) as f64)
    }
    fn random_chance(&mut self, chance: f64) -> bool {
        self.random() < chance.clamp(0.0, 1.0)
    }
    fn recover(&mut self, world: &World) {
        self.pos = if valid_vec(world.cursor) {
            world.cursor
        } else {
            Vec2::new(0.0, 0.0)
        };
        self.vel = Vec2::default();
        self.surface = None;
        self.surface_prev = None;
        self.dragging = false;
        self.reset_tumble();
        self.set_state(State::Fall, 0.0);
    }
    /// How far it can go to both sides on this monitor.
    fn walls(&self, world: &World) -> Option<(f64, f64)> {
        let a = world.area_at(self.pos);
        if !valid_rect(a) {
            return None;
        }
        let inset = (BODY_HALF_WIDTH * self.display_scale.clamp(0.5, 3.0)).min(a.w * 0.5);
        let (left_connected, right_connected) = horizontal_neighbors(a, self.pos.y, world);
        let left = if left_connected { a.x } else { a.x + inset };
        let right = if right_connected {
            a.right()
        } else {
            a.right() - inset
        };
        Some((left, right))
    }

    /// Whether the edge of the screen is right beside it on this side, and not
    /// just the next monitor.
    pub(crate) fn wall_ahead(&self, world: &World, direction: f64) -> bool {
        let (to_left, to_right) = horizontal_neighbors(world.area_at(self.pos), self.pos.y, world);
        self.walls(world).is_some_and(|(left, right)| {
            if direction < 0.0 {
                !to_left && self.pos.x <= left + 1.0
            } else {
                !to_right && self.pos.x >= right - 1.0
            }
        })
    }

    fn clamp_to_area(&mut self, world: &World) {
        if let Some((left, right)) = self.walls(world) {
            let before = self.pos.x;
            self.pos.x = self.pos.x.clamp(left, right);
            if self.pos.x != before && matches!(self.state, State::Walk | State::Run) {
                self.facing = if before < left { 1.0 } else { -1.0 };
                self.squash = self.squash.max(0.15);
            }
        }
    }

    fn bounce_from_screen_wall(&mut self, world: &World) {
        let Some((left, right)) = self.walls(world) else {
            return;
        };
        let wall_hit = if self.pos.x < left && self.vel.x < 0.0 {
            self.pos.x = left;
            true
        } else if self.pos.x > right && self.vel.x > 0.0 {
            self.pos.x = right;
            true
        } else {
            self.pos.x = self.pos.x.clamp(left, right);
            false
        };
        if !wall_hit {
            return;
        }
        let speed = self.vel.x.abs();
        if speed > WALL_BOUNCE_MIN_SPEED {
            self.vel.x = -self.vel.x * WALL_RESTITUTION;
            self.squash = 0.35;
            if self.state == State::Thrown && speed >= impact_runtime::WALL_TUMBLE_SPEED {
                // A fast throw into the screen edge knocks Claude head over heels.
                self.start_tumble(
                    Knock {
                        direction: self.vel.x,
                        strength: speed * 0.6,
                    },
                    false,
                    false,
                );
            }
        } else {
            self.vel.x = 0.0;
        }
    }

    fn command_pose(&mut self, state: State, duration: f64, world: &World) {
        if !self.has_support(world) {
            self.pending_ground = Some(state);
            self.chase = false;
            if matches!(self.state, State::Hold | State::Chase) {
                self.hold_offset = None;
                self.vel.x = 0.0;
                self.set_state(State::Fall, 0.0);
            }
            return;
        }
        self.vel = Vec2::default();
        self.set_state(state, duration);
        // Explicit replay starts a new gesture, even when set_state keeps the
        // current state. Do not reset the clock for ordinary physics updates.
        self.state_time = 0.0;
    }

    fn try_catch_cursor(&mut self, world: &World) -> bool {
        if self.grab_cooldown > 0.0
            || self.state == State::Hold
            || self.skin != Skin::Claude
            || !valid_vec(world.cursor)
        {
            return false;
        }
        let height = self.grip_height();
        let grip = Vec2::new(self.pos.x, self.pos.y - height);
        if distance(world.cursor, grip) > 40.0 {
            return false;
        }
        // The old radius is a candidate envelope, not permission to
        // stretch a paw halfway off the sprite. At either edge/mirror the
        // farther shoulder must still be able to reach its side of the grip.
        let scale = self.display_scale.clamp(0.75, 3.0);
        let sideways = (world.cursor.x - self.pos.x).abs() / scale + 15.0;
        let upward = (self.pos.y - world.cursor.y) / scale;
        if upward < 25.0 || sideways.hypot(upward - 40.0) > CURSOR_ARM_REACH {
            return false;
        }
        self.surface = None;
        self.surface_id = None;
        self.surface_prev = None;
        self.ui_surface = None;
        self.vel = Vec2::default();
        self.shake = Shake::from(world.cursor);
        self.hold_trail.clear();
        self.hold_trail.push_back((self.time, world.cursor));
        self.last_cursor = world.cursor;
        // At the first frame the palm goes to the hotspot, not the whole
        // pet. The next tracked tick starts to take up the slack.
        self.hold_offset = Some(Vec2::new(grip.x - world.cursor.x, grip.y - world.cursor.y));
        self.set_state(State::Hold, 0.0);
        self.speak(SpeechEvent::CursorHold, 1.5);
        true
    }
}

fn valid_vec(p: Vec2) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.x.abs() < MAX_COORD && p.y.abs() < MAX_COORD
}
fn pose_duration(state: State) -> f64 {
    match state {
        State::Dance => 3.0,
        State::Wave | State::LookAround => 2.0,
        State::Laptop => 10.0,
        State::Stretch => 2.5,
        _ => 0.0,
    }
}
fn horizontal_neighbors(area: Rect, y: f64, world: &World) -> (bool, bool) {
    let connected = |other: Rect| valid_rect(other) && y >= other.y && y <= other.bottom();
    let left = world
        .work_areas
        .iter()
        .copied()
        .any(|other| connected(other) && (other.right() - area.x).abs() < 1.0);
    let right = world
        .work_areas
        .iter()
        .copied()
        .any(|other| connected(other) && (other.x - area.right()).abs() < 1.0);
    (left, right)
}
fn valid_rect(r: Rect) -> bool {
    valid_vec(Vec2::new(r.x, r.y))
        && r.w.is_finite()
        && r.h.is_finite()
        && r.w > 0.0
        && r.h > 0.0
        && r.w < MAX_COORD
        && r.h < MAX_COORD
        && r.right().is_finite()
        && r.bottom().is_finite()
        && r.right().abs() < MAX_COORD
        && r.bottom().abs() < MAX_COORD
}
fn distance(a: Vec2, b: Vec2) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
fn distance_sq(a: Vec2, b: Vec2) -> f64 {
    (a.x - b.x).powi(2) + (a.y - b.y).powi(2)
}
fn title_hash(title: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    title.hash(&mut hasher);
    hasher.finish()
}
pub(crate) fn corner_ease(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The point of an icon next to the feet at `at`: a window over it hides what
/// the pet stands on.
fn icon_probe(r: Rect, at: Vec2) -> Vec2 {
    Vec2::new(
        at.x.clamp(r.x + 1.0, (r.right() - 1.0).max(r.x + 1.0)),
        at.y.clamp(r.y + 1.0, (r.bottom() - 1.0).max(r.y + 1.0)),
    )
}
pub(crate) fn covered(world: &World, p: Vec2, index: usize) -> bool {
    world
        .windows
        .iter()
        .skip(index + 1)
        .any(|w| valid_rect(w.rect) && w.rect.contains(p))
}
/// Strokes of a pointer that is shaken. A hand turns round in a loop, so the
/// angle between two samples says nothing; what counts is how far the pointer
/// has come back from the end of its last stroke.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shake {
    /// Where the present stroke began, and its farthest point so far.
    from: Vec2,
    far: Vec2,
    /// When the pointer turned round.
    turns: VecDeque<f64>,
}

impl Shake {
    fn from(cursor: Vec2) -> Self {
        Self {
            from: cursor,
            far: cursor,
            turns: VecDeque::new(),
        }
    }

    /// Takes the next place of the pointer; returns its turns of late.
    fn follow(&mut self, now: f64, cursor: Vec2) -> usize {
        if distance(cursor, self.from) > distance(self.far, self.from) {
            self.far = cursor;
        }
        let stroke = Vec2::new(self.far.x - self.from.x, self.far.y - self.from.y);
        let length = stroke.x.hypot(stroke.y);
        if length >= SHAKE_STROKE {
            let back =
                ((self.far.x - cursor.x) * stroke.x + (self.far.y - cursor.y) * stroke.y) / length;
            // More for a long stroke: a stop on the way is no turn.
            if back > 0.5 * SHAKE_STROKE + 0.1 * length {
                self.turns.push_back(now);
                (self.from, self.far) = (self.far, cursor);
            }
        }
        while self.turns.front().is_some_and(|t| now - t > SHAKE_WINDOW) {
            self.turns.pop_front();
        }
        self.turns.len()
    }
}

#[cfg(test)]
mod responsive_engine_tests {
    use super::*;

    #[test]
    fn automatic_scenes_rotate_groups_and_remember_manual_replays() {
        let world = World::default();
        let mut pet = Pet::new(8, Skin::Claude, Vec2::new(500., 1040.));
        pet.state = State::Idle;
        // 4 is merged into 76, and counts as the scene that was seen.
        for index in [2, 0, 4, 6, 76] {
            pet.command(Command::Activity(CATALOG[index].id), &world);
        }
        assert_eq!(
            pet.recent_activities[..5],
            [Some(76), Some(6), Some(0), Some(2), None].map(|i| i.map(|i: usize| CATALOG[i].id))
        );
        let mut seen = std::collections::HashSet::new();
        for _ in 0..500 {
            let next = pet.next_activity();
            assert_eq!(next.retired_into(), None);
            seen.insert(next);
            assert!(!pet.recent_activities.contains(&Some(next)));
            assert_ne!(next.spec().group, pet.activity.unwrap().spec().group);
            pet.begin_activity(next);
        }
        assert_eq!(seen.len(), activities::visible().count());
    }

    #[test]
    fn a_merged_scene_plays_the_one_that_took_it_in() {
        let world = World::default();
        for spec in &CATALOG {
            for height in [1040., 500.] {
                let mut pet = Pet::new(8, Skin::Claude, Vec2::new(500., height));
                pet.auto_activities = false;
                pet.state = if height > 1000. {
                    State::Idle
                } else {
                    State::Fall
                };
                pet.command(Command::Activity(spec.id), &world);
                for _ in 0..480 {
                    if pet.state == State::Activity {
                        break;
                    }
                    pet.update(1. / 240., &world);
                }
                assert_eq!(pet.state, State::Activity, "{}", spec.slug);
                assert_eq!(pet.activity, Some(spec.id.shown()));
                assert_eq!(pet.state_duration, spec.id.shown().duration());
            }
        }
    }

    #[test]
    fn pacing_breath_is_limited_to_completed_solo_runs() {
        let world = World::default();
        for (state, duration, expect) in [
            (State::Run, 1.8, true),
            (State::Run, 1.0, false),
            (State::Walk, 4.0, false),
        ] {
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 1040.));
            p.set_state(state, duration);
            p.state_time = duration - 0.01;
            p.update(0.02, &world);
            assert_eq!(p.state, State::Idle);
            assert_eq!(p.catching_breath(), expect);
            assert!(p.state_duration >= 1.5);
            let stopped = p.pos;
            for _ in 0..16 {
                p.update(0.05, &world);
            }
            assert!(!p.catching_breath());
            assert_eq!(p.pos, stopped);
        }
    }

    #[test]
    fn pacing_breath_never_owns_an_interrupted_run_or_a_manual_command() {
        let world = World::default();
        for command in [Command::Sleep, Command::Chase, Command::Wave] {
            for complete in [false, true] {
                let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 1040.));
                p.set_state(State::Run, 1.8);
                p.state_time = if complete { 1.79 } else { 1.7 };
                p.update(0.02, &world);
                assert_eq!(p.catching_breath(), complete);
                p.command(command, &world);
                assert!(!p.catching_breath());
                match command {
                    Command::Sleep => assert_eq!(p.state, State::Sleep),
                    Command::Chase => assert!(p.chase),
                    Command::Wave => assert_eq!(p.state, State::Wave),
                    _ => unreachable!(),
                }
            }
        }
    }

    #[test]
    fn a_screen_too_narrow_to_leap_on_is_no_reason_to_fail() {
        let world = World {
            work_areas: vec![Rect::new(0., 0., 200., 800.)],
            ..World::default()
        };
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(100., 800.));
        pet.state = State::Idle;
        pet.display_scale = 3.0;
        assert!(pet.has_support(&world));
        assert!(!pet.behavior_jump_over(150., &world));
    }

    #[test]
    fn an_icon_under_a_window_does_not_catch_the_pet_again() {
        let mut world = support_world(Rect::new(0., 0., 1000., 700.), 300.);
        world.windows[0].rect = Rect::new(140., 300., 60., 60.);
        world.windows[0].is_desktop_icon = true;
        // Its feet are on the icon, its middle is beside it.
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(210., 300.));
        pet.auto_activities = false;
        pet.auto_reactions = false;
        pet.update(1. / 60., &world);
        assert_eq!(pet.pos.y, 300.);
        let mut cover = world.windows[0].clone();
        (cover.id, cover.is_desktop_icon) = (10, false);
        cover.rect = Rect::new(100., 200., 105., 200.);
        world.windows.push(cover);
        for _ in 0..120 {
            pet.update(1. / 60., &world);
        }
        assert_eq!(pet.pos.y, 700.);
    }

    #[test]
    fn a_walk_ends_where_the_user_begins_to_type() {
        let mut world = support_world(Rect::new(0., 0., 1000., 700.), 400.);
        world.windows[0].rect = Rect::new(400., 400., 300., 300.);
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(100., 700.));
        pet.state = State::Idle;
        pet.play_with_window(&world);
        pet.update(0.05, &world);
        assert!(pet.aside.is_some_and(|x| x > 400.));
        world.typing = Some(Rect::new(200., 660., 30., 30.));
        for _ in 0..100 {
            pet.update(0.05, &world);
            assert!(!pet.covers_typing(&world), "at {:?}", pet.pos);
        }
        // The way out of a zone stays open.
        world.typing = Some(Rect::new(pet.pos.x - 10., 660., 30., 30.));
        assert!(pet.covers_typing(&world));
        pet.walk_aside(pet.pos.x - 80.);
        for _ in 0..60 {
            pet.advance_aside(0.05, &world);
        }
        assert!(!pet.covers_typing(&world));
    }

    #[test]
    fn a_gait_counts_kinematic_travel_and_forgets_it_when_it_ends() {
        let world = World::default();
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(500.0, 1040.0));
        pet.set_state(State::Walk, 5.0);
        pet.update(0.05, &world);
        let first = pet.walk_distance;
        assert!(first > 0.0);
        pet.update(0.05, &world);
        assert!(pet.walk_distance > first);
        pet.set_state(State::Sit, 1.0);
        pet.update(0.05, &world);
        assert_eq!(pet.walk_distance, 0.0);
    }

    #[test]
    fn stable_profiles_weight_ambient_gestures_without_consecutive_repeats() {
        for (id, expected) in [(2, 1), (3, 0), (4, 2), (6, 1)] {
            let mut pet = Pet::new(id, Skin::Claude, Vec2::default());
            assert_eq!(pet.pick_idle_gesture(0.5), expected);
            let mut previous = expected;
            for i in 0..100 {
                let next = pet.pick_idle_gesture(f64::from(i) / 100.0);
                assert_ne!(next, previous);
                previous = next;
            }
        }
    }

    #[test]
    fn wake_stretch_follows_a_real_nap_once_and_yields_to_input() {
        let mut world = World {
            idle_seconds: IDLE_SLEEP,
            work_areas: vec![Rect::new(0., 0., 1000., 700.)],
            ..World::default()
        };
        let mut pet = Pet::new(7, Skin::Claude, Vec2::new(200., 700.));
        pet.state = State::Idle;
        pet.auto_reactions = false;
        pet.update(0.05, &world);
        assert_eq!(pet.state, State::Sleep);
        let mut brief = pet.clone();
        for _ in 0..50 {
            pet.update(0.05, &world);
        }
        world.idle_seconds = 0.;
        brief.update(0.05, &world);
        assert_eq!(brief.state, State::Idle);
        let mut quiet = pet.clone();
        quiet.auto_activities = false;
        quiet.update(0.05, &world);
        assert_eq!(quiet.state, State::Idle);

        pet.update(0.05, &world);
        assert_eq!(pet.state, State::Stretch);
        let mut stopped = pet.clone();
        stopped.command(Command::Sleep, &world);
        stopped.update(0.05, &world);
        assert_eq!(stopped.state, State::Sleep);
        for _ in 0..12 {
            pet.update(0.05, &world);
            assert_eq!(pet.state, State::Stretch);
        }
        for _ in 0..8 {
            pet.update(0.05, &world);
        }
        assert_eq!(pet.state, State::Idle);
        assert_eq!(pet.pos, Vec2::new(200., 700.));
    }

    #[test]
    fn disabled_random_activities_also_suppress_legacy_idle_scenes() {
        let mut pet = Pet::new(17, Skin::Claude, Vec2::new(500., 1040.));
        pet.state = State::Idle;
        pet.auto_activities = false;
        pet.activity_intensity = 100;
        let world = World::default();
        for _ in 0..12000 {
            pet.update_idle_animation(0.05, &world);
            assert_eq!(pet.state, State::Idle);
        }
    }

    #[test]
    fn pacing_nod_requires_a_real_return_by_the_same_pet() {
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 1040.));
        p.state = State::Idle;
        p.note_desktop_hidden();
        p.note_desktop_presented(false);
        assert_eq!(p.return_nod_started, None);
        p.note_desktop_hidden();
        p.note_desktop_hidden();
        let mut other = Pet::new(2, Skin::Claude, p.pos);
        other.state = State::Idle;
        other.note_desktop_presented(false);
        assert_eq!(other.return_nod_started, None);
        let before = (p.pos, p.state, p.hearts, p.satisfaction);
        p.note_desktop_presented(false);
        assert_eq!(before, (p.pos, p.state, p.hearts, p.satisfaction));
        assert!(!p.returning_nod());
        p.time += 0.2;
        p.note_desktop_presented(false);
        assert!(p.returning_nod());
        p.time += 0.2;
        p.note_desktop_presented(false);
        assert!(!p.returning_nod());
        p.note_desktop_hidden();
        p.note_desktop_presented(false);
        p.time += 0.2;
        assert!(p.returning_nod());
        p.pet();
        p.time += 130.;
        p.state = State::Idle;
        p.pet();
        assert_eq!(p.return_nod_started, None);
        assert_eq!(p.state, State::Happy);
    }

    #[test]
    fn pacing_nod_skips_busy_quiet_and_paused_returns_without_deferring_them() {
        for (state, paused, quiet, dragging) in [
            (State::Sleep, false, false, false),
            (State::Social, false, false, false),
            (State::Activity, false, false, false),
            (State::Walk, false, true, false),
            (State::Sit, true, false, false),
            (State::Idle, false, false, true),
        ] {
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 1040.));
            p.state = state;
            p.quiet_mode = quiet;
            p.dragging = dragging;
            p.note_desktop_presented(false);
            p.note_desktop_hidden();
            p.note_desktop_presented(paused);
            assert_eq!(p.state, state);
            p.state = State::Idle;
            p.quiet_mode = false;
            p.dragging = false;
            p.note_desktop_presented(false);
            assert_eq!(p.return_nod_started, None);
        }
    }

    #[test]
    fn manual_actions_cancel_prepared_leapfrog() {
        let world = World {
            work_areas: vec![Rect::new(0., 0., 1000., 700.)],
            ..World::default()
        };
        for action in 0..5 {
            let mut pet = Pet::new(1, Skin::Claude, Vec2::new(300., 700.));
            pet.prepare_leapfrog(
                Vec2::new(500., 700.),
                2,
                crate::leapfrog::Arc {
                    launch: 600.,
                    vx: 200.,
                    start_y: 600.,
                    over: 0.2,
                },
            );
            match action {
                0 => pet.command(Command::Climb, &world),
                1 => pet.pet(),
                2 => pet.drag_to(Vec2::new(320., 600.)),
                3 => pet.release(Vec2::new(100., -200.)),
                _ => pet.jump(),
            }
            assert!(pet.leapfrog_arc.is_none(), "action {action}");
            assert!(pet.social_motion.is_none(), "action {action}");
            assert_ne!(pet.state, State::Crouch, "action {action}");
        }
    }

    fn cursor_perch_world() -> World {
        World {
            windows: vec![WindowInfo {
                id: 1,
                rect: Rect::new(0.0, 100.0, 1000.0, 940.0),
                title: String::new(),
                active: true,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            }],
            ui_surfaces: vec![crate::UiSurface {
                owner: 1,
                id: 42,
                rect: Rect::new(200.0, 600.0, 400.0, 80.0),
            }],
            cursor: Vec2::new(900.0, 900.0),
            ..World::default()
        }
    }
    #[test]
    fn gentle_pointer_placement_looks_both_ways_without_delaying_landing() {
        let world = World {
            work_areas: vec![Rect::new(0., 0., 1000., 700.)],
            cursor: Vec2::new(800., 20.),
            ..World::default()
        };
        for dt in [1. / 30., 1. / 240.] {
            let pos = Vec2::new(330., 690.);
            let mut pet = Pet::new(1, Skin::Claude, pos);
            pet.drag_to(pos);
            let mut quiet = pet.clone();
            quiet.auto_reactions = false;
            quiet.release_from_pointer(Vec2::default());
            assert!(!quiet.placement_look);
            let mut rescue = pet.clone();
            rescue.release(Vec2::default());
            pet.release_from_pointer(Vec2::default());
            let (mut left, mut right) = (false, false);
            for _ in 0..200 {
                pet.update(dt, &world);
                rescue.update(dt, &world);
                assert_eq!((pet.pos, pet.state), (rescue.pos, rescue.state));
                assert_eq!(rescue.gaze, Vec2::default());
                if pet.state == State::Land {
                    left |= pet.gaze.x < -0.8;
                    right |= pet.gaze.x > 0.8;
                }
                if pet.state == State::Idle {
                    break;
                }
            }
            assert!(left && right);
            assert_eq!(pet.state, State::Idle);
            assert!(pet.time < 0.75);
        }
    }

    #[test]
    fn pointer_placement_yields_to_commands_throws_and_a_second_drag() {
        let world = World {
            work_areas: vec![Rect::new(-1000., 0., 1000., 700.)],
            cursor: Vec2::new(-800., 20.),
            ..World::default()
        };
        let mut p = Pet::new(4, Skin::Claude, Vec2::new(-300., 700.));
        p.drag_to(Vec2::new(100., 800.));
        p.release_from_pointer(Vec2::default());
        p.update(0.02, &world);
        assert_eq!(p.state, State::Land);
        assert_eq!(p.pos, Vec2::new(-24., 700.));
        for (command, state) in [(Command::Sit, State::Sit), (Command::Sleep, State::Sleep)] {
            let mut requested = p.clone();
            requested.command(command, &world);
            for _ in 0..35 {
                requested.update(0.02, &world);
                assert_eq!(requested.state, state);
                assert!(!requested.placement_look);
            }
        }
        let mut lost = p.clone();
        lost.detach_lost_support();
        assert!(!lost.placement_look);
        p.drag_to(Vec2::new(-300., 690.));
        assert!(!p.placement_look);
        p.release_from_pointer(Vec2::new(150., 0.));
        assert_eq!(p.state, State::Thrown);
        assert!(!p.placement_look);
        for _ in 0..20 {
            p.update(0.02, &world);
        }
        assert_eq!(p.state, State::Land);
        assert!(p.gaze.x.abs() < 0.05);
    }

    #[test]
    fn ui_perch_is_freed_for_input_without_teleport_or_changing_cursor() {
        for scale in [0.75, 1.0, 1.5] {
            let mut world = cursor_perch_world();
            let mut pet = Pet::new(71, Skin::Claude, Vec2::new(400.0, 600.0));
            pet.state = State::Sit;
            pet.display_scale = scale;
            pet.ui_surface = Some(world.ui_surfaces[0].clone());
            world.cursor = Vec2::new(420.0, 640.0);
            let before = pet.pos;
            let cursor = world.cursor;
            pet.update_ui_surface(&world);
            assert_eq!(pet.pos, before);
            assert!(pet.ui_surface.is_none());
            assert_eq!(pet.state, State::Jump);
            assert!(pet.vel.x < 0.0 && pet.vel.y < 0.0);
            pet.auto_activities = false;
            pet.auto_reactions = false;
            pet.activity_intensity = 0;
            for _ in 0..720 {
                pet.update(1.0 / 240.0, &world);
            }
            assert!(pet.ui_surface.is_none());
            assert!((pet.pos.y - world.area_at(pet.pos).bottom()).abs() < 1.0);
            assert_eq!(world.cursor, cursor);
        }
    }
    #[test]
    fn cursor_courtesy_respects_manual_hold_sleep_and_screen_edge() {
        let mut world = cursor_perch_world();
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(400.0, 600.0));
        pet.state = State::Sleep;
        pet.ui_surface = Some(world.ui_surfaces[0].clone());
        world.cursor = Vec2::new(420.0, 640.0);
        pet.update_ui_surface(&world);
        assert_eq!(pet.state, State::Sleep);
        pet.state = State::Sit;
        pet.behavior_manual_lock = 3.0;
        pet.update_ui_surface(&world);
        assert!(pet.ui_surface.is_some());
        pet.behavior_manual_lock = 0.0;
        world.ui_surfaces[0].rect = Rect::new(0.0, 600.0, 200.0, 80.0);
        pet.pos.x = 100.0;
        pet.ui_surface = Some(world.ui_surfaces[0].clone());
        world.cursor = Vec2::new(110.0, 640.0);
        pet.update_ui_surface(&world);
        assert!(
            pet.vel.x > 0.0,
            "choose the side with available screen space"
        );
    }
    #[test]
    fn ui_perch_follows_then_falls_when_removed() {
        let mut world = World::default();
        world.ui_surfaces.push(crate::UiSurface {
            owner: 1,
            id: 3,
            rect: Rect::new(100., 400., 200., 30.),
        });
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(160., 400.));
        pet.state = State::Sit;
        pet.ui_surface = Some(world.ui_surfaces[0].clone());
        world.ui_surfaces[0].rect.x += 8.;
        world.ui_surfaces[0].rect.y += 4.;
        pet.update_ui_surface(&world);
        assert_eq!(pet.pos, Vec2::new(168., 404.));
        world.ui_surfaces.clear();
        pet.update_ui_surface(&world);
        assert_eq!(pet.state, State::Fall);
        assert_eq!(pet.pos, Vec2::new(168., 404.));
        assert!(pet.ui_surface.is_none());
    }
    #[test]
    fn shrinking_ui_perch_drops_pet_without_teleport() {
        let mut world = World::default();
        world.ui_surfaces.push(crate::UiSurface {
            owner: 1,
            id: 3,
            rect: Rect::new(100., 400., 200., 30.),
        });
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(160., 400.));
        pet.state = State::Idle;
        pet.ui_surface = Some(world.ui_surfaces[0].clone());
        world.ui_surfaces[0].rect.w = 50.;
        pet.update_ui_surface(&world);
        assert_eq!(pet.state, State::Fall);
        assert_eq!(pet.pos, Vec2::new(160., 400.));
    }
    #[test]
    fn manual_climb_in_midair_away_from_grip_is_ignored_through_landing() {
        let w = support_world(Rect::new(0., 0., 1000., 300.), 200.);
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(100., 230.));
        p.state = State::Fall;
        p.vel.y = 50.;
        p.command(Command::Climb, &w);
        assert_eq!(p.state, State::Fall);
        assert_eq!(p.vel.y, 50.);
        for _ in 0..120 {
            p.update(1. / 240., &w);
            assert!(p.manual_climb.is_none() && p.surface.is_none());
            assert_ne!(p.state, State::Climb);
        }
        assert_eq!(p.pos.y, 300.);
        assert_eq!(p.pos.x, 100.);
    }

    #[test]
    fn manual_climb_below_floating_window_keeps_height_until_ascent() {
        let w = support_world(Rect::new(0., 0., 1000., 600.), 200.);
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(100., 600.));
        p.state = State::Idle;
        p.command(Command::Climb, &w);
        for _ in 0..2200 {
            let y = p.pos.y;
            let climbing = p.state == State::Climb;
            p.update(1. / 240., &w);
            if climbing {
                assert!((y - p.pos.y - 65. / 240.).abs() < 1e-6);
            } else {
                assert_eq!(p.pos.y, 600.);
            }
            if p.pos.y < 300. {
                break;
            }
        }
        assert!(p.pos.y < 300. && p.state == State::Climb);
    }

    #[test]
    fn manual_climb_cancels_without_claiming_target_support() {
        for reason in [
            "sit", "sleep", "wander", "drag", "close", "move", "minimize", "support", "tower",
            "tumble", "greeting",
        ] {
            let mut world = support_world(Rect::new(0., 0., 1000., 300.), 200.);
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(100., 300.));
            p.state = State::Idle;
            p.frequencies.exploration = 0;
            p.command(Command::Climb, &world);
            p.update(1. / 240., &world);
            assert!(p.manual_climb.is_some() && p.pos.x > 100.);
            assert_eq!(p.facing, 1.);
            let before = p.pos;
            match reason {
                "tower" | "greeting" => {
                    use crate::social::{SocialCoordinator, SocialKind};
                    assert_eq!(p.state, State::Run);
                    let mut social = SocialCoordinator::new();
                    let mut friend = Pet::new(2, Skin::Claude, Vec2::new(200., 300.));
                    friend.state = State::Idle;
                    if reason == "tower" {
                        social.request_tower(Some(1));
                    } else {
                        // Pair invitations admit Walk. Approach the left grip from its right.
                        p.pos.x = 360.;
                        p.command(Command::Climb, &world);
                        assert_eq!(p.state, State::Walk);
                        friend.pos.x = 900.;
                        social.request_for(1, Some(SocialKind::Greeting));
                    }
                    let mut pets = [p, friend];
                    social.update(0., &mut pets, &world);
                    [p, _] = pets;
                    assert!(p.social.is_some(), "{reason}");
                    assert!(p.manual_climb.is_none());
                }
                "tumble" => {
                    assert!(p.start_tumble(
                        Knock {
                            direction: -1.,
                            strength: 600.
                        },
                        true,
                        false
                    ));
                    assert!(p.manual_climb.is_none());
                }
                "sit" => p.command(Command::Sit, &world),
                "sleep" => p.command(Command::Sleep, &world),
                "wander" => p.command(Command::Wander, &world),
                "drag" => p.drag_to(p.pos),
                "close" => world.windows.clear(),
                "move" => world.windows[0].rect.x += 1.,
                "minimize" => world.windows[0].rect.w = 0.,
                _ => world.work_areas[0].h += 200.,
            }
            p.update(1. / 240., &world);
            assert!(p.manual_climb.is_none(), "{reason}");
            assert!(p.surface.is_none() && p.surface_id.is_none() && p.surface_prev.is_none());
            assert!(p.ui_surface.is_none() && !p.climb_front && !p.corner_rollover);
            assert_ne!(p.state, State::Climb);
            match reason {
                "sit" => assert_eq!(p.state, State::Sit),
                "sleep" => assert_eq!(p.state, State::Sleep),
                "drag" => assert!(p.dragging),
                "support" => assert_eq!(p.state, State::Fall),
                "tower" => assert!(p.social.is_some() && p.pos.x == before.x),
                "greeting" => assert!(p.state == State::Run && p.pos.x > 360.),
                "tumble" => {
                    assert_eq!(p.state, State::Thrown);
                    assert!(p.pos.y < before.y && p.vel.y > -360. && p.vel.y < 0.);
                }
                _ => (),
            }
        }
    }
    #[test]
    fn manual_climb_transfers_ui_support_to_window() {
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        world.ui_surfaces.push(crate::UiSurface {
            owner: 9,
            id: 3,
            rect: Rect::new(280., 250., 440., 30.),
        });
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(500., 250.));
        pet.state = State::Idle;
        pet.ui_surface = Some(world.ui_surfaces[0].clone());
        pet.command(Command::Climb, &world);
        pet.update(1. / 240., &world);
        assert!(pet.pos.x > 500. && pet.ui_surface.is_some());
        for _ in 0..480 {
            if pet.state == State::Climb {
                break;
            }
            pet.update(1. / 240., &world);
        }
        assert_eq!(pet.state, State::Climb);
        assert!(pet.ui_surface.is_none());
        assert_eq!(pet.surface_id, Some(9));
        pet.update(1.0 / 240.0, &world);
        assert_eq!(pet.state, State::Climb);
        assert_eq!(pet.surface_id, Some(9));
    }
    #[test]
    fn falling_pet_lands_on_ui_perch() {
        let mut world = World::default();
        world.windows.push(crate::WindowInfo {
            id: 1,
            rect: Rect::new(0., 0., 800., 800.),
            title: String::new(),
            active: true,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: false,
        });
        world.ui_surfaces.push(crate::UiSurface {
            owner: 1,
            id: 3,
            rect: Rect::new(100., 400., 200., 30.),
        });
        let mut pet = Pet::new(1, Skin::Claude, Vec2::new(160., 395.));
        pet.state = State::Fall;
        pet.vel.y = 300.;
        pet.update_motion(0.05, &world);
        assert_eq!(pet.pos.y, 400.);
        assert_eq!(pet.ui_surface.as_ref().map(|s| s.id), Some(3));
    }

    fn shifted_window(dx: f64, setup: impl FnOnce(&mut Pet)) -> Pet {
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 200.));
        p.state = State::Idle;
        p.surface = Some(0);
        p.surface_id = Some(9);
        p.surface_prev = Some(world.windows[0].rect);
        setup(&mut p);
        world.windows_sampled_at = Some(Instant::now());
        p.update_window_motion(&world);
        world.windows_sampled_at = world
            .windows_sampled_at
            .map(|at| at + std::time::Duration::from_millis(33));
        world.windows[0].rect.x += dx;
        p.update_window_motion(&world);
        p
    }

    #[test]
    fn balance_goes_on_over_a_second_shift_and_ends_with_a_jump() {
        let mut p = shifted_window(12., |p| p.state_duration = 10.);
        assert!(p.balance_pose().is_some());
        p.time += 2. / 12.;
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        world.windows[0].rect.x += 12.;
        p.update(1. / 240., &world);
        assert!(p.balance_pose().is_some());
        let before = p.pos;
        p.jump();
        assert_eq!(p.state, State::Jump);
        assert!(p.balance_pose().is_none());
        for _ in 0..500 {
            p.update(1. / 240., &world);
            if p.state == State::Land {
                break;
            }
        }
        assert_eq!(p.state, State::Land);
        assert_eq!(p.pos.y, before.y);
        assert!(p.squash > 0.375);
        assert!(p.balance_pose().is_none());
        assert!(p.corner_grip().is_none());
    }

    #[test]
    fn counterbalance_tracks_the_window_without_touching_feet_or_velocity() {
        for dx in [-40., -6., 6., 40.] {
            let mut p = shifted_window(dx, |_| {});
            assert_eq!(p.pos, Vec2::new(500. + dx, 200.));
            assert_eq!(p.vel, Vec2::default());
            assert_eq!(p.state, State::Idle);
            assert_eq!(p.balance_offset(), -dx.signum());
            p.time += 0.6;
            assert_eq!(p.balance_offset(), 0.);
        }
        for dx in [-46., -2., 2., 46.] {
            let p = shifted_window(dx, |_| {});
            assert_eq!(p.balance_offset(), 0.);
            if dx.abs() > 45. {
                assert_eq!(p.state, State::Thrown);
            }
        }
    }

    #[test]
    fn counterbalance_respects_busy_pets_quiet_mode_and_lost_support() {
        for state in [
            State::Sleep,
            State::Social,
            State::Run,
            State::Activity,
            State::Sit,
        ] {
            assert_eq!(
                shifted_window(10., |p| p.state = state).balance_offset(),
                0.
            );
        }
        assert_eq!(
            shifted_window(10., |p| p.quiet_mode = true).balance_offset(),
            0.
        );
        assert_eq!(
            shifted_window(10., |p| p.auto_reactions = false).balance_offset(),
            0.
        );
        assert_eq!(
            shifted_window(10., |p| p.dragging = true).balance_offset(),
            0.
        );
        let mut p = shifted_window(10., |_| {});
        p.surface_id = Some(99);
        assert_eq!(p.balance_offset(), 0.);
        p.surface_id = Some(9);
        p.command(Command::Wander, &World::default());
        assert_eq!(p.balance_offset(), 0.);
    }

    #[test]
    fn counterbalance_survives_simulation_steps_and_ignores_icons_and_resizes() {
        for (icon, resize) in [(true, false), (false, true), (false, false)] {
            let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
            world.windows[0].is_desktop_icon = icon;
            let mut pet = shifted_window(0., |p| p.state_duration = 10.);
            world.windows_sampled_at = pet
                .window_motion_sample
                .map(|sample| sample.at + std::time::Duration::from_millis(33));
            world.windows[0].rect.x += 12.;
            if resize {
                world.windows[0].rect.w += 8.;
            }
            for step in 0..131 {
                pet.update(1. / 240., &world);
                // Windows carry it. An icon goes away from under it.
                let x = if icon { 500. } else { 512. };
                assert_eq!(pet.pos, Vec2::new(x, 200.));
                if icon || resize || step >= 122 {
                    assert_eq!(pet.balance_offset(), 0.);
                } else if step < 119 {
                    assert_eq!(pet.balance_offset(), -1.);
                }
            }
        }
    }

    #[test]
    fn counterbalance_has_one_planted_side_a_mirrored_lift_and_a_settle() {
        let mut renderer = crate::render::Renderer::new().unwrap();
        let feet = crate::render::FEET_Y as usize - 1;
        let width = crate::render::WIDTH;
        let middle = crate::render::FEET_X as usize;
        for facing in [-1., 1.] {
            for dx in [-10., 10.] {
                let mut pet = shifted_window(dx, |p| p.facing = facing);
                let mut control = pet.clone();
                control.counterbalance = None;
                let anchors = (pet.pos, pet.vel, pet.state);
                for step in 0..=6 {
                    pet.time = step as f64 / 12.0;
                    control.time = pet.time;
                    let animated = renderer.frame(&pet, false).pixels.clone();
                    let reference = &renderer.frame(&control, false).pixels;
                    let first = feet * width;
                    let last = first + width;
                    let (planted, lifted) = if dx > 0.0 {
                        (first..first + middle, first + middle..last)
                    } else {
                        (first + middle..last, first..first + middle)
                    };
                    assert_eq!(animated[planted.clone()], reference[planted]);
                    if (1..=4).contains(&step) {
                        assert!(animated[lifted].iter().all(|pixel| *pixel == 0));
                    } else {
                        assert_eq!(animated[lifted.clone()], reference[lifted]);
                    }
                    if step == 0 {
                        // It grows out of the standing pose.
                        assert_eq!(&animated, reference);
                    } else if step < 6 {
                        assert_ne!(&animated, reference);
                    } else {
                        assert_eq!(&animated, reference);
                    }
                    assert_eq!((pet.pos, pet.vel, pet.state), anchors);
                }
            }
        }
    }

    #[test]
    fn counterbalance_does_not_restart_mid_step_and_cancels_on_drag_or_loss() {
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        world.windows[0].rect.x += 12.0;
        let start = shifted_window(12.0, |p| p.state_duration = 10.0);
        let mut pet = start.clone();
        pet.time = 0.18;
        world.windows[0].rect.x += 12.0;
        world.windows_sampled_at = pet
            .window_motion_sample
            .map(|sample| sample.at + std::time::Duration::from_millis(33));
        pet.update(1.0 / 240.0, &world);
        assert_eq!(pet.balance_pose(), Some((-1., 2, BalancePace::Medium)));
        assert_eq!(pet.pos.x, 524.0);

        let mut dragged = start;
        dragged.drag_to(Vec2::new(550., 180.));
        assert_eq!(dragged.balance_pose(), None);
        world.windows.clear();
        pet.update(1.0 / 240.0, &world);
        assert_eq!(pet.balance_pose(), None);
    }

    #[test]
    fn counterbalance_tiers_use_sample_time_not_displacement_or_tick_rate() {
        use std::time::Duration;
        for direction in [-1., 1.] {
            for (ms, expected) in [
                (100, BalancePace::Slow),
                (33, BalancePace::Medium),
                (16, BalancePace::Fast),
            ] {
                let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
                let mut pet = shifted_window(0., |p| p.state_duration = 10.);
                world.windows[0].rect.x += direction * 12.;
                world.windows_sampled_at = pet
                    .window_motion_sample
                    .map(|s| s.at + Duration::from_millis(ms));
                pet.update(1.0 / 240.0, &world);
                assert_eq!(pet.balance_pose(), Some((-direction, 0, expected)));
                assert_eq!(pet.pos.x, 500. + 12. * direction);

                // A later identical snapshot cannot bump or restart the cue.
                let old_start = pet.counterbalance.unwrap().started;
                for _ in 0..3 {
                    pet.update(1.0 / 120.0, &world);
                    assert_eq!(pet.counterbalance.unwrap().started, old_start);
                    assert_eq!(pet.pos.x, 500. + 12. * direction);
                }
            }
        }
    }

    #[test]
    fn counterbalance_tiers_produce_distinct_silhouettes_without_lifting_the_plant() {
        use std::time::Duration;
        let mut renderer = crate::render::Renderer::new().unwrap();
        let w = crate::render::WIDTH;
        let floor = (crate::render::FEET_Y as usize - 1) * w;
        let middle = floor + crate::render::FEET_X as usize;
        for facing in [-1., 1.] {
            for direction in [-1., 1.] {
                let mut pixels = Vec::new();
                for (ms, lifts) in [(100, false), (33, true), (16, true)] {
                    let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
                    let mut pet = shifted_window(0., |p| {
                        p.state_duration = 10.;
                        p.facing = facing;
                    });
                    world.windows[0].rect.x += direction * 12.;
                    world.windows_sampled_at = pet
                        .window_motion_sample
                        .map(|s| s.at + Duration::from_millis(ms));
                    pet.update(1.0 / 240.0, &world);

                    pet.time += 2.0 / 12.0;
                    let pose = renderer.frame(&pet, false).pixels.clone();
                    let mut control = pet.clone();
                    control.counterbalance = None;
                    let neutral = &renderer.frame(&control, false).pixels;
                    let (plant, free) = if direction > 0.0 {
                        (floor..middle, middle..floor + w)
                    } else {
                        (middle..floor + w, floor..middle)
                    };
                    assert_eq!(pose[plant.clone()], neutral[plant]);
                    if lifts {
                        assert!(pose[free].iter().all(|p| *p == 0));
                    } else {
                        assert_eq!(pose[free.clone()], neutral[free]);
                    }
                    assert_ne!(&pose, neutral);
                    pixels.push(pose);

                    pet.time += 6.0 / 12.0;
                    control.time = pet.time;
                    let settled = renderer.frame(&pet, false).pixels.clone();
                    assert_eq!(&settled, &renderer.frame(&control, false).pixels);
                }
                assert_ne!(pixels[0], pixels[1]);
                assert_ne!(pixels[1], pixels[2]);
                assert_ne!(pixels[0], pixels[2]);
            }
        }
    }

    #[test]
    fn counterbalance_fast_returning_foot_is_edge_connected_to_its_hip() {
        let mut renderer = crate::render::Renderer::new().unwrap();
        for facing in [-1.0, 1.0] {
            for dx in [-30.0, 30.0] {
                let mut pet = shifted_window(dx, |p| p.facing = facing);
                pet.time += 4.0 / 12.0;
                assert_eq!(
                    pet.balance_pose(),
                    Some((-dx.signum(), 4, BalancePace::Fast))
                );
                let frame = renderer.frame(&pet, false);
                let solid = |i: usize| frame.pixels[i] >> 24 != 0;
                let mut seen = vec![false; frame.pixels.len()];
                let start = (0..frame.pixels.len()).find(|i| solid(*i)).unwrap();
                let mut queue = VecDeque::from([start]);
                seen[start] = true;
                while let Some(i) = queue.pop_front() {
                    let (x, y) = (i % frame.width, i / frame.width);
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let Some(xx) = x.checked_add_signed(dx).filter(|x| *x < frame.width) else {
                            continue;
                        };
                        let Some(yy) = y.checked_add_signed(dy).filter(|y| *y < frame.height)
                        else {
                            continue;
                        };
                        let k = yy * frame.width + xx;
                        if !seen[k] && solid(k) {
                            seen[k] = true;
                            queue.push_back(k);
                        }
                    }
                }
                assert!((0..seen.len()).all(|i| !solid(i) || seen[i]));
            }
        }
    }

    #[test]
    fn counterbalance_rejects_jitter_and_stale_samples_without_masking_a_throw() {
        use std::time::Duration;
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        let mut pet = shifted_window(0., |p| p.state_duration = 10.);
        let at = pet.window_motion_sample.unwrap().at;
        for (i, x) in [351., 350., 351., 350.].into_iter().enumerate() {
            world.windows[0].rect.x = x;
            world.windows_sampled_at = Some(at + Duration::from_millis((i as u64 + 1) * 33));
            pet.update(1.0 / 240.0, &world);
            assert_eq!(pet.balance_pose(), None);
        }

        world.windows[0].rect.x = 362.;
        world.windows_sampled_at = Some(at + Duration::from_millis(450));
        pet.update(1.0 / 240.0, &world);
        assert_eq!(pet.balance_pose(), None);
        assert_eq!(pet.pos.x, 512.);

        world.windows[0].rect.x = 410.;
        world.windows_sampled_at = Some(at + Duration::from_millis(483));
        pet.update(1.0 / 240.0, &world);
        assert_eq!(pet.balance_pose(), None);
        assert_eq!(pet.state, State::Thrown);
    }

    #[test]
    fn counterbalance_slower_than_six_pixels_needs_two_coherent_samples() {
        use std::time::Duration;
        let mut world = support_world(Rect::new(0., 0., 1000., 1000.), 200.);
        let mut pet = shifted_window(0., |p| p.state_duration = 10.);
        let at = pet.window_motion_sample.unwrap().at;
        for i in 1..=2 {
            world.windows[0].rect.x = 350. + 3. * i as f64;
            world.windows_sampled_at = Some(at + Duration::from_millis(i * 33));
            pet.update(1.0 / 240.0, &world);
            let expected = (i == 2).then_some((-1., 0, BalancePace::Slow));
            assert_eq!(pet.balance_pose(), expected);
        }
    }

    fn support_world(area: Rect, platform_y: f64) -> World {
        World {
            work_areas: vec![area],
            windows: vec![WindowInfo {
                id: 9,
                rect: Rect::new(350.0, platform_y, 300.0, 100.0),
                title: String::new(),
                active: false,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            }],
            ..World::default()
        }
    }

    #[test]
    fn cursor_greeting_requires_real_reversals_at_multiple_frame_rates() {
        for fps in [30, 60, 120, 240] {
            let mut gesture = CursorGreeting::default();
            let mut detected = false;
            for frame in 0..fps {
                let t = frame as f64 / fps as f64;
                let x = 500.0 + 35.0 * (t * std::f64::consts::TAU * 2.5).sin();
                detected |= gesture.sample(1.0 / fps as f64, x);
            }
            assert!(detected, "gesture must work at {fps} Hz");
            for mode in 0..3 {
                let mut gesture = CursorGreeting::default();
                for frame in 0..fps * 3 {
                    let x = match mode {
                        0 => 500.0,
                        1 => 500.0 + (frame % 2) as f64 * 4.0,
                        _ => 500.0 + frame as f64,
                    };
                    assert!(!gesture.sample(1.0 / fps as f64, x));
                }
            }
        }
    }
    #[test]
    fn nearby_greeting_respects_cooldown_distance_and_busy_states() {
        let mut world = World::default();
        let mut pet = Pet::new(15, Skin::Claude, Vec2::new(500.0, 1040.0));
        pet.state = State::Idle;
        let gesture = |pet: &mut Pet, world: &mut World, far: bool| {
            let mut waved = false;
            for frame in 0..120 {
                let t = frame as f64 / 120.0;
                world.cursor = Vec2::new(
                    pet.pos.x
                        + if far { 500.0 } else { 80.0 }
                        + 35.0 * (t * std::f64::consts::TAU * 2.5).sin(),
                    pet.pos.y - 35.0,
                );
                pet.update_reactions(1.0 / 120.0, world);
                waved |= pet.state == State::Wave;
            }
            waved
        };
        assert!(!gesture(&mut pet, &mut world, true));
        assert!(gesture(&mut pet, &mut world, false));
        pet.state = State::Idle;
        assert!(!gesture(&mut pet, &mut world, false));
        pet.cursor_greeting_cooldown = 0.0;
        pet.reaction_cooldown = 0.0;
        pet.state = State::Sleep;
        assert!(!gesture(&mut pet, &mut world, false));
        pet.state = State::Idle;
        pet.auto_reactions = false;
        assert!(!gesture(&mut pet, &mut world, false));
        pet.auto_reactions = true;
        pet.behavior_manual_lock = 5.0;
        assert!(!gesture(&mut pet, &mut world, false));
        pet.behavior_manual_lock = 0.0;
        pet.activity_intensity = 0;
        assert!(!gesture(&mut pet, &mut world, false));
    }
    #[test]
    fn adaptive_window_hop_reaches_high_platforms_and_respects_ceiling() {
        let mut pet = Pet::new(9, Skin::Claude, Vec2::new(400.0, 1100.0));
        pet.state = State::Idle;
        pet.display_scale = 1.5;
        let high = support_world(Rect::new(0.0, 0.0, 1000.0, 1100.0), 300.0);
        assert!(pet.try_start_window_jump(&high));
        assert_eq!(pet.state, State::Crouch);
        for _ in 0..6 {
            pet.update(0.05, &high);
        }
        assert!(pet.vel.y < -1_650.0);

        let mut pet = Pet::new(10, Skin::Claude, Vec2::new(400.0, 1100.0));
        pet.state = State::Idle;
        let constrained = support_world(Rect::new(0.0, 700.0, 1000.0, 400.0), 720.0);
        assert!(!pet.try_start_window_jump(&constrained));
    }
}

#[cfg(test)]
#[path = "engine_climb_tests.rs"]
mod climb_tests;

#[cfg(test)]
#[path = "engine_cursor_tests.rs"]
mod cursor_event_tests;
