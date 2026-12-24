//! Which window plays a film. Not known on Linux yet.
use crate::World;

pub struct MediaMonitor;

impl MediaMonitor {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    pub fn apply(&self, _world: &mut World) {}
}
