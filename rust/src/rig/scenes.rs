//! The table of redrawn scenes. A scene is a pure function of its own time.
use super::draw::{Body, Brush};
use super::{coffee, Pins, Pose};
use crate::activities::{ActivityId, Answer};

use crate::engine::{Pet, State};
use crate::palette::Palette;

// The scenes are ported one by one; the last one uses the last helper.
mod audience;
mod banner;
mod barbell;
mod bin;
mod blocks;
mod book;
mod bulb;
#[path = "calm/mod.rs"]
pub(super) mod calm;
#[allow(dead_code)]
mod cast;
mod check;
mod code;
mod computer;
mod confetti;
mod costume;
mod dash;
mod detective;
mod dizzy;
mod doll;
mod duck;
mod edges;
mod error;
mod fire;
mod firework;
mod flag;
mod flap;
mod game;
mod globe;
mod headphones;
mod heart;
mod hourglass;
mod icons;
mod lab;
mod laptop;
mod leaf;
mod lock;
mod map;
mod marks;
mod mushroom;
mod ninja;
#[allow(dead_code)]
mod paint;
mod pie;
mod pipes;
mod plant;
mod plug;
mod rocket;
mod scales;
mod servers;
mod shield;
mod sleep;
#[path = "social/mod.rs"]
pub(super) mod social;
mod talk;
mod tangle;
#[cfg(test)]
mod tests;
mod windows;
mod wizard;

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
    /// Hands that carry a prop; the shared tests look for it there.
    #[cfg_attr(not(test), allow(dead_code))]
    pub holds: fn(f64) -> [bool; 2],
    pub behind: fn(&mut Stage<'_, '_>),
    /// Over the body and the face, under a hand laid on them.
    pub mid: fn(&mut Stage<'_, '_>),
    pub front: fn(&mut Stage<'_, '_>),
    /// The loose prop at this moment, drawn or not: where its picture is on
    /// the canvas. None if an interruption leaves nothing to drop.
    pub loose: fn(&Body, &Pose, f64) -> Option<(i32, i32)>,
    /// That prop on its own: top left corner, tipped over, opacity.
    pub fallen: fn(&mut Brush<'_>, (i32, i32), bool, f64),
    /// The pet is inside of what it stands on: nothing is seen below its rim,
    /// which is where the feet stand otherwise.
    pub inside: fn(f64) -> bool,
}

impl Scene {
    /// A scene without props and pins, to be completed with `..Scene::BARE`.
    pub const BARE: Self = Self {
        id: usize::MAX,
        pose: |_| Pose::NEUTRAL,
        pins: |_| Pins::NONE,
        hides: |_| [false; 2],
        holds: |_| [false; 2],
        behind: |_| {},
        mid: |_| {},
        front: |_| {},
        loose: |_, _, _| None,
        fallen: |_, _, _, _| {},
        inside: |_| false,
    };
}

/// Add a scene here and nowhere else.
pub(super) const SCENES: &[Scene] = &[
    coffee::SCENE,
    detective::SCENE,
    headphones::SCENE,
    barbell::SCENE,
    bulb::SCENE,
    ninja::SCENE,
    wizard::SCENE,
    heart::SCENE,
    confetti::SCENE,
    rocket::SCENE,
    fire::SCENE,
    laptop::SCENE,
    plug::SCENE,
    duck::SCENE,
    game::SCENE,
    code::SCENE,
    lab::SCENE,
    blocks::SCENE,
    pipes::SCENE,
    servers::SCENE,
    pie::SCENE,
    plant::SCENE,
    mushroom::SCENE,
    lock::SCENE,
    shield::SCENE,
    flag::SCENE,
    banner::SCENE,
    scales::SCENE,
    book::SCENE,
    map::SCENE,
    hourglass::SCENE,
    sleep::SCENE,
    tangle::SCENE,
    dizzy::SCENE,
    error::SCENE,
    check::SCENE,
    dash::SCENE,
    leaf::SCENE,
    talk::SCENE,
    costume::SCENE,
    globe::SCENE,
];

/// The drawing of a scene; a merged one looks like the one that took it in.
pub(super) fn drawing(id: ActivityId) -> Option<&'static Scene> {
    let id = id.shown().index();
    SCENES.iter().find(|scene| scene.id == id)
}

/// What a friend shows who watches a scene.
pub(super) fn answer(answer: Answer) -> &'static Scene {
    audience::drawing(answer)
}

/// The scene this pet plays, or its answer to one, if any.
pub(super) fn of(p: &Pet) -> Option<&'static Scene> {
    match p.state {
        State::Activity => drawing(p.activity?),
        State::Watch => Some(answer(p.watch?.1)),
        _ => None,
    }
}
