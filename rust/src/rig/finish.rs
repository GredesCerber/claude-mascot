//! The last part of a climb: from the first grip on the rim to standing on
//! top, in one go. Five ways to do it.
//!
//! `engine_climb` picks the way and moves the pet beside the window, then on
//! top of it, at the pace of these tracks. The tracks themselves are places of
//! the window, counted from its corner (x away from the window, y up), and the
//! picture makes up for the difference: the engine knows nothing of the arc
//! above the rim. What follows the landing goes on while the pet stands there.
use super::acts::{ambient, attend, ease};
use super::climb;
use super::keys::{sample, Ease::*, Key};
use super::{facing, scale, Pin, Pins, Pose, BODY_H, LEG, TOES};
use crate::engine::{ClimbFinish, Pet, State, CHIN_UPS, GRIP, PULL, SALTO, VAULT};
use crate::Vec2;
use std::f64::consts::PI;

/// The dip before the push.
const LOW: f64 = -GRIP - 6.0;
/// The feet on top: a body's half width behind the corner.
const TOP: f64 = -24.0;
/// Where the hands hold: the near one, the far one.
const HOLD: [f64; 2] = [-4.0, -11.0];
/// Seconds of the last reach from the wall to the rim.
const REACH: f64 = 0.07;

/// The picture at one moment, in places of the window.
struct Act {
    /// The point between the soles of a pet that stands upright.
    at: Vec2,
    /// Turn of the whole body around its middle in degrees, clockwise.
    turn: f64,
    /// Everything else, around that point.
    pose: Pose,
    /// Hold of the near and the far hand, and where on the top edge.
    grip: [f64; 2],
    hold: [f64; 2],
}

/// From the window's corner to the engine's root, in sprite pixels, y up, and
/// how far in from the edge the pet comes to stand.
fn root(p: &Pet) -> Option<(Vec2, f64)> {
    let rect = p.surface_prev.filter(|_| p.surface.is_some())?;
    let edge = if facing(p) < 0.0 {
        rect.x
    } else {
        rect.right()
    };
    let k = scale(p);
    let at = Vec2::new((p.pos.x - edge) * facing(p) / k, (rect.y - p.pos.y) / k);
    Some((at, rect.w / 2.0 / k))
}

/// The finish this picture is part of: that of the engine, and after the
/// landing the flourish of a pet that stands where it came down.
pub(super) fn current(p: &Pet) -> Option<ClimbFinish> {
    if p.state != State::Idle {
        return p.climb_finish();
    }
    p.rig.finish.filter(|finish| {
        finish.landed(p.time) && !p.dragging && p.social.is_none() && finish.window == p.surface_id
    })
}

/// Whether a change to `next` is part of the finish and no hand-off.
pub(super) fn goes_on(p: &Pet, next: State) -> bool {
    current(p).is_some_and(|finish| match (p.state, next) {
        (State::Climb, State::Ledge) => true,
        (State::Ledge, State::Idle) => finish.landed(p.time),
        _ => false,
    })
}

/// Keep or end the finish after a step of the simulation. `strayed`: the pet
/// has moved by itself, not with its window.
pub(super) fn follow(p: &Pet, strayed: bool) -> Option<ClimbFinish> {
    let turned = p.rig.last.is_some_and(|last| last.facing != facing(p));
    let standing = p.state == State::Idle;
    // The step that brought it on top still belongs to the climb.
    let strayed = strayed && p.state_time > 0.0;
    current(p).filter(|finish| !standing || p.time < finish.over() && !turned && !strayed)
}

/// Seconds since the hands took the rim.
#[cfg(test)]
pub(super) fn since(p: &Pet) -> Option<f64> {
    current(p).map(|finish| p.time - finish.at)
}

/// Where the near hand holds the edge, while it does.
#[cfg(test)]
pub(super) fn hold(p: &Pet) -> Option<f64> {
    let (act, ..) = act(p)?;
    (act.grip[0] == 1.0).then_some(act.hold[0])
}

/// From the engine's root to the feet of the picture.
#[cfg(test)]
pub(super) fn gap(p: &Pet) -> Option<Vec2> {
    let (act, _, root) = act(p)?;
    Some(Vec2::new(act.at.x - root.x, act.at.y - root.y))
}

/// The picture, seconds since the grip, and the engine's root.
fn act(p: &Pet) -> Option<(Act, f64, Vec2)> {
    let finish = current(p)?;
    let t = (p.time - finish.at).max(0.0);
    let mut act = match finish.way {
        SALTO => salto(t),
        VAULT => vault(t),
        PULL => pull(t),
        3 => clumsy(t),
        _ => chins(t),
    };
    if p.state == State::Idle {
        // It stands where it landed, whatever the window does by now.
        return Some((act, t, Vec2::new(TOP, 0.0)));
    }
    let (root, middle) = root(p)?;
    // On a window narrower than the pet it lands in the middle.
    let pace = finish.pace();
    act.at.x += (-TOP - middle).max(0.0) * ease((t - pace.up) / (pace.land - pace.up));
    Some((act, t, root))
}

pub(super) fn pose(p: &Pet) -> Option<Pose> {
    let (act, t, root) = act(p)?;
    let mut pose = act.pose;
    let way = Vec2::new(act.at.x - root.x, act.at.y - root.y);
    pose.x += way.x;
    pose.y += way.y;
    for foot in &mut pose.feet {
        foot.x += way.x;
        foot.y += way.y;
    }
    if t < 0.08 {
        let w = ease(t / 0.08);
        pose = climb::climb(p).zip(pose, |a, b| a + (b - a) * w);
    }
    // Breathing comes back with the end of the flourish.
    let left = current(p).map_or(0.0, |finish| finish.over() - p.time);
    ambient(p, &mut pose, ease((0.4 - left) / 0.6), 1.0);
    attend(p, &mut pose);
    Some(pose)
}

/// Middle of the body, from the feet anchor: x forward, y down.
pub(super) fn middle(pose: &Pose) -> Vec2 {
    Vec2::new(pose.x.round(), -(LEG + pose.y + BODY_H / 2.0).round())
}

/// Turn of the picture and the point it turns around.
pub(super) fn turn(p: &Pet) -> Option<(f64, Vec2)> {
    let (act, ..) = act(p)?;
    const STEP: f64 = PI / 24.0;
    let steps = (act.turn.to_radians() / STEP).round();
    (steps.rem_euclid(48.0) != 0.0).then(|| (steps * STEP, middle(&super::pose(p))))
}

pub(super) fn pins(p: &Pet) -> Option<Pins> {
    let (act, t, root) = act(p)?;
    let mut pins = Pins::NONE;
    let turn = turn(p);
    let wall = climb::holds(p);
    // A pet that started just under the rim has not quite got hold of it yet.
    let grasp = match p.state {
        State::Climb => ease(p.state_time / climb::GRASP),
        _ => 1.0,
    };
    let hold = |side: usize| {
        let reach = act.grip[side] * grasp;
        if reach <= 0.0 {
            return None;
        }
        let rim = Vec2::new(act.hold[side] - root.x, root.y);
        // The last reach: off the wall, up and onto the rim. One hand is a
        // moment ahead of the other.
        let u = ease((t - 0.03 * side as f64) / REACH);
        let from = wall[side].map_or(rim, |pin| pin.at);
        let mut at = Vec2::new(
            from.x + (rim.x - from.x) * u + 5.0 * (PI * u).sin(),
            from.y + (rim.y - from.y) * u,
        );
        if let Some((angle, middle)) = turn {
            // The finished picture is turned as a whole: turn the hand back.
            let (x, y) = (at.x - middle.x, at.y - middle.y);
            let (sin, cos) = angle.sin_cos();
            at = Vec2::new(middle.x + x * cos + y * sin, middle.y - x * sin + y * cos);
        }
        Some(Pin {
            at,
            reach,
            firm: true,
        })
    };
    pins.hands[0] = hold(0);
    pins.far = hold(1);
    Some(pins)
}

/// A track that leaves `from` at rest and arrives with the speed `out`.
fn launch(t: f64, (start, from): (f64, f64), (end, to): (f64, f64), out: f64) -> f64 {
    let length = end - start;
    let u = ((t - start) / length).clamp(0.0, 1.0);
    from + (to - from) * u * u * (3.0 - 2.0 * u) + out * length * u * u * (u - 1.0)
}

/// Puts the middle of sole `i` to a place of the window.
fn sole(act: &mut Act, i: usize, x: f64, y: f64, weight: f64) {
    let foot = &mut act.pose.feet[i];
    foot.x += (x - act.at.x - TOES[i] - 2.5 - foot.x) * weight;
    foot.y += (y - act.at.y - foot.y) * weight;
}

/// Lets go of the wall or the ground: every foot goes to its free place.
fn loosen(act: &mut Act, weight: f64, free: [(f64, f64); 4]) {
    for (foot, (x, y)) in act.pose.feet.iter_mut().zip(free) {
        foot.x += (x - foot.x) * weight;
        foot.y += (y - foot.y) * weight;
    }
}

/// What all ways have in common: hanging from the rim with the soles on the
/// wall until `off`; from the side view to the front between `off` and `on`.
fn hanging(t: f64, at: Vec2, off: f64, on: f64) -> Act {
    let mut pose = Pose::NEUTRAL;
    pose.slim = 1.0 - ease((t - off) / (on - off));
    pose.arm[1] = 1.0 - pose.slim;
    pose.shine = 2.0 * pose.slim - 1.0;
    let away = ease((t - off + 0.05) / 0.08);
    pose.look = Vec2::new(-4.0 * (1.0 - away), -3.0 * (1.0 - away));
    let mut act = Act {
        at,
        turn: 0.0,
        pose,
        grip: [1.0; 2],
        hold: HOLD,
    };
    for i in 0..2 {
        sole(&mut act, i, 3.0, [-72.0, -65.0][i], 1.0 - away);
    }
    // The outer pair hangs in the air and draws up with the body.
    for i in 2..4 {
        act.pose.feet[i] = [Vec2::new(-3.0, 2.0), Vec2::new(-5.0, 4.0)][i - 2];
    }
    act
}

/// Touched down: pressed low, up past the neutral height, still.
fn landing(act: &mut Act, t: f64, size: f64) {
    let press = size
        * sample(
            t,
            &[
                (-0.01, 0.0, Both),
                (0.045, 1.0, Out),
                (0.09, 0.88, Both),
                (0.20, -0.30, Both),
                (0.29, 0.08, Both),
                (0.36, 0.0, Both),
            ],
        );
    act.pose.sq -= 0.25 * press;
    act.pose.y -= 9.5 * press.max(0.0) - 1.5 * (-press).max(0.0);
    for (i, foot) in act.pose.feet.iter_mut().enumerate() {
        foot.x += [-5.0, -2.0, 2.0, 5.0][i] * press.max(0.0);
    }
}

/// Dip, spring off, one tucked turn backwards, down, arms up.
fn salto(t: f64) -> Act {
    const DIP: f64 = 0.085;
    const OFF: f64 = 0.20;
    const APEX: f64 = 0.385;
    const LAND: f64 = 0.54;
    const HIGH: f64 = 27.0;
    let fall = 2.0 * HIGH / (LAND - APEX).powi(2);
    let flight = |t: f64| HIGH - fall * (t - APEX).powi(2) / 2.0;
    let y = if t < DIP {
        sample(t, &[(0.0, -GRIP, Both), (DIP, LOW, Both)])
    } else if t < OFF {
        launch(t, (DIP, LOW), (OFF, flight(OFF)), fall * (APEX - OFF))
    } else {
        flight(t.min(LAND))
    };
    let x = sample(
        t,
        &[(0.0, -TOP, Both), (0.15, -TOP, Both), (LAND, TOP, Both)],
    );
    let mut act = hanging(t, Vec2::new(x, y), 0.18, 0.30);
    let u = ((t - OFF + 0.02) / (LAND - OFF)).clamp(0.0, 1.0);
    act.turn = -360.0 * (0.5 * u + 0.5 * ease(u));
    act.grip = [1.0 - ease((t - OFF + 0.01) / 0.035); 2];
    act.pose.sq = sample(
        t,
        &[
            (0.0, 1.04, Both),
            (DIP, 0.86, Both),
            (0.18, 1.17, Both),
            (0.28, 0.86, Both),
            (0.44, 0.86, Both),
            (LAND, 1.06, Both),
            (LAND + 0.045, 1.0, Out),
        ],
    );
    // Legs in while it turns, out for the ground.
    let tuck = ease((t - OFF) / 0.07) * (1.0 - ease((t - 0.44) / 0.08));
    loosen(
        &mut act,
        ease((t - OFF) / 0.05),
        [(5.0, 8.0), (1.0, 6.0), (-1.0, 7.0), (-5.0, 5.0)].map(|(x, y)| (x * tuck, y * tuck)),
    );
    landing(&mut act, t - LAND, 1.0);
    // Ta-da.
    let cheer = [
        (OFF, 0.0, Both),
        (0.29, -6.0, Both),
        (0.44, -5.0, Both),
        (0.53, 12.0, Both),
        (0.585, 7.0, Both),
        (0.71, 27.0, Out),
        (1.02, 24.0, Both),
        (1.18, -3.0, Both),
        (1.30, 0.0, Both),
    ];
    let wide = [
        (0.44, -1.0, Both),
        (0.71, 4.0, Both),
        (1.02, 4.0, Both),
        (1.18, 0.0, Both),
    ];
    act.pose.hands = [Vec2::new(sample(t, &wide), sample(t, &cheer)); 2];
    let joy = f64::from((0.66..1.10).contains(&t));
    act.pose.eyes_both(|eye| eye.happy = joy);
    act.pose.open = 1.0 + 0.25 * tuck;
    act.pose.cheeks = ease((t - 0.62) / 0.1) * (1.0 - ease((t - 1.15) / 0.3));
    act
}

/// One hand stays on the rim, everything else swings over it, legs first.
fn vault(t: f64) -> Act {
    const DIP: f64 = 0.08;
    const LAND: f64 = 0.44;
    const HALF: f64 = LEG + BODY_H / 2.0;
    let u = ((t - DIP) / (LAND - DIP)).clamp(0.0, 1.0);
    let way = 0.35 * u.powf(1.5) + 0.65 * ease(u);
    // The middle of the body runs around the hand.
    let hand = HOLD[0];
    let (from, to) = (
        Vec2::new(-TOP - hand, LOW + HALF),
        Vec2::new(TOP - hand, HALF),
    );
    let mix = |a: f64, b: f64| a + (b - a) * way;
    let angle = mix(from.y.atan2(from.x), to.y.atan2(to.x));
    let reach = mix(from.x.hypot(from.y), to.x.hypot(to.y));
    let y = if t < DIP {
        sample(t, &[(0.0, -GRIP, Both), (DIP, LOW, Both)])
    } else {
        reach * angle.sin() - HALF
    };
    let mut act = hanging(t, Vec2::new(hand + reach * angle.cos(), y), 0.12, 0.34);
    act.turn = 84.0 * (PI * way.powf(0.85)).sin();
    act.grip = [
        // Until the body has passed over it.
        1.0 - ease((t - 0.285) / 0.04),
        1.0 - ease((t - DIP) / 0.05),
    ];
    act.pose.sq = sample(
        t,
        &[
            (0.0, 1.04, Both),
            (DIP, 0.88, Both),
            (0.17, 1.12, Both),
            (0.34, 1.0, Both),
        ],
    );
    // The first pair leads, the second one trails.
    let lag = (PI * u).sin();
    loosen(
        &mut act,
        ease((t - DIP) / 0.08),
        [(-4.0, -1.0), (-2.0, 0.0), (5.0, 5.0), (7.0, 6.0)].map(|(x, y)| (x * lag, y * lag)),
    );
    landing(&mut act, t - LAND, 0.62);
    let balance = ease((t - DIP) / 0.10) * (1.0 - ease((t - LAND) / 0.16));
    act.pose.hands[1] = Vec2::new(3.0 * balance, 13.0 * balance);
    // Nothing to it: dusts off its hands.
    let dust = ease((t - 0.84) / 0.08) * (1.0 - ease((t - 1.22) / 0.10));
    let clap = (t * 2.0 * PI * 5.2).sin();
    act.pose.hands[0].y += dust * (3.0 + 4.0 * clap);
    act.pose.hands[1].y += dust * (3.0 - 4.0 * clap);
    act.pose.eyes_both(|eye| eye.flat = f64::from(dust > 0.5));
    act.pose.open += 0.15 * lag;
    act
}

/// Two hands, one pull, over the edge on the belly and up.
fn pull(t: f64) -> Act {
    let x: &[Key] = &[
        (0.0, -TOP, Both),
        (0.14, -TOP, Both),
        (0.32, 16.0, Both),
        (0.48, -8.0, Both),
        (0.64, TOP, Out),
    ];
    let y: &[Key] = &[
        (0.0, -GRIP, Both),
        (0.11, LOW, Both),
        (0.33, -11.0, Both),
        (0.48, -9.0, Both),
        (0.62, 0.0, Both),
    ];
    let mut act = hanging(t, Vec2::new(sample(t, x), sample(t, y)), 0.22, 0.46);
    act.grip = [1.0 - ease((t - 0.50) / 0.06), 1.0 - ease((t - 0.40) / 0.06)];
    // Belly on the edge: the near hand takes a new hold further in.
    act.hold[0] -= 28.0 * ease((t - 0.31) / 0.10);
    let roll = sample(
        t,
        &[
            (0.0, -0.10, Both),
            (0.12, -0.02, Both),
            (0.32, -0.27, Both),
            (0.46, -0.30, Both),
            (0.60, 0.07, Both),
            (0.74, 0.0, Both),
        ],
    );
    (act.pose.lean, act.pose.skew) = (roll, roll);
    act.pose.sq = sample(
        t,
        &[
            (0.0, 1.04, Both),
            (0.12, 0.88, Both),
            (0.22, 1.15, Both),
            (0.35, 0.94, Both),
            (0.48, 0.92, Both),
            (0.62, 1.0, Both),
        ],
    );
    // The legs are thrown up behind, then drawn under the body.
    let kick = sample(
        t,
        &[(0.18, 0.0, Both), (0.42, 1.0, Both), (0.61, 0.0, Both)],
    );
    loosen(
        &mut act,
        ease((t - 0.18) / 0.10),
        [(6.0, 2.0), (7.0, 5.0), (10.0, 10.0), (12.0, 13.0)].map(|(x, y)| (x * kick, y * kick)),
    );
    landing(&mut act, t - 0.61, 0.8);
    let arms = sample(
        t,
        &[
            (0.46, -8.0, Both),
            (0.66, -9.0, Both),
            (0.84, 4.0, Both),
            (0.98, 0.0, Both),
        ],
    );
    act.pose.hands = [Vec2::new(1.0, arms); 2];
    let strain = f64::from((0.12..0.27).contains(&t));
    act.pose.eyes_both(|eye| eye.squeeze = strain);
    act
}

/// One, two, and with a lot of trembling three. Then over the edge.
fn chins(t: f64) -> Act {
    if t >= CHIN_UPS {
        return pull(t - CHIN_UPS);
    }
    let up = sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.12, -6.0, Both),
            (0.42, 28.0, Both),
            (0.52, 28.0, Both),
            (0.80, -6.0, Both),
            (1.10, 28.0, Both),
            (1.20, 28.0, Both),
            (1.48, -6.0, Both),
            (1.90, 14.0, Both),
            (2.02, 10.0, Both),
            (2.28, 28.0, Both),
            (2.40, 28.0, Both),
            (CHIN_UPS, 0.0, Both),
        ],
    );
    let mut act = hanging(0.0, Vec2::new(-TOP, up - GRIP), 0.22, 0.46);
    // The soles hang along; they do not walk up the wall.
    for foot in act.pose.feet.iter_mut().take(2) {
        foot.y += up.max(-3.0);
    }
    let hard = ease((t - 1.5) / 0.1) * (1.0 - ease((t - 2.42) / 0.1));
    act.pose.x += 0.9 * hard * (t * 52.0).sin();
    act.pose.lean = -0.10 - 0.002 * up;
    act.pose.skew = act.pose.lean;
    act.pose.sq = 1.04;
    act.pose.hands = [Vec2::new(1.0, -8.0); 2];
    let high = ease((up - 16.0) / 10.0);
    act.pose.look = Vec2::new(-4.0 + 5.0 * high, -3.0 + 2.0 * high);
    act.pose.eyes_both(|eye| {
        eye.squeeze = f64::from(hard > 0.5);
        eye.happy = f64::from(high > 0.6 && hard <= 0.5);
    });
    act
}

/// Slips, hangs on its belly and paddles, tips over, and nobody saw it.
fn clumsy(t: f64) -> Act {
    let x: &[Key] = &[
        (0.0, -TOP, Both),
        (0.36, -TOP, Both),
        (0.54, 11.0, Both),
        (0.96, 1.0, Both),
        (1.16, TOP, Both),
    ];
    let y: &[Key] = &[
        (0.0, -GRIP, Both),
        (0.11, LOW, Both),
        (0.25, -38.0, Both),
        (0.36, -52.0, In),
        (0.53, -11.0, Both),
        (0.96, -10.0, Both),
        (1.08, -3.0, Both),
        (1.20, 0.0, In),
    ];
    let mut act = hanging(t, Vec2::new(sample(t, x), sample(t, y)), 0.27, 0.70);
    act.grip = [1.0 - ease((t - 0.94) / 0.06), 1.0 - ease((t - 0.62) / 0.06)];
    act.hold[0] -= 34.0 * ease((t - 0.47) / 0.12);
    let stuck = ease((t - 0.52) / 0.06) * (1.0 - ease((t - 0.96) / 0.08));
    let beat = (t - 0.54) * 2.0 * PI / 0.21;
    let roll = 0.05 * stuck * beat.sin()
        + sample(
            t,
            &[
                (0.0, -0.10, Both),
                (0.25, -0.16, Both),
                (0.36, 0.0, Both),
                (0.54, -0.28, Both),
                (0.96, -0.28, Both),
                (1.10, 0.0, Both),
            ],
        );
    (act.pose.lean, act.pose.skew) = (roll, roll);
    act.turn = sample(
        t,
        &[
            (0.94, 0.0, Both),
            (1.12, -94.0, In),
            (1.20, -80.0, Both),
            (1.34, 0.0, In),
        ],
    );
    act.pose.sq = sample(
        t,
        &[
            (0.0, 1.04, Both),
            (0.11, 0.88, Both),
            (0.22, 1.10, Both),
            (0.36, 1.18, Both),
            (0.54, 0.94, Both),
            (1.10, 0.92, Both),
            (1.34, 1.0, Both),
            (1.39, 0.84, Out),
            (1.52, 1.02, Both),
            (1.64, 0.96, Both),
        ],
    );
    // Two strokes in the air behind the edge.
    let stroke = |late: f64| stuck * (beat + late).sin();
    let free = [
        (4.0, 2.0, stroke(0.0)),
        (6.0, 4.0, stroke(0.5)),
        (9.0, 8.0, stroke(PI)),
        (11.0, 10.0, stroke(PI + 0.5)),
    ]
    .map(|(x, y, kick)| (stuck * x + 3.0 * kick, stuck * y + 7.0 * kick));
    loosen(&mut act, ease((t - 0.40) / 0.10), free);
    // Sits where it fell.
    act.pose.y -= 12.0 * ease((t - 1.18) / 0.16);
    let arms = sample(
        t,
        &[
            (0.94, 0.0, Both),
            (1.10, 16.0, Both),
            (1.34, 12.0, Both),
            (1.42, -9.0, In),
            (1.60, -6.0, Both),
        ],
    );
    act.pose.hands = [Vec2::new(1.0, arms); 2];
    let strain = (0.12..0.36).contains(&t) || (1.00..1.40).contains(&t);
    act.pose.eyes_both(|eye| eye.squeeze = f64::from(strain));
    act.pose.look.x += sample(
        t,
        &[
            (1.42, 0.0, Both),
            (1.52, -5.0, Both),
            (1.74, -5.0, Both),
            (1.84, 5.0, Both),
            (2.06, 5.0, Both),
            (2.16, 0.0, Both),
        ],
    );
    act.pose.open += 0.3 * stuck;
    act.pose.cheeks = ease((t - 1.4) / 0.2) * (1.0 - ease((t - 2.4) / 0.3));
    act
}
