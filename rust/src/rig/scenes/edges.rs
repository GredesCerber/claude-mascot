//! On a window that is being dragged, behind the edge of one, and beside the
//! mouse that lies still.
use super::Scene;

pub(super) static SURF: [Scene; 2] = [Scene::BARE, Scene::BARE];
pub(super) static DIZZY: Scene = Scene::BARE;
/// The point of the mouse is `engine::POINTER_AT` from the feet.
pub(super) static POINTER: [Scene; 2] = [Scene::BARE, Scene::BARE];
/// The edge is `engine::EDGE_AT` before the feet, the window beyond it.
pub(super) static HIDE: [Scene; 2] = [Scene::BARE, Scene::BARE];
