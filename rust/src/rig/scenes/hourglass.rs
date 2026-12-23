//! Scene 18, hourglass: turned over it takes the accident back.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art, Colors, Puff, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out};
use Mood::{Angry, Dot, Happy};

pub(super) const SCENE: Scene = Scene {
    id: 18,
    pose,
    // The vase that has to move, and the frame of the hourglass.
    holds: |t| [(5.06..5.28).contains(&t), (3.15..3.54).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(0.6, 0.0, Both), (0.9, -8.0, Both), (2.62, -8.0, Both), (3.02, 14.0, Both),
        (4.62, 14.0, Both), (4.63, -8.0, Both), (4.74, -8.0, Both), (5.02, -22.0, Both),
        (5.62, -22.0, Both), (6.1, 0.0, Both)],
    sq: &[(0.3, 1.0, Both), (0.36, 0.93, Out), (0.55, 1.0, Both), (1.2, 1.0, Both),
        (1.32, 1.06, Both), (1.44, 1.0, Both), (1.82, 1.0, Both), (1.92, 1.12, Out),
        (2.15, 1.04, Both), (2.45, 0.88, Both), (2.7, 0.9, Both), (2.82, 1.06, Out),
        (3.02, 1.0, Both), (3.28, 1.06, Both), (3.5, 0.92, Both), (3.62, 1.0, Both),
        (4.62, 1.0, Both), (4.7, 1.1, Out), (4.9, 1.02, Both), (5.35, 0.96, Both),
        (5.5, 1.05, Both), (5.7, 0.97, Both), (6.0, 1.0, Both)],
    lean: &[(1.2, 0.0, Both), (1.3, 0.12, Both), (1.38, -0.14, In), (1.55, 0.0, Both),
        (1.7, -0.08, Both), (1.86, -0.16, Both), (2.1, -0.12, Both), (2.6, -0.08, Both),
        (2.84, 0.0, Both), (3.02, 0.04, Both), (3.1, 0.1, Both), (3.3, 0.02, Both),
        (3.54, 0.14, Both), (3.62, 0.04, Both), (4.62, 0.0, Both), (4.72, 0.1, Out),
        (4.95, -0.05, Both), (5.04, -0.1, Both), (5.3, -0.2, Both), (5.45, 0.0, Both),
        (6.0, 0.0, Both)],
    out: [
        &[],
        &[],
    ],
    up: [
        &[(0.62, 0.0, Both), (0.76, 15.75, Both), (0.94, 5.25, Both), (1.12, 17.25, Both),
            (1.26, 12.75, Both), (1.32, 9.75, Both), (1.38, 6.75, In), (1.6, 11.25, Both),
            (1.86, 11.25, Both), (1.92, 21.75, Out), (2.2, 3.75, Both), (2.46, -5.25, Both),
            (2.7, -3.75, Both), (3.0, 0.0, Both), (4.62, 6.75, Both), (4.7, 21.75, Out),
            (4.92, 14.25, Both), (5.04, 0.75, Both), (5.3, 0.75, Both), (5.5, 12.75, Both),
            (5.8, 0.0, Both)],
        &[(0.62, 0.0, Both), (0.76, 5.25, Both), (0.94, 15.75, Both), (1.12, 5.25, Both),
            (1.4, 12.75, Both), (1.86, 11.25, Both), (1.92, 21.75, Out), (2.2, 3.75, Both),
            (2.46, -5.25, Both), (2.7, -3.75, Both), (3.0, 8.25, Both), (3.62, 8.25, Both),
            (4.62, 15.0, Both), (4.7, 21.75, Out), (4.92, 11.25, Both), (5.3, 0.0, Both)],
    ],
    arm: [
        &[],
        &[],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.14, 4.0, Both), (0.3, 4.0, Both), (0.4, -4.0, Both),
            (0.55, 0.0, Both), (1.42, 1.5, Both), (1.5, -5.0, Out), (2.5, -5.0, Both),
            (2.68, -4.0, Both), (2.78, 5.0, Out), (3.62, 5.0, Both), (4.62, 0.0, Both),
            (4.72, -5.0, Out), (5.7, -5.0, Both), (5.9, 1.0, Both), (6.05, 4.5, Both),
            (6.3, 3.0, Both), (6.5, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.2, Both), (0.42, 0.0, Both),
            (1.5, -0.8, Both), (1.66, -0.8, Both), (1.86, 4.0, In), (2.6, 4.0, Both),
            (2.8, -0.8, Both), (4.62, 0.0, Both), (6.05, -0.8, Both), (6.36, -4.4, Both),
            (6.55, 0.0, Both)],
    ],
    open: &[(1.48, 1.0, Both), (1.54, 1.35, Out), (2.3, 1.3, Both), (2.45, 0.7, Both),
        (2.7, 0.7, Both), (2.8, 1.35, Out), (3.1, 1.0, Both), (4.62, 1.0, Both),
        (4.7, 1.35, Out), (5.1, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.66, Happy, Happy), (1.46, Dot, Dot), (3.12, Angry, Angry),
        (3.6, Dot, Dot), (4.62, Happy, Happy), (4.68, Dot, Dot), (5.36, Happy, Happy),
        (5.95, Dot, Dot)],
    blinks: &[2.4, 5.0, 6.75],
    ..Tracks::REST
};
#[rustfmt::skip]
const GLASS: &[Key] = &[(0.02, -230.0, Both), (0.38, 0.0, In), (0.45, -6.0, Out),
    (0.52, 0.0, In), (6.2, 0.0, Both), (6.27, 4.0, Out), (6.54, -240.0, In)];
#[rustfmt::skip]
const TABLE: &[Key] = &[(0.02, -230.0, Both), (0.34, 0.0, In), (0.41, -5.0, Out),
    (0.48, 0.0, In), (6.14, 0.0, Both), (6.22, 4.0, Out), (6.48, -240.0, In)];
#[rustfmt::skip]
const TURN: &[Key] = &[(3.15, 0.0, Both), (3.3, -0.11, Out), (3.56, 1.0, Both)];
/// Between these moments everything happens once more, backwards.
const REWIND: (f64, f64) = (3.62, 4.62);
const AGAIN: (f64, f64) = (3.02, 0.98);

const FLOOR: f64 = 216.0;
const PLACE: f64 = 224.0;
const VASE_X: f64 = 62.0;
const SAND: [u32; 2] = [0xF0C060, 0xFFE7A8];
const WOOD: [u32; 3] = [0x8A5C3C, 0xB98552, 0xA9784A];
const BACK: [&str; 7] = [
    "...X.....X",
    "..XX....XX",
    ".XXX...XXX",
    "XXXX..XXXX",
    ".XXX...XXX",
    "..XX....XX",
    "...X.....X",
];
const VASE: [&str; 13] = [
    "..BBBBBB..",
    "...BLBB...",
    "...BLBB...",
    "..BBLBBB..",
    ".BBLBBBBB.",
    "BBLBBBBBBB",
    "WWWWWWWWWW",
    "BWBWBWBWBW",
    "WWWWWWWWWW",
    "BBBBBBBBBD",
    ".BBBBBBBD.",
    "..BBBBBD..",
    "..DDDDDD..",
];
const BLUE: Colors = &[
    (b'B', 0x4A7FD0),
    (b'L', 0xA9CBFF),
    (b'W', 0xFFF6E6),
    (b'D', 0x345C9C),
];
const SHARDS: [&[&str]; 4] = [
    &["BB.", "BBB", ".DD"],
    &["WB", "BB"],
    &["BBBB", ".BD."],
    &[".W", "WW", "BD"],
];

/// The moment that is shown at `t`.
fn moment(t: f64) -> f64 {
    let (from, to) = REWIND;
    if (from..to).contains(&t) {
        let u = (t - from) / (to - from);
        // Soft at both ends.
        let u = u + (0.12 / PI) * -(2.0 * PI * u).sin();
        AGAIN.0 + (AGAIN.1 - AGAIN.0) * u
    } else {
        t
    }
}

fn pose(t: f64) -> Pose {
    let t = moment(t);
    let mut act = Act::at(t, &ACT);
    act.steps(&[(0.58, 0.92), (2.6, 3.04), (4.74, 5.04), (5.6, 6.12)]);
    if t < 1.3 {
        // A little dance.
        let keys = [
            (0.6, 0.0, Both),
            (0.76, 1.0, Both),
            (1.2, 1.0, Both),
            (1.32, 0.0, Both),
        ];
        let (dance, beat) = (sample(t, &keys), (t * 13.0).sin());
        act.lean += 0.12 * dance * beat;
        if t > 0.92 {
            act.feet[0] = 6.0 * dance * beat.max(0.0);
            act.feet[3] = 6.0 * dance * (-beat).max(0.0);
        }
    }
    let hit = [
        (1.24, 0.0, Both),
        (1.38, 1.0, In),
        (1.44, 1.0, Both),
        (1.62, 0.0, Both),
    ];
    act.touch(0, Vec2::new(76.0, 164.0), sample(t, &hit));
    let push = [
        (4.92, 0.0, Both),
        (5.05, 1.0, Both),
        (5.3, 1.0, Both),
        (5.44, 0.0, Both),
    ];
    act.touch(0, Vec2::new(vase_at(t) + 14.0, 166.0), sample(t, &push));
    let hold = [
        (3.03, 0.0, Both),
        (3.15, 1.0, Both),
        (3.56, 1.0, Both),
        (3.62, 0.0, Both),
    ];
    let turn = PI * sample(t, TURN);
    let frame = Vec2::new(PLACE - 24.0 - 4.0 * turn.sin(), 178.0 - 20.0 * turn.cos());
    act.touch(1, frame, sample(t, &hold));
    act.pose()
}

/// Half width of the glass, this far from its neck.
fn bulb(d: f64) -> f64 {
    grid(3.0 + 17.0 * (d / 22.0).min(1.0).powf(0.8))
}

/// `up` from the middle; `top` is the share of sand over the neck. `slid`, 0 to
/// 1, is how far the sand has come to the other end of its bulb, turned over.
fn cell(x: f64, up: f64, top: f64, slid: f64, stream: Option<f64>) -> Option<u32> {
    let (side, d) = (x.abs(), up.abs());
    if (27.0..35.0).contains(&d) && side < 26.0 {
        return Some(WOOD[usize::from((up > 0.0 && d >= 33.0) || (up < 0.0 && d < 29.0))]);
    }
    if d >= 27.0 {
        return None;
    }
    if (20.0..24.0).contains(&side) {
        return Some(WOOD[2]);
    }
    let half = bulb(d);
    let row = (d / 2.0).floor() * 2.0;
    if side < half - 2.0 {
        if up > 0.0 {
            let low = slid * (27.0 - 22.0 * 0.45);
            let high = 22.0 * top + slid * (27.0 - 22.0 * top);
            if row >= low && row < high {
                return Some(SAND[usize::from(row + 2.0 >= high)]);
            }
        } else {
            let from = (27.0 - 22.0 * (1.25 - top)) * (1.0 - slid);
            let to = 27.0 - 9.4 * slid;
            let heap = grid((row - from) * 1.6) + 2.0 + 20.0 * slid;
            if row >= from && row < to && side < heap {
                return Some(SAND[0]);
            }
            if let Some(phase) = stream {
                if side < 1.0 {
                    let grain = (row / 2.0 - phase).floor().rem_euclid(3.0);
                    return Some(SAND[usize::from(grain < 1.0)]);
                }
            }
        }
        return Some(0xE3EEF5);
    }
    (side < half).then_some(0x9FB4CC)
}

fn hourglass(b: &mut Brush<'_>, t: f64) {
    let foot = FLOOR + sample(t, GLASS).min(0.0);
    if foot < 4.0 {
        return;
    }
    let turned = t >= 3.56;
    let turn = if turned { 0.0 } else { PI * sample(t, TURN) };
    let rewinds = (REWIND.0..REWIND.1).contains(&t);
    let top = if turned {
        sample(
            t,
            &[
                (REWIND.0, 0.8, Both),
                (REWIND.1, 0.95, Lin),
                (6.2, 0.7, Lin),
            ],
        )
    } else {
        1.0 - 0.55 * part(t, 0.5, 3.15)
    };
    let slid = if turned {
        0.0
    } else {
        Both.at(part(t, 3.42, 3.56))
    };
    // It rolls over its corners.
    let high = 35.0 * turn.cos().abs() + 26.0 * turn.sin().abs();
    let flows = (0.5..6.2).contains(&t) && !(3.2..3.6).contains(&t);
    let stream = flows.then_some(if rewinds { -30.0 * t } else { 25.0 * t });
    b.shape(PLACE, foot - high, 44.0, turn, |x, up| {
        cell(x, up, top, slid, stream)
    });
    if rewinds {
        let size = pop(t, REWIND.0, REWIND.1);
        let art = Art::new(&BACK, &[(b'X', 0x5C9CFA)]).sign();
        let art = art.size(size, size);
        b.art(PLACE + 2.0 * (t * 25.0).sin(), foot - 84.0, &art);
    }
}

/// Where the vase stands on the table. It is pulled away from the edge.
fn vase_at(t: f64) -> f64 {
    sample(t, &[(5.06, VASE_X, Both), (5.3, VASE_X + 5.0, Both)])
}

fn vase(b: &mut Brush<'_>, t: f64, down: f64) {
    let table = FLOOR - 40.0 + down;
    let art = Art::new(&VASE, BLUE).size(1.2, 1.2);
    if !(1.38..REWIND.1).contains(&t) {
        b.art(vase_at(t), table, &art.row(13.0));
    } else if t < 1.86 {
        // Rocks on the edge, then goes over it.
        let rock = [
            (1.38, 0.0, Both),
            (1.46, 0.3, Out),
            (1.56, -0.1, Both),
            (1.66, 0.55, Both),
            (1.86, 1.8, In),
        ];
        let u = part(t, 1.6, 1.86);
        let y = table - 14.0 * (1.0 - u) + 28.0 * u * u;
        b.art(VASE_X - 24.0 * u, y, &art.row(7.0).turn(sample(t, &rock)));
    } else {
        let u = ((t - 1.86) / 0.36).min(1.0);
        for i in 0..12 {
            let angle = PI * (i as f64 + 0.5) / 12.0;
            // They fly apart from where they were in the vase.
            let far = 12.0 + (8.0 + 26.0 * chance(i, 0)) * u;
            let x = VASE_X - 24.0 + far * angle.cos() * 1.2;
            let whole = 14.0 * chance(i, 3) * (1.0 - u).powi(2);
            let high = whole + (14.0 + 34.0 * chance(i, 2)) * 3.2 * u * (1.0 - u) * angle.sin();
            let art = Art::new(SHARDS[i % 4], BLUE).size(1.2, 1.2);
            b.art(x.max(18.0), FLOOR - 5.0 - high, &art);
        }
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let b = &mut *stage.brush;
    let down = sample(t, TABLE).min(0.0);
    let y = FLOOR - 40.0 + down;
    if y > -36.0 {
        b.bar(VASE_X - 20.0, y, 40, 6, WOOD[1]);
        b.bar(VASE_X - 20.0, y + 4.0, 40, 2, WOOD[0]);
        for x in [-16.0, 12.0] {
            b.bar(VASE_X + x, y + 6.0, 4, 34, WOOD[0]);
        }
        vase(b, moment(t), down);
    }
    hourglass(b, t);
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (3.03..REWIND.0).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(VASE_X, FLOOR, (t - 0.34) / 0.35, 30.0, 5);
    b.kick(PLACE, FLOOR, (t - 0.38) / 0.35, 36.0, 6);
    let seen = moment(t);
    b.bang(head.x, head.y - 6.0, pop(seen, 1.9, 2.3), ALARM);
    let splash = Puff {
        r: 8.0,
        n: 5,
        rise: 4.0,
        colors: [0xA9CBFF, 0x8FB8F4, 0xD5E6FF],
        ..Puff::SMOKE
    };
    b.puff(VASE_X - 22.0, FLOOR - 12.0, (seen - 1.86) / 0.3, &splash);
    for (from, x) in [(5.4, 42.0), (5.6, 66.0)] {
        if let Some(u) = life(t, from, 0.5) {
            b.star(x, 134.0 - 16.0 * u, if u < 0.7 { 2 } else { 1 }, 0xF2BC4B);
        }
    }
}
