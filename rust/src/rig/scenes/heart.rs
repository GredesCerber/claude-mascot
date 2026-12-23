//! Scene 20, the broken heart: it falls apart, and a plaster holds it.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, Art, Colors, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use std::f64::consts::TAU;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Happy, Sad, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 20,
    pose,
    holds: |t| [false, (4.68..4.96).contains(&t)],
    behind: |stage| {
        if (4.54..4.64).contains(&stage.t) {
            plaster(stage);
        }
    },
    mid: heart,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    sq: &[(0.5, 1.0, Both), (0.72, 0.96, Both), (0.8, 0.92, Out), (0.95, 1.02, Both),
        (1.36, 1.0, Both), (1.42, 1.07, Out), (1.95, 1.05, Both), (2.05, 1.12, Out),
        (2.36, 1.02, Both), (2.7, 0.84, Both), (3.45, 0.84, Both), (3.62, 0.92, Both),
        (3.74, 0.8, Both), (4.1, 1.0, Both), (4.3, 0.94, Both), (4.9, 1.04, Both),
        (4.99, 0.86, In), (5.12, 1.08, Out), (5.3, 0.97, Both), (5.5, 1.0, Both),
        (5.57, 1.08, Out), (5.8, 1.0, Both), (5.92, 0.84, Both), (6.02, 1.1, Out),
        (6.18, 0.84, Both), (6.27, 1.16, Out), (6.5, 0.86, Both), (6.66, 1.0, Both)],
    lean: &[(0.8, 0.0, Both), (1.05, -0.05, Both), (1.3, 0.05, Both), (1.42, 0.0, Both),
        (2.6, 0.0, Both), (2.8, -0.07, Both), (3.1, 0.02, Both), (3.3, 0.07, Both),
        (3.5, 0.0, Both), (3.72, 0.0, Both), (4.4, 0.0, Both), (4.6, 0.08, Both),
        (4.98, 0.0, Both), (5.4, -0.04, Both), (5.8, 0.04, Both), (6.0, 0.0, Both)],
    up: [
        &[(0.2, 0.0, Both), (0.45, 12.75, Both), (0.72, -8.25, Both), (1.95, -8.25, Both),
            (2.05, 14.25, Out), (2.36, 11.25, Both), (2.7, -6.0, Both), (3.5, -6.0, Both),
            (3.72, -18.0, Both), (3.98, -8.25, Both), (6.2, -8.25, Both), (6.27, 23.25, Out),
            (6.55, 15.75, Both), (6.75, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.45, 12.75, Both), (0.72, -8.25, Both), (1.95, -8.25, Both),
            (2.05, 14.25, Out), (2.36, 11.25, Both), (2.7, -6.0, Both), (3.5, -6.0, Both),
            (3.72, -18.0, Both), (3.98, -8.25, Both), (4.36, -8.25, Both), (4.56, -3.75, Both),
            (4.76, 14.25, Over), (4.86, 15.75, Both), (4.98, -5.25, In), (5.25, -8.25, Both),
            (6.2, -8.25, Both), (6.27, 23.25, Out), (6.55, 15.75, Both), (6.75, 0.0, Both)],
    ],
    over: [
        &[(0.5, 0.0, Both), (0.72, 14.0, Over), (1.95, 14.0, Both), (2.05, 0.0, Both),
            (3.72, 0.0, Both), (3.95, 14.0, Both), (6.2, 14.0, Both), (6.27, 0.0, Both)],
        &[(0.5, 0.0, Both), (0.72, 14.0, Over), (1.95, 14.0, Both), (2.05, 0.0, Both),
            (3.72, 0.0, Both), (3.95, 14.0, Both), (4.36, 14.0, Both), (4.46, 0.0, Both),
            (4.72, 0.0, Both), (4.96, 22.0, In), (5.08, 22.0, Both), (5.25, 14.0, Both),
            (6.2, 14.0, Both), (6.27, 0.0, Both)],
    ],
    arm: [
        &[(3.5, 1.0, Both), (3.7, 1.6, Both), (3.76, 1.6, Both), (3.94, 1.0, Both)],
        &[(3.5, 1.0, Both), (3.7, 1.6, Both), (3.76, 1.6, Both), (3.94, 1.0, Both), (4.42, 1.0, Both), (4.56, 0.3, Both), (4.62, 0.3, Both), (4.74, 1.0, Over)],
    ],
    look: [
        &[(2.36, 0.0, Both), (2.5, -4.0, Both), (2.9, -4.0, Both), (3.05, 4.0, Both),
            (3.4, 4.0, Both), (3.55, 0.0, Both), (4.4, 0.0, Both), (4.5, 3.0, Both),
            (4.8, 3.0, Both), (4.95, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.12, -4.8, Both), (0.4, -3.2, Both), (0.75, 2.0, Both),
            (1.95, 2.4, Both), (2.36, 4.0, Both), (3.6, 4.0, Both), (3.74, 4.0, Both),
            (4.1, 2.0, Both), (4.98, 2.4, Both), (5.3, 0.0, Both), (6.26, 0.0, Both),
            (6.34, -3.6, Both), (6.6, -2.4, Both), (6.75, 0.0, Both)],
    ],
    open: &[(1.36, 1.0, Both), (1.42, 1.35, Both), (2.3, 1.35, Both), (2.5, 1.0, Both),
        (2.6, 0.75, Both), (3.5, 0.75, Both), (3.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.8, Happy, Happy), (1.34, Dot, Dot), (2.45, Sad, Sad), (3.6, Angry, Angry),
        (4.14, Squeeze, Squeeze), (4.4, Dot, Dot), (5.1, Dot, Dot), (5.56, Happy, Happy),
        (6.14, Squeeze, Squeeze), (6.27, Happy, Happy), (6.7, Dot, Dot)],
    blinks: &[2.75, 3.12, 3.4, 4.45, 6.85],
    breath: &[(1.3, 1.0, Both), (1.42, 0.0, Both), (2.4, 0.0, Both), (3.6, 0.5, Both),
        (5.0, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const HEIGHT: &[Key] = &[(0.05, -30.0, Both), (0.75, 188.0, Out)];
#[rustfmt::skip]
const GAP: &[Key] = &[(1.36, 0.0, Both), (1.42, 1.0, Both), (1.62, 1.0, Both), (1.68, 2.0, Both),
    (1.95, 3.0, Both), (2.0, 5.0, In), (2.35, 48.0, Lin), (3.72, 48.0, Both), (4.12, 4.0, Both),
    (4.3, 2.0, Both), (5.02, 2.0, Both), (5.06, 0.0, Both)];
#[rustfmt::skip]
const FALL: &[Key] = &[(2.0, 0.0, Both), (2.36, 1.0, In), (3.72, 1.0, Both), (4.0, -0.15, Both),
    (4.16, 0.0, Both)];
#[rustfmt::skip]
const TURN: &[Key] = &[(1.95, 0.0, Both), (2.36, -0.4, Both), (2.46, 0.2, Both), (2.56, 0.0, Both)];
#[rustfmt::skip]
const SIZE: &[Key] = &[(5.06, 1.0, Both), (5.12, 1.2, Out), (5.3, 1.0, Both), (5.5, 1.0, Both),
    (5.56, 1.25, Out), (5.74, 1.05, Both), (5.9, 1.05, Both), (5.96, 1.35, Out),
    (6.1, 1.2, Both), (6.2, 0.8, In), (6.26, 1.5, Out)];
const BREAK: f64 = 1.95;
/// The plaster is on.
const MENDED: f64 = 5.06;
/// Too much love for one heart.
const POP: f64 = 6.26;

const FLOOR: f64 = 216.0;
const RED: u32 = 0xE5405E;
const PINK: u32 = 0xF58AA0;
const LOVE: Colors = &[(b'X', RED), (b'L', 0xFFB3BF), (b'D', 0xB5284A)];
/// Dark enough to stand out from any body.
const GRIEF: Colors = &[(b'X', 0x7B2B50), (b'L', 0xC987A2), (b'D', 0x4E1833)];
const DEEP: Colors = &[(b'X', 0x4E1833), (b'L', 0x4E1833), (b'D', 0x4E1833)];
const WHOLE: [&str; 13] = [
    "..XXXX...XXXX..",
    ".XLLXXX.XXXXXX.",
    "XLLXXXXXXXXXXXX",
    "XLXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXXD",
    ".XXXXXXXXXXXXD.",
    "..XXXXXXXXXXD..",
    "...XXXXXXXXD...",
    "....XXXXXXD....",
    ".....XXXXD.....",
    "......XXD......",
    ".......D.......",
];
const HALVES: [[&str; 13]; 2] = [
    [
        "..XXXX.........",
        ".XLLXXX........",
        "XLLXXXXX.......",
        "XLXXXXXXX......",
        "XXXXXXX........",
        "XXXXXX.........",
        ".XXXXXX........",
        "..XXXXXX.......",
        "...XXXX........",
        "....XX.........",
        ".....XX........",
        "......X........",
        "...............",
    ],
    [
        ".........XXXX..",
        "........XXXXXX.",
        "........XXXXXXX",
        ".........XXXXXX",
        ".......XXXXXXXX",
        "......XXXXXXXXD",
        ".......XXXXXXD.",
        "........XXXXD..",
        ".......XXXXD...",
        "......XXXXD....",
        ".......XXD.....",
        ".......XD......",
        ".......D.......",
    ],
];
const PLASTER: [&str; 4] = [
    "PPPPPPPPPPPP",
    "PPPPWWWWPPPP",
    "PPPPWWWWPPPP",
    "PPPPPPPPPPPP",
];
const LINEN: Colors = &[(b'P', 0xE2AE72), (b'W', 0xFFF6E6)];

/// Two quick beats while the heart is whole.
fn beat(t: f64) -> f64 {
    let Some(_) = life(t, 0.75, 0.61) else {
        return 0.0;
    };
    let u = ((t - 0.75) / 0.5).fract();
    0.1 * (1.0 - u * 4.0).max(0.0) + 0.06 * (1.0 - (u - 0.32).abs() * 9.0).max(0.0)
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.sq += beat(t) * 0.5;
    for sniff in [2.95, 3.12, 3.4_f64] {
        act.sq += 0.05 * (1.0 - (t - sniff).abs() / 0.08).max(0.0);
    }
    act.hop(&[(5.98, 6.2, 10.0), (6.27, 6.5, 10.0)]);
    act.pose()
}

fn heart(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if t > POP {
        return;
    }
    let sway = 26.0 * (t * 6.0).sin() * (1.0 - Ease::Out.at(part(t, 0.05, 0.75)));
    let x = stage.head().x + sway;
    let fallen = sample(t, FALL);
    let mut y = sample(t, HEIGHT) + 16.0 * fallen - 10.4 * bump(t, 2.0, 2.3);
    if (3.72..4.24).contains(&t) {
        // The halves come in under the eyes and go up when they meet.
        let under = part(t, 3.8, 3.94) - Ease::Both.at(part(t, 4.06, 4.24));
        y = (y + 13.0 * under).min(204.0);
    }
    if t > 0.75 && !(2.0..3.9).contains(&t) {
        // Held against the chest.
        y += f64::from(stage.body.bottom) - 201.0;
    }
    let size = sample(t, SIZE) + beat(t) * 1.4;
    let colors = if (BREAK..MENDED).contains(&t) {
        GRIEF
    } else {
        LOVE
    };
    let gap = sample(t, GAP);
    let b = &mut *stage.brush;
    if gap < 0.5 {
        let mut art = Art::new(&WHOLE, colors).size(size, size);
        if t > 0.8 {
            art = art.on(stage.body);
        }
        b.art(x, y, &art);
    } else {
        let turn = sample(t, TURN);
        if gap < 4.5 {
            // The crack is dark, not a view of the body.
            b.art(x, y, &Art::new(&WHOLE, DEEP));
        }
        for (half, side, pivot) in [(0, -1.0, 5.0), (1, 1.0, 10.0)] {
            let art = Art::new(&HALVES[half], colors)
                .col(pivot)
                .turn(-side * turn);
            let x = x + side * gap + (pivot - 7.5) * 2.0;
            b.art(x, y - 2.0 * fallen * half as f64, &art);
        }
    }
    if t > 4.98 {
        let art = Art::new(&PLASTER, LINEN).turn(0.5).size(size, size);
        b.art(x, y, &art);
    }
}

/// Held by its end, laid down flat.
fn plaster(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    let turn = sample(
        t,
        &[(4.54, 2.8, Both), (4.68, 1.6, Both), (4.98, 0.5, Both)],
    );
    let far = 9.0 * (1.0 - part(t, 4.86, 4.98));
    let at = (hand.x - 2.0 + far * turn.cos(), hand.y - far * turn.sin());
    let art = Art::new(&PLASTER, LINEN).turn(turn);
    stage.brush.art(at.0, at.1, &art);
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for (from, side) in [(2.62, 0), (2.95, 1), (3.22, 0)] {
        let eye = stage.eye(side);
        let b = &mut *stage.brush;
        if let Some(u) = life(t, from, 0.5) {
            let y = eye.y + 11.0 + 44.0 * u * u;
            if y < FLOOR - 5.0 {
                b.bar(eye.x, y, 5, 5, 0x6DB9E4);
                b.bar(eye.x + 1.0, y - 2.0, 3, 2, 0x6DB9E4);
                b.bar(eye.x + 1.0, y + 1.0, 1, 2, 0xE4F5FF);
            }
        }
        if let Some(v) = life(t, from + 0.45, 0.2) {
            for way in [-1.0, 1.0] {
                let y = FLOOR - 3.0 - 8.0 * v * (1.0 - v);
                b.bar(eye.x + 2.0 + way * 8.0 * v, y, 2, 2, 0x6DB9E4);
            }
        }
    }
    if (4.64..4.98).contains(&t) {
        plaster(stage);
        stage.arm(1);
    }
    let head = stage.head();
    let b = &mut *stage.brush;
    if let Some(u) = life(t, BREAK, 0.35) {
        for i in 0..8 {
            let angle = i as f64 * 2.4;
            let y = 188.0 - 24.0 * u * angle.sin() + 20.0 * u * u;
            let size = if u < 0.5 { 4 } else { 2 };
            let color = if i % 2 == 1 { RED } else { 0xFFB3BF };
            if y < FLOOR - 4.0 {
                b.bar(head.x + 30.0 * u * angle.cos(), y, size, size, color);
            }
        }
    }
    for i in 0..3 {
        let place = i as f64 - 1.0;
        for from in [5.12, 5.56] {
            if let Some(u) = life(t, from + 0.04 * i as f64, 0.55) {
                let color = if i % 2 == 1 { RED } else { PINK };
                let x = head.x + place * (32.0 + 14.0 * u);
                let y = 176.0 - 46.0 * u + 6.0 * place.abs();
                b.art(x, y, &Art::new(&TINY_HEART, &[(b'X', color)]));
            }
        }
    }
    for i in 0..11 {
        let length = 0.55 + 0.1 * chance(i, 0);
        if let Some(u) = life(t, POP - 0.02, length) {
            let angle = i as f64 * TAU / 11.0 + 0.2;
            // They come out of the edge of the big one.
            let far = 0.22 + 0.78 * Ease::Out.at(u);
            let x = head.x + 78.0 * far * angle.cos();
            let y = 176.0 - 62.0 * far * angle.sin() - 32.0 * u;
            let color = [(b'X', [RED, PINK, 0xFFB3BF][i % 3])];
            let rows: &[&str] = if u < 0.75 { &TINY_HEART } else { &["X"] };
            b.art(x, y, &Art::new(rows, &color));
        }
    }
}
