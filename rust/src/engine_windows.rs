//! What a pet makes of the window it stands before or on: it leafs through a
//! folder, reads along, knocks, polishes the pane. It knows where a window is,
//! whether it is one of the file manager and whether it is still there, and
//! nothing about what is in it.
use super::{Pet, State};
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;
use crate::{Vec2, WindowInfo, World};

/// Seconds of standing about, on average, until it has such an idea.
const WAITS: f64 = 5.0;
/// From one to the next at the usual intensity.
const REST: f64 = 24.0;
/// It needs so much of the window to both sides.
const ROOM: f64 = 62.0;
/// So far it walks for a folder that has just been opened.
const ERRAND: f64 = 420.0;

/// What it remembers about windows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowPlay {
    rest: f64,
    /// The window it is busy with.
    at: Option<usize>,
    /// On its way to one, and until when that makes sense.
    errand: Option<(usize, f64)>,
    last: Option<Answer>,
    /// What it will say, and when.
    line: Option<(SpeechEvent, f64)>,
    /// How many there have been.
    times: u64,
}

impl WindowPlay {
    pub const NEW: Self = Self {
        rest: 10.0,
        at: None,
        errand: None,
        last: None,
        line: None,
        times: 0,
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
    /// The window whose face is behind a pet at `x` on this support: the
    /// topmost one there, if there is enough of it.
    fn window_behind<'a>(&self, x: f64, world: &'a World) -> Option<&'a WindowInfo> {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let chest = Vec2::new(x, self.pos.y - 34.0 * scale);
        let front = world
            .windows
            .iter()
            .rev()
            .filter(|w| !w.is_desktop_icon)
            .find(|w| w.rect.is_valid() && w.rect.contains(chest))?;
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
        self.window_play.rest = (self.window_play.rest - dt).max(0.0);
        let Some(id) = self.window_play.at else {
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
        if !world.windows.iter().any(|w| w.id == id) && self.has_support(world) {
            self.window_play.at = None;
            self.window_play.line = None;
            self.hush();
            self.set_state(State::Idle, 0.0);
            self.answer_by_itself(Answer::Startle);
            self.speak(SpeechEvent::WindowClosed, 2.4);
        }
    }

    /// An idle moment. True if it has begun something. Without a window near
    /// it nothing happens here, not even a random number is drawn.
    pub(super) fn plays_with_window(&mut self, dt: f64, world: &World) -> bool {
        if let Some((id, until)) = self.window_play.errand {
            if self.time > until {
                self.window_play.errand = None;
            } else if let Some((w, on_top)) = self.window_at_hand(world).filter(|(w, _)| w.id == id)
            {
                self.play_at(id, w.is_file_manager, on_top);
                return true;
            }
        }
        if self.window_play.rest > 0.0
            || !self.auto_reactions
            || self.quiet_mode
            || self.activity_intensity == 0
        {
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

    /// The user has opened a folder. If it is at hand the pet has a look at
    /// once, and if it is not far it goes there first.
    pub(super) fn looks_into_folder(&mut self, id: usize, world: &World) -> bool {
        if !self.auto_activities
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
        self.walk_to_window(id, world)
    }

    /// Off to a place before this window, on the floor it stands on.
    fn walk_to_window(&mut self, id: usize, world: &World) -> bool {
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
        let x = self.pos.x.clamp(left, right);
        let to = Vec2::new(x, self.pos.y);
        if (x - self.pos.x).abs() > ERRAND * scale
            || world.area_at(to) != world.area_at(self.pos)
            || self.window_behind(x, world).is_none_or(|w| w.id != id)
            || self.sweeps_typing(world, to, 0.0)
        {
            return false;
        }
        self.window_play.errand = Some((id, self.time + 14.0));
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
            if self.walk_to_window(id, world) {
                return;
            }
        }
        self.command(super::Command::Climb, world);
    }
}
