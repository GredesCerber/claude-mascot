//! What an interrupted scene leaves behind: a prop of a rig scene falls to the
//! ground, the props of an old scene are tucked away behind the pet.
use super::draw::{px, Body, Brush, GROUND};
use super::scenes::{calm, Stage, SCENES};
use super::{scale, Shown};
use crate::activities::ActivityId;
use crate::engine::{corner_ease as ease, Pet, State};
use crate::palette::Palette;
use crate::render::{Canvas, FEET_X, FEET_Y};
use crate::Vec2;

/// Seconds a tucked prop takes to disappear.
const TUCK: f64 = 0.16;
/// A dropped one: lies for a while and fades.
const LIE: f64 = 0.95;
const FADE: f64 = 0.25;
/// Sprite pixels per second squared.
const FALL: f64 = 1100.0;
/// Speed left by the first touch of the ground.
const BOUNCE: f64 = 0.34;

#[derive(Clone, Copy, Debug)]
pub(super) struct Lost {
    /// The scene it belongs to, or the laptop of a pet that worked on its own.
    activity: Option<ActivityId>,
    desk: Option<calm::Left>,
    /// Clock of the scene, side and gaze when it was interrupted.
    clock: f64,
    facing: f64,
    gaze: Vec2,
    at: f64,
    /// Canvas place of a prop that falls, and the pet's place in the world.
    from: Option<(i32, i32)>,
    pos: Vec2,
    /// The pet leaves the ground: it keeps the prop and puts it away.
    kept: bool,
}

impl Lost {
    /// Whatever carries the pet carries what lies next to it.
    pub fn carry(&mut self, dx: f64, dy: f64) {
        self.pos.x += dx;
        self.pos.y += dy;
    }

    pub fn over(&self, now: f64) -> bool {
        let falls = self.from.is_some() && !self.kept;
        let length = if falls { LIE } else { TUCK };
        !(0.0..length).contains(&(now - self.at))
    }
}

/// The prop of the scene that this picture showed.
pub(super) fn lost(last: &Shown, at: f64, kept: bool) -> Option<Lost> {
    let lost = Lost {
        activity: None,
        desk: last.desk,
        clock: last.clock,
        facing: last.facing,
        gaze: last.gaze,
        at,
        from: last.desk.map(|desk| desk.at),
        pos: Vec2::new(last.x, last.y),
        kept,
    };
    if last.desk.is_some() {
        return Some(lost);
    }
    let activity = last
        .drawn
        .activity
        .filter(|_| last.drawn.state == State::Activity)?;
    // A scene that ran to its end has put everything away by itself.
    if last.clock > activity.duration() - 0.1 || last.clock < 0.05 {
        return None;
    }
    // What cannot fall is tucked away, whoever draws it.
    let from = SCENES
        .iter()
        .find(|scene| scene.id == activity.index())
        .and_then(|scene| (scene.loose)(&Body::of(&last.pose), &last.pose, last.clock));
    Some(Lost {
        activity: Some(activity),
        from,
        ..lost
    })
}

/// Whether the pet has left the place where it dropped something: its picture
/// ends just under its feet and could not show the prop.
pub(super) fn gone(lost: &Lost, p: &Pet) -> bool {
    let k = scale(p);
    let away = (lost.pos.x - p.pos.x).hypot((lost.pos.y - p.pos.y) * 5.0) / k;
    !lost.kept && lost.from.is_some() && away > 110.0
}

/// Draws the props that are on their way behind the pet, on an empty canvas and
/// at full size, and tells how large they are by now.
pub(crate) fn tucked(p: &Pet, canvas: &mut Canvas) -> Option<f64> {
    let Some(lost) = p.rig.lost.filter(|lost| lost.from.is_none()) else {
        return super::scenes::social::tucked(p, canvas);
    };
    let u = (p.time - lost.at) / TUCK;
    if !(0.0..1.0).contains(&u) {
        return None;
    }
    let activity = lost.activity?;
    let (t, index) = (lost.clock, activity.index());
    if let Some(scene) = SCENES.iter().find(|scene| scene.id == index) {
        let pose = (scene.pose)(t);
        let mut stage = Stage {
            brush: &mut Brush::new(canvas, lost.facing < 0.0),
            body: &Body::of(&pose),
            pose: &pose,
            t,
            palette: &Palette::from_rgb(p.body_color),
        };
        for part in [scene.behind, scene.mid, scene.front] {
            part(&mut stage);
        }
    } else {
        crate::activities::draw_activity(canvas, activity, t, lost.facing, lost.gaze);
        let length = activity.duration();
        crate::pack_actions::draw_foreground(canvas, index, t, lost.facing, length);
    }
    Some(1.0 - 0.9 * ease(u))
}

/// Height over the ground and whether it already lies, after a free fall from
/// `height` and one bounce.
fn drop(height: f64, t: f64) -> (f64, bool) {
    let hit = (2.0 * height / FALL).sqrt();
    if t < hit {
        return (height - FALL * t * t / 2.0, false);
    }
    let (t, speed) = (t - hit, FALL * hit * BOUNCE);
    ((speed * t - FALL * t * t / 2.0).max(0.0), true)
}

/// The dropped prop stays in the world, whatever its owner does next.
pub(crate) fn fallen(canvas: &mut Canvas, p: &Pet) {
    let Some((lost, (x, y))) = p.rig.lost.and_then(|lost| Some((lost, lost.from?))) else {
        return;
    };
    let t = p.time - lost.at;
    if lost.over(p.time) {
        return;
    }
    let paint = |brush: &mut Brush<'_>, at: (i32, i32), tipped: bool, alpha: f64| {
        if let Some(desk) = &lost.desk {
            desk.paint(brush, at, t, alpha);
            return;
        }
        let id = lost.activity.map(ActivityId::index);
        if let Some(scene) = SCENES.iter().find(|s| Some(s.id) == id) {
            (scene.fallen)(brush, at, tipped, alpha);
        }
    };
    if lost.kept {
        // Hugged on the way up, gone before anybody counts its hands.
        let u = ease(t / TUCK);
        let mut brush = Brush::new(canvas, lost.facing < 0.0);
        let to = |from: i32, to: f64| px(f64::from(from) + (to - f64::from(from)) * u);
        let at = (to(x, FEET_X - 9.0), to(y, FEET_Y - 38.0));
        paint(&mut brush, at, false, 1.0 - u * u);
        return;
    }
    let k = scale(p);
    let away = Vec2::new((lost.pos.x - p.pos.x) / k, (lost.pos.y - p.pos.y) / k);
    // The picture is 16 px high; it slides a little the way it was held.
    let (height, tipped) = drop(f64::from((GROUND - 16 - y).max(0)), t);
    let slide = 16.0 * ease(t / 0.5);
    let mut brush = Brush::new(canvas, lost.facing < 0.0);
    let at = (
        x + px(away.x * lost.facing + slide),
        GROUND - 16 - px(height) + px(away.y),
    );
    let alpha = 1.0 - ease((t - LIE + FADE) / FADE);
    paint(&mut brush, at, tipped, alpha);
}
