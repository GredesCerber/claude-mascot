//! Scenes where the user can see the whole of them: away from the sides of the
//! screen and with room above. A pet that has an idea too near to an edge turns
//! round, or goes a little inwards first.
use super::{Pet, State};
use crate::activities::{self, ActivityId};
use crate::{Vec2, World};

/// What a scene takes up, behind the pet, ahead of it and above its feet.
pub(crate) type Extent = (f64, f64, f64);
/// All that a pet does about music, the battery or the full hour.
pub(super) const COMPUTER: Extent = (90.0, 113.0, 130.0);
/// So far it goes for an idea of its own.
const WAY: f64 = 260.0;
/// Overlap with the edge that nobody sees.
const TOUCH: f64 = 1.0;

/// A scene it goes to play somewhere else on its support.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Walk {
    scene: ActivityId,
    x: f64,
    facing: f64,
    ordered: bool,
}

impl Pet {
    /// From where to where it can be seen at the height of its body.
    fn sight(&self, world: &World) -> (f64, f64) {
        let area = world.area_at(self.pos);
        let y = self.pos.y - 20.0 * self.display_scale.clamp(0.5, 3.0);
        let goes_on = |x: f64| world.work_areas.iter().any(|a| a.contains(Vec2::new(x, y)));
        (
            if goes_on(area.x - 2.0) {
                f64::NEG_INFINITY
            } else {
                area.x - TOUCH
            },
            if goes_on(area.right() + 2.0) {
                f64::INFINITY
            } else {
                area.right() + TOUCH
            },
        )
    }

    /// Where the feet have to be for that, facing this way.
    fn spots(&self, extent: Extent, facing: f64, world: &World) -> (f64, f64) {
        let s = self.display_scale.clamp(0.5, 3.0);
        let (left, right) = if facing < 0.0 {
            (extent.1, extent.0)
        } else {
            (extent.0, extent.1)
        };
        let seen = self.sight(world);
        (seen.0 + left * s, seen.1 - right * s)
    }

    fn low_enough(&self, extent: Extent, world: &World) -> bool {
        let room = self.pos.y - world.area_at(self.pos).y;
        extent.2 * self.display_scale.clamp(0.5, 3.0) <= room + TOUCH
    }

    /// Whether all of this scene can be seen if it is played here.
    pub(crate) fn in_sight(&self, id: ActivityId, facing: f64, world: &World) -> bool {
        let extent = activities::extent(id);
        let (left, right) = self.spots(extent, facing, world);
        (left..=right).contains(&self.pos.x) && self.low_enough(extent, world)
    }

    /// The nearest place on its support for that, and which way to face there.
    /// Its own place, if it need not go anywhere.
    fn place_for(&self, extent: Extent, world: &World) -> Option<(f64, f64)> {
        let span = self.surface_span(world);
        [self.facing, -self.facing]
            .into_iter()
            .filter_map(|facing| {
                let (left, right) = self.spots(extent, facing, world);
                if (left..=right).contains(&self.pos.x) {
                    return Some((self.pos.x, facing));
                }
                let (left, right) = (left.max(span.0), right.min(span.1));
                (left <= right).then(|| (self.pos.x.clamp(left, right), facing))
            })
            // Of two equally near ones the first: as it stands now.
            .min_by(|a, b| {
                let far = |x: f64| (x - self.pos.x).abs();
                far(a.0).total_cmp(&far(b.0))
            })
    }

    fn can_go_to(&self, x: f64, way: f64, world: &World) -> bool {
        (x - self.pos.x).abs() <= way * self.display_scale.clamp(0.5, 3.0)
            && !self.sweeps_typing(world, Vec2::new(x, self.pos.y), 0.0)
    }

    /// It would like to play this.
    pub(super) fn has_idea(&mut self, id: ActivityId, world: &World) {
        let extent = activities::extent(id);
        let place = self
            .place_for(extent, world)
            .filter(|_| self.low_enough(extent, world))
            .filter(|place| self.can_go_to(place.0, WAY, world));
        match place {
            Some((x, facing)) if x == self.pos.x => {
                self.facing = facing;
                self.plays_idea(id);
            }
            Some((x, facing)) => {
                self.walk_aside(x);
                self.scene_walk = Some(Walk {
                    scene: id,
                    x,
                    facing,
                    ordered: false,
                });
            }
            None => {
                let other = self.scenes_like(id).into_iter().find_map(|id| {
                    [self.facing, -self.facing]
                        .into_iter()
                        .find(|&facing| self.in_sight(id, facing, world))
                        .map(|facing| (id, facing))
                });
                match other {
                    Some((id, facing)) => {
                        self.facing = facing;
                        self.plays_idea(id);
                    }
                    None => self.no_room_for_scene(),
                }
            }
        }
    }

    fn plays_idea(&mut self, id: ActivityId) {
        if self.company {
            self.wish = Some(id);
        } else {
            self.begin_activity(id);
        }
    }

    /// The user wants to see this: at a run, if it is not to be seen here. It
    /// is played in any case.
    pub(super) fn plays_order(&mut self, id: ActivityId, world: &World) {
        match self.place_for(activities::extent(id), world) {
            Some((x, facing)) if x != self.pos.x && self.can_go_to(x, f64::MAX, world) => {
                self.run_aside(x);
                self.scene_walk = Some(Walk {
                    scene: id,
                    x,
                    facing,
                    ordered: true,
                });
            }
            place => {
                if let Some((_, facing)) = place.filter(|place| place.0 == self.pos.x) {
                    self.facing = facing;
                }
                self.begin_activity(id);
            }
        }
    }

    /// On its way to the place for an order the pause after that does not count.
    pub(super) fn runs_for_order(&self) -> bool {
        self.scene_walk
            .is_some_and(|walk| walk.ordered && self.aside == Some(walk.x))
    }

    /// The walk is over, at its goal or not.
    pub(super) fn ends_scene_walk(&mut self, world: &World) {
        let Some(walk) = self.scene_walk.filter(|walk| self.aside != Some(walk.x)) else {
            return;
        };
        self.scene_walk = None;
        let there = self.pos.x == walk.x && self.state == State::Idle && !self.dragging;
        if walk.ordered {
            // Something has come in the way: then here.
            if there || self.state == State::Idle && !self.dragging && self.has_support(world) {
                self.facing = walk.facing;
                self.begin_activity(walk.scene);
                self.ordered = Some(State::Activity);
            } else if self.ordered == Some(State::Activity) && self.state != State::Activity {
                self.ordered = None;
            }
        } else if there && self.auto_activities && !self.quiet_mode {
            self.facing = walk.facing;
            self.plays_idea(walk.scene);
        }
    }

    /// For something that is not a scene of the catalogue: true if it goes to a
    /// better place first.
    pub(super) fn goes_into_sight(&mut self, extent: Extent, world: &World) -> bool {
        match self.place_for(extent, world) {
            Some((x, facing)) if x == self.pos.x => {
                self.facing = facing;
                false
            }
            Some((x, _)) if self.can_go_to(x, WAY, world) => {
                self.walk_aside(x);
                true
            }
            _ => false,
        }
    }
}
