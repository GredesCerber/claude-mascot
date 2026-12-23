//! Scene 30, globe: and who is spinning ours?
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 30,
    pose,
    holds: |t| [false, (2.94..3.1).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.5, 0.0, Both), (3.6, 0.0, Both)],
    sq: &[(0.36, 1.0, Both), (0.42, 0.93, Out), (0.6, 1.0, Both), (0.7, 1.05, Both),
        (0.86, 0.95, Both), (1.1, 1.0, Both), (1.3, 1.07, Both), (1.46, 0.92, Both),
        (1.7, 1.0, Both), (1.84, 1.08, Both), (2.0, 0.9, Both), (2.3, 0.97, Both),
        (2.76, 1.0, Both), (2.96, 0.92, Out), (3.2, 1.0, Both), (3.36, 1.08, Out),
        (3.7, 0.98, Both), (4.2, 0.96, Both), (4.3, 1.08, Out), (5.0, 1.02, Both),
        (5.24, 0.88, Out), (5.4, 1.0, Both), (5.64, 1.0, Both), (5.7, 0.84, Both),
        (5.8, 0.86, Both), (5.88, 0.74, Both), (6.14, 0.84, Both), (6.3, 1.0, Both)],
    lean: &[(0.5, 0.0, Both), (0.68, -0.06, Both), (0.86, 0.12, Both), (1.1, 0.0, Both),
        (1.3, -0.09, Both), (1.46, 0.16, Both), (1.7, 0.0, Both), (1.84, -0.12, Both),
        (2.0, 0.2, Both), (2.3, 0.12, Both), (2.76, 0.08, Both), (2.96, 0.16, Both),
        (3.2, -0.05, Both), (3.7, 0.1, Both), (4.2, 0.13, Both), (4.3, 0.0, Both),
        (5.2, 0.0, Both), (5.3, 0.14, Out), (5.45, -0.08, Both), (5.58, 0.0, Both)],
    spread: &[(4.18, 0.0, Both), (4.42, 6.0, Both), (5.2, 6.0, Both), (5.5, 0.0, Both)],
    up: [
        &[(3.2, 0.0, Both), (3.36, 12.75, Out), (3.7, 0.0, Both), (4.22, 0.0, Both),
            (4.34, 21.75, Out), (5.15, 21.75, Both), (5.3, 11.25, Both), (5.6, 0.0, Both),
            (5.84, 8.25, Both), (6.1, 8.25, Both), (6.3, 0.0, Both)],
        &[(3.2, 0.0, Both), (3.36, 12.75, Out), (3.7, 0.0, Both), (4.22, 0.0, Both),
            (4.34, 21.75, Out), (5.15, 21.75, Both), (5.3, 11.25, Both), (5.6, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (3.9, 5.0, Both), (4.2, 5.0, Both),
            (4.3, 0.0, Both), (5.3, 0.0, Both), (5.5, -2.5, Both), (6.2, -2.5, Both),
            (6.4, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.2, Both), (0.5, -0.8, Both),
            (3.1, -0.8, Both), (3.3, -4.4, Out), (4.2, -4.4, Both), (4.3, 0.0, Both),
            (5.36, 0.0, Both), (5.48, -4.8, Out), (6.1, -4.8, Both), (6.3, -1.6, Both),
            (6.46, 0.0, Both)],
    ],
    open: &[(1.94, 1.0, Both), (2.1, 1.2, Both), (2.8, 1.2, Both), (3.26, 1.0, Both),
        (3.36, 1.35, Out), (3.8, 1.15, Both), (4.3, 1.3, Both), (5.2, 1.0, Both),
        (5.4, 1.0, Both), (5.52, 1.35, Out), (6.2, 1.35, Both), (6.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.5, Happy, Happy), (1.88, Dot, Dot), (2.86, Squeeze, Squeeze),
        (3.1, Dot, Dot), (5.24, Flat, Flat), (5.42, Dot, Dot)],
    blinks: &[0.62, 3.98, 6.22, 6.8],
    breath: &[(4.1, 1.0, Both), (4.2, 0.0, Both), (6.2, 0.0, Both), (6.6, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const ANGLE: &[Key] = &[(0.74, 0.0, Both), (0.8, 0.1, Both), (1.3, 3.2, Out), (1.36, 3.2, Both),
    (1.9, 9.5, Out), (1.94, 9.6, Both), (2.9, 27.9, Lin), (3.02, 28.35, Out)];
#[rustfmt::skip]
const GROUND: &[Key] = &[(4.22, 0.0, Both), (4.5, 0.12, In), (5.0, 0.9, Lin), (5.22, 1.0, Out)];
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -230.0, Both), (0.4, 0.0, In), (0.47, -5.0, Out), (0.54, 0.0, In),
    (6.36, 0.0, Both), (6.44, 4.0, Out), (6.68, -240.0, In)];
#[rustfmt::skip]
const MINI: &[Key] = &[(3.2, 0.0, Both), (3.36, 1.0, Over), (6.2, 1.0, Both), (6.32, 0.0, In)];
#[rustfmt::skip]
const GIANT: &[Key] = &[(5.36, -10.0, Both), (5.64, 84.0, Out), (5.74, 78.0, Both),
    (6.04, 80.0, Both), (6.26, -12.0, In)];
/// Three pushes, each one stronger.
const PUSHES: [f64; 3] = [0.74, 1.36, 1.9];

const FLOOR: f64 = 216.0;
const PLACE: f64 = 210.0;
const R: f64 = 38.0;
const SEA: [u32; 2] = [0x2F9E8F, 0x6FD0C0];
const LAND: [u32; 2] = [0xB4DC7A, 0x86B552];
const WOOD: [u32; 2] = [0x8A5C3C, 0xB98552];
const AIR: [u32; 2] = [0xB4BAC6, 0x969DAC];
const WORLD: [&str; 16] = [
    "................................",
    "....XXXXX.........XXXXXXXX......",
    "..XXXXXXX....X.XXXXXXXXXXXXX....",
    "...XXXXXX......XXXXXXXXXXXXX....",
    "....XXXX......XX.XXXXXXXXX......",
    ".....XX.......XXXX.XXXXXX.X.....",
    "......XX......XXXXX..XX.XX......",
    ".......XXX....XXXXXX..X..XX.....",
    ".......XXXX....XXXX......X.X....",
    ".......XXXXX....XXX.......XXX...",
    "........XXX.....XX.X.....XXXX...",
    "........XX......XX........XX....",
    "........X...................X...",
    "................................",
    "...XXXXXXXXXX...XXXXXXXXXXXXX...",
    "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
];
const SMALL: [&str; 5] = [
    ".AAAAAAA.",
    "AAKAAAKAA",
    ".AAAAAAA.",
    ".DDDDDDD.",
    ".D.D.D.D.",
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    for at in PUSHES {
        let hold = [
            (at - 0.16, 0.0, Both),
            (at - 0.04, 1.0, Both),
            (at + 0.12, 1.0, Both),
            (at + 0.26, 0.0, Both),
        ];
        let u = Both.at(part(t, at - 0.03, at + 0.1));
        act.touch(
            1,
            Vec2::new(PLACE - R - 2.0 + 9.0 * u, FLOOR - 64.0 + 16.0 * u),
            sample(t, &hold),
        );
    }
    let stop = [
        (2.78, 0.0, Both),
        (2.92, 1.0, Both),
        (3.1, 1.0, Both),
        (3.24, 0.0, Both),
    ];
    act.touch(
        1,
        Vec2::new(PLACE - R + 3.0, FLOOR - 56.0),
        sample(t, &stop),
    );
    let turned = sample(t, GROUND);
    if turned > 0.0 && turned < 1.0 {
        // Now it is the ground that turns, and the pet with it.
        let (sin, cos) = (-2.0 * TAU * turned).sin_cos();
        act.back = cos < 0.0;
        act.look.x += 12.0 * sin;
        act.fat = 0.8 + 0.2 * cos.abs();
        act.arm = [0.5 + 0.8 * cos.abs(); 2];
        act.shake = 1.5 * (t * 60.0).sin();
    }
    act.pose()
}

fn globe(b: &mut Brush<'_>, t: f64) {
    let foot = FLOOR + sample(t, FALL).min(0.0);
    if foot < 4.0 {
        return;
    }
    let angle = sample(t, ANGLE);
    let fast = (1.4..1.7).contains(&t) || (1.94..2.96).contains(&t);
    let jar = if fast {
        (1.4 * (t * 70.0).sin()).round()
    } else {
        0.0
    };
    let at = Vec2::new(PLACE + jar, foot - 58.0);
    b.bar(PLACE - 20.0, foot - 6.0, 40, 6, WOOD[0]);
    b.bar(PLACE - 20.0, foot - 6.0, 40, 2, WOOD[1]);
    b.bar(PLACE - 4.0, foot - 18.0, 8, 12, WOOD[0]);
    for k in 0..40 {
        // The arc it hangs in.
        let (sin, cos) = (PI * (1.04 * f64::from(k) / 39.0 - 0.5)).sin_cos();
        let x = grid(at.x + (R + 5.0) * cos);
        b.bar(x - 2.0, grid(at.y - (R + 5.0) * sin) - 2.0, 4, 4, 0xF2BC4B);
    }
    b.shape(at.x, at.y, R, 0.0, |x, up| {
        let (u, v) = (x / R, -up / R);
        if u * u + v * v >= 1.0 {
            return None;
        }
        let east = u.atan2((1.0 - u * u - v * v).sqrt()) - angle;
        let land = if fast {
            // Too fast to see more than streaks.
            let row = (R - up) as usize / 6;
            row % 3 == 1 && chance(row, (east * 2.0).rem_euclid(97.0) as usize) > 0.25
        } else {
            let row = ((v.asin() / PI + 0.5) * 16.0) as usize;
            let column = ((east / TAU).rem_euclid(1.0) * 32.0) as usize;
            WORLD[row.min(15)].as_bytes()[column % 32] == b'X'
        };
        Some(if land {
            LAND[usize::from(u - 0.3 * v > 0.55)]
        } else {
            SEA[usize::from((u + 0.4).powi(2) + (v + 0.45).powi(2) < 0.035)]
        })
    });
}

/// Somebody lives on the pole and has a globe as well.
fn small(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = sample(t, MINI);
    if size < 0.1 {
        return;
    }
    let palette = stage.palette;
    let rgb = |v: u32| v & 0xFF_FFFF;
    let colors = [
        (b'A', rgb(palette.body)),
        (b'D', rgb(palette.shadow)),
        (b'K', rgb(palette.eyes)),
    ];
    let b = &mut *stage.brush;
    let foot = FLOOR - 58.0 - R + 1.0;
    let calm = 1.0 - part(t, 3.3, 3.85);
    let x = PLACE - 13.0 + 3.0 * (t * 16.0).sin() * calm;
    let hop = 5.0 * bump(t, 5.62, 5.8);
    let art = Art::new(&SMALL, &colors).row(5.0);
    b.art(x, foot - hop, &art.size(1.7 * size, 1.7 * size));
    let push = bump(t, 4.0, 4.26);
    if push > 0.1 {
        b.bar(x + 12.0, foot - 13.0 - 4.0 * push, 12, 5, rgb(palette.body));
    }
    let own = Vec2::new(PLACE + 19.0, foot - 13.0);
    b.bar(own.x - 6.0, foot - 2.0, 12, 3, WOOD[0]);
    b.disc(own.x, own.y, 11.0 * size, SEA[0]);
    if size > 0.8 {
        let turn = if (4.1..5.15).contains(&t) {
            (t * 22.0) as i32 % 3
        } else {
            1
        };
        for i in 0..3 {
            let x = own.x - 8.0 + 5.0 * f64::from((i + turn) % 3);
            b.bar(x, own.y - 6.0 + 4.0 * f64::from(i), 6, 4, LAND[0]);
        }
    }
}

/// And somebody bigger is watching.
fn giant(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let y = sample(t, GIANT);
    if !(5.36..6.26).contains(&t) || y < 1.0 {
        return;
    }
    let palette = stage.palette;
    let rgb = |v: u32| v & 0xFF_FFFF;
    let b = &mut *stage.brush;
    b.bar(18.0, 0.0, 176, px(y), rgb(palette.body));
    b.bar(18.0, y - 14.0, 176, 14, rgb(palette.shadow));
    let high = if (5.84..5.94).contains(&t) { 6 } else { 32 };
    for x in [54.0, 140.0] {
        let top = y - 40.0 - f64::from(high / 2);
        b.bar(x, top, 18, high, rgb(palette.eyes));
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    giant(stage);
    globe(stage.brush, t);
    small(stage);
    if (4.28..5.2).contains(&t) {
        // The ground runs away under the feet.
        for k in 0..12 {
            let along = 26.0 * f64::from(k) + 760.0 * sample(t, GROUND);
            let y = FLOOR - 3.0 - 5.0 * f64::from(k % 3);
            stage
                .brush
                .bar(along % 300.0 - 10.0, y, 18, 2, AIR[k as usize % 2]);
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (0.58..2.2).contains(&t) || (2.76..3.24).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(PLACE, FLOOR, (t - 0.4) / 0.35, 42.0, 6);
    for i in 0..10 {
        // Sparks from under the hand.
        if let Some(u) = life(t, 2.92 + 0.012 * i as f64, 0.3) {
            let x = PLACE - R - 2.0 - 30.0 * u * (0.5 + chance(i, 0));
            let y = FLOOR - 58.0 + 40.0 * (chance(i, 1) - 0.5) * u + 26.0 * u * u;
            b.bar(
                x,
                y,
                if u < 0.5 { 4 } else { 2 },
                2,
                [0xF9A03A, 0xFFE07A][i % 2],
            );
        }
    }
    if (4.3..5.2).contains(&t) {
        b.kick(head.x, FLOOR, ((t - 4.3) * 3.0).fract(), 54.0, 6);
    }
    b.bang(head.x, head.y - 6.0, pop(t, 3.4, 3.9), 0xF2A93B);
}
