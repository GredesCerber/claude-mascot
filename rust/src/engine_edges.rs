//! On a window that the user drags, behind the edge of one that stands on the
//! floor, and beside a mouse that lies still. It knows where windows and the
//! mouse are, and nothing else; it touches neither.
use super::{covered, Pet, State, EDGE_AT, MAX_SUPPORT_STEP, POINTER_AT, WALK_SPEED};
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;
use crate::{Rect, Vec2, World};

/// Stands for the mouse among the ids of windows that pets have to themselves.
const MOUSE: usize = usize::MAX;
/// So far a window has been dragged until it is a ride, and so long it stands
/// still when the ride is over.
const RIDE: f64 = 240.0;
const STOPS: f64 = 0.6;
/// A stroke of a window that is shaken, and how many make a pet dizzy. One is
/// forgotten in `CALMS` seconds.
const STROKE: f64 = 40.0;
const SHAKEN: f64 = 4.0;
const CALMS: f64 = 0.8;
/// Seconds the mouse lies still until it looks asleep. It may tremble a little.
const ASLEEP: f64 = 6.0;
const TREMBLE: f64 = 3.0;
/// So high over the feet the mouse is within reach, or worth a leap.
const NEAR: std::ops::RangeInclusive<f64> = 12.0..=46.0;
const HIGH: std::ops::RangeInclusive<f64> = 95.0..=420.0;
/// Seconds of standing about, on average, until it has such an idea, and from
/// one to the next at the usual intensity.
const WAITS: f64 = 7.0;
const REST: f64 = 55.0;
/// After a walk that led to nothing, and between two looks round.
const AGAIN: f64 = 12.0;
const GLANCE: f64 = 0.25;
/// So far it goes for that.
const WAY: f64 = 520.0;

/// The window under it, and how it has moved.
#[derive(Clone, Copy, Debug)]
struct Ride {
    window: Option<usize>,
    rect: Rect,
    path: f64,
    still: f64,
    /// Where it goes now, how far already, and how often it has turned round.
    side: f64,
    stroke: f64,
    turns: f64,
    rest: f64,
}

impl Ride {
    const NONE: Self = Self {
        window: None,
        rect: Rect::new(0.0, 0.0, 0.0, 0.0),
        path: 0.0,
        still: 0.0,
        side: 0.0,
        stroke: 0.0,
        turns: 0.0,
        rest: 0.0,
    };

    fn follow(&mut self, now: Option<(usize, Rect)>, scale: f64, dt: f64) {
        self.rest = (self.rest - dt).max(0.0);
        let Some((id, rect)) = now else {
            *self = Self {
                rest: self.rest,
                ..Self::NONE
            };
            return;
        };
        let old = self.rect;
        if self.window != Some(id) || (rect.w - old.w).abs() + (rect.h - old.h).abs() > 0.5 {
            *self = Self {
                window: Some(id),
                rect,
                rest: self.rest,
                ..Self::NONE
            };
            return;
        }
        self.rect = rect;
        self.turns = (self.turns - dt / CALMS).max(0.0);
        let (dx, dy) = (rect.x - old.x, rect.y - old.y);
        if dx.abs() + dy.abs() < 0.5 {
            self.still += dt;
            if self.still > STOPS {
                (self.path, self.stroke, self.turns) = (0.0, 0.0, 0.0);
            }
            return;
        }
        self.still = 0.0;
        if dx.abs() + dy.abs() > MAX_SUPPORT_STEP {
            // Put somewhere else by a program or a key: nobody drags like that.
            (self.path, self.stroke, self.turns) = (0.0, 0.0, 0.0);
            return;
        }
        if dx.abs() < 0.5 {
            return;
        }
        self.path += dx.abs();
        if dx.signum() == self.side {
            self.stroke += dx.abs();
        } else {
            if self.stroke > STROKE * scale {
                self.turns += 1.0;
            }
            self.side = dx.signum();
            self.stroke = dx.abs();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Mouse(Vec2),
    /// The edge of this window at `x`.
    Edge(usize, f64),
}

#[derive(Clone, Copy, Debug)]
struct Errand {
    spot: Spot,
    x: f64,
    /// Later than that nobody remembers what for.
    until: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct EdgePlay {
    ride: Ride,
    /// Where the mouse lies, and how long already.
    mouse: Vec2,
    lies: f64,
    errand: Option<Errand>,
    at: Option<Spot>,
    line: Option<(SpeechEvent, f64)>,
    rest: f64,
    look: f64,
    times: u8,
}

impl EdgePlay {
    pub const NEW: Self = Self {
        ride: Ride::NONE,
        mouse: Vec2::new(0.0, 0.0),
        lies: 0.0,
        errand: None,
        at: None,
        line: None,
        rest: 12.0,
        look: 0.0,
        times: 0,
    };
}

fn is_edge_play(answer: Answer) -> bool {
    matches!(
        answer,
        Answer::Surf(_) | Answer::Dizzy | Answer::Pointer(_) | Answer::Hide(_)
    )
}

impl Pet {
    fn plays_at_edges(&self) -> Option<Answer> {
        let answer = self.watch.filter(|_| self.state == State::Watch)?.1;
        is_edge_play(answer).then_some(answer)
    }

    fn may_play_at_edges(&self, world: &World) -> bool {
        self.auto_reactions
            && !self.quiet_mode
            && self.activity_intensity > 0
            && !world.fullscreen_active()
    }

    /// The window or the mouse that it plays with or is on its way to.
    pub(super) fn edge_claim(&self) -> Option<usize> {
        let play = &self.edge_play;
        match play.at.or(play.errand.map(|errand| errand.spot))? {
            Spot::Mouse(_) => Some(MOUSE),
            Spot::Edge(id, _) => Some(id),
        }
    }

    fn begins_at_edges(&mut self, answer: Answer, at: Option<Spot>, line: (SpeechEvent, f64)) {
        self.cancel_auto_pursuit();
        self.attention_time = 0.0;
        self.attention_target = None;
        self.hush();
        // From one of these to the next: with a clock of its own.
        self.set_state(State::Idle, 0.0);
        self.answer_by_itself(answer);
        let speaks = !self.company || self.random_chance(0.5);
        let play = &mut self.edge_play;
        play.times = play.times.wrapping_add(1);
        play.at = at;
        play.errand = None;
        play.line = speaks.then_some(line);
    }

    /// What it plays with has gone, or has moved.
    fn jumps_back(&mut self, line: SpeechEvent) {
        self.hush();
        self.set_state(State::Idle, 0.0);
        self.answer_by_itself(Answer::Startle);
        self.speak(line, 2.4);
    }

    /// In every step: the mouse, the window under it, its line, and the end of
    /// it all when something moves.
    pub(super) fn follow_edge_play(&mut self, dt: f64, world: &World) {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let under = self
            .current_surface_index(world)
            .map(|i| &world.windows[i])
            .filter(|w| !w.is_desktop_icon && w.rect.is_valid())
            .map(|w| (w.id, w.rect));
        let play = &mut self.edge_play;
        play.rest = (play.rest - dt).max(0.0);
        play.look -= dt;
        play.ride.follow(under, scale, dt);
        let (dx, dy) = (world.cursor.x - play.mouse.x, world.cursor.y - play.mouse.y);
        if dx.hypot(dy) <= TREMBLE {
            play.lies += dt;
        } else {
            play.mouse = world.cursor;
            play.lies = 0.0;
        }

        let playing = self.plays_at_edges();
        if let Some(answer) = playing {
            let line = self.edge_play.line;
            if let Some((event, _)) = line.filter(|(_, at)| self.state_time >= *at) {
                self.edge_play.line = None;
                self.speak(event, 2.4);
            }
            if !self.may_play_at_edges(world) {
                self.end_watch();
            } else if matches!(answer, Answer::Surf(_)) && self.edge_play.ride.still > STOPS {
                self.edge_play.ride.rest = 12.0;
                self.end_watch();
            } else {
                match self.edge_play.at {
                    Some(Spot::Mouse(_)) if self.edge_play.lies == 0.0 => {
                        self.jumps_back(SpeechEvent::PointerMoves);
                    }
                    Some(Spot::Edge(id, x)) if self.edge_play.look <= 0.0 => {
                        self.edge_play.look = GLANCE;
                        let window = world.windows.iter().position(|w| w.id == id);
                        let away = (self.pos.x + self.facing * EDGE_AT * scale - x).abs() > 1.5;
                        match window {
                            None => self.jumps_back(SpeechEvent::WindowClosed),
                            Some(i) if away || !self.hides_it(i, x, self.facing, world) => {
                                self.jumps_back(SpeechEvent::PeekABoo);
                            }
                            Some(_) => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.plays_at_edges().is_none() {
            self.edge_play.at = None;
            self.edge_play.line = None;
        }
        self.rides(world);
    }

    /// The window under it is on the move.
    fn rides(&mut self, world: &World) {
        let ride = self.edge_play.ride;
        let scale = self.display_scale.clamp(0.5, 3.0);
        let shaken = ride.turns >= SHAKEN;
        if ride.rest > 0.0
            || !shaken && ride.path < RIDE * scale
            || !self.may_play_at_edges(world)
            || self.ui_surface.is_some()
            || self.behavior_manual_lock > 0.0
            || self.climbs_on_request()
            || self.has_orders()
            || self.social_motion.is_some()
            || self.dragging
        {
            return;
        }
        let surfs = matches!(self.plays_at_edges(), Some(Answer::Surf(_)));
        if !(self.eligible_for_reaction(world) || surfs && shaken) {
            return;
        }
        if shaken {
            self.edge_play.ride = Ride {
                rest: 10.0,
                ..Ride::NONE
            };
            self.begins_at_edges(Answer::Dizzy, None, (SpeechEvent::WindowShaken, 0.8));
        } else {
            self.edge_play.ride.path = 0.0;
            self.facing = ride.side;
            let way = self.edge_play.times % 2;
            self.begins_at_edges(Answer::Surf(way), None, (SpeechEvent::WindowRide, 0.8));
        }
    }

    /// It has arrived where it wanted to play, or something else has come up.
    /// True if it plays now.
    pub(super) fn ends_edge_errand(&mut self, world: &World) -> bool {
        let Some(errand) = self.edge_play.errand else {
            return false;
        };
        let walks = self.aside == Some(errand.x);
        let taken = self.edge_claim().is_some_and(|id| self.is_taken(id));
        let there = match errand.spot {
            Spot::Mouse(at) => at == self.edge_play.mouse,
            Spot::Edge(id, x) => {
                let inwards = if errand.x < x { 1.0 } else { -1.0 };
                let window = world.windows.iter().position(|w| w.id == id);
                window.is_some_and(|i| self.hides_it(i, x, inwards, world))
            }
        };
        if self.social.is_some()
            || self.dragging
            || self.chase
            || taken
            || !there
            || self.time > errand.until
            || !self.may_play_at_edges(world)
            || self.state != State::Idle && !walks
        {
            self.edge_play.errand = None;
            self.edge_play.rest = AGAIN;
            return false;
        }
        if walks {
            return false;
        }
        self.edge_play.errand = None;
        self.edge_play.rest = AGAIN;
        // A friend may stand there by now.
        if (self.pos.x - errand.x).abs() > 2.0 || !self.finds_room(errand.x, world) {
            return false;
        }
        // Mouse and edge take turns, and so do the two ways of each.
        let way = self.edge_play.times / 2 % 2;
        let calm = 50.0 / f64::from(self.activity_intensity.clamp(25, 100));
        self.edge_play.rest = REST * (1.0 + 0.6 * self.random()) * calm;
        self.behavior_manual_lock = 0.0;
        match errand.spot {
            Spot::Mouse(at) => {
                self.facing = if at.x < self.pos.x { -1.0 } else { 1.0 };
                // To lean on it takes a mouse at the height of an elbow.
                let scale = self.display_scale.clamp(0.5, 3.0);
                let high = (self.pos.y - at.y) / scale + POINTER_AT.1;
                let way = if high + POINTER_AT.1.abs() > 60.0 {
                    2
                } else if high.abs() > 8.0 {
                    0
                } else {
                    way
                };
                let line = (SpeechEvent::PointerRests, 1.0);
                self.begins_at_edges(Answer::Pointer(way), Some(errand.spot), line);
            }
            Spot::Edge(_, x) => {
                self.facing = if x < self.pos.x { -1.0 } else { 1.0 };
                let line = (SpeechEvent::PeekABoo, 5.2);
                self.begins_at_edges(Answer::Hide(way), Some(errand.spot), line);
            }
        }
        true
    }

    /// Whether it can walk there and has the room to play.
    fn finds_room(&self, x: f64, world: &World) -> bool {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let half = 30.0 * scale;
        let area = world.area_at(self.pos);
        let on_top = self.current_surface_index(world).is_none_or(|i| {
            let rect = world.windows[i].rect;
            x - half >= rect.x && x + half <= rect.right()
        });
        let crowded = self
            .friends
            .iter()
            .flatten()
            .any(|&(friend, body)| (friend - x).abs() < half + body);
        let staged = self
            .stages
            .iter()
            .flatten()
            .any(|stage| stage.x < x + half && x - half < stage.right());
        on_top
            && !crowded
            && !staged
            && x - half >= area.x
            && x + half <= area.right()
            && (x - self.pos.x).abs() <= WAY * scale
            && !self.sweeps_typing(world, Vec2::new(x, self.pos.y), 0.0)
    }

    /// Where to stand beside the mouse.
    fn spot_at_mouse(&self, world: &World) -> Option<(Spot, f64)> {
        let mouse = self.edge_play.mouse;
        if self.edge_play.lies < ASLEEP || self.frequencies.cursor == 0 || self.is_taken(MOUSE) {
            return None;
        }
        let scale = self.display_scale.clamp(0.5, 3.0);
        let high = (self.pos.y - mouse.y) / scale;
        if world.area_at(mouse) != world.area_at(self.pos) {
            return None;
        }
        if HIGH.contains(&high) {
            // From right below.
            return self
                .finds_room(mouse.x, world)
                .then_some((Spot::Mouse(mouse), mouse.x));
        }
        if !NEAR.contains(&high) {
            return None;
        }
        let side = if self.pos.x < mouse.x { -1.0 } else { 1.0 };
        [side, -side]
            .into_iter()
            .map(|side| mouse.x + side * POINTER_AT.0 * scale)
            .find(|&x| self.finds_room(x, world))
            .map(|x| (Spot::Mouse(mouse), x))
    }

    /// Whether there is enough of this window behind its edge at `edge` for a
    /// pet that goes in there, from its feet up.
    fn hides_it(&self, i: usize, edge: f64, inwards: f64, world: &World) -> bool {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let window = &world.windows[i];
        let rect = window.rect;
        let at = if inwards > 0.0 { rect.x } else { rect.right() };
        (at - edge).abs() <= 1.0
            && !window.is_desktop_icon
            && !window.fullscreen
            && rect.is_valid()
            && rect.w >= 120.0 * scale
            && rect.y <= self.pos.y - 80.0 * scale
            && rect.bottom() >= self.pos.y - 2.0
            && [4.0, 34.0, 70.0].into_iter().all(|up| {
                let inside = Vec2::new(edge + inwards * 6.0, self.pos.y - up * scale);
                !covered(world, inside, i)
            })
    }

    /// The nearest edge of a window that reaches down to its feet.
    fn spot_at_edge(&self, world: &World) -> Option<(Spot, f64)> {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let on = self.current_surface_index(world);
        let mut best: Option<(f64, Spot, f64)> = None;
        for (i, w) in world.windows.iter().enumerate() {
            let rect = w.rect;
            if on == Some(i) || self.is_taken(w.id) {
                continue;
            }
            for (edge, out) in [(rect.x, -1.0), (rect.right(), 1.0)] {
                let x = edge + out * EDGE_AT * scale;
                let far = (x - self.pos.x).abs();
                let beyond = Vec2::new(edge - out * 60.0 * scale, self.pos.y);
                if best.is_none_or(|b| far < b.0)
                    && self.hides_it(i, edge, -out, world)
                    && world
                        .area_at(self.pos)
                        .contains(Vec2::new(beyond.x, self.pos.y - 1.0))
                    && self.finds_room(x, world)
                {
                    best = Some((far, Spot::Edge(w.id, edge), x));
                }
            }
        }
        best.map(|(_, spot, x)| (spot, x))
    }

    /// An idle moment. True if it sets off. With no still mouse and no edge
    /// near it nothing happens here, not even a random number is drawn.
    pub(super) fn plays_with_edge(&mut self, dt: f64, world: &World) -> bool {
        if self.edge_play.rest > 0.0
            || self.edge_play.errand.is_some()
            || self.aside_rest > 0.0
            || self.edge_play.look > 0.0
            || self.ui_surface.is_some()
            || !self.may_play_at_edges(world)
        {
            return false;
        }
        self.edge_play.look = GLANCE;
        // The one and the other in turn, if there is both.
        let mouse_first = self.edge_play.times.is_multiple_of(2);
        let spot = if mouse_first {
            self.spot_at_mouse(world)
                .or_else(|| self.spot_at_edge(world))
        } else {
            self.spot_at_edge(world)
                .or_else(|| self.spot_at_mouse(world))
        };
        let Some((spot, x)) = spot else {
            return false;
        };
        let eager = f64::from(self.activity_intensity.min(100)) / 50.0;
        if !self.random_chance(GLANCE.max(dt) / WAITS * eager) {
            return false;
        }
        let far = (x - self.pos.x).abs();
        self.edge_play.errand = Some(Errand {
            spot,
            x,
            until: self.time + far / WALK_SPEED + 4.0,
        });
        if far > 1.0 {
            self.walk_aside(x);
        }
        true
    }
}
