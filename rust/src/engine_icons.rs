//! What a pet does on icons of the desktop: it rummages in the recycle bin,
//! looks into folders, knocks at programs. It knows what kind of thing an icon
//! is (`World::icons`), and neither its name nor what is in it.
use super::{covered, valid_rect, Pet, State, BODY_HALF_WIDTH, GRAVITY, RUN_SPEED, WALK_SPEED};
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;
use crate::{IconOutline, Rect, Vec2, World};

/// Seconds of standing on an icon, on average, until it has an idea.
const WAITS: f64 = 2.0;
/// From one play to the next at the usual intensity, and up to so much more.
const REST: (f64, f64) = (25.0, 20.0);
/// From one trip to an icon to the next, likewise.
const TRIP: (f64, f64) = (35.0, 40.0);
/// Nothing within reach: it looks again after so long.
const RETRY: f64 = 10.0;
/// So far it goes to get below an icon, on a screen with pictures of 48 px,
/// and farther than that it runs.
const WALK: f64 = 1_400.0;
const RUNS: f64 = 140.0;
/// Hops in a row on one trip.
const HOPS: u8 = 8;
/// The fastest leap to an icon at the top of the screen, and how near to its
/// place the pet takes hold.
const LEAP: f64 = 2_600.0;
const GRASP: f64 = 34.0;
/// A pet of the ordinary size is made for a picture of so many pixels. For
/// others it takes on the size of the icon, as far as this.
const PICTURE: f64 = 48.0;
/// The bin and the folder of its scenes are so wide.
const DRAWN_WIDE: f64 = 56.0;
const SHRINKS: f64 = 0.3;
const GROWS: f64 = 1.6;
/// How quickly.
const RESIZES: f64 = 9.0;
/// How often it looks over the icons.
const GLANCE: f64 = 0.2;
/// So long a new icon has to stay.
const SETTLES: f64 = 1.0;
/// From one look into a filled bin to the next.
const THROWN: f64 = 20.0;
/// An icon was taken from under its feet: after so long it goes after it, and
/// after so long it has forgotten that.
const GOES_AFTER: f64 = 2.6;
const FORGETS: f64 = 15.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bin,
    Folder,
    Program,
}

#[derive(Clone, Copy, Debug)]
enum Leg {
    /// About to choose the way from where it stands.
    Ready,
    /// On its way to this place on its support.
    Walk(f64),
    /// To another icon on the way.
    Fly,
    /// To the icon itself.
    Land,
    /// Up to an icon with no room above it, to hang before it.
    Leap,
}

/// On its way to an icon, to play there.
#[derive(Clone, Copy, Debug)]
struct Errand {
    icon: usize,
    /// None: what suits the kind of the icon.
    answer: Option<Answer>,
    leg: Leg,
    hops: u8,
    /// Later than that nobody remembers what for.
    until: f64,
    /// The user wants to see it, whatever the settings say.
    asked: bool,
    /// It goes to the other end of the screen for it.
    far: bool,
}

#[derive(Clone, Copy, Debug)]
enum Way {
    Walk(f64),
    Jump(usize),
    /// With this speed.
    Leap(Vec2),
    /// Off the icon it stands on, with this speed, to begin from the floor.
    Down(Vec2),
}

/// On its way to another size, or back.
#[derive(Clone, Copy, Debug)]
struct Fit {
    /// The size that the user has chosen.
    base: f64,
    /// Times that.
    now: f64,
}

/// What it remembers about icons.
#[derive(Clone, Debug)]
pub(crate) struct IconPlay {
    rest: f64,
    trip: f64,
    thrown_rest: f64,
    look: f64,
    errand: Option<Errand>,
    /// The icon it is busy with, where that was, and with what.
    at: Option<(usize, Rect, Answer)>,
    /// Hanging before an icon instead of standing on it: where the feet are.
    hangs: Option<Vec2>,
    fit: Option<Fit>,
    /// What it will say, and when.
    line: Option<(SpeechEvent, f64)>,
    last_flap: Option<u8>,
    /// Plays before a full bin and before a folder with no room above them: one
    /// way and the other.
    before: [u8; 2],
    /// The icon it was at the last time.
    last: Option<usize>,
    /// Where friends play or go to.
    taken: [Option<usize>; 8],
    /// The icons at the last glance, the screens then, and the bin.
    known: Vec<(usize, Rect)>,
    screens: Vec<Rect>,
    items: Option<u64>,
    /// A new icon, and since when.
    new: Option<(usize, f64)>,
    /// The icon that has been moved away from under it, when, and whether it
    /// has wondered about that.
    moved: Option<(usize, f64, bool)>,
}

impl IconPlay {
    pub const NEW: Self = Self {
        rest: 0.0,
        trip: 40.0,
        thrown_rest: 0.0,
        look: 0.0,
        errand: None,
        at: None,
        hangs: None,
        fit: None,
        line: None,
        last_flap: None,
        before: [0; 2],
        last: None,
        taken: [None; 8],
        known: Vec::new(),
        screens: Vec::new(),
        items: None,
        new: None,
        moved: None,
    };
}

fn kind_of(world: &World, id: usize) -> Option<Kind> {
    let facts = &world.icons;
    if facts.bin == Some(id) {
        Some(Kind::Bin)
    } else if facts.folders.contains(&id) {
        Some(Kind::Folder)
    } else if facts.programs.contains(&id) {
        Some(Kind::Program)
    } else {
        None
    }
}

fn index_of(world: &World, id: usize) -> Option<usize> {
    world
        .windows
        .iter()
        .position(|w| w.id == id && w.is_desktop_icon && valid_rect(w.rect))
}

/// Height and width of the picture. A cell is half as wide again, and a little
/// more.
fn picture_in(rect: Rect, world: &World) -> f64 {
    world.icons.picture.unwrap_or(0.64 * rect.w)
}

/// What there is to see of the icon with this rectangle.
fn outline_in(rect: Rect, world: &World) -> Option<IconOutline> {
    world
        .icons
        .outlines
        .iter()
        .copied()
        .find(|outline| index_of(world, outline.id).is_some_and(|i| world.windows[i].rect == rect))
}

/// The same icon at the same place: only its visible edge has become known.
pub(super) fn same_place(a: Rect, b: Rect) -> bool {
    (a.x - b.x).abs() < 0.5 && (a.w - b.w).abs() < 0.5 && (a.bottom() - b.bottom()).abs() < 0.5
}

fn middle(rect: Rect) -> f64 {
    rect.x + rect.w * 0.5
}

impl Pet {
    /// The user has chosen this size. While the pet plays on an icon it has
    /// the size of that instead.
    pub fn set_size(&mut self, base: f64) {
        self.display_scale = match &mut self.icon_play.fit {
            Some(fit) => {
                fit.base = base;
                base * fit.now
            }
            None => base,
        };
    }

    /// How much larger or smaller it is just now than the user wants it.
    pub fn fit(&self) -> f64 {
        self.icon_play.fit.map_or(1.0, |fit| fit.now)
    }

    fn own_size(&self) -> f64 {
        let size = self.icon_play.fit.map_or(self.display_scale, |f| f.base);
        size.clamp(0.5, 3.0)
    }

    /// As a multiple of its own size: what suits an icon.
    fn fit_for(&self, rect: Rect, world: &World) -> f64 {
        let size = outline_in(rect, world).map_or_else(
            || picture_in(rect, world) / PICTURE,
            |outline| outline.wide / DRAWN_WIDE,
        );
        (size / self.own_size()).clamp(SHRINKS, GROWS)
    }

    /// Its size when it plays there.
    fn size_at(&self, rect: Rect, world: &World) -> f64 {
        self.own_size() * self.fit_for(rect, world)
    }

    /// In every step, also in the hand of the user or in a game: those end what
    /// it does on icons.
    pub(super) fn keeps_size(&mut self, dt: f64, world: &World) {
        if self.dragging || self.social.is_some() || self.social_motion.is_some() {
            self.icon_play.at = None;
            self.icon_play.hangs = None;
            self.icon_play.line = None;
            self.icon_play.errand = None;
        }
        self.resizes(dt, world);
    }

    pub(super) fn hangs_before_icon(&self) -> bool {
        self.icon_play.hangs.is_some() && self.icon_play.at.is_some()
    }

    /// The icon it plays on or is on its way to, or what it has to itself at the
    /// edge of a window.
    pub(crate) fn icon_claim(&self) -> Option<usize> {
        let at = self.icon_play.at.map(|(id, ..)| id);
        at.or(self.icon_play.errand.map(|errand| errand.icon))
            .or(self.edge_claim())
    }

    /// The icons of its friends.
    pub(crate) fn set_taken_icons(&mut self, taken: [Option<usize>; 8]) {
        self.icon_play.taken = taken;
    }

    pub(super) fn is_taken(&self, icon: usize) -> bool {
        self.icon_play.taken.contains(&Some(icon))
    }

    /// In the air on the last bit of the way it takes on the size of the icon,
    /// and afterwards its own again.
    fn resizes(&mut self, dt: f64, world: &World) {
        let there = self.icon_play.at.map(|(_, rect, _)| rect).or_else(|| {
            let errand = self.icon_play.errand?;
            matches!(errand.leg, Leg::Land | Leg::Leap)
                .then(|| index_of(world, errand.icon))
                .flatten()
                .map(|i| world.windows[i].rect)
        });
        let goal = there.map_or(1.0, |rect| self.fit_for(rect, world));
        if self.icon_play.fit.is_none() && (goal - 1.0).abs() < 0.03 {
            return;
        }
        let mut fit = self.icon_play.fit.unwrap_or(Fit {
            base: self.display_scale,
            now: 1.0,
        });
        fit.now += (goal - fit.now) * (1.0 - (-dt * RESIZES).exp());
        if there.is_none() && (fit.now - 1.0).abs() < 0.01 {
            self.display_scale = fit.base;
            self.icon_play.fit = None;
            return;
        }
        self.display_scale = fit.base * fit.now;
        self.icon_play.fit = Some(fit);
    }

    fn size_on_icons(&self) -> f64 {
        self.display_scale.clamp(0.5, 3.0)
    }

    /// The icon it stands on.
    fn icon_underfoot(&self, world: &World) -> Option<usize> {
        if self.ui_surface.is_some() {
            return None;
        }
        let w = &world.windows[self.current_surface_index(world)?];
        (w.is_desktop_icon && self.has_support(world)).then_some(w.id)
    }

    /// May it think of icons without being asked?
    fn in_icon_mood(&self, world: &World) -> bool {
        self.auto_reactions
            && self.auto_activities
            && !self.quiet_mode
            && self.activity_intensity > 0
            && !world.fullscreen_active()
    }

    fn free_for_icons(&self, world: &World) -> bool {
        self.state == State::Idle
            && self.icon_play.errand.is_none()
            && !self.dragging
            && !self.chase
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.behavior_manual_lock <= 0.0
            && !self.has_exploration_route()
            && self.cursor_play_runs_left == 0
            && !self.keeping_clear(world)
            && self.has_support(world)
    }

    /// Where the feet are when it hangs before an icon: at the words under the
    /// picture.
    fn hold_before(&self, rect: Rect, world: &World) -> Option<Vec2> {
        let s = self.size_at(rect, world);
        let y = rect.y
            + outline_in(rect, world).map_or_else(
                || (1.1 * picture_in(rect, world)).min(0.85 * rect.h),
                |outline| outline.tall + 6.0 * s,
            );
        let area = world.area_at(Vec2::new(middle(rect), y));
        let half = (BODY_HALF_WIDTH * s).min(area.w * 0.5);
        let x = middle(rect).clamp(area.x + half, area.right() - half);
        // A little of a large pet may be cut off, not its face.
        (y - 55.0 * s >= area.y - 24.0 * s).then_some(Vec2::new(x, y))
    }

    /// The speed for a leap from `from` that has its top right there.
    fn leap_to(&self, from: Vec2, goal: usize, world: &World) -> Option<Vec2> {
        let w = &world.windows[goal];
        let hold = self.hold_before(w.rect, world)?;
        let rise = from.y - hold.y;
        let up = (2.0 * GRAVITY * rise.max(0.0)).sqrt();
        let across = (hold.x - from.x) * GRAVITY / up;
        let same_screen = world.area_at(from) == world.area_at(hold);
        (rise >= 30.0
            && up <= LEAP
            && across.abs() <= 360.0
            && same_screen
            && !covered(world, Vec2::new(middle(w.rect), hold.y - 10.0), goal))
        .then_some(Vec2::new(across, -up))
    }

    /// The same for something it can play with from there: programs have
    /// nothing to show.
    fn leaps_before(&self, from: Vec2, goal: usize, world: &World) -> Option<Vec2> {
        let kind = kind_of(world, world.windows[goal].id);
        matches!(kind, Some(Kind::Bin | Kind::Folder))
            .then(|| self.leap_to(from, goal, world))
            .flatten()
    }

    /// Whether one move from `from` brings it to `goal`.
    fn gets_there(&self, from: Vec2, goal: usize, world: &World) -> bool {
        self.aim_for(from, goal, world).is_some() || self.leaps_before(from, goal, world).is_some()
    }

    fn calm_on_icons(&self) -> f64 {
        50.0 / f64::from(self.activity_intensity.clamp(25, 100))
    }

    /// Which icon it would come down on if it hopped at this one from `from`.
    /// The same flight as `start_icon_jump`, followed down to the first top.
    fn hop_lands(&self, from: Vec2, aim: usize, world: &World) -> Option<usize> {
        let rect = world.windows[aim].rect;
        let target = Vec2::new(middle(rect), rect.y);
        let area = world.area_at(from);
        let head = self.head_clearance();
        let rise = from.y - target.y + head;
        let available = (from.y - area.y - head).clamp(0.0, 900.0);
        if !area.contains(target)
            || rise <= head
            || rise > available
            || covered(world, Vec2::new(target.x, target.y - 1.0), aim)
        {
            return None;
        }
        let launch = (2.0 * GRAVITY * rise).sqrt().min(2_050.0);
        let flight = |y: f64| {
            let disc = launch * launch + 2.0 * GRAVITY * (y - from.y);
            (disc >= 0.0).then(|| (launch + disc.sqrt()) / GRAVITY)
        };
        let vx = (target.x - from.x) / flight(target.y)?;
        if !vx.is_finite() || vx.abs() > 360.0 {
            return None;
        }
        let half = BODY_HALF_WIDTH * self.size_on_icons();
        let mut best: Option<(f64, usize)> = None;
        for (i, w) in world.windows.iter().enumerate() {
            let y = w.rect.y;
            let wide = w.is_desktop_icon && w.rect.w >= 10.0 && w.rect.h >= 10.0;
            if !valid_rect(w.rect)
                || !wide && (w.rect.w < 40.0 || w.rect.h < 30.0)
                || y > target.y
                || best.is_some_and(|b| b.0 <= y)
            {
                continue;
            }
            let Some(time) = flight(y) else { continue };
            let x = (from.x + vx * time).max(area.x + half.min(area.w * 0.5));
            if x + half > w.rect.x
                && x - half < w.rect.right()
                && !covered(world, Vec2::new(x, y - 1.0), i)
            {
                best = Some((y, i));
            }
        }
        best.map(|b| b.1)
    }

    /// What to hop at to come down on `goal`: itself, or, for a large pet that
    /// flies past the next top, one a little below it.
    fn aim_for(&self, from: Vec2, goal: usize, world: &World) -> Option<usize> {
        let rect = world.windows[goal].rect;
        // It is to be seen up there.
        if rect.y - 55.0 * self.size_at(rect, world) < world.area_at(from).y {
            return None;
        }
        let lands = |aim| self.hop_lands(from, aim, world) == Some(goal);
        if lands(goal) {
            return Some(goal);
        }
        let reach = 130.0 * self.size_on_icons();
        (0..world.windows.len()).find(|&i| {
            let w = &world.windows[i];
            w.is_desktop_icon
                && valid_rect(w.rect)
                && w.rect.y > rect.y
                && w.rect.y - rect.y <= reach
                && (middle(w.rect) - middle(rect)).abs() < rect.w * 0.5
                && lands(i)
        })
    }

    /// From where it stands: a hop at once, or a walk to get below first.
    fn way_to(&self, goal: usize, far: bool, world: &World) -> Option<Way> {
        let rect = world.windows[goal].rect;
        let s = self.size_on_icons();
        let hop = |aim: usize| {
            let top = world.windows[aim].rect;
            !self.sweeps_typing(world, Vec2::new(middle(top), top.y), 100.0 * s)
        };
        if let Some(aim) = self.aim_for(self.pos, goal, world).filter(|&a| hop(a)) {
            return Some(Way::Jump(aim));
        }
        // No standing up there: it hangs before it.
        let clear = !self.sweeps_typing(world, Vec2::new(middle(rect), rect.y), 0.0);
        if let Some(vel) = self.leaps_before(self.pos, goal, world).filter(|_| clear) {
            return Some(Way::Leap(vel));
        }
        let (left, right) = self.surface_span(world);
        if left > right {
            return None;
        }
        let x = middle(rect).clamp(left, right);
        let distance = (x - self.pos.x).abs();
        let to = Vec2::new(x, self.pos.y);
        (distance > 1.0
            && (far || distance <= WALK * picture_in(rect, world) / PICTURE)
            && !self.sweeps_typing(world, to, 0.0)
            && self.gets_there(to, goal, world))
        .then_some(Way::Walk(x))
    }

    /// How deep it comes down with this speed: on another top or the floor.
    /// None: on the same icon again.
    fn falls_to(&self, vel: Vec2, world: &World) -> Option<f64> {
        let half = BODY_HALF_WIDTH * self.size_on_icons();
        let area = world.area_at(self.pos);
        let here = self.current_surface_index(world);
        let mut best = (self.floor_y(world), None);
        for (i, w) in world.windows.iter().enumerate() {
            let y = w.rect.y;
            let disc = vel.y * vel.y + 2.0 * GRAVITY * (y - self.pos.y);
            if !valid_rect(w.rect) || disc < 0.0 || y >= best.0 {
                continue;
            }
            let time = (-vel.y + disc.sqrt()) / GRAVITY;
            let x = (self.pos.x + vel.x * time).clamp(area.x + half, area.right() - half);
            if x + half > w.rect.x
                && x - half < w.rect.right()
                && !covered(world, Vec2::new(x, y - 1.0), i)
            {
                best = (y, Some(i));
            }
        }
        (best.1.is_none() || best.1 != here).then_some(best.0)
    }

    /// Off an icon to the side where it comes down deepest. Among columns that
    /// stand close together it may first have to go on to the next one: then it
    /// keeps to one direction.
    fn way_down(&self, goal: usize, far: bool, world: &World) -> Option<Vec2> {
        let here = world.windows.get(self.current_surface_index(world)?)?;
        let floor = self.floor_y(world);
        if !here.is_desktop_icon || floor - self.pos.y < 40.0 {
            return None;
        }
        let rect = world.windows[goal].rect;
        let k = picture_in(rect, world) / PICTURE;
        let area = world.area_at(self.pos);
        let half = (BODY_HALF_WIDTH * self.size_on_icons()).min(area.w * 0.5);
        let x = middle(rect).clamp(area.x + half, area.right() - half);
        let below = Vec2::new(x, floor);
        let near = far || (x - self.pos.x).abs() <= WALK * k;
        if !near
            || !area.contains(Vec2::new(x, floor - 1.0))
            || !self.gets_there(below, goal, world)
        {
            return None;
        }
        let side = if self.facing < 0.0 { -1.0 } else { 1.0 };
        let mut best: Option<(f64, Vec2)> = None;
        for speed in [160.0, 230.0, 300.0, 380.0, 460.0, 540.0, 620.0] {
            for side in [side, -side] {
                let vel = Vec2::new(side * speed, -300.0);
                let Some(deep) = self.falls_to(vel, world) else {
                    continue;
                };
                if deep > self.pos.y - 1.0 && best.is_none_or(|b| deep > b.0 + 1.0) {
                    best = Some((deep, vel));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Whether the user types where the pet would be on this icon or before it.
    fn types_there(&self, rect: Rect, world: &World) -> bool {
        let s = self.size_at(rect, world);
        let top = rect.y - 58.0 * s;
        let bottom = self
            .hold_before(rect, world)
            .filter(|_| rect.y - 55.0 * s < world.area_at(self.pos).y)
            .map_or(rect.y, |hold| hold.y);
        let left = middle(rect) - 38.0 * s;
        world.typing.is_some_and(|zone| {
            zone.x < left + 76.0 * s
                && left < zone.right()
                && zone.y < bottom
                && top < zone.bottom()
        })
    }

    /// The next move towards `goal`, over another icon if it is too high.
    fn route_to(&self, goal: usize, far: bool, world: &World) -> Option<Way> {
        if !self.has_support(world) || self.types_there(world.windows[goal].rect, world) {
            return None;
        }
        if let Some(way) = self.way_to(goal, far, world) {
            return Some(way);
        }
        let s = self.size_on_icons();
        let over = (0..world.windows.len()).find_map(|i| {
            let w = &world.windows[i];
            if i == goal || !w.is_desktop_icon || !valid_rect(w.rect) || w.rect.y >= self.pos.y {
                return None;
            }
            let top = Vec2::new(middle(w.rect).max(BODY_HALF_WIDTH * s + w.rect.x), w.rect.y);
            if !self.gets_there(top, goal, world) {
                return None;
            }
            // On top of that one it has to stand.
            self.way_to(i, far, world)
                .filter(|way| !matches!(way, Way::Leap(_)))
        });
        over.or_else(|| self.way_down(goal, far, world).map(Way::Down))
    }

    /// Makes the next move of an errand. False if there is none.
    fn sets_off(&mut self, mut errand: Errand, world: &World) -> bool {
        let Some(goal) = index_of(world, errand.icon) else {
            return false;
        };
        let Some(way) = self.route_to(goal, errand.far, world) else {
            return false;
        };
        match way {
            Way::Walk(x) => {
                errand.leg = Leg::Walk(x);
                let far = (x - self.pos.x).abs();
                if far > RUNS * self.size_on_icons() {
                    errand.until = self.time + far / RUN_SPEED + 4.0;
                    self.run_aside(x);
                } else {
                    errand.until = self.time + far / WALK_SPEED + 4.0;
                    self.walk_aside(x);
                }
            }
            Way::Jump(aim) => {
                if errand.hops >= HOPS || !self.start_icon_jump(aim, world) {
                    return false;
                }
                errand.hops += 1;
                errand.leg = if aim == goal { Leg::Land } else { Leg::Fly };
                errand.until = self.time + 6.0;
            }
            Way::Leap(vel) | Way::Down(vel) => {
                if errand.hops >= HOPS {
                    return false;
                }
                let down = matches!(way, Way::Down(_));
                self.facing = if vel.x < 0.0 { -1.0 } else { 1.0 };
                self.vel = vel;
                self.surface = None;
                self.surface_id = None;
                self.surface_prev = None;
                self.set_state(State::Jump, 0.0);
                errand.hops += 1;
                errand.leg = if down { Leg::Fly } else { Leg::Leap };
                errand.until = self.time + 6.0;
            }
        }
        self.icon_play.errand = Some(errand);
        true
    }

    /// It stands on the icon: into the middle of it, then play.
    fn begin_on_icon(&mut self, mut errand: Errand, world: &World) {
        self.icon_play.errand = None;
        let Some(index) = index_of(world, errand.icon) else {
            return;
        };
        let rect = world.windows[index].rect;
        let s = self.size_on_icons();
        let area = world.area_at(self.pos);
        let half = (BODY_HALF_WIDTH * s).min(area.w * 0.5);
        let x = middle(rect).clamp(area.x + half, area.right() - half);
        if (x - self.pos.x).abs() > 4.0 * s {
            errand.leg = Leg::Walk(x);
            errand.until = self.time + (x - self.pos.x).abs() / WALK_SPEED + 4.0;
            self.walk_aside(x);
            self.icon_play.errand = Some(errand);
            return;
        }
        let Some(answer) = errand.answer.or_else(|| self.icon_idea(errand.icon, world)) else {
            return;
        };
        self.pos.x = x;
        self.starts_on_icon(errand.icon, rect, answer);
    }

    /// At the top of a leap: takes hold before the icon and plays there.
    fn takes_hold(&mut self, errand: Errand, world: &World) {
        let Some(index) = index_of(world, errand.icon) else {
            return;
        };
        let rect = world.windows[index].rect;
        let Some(hold) = self.hold_before(rect, world) else {
            return;
        };
        let near = GRASP * self.own_size();
        if self.vel.y < -400.0
            || (self.pos.x - hold.x).abs() > near
            || (self.pos.y - hold.y).abs() > near
        {
            return;
        }
        let thrown = errand.answer == Some(Answer::Bin(2));
        let answer = match kind_of(world, errand.icon) {
            Some(Kind::Bin) if thrown => Answer::Bin(3),
            Some(Kind::Bin) => match self.icon_idea(errand.icon, world) {
                Some(Answer::Bin(1)) => Answer::Bin(4),
                _ => Answer::Bin(3 + 2 * self.other_way(0)),
            },
            Some(Kind::Folder) => Answer::Flap(3 + self.other_way(1)),
            _ => return,
        };
        self.icon_play.errand = None;
        self.starts_on_icon(errand.icon, rect, answer);
        if thrown {
            self.icon_play.line = Some((SpeechEvent::BinThrown, 0.6));
        }
        self.icon_play.hangs = Some(hold);
    }

    /// 0 and 1 in turn, for each kind of icon.
    fn other_way(&mut self, kind: usize) -> u8 {
        let times = &mut self.icon_play.before[kind];
        *times = times.wrapping_add(1);
        1 - *times % 2
    }

    /// It holds on before an icon and does not fall. The last bit of the leap
    /// is a pull with the arms.
    pub(super) fn hangs_on_icon(&mut self, dt: f64) -> bool {
        let Some(hold) = self.icon_play.hangs.filter(|_| self.icon_play.at.is_some()) else {
            return false;
        };
        let share = 1.0 - (-dt * 18.0).exp();
        self.pos.x += (hold.x - self.pos.x) * share;
        self.pos.y += (hold.y - self.pos.y) * share;
        self.vel = Vec2::default();
        true
    }

    fn starts_on_icon(&mut self, icon: usize, rect: Rect, answer: Answer) {
        let line = match answer {
            Answer::Bin(0) => Some((SpeechEvent::BinFull, 5.0)),
            Answer::Bin(3) => Some((SpeechEvent::BinFull, 5.4)),
            Answer::Bin(5) => Some((SpeechEvent::BinFull, 3.4)),
            Answer::Bin(1 | 4) => Some((SpeechEvent::BinEmpty, 3.4)),
            Answer::Bin(_) => Some((SpeechEvent::BinThrown, 0.6)),
            Answer::Flap(0 | 4) => Some((SpeechEvent::FolderPeek, 1.0)),
            Answer::Flap(1) => Some((SpeechEvent::FolderStuck, 2.5)),
            Answer::Flap(_) => Some((SpeechEvent::FolderHide, 5.2)),
            Answer::Door => Some((SpeechEvent::ProgramDoor, 0.8)),
            Answer::Nudge => Some((SpeechEvent::IconPush, 1.0)),
            Answer::Measure => Some((SpeechEvent::IconNew, 0.6)),
            _ => None,
        };
        self.cancel_auto_pursuit();
        self.attention_time = 0.0;
        self.attention_target = None;
        self.hush();
        self.answer_by_itself(answer);
        if let Answer::Flap(way) = answer {
            self.icon_play.last_flap = Some(way);
        }
        self.icon_play.hangs = None;
        self.icon_play.at = Some((icon, rect, answer));
        self.icon_play.last = Some(icon);
        self.icon_play.line = line;
        self.icon_play.rest = (REST.0 + REST.1 * self.random()) * self.calm_on_icons();
    }

    /// Something that suits the kind of the icon.
    fn icon_idea(&mut self, id: usize, world: &World) -> Option<Answer> {
        Some(match kind_of(world, id)? {
            Kind::Bin => Answer::Bin(match world.icons.bin_items {
                Some(0) => 1,
                Some(_) => 0,
                None => u8::from(self.random_chance(0.5)),
            }),
            Kind::Folder => Answer::Flap(match self.icon_play.last_flap {
                Some(last) => (last + 1 + u8::from(self.random_chance(0.5))) % 3,
                None => (self.random() * 3.0) as u8 % 3,
            }),
            Kind::Program if self.random_chance(0.5) => Answer::Door,
            Kind::Program => Answer::Nudge,
        })
    }

    fn new_errand(&self, icon: usize, answer: Option<Answer>, asked: bool) -> Errand {
        Errand {
            icon,
            answer,
            leg: Leg::Ready,
            hops: 0,
            until: self.time + 6.0,
            asked,
            far: asked,
        }
    }

    /// The user has taken this icon away from under it.
    pub(super) fn loses_icon(&mut self, icon: usize) {
        self.icon_play.moved = Some((icon, self.time, false));
    }

    /// Back on its feet it wonders, and then it goes where its icon is now.
    fn goes_after_icon(&mut self, world: &World) {
        let Some((icon, since, wondered)) = self.icon_play.moved else {
            return;
        };
        let ago = self.time - since;
        let Some(index) = index_of(world, icon).filter(|_| ago < FORGETS) else {
            self.icon_play.moved = None;
            return;
        };
        if !self.in_icon_mood(world) {
            self.icon_play.moved = None;
            return;
        }
        if !self.free_for_icons(world) {
            return;
        }
        if !wondered {
            let side = middle(world.windows[index].rect) - self.pos.x;
            self.facing = if side < 0.0 { -1.0 } else { 1.0 };
            self.answer_by_itself(Answer::Startle);
            self.speak(SpeechEvent::IconMoved, 2.4);
            self.icon_play.moved = Some((icon, since, true));
        } else if ago >= GOES_AFTER {
            self.icon_play.moved = None;
            if !self.is_taken(icon) {
                let mut errand = self.new_errand(icon, None, false);
                errand.far = true;
                if self.icon_underfoot(world) == Some(icon) {
                    self.begin_on_icon(errand, world);
                } else {
                    self.sets_off(errand, world);
                }
            }
        }
    }

    /// Off to an icon for this, or at once if it stands on it.
    fn goes_to(&mut self, icon: usize, answer: Option<Answer>, world: &World) -> bool {
        if self.is_taken(icon) {
            return false;
        }
        let errand = self.new_errand(icon, answer, false);
        if self.icon_underfoot(world) == Some(icon) {
            self.begin_on_icon(errand, world);
            true
        } else {
            self.sets_off(errand, world)
        }
    }

    /// On the way: has something come up, or is it there?
    fn follow_errand(&mut self, world: &World) {
        let Some(mut errand) = self.icon_play.errand else {
            return;
        };
        let over = self.social.is_some()
            || self.social_motion.is_some()
            || self.dragging
            || self.chase
            || self.behavior_manual_lock > 0.0
            || self.time > errand.until
            || index_of(world, errand.icon).is_none()
            || self.is_taken(errand.icon)
            || !errand.asked && !self.in_icon_mood(world);
        let under_way = match errand.leg {
            Leg::Ready => false,
            Leg::Walk(x) => matches!(self.state, State::Walk | State::Run) && self.aside == Some(x),
            Leg::Fly | Leg::Land | Leg::Leap => {
                matches!(self.state, State::Jump | State::Fall | State::Land)
            }
        };
        if over || !under_way && (self.state != State::Idle || !self.has_support(world)) {
            self.icon_play.errand = None;
            return;
        }
        if under_way {
            if matches!(errand.leg, Leg::Leap) {
                self.takes_hold(errand, world);
            }
            return;
        }
        // Stopped short: somebody or something was in the way.
        if let Leg::Walk(x) = errand.leg {
            if (x - self.pos.x).abs() > 1.0 {
                self.icon_play.errand = None;
                return;
            }
        }
        errand.leg = Leg::Ready;
        if self.icon_underfoot(world) == Some(errand.icon) {
            self.begin_on_icon(errand, world);
        } else if !self.sets_off(errand, world) {
            self.icon_play.errand = None;
        }
    }

    /// While it is busy with an icon: its line, and the end if that moves.
    fn follow_icon_scene(&mut self, world: &World) {
        let Some((id, rect, answer)) = self.icon_play.at else {
            return;
        };
        if self.state != State::Watch || self.watch.is_none_or(|w| w.1 != answer) {
            self.icon_play.at = None;
            self.icon_play.hangs = None;
            self.icon_play.line = None;
            return;
        }
        let now = index_of(world, id).map(|i| world.windows[i].rect);
        if let Some(now) = now.filter(|now| *now != rect && same_place(*now, rect)) {
            // Its visible edge has become known meanwhile.
            self.icon_play.at = Some((id, now, answer));
        }
        let hold = self.icon_play.hangs;
        let hidden =
            |i: usize| hold.is_some_and(|at| covered(world, Vec2::new(at.x, at.y - 10.0), i));
        // Standing pets step aside from the place where the user types.
        let in_the_way = hold.is_some() && self.covers_typing(world);
        if in_the_way
            || index_of(world, id)
                .is_none_or(|i| !same_place(world.windows[i].rect, rect) || hidden(i))
        {
            if now.is_some_and(|now| !same_place(now, rect)) {
                self.loses_icon(id);
            }
            self.icon_play.at = None;
            self.icon_play.hangs = None;
            self.icon_play.line = None;
            self.hush();
            self.end_watch();
            return;
        }
        if let Some((event, _)) = self.icon_play.line.filter(|(_, at)| self.state_time >= *at) {
            self.icon_play.line = None;
            self.speak(event, 2.4);
        }
    }

    /// What has changed on the desktop since the last glance.
    fn looks_over_icons(&mut self, world: &World) {
        let icons = || {
            world
                .windows
                .iter()
                .filter(|w| w.is_desktop_icon && valid_rect(w.rect))
                .map(|w| (w.id, w.rect))
        };
        // Hidden, or a stale snapshot: it remembers what there was.
        if icons().next().is_none() {
            return;
        }
        let memory = &mut self.icon_play;
        let same_screens = memory.screens == world.work_areas;
        let first = memory.known.is_empty() || !same_screens;
        if !same_screens {
            memory.screens.clone_from(&world.work_areas);
            memory.new = None;
        }
        let items = world.icons.bin_items;
        let before = memory.items;
        memory.items = items.or(before);

        let (mut added, mut removed) = (0, 0);
        let (mut newest, mut gone) = (None, None);
        if !icons().eq(memory.known.iter().copied()) {
            if !first {
                for (id, _) in icons() {
                    if !memory.known.iter().any(|k| k.0 == id) {
                        added += 1;
                        newest = Some(id);
                    }
                }
                for &(id, rect) in &memory.known {
                    if !icons().any(|i| i.0 == id) {
                        removed += 1;
                        gone = Some(rect);
                    }
                }
            }
            memory.known.clear();
            memory.known.extend(icons());
        }
        if added + removed > 0 {
            memory.new = newest
                .filter(|_| added == 1 && removed == 0)
                .map(|id| (id, self.time));
        }
        if first {
            return;
        }
        if added == 0 && removed == 1 {
            self.misses_icon(gone, world);
        }
        if let (Some(before), Some(now)) = (before, items) {
            if now > before {
                self.hears_the_bin(world);
            } else if now == 0 && before > 0 {
                self.sees_the_bin_emptied(world);
            }
        }
        if let Some((id, since)) = self.icon_play.new {
            if self.time - since >= SETTLES {
                self.icon_play.new = None;
                if self.willing(world) {
                    self.goes_to(id, Some(Answer::Measure), world);
                }
            }
        }
    }

    /// Would it go and see about something that has happened? Of several pets
    /// not all go.
    fn willing(&mut self, world: &World) -> bool {
        self.in_icon_mood(world)
            && self.free_for_icons(world)
            && (!self.company || self.random_chance(0.5))
    }

    fn misses_icon(&mut self, gone: Option<Rect>, world: &World) {
        let Some(gone) = gone else { return };
        let near = self.pos.y > gone.y
            && (self.pos.x - middle(gone)).hypot(self.pos.y - gone.y)
                <= 200.0 * self.size_on_icons();
        if (near || self.icon_underfoot(world).is_some())
            && self.in_icon_mood(world)
            && self.free_for_icons(world)
        {
            self.answer_by_itself(Answer::Startle);
            self.speak(SpeechEvent::IconGone, 2.4);
        }
    }

    fn hears_the_bin(&mut self, world: &World) {
        let Some(bin) = world.icons.bin else { return };
        let Some(index) = index_of(world, bin) else {
            return;
        };
        let rect = world.windows[index].rect;
        let seen = !covered(world, Vec2::new(middle(rect), rect.y + rect.h * 0.5), index);
        if seen
            && self.icon_play.thrown_rest <= 0.0
            && self.willing(world)
            && self.goes_to(bin, Some(Answer::Bin(2)), world)
        {
            self.icon_play.thrown_rest = THROWN;
        }
    }

    fn sees_the_bin_emptied(&mut self, world: &World) {
        let there = self
            .icon_underfoot(world)
            .and_then(|id| kind_of(world, id))
            .is_some_and(|kind| kind != Kind::Program);
        if there && self.in_icon_mood(world) && self.free_for_icons(world) {
            self.speak(SpeechEvent::IconGone, 2.4);
        }
    }

    /// In every step, whatever it does.
    pub(super) fn follow_icon_play(&mut self, dt: f64, world: &World) {
        let memory = &mut self.icon_play;
        memory.rest = (memory.rest - dt).max(0.0);
        memory.trip = (memory.trip - dt).max(0.0);
        memory.thrown_rest = (memory.thrown_rest - dt).max(0.0);
        memory.look -= dt;
        self.follow_icon_scene(world);
        self.follow_errand(world);
        if self.icon_play.look <= 0.0 {
            self.icon_play.look = GLANCE;
            self.looks_over_icons(world);
            self.goes_after_icon(world);
        }
    }

    /// An idle moment. True if it has begun something. Without icons nothing
    /// happens here, not even a random number is drawn.
    pub(super) fn plays_with_icon(&mut self, dt: f64, world: &World) -> bool {
        if self.icon_play.errand.is_some() || self.icon_play.moved.is_some() {
            return true;
        }
        if !world.windows.first().is_some_and(|w| w.is_desktop_icon) || !self.in_icon_mood(world) {
            return false;
        }
        let here = self.icon_underfoot(world);
        let kind = here.and_then(|id| kind_of(world, id));
        // Not the same joke in the same place again: first somewhere else.
        let done = here.is_some() && here == self.icon_play.last;
        if let (Some(id), Some(_), false) = (here, kind, done) {
            let eager = f64::from(self.activity_intensity.min(100)) / 50.0;
            if self.icon_play.rest <= 0.0 && self.random_chance(dt / WAITS * eager) {
                let errand = self.new_errand(id, None, false);
                self.begin_on_icon(errand, world);
                return true;
            }
        }
        let stays = !done && matches!(kind, Some(Kind::Bin | Kind::Folder));
        if self.icon_play.trip > 0.0 || stays {
            return false;
        }
        let Some(id) = self.where_to(false, world) else {
            self.icon_play.trip = RETRY;
            // There is nowhere else to go.
            let again = here.filter(|_| kind.is_some() && self.icon_play.rest <= 0.0);
            let Some(id) = again else { return false };
            let errand = self.new_errand(id, None, false);
            self.begin_on_icon(errand, world);
            return true;
        };
        self.icon_play.trip = (TRIP.0 + TRIP.1 * self.random()) * self.calm_on_icons();
        // There it plays at once.
        self.icon_play.rest = 0.0;
        self.goes_to(id, None, world)
    }

    /// An icon to go to, not the one of the last time: the bin more often than
    /// the folders all together, and now and then the nearest program.
    fn where_to(&mut self, far: bool, world: &World) -> Option<usize> {
        let here = self.icon_underfoot(world);
        let open = |id: usize| {
            Some(id) != here
                && Some(id) != self.icon_play.last
                && !self.is_taken(id)
                && index_of(world, id).is_some_and(|i| self.route_to(i, far, world).is_some())
        };
        let near = |id: &usize| {
            index_of(world, *id).map_or(f64::MAX, |i| {
                let rect = world.windows[i].rect;
                (middle(rect) - self.pos.x).hypot(rect.y - self.pos.y)
            })
        };
        let bin = world.icons.bin.filter(|&id| open(id));
        let folders: Vec<_> = world
            .icons
            .folders
            .iter()
            .copied()
            .filter(|&id| open(id))
            .collect();
        // A look at each of them costs time: only the near ones.
        let mut programs = world.icons.programs.clone();
        programs.sort_by(|a, b| near(a).total_cmp(&near(b)));
        let program = programs.into_iter().take(6).find(|&id| open(id));
        let weights = [
            if bin.is_some() { 4.0 } else { 0.0 },
            if folders.is_empty() { 0.0 } else { 3.0 },
            if program.is_some() { 1.0 } else { 0.0 },
        ];
        let all: f64 = weights.iter().sum();
        if all == 0.0 {
            // Only the one of the last time is left.
            let last = self
                .icon_play
                .last
                .filter(|&id| Some(id) != here && !self.is_taken(id))?;
            let there = index_of(world, last)?;
            return self.route_to(there, far, world).map(|_| last);
        }
        let mut roll = self.random() * all;
        let mut pick = 0;
        for (i, weight) in weights.into_iter().enumerate() {
            if weight > 0.0 {
                pick = i;
                if roll < weight {
                    break;
                }
                roll -= weight;
            }
        }
        match pick {
            0 => bin,
            1 => {
                let which = (self.random() * folders.len() as f64) as usize;
                folders.get(which % folders.len()).copied()
            }
            _ => program,
        }
    }

    /// The user wants to see that. False if there is no icon it could get to.
    pub fn play_with_icon(&mut self, world: &World) -> bool {
        if !world.windows.iter().any(|w| w.is_desktop_icon) {
            return false;
        }
        self.command(super::Command::Wander, world);
        self.behavior_manual_lock = 0.0;
        self.icon_play.errand = None;
        if self.state != State::Idle {
            return false;
        }
        self.hush();
        // Where it stands, if it has not just been playing there.
        let here = self
            .icon_underfoot(world)
            .filter(|&id| kind_of(world, id).is_some());
        let again = here.is_some() && here == self.icon_play.last;
        if !again {
            if let Some(id) = here {
                let errand = self.new_errand(id, None, true);
                self.begin_on_icon(errand, world);
                return true;
            }
        }
        if let Some(id) = self.where_to(true, world) {
            let errand = self.new_errand(id, None, true);
            if self.sets_off(errand, world) {
                return true;
            }
        }
        if let Some(id) = here {
            let errand = self.new_errand(id, None, true);
            self.begin_on_icon(errand, world);
        }
        here.is_some()
    }
}
