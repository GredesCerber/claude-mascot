//! Scene 76, confetti: one pull of the string and the party buries its host.
use super::cast::{chance, palm, Act, Mood, Tracks};
use super::paint::{grid, life, Art, Colors};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Out, Out3, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 76,
    pose,
    holds: |t| [(1.32..1.9).contains(&t), (0.98..3.0).contains(&t)],
    behind: |stage| {
        if (0.84..0.94).contains(&stage.t) || (3.08..3.2).contains(&stage.t) {
            popper(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(1.96, 0.0, Both), (2.2, -24.0, Out3), (2.7, -24.0, Both), (3.1, 0.0, Both)],
    sq: &[(0.4, 1.0, Both), (0.46, 0.82, Out), (0.6, 1.05, Both), (0.8, 1.0, Both),
        (1.2, 1.0, Both), (1.6, 0.92, Both), (1.94, 0.88, Both), (1.98, 0.72, Out),
        (2.12, 1.14, Out), (2.4, 1.0, Both), (3.2, 0.86, Both), (3.32, 1.1, Out),
        (3.6, 1.0, Both), (3.64, 0.84, Both), (3.72, 1.1, Out), (3.96, 1.0, Both),
        (4.0, 0.84, Both), (4.08, 1.1, Out), (4.34, 0.95, Both), (4.46, 1.0, Both),
        (4.52, 0.75, In), (4.75, 0.8, Both), (5.36, 0.8, Both), (5.42, 1.14, Out),
        (5.6, 1.0, Both), (5.95, 1.0, Both), (6.05, 0.8, Both), (6.1, 1.12, Out),
        (6.3, 1.0, Both)],
    lean: &[(0.7, 0.0, Both), (0.86, -0.07, Both), (1.1, 0.05, Both), (1.3, -0.02, Both),
        (1.6, -0.12, Both), (1.94, -0.17, Both), (1.99, -0.36, Out), (2.35, 0.0, Over),
        (2.7, -0.04, Both), (2.9, 0.08, Both), (3.1, 0.0, Both), (3.3, 0.0, Both),
        (3.46, 0.13, Both), (3.8, -0.13, Both), (4.16, 0.13, Both), (4.36, 0.0, Both),
        (5.36, 0.0, Both), (5.44, 0.15, Both), (5.52, -0.13, Both), (5.6, 0.08, Both),
        (5.7, 0.0, Both)],
    spread: &[(1.4, 0.0, Both), (1.7, 5.0, Both), (1.96, 5.0, Both), (2.1, 9.0, Both),
        (2.4, 0.0, Both)],
    up: [
        &[(1.08, 0.0, Both), (1.3, 1.5, Both), (1.92, -5.25, Both), (1.98, 23.25, Out),
            (2.3, 6.75, Both), (3.2, -3.75, Both), (3.3, 21.75, Out), (3.46, 12.75, Both),
            (3.66, 23.25, Both), (3.82, 12.75, Both), (4.02, 23.25, Both), (4.2, 15.75, Both),
            (4.5, 0.0, Both), (5.36, 0.0, Both), (5.44, 23.25, Out), (5.7, 12.75, Both),
            (5.9, 0.0, Both), (6.04, -3.75, Both), (6.12, 18.75, Out), (6.4, 0.0, Both)],
        &[(0.7, 0.0, Both), (0.84, -4.5, Both), (1.06, 14.25, Over), (1.9, 15.75, Both),
            (1.97, 24.75, Out), (2.3, 15.75, Both), (2.9, 15.75, Both), (3.18, -3.75, Both),
            (3.3, 21.75, Out), (3.46, 12.75, Both), (3.66, 23.25, Both), (3.82, 12.75, Both),
            (4.02, 23.25, Both), (4.2, 15.75, Both), (4.5, 0.0, Both), (5.36, 0.0, Both),
            (5.44, 23.25, Out), (5.7, 12.75, Both), (5.9, 0.0, Both), (6.04, -3.75, Both),
            (6.12, 18.75, Out), (6.4, 0.0, Both)],
    ],
    over: [
        &[(1.08, 0.0, Both), (1.3, 38.0, Both), (1.4, 38.0, Both), (1.92, 14.0, Both),
            (1.96, 0.0, Out)],
        &[],
    ],
    arm: [
        &[],
        &[(0.68, 1.0, Both), (0.84, 0.3, Both), (1.02, 1.0, Over), (3.02, 1.0, Both),
            (3.18, 0.3, Both), (3.3, 1.0, Both)],
    ],
    look: [
        &[(0.7, 0.0, Both), (0.84, 4.0, Both), (1.9, 4.5, Both), (2.0, 3.0, Both),
            (2.4, 4.5, Both), (2.7, -2.0, Both), (3.1, 3.0, Both), (3.2, 0.0, Both),
            (4.8, 0.0, Both), (4.95, -5.0, Both), (5.1, 5.0, Both), (5.25, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.0, Both), (0.34, -4.0, Both), (0.42, 0.0, Both),
            (0.95, -1.6, Both), (1.9, -1.2, Both), (2.05, -4.8, Out), (3.1, -4.0, Both),
            (3.25, 0.0, Both), (4.3, 0.0, Both), (4.38, -4.8, Both), (4.5, 0.0, Both),
            (4.8, -0.8, Both), (6.0, 0.0, Both), (6.14, -4.8, Both), (6.4, -4.8, Both),
            (6.55, 0.0, Both)],
    ],
    open: &[(1.94, 1.0, Both), (2.06, 1.35, Both), (3.0, 1.3, Both), (3.2, 1.0, Both),
        (4.3, 1.0, Both), (4.36, 1.35, Both), (4.52, 1.35, Both), (4.8, 1.0, Both),
        (6.0, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.4, Squeeze, Squeeze), (0.54, Dot, Dot),
        (1.55, Squeeze, Squeeze), (2.05, Dot, Dot), (3.26, Happy, Happy), (4.3, Dot, Dot),
        (5.28, Squeeze, Squeeze), (5.6, Happy, Happy), (6.0, Dot, Dot)],
    blinks: &[1.28, 2.62, 4.9, 5.14, 6.7],
    ..Tracks::REST
};
#[rustfmt::skip]
const HAT: &[Key] = &[(0.0, -190.0, Both), (0.4, 0.0, In), (0.48, -10.0, Out), (0.58, 0.0, In)];
#[rustfmt::skip]
const AIM: &[Key] = &[(0.7, 3.4, Both), (0.86, 3.2, Both), (1.06, 1.0, Over), (1.9, 0.9, Both),
    (1.96, 1.5, Out), (2.3, 1.1, Both), (3.0, 1.3, Both), (3.2, 3.4, In)];
#[rustfmt::skip]
const MOUND: &[Key] = &[(4.5, 0.0, Both), (4.6, 1.0, Out), (5.36, 1.0, Both), (5.42, 0.0, Both)];
const SHOT: f64 = 1.96;
/// Out of the heap.
const BURST: f64 = 5.36;

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
const RED: u32 = 0xE04B5A;
const GOLD: u32 = 0xF2BC4B;
const BLUE: u32 = 0x5C9CFA;
const PAPER: [u32; 5] = [RED, GOLD, 0x4DB56A, BLUE, 0xB06BE0];

const CONE: [&str; 13] = [
    "......WW......",
    "......WW......",
    ".....AAAA.....",
    ".....AABB.....",
    "....ABBBBA....",
    "....BBBBAA....",
    "...BBBAAAAB...",
    "...BAAAAABB...",
    "..AAAAABBBBA..",
    "..AAABBBBBAA..",
    ".AABBBBBAAAAB.",
    ".BBBBBAAAAABB.",
    "WWWWWWWWWWWWWW",
];
const STRIPES: Colors = &[(b'W', GOLD), (b'A', BLUE), (b'B', RED)];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[
        (0.41, 0.53, 4.0),
        // The recoil, and a hop back to the place.
        (SHOT, 2.22, 7.0),
        (2.72, 3.08, 7.0),
        (3.3, 3.62, 14.0),
        (3.66, 3.98, 14.0),
        (4.02, 4.34, 14.0),
    ]);
    if (1.6..SHOT).contains(&t) {
        act.shake = 1.2 * (t * 75.0).sin();
    }
    act.shake += shudder(t);
    act.pose()
}

/// Somebody is working under the paper, then shakes it off.
fn shudder(t: f64) -> f64 {
    if !(5.1..5.7).contains(&t) {
        return 0.0;
    }
    let force = if t < BURST {
        2.0
    } else {
        5.0 * (1.0 - part(t, BURST, 5.7))
    };
    force * (t * 52.0).sin()
}

fn popper(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    let angle = sample(t, AIM);
    let (cos, sin) = (angle.cos(), angle.sin());
    let b = &mut *stage.brush;
    for j in 0..13 {
        let along = f64::from(2 * j - 6);
        let color = if j > 10 {
            GOLD
        } else if (j / 3) % 2 == 1 {
            BLUE
        } else {
            RED
        };
        let half = 5.0 + 0.55 * f64::from(j);
        let mut across = -half;
        while across <= half {
            b.bar(
                grid(hand.x + cos * along - sin * across),
                grid(hand.y - sin * along - cos * across),
                4,
                4,
                color,
            );
            across += 2.0;
        }
    }
    if (1.2..SHOT).contains(&t) {
        // The string, stretched by the other hand.
        let from = Vec2::new(hand.x - 6.0 * cos, hand.y + 6.0 * sin);
        let to = stage.palm(0);
        stage.brush.line(from, to, 2, 0x8A5C3C);
        stage.face();
    }
    let u = (t - SHOT) / 0.55;
    if (0.0..1.0).contains(&u) {
        // It came off and flies out of the fist over the shoulder.
        let held = pose(SHOT - 0.01);
        let held = palm(&Body::of(&held), &held, 0);
        let from = Vec2::new(held.x - 150.0 * u, held.y - 260.0 * u * (1.0 - u));
        let angle = 9.0 * u - 0.6;
        let to = Vec2::new(from.x + 16.0 * angle.cos(), from.y + 16.0 * angle.sin());
        if from.y.max(to.y) < FLOOR - 4.0 {
            stage.brush.line(from, to, 2, 0x8A5C3C);
            stage.brush.bar(from.x - 4.0, from.y - 2.0, 8, 4, 0x8A5C3C);
        }
    }
}

/// Paper tumbles: wide, narrow, flat.
fn scrap(b: &mut Brush<'_>, x: f64, y: f64, i: usize, t: f64) {
    let (w, h) = [(6, 4), (4, 4), (2, 6), (4, 2)][((t * 11.0) as usize + i * 3) % 4];
    b.bar(grid(x), grid(y), w, h, PAPER[i % 5]);
}

/// The mouth of the popper.
fn mouth(t: f64) -> Vec2 {
    let pose = pose(t);
    let hand = palm(&Body::of(&pose), &pose, 1);
    let angle = sample(t, AIM);
    Vec2::new(hand.x + 20.0 * angle.cos(), hand.y - 20.0 * angle.sin())
}

/// The shot: out fast, then the paper drifts down and lies on the floor.
fn shot(b: &mut Brush<'_>, t: f64) {
    let from = mouth(SHOT + 0.03);
    for i in 0..64 {
        let angle = 1.3 + 1.5 * (chance(i, 0) - 0.5);
        let speed = 85.0 + 115.0 * chance(i, 1);
        let u = t - SHOT - 0.01 - 0.03 * chance(i, 7);
        if u <= 0.0 {
            continue;
        }
        let far = speed * (1.0 - (-3.2 * u).exp());
        let sway = 6.0 * (u * 5.0 + i as f64).sin() * u.min(1.0);
        let x = from.x + far * angle.cos() - 24.0 * u * (chance(i, 2) - 0.2) + sway;
        let y = from.y - 0.95 * far * angle.sin() + 34.0 * u * u * (0.8 + 0.5 * chance(i, 3));
        if y < FLOOR - 6.0 {
            scrap(b, x, y, i, t);
        } else if t < 5.3 + 0.6 * chance(i, 8) {
            b.bar(grid(x), FLOOR - 2.0, 4, 2, PAPER[i % 5]);
        }
    }
    if t < SHOT + 0.12 {
        let at = mouth(t);
        b.burst(at.x, at.y, 26.0, 8.0, [0xF2A93B, 0xFFE07A, 0xFFF6CF]);
    }
    // Two streamers unroll.
    if let Some(q) = life(t, 1.98, 1.5) {
        for (color, wide, tall) in [(RED, 22.0, 104.0), (BLUE, 74.0, 74.0)] {
            let gone = ((q - 0.5) * 2.0).clamp(0.0, 1.0);
            for j in (0..26).map(f64::from).filter(|j| j / 26.0 >= gone) {
                let f = (q * 3.2).min(1.0) * j / 26.0;
                let x = from.x + wide * f + 5.0 * (j * 0.9 + t * 7.0).sin();
                let y = from.y - tall * f * (1.5 - f * 0.6) + 95.0 * q * q * (0.4 + f);
                b.bar(grid(x), grid(y), 4, 4, color);
            }
        }
    }
}

fn mound(b: &mut Brush<'_>, size: f64) {
    let (h, w) = (50.0 * size, (56.0 + 6.0 * size) as i32);
    for (n, i) in (-w..w).step_by(4).enumerate() {
        let u = f64::from(i) / f64::from(w);
        let top = h * (1.0 - u * u).powf(0.42) + 4.0 * chance(n, 1) - 3.0;
        for (m, j) in (0..top as i32).step_by(4).enumerate() {
            let color = PAPER[(chance(n * 3 + 1, m) * 5.0) as usize % 5];
            b.bar(
                CENTER + f64::from(i),
                FLOOR - 4.0 - f64::from(j),
                4,
                4,
                color,
            );
        }
    }
}

/// The eyes dig themselves a window.
fn window(stage: &mut Stage<'_, '_>) {
    let size = part(stage.t, 4.8, 4.9);
    let x = CENTER + f64::from(px(stage.pose.x));
    let h = px(9.0 * size) * 2;
    let body = stage.palette.body;
    stage
        .brush
        .bar(x - 26.0, 184.0 - f64::from(h / 2), 52, h, body);
    if size > 0.9 {
        stage.face();
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.94..=3.08).contains(&t) {
        popper(stage);
        stage.arm(1);
        if px(stage.pose.over[0]) > 0 {
            stage.arm(0);
        }
        if (1.2..SHOT).contains(&t) {
            // The toggle at the end of the string, in the fist.
            let to = stage.palm(0);
            stage.brush.bar(to.x - 2.0, to.y - 9.0, 4, 18, 0x8A5C3C);
        }
    }
    if t > SHOT {
        shot(stage.brush, t);
    }
    let heap = sample(t, MOUND);
    if t < 4.52 || (BURST..6.36).contains(&t) {
        let fly = sample(t, &[(6.06, 0.0, Both), (6.34, 230.0, In)]);
        let slant = sample(
            t,
            &[
                (1.94, 0.0, Both),
                (2.00, 0.25, Out),
                (3.10, 0.25, Both),
                (4.50, 0.1, Both),
                (5.40, -0.3, Both),
                (5.90, -0.2, Both),
                (6.00, 0.0, Both),
            ],
        );
        let head = stage.head();
        let y = head.y + 4.0 + sample(t, HAT) - fly;
        let y = if t < BURST {
            y
        } else {
            // Down from the top of the heap, which is gone.
            let k = part(t, BURST, BURST + 0.12);
            (FLOOR - 48.0) * (1.0 - k) + y * k
        };
        let art = Art::new(&CONE, STRIPES).row(13.0).turn(-slant);
        stage.brush.art(head.x, y, &art);
    }
    let hat = stage.head().y + 4.0;
    let b = &mut *stage.brush;
    if let Some(u) = life(t, 4.24, 0.32) {
        // The rest of it comes down in one lump.
        let u = u * 0.32 / 0.26;
        for i in 0..60 {
            let speed = 150.0 + 40.0 * chance(i, 6);
            let y = -40.0 + speed * u * u + 30.0 * chance(i, 9);
            if y < FLOOR - 8.0 {
                b.bar(CENTER - 34.0 + 68.0 * chance(i, 5), y, 6, 4, PAPER[i % 5]);
            }
        }
    }
    if heap > 0.02 {
        mound(b, heap);
        let shiver = if t > 5.1 {
            0.06 * (t * 52.0).sin()
        } else {
            0.0
        };
        if t < BURST {
            // Lifted off the head by the growing heap.
            let y = (FLOOR - 4.0 - 48.0 * heap).min(hat);
            let art = Art::new(&CONE, STRIPES).row(11.0).turn(0.12 + shiver);
            b.art(CENTER + shudder(t), y, &art);
        }
        if t > 4.8 {
            window(stage);
        }
    }
    let b = &mut *stage.brush;
    for i in 0..70 {
        let u = t - BURST;
        if u > 0.0 {
            // Up, and down to the floor.
            let angle = PI * chance(i, 0);
            let speed = 70.0 + 70.0 * chance(i, 2);
            let y =
                186.0 - 1.7 * speed * u * angle.sin() + 230.0 * u * u + 16.0 * (chance(i, 3) - 0.5);
            if y < FLOOR - 6.0 {
                let x = CENTER + (40.0 + 1.35 * speed * u) * angle.cos();
                scrap(b, x, y, i, t);
            }
        }
    }
}
