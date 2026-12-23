//! Scene 22, tangle of thoughts: one pulled thread, and the point is left.
use super::cast::{Act, Mood, Tracks};
use super::paint::grid;
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out};
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 22,
    pose,
    holds: |t| [false, (1.98..4.0).contains(&t)],
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.7,
    sq: &[(0.2, 1.0, Both), (0.9, 0.9, Both), (1.4, 0.9, Both), (1.55, 1.03, Both),
        (1.84, 1.06, Both), (2.0, 1.04, Both), (2.2, 0.92, Both), (2.36, 1.03, Both),
        (2.6, 0.92, Both), (2.76, 1.03, Both), (3.0, 0.92, Both), (3.12, 1.02, Both),
        (3.32, 0.9, Both), (3.84, 0.82, Both), (3.98, 1.02, Both), (4.04, 1.18, Out),
        (4.3, 1.0, Both), (4.6, 0.97, Both), (5.6, 1.0, Both), (5.66, 0.88, Out),
        (5.8, 1.02, Both), (6.0, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.5, 0.1, Both), (0.8, -0.1, Both), (1.1, 0.11, Both),
        (1.4, 0.1, Both), (1.6, -0.08, Both), (1.96, -0.05, Both), (2.0, -0.1, Both),
        (2.22, 0.13, Both), (2.38, -0.08, Both), (2.62, 0.14, Both), (2.78, -0.08, Both),
        (3.02, 0.15, Both), (3.15, -0.06, Both), (3.34, 0.2, Both), (3.84, 0.27, Both),
        (3.98, 0.34, In), (4.1, -0.1, Out), (4.3, 0.0, Both), (5.0, 0.0, Both),
        (5.68, 0.0, Both), (5.76, 0.06, Both), (5.95, 0.0, Both)],
    spread: &[(3.2, 0.0, Both), (3.4, 6.0, Both), (3.96, 7.0, Both), (4.1, 0.0, Both)],
    up: [
        &[(0.5, 0.0, Both), (0.7, -8.25, Both), (1.4, -8.25, Both), (1.6, 3.75, Both),
            (1.9, 0.0, Both), (3.3, 5.25, Both), (3.9, 12.75, Both), (4.05, 24.75, Out),
            (4.4, 14.25, Both), (4.7, 0.0, Both), (5.66, 0.0, Both), (5.7, 11.25, Out),
            (6.0, 0.0, Both)],
        &[(1.5, 0.0, Both), (1.8, 20.25, Both), (4.05, 24.75, Out), (4.4, 14.25, Both),
            (4.7, 0.0, Both), (5.66, 0.0, Both), (5.7, 11.25, Out), (6.0, 0.0, Both)],
    ],
    over: [
        &[(0.5, 0.0, Both), (0.7, 20.0, Both), (1.4, 20.0, Both), (1.55, 0.0, Both)],
        &[],
    ],
    arm: [
        &[],
        &[],
    ],
    look: [
        &[(1.3, 0.0, Both), (1.45, 4.0, Both), (2.2, 4.5, Both), (3.9, 4.5, Both),
            (4.05, 0.0, Both), (5.7, 0.0, Both), (5.76, -4.5, Out), (6.05, -5.0, Both),
            (6.25, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.3, -3.2, Both), (1.4, -4.0, Both), (1.96, -4.0, Both),
            (2.2, -1.2, Both), (2.4, -3.2, Both), (3.3, -2.0, Both), (3.9, -0.8, Both),
            (4.05, -4.8, Out), (5.3, -4.4, Both), (5.6, -4.8, Both), (5.7, 0.0, Both),
            (6.05, 3.2, Both), (6.25, 0.0, Both)],
    ],
    open: &[(1.4, 1.0, Both), (1.5, 1.35, Out), (1.9, 1.0, Both), (3.98, 1.0, Both),
        (4.06, 1.35, Out), (4.5, 1.2, Both), (5.0, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.04, Flat, Flat), (3.24, Angry, Angry), (3.6, Squeeze, Squeeze),
        (4.0, Dot, Dot), (4.56, Happy, Happy), (5.4, Dot, Dot), (5.64, Squeeze, Squeeze),
        (5.78, Dot, Dot)],
    blinks: &[1.34, 5.3, 6.2, 6.45],
    ..Tracks::REST
};
#[rustfmt::skip]
const TANGLED: &[Key] = &[(0.1, 0.0, Both), (0.95, 1.0, Out), (1.95, 1.0, Both),
    (2.2, 0.84, Both), (2.36, 0.84, Both), (2.6, 0.64, Both), (2.76, 0.64, Both),
    (3.0, 0.42, Both), (3.12, 0.42, Both), (3.3, 0.3, Both), (3.86, 0.3, Both), (4.0, 0.0, In)];
#[rustfmt::skip]
const HEAP: &[Key] = &[(2.0, 0.0, Both), (2.3, 0.3, Both), (2.7, 0.55, Both), (3.1, 0.8, Both),
    (3.9, 0.85, Both), (4.1, 1.0, Both), (5.86, 1.0, Both), (6.2, 0.0, In)];
/// The thread is pulled, four times; the last one takes effort.
const PULLS: [f64; 4] = [2.0, 2.4, 2.8, 3.15];
const SOLVED: f64 = 4.0;

const YARN: [u32; 3] = [0x7A5BC0, 0xB49BEA, 0x553C94];
const GOLD: [u32; 2] = [0xF2BC4B, 0xFFE59A];
const PLACE: Vec2 = Vec2 { x: 214.0, y: 207.0 };

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(3.98, 4.18, 9.0), (4.62, 4.88, 10.0), (4.92, 5.12, 7.0)]);
    // The eyes follow the thread round and round.
    let k = sample(
        t,
        &[
            (0.3, 0.0, Both),
            (0.5, 1.0, Both),
            (1.3, 1.0, Both),
            (1.45, 0.0, Both),
        ],
    );
    act.look.x += 4.0 * k * (t * 9.0).cos();
    act.look.y -= 3.0 * k * (t * 9.0).sin();
    if (3.3..3.9).contains(&t) {
        act.shake = 1.3 * (t * 85.0).sin();
    }
    let tug = |a: f64| {
        sample(
            t,
            &[
                (a - 0.02, 0.0, Both),
                (a + 0.2, 1.0, Out),
                (a + 0.36, 0.0, Both),
            ],
        )
    };
    let last = [
        (3.2, 0.0, Both),
        (3.3, 0.5, Both),
        (3.84, 0.7, Both),
        (3.96, 1.3, In),
        (4.06, 0.6, Both),
    ];
    let far = PULLS[..3].iter().map(|&a| tug(a)).sum::<f64>() + sample(t, &last);
    let body = Body::of(&act.pose());
    let hand = Vec2::new(
        f64::from(body.right()) + 6.0 + 12.0 * far,
        f64::from(body.top) - 2.0 + 30.0 * far,
    );
    let hold = [
        (1.8, 0.0, Both),
        (1.96, 1.0, Both),
        (4.02, 1.0, Both),
        (4.14, 0.0, Both),
    ];
    act.touch(1, hand, sample(t, &hold));
    act.feet[0] = 5.0
        * sample(
            t,
            &[
                (3.4, 0.0, Both),
                (3.6, 1.0, Both),
                (3.86, 1.0, Both),
                (3.94, 0.0, Both),
            ],
        );
    act.pose()
}

/// One endless scribble; gives the end of its thread.
fn ball(b: &mut Brush<'_>, head: Vec2, t: f64) -> Option<Vec2> {
    let n = sample(t, TANGLED);
    if n < 0.02 {
        return None;
    }
    let mut at = Vec2::new(
        head.x + 1.5 * (t * 3.0).sin(),
        head.y - 35.0 + 2.0 * (t * 2.3).sin(),
    );
    if (3.3..3.9).contains(&t) {
        at.y += (1.6 * (t * 80.0).sin()).round();
    }
    let r = 9.0 * part(n, 0.0, 0.14) + 24.0 * n;
    let spin: f64 = PULLS
        .iter()
        .map(|&a| 1.6 * Out.at(part(t, a, a + 0.22)))
        .sum();
    let mut before = None;
    for i in 0..60 + (420.0 * n) as i32 {
        let u = f64::from(i) / 420.0;
        let far = r * (0.08 + 0.92 * (u * 23.1 + 1.0).sin().abs().powf(0.7));
        let angle = u * 71.0 + 9.0 * (u * 9.7).sin() + spin;
        let to = Vec2::new(
            at.x + far * angle.cos(),
            at.y + far * 0.86 * (angle + 0.5 * (u * 31.0).sin()).sin(),
        );
        if let Some(from) = before {
            // Darker loops lie below.
            b.line(from, to, 3, YARN[[2, 0, 0, 1][(u * 13.0) as usize % 4]]);
        }
        before = Some(to);
    }
    Some(Vec2::new(at.x + r * 0.9 - 4.0, at.y + 4.0))
}

/// The part of a thread that sags between two points.
fn thread(b: &mut Brush<'_>, from: Vec2, to: Vec2, part: (f64, f64)) {
    let at = |i: i32| {
        let u = part.0 + (part.1 - part.0) * f64::from(i) / 16.0;
        Vec2::new(
            from.x + (to.x - from.x) * u,
            from.y + (to.y - from.y) * u * u,
        )
    };
    for i in 0..16 {
        b.line(at(i), at(i + 1), 3, YARN[1]);
    }
}

fn heap(b: &mut Brush<'_>, t: f64) {
    for k in 0..(9.0 * sample(t, HEAP)) as usize {
        let layer = k as f64;
        let wide = 26.0 - 2.2 * layer;
        for i in 0..48 {
            let (sin, cos) = (TAU * f64::from(i) / 48.0).sin_cos();
            let x = grid(PLACE.x + wide * cos + 3.0 * (layer * 2.1).sin());
            let y = grid(PLACE.y - 3.0 * layer + 4.0 * sin);
            b.bar(x, y, 4, 3, YARN[k % 3]);
        }
    }
}

/// The last knot jumps out: that was the whole question.
fn point(b: &mut Brush<'_>, head: Vec2, t: f64) {
    let x = head.x - 6.0;
    if (SOLVED..5.94).contains(&t) {
        let y = head.y - 14.0 - 6.0 * bump(t, 4.0, 4.3);
        let high = 40.0 * sample(t, &[(4.0, 0.0, Both), (4.14, 1.25, Out), (4.3, 1.0, Both)]);
        let hop = if (4.3..5.1).contains(&t) {
            3.0 * ((t - 4.3) * 9.0).sin().abs()
        } else {
            0.0
        };
        let away = [(5.5, 0.0, Both), (5.62, -6.0, Out), (5.94, 200.0, In)];
        let top = y - 14.0 - high - hop - sample(t, &away);
        b.bar(x, top, 12, px(high), GOLD[0]);
        b.bar(x, top, 4, px(high), GOLD[1]);
        if t < 5.66 {
            let drop = sample(t, &[(5.5, 0.0, Both), (5.66, 10.0, In)]);
            b.bar(x, y - 8.0 + drop, 12, 12, GOLD[0]);
            b.bar(x, y - 8.0 + drop, 4, 4, GOLD[1]);
        }
        let u = (t - SOLVED) / 0.4;
        if (0.0..1.0).contains(&u) {
            for k in 0..9 {
                let (sin, cos) = (PI * (f64::from(k) + 0.5) / 9.0).sin_cos();
                let ray = |r: f64| Vec2::new(head.x + r * cos, y - 30.0 - r * sin);
                b.line(ray(26.0 + 20.0 * u), ray(33.0 + 20.0 * u), 3, 0xF6B23C);
            }
        }
    }
    if (6.12..6.6).contains(&t) {
        // From the floor it hops on, out of the picture.
        let v = t - 6.12;
        let (x, y) = (x - 62.0 - 200.0 * v, 204.0 - 14.0 * (v * 20.0).sin().abs());
        b.bar(x, y, 12, 12, GOLD[0]);
        b.bar(x, y, 4, 4, GOLD[1]);
    }
    if (5.66..6.12).contains(&t) {
        // And the dot bounces off the head.
        let v = (t - 5.66) / 0.46;
        let y = 158.0 - 90.0 * v * (1.0 - v) + 46.0 * v * v;
        b.bar(x - 62.0 * v, y, 12, 12, GOLD[0]);
        b.bar(x - 62.0 * v, y, 4, 4, GOLD[1]);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head, hand) = (stage.t, stage.head(), stage.palm(1));
    let b = &mut *stage.brush;
    if t > 2.0 {
        heap(b, t);
        let top = Vec2::new(PLACE.x, PLACE.y - 25.0 * sample(t, HEAP).min(0.9));
        if t < 4.05 {
            thread(b, hand, top, (0.0, part(t, 2.0, 2.14)));
        } else if (5.76..6.34).contains(&t) {
            // Reeled off to where thoughts go: its end runs up first.
            let left = 1.0 - Both.at(part(t, 5.76, 5.92));
            let gone = 1.0 - part(t, 6.2, 6.34);
            thread(b, Vec2::new(254.0, -8.0), top, (left, gone));
        }
    }
    if let Some(end) = ball(b, head, t) {
        if t >= 1.95 {
            b.line(end, hand, 3, YARN[1]);
        } else if t > 0.8 {
            // The loose end wags.
            for i in 0..9 {
                let i = f64::from(i);
                let y = end.y + 0.8 * i + 5.0 * (t * 6.0 - i * 0.5).sin() * i / 9.0;
                b.bar(end.x + 4.0 + 2.0 * i, y, 4, 4, YARN[1]);
            }
        }
    }
    point(b, head, t);
    if (1.9..4.1).contains(&t) {
        stage.arm(1);
    }
}
