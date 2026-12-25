//! The finish of a climb: from the first grip on a rim to standing on top.
//!
//! When the hands take the rim the pet picks one of four ways. From then on
//! its place is a function of the time since the grip, counted from the rect
//! of the window, so neither the frame rate nor a window on the move changes
//! where it ends. `rig::finish` draws the same ways and arrives on top at the
//! same moment; the arc above the rim is a matter of the picture alone.
use super::{corner_ease, Pet, State, CORNER_ROLLOVER_TIME};
use crate::rig::{variant, Action};
use crate::Rect;

/// Height of the rim over the feet when the hands take it, in sprite pixels.
pub(crate) const GRIP: f64 = 75.0;
/// On top it stands for a moment before it is free to do something else.
const SETTLE: f64 = 0.12;
/// Seconds after the grip until the flourish on top is over. It is a matter of
/// the picture, but a pet that turns round would cut it short.
pub(crate) const FLOURISH: f64 = 2.0;
/// Free height over the rim that a somersault and a vault need.
const ROOM: [f64; 2] = [115.0, 95.0];

// Ways to get on top, in the order of `Action::Climb`; the fourth is clumsy.
pub(crate) const SALTO: usize = 0;
pub(crate) const VAULT: usize = 1;
pub(crate) const PULL: usize = 2;
/// Three chin-ups first, and then the ordinary way.
pub(crate) const CHINS: usize = 4;
/// So long they take.
pub(crate) const CHIN_UPS: f64 = 2.7;

/// Moments of one way, in seconds after the grip.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pace {
    /// Until then the feet stay where they were: every way begins with a dip,
    /// and the canvas ends just under the feet.
    pub hold: f64,
    /// The feet are at the height of the rim: `Climb` becomes `Ledge`.
    pub up: f64,
    /// The feet are on the window.
    pub land: f64,
}

const PACES: [Pace; 5] = [
    Pace {
        hold: 0.12,
        up: 0.22,
        land: 0.54,
    },
    // Swings over lying on its side: the lower half comes up late.
    Pace {
        hold: 0.18,
        up: 0.28,
        land: 0.44,
    },
    Pace {
        hold: 0.14,
        up: 0.36,
        land: 0.62,
    },
    // Slips once more before it gets its belly onto the edge.
    Pace {
        hold: 0.34,
        up: 0.50,
        land: 1.20,
    },
    Pace {
        hold: CHIN_UPS + 0.14,
        up: CHIN_UPS + 0.36,
        land: CHIN_UPS + 0.62,
    },
];

/// A pet on its way over a rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ClimbFinish {
    pub way: usize,
    /// When the hands took the rim.
    pub at: f64,
    /// The window it belongs to.
    pub window: Option<usize>,
}

impl ClimbFinish {
    pub fn pace(self) -> Pace {
        PACES[self.way]
    }

    /// When the flourish on top is over.
    pub fn over(self) -> f64 {
        let first = if self.way == CHINS { CHIN_UPS } else { 0.0 };
        self.at + first + FLOURISH
    }

    pub fn landed(self, now: f64) -> bool {
        now - self.at >= self.pace().land
    }
}

impl Pet {
    /// The finish the pet is in the middle of. A state or a support that was
    /// changed behind its back ends it.
    pub(crate) fn climb_finish(&self) -> Option<ClimbFinish> {
        self.climb_finish.filter(|finish| {
            matches!(self.state, State::Climb | State::Ledge)
                && !self.dragging
                && finish.window == self.surface_id
        })
    }

    /// How likely each way is for this pet, here and now, with `room` sprite
    /// pixels free over the rim.
    pub(crate) fn climb_ways(&self, room: f64) -> [u32; 5] {
        let mut ways = [
            [14, 3, 2, 1, 6],
            [15, 4, 1, 1, 8],
            [11, 4, 3, 1, 5],
            [14, 3, 1, 2, 7],
        ][self.motion_profile()];
        let shaken = self.climb_shaken.is_some_and(|at| self.time - at < 0.5);
        for (way, need) in ways.iter_mut().zip(ROOM) {
            if shaken || room < need {
                *way = 0;
            }
        }
        if shaken {
            ways[3] = 0;
            ways[CHINS] = 0;
        }
        ways
    }

    /// The hands took the rim `past` seconds ago.
    pub(super) fn take_rim(&mut self, past: f64, room: f64) -> ClimbFinish {
        let ways = self.climb_ways(room);
        self.cast.pick(self.id, Action::Climb, &ways);
        let finish = ClimbFinish {
            way: variant(self, Action::Climb).min(PACES.len() - 1),
            at: self.time - past,
            window: self.surface_id,
        };
        self.climb_finish = Some(finish);
        if finish.way == CHINS {
            self.speak(crate::dialogue::SpeechEvent::ChinUps, 2.6);
        }
        finish
    }

    /// Up to the height of the rim, beside the window.
    pub(super) fn rise_to_rim(&mut self, finish: ClimbFinish, rect: Rect) {
        let scale = self.display_scale.clamp(0.5, 3.0);
        let pace = finish.pace();
        let t = self.time - finish.at;
        if t < pace.up {
            let left = 1.0 - corner_ease((t - pace.hold) / (pace.up - pace.hold));
            self.pos.y = rect.y + GRIP * scale * left;
            return;
        }
        self.pos.y = rect.y;
        self.set_state(State::Ledge, pace.land - pace.up + SETTLE);
        self.state_time = t - pace.up;
        self.climb_finish = Some(finish);
        self.corner_rollover = true;
    }

    /// Share of the way from the side of the window onto its top.
    pub(super) fn rollover_share(&self) -> f64 {
        self.climb_finish().map_or_else(
            // Hold at the rim; accelerate onto the window, then settle.
            || corner_ease((self.state_time - 0.07) / 0.45),
            |finish| {
                let pace = finish.pace();
                corner_ease(self.state_time / (pace.land - pace.up))
            },
        )
    }

    /// The end of a route: it was on its way to the window, so it turns there.
    pub(super) fn arrive_from_route(&mut self) {
        let finish = self.climb_finish();
        self.turn_inwards_at = Some(finish.map_or(self.time, ClimbFinish::over));
    }

    /// Turn away from the edge that a route came over, if that is still due.
    pub(super) fn turn_inwards(&mut self) {
        if self.turn_inwards_at.take().is_some() {
            self.facing = -self.facing;
        }
    }

    /// Whether the rollover has brought the pet to its place on the window.
    pub(super) fn rolled_over(&self) -> bool {
        self.climb_finish()
            .map_or(self.state_time >= CORNER_ROLLOVER_TIME, |finish| {
                finish.landed(self.time)
            })
    }
}
