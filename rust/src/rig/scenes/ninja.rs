//! Scene 62, the ninja: freezes in front of a camera, vanishes, pats it from
//! behind until it gives up.
use super::cast::{Act, Mood, Tracks};
use super::paint::{grid, Art, Puff, ALARM, QUESTION};
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;

use Ease::{Both, In, Out, Over, Ring};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 62,
    pose,
    holds: |t| [false, (0.22..0.38).contains(&t)],
    behind: beam,
    mid: hood,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    // The two leaps happen inside of the smoke.
    x: &[(0.6, 0.0, Both), (0.61, -20.0, Both), (1.38, -20.0, Both), (1.55, -28.0, Both),
        (1.65, -28.0, Both), (2.0, -14.5, Out), (2.85, -14.5, Both), (3.12, -10.0, Both),
        (3.42, -4.5, Both), (4.0, -4.5, Both), (4.01, BACK, Both), (6.04, BACK, Both),
        (6.05, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.3, 1.06, Both), (0.5, 0.84, Out), (0.7, 0.9, Both),
        (1.2, 0.97, Both), (1.24, 1.03, Both), (1.4, 0.9, Both), (2.0, 0.9, Both),
        (2.06, 1.05, Out), (2.7, 1.04, Both), (2.9, 0.9, Both), (3.42, 0.9, Both),
        (3.48, 1.1, Out), (3.7, 1.08, Both), (3.8, 0.8, Out), (4.3, 0.88, Both),
        (4.6, 1.04, Over), (5.55, 1.0, Both), (5.62, 1.08, Out), (5.8, 1.0, Both),
        (5.92, 0.85, Both), (6.05, 0.85, Both), (6.4, 1.04, Both), (6.6, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.3, -0.1, Both), (0.46, 0.12, In), (0.8, 0.0, Both),
        (1.35, 0.0, Both), (1.5, 0.14, Both), (1.95, 0.16, Both), (2.05, 0.02, Out),
        (2.7, 0.0, Both), (2.95, 0.15, Both), (3.42, 0.16, Both), (3.48, -0.05, Out),
        (3.7, -0.05, Both), (3.85, 0.1, Both), (4.0, 0.0, Both), (4.55, 0.0, Both),
        (4.75, -0.08, Both), (5.3, -0.06, Both), (5.6, 0.04, Both), (5.9, 0.0, Both)],
    crouch: &[(1.3, 0.0, Both), (1.5, 4.0, Both), (1.98, 4.0, Both), (2.05, 0.0, Both),
        (2.7, 0.0, Both), (2.95, 4.0, Both), (3.42, 4.0, Both), (3.48, 0.0, Both)],
    out: [
        &[(1.3, 0.0, Both), (1.5, 3.42, Both), (3.5, 3.42, Both), (4.0, 0.0, Both)],
        &[(1.3, 0.0, Both), (1.5, 3.42, Both), (3.5, 3.42, Both), (4.0, 0.0, Both)],
    ],
    up: [
        &[(1.35, 0.0, Both), (1.5, 6.75, Both), (1.62, 2.25, Both), (1.8, 8.25, Both),
            (2.0, 14.25, Both), (2.7, 14.25, Both), (2.9, 6.75, Both), (3.2, 2.25, Both),
            (3.48, 18.75, Out), (3.72, 18.75, Both), (3.85, -2.25, In), (4.55, -0.75, Both),
            (4.76, 30.75, Over), (4.82, 35.25, Both), (4.88, 27.0, In), (4.96, 35.25, Both),
            (5.04, 27.0, In), (5.1, 27.75, Both), (5.24, 0.0, Both), (5.5, 0.0, Both), (5.64, 12.75, Out),
            (5.85, 0.0, Both)],
        &[(0.0, 0.0, Both), (0.1, -3.75, Both), (0.32, 23.25, Over), (0.38, 23.25, Both),
            (0.46, -5.25, In), (0.9, 0.0, Both), (1.35, 0.0, Both), (1.5, 2.25, Both),
            (1.62, 8.25, Both), (1.8, 2.25, Both), (2.0, 9.75, Both), (2.7, 9.75, Both),
            (2.9, 2.25, Both), (3.2, 8.25, Both), (3.48, 18.75, Out), (3.72, 24.75, Both),
            (3.82, -5.25, In), (4.0, 0.0, Both), (5.5, 0.0, Both), (5.64, 12.75, Out),
            (5.85, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.0, 1.0, Both), (0.12, 0.4, Both), (0.28, 1.0, Out)],
    ],
    look: [
        &[(1.0, 0.0, Both), (1.1, 5.0, Both), (2.0, 5.0, Both), (2.05, 1.5, Both),
            (2.35, 1.5, Both), (2.38, 4.5, Both), (2.6, 4.5, Both), (3.44, 5.0, Both),
            (4.0, 5.0, Both), (4.01, -5.0, Both), (4.62, -5.0, Both), (5.3, -5.0, Both),
            (5.85, 0.0, Both)],
        &[(0.95, 0.0, Both), (1.02, -4.0, Both), (1.18, 0.8, In), (1.4, -0.8, Both),
            (4.5, -1.2, Both), (4.75, -3.2, Both), (5.4, -3.2, Both), (5.56, 0.0, Both),
            (5.7, -4.8, Both), (5.85, 0.0, Both)],
    ],
    open: &[(1.98, 1.0, Both), (2.03, 1.3, Both), (2.65, 1.3, Both), (2.72, 1.0, Both),
        (3.46, 1.0, Both), (3.5, 1.35, Both), (3.72, 1.35, Both), (3.78, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.6, Flat, Flat), (2.01, Dot, Dot), (2.72, Flat, Flat),
        (3.47, Dot, Dot), (3.76, Squeeze, Squeeze), (4.2, Flat, Flat), (5.6, Happy, Happy),
        (5.9, Dot, Dot)],
    blinks: &[2.78, 6.25, 6.55],
    ..Tracks::REST
};
#[rustfmt::skip]
const DROP: &[Key] = &[(0.95, -230.0, Both), (1.2, 0.0, In)];
#[rustfmt::skip]
const FACE: &[Key] = &[(1.3, 1.0, Both), (1.62, 0.5, Both), (1.75, 1.0, Both),
    (1.98, 1.0, Both), (2.06, -1.0, Out), (2.75, -1.0, Both), (2.95, 1.0, Both),
    (3.42, 1.0, Both), (3.48, -1.0, Out), (4.05, -1.0, Both), (4.2, 0.8, Over),
    (4.4, 0.8, Both), (4.5, -1.0, Over), (5.02, -1.0, Both), (5.35, 1.0, Both)];
#[rustfmt::skip]
const BEND: &[Key] = &[(1.2, 0.0, Both), (1.26, 9.0, Out), (1.7, 0.0, Ring), (4.82, 0.0, Both),
    (4.88, -5.0, Out), (4.98, 0.0, Both), (5.04, -5.0, Out), (5.2, 0.0, Both),
    (5.42, 0.0, Both), (5.52, 14.0, Out), (5.58, 0.0, Both)];
#[rustfmt::skip]
const UP: &[Key] = &[(5.55, 0.0, Both), (5.85, 260.0, In)];

/// Behind the camera, unseen. Another ending may take over here.
const BEHIND: f64 = 4.3;

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
const CAMERA: f64 = 182.0;
/// Behind the camera: the hand reaches the back of its head, not its face.
const BACK: f64 = 82.0;

const NAVY: u32 = 0xFF3F_4A7C;
const NAVY_LIGHT: u32 = 0xFF5A_68A6;
const NAVY_DARK: u32 = 0xFF33_3C66;
const SASH: u32 = 0xE04B5A;
const SASH_DARK: u32 = 0xB2324A;
const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const LAMP: u32 = 0xF6C24A;

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.step = 9.0;
    act.gait = sample(
        t,
        &[
            (1.35, 0.0, Both),
            (1.45, 1.0, Both),
            (3.70, 1.0, Both),
            (3.80, 0.0, Both),
        ],
    );
    if (1.98..2.75).contains(&t) || (3.46..3.72).contains(&t) {
        // Does not breathe.
        act.breath = 0.0;
        if (2.3..2.7).contains(&t) {
            act.shake = 0.8 * (t * 60.0).sin();
        }
    }
    act.hop(&[(0.36, 0.5, 6.0), (6.3, 6.45, 5.0)]);
    act.hidden = gone(t);
    act.pose()
}

/// Inside of the smoke.
fn gone(t: f64) -> bool {
    [(0.57, 0.66), (3.92, BEHIND), (5.98, 6.12)]
        .iter()
        .any(|&(from, to)| from < t && t < to)
}

/// What the camera sees, as a dotted cone.
fn beam(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let watching = (2.0..2.9).contains(&t) || (3.44..4.1).contains(&t);
    if !watching || sample(t, FACE) > -0.6 {
        return;
    }
    let color = if t < 3.4 { LAMP } else { 0xE98A8F };
    for i in 0..84 {
        let far = f64::from(i);
        let half = ((5.0 + far * 0.62) / 2.0) as i32;
        for j in -half..=half {
            let y = 160.0 + far * 0.42 + f64::from(2 * j);
            if (i + 2 * j).rem_euclid(4) == 0 && y < FLOOR - 1.0 {
                let x = CAMERA - 26.0 - 2.0 * far;
                stage.brush.bar(x, grid(y), 2, 2, color);
            }
        }
    }
}

fn hood(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(0.6..6.05).contains(&t) || gone(t) {
        return;
    }
    let (body, b) = (stage.body, &mut *stage.brush);
    let (left, right, top) = (body.left, body.right(), body.top);
    body.band(b, left, right, top - 2, 8, NAVY);
    body.band(b, left + 4, left + 15, top - 2, 8, NAVY_LIGHT);
    body.band(b, left, right, top + 6, 3, 0xFF00_0000 | SASH);
    let chin = top + px(23.0 * body.sq);
    body.band(b, left, right, chin, body.bottom - chin, NAVY);
    body.band(b, left, right, body.bottom - 4, 4, NAVY_DARK);
    // The ends of the band trail behind the movement.
    let lag = if (3.8..4.5).contains(&t) || !(0.8..5.9).contains(&t) {
        0.0
    } else {
        ((sample(t, ACT.x) - sample(t - 0.1, ACT.x)) * 0.5).clamp(-2.0, 3.0)
    };
    for (k, color) in [SASH, SASH_DARK].into_iter().enumerate() {
        let k = k as f64;
        for j in 0..9 {
            let j = f64::from(j);
            let f = j / 9.0;
            let wave = 2.2 * (t * 7.0 - j * 0.8 + k).sin() * f;
            b.bar(
                f64::from(left) - 2.0 - 2.0 * j * (1.0 - 0.25 * k) - lag * j * 0.6,
                f64::from(top + 5 + body.tilt(left)) + (4.0 + 9.0 * k) * f + wave
                    - lag.abs() * j * 0.5,
                3,
                4,
                color,
            );
        }
    }
}

fn camera(stage: &mut Stage<'_, '_>) {
    let (t, b) = (stage.t, &mut *stage.brush);
    let foot = FLOOR + sample(t, DROP) - sample(t, UP);
    if t < 0.95 || foot < -10.0 {
        return;
    }
    let (face, bend) = (sample(t, FACE), sample(t, BEND));
    let alarmed = (3.5..4.1).contains(&t) || t > 5.42;
    let height = 66.0 - bend.abs() * 0.7;
    b.bar(CAMERA - 10.0, foot - 4.0, 20, 4, CASE_DARK);
    // A post like a spring.
    let rings = ((height - 18.0) / 2.0) as i32;
    for j in 0..rings {
        let v = f64::from(j) / f64::from(rings);
        let color = if j % 4 == 0 { CASE_DARK } else { CASE };
        let y = foot - 6.0 - f64::from(2 * j);
        b.bar(CAMERA - 2.0 + bend * v * v, y, 4, 2, color);
    }
    let x = CAMERA + f64::from(px(bend));
    let top = f64::from(px(foot - height));
    b.bar(x - 14.0, top, 28, 18, CASE);
    b.bar(x - 14.0, top, 28, 4, CASE_LIGHT);
    b.bar(x - 14.0, top + 16.0, 28, 2, CASE_DARK);
    let eye = x + f64::from(px(face * 9.0));
    b.disc(eye, top + 10.0, 7.0, 0x2C3A52);
    let lamp = if alarmed { SASH } else { LAMP };
    b.disc(eye + f64::from(px(face)), top + 10.0, 4.0, lamp);
    let blink = alarmed && (t * 12.0) as i32 % 2 == 1;
    b.bar(
        x - 2.0,
        top - 4.0,
        4,
        4,
        if blink { SASH } else { CASE_DARK },
    );
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    camera(stage);
    if (4.6..5.6).contains(&t) {
        stage.arm(0);
    }
    if (0.2..0.5).contains(&t) {
        // A smoke ball, thrown at its own feet.
        let hand = stage.palm(1);
        let u = part(t, 0.4, 0.5);
        let x = hand.x + 6.0 + (150.0 - hand.x) * u;
        let y = hand.y - 5.0 + (FLOOR - 4.0 - hand.y) * u * u;
        stage.brush.disc(x, y, 5.0, NAVY);
        stage.brush.bar(x - 2.0, y - 3.0, 2, 2, NAVY_LIGHT);
    }
    let b = &mut *stage.brush;
    for (from, x, length) in [
        (0.5, CENTER, 0.75),
        (0.54, CENTER - 20.0, 0.75),
        (3.82, CENTER - 4.0, 0.8),
        (4.2, CENTER + BACK, 0.6),
        (5.9, CENTER + BACK, 0.6),
        (5.96, CENTER, 0.8),
    ] {
        let u = (t - from) / length;
        let cloud = Puff {
            r: 27.0,
            n: 10,
            rise: 20.0,
            seed: x as usize,
            ..Puff::SMOKE
        };
        b.puff(x, 186.0, u, &cloud);
        let low = Puff {
            r: 20.0,
            n: 6,
            rise: 8.0,
            seed: x as usize + 3,
            ..Puff::SMOKE
        };
        b.puff(x, 200.0, u, &low);
    }
    if (4.24..4.8).contains(&t) {
        let y = 132.0 - 4.0 * Ease::Over.at(part(t, 4.24, 4.4));
        let art = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]);
        b.art(CAMERA - 4.0, y, &art.sign());
    }
    let caught = sample(
        t,
        &[
            (3.50, 0.0, Both),
            (3.58, 1.2, Out),
            (3.66, 1.0, Both),
            (4.00, 1.0, Both),
            (4.05, 0.0, Both),
        ],
    );
    b.bang(CAMERA, 142.0, caught, ALARM);
    if t < 5.8 {
        let scared = sample(t, &[(5.40, 0.0, Both), (5.46, 1.3, Out)]);
        b.bang(CAMERA + 6.0, 138.0 - sample(t, UP), scared, ALARM);
    }
}
