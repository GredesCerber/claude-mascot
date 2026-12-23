//! Scene 39. One foot finds the beat, then the whole pet joins in.
use super::cast::{chance, palm, Act, Mood, Tracks};
use super::paint::{fan, life, Art};
use super::{Scene, Stage};
use crate::render::{FEET_X, FEET_Y};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use std::f64::consts::PI;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(in crate::rig) const SCENE: Scene = Scene {
    id: 39,
    pose,
    holds: |t| [sample(t, GRIP) == 1.0; 2],
    front,
    ..Scene::BARE
};

const DROP: f64 = 1.3;
const BEAT: f64 = 0.46;

#[rustfmt::skip]
const HANDS: &[Key] = &[(0.62, 0.0, Both), (0.86, 11.25, Both), (0.94, 9.0, Both), (1.02, 9.0, Both),
    (1.2, 0.0, Both), (4.2, 0.0, Both), (4.6, -6.75, Both), (4.92, -6.75, Both),
    (5.02, 18.75, Out), (5.4, 11.25, Both), (5.55, 0.0, Both), (5.92, 17.25, Over),
    (6.02, 11.25, Both), (6.1, 26.25, Out), (6.4, 0.0, Both)];

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.2,
    sq: &[(0.42, 1.0, Both), (0.47, 0.8, Out), (0.62, 1.05, Both), (0.8, 1.0, Both),
        (0.92, 0.95, Both), (1.05, 1.0, Both), (4.2, 1.0, Both), (4.55, 0.76, Both),
        (4.9, 0.7, Both), (5.0, 1.22, Out), (5.2, 1.05, Both), (5.38, 1.05, Both),
        (5.43, 0.74, Out), (5.6, 1.0, Both), (5.92, 1.1, Both), (6.02, 0.86, Both),
        (6.1, 1.12, Out), (6.3, 1.0, Both), (6.5, 1.0, Both), (6.55, 0.85, Out),
        (6.7, 1.03, Both), (6.85, 1.0, Both)],
    lean: &[(0.42, 0.0, Both), (0.5, -0.1, Both), (0.85, -0.08, Both), (0.95, 0.02, Both),
        (1.05, 0.0, Both), (6.5, 0.0, Both), (6.6, 0.06, Both), (6.8, 0.0, Both)],
    // Widen the stance with the deep crouch, then fold the legs in flight.
    spread: &[(4.2, 0.0, Both), (4.55, 4.0, Both), (4.87, 5.0, Both), (5.02, 0.0, Both)],
    tuck: &[(4.9, 0.0, Both), (5.1, 1.0, Both), (5.4, 1.0, Both)],
    up: [HANDS; 2],
    look: [
        &[(0.55, 0.0, Both), (0.65, -5.0, Both), (0.86, -5.0, Both), (1.0, 0.0, Both),
            (1.12, 4.0, Both), (1.7, 4.0, Both), (1.85, -3.0, Both), (2.1, -3.0, Both),
            (2.3, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.0, Both), (0.34, -4.0, Both), (0.43, 0.0, Both),
            (0.6, -3.2, Both), (0.86, -3.2, Both), (1.0, 0.0, Both), (1.12, -1.6, Both),
            (1.7, -1.6, Both), (1.85, 3.2, Both), (2.1, 3.2, Both), (2.3, 0.0, Both),
            (6.1, 0.0, Both), (6.2, -5.2, Both), (6.4, -5.2, Both), (6.5, -2.4, Both),
            (6.62, -0.8, Both), (6.7, 2.4, Both), (6.84, 2.4, Both), (6.95, 0.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (0.42, Squeeze, Squeeze), (0.56, Dot, Dot), (2.3, Happy, Happy),
        (4.4, Squeeze, Squeeze), (5.0, Happy, Happy), (6.08, Dot, Dot), (6.5, Squeeze, Squeeze),
        (6.62, Dot, Dot)],
    blinks: &[1.04, 1.76, 2.2, 6.98],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.0, -200.0, Both), (0.42, 0.0, In), (0.5, -8.0, Out), (0.58, 0.0, In)];
#[rustfmt::skip]
const TILT: &[Key] = &[(0.0, 0.3, Both), (0.42, 0.3, Both), (0.5, 0.42, Both),
    (0.86, 0.34, Both), (0.94, 0.0, Over)];
#[rustfmt::skip]
const GROOVE: &[Key] = &[(2.0, 0.0, Both), (2.7, 1.0, Both), (4.2, 1.0, Both),
    (4.45, 0.0, Both), (4.95, 0.0, Both), (5.02, 1.25, Both), (5.8, 1.25, Both),
    (5.92, 0.0, Both)];
#[rustfmt::skip]
const GRIP: &[Key] = &[(0.62, 0.0, Both), (0.7, 1.0, Both), (1.2, 1.0, Both), (1.26, 0.0, Both),
    (5.66, 0.0, Both), (5.84, 1.0, Both), (6.1, 1.0, Both), (6.12, 0.0, Both)];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    let beat = (t - DROP) / BEAT;
    let phase = beat.rem_euclid(1.0);
    let groove = sample(t, GROOVE);
    let sway = (PI * (beat - 0.1)).sin();
    let hit = if t > DROP - 0.02 && t < 5.95 {
        (-5.0 * phase).exp()
    } else {
        0.0
    };

    act.lean += 0.17 * groove * sway;
    // The rig already shifts the shoulders 9 px per unit of lean. The body
    // sways, the soles stay.
    act.shake = 5.0 * groove * sway - 9.0 * act.lean;
    act.sq += groove * (0.05 * (PI * phase).sin() - 0.13 * hit);
    if t < 2.2 {
        act.sq -= 0.05 * hit;
    }
    for (hand, swing) in act.up.iter_mut().zip([sway, -sway]) {
        *hand += 15.0 * groove * (1.35 * swing.max(0.0).powf(0.8) + 0.25);
    }

    act.hop(&[(0.43, 0.55, 4.0), (4.98, 5.4, 30.0), (6.52, 6.62, 5.0)]);
    if groove > 0.3 && act.lift < 1.0 {
        let (outer, inner) = if beat.floor() as i32 % 2 == 0 {
            (0, 1)
        } else {
            (3, 2)
        };
        let tap = 7.0 * groove * (PI * (phase * 1.25).min(1.0)).sin();
        act.feet[outer] = tap;
        act.feet[inner] = tap * 0.7;
    }
    if t > DROP - 0.16 && t < 2.3 {
        let early = (beat + 0.35).rem_euclid(1.0);
        act.feet[3] = 7.0 * (PI * (early / 0.35).min(1.0)).sin();
    }
    // Keep each palm on its own cup while straightening and tossing the set.
    let grip = sample(t, GRIP);
    if grip > 0.0 {
        let pose = act.pose();
        let body = Body::of(&pose);
        let band = band_height(t, &body);
        for (side, sign) in [-1, 1].into_iter().enumerate() {
            let center = band(sign * (body.width / 2)) + 14.0;
            let y = palm(&body, &pose, side).y.clamp(center - 7.0, center + 7.0);
            act.grip(side, y, grip);
        }
    }
    act.pose()
}

/// The band follows the head until it flies free. Both cups share its tilt.
fn band_height(t: f64, body: &Body) -> impl Fn(i32) -> f64 + '_ {
    let toss = sample(t, &[(6.02, 0.0, Both), (6.3, -230.0, In)]);
    let y = f64::from(body.top) + sample(t, FALL) + toss;
    let tilt = sample(t, TILT);
    move |dx: i32| {
        let ride = if toss > -8.0 {
            body.slope(body.center + dx)
        } else {
            0
        };
        y + f64::from(ride + px(-tilt * f64::from(dx) * 0.5))
    }
}

fn headphones(stage: &mut Stage<'_, '_>) {
    const DARK: u32 = 0x33415A;
    const BLUE: u32 = 0x54688A;
    const LIGHT: u32 = 0x8FA8CC;
    let (t, body, b) = (stage.t, stage.body, &mut *stage.brush);
    let band = band_height(t, body);
    let half = body.width / 2;
    let radius = half + 4;
    for dx in (-radius..=radius).step_by(2) {
        let u = f64::from(dx) / f64::from(radius);
        let arch = 18.0 * (1.0 - u * u).sqrt();
        let height = if dx.abs() < half { 6 } else { 10 };
        let color = if dx.abs() * 2 > radius { BLUE } else { LIGHT };
        b.bar(
            f64::from(body.center + dx),
            band(dx) + 6.0 - arch,
            2,
            height,
            color,
        );
    }

    let phase = ((t - DROP) / BEAT).rem_euclid(1.0);
    let pulse = if t > 1.29 && t < 5.95 {
        px(2.4 * (-6.0 * phase).exp())
    } else {
        0
    };
    for side in [-1, 1] {
        let x = body.center + side * (half + 1);
        let top = px(band(side * half)) + 4;
        b.rect(
            x - 5 - pulse,
            top - pulse,
            10 + 2 * pulse,
            20 + 2 * pulse,
            0xFF00_0000 | DARK,
        );
        let edge = if side < 0 { x - 5 - pulse } else { x + 1 };
        b.rect(edge, top + 2, 4 + pulse, 16, 0xFF00_0000 | BLUE);
        b.rect(x + 4 * side - 1, top + 4, 2, 6, 0xFF00_0000 | LIGHT);
    }
}

const SINGLE: [&str; 6] = ["..XX", "..XX", "..X.", "..X.", "XXX.", "XXX."];
const PAIR: [&str; 5] = ["..XXXX", "..X..X", "..X..X", "XXX.XX", "XX..XX"];
const COLORS: [u32; 4] = [0x5C9CFA, 0xE5405E, 0x3BAF93, 0xF2A93B];

fn note(b: &mut Brush<'_>, x: f64, y: f64, i: usize, size: f64) {
    let rows: &[&str] = if i.is_multiple_of(3) { &SINGLE } else { &PAIR };
    let colors = [(b'X', COLORS[i % 4])];
    b.art(x, y, &Art::new(rows, &colors).size(size, size));
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if t < 6.3 {
        headphones(stage);
    }
    let head = stage.head();
    let b = &mut *stage.brush;
    // First one cup at a time, then both. Silence during the wind-up.
    for k in [1, 2, 3, 4, 5, 8, 9] {
        let duration = if k == 8 { 1.1 } else { 0.95 };
        for j in 0..if k < 3 { 1 } else { 2 } {
            let from = DROP + BEAT * k as f64 + 0.05 * j as f64;
            if let Some(u) = life(t, from, duration) {
                let side = if (k + j) % 2 == 0 { -1.0 } else { 1.0 };
                let g = Out.at(u);
                let x = FEET_X
                    + side * (38.0 + (46.0 + 14.0 * chance(k, j)) * g)
                    + 4.0 * (9.0 * u + k as f64).sin();
                let y = 176.0 - (62.0 + 36.0 * chance(k, j + 2)) * g + 34.0 * u * u;
                note(
                    b,
                    x,
                    y,
                    k + j,
                    if u > 0.08 && u < 0.86 { 1.0 } else { 0.55 },
                );
            }
        }
    }
    if let Some(u) = life(t, 5.0, 0.8) {
        let g = Ease::Out3.at(u);
        for i in 0..9 {
            let angle = fan(i, 9);
            let x = FEET_X + (52.0 + 60.0 * g) * angle.cos();
            let y = 170.0 - (44.0 + 72.0 * g) * angle.sin() + 40.0 * u * u;
            note(b, x, y, i, if u < 0.8 { 1.0 } else { 0.55 });
        }
    }
    b.kick(FEET_X, FEET_Y, (t - 5.4) / 0.35, 40.0, 8);

    // One last note drops onto the head and spins away.
    if t > 6.12 && t < 6.86 {
        let y = sample(t, &[(6.12, -20.0, Both), (6.5, head.y - 7.0, In)]);
        let v = part(t, 6.5, 6.86);
        let size = if v < 0.85 { 1.0 } else { 0.5 };
        let colors = [(b'X', COLORS[1])];
        let art = Art::new(&SINGLE, &colors).turn(-5.0 * v).size(size, size);
        b.art(
            head.x + 4.0 + 44.0 * v,
            y - 90.0 * v * (1.0 - v) + 64.0 * v * v,
            &art,
        );
    }
}
