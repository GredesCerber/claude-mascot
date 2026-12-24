//! Buttons and fields to sit on. Not known on Linux yet.
use crate::{UiSurface, World};

pub struct UiPerchMonitor;

impl UiPerchMonitor {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    pub fn set_enabled(&self, _enabled: bool) {}

    pub fn snapshot(&self, _world: &World) -> Vec<UiSurface> {
        Vec::new()
    }
}
