//! The table of redrawn scenes. A scene is a pure function of its own time.
use super::draw::{Body, Brush};
use super::{coffee, Pins, Pose};
use crate::engine::{Pet, State};
use crate::palette::Palette;

/// What a prop drawer works with. Coordinates are those of the forward-facing
/// sprite; the brush mirrors.
pub(super) struct Stage<'a, 'b> {
    pub brush: &'a mut Brush<'b>,
    pub body: &'a Body,
    pub pose: &'a Pose,
    pub t: f64,
    pub palette: &'a Palette,
}

pub(super) struct Scene {
    /// Index in the catalog.
    pub id: usize,
    /// Neutral at the start and at the end.
    pub pose: fn(f64) -> Pose,
    /// Hands, feet or head held to a point of the scene.
    pub pins: fn(f64) -> Pins,
    /// Arms the scene paints itself.
    pub hides: fn(f64) -> [bool; 2],
    pub behind: fn(&mut Stage<'_, '_>),
    pub front: fn(&mut Stage<'_, '_>),
}

impl Scene {
    /// A scene without props and pins, to be completed with `..Scene::BARE`.
    pub const BARE: Self = Self {
        id: usize::MAX,
        pose: |_| Pose::NEUTRAL,
        pins: |_| Pins::NONE,
        hides: |_| [false; 2],
        behind: |_| {},
        front: |_| {},
    };
}

/// Add a scene here and nowhere else.
pub(super) const SCENES: &[Scene] = &[coffee::SCENE];

/// The scene the rig plays for this pet, if any.
pub(super) fn of(p: &Pet) -> Option<&'static Scene> {
    let id = p.activity.filter(|_| p.state == State::Activity)?;
    SCENES.iter().find(|scene| scene.id == id.index())
}
