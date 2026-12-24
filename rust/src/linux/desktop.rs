//! Icons on the desktop to sit on. Not known on Linux yet.
use crate::World;

pub struct DesktopMonitor;

impl DesktopMonitor {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    pub fn set_enabled(&self, _enabled: bool) {}

    pub fn apply(&self, _world: &mut World) {}
}
