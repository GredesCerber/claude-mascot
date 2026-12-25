//! What a pet makes of the window it stands before or on: it leafs through a
//! folder, reads along, knocks, polishes the pane. It knows where a window is,
//! whether it is one of the file manager and whether it is still there, and
//! nothing about what is in it.
use super::{Pet, State, WALK_SPEED};
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;
use crate::{Rect, Vec2, WindowInfo, World};

/// Seconds of standing about, on average, until it has such an idea.
const WAITS: f64 = 5.0;
/// From one to the next at the usual intensity.
const REST: f64 = 24.0;
/// It needs so much of the window to both sides.
const ROOM: f64 = 62.0;
/// The user types for so long before a pet types along, and it decides so
/// quickly then.
const BUSY: f64 = 6.0;
const JOINS: f64 = 3.0;
/// How long a glance at the window behind it holds.
const GLANCE: f64 = 0.2;
/// So far it walks for a folder that has just been opened.
const ERRAND: f64 = 420.0;

/// On its way to a window, to play there.
#[derive(Clone, Copy, Debug)]
struct Errand {
    /// None: any it gets onto, since it climbs.
    window: Option<usize>,
    /// Later than that nobody remembers what for.
    until: f64,
    /// The user wants to see it, whatever the settings say.
    asked: bool,
}

/// What it remembers about windows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowPlay {
    rest: f64,
    /// The window it is busy with.
    at: Option<usize>,
    errand: Option<Errand>,
    last: Option<Answer>,
    /// What it will say, and when.
    line: Option<(SpeechEvent, f64)>,
    /// How many there have been.
    times: u64,
    /// The window it stands before while it has nothing to do, and when it
    /// looks round again.
    face: Option<usize>,
    look: f64,
    /// How long the user has been typing, and until it types along again.
    typing: f64,
    types_rest: f64,
}

impl WindowPlay {
    pub const NEW: Self = Self {
        rest: 10.0,
        at: None,
        errand: None,
        last: None,
        line: None,
        times: 0,
        face: None,
        look: 0.0,
        typing: 0.0,
        types_rest: 20.0,
    };
}

fn is_gag(answer: Answer) -> bool {
    matches!(
        answer,
        Answer::Leaf
            | Answer::Dive
            | Answer::Read(_)
            | Answer::Magnify
            | Answer::Knock
            | Answer::Polish
    )
}

impl Pet {
    /// The topmost window behind the chest of a pet at `x` on this support.
    fn face_behind<'a>(&self, x: f64, world: &'a World) -> Option<&'a WindowInfo> {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let chest = Vec2::new(x, self.pos.y - 34.0 * scale);
        world
            .windows
            .iter()
            .rev()
            .filter(|w| !w.is_desktop_icon)
            .find(|w| w.rect.is_valid() && w.rect.contains(chest))
    }

    /// The same, if there is enough of it to play with.
    fn window_behind<'a>(&self, x: f64, world: &'a World) -> Option<&'a WindowInfo> {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let front = self.face_behind(x, world)?;
        let room = ROOM * scale;
        let fits = x - room >= front.rect.x
            && x + room <= front.rect.right()
            && self.pos.y - 100.0 * scale >= front.rect.y
            && self.pos.y - 12.0 * scale <= front.rect.bottom();
        (fits && !front.fullscreen).then_some(front)
    }

    /// The window it stands on, or else the one behind it.
    fn window_at_hand<'a>(&self, world: &'a World) -> Option<(&'a WindowInfo, bool)> {
        if self.ui_surface.is_some() {
            return None;
        }
        if let Some(i) = self.current_surface_index(world) {
            let w = &world.windows[i];
            let room = ROOM * self.display_scale.clamp(0.5, 3.0);
            let fits = self.pos.x - room >= w.rect.x && self.pos.x + room <= w.rect.right();
            return (fits && !w.is_desktop_icon).then_some((w, true));
        }
        self.window_behind(self.pos.x, world).map(|w| (w, false))
    }

    /// Something it has not just done, that suits the window.
    fn window_idea(&mut self, files: bool, on_top: bool) -> Answer {
        let way = (self.window_play.times % 3) as u8;
        let ideas: &[Answer] = match (files, on_top) {
            (true, _) => &[Answer::Leaf, Answer::Dive],
            (false, true) => &[Answer::Magnify, Answer::Knock],
            (false, false) => &[
                Answer::Read(way),
                Answer::Knock,
                Answer::Read(way),
                Answer::Magnify,
                Answer::Polish,
            ],
        };
        let kind = |answer: Answer| std::mem::discriminant(&answer);
        let last = self.window_play.last.map(kind);
        let others: Vec<_> = ideas
            .iter()
            .copied()
            .filter(|&idea| Some(kind(idea)) != last)
            .collect();
        others[(self.random() * others.len() as f64) as usize % others.len()]
    }

    fn play_at(&mut self, id: usize, files: bool, on_top: bool) {
        let idea = self.window_idea(files, on_top);
        let line = match idea {
            Answer::Leaf => Some((SpeechEvent::FolderOpened, 0.4)),
            Answer::Dive => Some((SpeechEvent::FolderOpened, 3.6)),
            // Snoring says enough.
            Answer::Read(2) => Some((SpeechEvent::ReadWindow, 5.2)),
            Answer::Read(_) => Some((SpeechEvent::ReadWindow, 4.4)),
            Answer::Magnify => Some((SpeechEvent::ReadWindow, 4.6)),
            Answer::Knock => Some((SpeechEvent::KnockWindow, 0.8)),
            Answer::Polish => Some((SpeechEvent::PolishWindow, 3.9)),
            _ => None,
        };
        self.cancel_auto_pursuit();
        self.attention_time = 0.0;
        self.attention_target = None;
        if matches!(idea, Answer::Read(_)) {
            // Lines go from the left to the right.
            self.facing = 1.0;
        }
        self.answer_by_itself(idea);
        let play = &mut self.window_play;
        play.times += 1;
        play.last = Some(idea);
        play.at = Some(id);
        play.errand = None;
        play.line = line;
        let calm = 50.0 / f64::from(self.activity_intensity.clamp(25, 100));
        self.window_play.rest = (REST + 18.0 * self.random()) * calm;
    }

    /// While it is busy with a window: its line, and the shock if somebody
    /// closes it.
    pub(super) fn follow_window_play(&mut self, dt: f64, world: &World) {
        let play = &mut self.window_play;
        play.rest = (play.rest - dt).max(0.0);
        play.types_rest = (play.types_rest - dt).max(0.0);
        play.typing = if world.typing.is_some() {
            play.typing + dt
        } else {
            0.0
        };
        play.look -= dt;
        let Some(id) = play.at else {
            self.misses_window(world);
            return;
        };
        let busy = self.state == State::Watch && self.watch.is_some_and(|w| is_gag(w.1));
        if !busy {
            self.window_play.at = None;
            self.window_play.line = None;
            return;
        }
        if let Some((event, _)) = self
            .window_play
            .line
            .filter(|(_, at)| self.state_time >= *at)
        {
            self.window_play.line = None;
            self.speak(event, 2.4);
        }
        let there = world.windows.iter().any(|w| w.id == id);
        if there && self.surface.is_none() {
            // Dragged away, or another one is in front of it.
            let face = self.face_behind(self.pos.x, world);
            if face.is_none_or(|w| w.id != id) {
                self.window_play.at = None;
                self.window_play.line = None;
                self.end_watch();
            }
        } else if !there && self.has_support(world) {
            self.window_play.at = None;
            self.window_play.line = None;
            self.hush();
            self.set_state(State::Idle, 0.0);
            self.answer_by_itself(Answer::Startle);
            self.speak(SpeechEvent::WindowClosed, 2.4);
        }
    }

    /// The window behind it has been closed or minimized: where did it go?
    fn misses_window(&mut self, world: &World) {
        if self.window_play.look > 0.0 {
            return;
        }
        self.window_play.look = GLANCE;
        let before = self.window_play.face.take();
        if self.state != State::Idle || !self.auto_reactions || self.quiet_mode {
            return;
        }
        self.window_play.face = self.window_at_hand(world).map(|(w, _)| w.id);
        let gone = before.is_some_and(|id| !world.windows.iter().any(|w| w.id == id));
        if gone
            && self.reaction_cooldown <= 0.0
            && self.activity_intensity > 0
            && self.behavior_manual_lock <= 0.0
            && self.social_motion.is_none()
            && self.eligible_for_reaction(world)
        {
            self.reaction_cooldown = 12.0;
            self.answer_by_itself(Answer::Startle);
            self.speak(SpeechEvent::WindowClosed, 2.4);
        }
    }

    /// The user has been typing for a while: out with its own laptop.
    fn types_along(&mut self, dt: f64, world: &World) -> bool {
        let Some(zone) = world.typing else {
            return false;
        };
        let caret = Vec2::new(zone.x + zone.w / 2.0, zone.y + zone.h / 2.0);
        if self.window_play.typing < BUSY
            || self.window_play.types_rest > 0.0
            || world.area_at(caret) != world.area_at(self.pos)
            || !self.random_chance(dt / JOINS)
        {
            return false;
        }
        self.window_play.types_rest = 60.0 + 60.0 * self.random();
        self.set_state(State::Laptop, 10.0);
        self.speak(SpeechEvent::TypeAlong, 2.4);
        true
    }

    /// It has arrived where it wanted to play, or something else has come up.
    /// True if it plays now.
    pub(super) fn ends_errand(&mut self, world: &World) -> bool {
        let Some(errand) = self.window_play.errand else {
            return false;
        };
        let busy = self.social.is_some()
            || self.dragging
            || self.chase
            || self.time > errand.until
            || !errand.asked
                && (!self.auto_reactions || self.quiet_mode || self.activity_intensity == 0);
        let on_its_way = match errand.window {
            Some(_) => self.aside.is_some(),
            None => {
                self.aside.is_some()
                    || matches!(
                        self.state,
                        State::Walk
                            | State::Run
                            | State::Approach
                            | State::Crouch
                            | State::Jump
                            | State::Land
                            | State::Climb
                            | State::Ledge
                    )
            }
        };
        if busy || self.state != State::Idle && !on_its_way {
            self.window_play.errand = None;
            return false;
        }
        if self.state != State::Idle || on_its_way {
            return false;
        }
        let wanted = |w: &WindowInfo| errand.window.is_none_or(|id| id == w.id);
        if let Some((w, on_top)) = self.window_at_hand(world).filter(|(w, _)| wanted(w)) {
            self.play_at(w.id, w.is_file_manager, on_top);
            return true;
        }
        // Up there, but still at the edge: a few steps in.
        let top = self.current_surface_index(world);
        let rect = top.map(|i| world.windows[i].rect);
        let room = (ROOM + 4.0) * self.display_scale.clamp(0.5, 3.0);
        let wide = |rect: &Rect| errand.window.is_none() && rect.w >= 2.0 * room;
        // It has tried that walk already, and something is in the way.
        let barred = self.aside_rest > 0.0;
        match rect.filter(|rect| wide(rect) && !barred) {
            Some(rect) => {
                self.behavior_manual_lock = 0.0;
                self.walk_aside(self.pos.x.clamp(rect.x + room, rect.right() - room));
            }
            None if errand.window.is_none() && self.surface.is_none() => {}
            None => self.window_play.errand = None,
        }
        false
    }

    /// An idle moment. True if it has begun something. Without a window near
    /// it or somebody who types nothing happens here, not even a random number is drawn.
    pub(super) fn plays_with_window(&mut self, dt: f64, world: &World) -> bool {
        if !self.auto_reactions || self.quiet_mode || self.activity_intensity == 0 {
            return false;
        }
        if self.types_along(dt, world) {
            return true;
        }
        if self.window_play.rest > 0.0 {
            return false;
        }
        let Some((w, on_top)) = self.window_at_hand(world) else {
            return false;
        };
        let eager = f64::from(self.activity_intensity.min(100)) / 50.0;
        if !self.random_chance(dt / WAITS * eager) {
            return false;
        }
        self.play_at(w.id, w.is_file_manager, on_top);
        true
    }

    /// The user has opened a folder, or gone on to another one in the same
    /// window. If it is at hand the pet has a look, and if it is not far it
    /// goes there first. A new window is always of interest; for the next
    /// folder in it the pet takes its usual rest.
    pub(super) fn looks_into_folder(&mut self, id: usize, new: bool, world: &World) -> bool {
        if !new && self.window_play.rest > 0.0
            || !self.auto_activities
            || self.quiet_mode
            || self.activity_intensity == 0
            || self.behavior_manual_lock > 0.0
            || self.social_motion.is_some()
            || self.has_exploration_route()
        {
            return false;
        }
        if let Some((w, on_top)) = self.window_at_hand(world).filter(|(w, _)| w.id == id) {
            self.play_at(id, w.is_file_manager, on_top);
            return true;
        }
        // Not everybody at once.
        if self.company && !self.random_chance(0.5) {
            return false;
        }
        self.walk_to_window(id, false, world)
    }

    /// Off to a place before this window, on the floor it stands on.
    fn walk_to_window(&mut self, id: usize, asked: bool, world: &World) -> bool {
        if self.surface.is_some() || self.ui_surface.is_some() {
            return false;
        }
        let Some(rect) = world.windows.iter().find(|w| w.id == id).map(|w| w.rect) else {
            return false;
        };
        let scale = self.display_scale.clamp(0.5, 3.0);
        let (left, right) = (
            rect.x + (ROOM + 4.0) * scale,
            rect.right() - (ROOM + 4.0) * scale,
        );
        if left > right {
            return false;
        }
        // Friends who come as well stand side by side.
        let aside = if self.company {
            92.0 * scale * (self.id % 4) as f64
        } else {
            0.0
        };
        let x = if self.pos.x < left {
            (left + aside).min(right)
        } else if self.pos.x > right {
            (right - aside).max(left)
        } else {
            self.pos.x
        };
        let far = (x - self.pos.x).abs();
        let to = Vec2::new(x, self.pos.y);
        if !asked && (self.pos.x.clamp(left, right) - self.pos.x).abs() > ERRAND * scale
            || world.area_at(to) != world.area_at(self.pos)
            || self.window_behind(x, world).is_none_or(|w| w.id != id)
            || self.sweeps_typing(world, to, 0.0)
        {
            return false;
        }
        self.window_play.errand = Some(Errand {
            window: Some(id),
            until: self.time + far / WALK_SPEED + 3.0,
            asked,
        });
        self.walk_aside(x);
        true
    }

    /// The user wants to see that. Without a window it can stand before it
    /// climbs one.
    pub fn play_with_window(&mut self, world: &World) {
        self.command(super::Command::Wander, world);
        self.behavior_manual_lock = 0.0;
        if self.state != State::Idle {
            return;
        }
        self.hush();
        if let Some((w, on_top)) = self.window_at_hand(world) {
            self.play_at(w.id, w.is_file_manager, on_top);
            return;
        }
        let mut near: Vec<_> = world
            .windows
            .iter()
            .filter(|w| !w.is_desktop_icon && w.rect.is_valid())
            .map(|w| {
                let x = self.pos.x.clamp(w.rect.x, w.rect.right());
                ((x - self.pos.x).abs(), w.id)
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, id) in near {
            if self.walk_to_window(id, true, world) {
                return;
            }
        }
        let before = self.state;
        self.command(super::Command::Climb, world);
        if self.state == before && !self.climbs_on_request() {
            // It is up there already, and there is no room to play.
            self.speak(SpeechEvent::SocialNoRoom, 2.5);
            return;
        }
        self.window_play.errand = Some(Errand {
            window: None,
            until: self.time + 60.0,
            asked: true,
        });
    }
}
