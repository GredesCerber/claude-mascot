//! Up the side or the face of a window and over its rim. The pet faces away
//! from the window, so the wall is behind it: at negative x.
//!
//! Hands and feet hold points of the window. They run on the climbed distance
//! the way a walk runs on the ground.
use super::acts::{attend, ease};
use super::keys::{sample, Ease::Both};
use super::{facing, scale, Pin, Pins, Pose, TOES};
use crate::engine::{Pet, State};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

/// Speed of the engine, for a pet that is only shown and climbs nothing.
const SPEED: f64 = 65.0;
/// Part of a cycle a hand holds on.
const HOLD: f64 = 0.64;
/// Middle of the wall-side hand's way over the feet.
const HANDS: f64 = 46.0;
const FEET: f64 = 8.0;
/// Rest distance from the edge to the middle of the pet.
const ASIDE: f64 = 24.0;

/// The gripped edge from the feet: x forward, height of the rim.
#[derive(Clone, Copy)]
struct Wall {
    edge: f64,
    rim: f64,
    /// Climbed so far, in sprite pixels.
    way: f64,
}

fn wall(p: &Pet) -> Wall {
    let k = scale(p);
    let Some(rect) = p.surface_prev.filter(|_| p.surface.is_some()) else {
        return Wall {
            edge: -ASIDE,
            rim: 1e6,
            way: p.state_time * SPEED / k,
        };
    };
    let side = if facing(p) < 0.0 { rect.x } else { rect.right() };
    let rim = (p.pos.y - rect.y) / k;
    Wall {
        edge: (side - p.pos.x) * facing(p) / k,
        rim,
        way: -rim,
    }
}

/// Climbed sprite pixels per reach of both hands.
fn cycle(p: &Pet) -> f64 {
    44.0 * scale(p).powf(-0.25)
}

/// Height over the feet of a limb that holds and reaches in turn, and how far
/// it is off the wall meanwhile (0 to 1).
fn grab(way: f64, length: f64, late: f64, middle: f64) -> (f64, f64) {
    let f = (way / length + late).rem_euclid(1.0);
    let travel = HOLD * length;
    if f < HOLD {
        // Exactly as fast down the body as the body goes up.
        (middle + travel * (0.5 - f / HOLD), 0.0)
    } else {
        let v = (f - HOLD) / (1.0 - HOLD);
        (middle + travel * (ease(v) - 0.5), (PI * v).sin())
    }
}

/// Heights of the near and the far hand; a hand that reaches the rim stays.
fn palms(p: &Pet, w: &Wall) -> [(f64, f64, f64); 2] {
    [0.0, 0.5].map(|late| {
        let (h, off) = grab(w.way, cycle(p), late, HANDS);
        let over = h - w.rim;
        if over >= 0.0 {
            (w.rim, 0.0, ease(over / 8.0))
        } else {
            (h, off * ease(-over / 6.0), 0.0)
        }
    })
}

pub(super) fn climb(p: &Pet) -> Pose {
    let w = wall(p);
    let mut pose = Pose::NEUTRAL;
    let f = w.way / cycle(p);
    // The body hangs while a hand reaches and jerks up when both hold.
    let heave = (2.0 * TAU * (f - 0.06)).cos();
    // The rim takes the whole weight, then comes the long pull over it.
    let load = ease((74.0 - w.rim) / 14.0) * ease((w.rim - 30.0) / 22.0);
    let press = ease((42.0 - w.rim) / 34.0);
    if p.climb_front {
        let sway = (TAU * f).sin();
        pose.back = 1.0;
        pose.x = 2.5 * sway;
        pose.lean = 0.07 * sway;
        pose.skew = 0.04 * sway;
        pose.y = 1.8 * heave;
        pose.sq = 1.04 + 0.035 * heave + 0.05 * load - 0.10 * press;
        for (i, foot) in pose.feet.iter_mut().enumerate() {
            let (h, off) = grab(w.way, cycle(p) / 2.0, 0.5 * (i / 2) as f64, FEET - 2.0);
            *foot = Vec2::new([-3.0, 0.0, 0.0, 3.0][i], h + 1.5 * off);
        }
        pose.hands = [Vec2::new(0.0, 12.0); 2];
        attend(p, &mut pose);
        return pose;
    }
    pose.slim = 1.0;
    pose.shine = 1.0;
    pose.arm[1] = 0.0;
    pose.x = 6.5 - 2.0 * press;
    pose.y = 2.2 * heave * (1.0 - press) - 2.0 * load + 3.0 * press;
    pose.sq = 1.05 + 0.045 * heave * (1.0 - press) + 0.10 * load - 0.06 * press;
    let roll = -0.10 - 0.05 * (TAU * f).sin() * (1.0 - press) + 0.05 * load - 0.12 * press;
    pose.lean = roll;
    pose.skew = roll;
    for i in 0..4 {
        let (h, off) = grab(w.way, cycle(p) / 2.0, 0.5 * (i % 2) as f64 + 0.12, FEET);
        let h = (h - 3.0 * (i / 2) as f64).min(w.rim - 9.0);
        pose.feet[i] = at(i, w.edge + 3.0 + 6.0 * off, h);
    }
    let (h, _, _) = palms(p, &w)[0];
    pose.hands[0] = Vec2::new(2.0, h - 40.0);
    pose.look = Vec2::new(-4.0, -3.0 + 2.0 * press);
    let strain = f64::from((load > 0.6 || press > 0.35) && press < 0.93);
    pose.eyes_both(|eye| eye.squeeze = strain);
    attend(p, &mut pose);
    pose
}

/// Offset that puts the middle of sole `i` to a point.
fn at(i: usize, x: f64, h: f64) -> Vec2 {
    Vec2::new(x - TOES[i] - 2.5, h)
}

/// How far the body is over the rim, 0 to 1.
fn over(p: &Pet) -> Option<(f64, f64)> {
    let (_, edge, _) = p.corner_grip().filter(|_| p.state == State::Ledge)?;
    Some((((edge + ASIDE) / (2.0 * ASIDE)).clamp(0.0, 1.0), edge))
}

pub(super) fn ledge(p: &Pet) -> Pose {
    let Some((u, edge)) = over(p) else {
        return settle(p);
    };
    let mut pose = Pose::NEUTRAL;
    let tuned = |keys: &[(f64, f64)]| {
        let mut track = [(0.0, 0.0, Both); 6];
        for (slot, key) in track.iter_mut().zip(keys) {
            *slot = (key.0, key.1, Both);
        }
        sample(u, &track[..keys.len()])
    };
    pose.slim = 1.0 - ease((u - 0.35) / 0.5);
    pose.shine = 1.0 - 2.0 * ease((u - 0.45) / 0.5);
    pose.arm[1] = 1.0 - pose.slim;
    pose.x = tuned(&[(0.0, 4.5), (0.4, 0.0), (1.0, 0.0)]);
    // Out of the press into a swing, high over the corner, down on top.
    pose.y = tuned(&[(0.0, 3.0), (0.45, 15.0), (0.86, 1.0), (1.0, 0.0)]);
    pose.sq = tuned(&[(0.0, 0.99), (0.4, 1.07), (0.9, 0.95), (1.0, 1.0)]);
    let roll = tuned(&[(0.0, -0.22), (0.35, -0.30), (0.85, 0.07), (1.0, 0.0)]);
    pose.lean = roll;
    pose.skew = roll;
    for i in 0..4 {
        // The wall-side pair goes over first and lands while the body still
        // travels: from then on it stays where it is on the window.
        let (up, down) = [(0.04, 0.60), (0.22, 0.90)][i / 2];
        let (from, _) = grab(0.0, cycle(p) / 2.0, 0.5 * (i % 2) as f64 + 0.12, FEET);
        let from = at(i, -ASIDE + 3.0, (from - 3.0 * (i / 2) as f64).min(-9.0));
        let landed = |u: f64| -2.0 * ASIDE * (1.0 - u);
        let v = ((u - up) / (down - up)).clamp(0.0, 1.0);
        let e = ease(v);
        // Until it lifts off, the foot stays on the wall that moves by.
        let hold = edge + ASIDE;
        let start = Vec2::new(from.x + hold.min(2.0 * ASIDE * up), from.y);
        let goal = landed(u.max(down));
        pose.feet[i] = Vec2::new(
            start.x + (goal - start.x) * e,
            start.y * (1.0 - e) + 17.0 * (PI * v).sin(),
        );
    }
    pose.hands[0].y = -10.0 * (1.0 - ease((u - 0.6) / 0.35));
    pose.look = Vec2::new(-4.0 * (1.0 - ease((u - 0.5) / 0.4)), 0.0);
    pose.eyes_both(|eye| eye.squeeze = f64::from(u < 0.30));
    attend(p, &mut pose);
    pose
}

/// Just arrived on top: a breath out and a look around.
fn settle(p: &Pet) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let t = p.state_time;
    let sink = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.12, 1.0, Both),
            (0.30, -0.35, Both),
            (0.45, 0.0, Both),
        ],
    );
    pose.sq = 1.0 - 0.12 * sink;
    pose.y = -3.5 * sink;
    pose.hands = [Vec2::new(2.0 * sink, -4.0 * sink); 2];
    pose.cheeks = 1.0 - ease((t - 0.30) / 0.15);
    pose.look.y = 1.5 * sink;
    attend(p, &mut pose);
    pose
}

/// The points of the window the hands hold.
pub(super) fn pins(p: &Pet) -> Pins {
    let mut pins = Pins::NONE;
    let pin = |x: f64, h: f64, reach: f64| {
        (reach > 0.0).then_some(Pin {
            at: Vec2::new(x, -h),
            reach,
            firm: true,
        })
    };
    match p.state {
        State::Climb => {
            let w = wall(p);
            let reach = ease(p.state_time / 0.16);
            let [near, far] = palms(p, &w);
            if p.climb_front {
                // Off the rim again before the feet get there.
                let reach = reach * ease((w.rim - 4.0) / 22.0);
                pins.hands = [(-1.0, near), (1.0, far)].map(|(side, (h, off, _))| {
                    pin(side * (21.0 + 3.0 * off), h, reach)
                });
            } else {
                pins.hands[0] = pin(w.edge + 7.0 * near.1, near.0, reach);
                // Two hands on one corner: the far one lies on the top edge.
                pins.far = pin(w.edge + 7.0 * far.1 - 7.0 * far.2, far.0, reach);
            }
        }
        State::Ledge => {
            if let Some((_, edge)) = over(p) {
                let reach = 1.0 - ease((edge - 3.0) / 15.0);
                pins.hands[0] = pin(edge, 0.0, reach);
                pins.far = pin(edge - 7.0, 0.0, 1.0 - ease((edge + 6.0) / 15.0));
            }
        }
        _ => {}
    }
    pins
}
