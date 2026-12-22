//! Scene 58, the rocket: three lamps, and hold on tight.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, In3, Lin, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 58,
    pose,
    holds: |t| [false, (0.5..0.66).contains(&t)],
    behind: |stage| {
        if (0.34..0.5).contains(&stage.t) {
            rocket(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.2,
    x: &[(1.32, 0.0, Both), (2.05, -34.0, Lin), (3.36, -34.0, Both), (3.8, -52.0, Both),
        (6.0, -52.0, Both), (6.66, 0.0, Lin)],
    sq: &[(0.2, 1.0, Both), (0.34, 0.9, Both), (0.55, 1.05, Both), (0.8, 0.95, Both),
        (1.0, 1.0, Both), (1.3, 1.0, Both), (1.35, 1.06, Both), (1.45, 1.0, Both),
        (1.95, 1.0, Both), (2.15, 0.8, Out), (2.22, 0.74, Both), (2.35, 0.8, Both),
        (2.75, 0.8, Both), (2.92, 0.92, Both), (3.05, 0.92, Both), (3.1, 0.7, Out),
        (3.4, 0.72, Both), (4.1, 0.78, Both), (4.35, 1.1, Over), (4.6, 1.06, Both),
        (5.6, 1.04, Both), (5.9, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.34, -0.08, Both), (0.6, 0.14, Both), (0.82, 0.1, Both),
        (1.0, 0.0, Both), (1.32, 0.0, Both), (1.45, -0.14, Both), (1.95, -0.12, Both),
        (2.12, 0.04, Both), (2.75, 0.0, Both), (2.92, 0.1, Both), (3.06, 0.1, Both),
        (3.12, -0.04, Both), (3.32, -0.04, Both), (3.5, -0.36, Out), (4.0, -0.3, Both),
        (4.25, 0.08, Over), (4.6, -0.1, Both), (5.4, -0.13, Both), (5.9, 0.0, Both),
        (6.05, 0.1, Both), (6.55, 0.1, Both), (6.75, -0.04, Both), (6.95, 0.0, Both)],
    spread: &[(2.0, 0.0, Both), (2.2, 3.0, Both), (3.3, 4.0, Both), (3.5, 8.0, Both),
        (4.0, 8.0, Both), (4.3, 0.0, Both)],
    out: [
        &[],
        &[(4.85, 0.0, Both), (5.0, 1.62, Both), (5.12, 3.87, Both), (5.24, 0.72, Both),
            (5.36, 3.87, Both), (5.48, 0.72, Both), (5.7, 0.0, Both)],
    ],
    up: [
        &[(1.0, 0.0, Both), (1.3, 9.75, Both), (1.9, 9.75, Both), (2.2, 5.25, Both),
            (2.35, 6.0, Both), (4.05, 6.0, Both), (4.3, 2.25, Both), (4.8, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.34, -5.25, Both), (0.56, 3.75, Over), (0.8, -5.25, Both),
            (0.95, 0.0, Both), (1.3, 9.75, Both), (1.9, 9.75, Both), (2.2, 5.25, Both),
            (2.35, 6.0, Both), (2.76, 6.0, Both), (2.88, -3.75, Both), (3.06, -3.75, Both),
            (3.12, 6.0, Out), (4.05, 6.0, Both), (4.3, 2.25, Both), (4.85, 2.25, Both),
            (5.0, 23.25, Over), (5.12, 17.25, Both), (5.24, 24.0, Both), (5.36, 17.25, Both),
            (5.48, 24.0, Both), (5.6, 18.75, Both), (5.85, 0.0, Both)],
    ],
    over: [
        &[(2.0, 0.0, Both), (2.2, 20.0, Out), (2.76, 20.0, Both), (4.05, 20.0, Both),
            (4.25, 0.0, Both)],
        &[(2.0, 0.0, Both), (2.2, 20.0, Out), (2.76, 20.0, Both), (2.88, 6.0, Both),
            (3.06, 6.0, Both), (3.12, 20.0, Out), (4.05, 20.0, Both), (4.25, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.2, 1.0, Both), (0.36, 0.3, Both), (0.54, 1.2, Over), (0.85, 1.2, Both),
            (1.0, 1.0, Both)],
    ],
    look: [
        &[(0.12, 0.0, Both), (0.22, 4.0, Both), (1.32, 5.0, Both), (1.42, -5.0, Both),
            (1.9, -5.0, Both), (2.02, 4.0, Both), (4.1, 5.0, Both), (6.0, 4.5, Both),
            (6.1, 3.0, Both), (6.7, 0.0, Both)],
        &[(0.6, 0.0, Both), (0.8, 2.0, Both), (1.1, -0.8, Both), (2.2, 0.0, Both),
            (4.15, 0.0, Both), (4.35, -1.6, Both), (4.72, -6.0, In), (5.6, -6.0, Both),
            (5.95, 0.0, Both)],
    ],
    open: &[(0.84, 1.0, Both), (0.92, 1.3, Out), (1.08, 1.25, Both), (1.18, 1.0, Both), (1.24, 1.0, Both), (1.33, 1.3, Both), (1.5, 1.0, Both), (2.7, 1.0, Both),
        (4.2, 1.0, Both), (4.3, 1.35, Both), (4.95, 1.35, Both), (5.1, 1.1, Both),
        (5.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.14, Squeeze, Squeeze), (2.84, Squeeze, Dot),
        (3.1, Squeeze, Squeeze), (4.12, Dot, Dot), (5.0, Happy, Happy), (5.66, Dot, Dot)],
    blinks: &[1.16, 2.97, 5.9, 6.85],
    breath: &[(2.2, 1.0, Both), (2.3, 0.0, Both), (4.2, 0.0, Both), (4.6, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const RISE: &[Key] = &[(3.42, 0.0, Both), (3.7, 3.0, Both), (4.7, 330.0, In3)];

const FLOOR: f64 = 216.0;
const PAD: f64 = 210.0;
/// The lamps of the countdown, and the ignition.
const COUNT: [f64; 3] = [1.3, 1.75, 2.2];
const FIRE: f64 = 3.06;

const AMBER: u32 = 0xF6B23C;
const GREEN: u32 = 0x54C06C;
const SLOT: u32 = 0x8594AB;
const ROCKET: [&str; 36] = [
    "..........RR..........",
    "..........RR..........",
    ".........RRRD.........",
    ".........RRRD.........",
    "........RRRRDD........",
    "........RRRRDD........",
    ".......RRRRRDDD.......",
    ".......RRRRRDDD.......",
    "......RRRRRRDDDD......",
    "......RRRRRRDDDD......",
    ".....RRRRRRRRDDDD.....",
    ".....LLHHHHHHHHSS.....",
    "....LLHHHWWWWHHHSS....",
    "....LLHHWWWWWWHHSS....",
    "...LLHHWWXCCCWWHHSS...",
    "...LLHHWXCCCCCWHHSS...",
    "...LLHHWCCCCCCWHHSS...",
    "...LLHHWCCCCCCWHHSS...",
    "...LLHHWWCCCCWWHHSS...",
    "...LLHHHWWWWWWHHHSS...",
    "...LLHHHHWWWWHHHHSS...",
    "...LLHHHHHHHHHHHHSS...",
    "...LLHHHHHHHHHHHHSS...",
    "..RLLHHHSSSSSSHHHSSD..",
    "..RLLHHHSSSSSSHHHSSD..",
    ".RRLLHHHHHHHHHHHHSSDD.",
    ".RRLLHHHSSSSSSHHHSSDD.",
    "RRRLLHHHSSSSSSHHHSSDDD",
    "RRRLLHHHHHHHHHHHHSSDDD",
    "RRRLLHHHSSSSSSHHHSSDDD",
    "RRRLLHHHSSSSSSHHHSSDDD",
    "RRRLLHHHHHHHHHHHHSSDDD",
    "RRR.LLHHHHHHHHHHSS.DDD",
    "RRR..SSSSSSSSSSSS..DDD",
    "RR...KKKKKKKKKKKK...DD",
    "RR...KKKKKKKKKKKK...DD",
];
const PAINT: Colors = &[
    (b'R', 0xE04B5A),
    (b'D', 0xB2324A),
    (b'L', 0xE1E8F0),
    (b'H', 0xB9C5D6),
    (b'S', SLOT),
    (b'W', 0x5D6A80),
    (b'C', 0x5CC3D6),
    (b'X', 0xE1F6FA),
    (b'K', 0x4E5B70),
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.gait = sample(
        t,
        &[
            (1.32, 0.0, Both),
            (1.40, 1.0, Both),
            (1.95, 1.0, Both),
            (2.05, 0.0, Both),
            // The gust makes it stagger back.
            (3.30, 0.0, Both),
            (3.40, 1.0, Both),
            (3.76, 1.0, Both),
            (3.86, 0.0, Both),
            (5.95, 0.0, Both),
            (6.05, 1.0, Both),
            (6.55, 1.0, Both),
            (6.68, 0.0, Both),
        ],
    );
    let force = &[
        (3.08, 0.0, Both),
        (3.15, 0.6, Both),
        (3.40, 1.0, Both),
        (4.10, 0.0, Both),
    ];
    act.shake = 1.2 * (t * 90.0).sin() * sample(t, force);
    act.pose()
}

/// Middle of the engine.
fn place(stage: &Stage<'_, '_>) -> Vec2 {
    let t = stage.t;
    let hand = stage.palm(1);
    let out = sample(t, &[(0.34, 0.0, Both), (0.62, 1.0, Out)]);
    let down = sample(t, &[(0.62, 0.0, Both), (0.82, 1.0, In)]);
    let x = 146.0 + (hand.x + 10.0 - 146.0) * out;
    let y = FLOOR - 14.0 - 6.0 * out;
    let mut at = Vec2::new(x + (PAD - x) * down, y + (FLOOR - y) * down);
    if t > FIRE {
        let power = if t < 3.7 { 1.6 } else { 1.0 };
        at.x += f64::from(px((t * 95.0).sin() * power));
        at.y -= sample(t, RISE);
    }
    at
}

fn flame(b: &mut Brush<'_>, x: f64, y: f64, h: f64, w: f64, t: f64) {
    for (color, k) in [(0xF0642F, 1.0), (0xF9A03A, 0.72), (0xFFE07A, 0.42)] {
        let rows = (h * k * (1.0 + 0.14 * (t * 47.0 + k * 5.0).sin()) / 2.0) as i32;
        for j in 0..rows {
            let v = f64::from(j) / f64::from(rows);
            let half = px(w * (1.0 - v.powf(1.6)) * (0.6 + 0.4 * k) / 2.0);
            let whip = px((f64::from(j) * 0.9 + t * 38.0).sin() * v * 1.2) * 2;
            let y = y + f64::from(2 * j);
            if y <= FLOOR - 2.0 {
                b.bar(x + f64::from(whip - 2 * half), y, 4 * half, 2, color);
            }
        }
    }
}

fn rocket(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let Vec2 { x, y } = place(stage);
    let b = &mut *stage.brush;
    if t > FIRE {
        let power = &[
            (FIRE, 0.0, Both),
            (3.12, 8.0, Both),
            (3.40, 16.0, Both),
            (3.80, 70.0, Both),
        ];
        let w = if t < 3.6 { 13.0 } else { 16.0 };
        flame(b, x, y - 2.0, sample(t, power), w, t);
    }
    // A pocket rocket: it takes its full size on the pad.
    let size = sample(
        t,
        &[
            (0.34, 0.4, Both),
            (0.62, 0.6, Both),
            (0.80, 0.7, In),
            (0.98, 1.0, Over),
        ],
    );
    let press = sample(
        t,
        &[(0.80, 1.0, Both), (0.84, 0.85, Both), (0.95, 1.0, Both)],
    );
    let art = Art::new(&ROCKET, PAINT).row(ROCKET.len() as f64);
    b.art(x, y, &art.size(size, size * press));
    let lit = COUNT.iter().filter(|&&at| t > at).count();
    for k in 0..lit {
        let color = if lit == 3 { GREEN } else { AMBER };
        b.bar(x - 6.0, y - 14.0 - 6.0 * k as f64, 12, 4, color);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.5..4.95).contains(&t) {
        rocket(stage);
    }
    if (0.4..0.84).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(PAD, FLOOR, (t - 0.82) / 0.4, 34.0, 8);
    // The exhaust hits the floor and rolls to both sides.
    for k in 0..18 {
        let from = 3.1 + 0.055 * k as f64;
        if let Some(u) = life(t, from, 0.75 + 0.25 * chance(k, 0)) {
            let (side, way) = if k % 3 == 0 {
                (1.0, 50.0)
            } else {
                (-1.0, 165.0)
            };
            let far = way * Ease::Out.at(u) * (0.45 + 0.55 * chance(k, 5));
            let r =
                16.0 * (u * 4.0 + 0.25).min(1.0) * (1.0 - u * u * u) * (0.6 + 0.5 * chance(k, 2));
            let y = FLOOR - 2.0 - 16.0 * u * chance(k, 3) - r;
            b.disc(PAD + side * far, y, r, Puff::SMOKE.colors[k % 3]);
        }
    }
    // Streaks of the gust.
    for k in 0..9 {
        if let Some(u) = life(t, 3.32 + 0.085 * k as f64, 0.3) {
            let long = (14.0 + 14.0 * (PI * u).sin()) as i32;
            let y = 152.0 + 58.0 * chance(k, 9);
            b.bar(190.0 - 190.0 * u, y, long, 2, Puff::SMOKE.colors[k % 2]);
        }
    }
    for (k, from) in COUNT.into_iter().enumerate() {
        if let Some(u) = life(t, from, 0.22) {
            let color = if k < 2 { AMBER } else { GREEN };
            for side in [-1.0, 1.0] {
                for j in [-1.0, 0.0, 1.0] {
                    let x = PAD + side * (29.0 + 8.0 * u) - 3.0;
                    b.bar(x, 194.0 + 9.0 * j, 6, 2, color);
                }
            }
        }
    }
    if let Some(u) = life(t, 5.0, 0.6) {
        let size = if (0.2..0.55).contains(&u) {
            3
        } else if (0.1..0.8).contains(&u) {
            2
        } else {
            1
        };
        b.star(PAD, 26.0, size, 0xF2BC4B);
    }
}
