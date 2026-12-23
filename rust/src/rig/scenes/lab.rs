//! Scene 43, laboratory: a drop from the flask comes alive and copies every
//! gesture.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 43,
    pose,
    holds: |t| [false, (0.95..1.86).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.66, 0.0, Both), (1.0, -10.0, Both), (1.78, -10.0, Both), (2.1, -24.0, Both),
        (4.9, -24.0, Both), (5.5, -6.0, Both), (6.0, -6.0, Both), (6.6, 0.0, Both)],
    sq: &[(0.05, 1.0, Both), (0.22, 0.92, Both), (0.45, 1.04, Both), (0.66, 0.9, Both),
        (0.85, 1.0, Both), (1.7, 1.0, Both), (2.1, 0.84, Both), (2.18, 1.1, Out),
        (2.5, 1.05, Both), (2.56, 0.95, Both), (2.64, 1.12, Out), (2.95, 1.03, Both),
        (3.65, 1.0, Both), (4.06, 0.82, Both), (4.16, 1.1, Out), (4.4, 1.02, Both),
        (4.46, 0.84, Out), (4.62, 1.0, Both), (5.62, 1.02, Both), (5.76, 0.9, In),
        (5.95, 1.0, Both), (6.3, 0.96, Both), (6.6, 1.0, Both)],
    lean: &[(0.05, 0.0, Both), (0.22, -0.07, Both), (0.5, 0.08, Both), (0.66, 0.12, Both),
        (0.85, 0.0, Both), (1.2, 0.07, Both), (1.7, 0.07, Both), (1.95, -0.1, Both),
        (2.14, -0.14, Both), (2.5, -0.04, Both), (2.95, 0.0, Both), (3.04, 0.0, Both),
        (3.18, -0.2, Over), (3.32, -0.2, Both), (3.46, 0.2, Over), (3.6, 0.2, Both),
        (3.72, 0.0, Both), (4.9, 0.0, Both), (5.1, 0.08, Both), (5.45, 0.02, Both),
        (5.7, 0.08, Both), (5.95, 0.0, Both)],
    up: [
        &[(1.8, 0.0, Both), (2.1, 5.25, Both), (2.18, 15.75, Out), (2.5, 3.75, Both),
            (2.62, 12.75, Out), (3.0, 0.0, Both), (4.1, -2.25, Both), (4.2, 21.75, Out),
            (4.5, 12.75, Both), (4.85, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.24, -5.25, Both), (0.5, -2.25, Both), (0.66, -12.75, Both),
            (0.8, -2.25, Both), (1.0, 5.25, Both), (1.9, 3.75, Both), (2.02, -3.75, Both),
            (2.18, 15.75, Out), (2.5, 3.75, Both), (2.62, 12.75, Out), (3.0, 0.0, Both),
            (3.64, 0.0, Both), (3.78, 27.75, Over), (4.0, 26.25, Both), (4.1, 14.25, Both),
            (4.2, 21.75, Out), (4.5, 12.75, Both), (4.8, 0.0, Both), (6.0, -2.25, Both),
            (6.4, -3.75, Both), (6.6, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.05, 1.0, Both), (0.2, 0.3, Both), (0.28, 0.3, Both), (0.5, 1.0, Both),
            (0.7, 1.0, Both), (0.82, 0.3, Both), (0.88, 0.3, Both), (1.0, 1.0, Both),
            (1.88, 1.0, Both), (2.0, 0.3, Both), (2.06, 0.3, Both), (2.18, 1.0, Both),
            (6.14, 1.0, Both), (6.38, 0.3, Both), (6.44, 0.3, Both), (6.6, 1.0, Both)],
    ],
    look: [
        &[(0.08, 0.0, Both), (0.18, 4.0, Both), (2.16, 4.5, Both), (2.5, 5.5, Both),
            (4.6, 5.0, Both), (4.96, 5.0, Both), (5.08, 3.0, Both), (6.0, 3.5, Both),
            (6.4, 3.5, Both), (6.6, 0.0, Both)],
        &[(0.5, 0.0, Both), (0.7, 2.0, Both), (1.1, -1.6, Both), (1.8, 0.0, Both),
            (2.16, 0.0, Both), (2.36, -4.8, Out), (2.56, 1.6, In), (3.1, 2.4, Both),
            (4.3, 2.0, Both), (4.48, -2.4, Both), (4.7, 2.0, Both), (5.02, 2.4, Both),
            (5.2, -3.2, Both), (5.42, 0.0, Both), (6.3, 1.2, Both), (6.5, 0.0, Both)],
    ],
    open: &[(2.12, 1.0, Both), (2.2, 1.3, Out), (2.95, 1.35, Both), (3.05, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.2, Flat, Flat), (1.62, Dot, Dot), (4.14, Happy, Happy),
        (4.9, Dot, Dot), (5.84, Happy, Happy), (6.2, Dot, Dot)],
    blinks: &[0.95, 1.94, 3.0, 6.72],
    ..Tracks::REST
};
#[rustfmt::skip]
const TIP: &[Key] = &[(1.04, 0.0, Both), (1.28, -1.95, Both), (1.7, -2.0, Both),
    (1.88, 0.0, Both)];
#[rustfmt::skip]
const LEVEL: &[Key] = &[(1.3, 14.0, Both), (1.72, 18.0, Both), (2.12, 24.0, Both),
    (2.18, 6.0, Out), (5.4, 6.0, Both), (5.48, 24.0, Out), (5.7, 20.0, Over)];
#[rustfmt::skip]
const HEIGHT: &[Key] = &[(2.56, 8.0, Both), (2.66, 30.0, Out), (2.86, 22.0, Over),
    (4.12, 22.0, Both), (4.24, 13.0, Both), (4.32, 32.0, Out), (4.62, 24.0, Both),
    (4.66, 14.0, Out), (4.8, 24.0, Over), (4.92, 24.0, Both), (5.02, 14.0, Both)];
/// The drop jumps out, lands, and jumps back in.
const OUT: f64 = 2.16;
const LANDS: f64 = 2.56;
const LEAVES: f64 = 5.02;
const BACK: f64 = 5.42;

/// The flask goes up into the hand.
const TAKEN: &[Key] = &[(5.98, 0.0, Both), (6.14, 1.0, Both)];

const FLOOR: f64 = 216.0;
const FLASK: f64 = 190.0;
const DROP: f64 = 240.0;
const INK: u32 = 0x1B1B1B;
const GLASS: u32 = 0xDCE8F0;
const RIM: u32 = 0x8CA3BF;
const PINK: u32 = 0xEE6C9A;
const SLIME: [u32; 3] = [0x6CC24A, 0xB4EC8C, 0x47902F];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(4.1, 4.42, 12.0), (2.6, 2.74, 5.0)]);
    act.steps(&[(0.64, 1.02), (1.78, 2.12), (4.9, 5.5), (6.0, 6.6)]);
    if (1.8..OUT).contains(&t) {
        act.shake = 0.8 * (t * 80.0).sin();
    }
    let pour = sample(
        t,
        &[
            (1.0, 0.0, Both),
            (1.2, 1.0, Both),
            (1.74, 1.0, Both),
            (1.86, 0.0, Both),
        ],
    );
    act.touch(1, Vec2::new(170.0, 154.0), pour);
    let cork = sample(
        t,
        &[
            (5.5, 0.0, Both),
            (5.62, 1.0, Both),
            (6.12, 1.0, Both),
            (6.2, 0.0, Both),
        ],
    );
    // From the cork down to the neck, and up with the flask.
    let y = 166.0 + 12.0 * part(t, 5.8, 5.94) - 14.0 * sample(t, TAKEN);
    act.touch(1, Vec2::new(FLASK - 9.0, y), cork);
    act.pose()
}

/// A conical flask at one moment; `cell` says what is where.
struct Flask {
    level: f64,
    liquid: [u32; 2],
    bubbles: usize,
    /// Height of the cork over its place.
    cork: Option<f64>,
    /// Somebody lives in it: open eyes, or shut.
    eyes: Option<bool>,
    t: f64,
}

impl Flask {
    /// Half the width at a height over the bottom.
    fn half(up: f64) -> f64 {
        if up > 30.0 {
            6.0
        } else {
            6.0 + f64::from(px((30.0 - up) * 0.25)) * 2.0
        }
    }

    /// The color `x` px off the middle, `up` px over the bottom.
    fn cell(&self, x: f64, up: f64) -> Option<u32> {
        let within = |v: f64, from: f64, long: f64| v >= from && v < from + long;
        if let Some(open) = self.eyes {
            let long = if open { 8.0 } else { 2.0 };
            let low = if open { 12.0 } else { 14.0 };
            if within(up, low, long) && (within(x, -10.0, 4.0) || within(x, 2.0, 4.0)) {
                return Some(INK);
            }
        }
        if let Some(over) = self.cork {
            let top = 48.0 + 6.0 * over;
            if within(up, top - 8.0, 8.0) && x.abs() < 6.0 {
                return Some(if up >= top - 2.0 { 0xD9A873 } else { 0xB98552 });
            }
        }
        for k in 0..self.bubbles {
            let u = (self.t * 1.6 + k as f64 * 0.37).fract();
            let (bx, by) = (
                grid(20.0 * chance(k, 0) - 10.0),
                grid(u * (self.level - 6.0)),
            );
            if within(x, bx, 4.0) && within(up, by, 4.0) {
                return Some(self.liquid[1]);
            }
        }
        if within(x, -10.0, 2.0) && within(up, 12.0, 10.0) {
            return Some(0xFFFFFF);
        }
        if within(up, 44.0, 4.0) {
            return (x.abs() < 9.0).then_some(RIM);
        }
        if up < 0.0 {
            return None;
        }
        let row = (up / 2.0).floor() * 2.0;
        let half = Self::half(row);
        if x.abs() >= half || up >= 46.0 {
            None
        } else if row < 2.0 || x.abs() >= half - 2.0 {
            Some(RIM)
        } else if row >= self.level {
            Some(GLASS)
        } else {
            Some(self.liquid[usize::from(row >= self.level - 2.0)])
        }
    }

    /// Standing on (x, y), tipped by `turn`, hidden to the left of `from`.
    fn draw(&self, b: &mut Brush<'_>, x: f64, y: f64, turn: f64, from: f64) {
        // Tipped, it stands on the lower edge of its foot.
        let raise = 2.0 * (11.0 * turn.sin().abs()).ceil();
        let (x, y) = (f64::from(px(x)), f64::from(px(y)) - raise);
        let (cos, sin) = (turn.cos(), turn.sin());
        // Tipped a little its outline needs finer steps.
        let size = if turn == 0.0 { 2 } else { 1 };
        let half = f64::from(size) / 2.0;
        for j in -8 / size..64 / size {
            for i in -32 / size..32 / size {
                let (u, v) = (f64::from(size * i) + half, f64::from(size * j) + half);
                if x + u < from {
                    continue;
                }
                if let Some(rgb) = self.cell(u * cos + v * sin, v * cos - u * sin) {
                    b.bar(x + u - half, y - v - half, size, size, rgb);
                }
            }
        }
    }
}

/// The flask on its way from or to the back.
fn out_of_sight(t: f64) -> bool {
    (0.24..0.54).contains(&t) || (6.12..6.4).contains(&t)
}

fn flask(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    let (x, y) = if t < 3.0 {
        let out = sample(t, &[(0.24, 0.0, Both), (0.5, 1.0, Out)]);
        let down = sample(t, &[(0.5, 0.0, Both), (0.66, 1.0, In)]);
        let x = 146.0 + (hand.x + 14.0 - 146.0) * out;
        // Low enough that the neck does not look over the head.
        let y = 213.0;
        (x + (FLASK - x) * down, y + (FLOOR - y) * down)
    } else {
        // Up into the hand and away behind the back.
        let up = sample(t, TAKEN);
        let away = sample(t, &[(6.14, 0.0, Both), (6.4, 1.0, In)]);
        let x = FLASK + (hand.x + 12.0 - FLASK) * up - 46.0 * away;
        (x, FLOOR - 14.0 * up * (1.0 - away))
    };
    let wild = sample(t, &[(1.75, 0.0, Both), (2.1, 1.0, Both), (2.18, 0.0, Both)]);
    let home = t > BACK;
    let liquid = match t {
        _ if t < 1.42 => [0x4E9BD8, 0xA9D8F0],
        _ if t < 1.6 => [0x4FB5A0, 0xA8E6D2],
        _ => [SLIME[0], SLIME[1]],
    };
    let bubbles = match t {
        _ if t < 1.5 || home => 0,
        _ if t < 2.18 => 5,
        _ => 1,
    };
    let flask = Flask {
        level: sample(t, LEVEL),
        liquid,
        bubbles,
        cork: (t > 5.62).then(|| sample(t, &[(5.66, 1.4, Both), (5.74, 0.0, In)])),
        eyes: home.then(|| !(5.92..6.0).contains(&t)),
        t,
    };
    let turn = 0.16 * bump(t, BACK, 5.6) + 0.09 * wild * (t * 40.0).sin();
    let x = x + 2.4 * wild * (t * 85.0).sin();
    // It comes out from behind the side of the body, not over the head.
    let from = if out_of_sight(t) {
        f64::from(stage.body.right() - 4)
    } else {
        0.0
    };
    flask.draw(stage.brush, x, y - 5.0 * bump(t, 5.44, 5.6), turn, from);
}

/// How the drop looks: size, bend, a raised arm, eyes.
#[derive(Clone, Copy)]
struct Blob {
    h: f64,
    w: f64,
    lean: f64,
    arm: f64,
    look: f64,
    open: f64,
    happy: bool,
}

fn blob(b: &mut Brush<'_>, x: f64, y: f64, blob: &Blob) {
    let (h, w) = (blob.h * 1.25, blob.w * 1.2);
    let n = (h / 2.0) as i32;
    for j in 0..n {
        let v = f64::from(j) / f64::from(n);
        let round = (1.0 - ((v - 0.35) / 0.65).max(0.0).powi(2)).max(0.0).sqrt();
        let half = grid(w * round).max(2.0);
        let x = grid(x + blob.lean * v * 22.0);
        let y = y - f64::from(2 * j + 2);
        b.bar(
            x - half,
            y,
            2 * half as i32,
            2,
            SLIME[if j < 2 { 2 } else { 0 }],
        );
        if j == n - 3 {
            b.bar(x - half + 4.0, y, 6, 2, SLIME[1]);
        }
    }
    if blob.arm > 0.0 {
        let (x, y) = (x + blob.lean * 8.0 - w, y - h * 0.5 - 10.0 * blob.arm);
        b.bar(x - 6.0, y, 8, px(6.0 + 6.0 * blob.arm), SLIME[0]);
        b.bar(x - 8.0, y - 4.0, 8, 8, SLIME[0]);
    }
    let y = y - h * 0.62;
    for side in [-1.0, 1.0] {
        let x = f64::from(px(x + blob.lean * 14.0 + 6.0 * side + blob.look * 3.0));
        if blob.happy {
            for (dx, dy) in [(-3.0, 2.0), (-1.0, 0.0), (1.0, 2.0)] {
                b.bar(x + dx, y + dy, 2, 2, INK);
            }
        } else {
            let tall = px(8.0 * blob.open).max(2);
            b.bar(x - 2.0, y + 4.0 - f64::from(tall) / 2.0, 4, tall, INK);
        }
    }
}

fn drop(b: &mut Brush<'_>, t: f64) {
    if !(OUT..BACK).contains(&t) {
        return;
    }
    let mut look = Blob {
        h: sample(t, HEIGHT),
        w: 0.0,
        lean: 0.0,
        arm: 0.0,
        look: 0.0,
        open: 1.0,
        happy: false,
    };
    if t < LANDS {
        let u = part(t, OUT, LANDS);
        look.h = 20.0 - 4.0 * (PI * u).sin();
        look.w = 9.0;
        look.open = 0.0;
        let y = 172.0 + (FLOOR - 172.0) * u - 150.0 * u * (1.0 - u);
        return blob(b, FLASK + (DROP - FLASK) * u, y, &look);
    }
    if t > LEAVES {
        let u = part(t, LEAVES, BACK);
        look.h = 24.0 - 6.0 * u;
        look.w = 12.0 - 6.0 * u;
        look.happy = true;
        let y = FLOOR - 40.0 * u - 170.0 * u * (1.0 - u);
        return blob(b, DROP + (FLASK - DROP) * u, y, &look);
    }
    look.w = 14.0 * (22.0 / look.h).sqrt();
    // It leans the way the pet did a moment ago.
    let seen = t - 0.17;
    if (3.0..3.75).contains(&seen) {
        look.lean = 2.6 * sample(seen, ACT.lean);
    }
    look.arm = sample(
        t,
        &[
            (3.82, 0.0, Both),
            (3.95, 1.0, Over),
            (4.12, 1.0, Both),
            (4.2, 0.0, Both),
        ],
    );
    look.look = if t > 2.78 { -1.0 } else { 0.0 };
    look.open = match t {
        _ if t < 2.72 || (2.98..3.04).contains(&t) => 0.0,
        _ if t < 3.0 => 1.25,
        _ => 1.0,
    };
    look.happy = (4.3..4.9).contains(&t);
    blob(b, DROP, FLOOR - 46.0 * bump(t, 4.28, 4.64), &look);
}

fn tube(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let (hand, turn) = (stage.palm(1), sample(t, TIP));
    let left = sample(t, &[(1.26, 14.0, Both), (1.7, 3.0, Both)]);
    let (sin, cos) = (-turn.sin(), turn.cos());
    // Out from behind the back and into it again, a little lower.
    let back = [
        (0.74, 1.0, Both),
        (0.92, 0.0, Both),
        (1.94, 0.0, Both),
        (2.08, 1.0, Both),
    ];
    let back = sample(t, &back);
    let (x, y) = (
        hand.x + 3.0 - 9.0 * sin - 24.0 * back,
        hand.y + 9.0 * cos + 11.0 * back,
    );
    let on = |r: f64| Vec2::new(x + r * sin, y - r * cos);
    let b = &mut *stage.brush;
    b.line(on(0.0), on(28.0), 10, 0x7F96B4);
    b.line(on(1.0), on(28.0), 6, GLASS);
    // The liquid runs to the lower end.
    if turn > -1.0 {
        b.line(on(1.0), on(1.0 + left), 6, PINK);
    } else {
        b.line(on(28.0 - left), on(28.0), 6, PINK);
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if out_of_sight(t) {
        flask(stage);
    }
    if (0.74..0.92).contains(&t) || (1.94..2.08).contains(&t) {
        tube(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !out_of_sight(t) && (0.54..6.12).contains(&t) {
        flask(stage);
    }
    if (0.92..1.94).contains(&t) {
        tube(stage);
        stage.arm(1);
    }
    if (5.52..6.0).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    drop(b, t);
    for from in [1.3, 1.44, 1.58] {
        if let Some(u) = life(t, from, 0.14) {
            b.bar(FLASK - 2.0, 158.0 + 16.0 * u * u, 4, 4, PINK);
        }
    }
    for i in 0..13 {
        // A splash on the way out and another one on the way in.
        let (from, far, high, angle) = if i < 7 {
            (OUT + 0.01 * i as f64, 40.0, 46.0, 0.5 + 0.36 * i as f64)
        } else {
            (BACK, 26.0, 34.0, 0.5 + 0.43 * (i - 7) as f64)
        };
        if let Some(u) = life(t, from, if i < 7 { 0.4 } else { 0.32 }) {
            let x = FLASK + far * u * angle.cos();
            let y = 168.0 - high * u * angle.sin() + 64.0 * u * u;
            if y < FLOOR - 4.0 {
                b.bar(x, y, 4, 4, SLIME[i % 2]);
            }
        }
    }
    b.bang(DROP, 176.0, pop(t, 2.62, 2.98), 0x57B560);
}
