//! Scene 38, the light bulb: an idea that needed a good knock.
use super::cast::{palm, Act, Mood, Tracks};
use super::paint::{life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{Body, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 38,
    pose,
    holds: |t| [false, (CATCH..TOSS).contains(&t)],
    behind: |stage| {
        // Falling into the head.
        if (BEHIND..ABSORBED).contains(&stage.t) {
            bulb(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.6,
    sq: &[(0.1, 1.0, Both), (0.4, 0.97, Both), (1.5, 0.97, Both), (1.95, 1.02, Both),
        (2.02, 1.0, Both), (2.14, 1.1, Out), (2.5, 1.08, Both), (2.75, 0.9, Both),
        (2.86, 0.88, Both), (3.0, 1.08, Both), (3.16, 1.05, Both), (3.22, 0.88, Out),
        (3.4, 1.0, Both), (3.95, 1.0, Both), (4.12, 1.12, Both), (4.22, 0.8, In),
        (4.3, 1.14, Out), (4.5, 0.9, Both), (4.62, 1.0, Both), (4.74, 0.9, Both),
        (4.88, 1.08, Out), (5.05, 1.05, Both), (5.2, 0.82, Both), (5.3, 1.15, Out), (5.5, 0.9, Both),
        (5.6, 1.1, Both), (5.74, 0.88, Both), (5.9, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.45, 0.07, Both), (1.4, 0.05, Both), (1.7, 0.0, Both),
        (2.1, 0.04, Both), (2.8, 0.06, Both), (3.0, 0.1, Both), (3.2, 0.02, Both),
        (3.4, 0.08, Both), (3.9, 0.04, Both), (4.1, 0.12, Both), (4.22, -0.06, In),
        (4.4, 0.0, Both), (5.3, 0.0, Both), (5.45, 0.06, Both), (5.62, -0.06, Both),
        (5.8, 0.0, Both)],
    out: [
        &[],
        &[(2.8, 0.0, Both), (3.16, 2.52, Both), (4.1, 2.52, Both), (4.22, 0.0, Both)],
    ],
    up: [
        &[(1.9, 0.0, Both), (2.14, 9.75, Out), (2.55, 3.75, Both), (2.8, 0.0, Both),
            (4.22, 0.0, Both), (4.3, 18.75, Out), (4.6, 11.25, Both), (5.0, 8.25, Both),
            (5.2, -0.75, Both), (5.3, 23.25, Out), (5.75, 18.75, Both), (5.98, 0.0, Both)],
        &[(0.15, 0.0, Both), (0.4, -10.5, Both), (1.55, -10.5, Both), (1.85, 0.0, Both),
            (2.14, 8.25, Both), (2.55, 5.25, Both), (2.82, 5.25, Both), (3.0, 24.75, Over),
            (3.16, 24.75, Both), (3.24, 12.75, Out), (3.42, 15.75, Over), (3.95, 15.75, Both),
            (4.12, 29.25, Both), (4.22, 21.0, In), (4.34, 24.75, Over), (4.62, 24.75, Both),
            (4.74, 17.25, Both), (4.86, 28.5, Out), (5.02, 27.0, Both), (5.18, 21.75, Both),
            (5.3, 23.25, Both), (5.75, 18.75, Both), (5.98, 0.0, Both)],
    ],
    over: [
        &[],
        &[(0.15, 0.0, Both), (0.4, 20.0, Both), (1.55, 20.0, Both), (1.8, 0.0, Both)],
    ],
    look: [
        &[(0.12, 0.0, Both), (0.25, -4.0, Both), (0.8, -4.0, Both), (0.95, 3.0, Both),
            (1.6, 3.5, Both), (2.8, 4.5, Both), (3.2, 5.0, Both), (4.0, 5.0, Both),
            (4.12, 1.5, Both), (4.3, 3.5, Both), (4.8, 3.5, Both), (4.98, 0.0, Both)],
        &[(0.12, 0.0, Both), (0.25, -3.2, Both), (0.8, -3.2, Both), (0.95, -4.0, Both),
            (2.8, -5.2, Both), (3.2, -2.0, Both), (3.9, -2.4, Both), (4.05, -4.0, Both),
            (4.75, -4.0, Both), (5.02, -5.2, Both), (5.2, -1.6, Both), (5.8, 0.0, Both)],
    ],
    open: &[(1.6, 1.0, Both), (1.7, 1.15, Both), (2.1, 1.15, Both), (2.14, 1.35, Both),
        (2.5, 1.3, Both), (2.62, 0.75, Both), (2.8, 1.0, Both), (2.9, 1.3, Both),
        (3.2, 1.0, Both), (4.22, 1.35, Both), (4.8, 1.3, Both), (5.2, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.4, Flat, Flat), (4.0, Dot, Dot), (4.18, Squeeze, Squeeze),
        (4.32, Dot, Dot), (5.18, Squeeze, Squeeze), (5.3, Happy, Happy), (5.95, Dot, Dot)],
    blinks: &[0.86, 1.58, 3.32, 6.2],
    breath: &[(0.2, 1.0, Both), (2.5, 0.0, Both), (2.8, 0.0, Both), (4.0, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const TURN: &[Key] = &[(DROP, 0.0, Both), (CATCH, TAU, Lin), (3.5, TAU, Both),
    (3.56, TAU + 0.5, Both), (3.64, TAU - 0.5, Both), (3.72, TAU + 0.5, Both),
    (3.8, TAU - 0.5, Both), (3.9, TAU, Both), (4.1, TAU - 0.5, Both), (4.22, TAU + 0.35, In),
    (4.4, TAU, Over)];

const DROP: f64 = 2.82;
const CATCH: f64 = 3.16;
/// The knock relights the bulb. Another ending may branch here.
const KNOCK: f64 = 4.22;
const TOSS: f64 = 4.84;
const BEHIND: f64 = 5.0;
const ABSORBED: f64 = 5.2;
/// Foot of the bulb while it is only a thought.
const THOUGHT: Vec2 = Vec2 { x: 178.0, y: 128.0 };

const BULB: [&str; 15] = [
    "...GGGGGG...",
    ".GGGGGGGGGG.",
    ".GHHGGGGGGG.",
    "GHHGGGGGGGGG",
    "GHGGGGGGGGGG",
    "GGGWGGGGWGGG",
    "GGGGWGGWGGGG",
    ".GGGWWWWGGG.",
    ".GGGWGGWGGG.",
    "..GGWGGWGG..",
    "...GWGGWG...",
    "...SSSSSS...",
    "...TTTTTT...",
    "...SSSSSS...",
    "....TTTT....",
];
const COLD: Colors = &[
    (b'G', 0xA9B8CC),
    (b'H', 0xE6EDF5),
    (b'W', 0x6B7A8C),
    (b'S', 0x8390A6),
    (b'T', 0x5D6A80),
];
const LIT: Colors = &[
    (b'G', 0xFFD24A),
    (b'H', 0xFFF6CF),
    (b'W', 0xF08A24),
    (b'S', 0x8390A6),
    (b'T', 0x5D6A80),
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (0.55..1.51).contains(&t) {
        // Thinking with a foot.
        act.feet[3] = 6.0 * ((t - 0.55) * PI / 0.32).sin().abs();
    }
    act.hop(&[(4.26, 4.48, 10.0), (5.26, 5.5, 12.0), (5.54, 5.72, 8.0)]);
    act.pose()
}

/// A few false starts before it burns for good.
fn lit(t: f64) -> bool {
    t > KNOCK
        || [(1.95, 2.0), (2.12, 2.26), (2.36, 2.4), (2.46, 2.5)]
            .iter()
            .any(|&(from, to)| from < t && t < to)
}

/// The lowest row of the screw base sits inside the palm.
fn held(hand: Vec2) -> Vec2 {
    Vec2::new(hand.x, hand.y - 3.0)
}

/// Use the palm at release and the head at impact. Following the live hand
/// after release would let its follow-through stall the bulb in midair.
fn flight(t: f64) -> Vec2 {
    let release = pose(TOSS);
    let from = held(palm(&Body::of(&release), &release, 1));
    let head = Body::of(&pose(ABSORBED));
    let u = part(t, TOSS, ABSORBED);
    Vec2::new(
        from.x + (f64::from(head.center) - from.x) * Out.at(u),
        from.y + (f64::from(head.top + 30) - from.y) * u - 32.0 * bump(u, 0.0, 1.0),
    )
}

fn place(stage: &Stage<'_, '_>) -> Vec2 {
    let t = stage.t;
    if t >= TOSS {
        return flight(t);
    }
    let hand = held(stage.palm(1));
    if t >= CATCH {
        return hand;
    }
    let shiver = if (2.6..DROP).contains(&t) {
        (t * 80.0).sin()
    } else {
        0.0
    };
    let sink = sample(t, &[(2.55, 0.0, Both), (2.80, 3.0, Both)]);
    let start = Vec2::new(THOUGHT.x + shiver, THOUGHT.y + sink);
    let u = In.at(part(t, DROP, CATCH));
    Vec2::new(
        start.x + (hand.x - start.x) * u,
        start.y + (hand.y - start.y) * u,
    )
}

fn bulb(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let at = place(stage);
    let size = sample(t, &[(1.62, 0.0, Both), (1.85, 1.0, Over)]);
    let turn = sample(t, TURN) % TAU;
    let art = Art::new(&BULB, if lit(t) { LIT } else { COLD });
    // Free it tumbles around its middle, in the hand it stands on its foot.
    let middle = if t < CATCH { 8.0 } else { 0.0 };
    let art = art.row(15.0 - middle).turn(turn).size(size, size);
    stage.brush.art(at.x, at.y - 2.0 * middle * size, &art);
}

/// Rays around a point, `u` is their life.
fn rays(b: &mut Brush<'_>, at: Vec2, u: f64, near: f64, n: usize) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for k in 0..n {
        let angle = PI * (k as f64 / (n - 1) as f64 * 1.2 - 0.1);
        let from = near + 12.0 * Ease::Out3.at(u);
        let long = 10.0 * (1.0 - u) * (u * 5.0).min(1.0) + 2.0;
        let on = |r: f64| Vec2::new(at.x + r * angle.cos(), at.y - r * angle.sin());
        let w = if u < 0.6 { 4 } else { 2 };
        b.line(on(from), on(from + long), w, 0xF6B23C);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // Thoughts lead up to the bulb.
    for (k, (x, y, r)) in [
        (160.0, 148.0, 3.0),
        (168.0, 138.0, 5.0),
        (176.0, 124.0, 7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let from = 0.62 + 0.32 * k as f64;
        let size = sample(
            t,
            &[
                (from, 0.0, Both),
                (from + 0.16, 1.0, Over),
                (1.60, 1.0, Both),
                (1.72, 0.0, In),
            ],
        );
        if size > 0.1 {
            let u = Ease::In.at(part(t, 1.56, 1.72));
            let sway = 1.5 * (t * 4.0 + k as f64).sin();
            let (x, y) = (x + (178.0 - x) * u, y + (112.0 - y) * u + sway);
            stage.brush.disc(x, y, r * size, 0x9FAABC);
        }
    }
    if (1.62..BEHIND).contains(&t) {
        bulb(stage);
    }
    if (3.1..TOSS).contains(&t) {
        stage.arm(1);
    }
    if (KNOCK..5.12).contains(&t) {
        let at = place(stage);
        for from in [KNOCK, 4.5, 4.78] {
            rays(
                stage.brush,
                Vec2::new(at.x, at.y - 18.0),
                (t - from) / 0.34,
                20.0,
                9,
            );
        }
    }
    let head = stage.head();
    let b = &mut *stage.brush;
    for (from, length) in [(2.12, 0.25), (2.36, 0.2)] {
        rays(b, Vec2::new(178.0, 114.0), (t - from) / length, 20.0, 5);
    }
    for from in [ABSORBED, 5.42] {
        rays(
            b,
            Vec2::new(head.x, head.y + 10.0),
            (t - from) / 0.45,
            40.0,
            11,
        );
    }
    if life(t, KNOCK, 0.1).is_some() {
        b.star(head.x + 26.0, head.y - 2.0, 3, 0xE04B5A);
    }
    // It burns out.
    for i in 0..3 {
        let smoke = Puff {
            r: 5.0,
            n: 3,
            rise: 6.0,
            seed: i,
            ..Puff::SMOKE
        };
        let i = i as f64;
        b.puff(178.0, 104.0 - 8.0 * i, (t - 2.5 - 0.1 * i) / 0.45, &smoke);
    }
}
