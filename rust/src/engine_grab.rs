//! Put down beside the edge of a window the pet takes hold of that, hangs there
//! for a moment and climbs up. A throw does not count, and neither does a place
//! where it can stand: that is what the user wanted.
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
}

impl Pet {
    /// The user has let go of it, gently or not.
    pub(super) fn may_grab(&mut self, gently: bool) {
        let until = if gently { self.time + REACHES } else { 0.0 };
        self.grab = Grab {
            reaches: until,
            ..Grab::default()
        };
    }

    /// Seconds since it took hold of an edge, while it hangs there.
    pub(crate) fn hanging(&self) -> Option<f64> {
        let (since, until) = self.grab.hangs?;
        (self.state == State::Climb && self.time < until).then_some(self.time - since)
    }

    /// On its way to an edge after it was let go. True while that takes care of
    /// where it is.
    pub(super) fn grabs(&mut self, world: &World) -> bool {
        let free = self.state == State::Fall
            && !self.dragging
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.pending_ground.is_none();
        if !free {
            self.grab.reaches = 0.0;
            self.grab.hold = None;
            if self.state != State::Climb {
                self.grab.hangs = None;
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
