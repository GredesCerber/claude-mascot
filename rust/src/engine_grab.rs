//! Put down beside the edge of a window the pet takes hold of that, hangs there
//! for a moment and climbs up. A place where it can stand comes first: that is
//! what the user wanted.
//!
//! Thrown from the bare desktop against the side of a window it does the same at
//! the last moment, or, if it is too fast, sticks to it, slides down a little,
//! and only then takes hold or falls. While it is in the hand it stretches its
//! arms out for an edge that it would take.
use super::{corner_ease, covered, valid_rect, Pet, State, BODY_HALF_WIDTH, GRIP};
use crate::dialogue::SpeechEvent;
use crate::exploration_climb::GRIP_REACH;
use crate::{Rect, Vec2, World};

/// So far it reaches, and so long after it was let go. All lengths are for a
/// pet at 100 %.
const REACH: f64 = 44.0;
const REACHES: f64 = 0.15;
/// The way to the edge takes so long.
const PULLS: f64 = 0.14;
/// It hangs for so long before it climbs, or before it lets go because there is
/// no room above the window.
const HANGS: f64 = 1.1;
const LETS_GO: f64 = 2.6;
/// Room for a pet above a window, and above the floor for one that hangs.
const HEADROOM: f64 = 63.0;
const OFF_THE_FLOOR: f64 = 16.0;
/// A throw that is slower than this only passes, and one that is faster than
/// that is too fast to take hold.
const HITS: f64 = 240.0;
const TOO_FAST: f64 = 700.0;
/// So long it sticks to the window, then it slides so far, faster and faster.
const STICKS: f64 = 0.6;
const SLIDES: f64 = 95.0;
const SLIPPERY: f64 = 260.0;
/// It stretches out for an edge within this time.
const STRETCHES: f64 = 0.18;
/// Feet below the lower edge of a window that the hands hold.
const BELOW: f64 = GRIP_REACH - 4.0;
/// So near above something to stand on it lands there.
const LANDS: f64 = 18.0;

/// A place at the edge of a window.
#[derive(Clone, Copy, Debug)]
struct Hold {
    window: usize,
    /// The left (-1) or right (1) edge, or 0: before the window.
    side: f64,
    /// Before the window: how far along it.
    along: f64,
    from: Vec2,
    since: f64,
}

impl Hold {
    /// Where the feet are.
    fn feet(&self, r: Rect, s: f64) -> Vec2 {
        let half = BODY_HALF_WIDTH * s;
        if self.side != 0.0 {
            let edge = if self.side < 0.0 { r.x } else { r.right() };
            let y = self.from.y.clamp(r.y, r.bottom() + BELOW * s);
            return Vec2::new(edge + self.side * half, y);
        }
        let y = if self.from.y - GRIP_REACH * s < r.y + r.h * 0.5 {
            // The hands on the upper edge, or higher up already.
            self.from.y.clamp(r.y, r.y + (GRIP - 1.0) * s)
        } else {
            r.bottom() + BELOW * s
        };
        Vec2::new(r.x + r.w * self.along, y)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Grab {
    /// Until then it may still reach for an edge.
    reaches: f64,
    /// Friends below catch it first: they are asked after the first step.
    asked: bool,
    hold: Option<Hold>,
    /// Since when it hangs, and until when.
    hangs: Option<(f64, f64)>,
    /// Thrown: its last place, and whether it flies over the bare desktop.
    flight: Option<(Vec2, Option<bool>)>,
    /// It has hit a window: when, how far it slides, how far it has, and
    /// whether it takes hold in the end.
    splat: Option<Splat>,
    /// In the hand: a point of an edge, from its feet, and since when. After
    /// that has gone the arm comes back.
    wish: Option<(Vec2, f64)>,
    wanted: f64,
}

#[derive(Clone, Copy, Debug)]
struct Splat {
    at: f64,
    slid: f64,
    holds: bool,
}

impl Pet {
    /// The user has let go of it, gently or not.
    pub(super) fn may_grab(&mut self, gently: bool) {
        let until = if gently { self.time + REACHES } else { 0.0 };
        self.grab = Grab {
            reaches: until,
            flight: (!gently).then_some((self.pos, None)),
            ..Grab::default()
        };
    }

    /// Seconds since it has hit a window, while it sticks to it or slides.
    pub(crate) fn splat(&self) -> Option<f64> {
        let splat = self.grab.splat.filter(|_| self.state == State::Climb)?;
        Some(self.time - splat.at)
    }

    /// In the hand: the point of an edge that it stretches out for, from its
    /// feet in desktop pixels, and how far it has got with that.
    pub(crate) fn stretches_for(&self) -> Option<(Vec2, f64)> {
        let (point, since) = self.grab.wish.filter(|_| self.dragging)?;
        let there = corner_ease((self.time - since) / STRETCHES);
        let gone = corner_ease((self.time - self.grab.wanted) / STRETCHES);
        let reach = there * (1.0 - gone);
        (reach > 0.0).then_some((point, reach))
    }

    /// In every step in the hand.
    pub(super) fn looks_for_edge(&mut self, world: &World) {
        let s = self.display_scale.clamp(0.5, 3.0);
        let point = self.edge_in_reach(world).and_then(|hold| {
            let r = world.windows.iter().find(|w| w.id == hold.window)?.rect;
            let to = hold.feet(r, s);
            let hand = to.y - GRIP_REACH * s;
            Some(if hold.side == 0.0 {
                let above = hand < r.y + r.h * 0.5;
                Vec2::new(to.x, if above { r.y } else { r.bottom() })
            } else {
                let edge = if hold.side < 0.0 { r.x } else { r.right() };
                Vec2::new(edge, (hand - 8.0 * s).clamp(r.y, r.bottom()))
            })
        });
        if let Some(point) = point {
            self.stretches_to(point);
        }
    }

    /// In the hand: its arms go to this point of the desktop, as long as it is
    /// told so in every step.
    pub(crate) fn stretches_to(&mut self, point: Vec2) {
        let point = Vec2::new(point.x - self.pos.x, point.y - self.pos.y);
        let fresh = self.time - self.grab.wanted > STRETCHES;
        let since = match self.grab.wish {
            Some((_, since)) if !fresh => since,
            _ => self.time,
        };
        self.grab.wish = Some((point, since));
        self.grab.wanted = self.time;
    }

    /// Thrown against the side of a window. True if that takes care of it now.
    fn hits_window(&mut self, world: &World) -> bool {
        let Some((last, over_desktop)) = self.grab.flight else {
            return false;
        };
        if self.dragging || self.social.is_some() || !self.is_airborne() {
            self.grab.flight = None;
            return false;
        }
        let s = self.display_scale.clamp(0.5, 3.0);
        let middle = |at: Vec2| Vec2::new(at.x, at.y - 28.0 * s);
        // Whoever is thrown from before a window flies before all of them.
        let bare = over_desktop.unwrap_or_else(|| {
            !world
                .windows
                .iter()
                .any(|w| !w.is_desktop_icon && valid_rect(w.rect) && w.rect.contains(middle(last)))
        });
        let now = self.pos;
        self.grab.flight = Some((now, Some(bare)));
        if !bare
            || self.vel.x.abs() < HITS
            || !self.auto_reactions
            || self.quiet_mode
            || world.fullscreen_active()
        {
            return false;
        }
        let way = self.vel.x.signum();
        let front = BODY_HALF_WIDTH * s * way;
        let (from, to) = (last.x + front, now.x + front);
        let area = world.area_at(now);
        let height = middle(now).y;
        let hit = world.windows.iter().enumerate().find_map(|(i, w)| {
            let r = w.rect;
            let fit = valid_rect(r) && r.w >= 80.0 && r.h >= 60.0;
            if !fit || w.is_desktop_icon || w.fullscreen {
                return None;
            }
            let edge = if way > 0.0 { r.x } else { r.right() };
            let crossed = (edge - from) * way >= 0.0 && (to - edge) * way >= 0.0;
            let high = height > r.y + 8.0 * s && height < r.bottom() - 4.0 * s;
            let seen = edge - way * 2.0 * BODY_HALF_WIDTH * s > area.x
                && edge - way * 2.0 * BODY_HALF_WIDTH * s < area.right()
                && now.y <= area.bottom() - OFF_THE_FLOOR * s;
            (crossed && high && seen && !covered(world, Vec2::new(edge + way * 2.0, height), i))
                .then_some((i, r))
        });
        let Some((i, rect)) = hit else { return false };
        let fast = self.vel.x.abs() >= TOO_FAST;
        let holds = self.random() < 0.6;
        let hold = Hold {
            window: world.windows[i].id,
            side: -way,
            along: 0.0,
            from: now,
            since: self.time,
        };
        self.pos = hold.feet(rect, s);
        self.vel = Vec2::default();
        self.tossed = false;
        self.reset_tumble();
        self.takes_edge(hold, i, world);
        if fast {
            self.grab.hangs = None;
            self.grab.splat = Some(Splat {
                at: self.time,
                slid: 0.0,
                holds,
            });
            self.squash = 0.35;
            self.hush();
            self.speak(SpeechEvent::Splat, 1.8);
        }
        true
    }

    /// It sticks, then it slides down. True as long as that takes.
    fn slides_down(&mut self, rect: Rect, world: &World) -> bool {
        let Some(mut splat) = self.grab.splat else {
            return false;
        };
        let s = self.display_scale.clamp(0.5, 3.0);
        let since = (self.time - splat.at - STICKS).max(0.0);
        let slid = (0.5 * SLIPPERY * since * since).min(SLIDES) * s;
        self.pos.y += slid - splat.slid;
        splat.slid = slid;
        let low = self.pos.y > rect.bottom() + BELOW * s
            || self.pos.y > world.area_at(self.pos).bottom() - 2.0;
        if low || slid >= SLIDES * s && !splat.holds {
            self.grab.splat = None;
            self.detach_lost_support();
        } else if slid >= SLIDES * s {
            // At the last moment.
            self.grab.splat = None;
            let hangs = if self.fits_above(rect, world) {
                HANGS
            } else {
                LETS_GO
            };
            self.grab.hangs = Some((self.time, self.time + hangs));
            self.speak(SpeechEvent::EdgeCaught, 1.8);
        } else {
            self.grab.splat = Some(splat);
        }
        true
    }

    /// Seconds since it took hold of an edge, while it hangs there.
    pub(crate) fn hanging(&self) -> Option<f64> {
        let (since, until) = self.grab.hangs?;
        (self.state == State::Climb && self.time < until).then_some(self.time - since)
    }

    /// On its way to an edge after it was let go. True while that takes care of
    /// where it is.
    pub(super) fn grabs(&mut self, world: &World) -> bool {
        if self.hits_window(world) {
            return true;
        }
        let free = self.state == State::Fall
            && !self.dragging
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.pending_ground.is_none();
        if !free {
            self.grab.reaches = 0.0;
            self.grab.hold = None;
            if self.state != State::Climb {
                (self.grab.hangs, self.grab.splat) = (None, None);
            }
            return false;
        }
        if self.grab.hold.is_none()
            && self.time < self.grab.reaches
            && std::mem::replace(&mut self.grab.asked, true)
        {
            self.grab.hold = self.edge_in_reach(world);
        }
        let Some(hold) = self.grab.hold else {
            return false;
        };
        let window = world.windows.iter().position(|w| w.id == hold.window);
        let Some(i) = window.filter(|&i| valid_rect(world.windows[i].rect)) else {
            self.grab.hold = None;
            return false;
        };
        let rect = world.windows[i].rect;
        let to = hold.feet(rect, self.display_scale.clamp(0.5, 3.0));
        let k = corner_ease((self.time - hold.since) / PULLS);
        self.pos = Vec2::new(
            hold.from.x + (to.x - hold.from.x) * k,
            hold.from.y + (to.y - hold.from.y) * k,
        );
        self.vel = Vec2::default();
        if k >= 1.0 {
            self.takes_edge(hold, i, world);
        }
        true
    }

    fn takes_edge(&mut self, hold: Hold, i: usize, world: &World) {
        let rect = world.windows[i].rect;
        self.grab = Grab::default();
        self.ui_surface = None;
        self.surface = Some(i);
        self.surface_id = Some(hold.window);
        self.surface_prev = Some(rect);
        self.climb_front = hold.side == 0.0;
        self.climb_face_fraction = hold.along;
        if hold.side != 0.0 {
            self.facing = hold.side;
        }
        self.placement_look = false;
        self.set_state(State::Climb, 0.0);
        let hangs = if self.fits_above(rect, world) {
            HANGS
        } else {
            LETS_GO
        };
        self.grab.hangs = Some((self.time, self.time + hangs));
        self.speak(SpeechEvent::EdgeCaught, 1.8);
    }

    /// While it hangs it does not climb. Without room above it lets go then.
    pub(super) fn hangs_still(&mut self, rect: Rect, world: &World) -> bool {
        if self.slides_down(rect, world) {
            return true;
        }
        if self.hanging().is_some() {
            return true;
        }
        if self.grab.hangs.take().is_some() && !self.fits_above(rect, world) {
            self.detach_lost_support();
            return true;
        }
        false
    }

    fn fits_above(&self, rect: Rect, world: &World) -> bool {
        let area = world.area_at(self.pos);
        rect.y - area.y >= HEADROOM * self.display_scale.clamp(0.5, 3.0)
    }

    fn about_to_land(&self, world: &World) -> bool {
        let near = 0.0..=LANDS * self.display_scale.clamp(0.5, 3.0);
        near.contains(&(self.floor_y(world) - self.pos.y))
            || world.windows.iter().enumerate().any(|(i, w)| {
                valid_rect(w.rect)
                    && self.overlaps_x(w.rect)
                    && near.contains(&(w.rect.y - self.pos.y))
                    && !covered(world, Vec2::new(self.pos.x, w.rect.y + 1.0), i)
            })
    }

    /// The nearest edge that the hands can get hold of.
    fn edge_in_reach(&self, world: &World) -> Option<Hold> {
        if !self.auto_reactions
            || self.quiet_mode
            || world.fullscreen_active()
            || self.covers_typing(world)
            || self.about_to_land(world)
        {
            return None;
        }
        let s = self.display_scale.clamp(0.5, 3.0);
        let half = BODY_HALF_WIDTH * s;
        let area = world.area_at(self.pos);
        let mut best: Option<(f64, Hold)> = None;
        for (i, w) in world.windows.iter().enumerate() {
            let r = w.rect;
            let fit = valid_rect(r) && r.w >= 80.0 && r.h >= 60.0;
            if !fit || w.is_desktop_icon || w.fullscreen || self.pos.y < r.y {
                continue;
            }
            for side in [-1.0, 0.0, 1.0] {
                if side == 0.0 && (r.w <= 2.0 * half || !self.fits_above(r, world)) {
                    continue;
                }
                let along = if side == 0.0 {
                    self.pos.x.clamp(r.x + half, r.right() - half) - r.x
                } else {
                    0.0
                };
                let hold = Hold {
                    window: w.id,
                    side,
                    along: along / r.w,
                    from: self.pos,
                    since: self.time,
                };
                let to = hold.feet(r, s);
                let far = (to.x - self.pos.x).hypot(to.y - self.pos.y);
                let seen = to.x - half >= area.x - 0.5
                    && to.x + half <= area.right() + 0.5
                    && to.y <= area.bottom() - OFF_THE_FLOOR * s;
                if far > REACH * s
                    || !seen
                    || best.is_some_and(|b| b.0 <= far)
                    || self.sweeps_typing(world, to, 0.0)
                {
                    continue;
                }
                // What the hands hold on to, and nothing lies over that.
                let hand = (to.y - GRIP_REACH * s).clamp(r.y + 1.0, r.bottom() - 1.0);
                let x = if side == 0.0 {
                    to.x
                } else {
                    to.x - side * (half + 2.0)
                };
                if !covered(world, Vec2::new(x, hand), i) {
                    best = Some((far, hold));
                }
            }
        }
        best.map(|b| b.1)
    }
}
