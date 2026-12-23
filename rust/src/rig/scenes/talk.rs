//! Scene 13, chatterbox: it said too much, and that weighs something.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{bump, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 13,
    pose,
    holds: |t| {
        let carries = (3.36..4.04).contains(&t);
        [carries, carries || (4.84..4.94).contains(&t)]
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.7,
    sq: &[(0.3, 1.0, Both), (0.42, 1.06, Over), (2.6, 1.0, Both), (3.1, 0.95, Both),
        (3.3, 0.86, Both), (3.6, 0.92, Both), (4.05, 0.82, Both), (4.14, 0.56, In),
        (4.3, 0.6, Both), (4.7, 0.58, Both), (4.94, 0.6, Both), (5.04, 1.14, Out),
        (5.3, 1.0, Both), (5.85, 0.97, Both), (6.2, 0.96, Both), (6.4, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.4, 0.06, Both), (0.7, 0.0, Both), (5.0, 0.0, Both),
        (5.3, -0.05, Both), (5.6, 0.0, Both)],
    crouch: &[(4.05, 0.0, Both), (4.14, 6.0, In), (4.94, 6.0, Both), (5.04, 0.0, Both)],
    spread: &[(3.2, 0.0, Both), (3.5, 5.0, Both), (4.1, 9.0, Both), (4.94, 9.0, Both),
        (5.1, 0.0, Both)],
    up: [
        &[(0.4, 0.0, Both), (3.2, 0.0, Both), (3.34, 24.75, Out), (4.05, 27.0, Both),
            (4.14, 11.25, In), (4.94, 11.25, Both), (5.04, 20.25, Out), (5.4, 0.0, Both)],
        &[(0.4, 0.0, Both), (3.2, 0.0, Both), (3.34, 24.75, Out), (4.05, 27.0, Both),
            (4.14, 11.25, In), (4.94, 11.25, Both), (5.04, 20.25, Out), (5.4, 0.0, Both)],
    ],
    look: [
        &[(0.1, 0.0, Both), (0.25, 3.0, Both), (0.7, 0.0, Both), (4.3, 0.0, Both),
            (4.42, -5.0, Both), (4.56, -5.0, Both), (4.66, 5.0, Both), (4.94, 5.0, Both),
            (5.1, 2.0, Both), (5.4, -3.0, Both), (5.7, 0.0, Both)],
        &[(3.1, 0.0, Both), (3.22, -4.8, Out), (4.0, -3.2, Both), (4.14, 0.0, Both),
            (4.94, -1.2, Both), (5.06, -4.8, Out), (5.7, -4.4, Both), (5.86, 0.0, Both)],
    ],
    open: &[(3.15, 1.0, Both), (3.22, 1.35, Out), (3.5, 1.0, Both), (4.94, 1.0, Both),
        (5.04, 1.3, Out), (5.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.98, Happy, Happy), (3.15, Dot, Dot), (3.5, Squeeze, Squeeze),
        (4.3, Dot, Dot), (5.94, Flat, Flat), (6.36, Dot, Dot)],
    blinks: &[4.36, 5.6, 6.5],
    breath: &[(0.4, 1.0, Both), (0.6, 0.0, Both), (5.0, 0.0, Both), (5.6, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const WIDE: &[Key] = &[(0.4, 0.0, Both), (0.54, 36.0, Both), (0.95, 36.0, Both),
    (1.07, 54.0, Over), (1.45, 54.0, Both), (1.571, 78.0, Over), (1.95, 78.0, Both),
    (2.07, 104.0, Over), (2.45, 104.0, Both), (2.57, 132.0, Over), (2.95, 132.0, Both),
    (3.07, 160.0, Over)];
#[rustfmt::skip]
const HIGH: &[Key] = &[(0.4, 0.0, Both), (0.54, 22.0, Both), (0.95, 22.0, Both),
    (1.07, 28.0, Over), (1.45, 28.0, Both), (1.571, 38.0, Over), (1.95, 38.0, Both),
    (2.07, 48.0, Over), (2.45, 48.0, Both), (2.57, 62.0, Over), (2.95, 62.0, Both),
    (3.07, 78.0, Over)];
#[rustfmt::skip]
const GAP: &[Key] = &[(2.0, 18.0, Both), (2.5, 14.0, Both), (2.7, 10.0, Both), (3.1, 0.0, In)];
#[rustfmt::skip]
const SAID: &[Key] = &[(0.5, 1.0, Both), (0.9, 3.0, Lin), (1.0, 3.0, Both), (1.4, 7.0, Lin),
    (1.5, 7.0, Both), (1.9, 14.0, Lin), (2.0, 14.0, Both), (2.4, 25.0, Lin), (2.5, 25.0, Both),
    (2.9, 42.0, Lin), (3.0, 42.0, Both), (3.3, 62.0, Lin)];
/// The prick with a finger.
const POPS: f64 = 4.96;

const MIDDLE: f64 = 140.0;
const FLOOR: f64 = 216.0;
const PAPER: [u32; 2] = [0xF9FBFF, 0x8CA3BF];
const WORDS: [u32; 2] = [0x5D6A80, 0x8594AB];
const AIR: [u32; 3] = [0xB4BAC6, 0xC9CED8, 0x969DAC];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    // Faster and faster, with both hands.
    let talks = [
        (0.45, 0.0, Both),
        (0.6, 0.5, Both),
        (3.0, 1.0, Both),
        (3.15, 0.0, Both),
    ];
    let k = sample(t, &talks);
    let beat = TAU * sample(t, &[(0.45, 0.0, Both), (3.2, 17.0, In)]);
    act.sq += 0.05 * k * beat.sin();
    act.lean += 0.05 * k * (beat / 2.0).sin();
    act.up[0] += 13.0 * k * (beat / 2.0).sin().max(0.0);
    act.up[1] += 13.0 * k * (-(beat / 2.0).sin()).max(0.0);
    if (3.3..4.1).contains(&t) {
        act.shake = 0.9 * (t * 90.0).sin();
    }
    // Rid of the load it springs up.
    act.hop(&[(4.97, 5.24, 10.0)]);
    let prick = [
        (4.7, 0.0, Both),
        (4.83, 1.0, Both),
        (POPS, 1.0, Both),
        (5.06, 0.0, Both),
    ];
    let body = Body::of(&act.pose());
    let up = f64::from(body.top) - 2.0 - 10.0 * bump(t, 4.8, 4.98);
    act.touch(
        1,
        Vec2::new(f64::from(body.right()) + 2.0, up),
        sample(t, &prick),
    );
    act.pose()
}

/// A bubble standing on (x, y), with so many rows of its tail.
fn bubble(b: &mut Brush<'_>, x: f64, y: f64, w: f64, h: f64, tail: i32) {
    let (w, h) = (2 * px(w / 2.0), 2 * px(h / 2.0));
    let (left, top) = (grid(x - f64::from(w / 2)), grid(y - f64::from(h)));
    if w < 12 || h < 12 {
        // Still a speck, or a speck again.
        b.bar(left, top, w, h, PAPER[1]);
        return;
    }
    for (g, rgb) in [(0, PAPER[1]), (2, PAPER[0])] {
        let (edge, half) = (f64::from(g), f64::from(g / 2));
        b.bar(left + edge, top + 4.0 + half, w - 2 * g, h - 8 - g, rgb);
        b.bar(left + 4.0 + half, top + edge, w - 8 - g, h - 2 * g, rgb);
    }
    for j in 0..tail.clamp(0, 5) {
        let (y, long) = (top + f64::from(h - 2 + 2 * j), 12 - 2 * j);
        let left = x - 6.0 + f64::from(j);
        b.bar(left - 2.0, y, long + 4, 2, PAPER[1]);
        if j < 4 {
            b.bar(left, y, long, 2, PAPER[0]);
        }
    }
}

/// Rows of gibberish, set once and for all: place, length and number of every
/// word that has been said and still shows.
fn text(w: f64, h: f64, said: usize) -> Vec<(Vec2, i32, usize)> {
    let (mut x, mut row, mut words) = (0, 0, Vec::new());
    for i in 0..said {
        let long = 6 + 2 * (chance(i, 5) * 8.0) as i32;
        if f64::from(x + long) > w {
            x = 0;
            row += 1;
        }
        let down = 9.0 * f64::from(row);
        if down < h {
            words.push((Vec2::new(f64::from(x), down), long, i));
        }
        x += long + 6;
    }
    words
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head, hand) = (stage.t, stage.head(), stage.palm(1));
    let b = &mut *stage.brush;
    if (0.42..=POPS).contains(&t) {
        let (w, h, gap) = (sample(t, WIDE), sample(t, HIGH), sample(t, GAP));
        let jar = if (3.3..4.1).contains(&t) {
            (1.2 * (t * 80.0).sin()).round()
        } else {
            0.0
        };
        let lies = if gap < 2.0 {
            2.0
        } else {
            1.5 * (t * 4.0).sin()
        };
        let (x, y) = (MIDDLE + jar, head.y - gap + lies);
        bubble(b, x, y, w, h, px((gap - 1.0) / 2.0));
        if w > 24.0 {
            let said = sample(t, SAID) as usize;
            for (at, long, i) in text(w - 18.0, h - 18.0, said) {
                let at = Vec2::new(x - w / 2.0 + 9.0 + at.x, y - h + 9.0 + at.y);
                b.bar(at.x, at.y, long, 4, WORDS[i % 3 % 2]);
            }
        }
    }
    if let Some(u) = life(t, POPS, 0.94) {
        // Pricked it whistles away like a balloon.
        let k = 1.0 - 0.82 * u;
        let way = |u: f64| MIDDLE + 74.0 * (u * 9.0).sin() * u;
        let from = f64::from(Body::of(&pose(POPS)).top) + 2.0;
        let y = from + (20.0 - from) * In.at(u) - 20.0 * u + 16.0 * (u * 14.0).sin();
        // The head knocks it up first.
        let y = y.min(head.y + 2.0);
        bubble(b, way(u), y, 160.0 * k, 78.0 * k, 0);
        for j in 0..4 {
            let far = f64::from(j);
            let x = way(u - 0.03 * far) - 10.0 * far * (u * 9.0).cos();
            let y = (y + 6.0 + 7.0 * far).min(FLOOR - 8.0);
            b.disc(x, y, 4.0 - 0.7 * far, AIR[j as usize % 3]);
        }
    }
    if t > POPS && t < POPS + 0.9 {
        // And all the words rain down from where they were.
        let (w, h) = (sample(POPS, WIDE), sample(POPS, HIGH));
        let top = f64::from(Body::of(&pose(POPS)).top) - sample(POPS, GAP) + 2.0 - h;
        for (at, long, i) in text(w - 18.0, h - 18.0, sample(POPS, SAID) as usize) {
            let u = (t - POPS) / (0.42 + 0.25 * chance(i, 0));
            let x = MIDDLE - w / 2.0 + 9.0 + at.x;
            let x = x + (x - MIDDLE) * 0.3 * u + 24.0 * (chance(i, 2) - 0.5) * u;
            let y = top + 9.0 + at.y - 16.0 * u + 130.0 * u * u;
            if y < FLOOR - 5.0 {
                b.bar(x, y, long, 4, WORDS[i % 3 % 2]);
            }
        }
    }
    if (4.92..5.04).contains(&t) {
        b.burst(
            hand.x,
            hand.y - 8.0,
            16.0,
            8.0,
            [0xF2BC4B, 0xFFE07A, 0xFFF6CF],
        );
    }
    let k = pop(t, 5.86, 6.42);
    if k > 0.1 {
        bubble(b, head.x, head.y - 15.0, 30.0 * k, 18.0 * k, px(5.0 * k));
        if k > 0.9 {
            for i in [-1.0, 0.0, 1.0] {
                b.bar(head.x - 2.0 + 7.0 * i, head.y - 26.0, 4, 4, WORDS[0]);
            }
        }
    }
    if (3.3..=POPS).contains(&t) {
        stage.arm(0);
        stage.arm(1);
    }
}
