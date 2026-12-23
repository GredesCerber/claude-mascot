//! Scene 59, padlock and key: somebody lives in there.
use super::cast::{Act, Mood, Tracks};
use super::detective::{green, FACE};
use super::paint::{life, pop, Art, Colors, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Flat, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 59,
    pose,
    holds: |t| [false, (3.15..4.1).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(2.26, 0.0, Both), (2.56, -30.0, Out), (3.22, -30.0, Both), (3.52, 4.0, Lin),
        (4.16, 4.0, Both), (4.3, -14.0, Out), (5.36, -14.0, Both), (5.5, -24.0, Out),
        (5.68, -24.0, Both), (6.34, 0.0, Lin)],
    sq: &[(0.36, 1.0, Both), (0.42, 1.05, Both), (0.58, 0.88, Out), (0.75, 1.0, Both),
        (1.0, 1.0, Both), (1.25, 0.88, Both), (2.2, 0.86, Both), (2.27, 1.18, Out),
        (2.5, 1.0, Both), (2.58, 0.82, Out), (2.75, 1.0, Both), (3.5, 0.97, Both),
        (3.7, 0.9, Both), (4.08, 1.04, Both), (4.16, 0.95, Both), (4.26, 1.06, Out),
        (4.7, 1.0, Both), (4.8, 0.9, Both), (5.3, 0.86, Both), (5.38, 1.1, Out),
        (5.52, 0.84, Out), (5.7, 1.0, Both), (6.5, 1.0, Both)],
    lean: &[(0.8, 0.0, Both), (1.0, -0.05, Both), (1.26, 0.2, Over), (1.6, 0.22, Both),
        (2.22, 0.24, Both), (2.3, -0.24, Out), (2.6, 0.0, Over), (2.8, 0.05, Both),
        (3.05, -0.06, Both), (3.24, 0.08, Both), (3.5, 0.05, Both), (3.8, -0.05, Both),
        (4.1, 0.12, Both), (4.24, -0.12, Out), (4.6, 0.04, Both), (4.8, -0.16, Out),
        (5.3, -0.18, Both), (5.42, -0.25, Out), (5.6, 0.0, Both), (5.72, -0.03, Both),
        (6.3, -0.03, Both), (6.45, 0.0, Both)],
    up: [
        &[(0.4, 0.0, Both), (0.48, 14.25, Out), (0.7, 0.0, Both), (2.2, 0.0, Both),
            (2.28, 23.25, Out), (2.6, 0.75, Both), (4.14, 0.75, Both), (4.24, 17.25, Out),
            (4.5, 5.25, Both), (4.72, 3.75, Both), (4.82, 15.75, Out), (5.3, 11.25, Both),
            (5.6, 0.0, Both)],
        &[(0.4, 0.0, Both), (0.48, 14.25, Out), (0.7, 0.0, Both), (1.0, 0.0, Both),
            (1.25, 6.75, Both), (2.2, 6.75, Both), (2.28, 23.25, Out), (2.6, 0.75, Both),
            (2.9, -0.75, Both), (3.0, -4.5, Both), (3.2, 9.75, Over), (3.5, 9.75, Both),
            (4.2, 17.25, Both), (4.4, 9.75, Both), (4.72, 3.75, Both), (4.82, 15.75, Out),
            (5.3, 11.25, Both), (5.6, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(2.85, 1.0, Both), (2.98, 0.3, Both), (3.06, 0.3, Both), (3.2, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (1.0, 5.0, Both), (4.2, 5.0, Both),
            (5.5, 5.0, Both), (5.64, 5.0, Both), (5.76, -3.0, Both), (5.9, -3.0, Both),
            (5.98, 5.0, Both), (6.4, 5.0, Both), (6.55, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.2, Both), (0.42, 0.0, Both),
            (1.0, 0.0, Both), (1.26, 1.6, Both), (2.2, 1.6, Both), (2.3, -0.8, Both),
            (3.5, 0.0, Both), (4.14, -1.6, Both), (4.24, -3.6, Both), (4.4, 0.0, Both),
            (4.8, 0.8, Both), (5.4, 0.0, Both), (6.4, 0.0, Both)],
    ],
    open: &[(1.0, 1.0, Both), (1.3, 1.1, Both), (2.2, 1.1, Both), (2.27, 1.35, Out),
        (2.8, 1.3, Both), (3.0, 1.0, Both), (4.36, 1.0, Both), (4.5, 1.35, Out),
        (5.36, 1.3, Both), (5.5, 1.0, Both)],
    lids: [
        &[(1.2, 1.0, Both), (1.24, 0.0, Both), (2.18, 0.0, Both), (2.24, 1.0, Both)],
        &[],
    ],
    mood: &[(0.0, Dot, Dot), (3.24, Flat, Flat), (3.62, Angry, Angry), (4.14, Dot, Dot),
        (5.36, Squeeze, Squeeze), (5.5, Dot, Dot), (5.68, Flat, Flat), (6.36, Dot, Dot)],
    blinks: &[0.85, 2.9, 6.6, 6.8],
    ..Tracks::REST
};
#[rustfmt::skip]
const DROP: &[Key] = &[(0.02, -230.0, Both), (0.4, 0.0, In), (0.48, -8.0, Out), (0.56, 0.0, In)];
#[rustfmt::skip]
const SHACKLE: &[Key] = &[(4.14, 0.0, Both), (4.24, 16.0, Over), (5.36, 16.0, Both),
    (5.44, 0.0, In)];
#[rustfmt::skip]
const DOOR: &[Key] = &[(4.36, 0.0, Both), (4.6, 1.0, Over), (5.24, 1.0, Both), (5.36, 0.0, In)];
#[rustfmt::skip]
const TURN: &[Key] = &[(3.62, 0.0, Both), (3.78, 0.4, Both), (3.84, 0.25, Both), (4.1, 3.3, Both)];
#[rustfmt::skip]
const PEEK: &[Key] = &[(1.62, 0.0, Both), (1.7, 1.0, Both), (2.02, 1.0, Both),
    (2.06, 0.0, Both), (2.12, 1.0, Both), (2.16, 0.0, Both), (2.24, 1.0, Both),
    (2.96, 1.0, Both), (3.03, 0.0, Both), (5.7, 0.0, Both), (5.76, 1.0, Both),
    (5.92, 1.0, Both), (6.0, 0.0, Both)];
/// It hops away with everything in it.
const LEAVES: f64 = 6.1;

const FLOOR: f64 = 216.0;
const PLACE: f64 = 208.0;
const GOLD: [u32; 3] = [0xF2BC4B, 0xFFE59A, 0xC98F2A];
const STEEL: [u32; 3] = [0x8CA3BF, 0xE1E8F0, 0x6B7A8C];
const HOLE: u32 = 0x5A4320;
const INK: u32 = 0x1B1B1B;
const KEY: [&str; 6] = [
    "..KKKK............",
    ".KLKKKK...........",
    "KLK..KKKKKKKKKKKKK",
    "KKK..KKDDDDDDDDKDK",
    ".KKKKKK........K.K",
    "..KKKK.........K..",
];
const KEY_COLORS: Colors = &[(b'K', STEEL[0]), (b'L', STEEL[1]), (b'D', STEEL[2])];
const FURY: [&str; 5] = ["X.X.X", ".XXX.", "XXXXX", ".XXX.", "X.X.X"];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[
        (0.41, 0.56, 9.0),
        (2.26, 2.56, 18.0),
        (4.16, 4.31, 5.0),
        (5.36, 5.51, 7.0),
    ]);
    act.steps(&[(3.2, 3.54), (5.66, 6.36)]);
    let turn = sample(t, TURN);
    let hold = [
        (3.5, 0.0, Both),
        (3.6, 1.0, Both),
        (4.12, 1.0, Both),
        (4.2, 0.0, Both),
    ];
    let at = Vec2::new(
        PLACE - 10.0 + 7.0 * turn.sin(),
        FLOOR - 25.0 - 7.0 * turn.cos(),
    );
    act.touch(1, at, sample(t, &hold));
    act.pose()
}

fn lock(b: &mut Brush<'_>, t: f64) {
    let gone = (t - LEAVES).max(0.0);
    let hop = 14.0 * (gone * 11.0).sin().abs();
    let away = 110.0 * In.at(part(t, LEAVES, 6.62));
    let shiver = if (5.4..5.6).contains(&t) {
        1.5 * (t * 90.0).sin()
    } else {
        0.0
    };
    let x = PLACE + f64::from(px(away + shiver));
    let y = f64::from(px(FLOOR + sample(t, DROP).min(0.0) - hop));
    if y < 0.0 || t > 6.62 {
        return;
    }
    let top = y - 48.0;
    let open = sample(t, SHACKLE);
    for j in (0..34).step_by(2) {
        let j = f64::from(j);
        let arc = (1.0 - ((14.0 - j) / 15.0).powi(2)).max(0.0).sqrt();
        let w = if j > 14.0 {
            20.0
        } else {
            2.0 * (10.0 * arc).round()
        };
        let y = top - 26.0 + j - open;
        let thick = if j > 5.0 { 6.0 } else { w };
        let steel = if j < 26.0 { 0xA9B4C4 } else { 0x7C889B };
        b.bar(x - w, y, thick as i32, 2, steel);
        // The free end ends in the air.
        if open < 3.0 || y < top - 2.0 - open * 0.2 {
            b.bar(x + w - thick, y, thick as i32, 2, steel);
        }
    }
    if open > 8.0 {
        // The other end stays in the lock.
        b.bar(x - 20.0, top + 8.0 - open, 6, px(open - 8.0), 0x7C889B);
    }
    b.bar(x - 32.0, top, 64, 48, GOLD[0]);
    b.bar(x - 32.0, top, 64, 4, GOLD[1]);
    b.bar(x - 32.0, top, 4, 48, GOLD[1]);
    b.bar(x + 28.0, top + 4.0, 4, 44, GOLD[2]);
    b.bar(x - 32.0, y - 4.0, 64, 4, GOLD[2]);
    let door = sample(t, DOOR);
    if door > 0.05 {
        home(b, t, x, top, door);
        return;
    }
    b.bar(x - 24.0, top + 8.0, 48, 34, GOLD[2]);
    b.bar(x - 22.0, top + 10.0, 44, 30, GOLD[0]);
    let hole = top + 23.0;
    b.disc(x, hole, 11.0, HOLE);
    b.bar(x - 4.0, hole + 6.0, 8, 12, HOLE);
    // The eye behind the keyhole.
    let lid = 2 * px(6.0 * sample(t, PEEK));
    if lid > 0 && t < LEAVES {
        let look = if t < 2.5 { -1.0 } else { -2.0 };
        b.bar(x - 7.0, hole - f64::from(lid) / 2.0, 14, lid, 0xF2F6EE);
        let pupil = lid / 2 + 2;
        b.bar(x - 2.0 + look, hole - f64::from(pupil / 2), 4, pupil, INK);
    }
}

/// A lit room with a window and an angry tenant.
fn home(b: &mut Brush<'_>, t: f64, x: f64, top: f64, door: f64) {
    b.bar(x - 24.0, top + 8.0, 48, 34, 0x7A4A2C);
    b.bar(x - 22.0, top + 10.0, 44, 30, 0xFFE7B0);
    b.bar(x - 22.0, top + 34.0, 44, 6, 0xB98552);
    b.bar(x + 10.0, top + 12.0, 8, 8, 0x5C9CFA);
    b.bar(x + 13.0, top + 12.0, 2, 8, 0xFFF6E6);
    let angry = (4.72..5.2).contains(&t);
    let hop = if angry {
        3.0 * (t * 26.0).sin().abs()
    } else {
        0.0
    };
    b.art(
        x - 3.0,
        top + 25.0 - hop,
        &Art::new(&FACE, &green([0xF2F6EE, INK])),
    );
    if angry {
        let fist = top + 16.0 - 5.0 * (t * 22.0).sin().abs();
        b.bar(x + 9.0, fist, 5, 5, 0x57B560);
    }
    // The door turns on its left edge.
    let w = (48.0 * (1.0 - door * 1.1).abs()).max(4.0);
    let left = if door > 0.92 { x - 22.0 - w } else { x - 26.0 };
    let rgb = if door < 0.9 { GOLD[0] } else { GOLD[2] };
    b.bar(left, top + 8.0, px(w), 34, rgb);
}

/// The key in its hole, seen from the end.
fn bow(b: &mut Brush<'_>, x: f64, y: f64, turn: f64) {
    let (sin, cos) = (turn.sin(), turn.cos());
    let on = |r: f64| Vec2::new(x + r * sin, y + r * cos);
    b.line(on(-14.0), on(14.0), 10, STEEL[2]);
    b.disc(x, y, 10.0, STEEL[0]);
    b.line(on(-11.0), on(11.0), 4, STEEL[1]);
}

/// `hidden` px of it are still behind the back, `inside` of it, 0 to 1, is in
/// the lock.
fn key(stage: &mut Stage<'_, '_>, turn: f64, hidden: f64, inside: f64) {
    let hand = stage.palm(1);
    let rows = KEY.map(|row| &row[..18 - (12.0 * inside) as usize]);
    let art = Art::new(&rows, KEY_COLORS).col(3.0).row(3.0).size(1.3, 1.3);
    let x = hand.x + (PLACE - hand.x) * inside - hidden;
    let y = hand.y + (FLOOR - 25.0 - hand.y) * inside;
    stage.brush.art(x, y, &art.turn(turn));
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if t >= 6.0 {
        lock(stage.brush, t);
    }
    if (2.98..3.16).contains(&t) {
        // Pulled out from behind the back, the bow last.
        let hidden = sample(t, &[(2.98, 48.0, Both), (3.16, 0.0, Both)]);
        key(stage, 0.0, hidden, 0.0);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if t < 6.0 {
        lock(stage.brush, t);
    }
    if (3.16..3.6).contains(&t) {
        let turn = [(3.16, 0.0, Both), (3.24, 0.5, Both), (3.36, 0.0, Over)];
        key(stage, sample(t, &turn), 0.0, part(t, 3.46, 3.6));
        stage.arm(1);
    } else if (3.6..4.36).contains(&t) {
        bow(stage.brush, PLACE, FLOOR - 25.0, -sample(t, TURN));
        if t < 4.18 {
            stage.arm(1);
        }
    } else if (4.36..4.96).contains(&t) {
        let u = (t - 4.36) / 0.6;
        // Thrown out by the door, over the head and away.
        let y = FLOOR - 25.0 - 460.0 * u * (1.0 - u) - 40.0 * u;
        bow(stage.brush, PLACE - 230.0 * u, y, -3.3 + 9.0 * u);
    }
    let b = &mut *stage.brush;
    b.kick(PLACE, FLOOR, (t - 0.4) / 0.4, 44.0, 8);
    for from in [4.14, 5.44] {
        b.rays(Vec2::new(PLACE, FLOOR - 46.0), (t - from) / 0.28, 32.0, 7);
    }
    b.bang(head.x, head.y - 6.0, pop(t, 2.28, 2.7), ALARM);
    let size = 2.0 * pop(t, 4.7, 5.24);
    if size > 0.0 {
        let x = PLACE + 34.0 + f64::from(px((t * 50.0).sin()));
        b.art(
            x,
            146.0,
            &Art::new(&FURY, &[(b'X', 0xD8434E)]).size(size, size),
        );
    }
    for from in [5.52, 5.7] {
        if let Some(u) = life(t, from, 0.5) {
            b.drop(head.x - 38.0, head.y + 2.0 + 30.0 * u * u);
        }
    }
}
