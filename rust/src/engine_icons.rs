//! What a pet does on icons of the desktop: it rummages in the recycle bin,
//! looks into folders, knocks at programs. It knows what kind of thing an icon
//! is (`World::icons`), and neither its name nor what is in it.
use super::Pet;
use crate::World;

/// What it remembers about icons.
#[derive(Clone, Copy, Debug)]
pub(crate) struct IconPlay {}

impl IconPlay {
    pub const NEW: Self = Self {};
}

impl Pet {
    /// In every step, whatever it does.
    pub(super) fn follow_icon_play(&mut self, _dt: f64, _world: &World) {}

    /// An idle moment. True if it has begun something. Without icons nothing
    /// happens here, not even a random number is drawn.
    pub(super) fn plays_with_icon(&mut self, _dt: f64, _world: &World) -> bool {
        false
    }

    /// The user wants to see that. False if there is no icon it could get to.
    pub fn play_with_icon(&mut self, _world: &World) -> bool {
        false
    }
}
