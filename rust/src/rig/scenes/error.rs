//! Scene 64, error window: its only button does not want to be pressed.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{fan, life, pop, Art, QUESTION};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Lin, Out, Out3, Over};
use Mood::{Angry, Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 64,
    pose,
    holds: |t| [false, (1.1..1.16).contains(&t)],
    hides: |t| [false, SLAP.0 <= t && t < SLAP.1],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.6,
    x: &[(0.7, 0.0, Both), (0.96, 8.0, Both), (1.5, 8.0, Both), (1.64, 16.0, Both),
        (2.0, 26.0, Lin), (2.62, 26.0, Both), (3.12, -8.0, Both), (3.2, -8.0, Both),
        (3.42, -30.0, Lin), (5.62, -30.0, Both), (6.2, 0.0, Lin)],
    sq: &[(0.32, 1.0, Both), (0.38, 0.94, Out), (0.6, 1.0, Both), (0.96, 0.95, Both),
        (1.14, 1.04, Both), (1.3, 1.0, Both), (1.6, 0.78, Both), (1.72, 1.14, Out),
        (1.96, 1.0, Both), (2.04, 0.86, Out), (2.2, 1.0, Both), (3.0, 1.0, Both),
        (3.18, 0.8, Both), (3.26, 1.1, Out), (3.42, 1.0, Both), (3.48, 0.72, Out),
        (3.68, 0.98, Both), (3.74, 0.86, Out), (3.9, 1.0, Both), (4.6, 1.02, Both),
        (4.86, 1.02, Both), (4.92, 0.7, In), (5.08, 0.84, Both), (5.3, 0.84, Both),
        (5.42, 1.08, Out), (5.6, 1.0, Both), (5.66, 0.9, Out), (5.8, 1.0, Both)],
    lean: &[(0.7, 0.0, Both), (0.96, -0.05, Both), (1.14, 0.12, In), (1.36, 0.0, Both),
        (1.7, 0.14, Both), (2.0, 0.16, Both), (2.2, 0.0, Both), (2.46, 0.06, Both),
        (2.6, 0.0, Both), (2.8, -0.14, Both), (3.16, -0.16, Both), (3.4, -0.05, Both),
        (3.56, 0.0, Both), (3.82, -0.1, Both), (4.02, 0.1, Both), (4.24, 0.0, Both),
        (5.2, 0.0, Both)],
    up: [
        &[(1.62, 0.0, Both), (1.78, 15.75, Out), (2.1, 0.0, Both), (3.16, 11.25, Both),
            (3.3, 21.75, Out), (3.42, -5.25, In), (3.7, 0.0, Both), (3.8, 9.75, Both),
            (4.2, 9.75, Both), (4.3, 0.0, Both), (5.36, -2.25, Both), (5.44, 23.25, Out),
            (5.7, 0.0, Both)],
        &[(0.7, 0.0, Both), (0.96, -3.75, Both), (1.14, 8.25, In), (1.4, 5.25, Both),
            (1.62, -2.25, Both), (1.78, 32.25, Out), (1.92, 20.25, In), (2.1, 0.0, Both),
            (3.2, 12.75, Both), (3.42, 15.75, Both), (3.5, -0.75, Out), (3.9, 0.0, Both),
            (3.98, 9.75, Both), (4.2, 9.75, Both), (4.3, 0.0, Both), (4.5, 0.0, Both),
            (4.62, 23.25, Both), (5.12, 23.25, Both), (5.22, 0.0, Both), (5.36, -2.25, Both),
            (5.44, 23.25, Out), (5.7, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (1.3, 5.0, Both), (2.2, 5.0, Both),
            (2.6, 4.5, Both), (2.96, -5.0, Lin), (3.5, -5.0, Both), (3.72, 0.0, Both),
            (3.8, -5.5, Out), (3.94, -5.5, Both), (4.0, 5.5, Out), (4.2, 5.5, Both),
            (4.3, 0.0, Both), (5.1, 0.0, Both), (5.2, 5.0, Out), (5.5, 5.0, Both),
            (5.7, 1.5, Both), (6.2, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.2, Both), (0.42, -0.8, Both),
            (1.1, 0.0, Both), (1.3, -4.0, Both), (1.6, -4.0, Both), (1.9, -4.8, Both),
            (2.4, -3.6, Both), (2.96, 3.2, Both), (3.5, 3.2, Both), (3.72, 0.0, Both),
            (4.3, 0.0, Both), (4.42, -4.8, Over), (4.8, -4.8, Both), (4.92, 0.0, Both),
            (5.2, -2.4, Both), (5.5, -1.6, Both), (5.7, 0.0, Both)],
    ],
    open: &[(1.14, 1.0, Both), (1.24, 1.35, Out), (1.5, 1.0, Both), (2.06, 1.0, Both),
        (2.14, 1.35, Out), (2.5, 1.2, Both), (3.0, 1.0, Both), (3.7, 1.0, Both),
        (3.76, 1.25, Out), (4.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.54, Angry, Angry), (2.04, Dot, Dot), (3.02, Angry, Angry),
        (3.42, Squeeze, Squeeze), (3.56, Dot, Dot), (4.52, Angry, Angry),
        (4.88, Squeeze, Squeeze), (5.1, Dot, Dot), (5.36, Happy, Happy), (5.8, Dot, Dot)],
    blinks: &[0.76, 2.4, 4.28, 6.35],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -210.0, Both), (0.36, 6.0, In), (0.44, -5.0, Out),
    (0.54, 0.0, Both)];
#[rustfmt::skip]
const WIDTH: &[Key] = &[(5.02, 1.0, Both), (5.1, 1.12, Out), (5.26, 0.0, In)];
#[rustfmt::skip]
const RUN_X: &[Key] = &[(1.14, 214.0, Both), (1.3, 232.0, Out), (1.86, 232.0, Both),
    (1.98, 214.0, Both), (2.1, 188.0, Both), (2.6, 188.0, Both), (2.98, 84.0, Both),
    (3.42, 84.0, Both)];
#[rustfmt::skip]
const RUN_Y: &[Key] = &[(1.14, 150.0, Both), (1.3, 113.0, Out3), (1.86, 113.0, Both),
    (1.98, 68.0, Both), (2.1, 74.0, In), (2.6, 74.0, Both), (2.72, 60.0, Out),
    (2.98, 207.0, In), (3.42, 207.0, Both)];
/// The first touch, the jump past it, the landing on it.
const TOUCHED: f64 = 1.14;
const KICKED: f64 = 3.42;
const ON_HEAD: f64 = 3.72;
const PRESSED: f64 = 4.9;
const DONE: f64 = 5.06;

const FLOOR: f64 = 216.0;
const CARD: Vec2 = Vec2 { x: 214.0, y: 122.0 };
const RED: [u32; 3] = [0xE5405E, 0xF58AA0, 0xB2324A];
const CROSS: [&str; 5] = ["X...X", ".X.X.", "..X..", ".X.X.", "X...X"];
const CLOSE: [&str; 4] = ["X..X", ".XX.", ".XX.", "X..X"];
const WHITE: [(u8, u32); 1] = [(b'X', 0xFFFFFF)];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[(0.68, 0.98), (1.48, 1.66), (2.6, 3.16), (5.6, 6.22)]);
    act.hop(&[
        (1.66, 2.0, 20.0),
        (KICKED - 0.22, KICKED, 13.0),
        (5.36, 5.6, 9.0),
    ]);
    let push = [
        (0.96, 0.0, Both),
        (1.1, 0.8, In),
        (TOUCHED, 1.0, Both),
        (1.34, 1.0, Both),
        (1.5, 0.0, Both),
    ];
    act.touch(1, Vec2::new(200.0, 153.0), sample(t, &push));
    act.pose()
}

fn swing(t: f64) -> f64 {
    sample(t, FALL) + 1.5 * (t * 2.6).sin()
}

fn card(b: &mut Brush<'_>, t: f64) {
    let (k, y) = (sample(t, WIDTH), CARD.y + swing(t));
    if k < 0.06 || y < -60.0 {
        return;
    }
    let jar = if (0.36..0.6).contains(&t) {
        (3.0 * (t * 70.0).sin()).round()
    } else {
        0.0
    };
    let (w, h) = (2 * px(49.0 * k), 2 * px(39.0 * k));
    let x = CARD.x + jar - f64::from(w / 2);
    let y = (y - f64::from(h / 2)).round();
    b.bar(x, y, w, h, 0x8CA3BF);
    b.bar(x + 2.0, y + 2.0, w - 4, h - 4, 0xFFF8EE);
    if h > 24 {
        b.bar(x, y, w, 14, RED[0]);
        b.bar(x, y, w, 2, RED[1]);
        b.art(x + f64::from(w) - 9.0, y + 8.0, &Art::new(&CLOSE, &WHITE));
    }
    if k > 0.95 {
        b.disc(x + 20.0, y + 32.0, 11.0, RED[0]);
        b.art(x + 20.0, y + 32.0, &Art::new(&CROSS, &WHITE));
        for (i, long) in [50, 40, 46].into_iter().enumerate() {
            b.bar(x + 38.0, y + 24.0 + 8.0 * i as f64, long, 4, 0xC3CEDC);
        }
        // The empty place of the button.
        b.bar(CARD.x - 19.0 + jar, y + 58.0, 38, 17, 0xDDE3EC);
    }
}

/// Alive as soon as somebody touches it.
fn button(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if !(0.0..DONE).contains(&t) {
        return;
    }
    let flight = part(t, KICKED, ON_HEAD);
    let at = if t < TOUCHED {
        Vec2::new(CARD.x, CARD.y + 28.0 + swing(t))
    } else if t < KICKED {
        Vec2::new(sample(t, RUN_X), sample(t, RUN_Y))
    } else {
        let high = 160.0 * flight * (1.0 - flight);
        Vec2::new(
            84.0 + (head.x - 84.0) * flight,
            207.0 + (head.y - 7.0 - 207.0) * flight - high - 4.0 * bump(t, ON_HEAD, 3.86),
        )
    };
    let (x, y) = (at.x.round(), at.y.round());
    if y < -20.0 {
        return;
    }
    let press = sample(t, &[(PRESSED - 0.02, 0.0, Both), (PRESSED, 7.0, Lin)]);
    let b = &mut *stage.brush;
    let climbs = (TOUCHED..1.86).contains(&t);
    let runs = (2.1..2.6).contains(&t) || (2.98..KICKED).contains(&t);
    if climbs || runs || (1.86..2.98).contains(&t) {
        for side in [-1.0, 1.0] {
            let step = (3.0 * (t * 50.0 + side).sin()).round();
            b.bar(x + 8.0 * side - 2.0 + step, y + 5.0, 4, 4, RED[2]);
        }
    }
    b.bar(x - 18.0, y - 9.0 + press, 36, 16 - px(press), RED[2]);
    b.bar(x - 18.0, y - 9.0 + press, 36, 13 - px(press * 0.6), RED[0]);
    b.bar(x - 18.0, y - 9.0 + press, 36, 2, RED[1]);
    if t < TOUCHED {
        b.bar(x - 8.0, y - 4.0, 16, 4, 0xFFFFFF);
        return;
    }
    // Where the lettering was it has eyes now.
    let shut = [1.7, 2.34, 4.1]
        .iter()
        .any(|&at| life(t, at, 0.1).is_some());
    let shut = shut || press > 0.0 || flight > 0.0 && flight < 1.0;
    let look = match t {
        _ if t < 2.1 => Vec2::new(-1.0, 1.0),
        _ if t < 2.6 => Vec2::new(if t < 2.36 { -1.0 } else { 1.0 }, 1.0),
        _ if t < KICKED => Vec2::new(1.0, -1.0),
        _ if t > 4.6 => Vec2::new(1.0, -1.0),
        _ => Vec2::new(if t < 4.0 { -1.0 } else { 1.0 }, 0.0),
    };
    for side in [-7.0, 7.0] {
        if shut {
            b.bar(x + side - 3.0, y - 3.0 + press * 0.6, 6, 2, 0xFFFFFF);
        } else {
            b.bar(x + side - 3.0, y - 6.0, 6, 8, 0xFFFFFF);
            let (dx, dy) = (look.x - 1.0, look.y - 1.0);
            b.bar(x + side + dx, y - 2.0 + dy - 1.0, 3, 4, 0x211A1C);
        }
    }
}

const SLAP: (f64, f64) = (4.6, 5.14);

/// The hand comes down on the head from above, where the rig does not reach.
fn slap(stage: &mut Stage<'_, '_>) {
    let (t, head, hand) = (stage.t, stage.head(), stage.palm(1));
    if !(SLAP.0..SLAP.1).contains(&t) {
        return;
    }
    let down = head.y - 16.0;
    let y = sample(
        t,
        &[
            (4.6, hand.y, Both),
            (4.78, head.y - 34.0, Out),
            (4.82, head.y - 34.0, Both),
            (PRESSED, down + 6.0, In),
            (DONE - 0.02, down + 6.0, Both),
            (5.14, hand.y, Both),
        ],
    );
    let x = sample(
        t,
        &[
            (4.6, hand.x, Both),
            (4.78, head.x + 12.0, Out),
            (DONE - 0.02, head.x + 12.0, Both),
            (5.14, hand.x, Both),
        ],
    );
    let edge = f64::from(stage.body.right());
    let rgb = stage.palette.body & 0xFF_FFFF;
    let long = px(hand.y + 5.0 - y).max(8);
    let b = &mut *stage.brush;
    b.bar(edge, y - 5.0, 10, long, rgb);
    b.bar(x - 6.0, y - 5.0, px(edge + 10.0 - x + 6.0), 10, rgb);
}

/// The button is in front of the pet. Kicked, it goes up behind its back and
/// comes out over the head.
fn ahead(t: f64) -> bool {
    t >= 2.6 && !(KICKED..KICKED + 0.13).contains(&t)
}

fn behind(stage: &mut Stage<'_, '_>) {
    card(stage.brush, stage.t);
    if !ahead(stage.t) {
        button(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if ahead(t) {
        button(stage);
    }
    if let Some(u) = life(t, TOUCHED, 0.25) {
        for k in 0..5 {
            let (sin, cos) = (2.0 * fan(k, 5)).sin_cos();
            let ray = |r: f64| Vec2::new(212.0 + r * cos, 152.0 - r * sin);
            let (from, to) = (ray(12.0 + 8.0 * u), ray(17.0 + 8.0 * u));
            stage.brush.line(from, to, 2, 0x9FAABC);
        }
    }
    if (0.98..1.5).contains(&t) {
        stage.arm(1);
    }
    slap(stage);
    let b = &mut *stage.brush;
    b.kick(84.0, FLOOR, (t - KICKED) / 0.3, 40.0, 6);
    if (DONE..5.2).contains(&t) {
        b.burst(
            head.x,
            head.y - 7.0,
            16.0,
            8.0,
            [0x4DB56A, 0x9BE08F, 0xFFFFFF],
        );
    }
    if let Some(u) = life(t, 5.12, 0.5) {
        // Bits of the window.
        let far = Out.at(u);
        for i in 0..12 {
            let (sin, cos) = (TAU * i as f64 / 12.0).sin_cos();
            let far = far * (0.4 + 0.9 * chance(i, 5));
            let x = CARD.x + (18.0 + 32.0 * far) * cos;
            let y = CARD.y + (16.0 + 36.0 * far) * sin + 34.0 * u * u;
            let (w, h) = if u < 0.5 { (6, 4) } else { (4, 2) };
            b.bar(x, y, w, h, [RED[0], 0xE9DFD0, 0x8CA3BF][i % 3]);
        }
    }
    let size = pop(t, 3.94, 4.4);
    let ask = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]).sign();
    b.art(head.x + 44.0, head.y - 8.0, &ask.size(size, size));
}
