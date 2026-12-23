//! Scene 44, the barbell: does not move at all, and then it does.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Out, Over};
use Mood::{Angry, Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 44,
    pose,
    holds: |t| [(1.42..2.28).contains(&t) || (3.9..5.86).contains(&t); 2],
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.6,
    sq: &[(0.42, 1.0, Both), (0.48, 1.08, Both), (0.64, 0.84, Both), (0.8, 1.03, Both),
        (0.95, 1.0, Both), (1.2, 1.0, Both), (1.42, 0.8, Both), (1.5, 0.78, Both),
        (1.75, 1.0, Both), (2.3, 1.04, Both), (2.4, 0.7, Out), (2.6, 0.9, Both),
        (2.7, 1.0, Both), (2.8, 0.88, Both), (2.97, 0.99, Both), (3.1, 0.89, Both),
        (3.3, 0.98, Both), (3.55, 1.16, Both), (3.7, 1.12, Both), (3.88, 0.72, Both),
        (3.96, 0.7, Both), (4.14, 1.08, Out), (4.35, 0.92, Over), (4.5, 0.94, Both),
        (4.7, 0.74, Both), (4.86, 1.14, Out), (5.05, 1.0, Over), (5.86, 0.93, Both),
        (6.02, 1.08, Both), (6.3, 1.05, Both), (6.36, 0.82, Out), (6.42, 0.86, Both),
        (6.5, 0.7, Both), (6.56, 0.7, Both), (6.68, 1.0, Both), (THROW, 1.1, Out), (6.95, 1.0, Both)],
    lean: &[(0.9, 0.0, Both), (1.0, -0.06, Both), (1.15, 0.06, Both), (1.3, 0.0, Both),
        (1.55, 0.0, Both), (1.75, 0.05, Both), (2.0, -0.06, Both), (2.3, 0.06, Both),
        (2.4, 0.0, Both), (4.9, 0.0, Both), (5.15, 0.05, Both), (5.4, -0.06, Both),
        (5.65, 0.07, Both), (5.86, -0.04, Both), (6.0, 0.0, Both), (6.4, 0.0, Both),
        (6.6, 0.1, Both), (6.8, -0.1, Over), (7.05, 0.0, Both)],
    spread: &[(1.2, 0.0, Both), (1.4, 5.0, Both), (2.3, 6.0, Both), (2.6, 3.0, Both),
        (3.4, 3.0, Both), (3.88, 6.0, Both), (4.6, 5.0, Both), (4.86, 9.0, Both),
        (6.0, 9.0, Both), (6.3, 4.0, Both), (6.9, 0.0, Both)],
    feet: [
        &[(3.3, 0.0, Both), (3.4, 8.0, Both), (3.46, 0.0, In)],
        &[(3.3, 0.0, Both), (3.4, 8.0, Both), (3.46, 0.0, In)],
        &[(3.5, 0.0, Both), (3.6, 8.0, Both), (3.66, 0.0, In)],
        &[(3.5, 0.0, Both), (3.6, 8.0, Both), (3.66, 0.0, In)],
    ],
    up: [
        &[(0.42, 0.0, Both), (0.5, 15.75, Out), (0.7, 0.0, Both), (3.35, 0.0, Both),
            (3.55, 5.25, Both), (3.72, -2.25, Both), (5.9, 26.25, Both), (6.1, 17.25, Both),
            (6.35, -3.75, Both), (6.6, 0.0, Both)],
        &[(0.42, 0.0, Both), (0.5, 15.75, Out), (0.7, 0.0, Both), (3.35, 0.0, Both),
            (3.55, 5.25, Both), (3.72, -2.25, Both), (5.9, 26.25, Both), (6.1, 17.25, Both),
            (6.35, -3.75, Both), (6.5, -17.25, Both), (6.56, -17.25, Both), (6.66, 21.0, Both),
            (6.72, 21.0, Both), (THROW, 26.0, Out),
            (6.95, 15.75, Both), (7.15, 0.0, Over)],
    ],
    look: [
        &[(0.85, 0.0, Both), (0.92, -5.0, Both), (1.05, -5.0, Both), (1.13, 5.0, Both),
            (1.27, 5.0, Both), (1.35, 0.0, Both), (6.35, 0.0, Both), (6.4, -5.0, Both),
            (6.5, -5.0, Both), (6.56, 5.0, Both), (7.0, 5.0, Both), (7.15, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.0, Both), (0.3, -4.0, Both), (0.44, 2.0, In),
            (1.2, 2.0, Both), (1.4, 4.0, Both), (2.35, 2.4, Both), (2.65, 0.0, Both),
            (3.3, 0.0, Both), (3.88, 2.4, Both), (4.14, 0.0, Both), (4.7, 0.0, Both),
            (4.9, -3.6, Both), (5.3, -1.2, Both), (5.9, -1.2, Both), (6.05, 3.2, Both),
            (6.5, 3.2, Both), (6.7, -4.0, Both), (7.0, -4.0, Both), (7.15, 0.0, Both)],
    ],
    open: &[(0.1, 1.0, Both), (0.2, 1.3, Both), (0.4, 1.3, Both), (0.5, 1.0, Both),
        (2.45, 0.5, Both), (3.1, 0.55, Both), (3.3, 1.0, Both), (6.05, 1.3, Both),
        (6.4, 1.3, Both), (6.5, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.42, Squeeze, Squeeze), (0.6, Dot, Dot),
        (1.72, Squeeze, Squeeze), (2.42, Dot, Dot), (3.4, Angry, Angry),
        (4.0, Squeeze, Squeeze), (4.2, Angry, Angry), (4.74, Squeeze, Squeeze),
        (4.95, Angry, Angry), (5.3, Squeeze, Angry), (5.55, Squeeze, Squeeze), (6.05, Dot, Dot),
        (6.98, Happy, Happy), (7.28, Dot, Dot)],
    blinks: &[0.8, 2.75, 3.05],
    breath: &[(1.3, 1.0, Both), (1.5, 0.0, Both), (2.3, 0.0, Both), (2.6, 1.0, Both),
        (3.7, 0.0, Both), (6.4, 0.0, Both), (7.0, 1.0, Both)],
    ..Tracks::REST
};
/// Height of the bar on the canvas.
#[rustfmt::skip]
const BAR: &[Key] = &[(0.12, -40.0, Both), (0.42, 198.0, In), (0.5, 190.0, Out), (0.58, 198.0, In),
    (3.94, 198.0, Both), (4.14, 189.0, Out), (4.5, 190.0, Both), (4.68, 194.0, Both),
    (4.86, 141.0, Over), (5.0, 144.0, Both), (5.86, 147.0, Both), (6.02, 198.0, In)];
/// How much of the grip follows the bar.
#[rustfmt::skip]
const GRIP: &[Key] = &[(1.2, 0.0, Both), (1.4, 1.0, Both), (2.3, 1.0, Both), (2.36, 0.0, Both),
    (3.72, 0.0, Both), (3.88, 1.0, Both), (5.88, 1.0, Both), (5.92, 0.0, Both)];
#[rustfmt::skip]
const STRAIN: &[Key] = &[(1.5, 0.0, Both), (1.75, 1.0, Both), (2.3, 1.0, Both), (2.36, 0.0, Both),
    (4.9, 0.0, Both), (5.1, 0.6, Both), (5.8, 1.0, Both), (5.88, 0.0, Both)];
/// The bar gives way: ends down, or ends left behind.
#[rustfmt::skip]
const SAG: &[Key] = &[(3.94, -4.0, Both), (4.14, 7.0, Out), (4.3, 0.0, Over), (4.7, -3.0, Both),
    (4.88, 9.0, Out), (5.1, 3.0, Over), (5.86, 4.0, Both)];
/// The bar is up. Another ending may take over here.
const UP: f64 = 4.86;
/// Everything comes down at once here.
const CRASH: f64 = 6.02;
/// The hand has the bare bar, and throws it away.
const TAKEN: f64 = 6.53;
const THROW: f64 = 6.78;

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
const IRON: u32 = 0x4E5B70;
const IRON_LIGHT: u32 = 0x74849C;
const IRON_DARK: u32 = 0x364152;
const STEEL: u32 = 0xA9B4C4;
const STEEL_DARK: u32 = 0x7C889B;

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    let strain = sample(t, STRAIN);
    act.shake = strain * 1.2 * (t * 70.0).sin();
    act.hop(&[(0.43, 0.62, 9.0), (6.03, 6.3, 12.0)]);
    act.tuck = 0.5;
    let grip = sample(t, GRIP);
    if grip > 0.0 {
        let pull = if t < 3.0 { 2.0 * strain } else { 0.0 };
        for side in [0, 1] {
            act.grip(side, sample(t, BAR) - pull, grip);
        }
    }
    act.pose()
}

/// A plate from its edge.
fn plate(b: &mut Brush<'_>, x: f64, y: f64, h: i32) {
    let top = (y - f64::from(h) / 2.0).min(FLOOR - f64::from(h));
    b.bar(x - 4.0, top, 8, h, IRON);
    b.bar(x - 4.0, top, 8, 4, IRON_LIGHT);
    b.bar(x + 2.0, top + 4.0, 2, h - 4, IRON_DARK);
}

/// The same plate rolling on the floor.
fn wheel(b: &mut Brush<'_>, x: f64, y: f64, r: f64, angle: f64) {
    b.disc(x, y, r, IRON);
    b.disc(x, y, r - 4.0, IRON_LIGHT);
    b.disc(x, y, r - 6.0, IRON);
    b.disc(x, y, 3.0, STEEL);
    for k in 0..3 {
        let a = angle + f64::from(k) * TAU / 3.0;
        let far = r - 7.0;
        b.bar(
            x + far * a.cos() - 2.0,
            y + far * a.sin() - 2.0,
            4,
            4,
            IRON_LIGHT,
        );
    }
}

/// `tilt`: the front end goes up. `sag`: how much the ends hang.
struct Bar {
    half: i32,
    tilt: f64,
    sag: f64,
    plates: bool,
}

impl Bar {
    const BARE: Self = Self {
        half: 42,
        tilt: 0.0,
        sag: 0.0,
        plates: false,
    };

    fn draw(&self, b: &mut Brush<'_>, x: f64, y: f64) {
        let drop = |i: i32| {
            let u = f64::from(i) / f64::from(self.half);
            f64::from(px(self.sag * u * u - self.tilt * u))
        };
        for i in (-self.half..self.half).step_by(2) {
            let color = if i.abs() < 40 { STEEL } else { STEEL_DARK };
            let (x, y) = (x + f64::from(i), y + drop(i));
            b.bar(x, y - 2.0, 2, 4, color);
            b.bar(x, y + 1.0, 2, 1, STEEL_DARK);
        }
        if self.plates {
            for (at, h) in [(46, 36), (55, 28), (-46, 36), (-55, 28)] {
                plate(b, x + f64::from(at), y + drop(at), h);
            }
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.12..CRASH).contains(&t) {
        carried(stage);
    } else if t >= CRASH {
        scattered(stage);
    }
    let (head, b) = (stage.head(), &mut *stage.brush);
    for (from, width) in [(0.42, 40.0), (0.58, 24.0), (CRASH, 56.0), (6.3, 30.0)] {
        b.kick(CENTER, FLOOR, (t - from) / 0.4, width, 8);
    }
    for (from, side) in [
        (1.85, 1.0),
        (2.1, -1.0),
        (2.55, 1.0),
        (5.2, -1.0),
        (5.45, 1.0),
        (5.65, -1.0),
    ] {
        if let Some(u) = life(t, from, 0.4) {
            let x = head.x + side * (32.0 + 16.0 * u) - 2.0;
            b.drop(x, head.y + 6.0 - 44.0 * u * (1.0 - u) + 26.0 * u * u);
        }
    }
    if (2.6..3.3).contains(&t) {
        // Out of breath.
        let u = ((t - 2.6) / 0.35).fract();
        let breath = Puff {
            r: 6.0,
            n: 3,
            rise: 3.0,
            ..Puff::SMOKE
        };
        for side in [-1.0, 1.0] {
            b.puff(head.x + side * (6.0 + 14.0 * u), head.y + 31.0, u, &breath);
        }
    }
}

fn carried(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let up = part(t, UP - 0.26, UP);
    let wobble = sample(t, &[(4.9, 0.0, Both), (5.2, 1.5, Both), (5.8, 4.0, Both)]);
    let bar = Bar {
        half: 68,
        tilt: up * wobble * (t * 17.0).sin() + 5.0 * bump(t, 0.43, 0.58),
        sag: if t < 3.0 {
            -3.0 * sample(t, STRAIN)
        } else {
            sample(t, SAG) * part(t, 3.9, 3.94)
        },
        plates: true,
    };
    bar.draw(stage.brush, CENTER, sample(t, BAR));
    if t > 1.3 && !(2.36..3.8).contains(&t) {
        stage.arm(0);
        stage.arm(1);
    }
}

/// The plates come off and roll away, the bar goes over the shoulder.
fn scattered(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let u = t - CRASH;
    for side in [-1.0, 1.0] {
        for (r, from, speed, wait) in [(18.0, 46.0, 150.0, 0.16), (14.0, 57.0, 215.0, 0.06)] {
            let q = (u - wait).max(0.0);
            let x = CENTER + side * (from + 6.0 * u + speed * q * (0.5 + q).min(1.0));
            if u < wait + 0.04 {
                let hop = 10.0 * bump(t, CRASH, CRASH + wait + 0.1);
                plate(stage.brush, x, FLOOR - r - hop, 2 * r as i32);
            } else if u < wait + 0.1 {
                // It turns its face to us.
                let wide = 0.45 + 0.4 * part(u, wait + 0.04, wait + 0.1);
                stage.brush.shape(x, FLOOR - r, r, 0.0, |x, up| {
                    let far = (x / wide).hypot(up);
                    let rim = (r - 6.0..r - 3.0).contains(&far);
                    (far < r).then_some(if rim { IRON_LIGHT } else { IRON })
                });
            } else {
                wheel(stage.brush, x, FLOOR - r, r, side * (x - CENTER) / r);
            }
        }
    }
    let palm = stage.palm(1);
    if u < 0.42 {
        let y = 198.0 + 14.0 * part(t, 6.1, 6.3)
            - 26.0 * bump(t, CRASH, 6.3)
            - 7.0 * bump(t, 6.3, 6.44);
        let tilt = 6.0 * (u * 16.0).sin() * (1.0 - u / 0.42);
        Bar { tilt, ..Bar::BARE }.draw(stage.brush, CENTER, y);
    } else if t < THROW {
        // One hand is enough for the bare bar.
        let x = CENTER + 8.0 * sample(t, &[(6.44, 0.0, Both), (TAKEN, 1.0, Both)]);
        let up = part(t, TAKEN - 0.05, TAKEN);
        Bar::BARE.draw(stage.brush, x, 212.0 + (palm.y - 212.0) * up);
    } else if let Some(v) = life(t, THROW - 1e-9, 0.33) {
        let angle = -3.2 * v;
        let at = Vec2::new(CENTER + 8.0 - 40.0 * v, palm.y - 200.0 * v);
        let end = Vec2::new(42.0 * angle.cos(), 42.0 * angle.sin());
        stage.brush.line(
            Vec2::new(at.x - end.x, at.y - end.y),
            Vec2::new(at.x + end.x, at.y + end.y),
            4,
            STEEL,
        );
    }
    if t < THROW {
        stage.arm(1);
    }
}
