//! What a pet makes of the computer: music, the full hour, the battery and the
//! user who comes back. See `World::computer`.
use super::Pet;
use crate::World;

/// What it remembers of the computer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComputerPlay {}

impl ComputerPlay {
    pub const NEW: Self = Self {};
}

impl Pet {
    /// In every step.
    pub(super) fn follow_computer(&mut self, _dt: f64, _world: &World) {}

    /// An idle moment. True if it has begun something.
    pub(super) fn plays_with_computer(&mut self, _dt: f64, _world: &World) -> bool {
        false
    }
}
