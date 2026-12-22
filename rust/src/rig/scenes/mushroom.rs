//! Scene 50, mushroom trampoline: higher, even higher... and where is it?
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, Art};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 50,
    pose,
    // Pushes the cap up from the eyes.
    holds: |t| [(5.06..5.16).contains(&t); 2],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.72, 0.0, Both), (1.12, 64.0, Lin), (5.78, 64.0, Both), (5.8, 64.0, Both),
        (6.7, 0.0, Both)],
    sq: &[(0.1, 1.0, Both), (0.16, 1.08, Out), (0.4, 1.0, Both), (0.6, 0.74, Both),
        (0.74, 1.18, Out), (1.08, 1.0, Both), (1.17, 0.76, Out), (1.28, 1.18, Both),
        (1.7, 1.0, Both), (1.81, 0.72, Out), (1.95, 1.18, Both), (2.56, 1.0, Both),
        (2.67, 0.62, Out), (2.74, 0.7, Both), (4.36, 0.7, Both), (4.44, 0.55, Out),
        (4.7, 0.72, Over), (4.95, 0.74, Both), (5.15, 1.08, Over), (5.4, 1.0, Both),
        (5.7, 1.0, Both), (5.98, 0.84, Both), (6.06, 1.1, Out), (6.3, 1.0, Both)],
    lean: &[(0.4, 0.0, Both), (0.6, 0.14, Both), (0.8, 0.1, Both), (1.1, 0.0, Both),
        (4.36, 0.0, Both), (4.85, 0.0, Both), (5.3, 0.06, Both), (5.5, -0.06, Both),
        (5.65, 0.05, Both), (5.8, 0.0, Both), (6.1, -0.12, Both), (6.5, -0.1, Both),
        (6.7, 0.0, Both)],
    spread: &[(4.3, 0.0, Both), (4.36, 9.0, Both), (4.9, 7.0, Both), (5.15, 0.0, Both)],
    up: [
        &[(0.4, 0.0, Both), (0.6, -5.25, Both), (0.76, 21.75, Out), (1.1, 8.25, Both),
            (1.17, -3.75, Both), (1.28, 24.75, Out), (1.7, 11.25, Both), (1.83, -5.25, Both),
            (1.94, 12.75, Out), (2.5, 15.75, Both), (2.67, -6.75, Both), (2.76, 32.25, Out),
            (4.1, 27.75, Both), (4.3, 2.25, Both), (4.42, -0.75, Out), (4.9, -3.75, Both),
            (5.05, 15.75, Both), (5.2, 3.75, In), (5.45, 0.0, Both), (6.0, -3.75, Both),
            (6.08, 20.25, Out), (6.4, 0.0, Both)],
        &[(0.4, 0.0, Both), (0.6, -5.25, Both), (0.76, 21.75, Out), (1.1, 8.25, Both),
            (1.17, -3.75, Both), (1.28, 24.75, Out), (1.7, 11.25, Both), (1.83, -5.25, Both),
            (1.94, 12.75, Out), (2.5, 15.75, Both), (2.67, -6.75, Both), (2.76, 32.25, Out),
            (4.1, 27.75, Both), (4.3, 2.25, Both), (4.42, -0.75, Out), (4.9, -3.75, Both),
            (5.05, 21.75, Both), (5.2, 17.25, In), (5.45, 0.0, Both), (6.0, -3.75, Both),
            (6.08, 20.25, Out), (6.4, 0.0, Both)],
    ],
    look: [
        &[(0.12, 0.0, Both), (0.22, 5.0, Both), (0.9, 4.0, Both), (1.1, 0.0, Both),
            (5.36, 0.0, Both), (5.44, -5.0, Both), (5.56, 5.0, Both), (5.7, 0.0, Both),
            (6.1, 1.0, Both), (6.6, 0.0, Both)],
        &[(0.12, 0.0, Both), (0.22, 1.2, Both), (0.6, -1.2, Both), (1.2, -2.0, Both),
            (2.6, -2.4, Both), (2.76, -4.8, Both), (4.2, 4.0, Both), (4.4, 0.0, Both),
            (5.15, -3.2, Both), (5.4, -3.6, Both), (5.7, -0.8, Both), (6.06, 0.0, Both),
            (6.16, -4.8, Both), (6.4, -4.4, Both), (6.6, 0.0, Both)],
    ],
    open: &[(0.12, 1.0, Both), (0.2, 1.3, Out), (0.5, 1.0, Both), (4.36, 1.0, Both),
        (5.02, 1.0, Both), (5.2, 1.3, Over), (5.5, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.2, Happy, Happy), (1.86, Dot, Dot), (2.6, Happy, Happy),
        (4.3, Squeeze, Squeeze), (5.1, Dot, Dot), (5.66, Happy, Happy), (5.98, Dot, Dot)],
    blinks: &[0.52, 5.3, 6.75],
    breath: &[(0.5, 1.0, Both), (0.7, 0.0, Both), (4.6, 0.0, Both), (5.4, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const HAT: &[Key] = &[(4.36, 12.0, Both), (4.46, 16.0, Both), (5.0, 16.0, Both),
    (5.2, 0.0, Over), (6.02, 0.0, Both), (6.1, 3.0, Both), (6.4, -260.0, In)];
/// Hops onto the cap: from, to, height at both ends, how high over that.
const HOPS: [(f64, f64, f64, f64, f64); 3] = [
    (0.72, 1.12, 0.0, 44.0, 24.0),
    (1.24, 1.74, 44.0, 44.0, 60.0),
    (1.86, 2.62, 44.0, 44.0, 78.0),
];
/// The cap gives way for this long after a landing.
const PRESS: f64 = 0.12;
const FLIP: (f64, f64) = (1.94, 2.54);
const GONE: f64 = 2.74;
const FALL: f64 = 4.36;

const FLOOR: f64 = 216.0;
const PLACE: f64 = 204.0;
const CAP: [u32; 3] = [0xE0483E, 0xF4877C, 0xB02F34];
const SPOT: u32 = 0xFFF3DC;
/// The pet as a bitmap of 5 px cells, for what the rig cannot do: a somersault
/// and a flight off the canvas.
const SPIN: [&str; 12] = [
    "..AHHHAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..AAKAAAAAAKAA..",
    "AAAAKAAAAAAKAAAA",
    "AAAAAAAAAAAAAAAA",
    "..AAAAAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..DDDDDDDDDDDD..",
    "...D.D....D.D...",
    "...D.D....D.D...",
    "................",
];
const REACH: [&str; 12] = [
    "AAAHHHAAAAAAAAAA",
    "AAAAAAAAAAAAAAAA",
    "..AAKAAAAAAKAA..",
    "..AAKAAAAAAKAA..",
    "..AAAAAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..AAAAAAAAAAAA..",
    "..DDDDDDDDDDDD..",
    "...D.D....D.D...",
    "...D.D....D.D...",
    "...D.D....D.D...",
];

fn height(t: f64) -> f64 {
    for (from, to, low, high, over) in HOPS {
        if (from..to).contains(&t) {
            let u = part(t, from, to);
            return low + (high - low) * u + 4.0 * over * u * (1.0 - u);
        }
        if (to..to + PRESS).contains(&t) {
            return 44.0 - 18.0 * (PI * (t - to) / PRESS).sin();
        }
    }
    match t {
        _ if t < HOPS[0].0 || t >= FALL => 0.0,
        _ if t < 4.0 => 44.0 + 870.0 * (t - GONE),
        _ => 300.0 * (1.0 - In.at(part(t, 4.12, FALL))),
    }
}

/// Out of the hands of the rig.
fn away(t: f64) -> bool {
    (FLIP.0..FLIP.1).contains(&t) || (GONE..FALL).contains(&t)
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.lift = height(t);
    act.tuck = 1.0;
    act.hidden = away(t);
    act.steps(&[(5.78, 6.72)]);
    act.pose()
}

fn pet(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !away(t) {
        return;
    }
    let rgb = |argb: u32| argb & 0xFF_FFFF;
    let palette = stage.palette;
    let colors = [
        (b'A', rgb(palette.body)),
        (b'H', rgb(palette.highlight)),
        (b'D', rgb(palette.shadow)),
        (b'K', rgb(palette.eyes)),
    ];
    // Long and thin while it flies.
    let sq = if t < GONE { sample(t, ACT.sq) } else { 1.25 };
    let turn = -TAU * Both.at(part(t, FLIP.0, FLIP.1));
    let art = if t < FLIP.1 {
        Art::new(&SPIN, &colors).turn(turn)
    } else {
        Art::new(&REACH, &colors)
    };
    let x = 140.0 + sample(t, ACT.x);
    let y = FLOOR - height(t) - 30.0 * sq;
    let art = art.size(2.5 * sq.powf(-0.55), 2.5 * sq);
    stage.brush.art(x, y, &art);
}

/// Half a dome over the middle of its lower edge.
fn cap(b: &mut Brush<'_>, at: Vec2, w: f64, h: f64, turn: f64) {
    b.shape(at.x, at.y, w.hypot(h) + 2.0, turn, |x, up| {
        let row = (up / 2.0).floor() * 2.0;
        let round = 1.0 - ((row + 1.0) / h).powi(2);
        if up < 0.0 || round <= 0.0 {
            return None;
        }
        let half = grid(w * round.sqrt());
        let spots = [(-0.52, 0.42, 5.0), (0.08, 0.66, 6.0), (0.56, 0.36, 5.0)];
        let spotted = spots.iter().any(|&(sx, sy, r)| {
            let size = (h / 26.0).min(1.0);
            (x - sx * w).hypot((up - 2.0 - sy * h) / size) < r
        });
        if x.abs() >= half {
            None
        } else if spotted {
            Some(SPOT)
        } else if row < 4.0 {
            Some(CAP[2])
        } else if row > h * 0.6 && x >= -0.7 * half && x < -0.1 * half {
            Some(CAP[1])
        } else {
            Some(CAP[0])
        }
    });
}

/// How tall the mushroom stands: it gives way under a landing and rings.
fn squash(t: f64) -> f64 {
    let mut size = sample(t, &[(0.1, 0.0, Both), (0.3, 1.0, Over)]);
    for (_, lands, ..) in HOPS {
        let u = t - lands;
        if u > PRESS {
            let v = u - PRESS;
            size += 0.22 * (-5.0 * v).exp() * (v * 26.0).sin();
        } else if u > 0.0 {
            size -= 0.5 * (PI * u / PRESS).sin();
        }
    }
    size
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(0.1..FALL).contains(&t) {
        return;
    }
    let size = squash(t).max(0.05);
    let h = grid(22.0 * size);
    let b = &mut *stage.brush;
    b.bar(PLACE - 9.0, FLOOR - h, 18, h as i32, 0xFFF0D2);
    b.bar(PLACE + 5.0, FLOOR - h, 4, h as i32, 0xDCC9A0);
    b.bar(PLACE - 12.0, FLOOR - 4.0, 24, 4, 0xDCC9A0);
    let wide = if size < 1.0 {
        1.0 + 0.45 * (1.0 - size)
    } else {
        1.0 - 0.3 * (size - 1.0)
    };
    let w = 36.0 * wide * (size * 1.6).min(1.0);
    cap(b, Vec2::new(PLACE, FLOOR - h + 2.0), w, 28.0 * size, 0.0);
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    pet(stage);
    if t >= FALL {
        // It comes back wearing it.
        let tall = sample(t, &[(FALL, 12.0, Both), (FALL + 0.12, 28.0, Over)]);
        let askew = sample(t, &[(5.1, 0.16, Both), (5.3, 0.16, Both), (5.4, 0.0, Over)]);
        let x = stage.body.center;
        let tilt = f64::from(stage.body.slope(x + 20) - stage.body.slope(x - 20)) / 40.0;
        let raised = sample(t, HAT);
        let own = if raised < -10.0 { 0.2 } else { tilt };
        if raised > -230.0 {
            let at = Vec2::new(head.x, head.y + 6.0 + raised);
            cap(stage.brush, at, 38.0, tall, askew - own);
        }
        if (5.0..5.24).contains(&t) {
            stage.arm(0);
            stage.arm(1);
        }
    }
    let b = &mut *stage.brush;
    b.soil(PLACE, FLOOR, (t - 0.1) / 0.35, 30.0, 6);
    b.kick(PLACE, FLOOR, (t - FALL) / 0.5, 58.0, 12);
    for i in 0..18 {
        // Crumbs of the stem and the cap.
        let from = FALL + 0.01 * (i % 4) as f64;
        if let Some(u) = life(t, from, 0.8 + 0.5 * chance(i, 0)) {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let far = 26.0 + 40.0 * Out.at(u) * (0.4 + 0.6 * chance(i, 3));
            let y = FLOOR - 10.0 - 80.0 * u * (1.0 - u) * chance(i, 2) - 8.0 * chance(i, 1);
            let size = if u < 0.6 { 4 } else { 2 };
            let rgb = [SPOT, 0xF3CF9E, CAP[1]][i % 3];
            b.bar(PLACE + side * far, y, size, size, rgb);
        }
    }
    for (_, lands, ..) in HOPS {
        if let Some(u) = life(t, lands + 0.06, 0.3) {
            for (side, k) in [(-1.0, 0.0), (-1.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
                let from = Vec2::new(
                    PLACE + side * (40.0 + 10.0 * u),
                    FLOOR - 34.0 - 12.0 * k - 10.0 * u,
                );
                let to = Vec2::new(from.x + side * (6.0 + 2.0 * u), from.y - 4.0 - 2.0 * k);
                b.line(from, to, 2, 0xF2A93B);
            }
        }
    }
    if let Some(u) = life(t, 3.02, 0.34) {
        let size = if (0.2..0.7).contains(&u) { 3 } else { 2 };
        b.star(PLACE, 24.0, size, 0xF2BC4B);
    }
    if let Some(u) = life(t, 3.9, FALL - 3.9) {
        // A shadow grows on the ground.
        let w = grid(8.0 + 34.0 * u);
        b.bar(PLACE - w, FLOOR - 2.0, 2 * w as i32, 2, 0xB9AE9E);
    }
    // The last stars of the blow go around the cap.
    for k in 0..3 {
        if (4.5..5.06).contains(&t) {
            let angle = t * 9.0 + f64::from(k) * TAU / 3.0;
            let y = head.y - 24.0 + 5.0 * angle.sin() + 4.0 * bump(t, 4.5, 5.06);
            b.star(head.x + 34.0 * angle.cos(), y, 2, 0xF2BC4B);
        }
    }
}
