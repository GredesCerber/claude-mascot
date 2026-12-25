//! What the computer does, and what a pet makes of it: music, the full hour,
//! the battery, and the user who is back.
use super::Scene;

pub(super) static LISTEN: [Scene; 3] = [Scene::BARE, Scene::BARE, Scene::BARE];
pub(super) static DRAINED: Scene = Scene::BARE;
pub(super) static CHARGED: Scene = Scene::BARE;
pub(super) static WELCOME: Scene = Scene::BARE;

/// `CUCKOO[n]` calls n + 1 times.
static CUCKOO: [Scene; 12] = [const { Scene::BARE }; 12];

pub(super) fn cuckoo(calls: u8) -> &'static Scene {
    &CUCKOO[usize::from(calls.clamp(1, 12)) - 1]
}
