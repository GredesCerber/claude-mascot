//! Three dances. A groove: the weight goes from one pair of feet to the other
//! and everything else follows it. A robot, until it runs into an error. And
//! disco: point, spin, and wait for the applause.
use super::*;
use crate::rig::scenes::paint::life;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Mood::{Dot, Flat, Happy};

pub(super) const DANCE: Calm = Calm {
    action: Action::Dance,
    odds: [&[4, 2, 3], &[3, 2, 5], &[3, 5, 1], &[5, 3, 3]],
    length: END,
    pose: |p, way, t| match way {
        1 => robot(t),
        2 => disco(t),
        _ => groove(t, p.motion_profile()),
    },
    front: |stage, way| {
        if way == 2 {
            glint(stage);
        }
    },
    ..Calm::BARE
};

const END: f64 = 3.0;

/// The beat of the groove: one shift of the weight.
const BEAT: f64 = 0.3;
const FIRST: f64 = 0.3;
const SHIFTS: f64 = 7.0;

/// Which pair carries the weight, -1 to 1. It goes over quickly and stays.
fn weight(t: f64) -> f64 {
    let n = (t - FIRST) / BEAT;
    let count = n.clamp(0.0, SHIFTS).floor();
    let side = |n: f64| if n % 2.0 == 0.0 { -1.0 } else { 1.0 };
    let from = if count == 0.0 { 0.0 } else { side(count - 1.0) };
    let to = if count >= SHIFTS { 0.0 } else { side(count) };
    from + (to - from) * ease((n.min(SHIFTS + 1.0) - count) / 0.72)
}

fn groove(t: f64, temper: usize) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        // Catches the beat first: a nod, and another one.
        sq: &[(0.0, 1.0, Both), (0.12, 0.93, Out), (0.24, 1.02, Both), (0.34, 1.0, Both),
            (2.36, 1.0, Both), (2.46, 0.88, Out), (2.6, 1.07, Over), (2.8, 1.05, Both),
            (2.94, 1.0, Both)],
        lean: &[(2.4, 0.0, Both), (2.6, -0.11, Over), (2.78, -0.1, Both), (2.95, 0.0, Both)],
        up: [
            &[(0.05, 0.0, Both), (0.3, 5.0, Both), (2.4, 5.0, Both), (2.58, -3.0, Out),
                (2.8, -3.0, Both), (2.95, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.3, 5.0, Both), (2.4, 2.0, Both), (2.6, 23.0, Over),
                (2.78, 22.0, Both), (2.95, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (1.38, Happy, Happy), (2.86, Dot, Dot)],
        blinks: &[0.94],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let size = [1.0, 1.25, 0.75, 1.1][temper];
    let mut act = Act::at(t, &ACT);
    let (now, late) = (weight(t), weight(t - 0.07));
    let on = hold(t, 0.2, 2.5, 0.2);
    // Lands on every beat, light in between.
    let beat = ((t - FIRST) / BEAT).rem_euclid(1.0);
    let drop = on * (1.0 - (beat - 0.62).abs() / 0.5).max(0.0).powi(2);
    act.sq -= 0.085 * size * drop;
    act.shake = 7.0 * size.min(1.1) * now;
    act.lean += 0.115 * size * now;
    // Half way through the hands join in, high.
    let high = hold(t, 1.42, 2.4, 0.25);
    act.up[0] += size * (9.0 + 4.0 * high) * late + 10.0 * high;
    act.up[1] -= size * (9.0 + 4.0 * high) * late - 10.0 * high;
    act.out[0] -= 2.0 * late;
    act.out[1] += 2.0 * late;
    act.look.x = 5.0 * weight(t + 0.07);
    act.look.y -= 2.0 * high;
    let mut pose = act.pose();
    // The head arrives last.
    pose.skew = -1.1 * size * 0.1 * (now - late);
    // The pair without weight comes along: up, in, a touch, and back.
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        let side = if i < 2 { -1.0 } else { 1.0 };
        let free = (-side * now).max(0.0);
        foot.y += 5.5 * size * (PI * free.min(0.8)).sin() * [1.0, 0.7, 0.7, 1.0][i];
        foot.x -= side * 5.0 * free;
    }
    pose
}

/// One position of the robot: hands, lean, look, crouch.
type Position = ([f64; 2], f64, f64, f64);
const STILL: Position = ([0.0; 2], 0.0, 0.0, 0.0);
const POSITIONS: [Position; 7] = [
    ([-4.0, 20.0], 0.0, 5.0, 0.0),
    ([20.0, -4.0], 0.0, -5.0, 0.0),
    ([20.0, -4.0], 0.15, 0.0, 4.0),
    ([8.0, 8.0], -0.15, 0.0, 0.0),
    ([-4.0, 20.0], -0.15, 5.0, 4.0),
    ([20.0, 20.0], 0.0, 0.0, 5.0),
    ([20.0, -4.0], 0.12, -5.0, 0.0),
];
/// From position to position, and where the program hangs.
const STEP: f64 = 0.235;
const HANGS: f64 = 1.6;
const OFF: f64 = 2.12;

fn robot(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(OFF, 1.0, Both), (2.24, 0.84, Out), (2.3, 0.87, Both), (2.62, 0.87, Both),
            (2.74, 1.09, Out), (2.84, 0.98, Both), (2.94, 1.0, Both)],
        lean: &[(OFF, 0.0, Both), (2.24, 0.24, Out), (2.3, 0.2, Both), (2.62, 0.2, Both),
            (2.74, 0.0, Both)],
        up: [
            &[(OFF, 0.0, Both), (2.22, -8.0, Out), (2.62, -8.0, Both), (2.74, 6.0, Out),
                (2.94, 0.0, Both)],
            &[(OFF, 0.0, Both), (2.22, -8.0, Out), (2.62, -8.0, Both), (2.74, 6.0, Out),
                (2.94, 0.0, Both)],
        ],
        look: [&[], &[(OFF, 0.0, Both), (2.24, 4.0, Out), (2.6, 4.0, Both), (2.7, 0.0, Both)]],
        // Switched off, and on again, one eye after the other.
        lids: [
            &[(OFF, 1.0, Both), (2.18, 0.0, Out), (2.64, 0.0, Both), (2.68, 1.3, Out),
                (2.85, 1.0, Both)],
            &[(OFF, 1.0, Both), (2.18, 0.0, Out), (2.46, 0.0, Both), (2.5, 1.3, Out),
                (2.85, 1.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.1, Flat, Flat), (OFF, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // Hanging, it starts on the same step again and again.
    let mut n = ((t - 0.1) / STEP).clamp(0.0, 6.38);
    if t > HANGS {
        let again = ((t - HANGS) / 0.17).fract();
        n -= 0.36 * (again / 0.2).min(1.0) * (1.0 - ((again - 0.2) / 0.45).clamp(0.0, 1.0));
        act.lids[0] *= if again < 0.5 { 0.4 } else { 1.0 };
    }
    let at = |i: usize| match i {
        0 => STILL,
        i => POSITIONS[(i - 1).min(POSITIONS.len() - 1)],
    };
    let i = n as usize;
    // A motor: starts at once, stops at once, and shivers.
    let u = (n.fract() / 0.34).min(1.0);
    let after = (n.fract() - 0.34).max(0.0) * STEP;
    let shiver = (-after * 26.0).exp() * (after * 95.0).sin();
    let (from, to) = (at(i), at(i + 1));
    let left = 1.0 - ease((t - OFF) / 0.07);
    let go = |a: f64, b: f64| (a + (b - a) * (u + 0.16 * shiver)) * left;
    for side in [0, 1] {
        act.up[side] += go(from.0[side], to.0[side]);
        act.out[side] = (0.25 * act.up[side]).clamp(0.0, 5.0) * left;
    }
    act.lean += go(from.1, to.1);
    act.look.x += go(from.2, to.2);
    act.crouch += go(from.3, to.3);
    let mut pose = act.pose();
    // The feet are lifted and put down flat, a pair per position.
    let lifted = if i.is_multiple_of(2) { 0 } else { 2 };
    for foot in &mut pose.feet[lifted..lifted + 2] {
        foot.y += 4.0 * left * (PI * (n.fract() / 0.4).min(1.0)).sin() * f64::from(t > 0.1);
    }
    pose
}

/// Up from the floor, `TURNS` times around, and down again.
const LEAP: (f64, f64) = (1.36, 1.84);
const TURNS: f64 = 2.0;

fn disco(t: f64) -> Pose {
    #[rustfmt::skip]
    const ACT: Tracks = Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (0.12, 0.92, Both), (0.26, 1.08, Over), (0.4, 1.05, Both),
            (0.5, 0.9, Both), (0.6, 0.96, Both), (0.74, 1.08, Over), (0.86, 1.05, Both),
            (0.98, 0.9, Both), (1.08, 0.95, Both), (1.32, 0.78, Both), (1.4, 1.14, Out),
            (1.8, 1.04, Both), (1.9, 0.78, Out), (2.06, 1.1, Over), (2.6, 1.07, Both),
            (2.74, 0.95, Both), (2.9, 1.0, Both)],
        lean: &[(0.0, 0.0, Both), (0.12, 0.05, Both), (0.28, -0.17, Over), (0.4, -0.16, Both),
            (0.54, 0.16, Over), (0.64, 0.15, Both), (0.76, -0.17, Over), (0.88, -0.16, Both),
            (1.02, 0.16, Over), (1.1, 0.15, Both), (1.3, 0.1, Both), (1.4, 0.0, Both),
            (1.86, 0.0, Both), (2.06, -0.15, Over), (2.6, -0.13, Both), (2.8, 0.03, Both),
            (2.94, 0.0, Both)],
        spread: &[(0.0, 0.0, Both), (0.16, 5.0, Both), (1.38, 5.0, Both), (1.5, 0.0, Both),
            (1.72, 0.0, Both), (1.82, 7.0, Out)],
        up: [
            &[(0.0, 0.0, Both), (0.2, -4.0, Both), (1.1, -4.0, Both), (1.3, 3.0, Both),
                (1.84, 3.0, Both), (2.0, -3.0, Both), (2.66, -3.0, Both), (2.9, 0.0, Both)],
            &[(0.0, 0.0, Both), (0.12, -6.0, Both), (0.28, 25.0, Over), (0.4, 24.0, Both),
                (0.54, -7.0, Out), (0.64, -6.0, Both), (0.76, 25.0, Over), (0.88, 24.0, Both),
                (1.02, -7.0, Out), (1.1, -6.0, Both), (1.3, 3.0, Both), (1.84, 3.0, Both),
                (1.92, -5.0, Both), (2.08, 26.0, Over), (2.62, 24.0, Both), (2.88, 0.0, Both)],
        ],
        // One hand on the hip, the other one tells where to look.
        over: [
            &[(0.0, 0.0, Both), (0.2, 8.0, Both), (1.2, 8.0, Both), (1.3, 0.0, Both),
                (1.88, 0.0, Both), (2.0, 8.0, Both), (2.66, 8.0, Both), (2.84, 0.0, Both)],
            &[(0.4, 0.0, Both), (0.54, 22.0, Out), (0.64, 22.0, Both), (0.72, 0.0, Both),
                (0.88, 0.0, Both), (1.02, 22.0, Out), (1.12, 22.0, Both), (1.24, 0.0, Both)],
        ],
        out: [
            &[],
            &[(0.12, 0.0, Both), (0.28, 6.0, Over), (0.4, 6.0, Both), (0.5, 0.0, Both),
                (0.62, 0.0, Both), (0.76, 6.0, Over), (0.88, 6.0, Both), (0.98, 0.0, Both),
                (1.92, 0.0, Both), (2.08, 5.0, Over), (2.62, 5.0, Both), (2.84, 0.0, Both)],
        ],
        look: [
            &[(0.05, 0.0, Both), (0.18, 6.0, Both), (0.4, 6.0, Both), (0.48, -4.0, Both),
                (0.62, -4.0, Both), (0.7, 6.0, Both), (0.88, 6.0, Both), (0.96, -4.0, Both),
                (1.12, -4.0, Both), (1.3, -6.0, Both), (1.36, 0.0, Both), (1.88, 0.0, Both),
                (2.0, 5.0, Both), (2.3, 5.0, Both), (2.4, 0.0, Both)],
            &[(0.05, 0.0, Both), (0.18, -4.0, Both), (0.4, -4.0, Both), (0.48, 4.0, Both),
                (0.62, 4.0, Both), (0.7, -4.0, Both), (0.88, -4.0, Both), (0.96, 4.0, Both),
                (1.12, 4.0, Both), (1.3, 0.0, Both), (1.9, 0.0, Both), (2.0, -4.0, Both),
                (2.3, -4.0, Both), (2.4, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.98, Happy, Happy), (1.24, Dot, Dot), (2.42, Dot, Happy),
            (2.78, Dot, Dot)],
        breath: &[(0.0, 0.0, Both)],
        ..Tracks::REST
    };
    let mut act = Act::at(t, &ACT);
    // The hips are on the beat even while the hand points.
    act.shake = 3.0 * hold(t, 0.15, 1.25, 0.15) * (TAU * (t - 0.2) / 0.48).sin()
        + 1.8 * hold(t, 2.1, 2.6, 0.12) * (TAU * t / 0.24).sin();
    act.hop(&[(LEAP.0, LEAP.1, 17.0)]);
    let mut pose = act.pose();
    gather(&mut pose, (t, END), 2.7, 7.0);
    let spin = spin(t);
    if spin > 0.0 && spin < 1.0 {
        let (sin, cos) = (TAU * TURNS * spin).sin_cos();
        pose.slim = sin.abs();
        pose.back = f64::from(cos < 0.0);
        pose.shine = -cos;
        pose.look.x = 9.0 * sin;
        pose.arm = [0.45 + 0.35 * cos.abs(); 2];
        for (i, foot) in pose.feet.iter_mut().enumerate() {
            foot.x += [5.0, 2.0, -2.0, -5.0][i] * bump(spin, 0.0, 1.0);
        }
    }
    pose
}

/// Quick at first, and it slows down as the arms open.
fn spin(t: f64) -> f64 {
    Ease::Out.at(part(t, LEAP.0 + 0.02, LEAP.1 + 0.02))
}

/// The raised finger sparkles.
fn glint(stage: &mut Stage<'_, '_>) {
    for (k, at) in [0.26, 0.74, 2.12].into_iter().enumerate() {
        let Some(u) = life(stage.t, at, if k == 2 { 0.36 } else { 0.15 }) else {
            continue;
        };
        let palm = stage.palm(1);
        let size = 1 + (2.9 * (PI * u).sin()) as usize;
        let at = Vec2::new(palm.x + 3.0, palm.y - 13.0);
        stage.brush.star(at.x, at.y, size.min(3), 0xF6B23C);
    }
}
