//! Scene 8, video game: jumps together with the hero on the screen, and the
//! third time jumps alone, because it forgot to press the button.
use super::cast::{Act, Mood, Tracks};
use super::paint::{Art, Colors, ALARM, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Angry, Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 8,
    pose,
    holds: |t| [(1.0..5.6).contains(&t), (1.0..4.8).contains(&t)],
    behind,
    mid: |stage| {
        if (OUT..IN).contains(&stage.t) {
            pad(stage);
        }
    },
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.24, 0.0, Both), (0.52, -40.0, Out), (6.06, -40.0, Both), (6.34, 0.0, Lin)],
    sq: &[(0.1, 1.0, Both), (0.24, 0.84, Both), (0.32, 1.1, Out), (0.52, 1.0, Both),
        (0.57, 0.84, Out), (0.75, 1.02, Both), (0.9, 1.0, Both), (1.4, 1.0, Both),
        (1.58, 0.86, Both), (1.7, 1.08, Out), (2.0, 1.0, Both), (2.08, 0.84, Out),
        (2.22, 0.97, Both), (2.37, 0.8, Both), (2.48, 1.12, Out), (2.8, 1.0, Both),
        (2.9, 0.82, Out), (3.05, 0.9, Both), (3.25, 0.68, Both), (3.38, 1.16, Out),
        (3.76, 1.0, Both), (3.84, 0.76, Out), (4.0, 1.06, Over), (4.2, 1.04, Both),
        (4.32, 1.08, Both), (4.5, 0.98, Both), (4.84, 1.0, Both), (4.96, 0.93, Both),
        (5.1, 1.0, Both), (5.4, 1.02, Both), (5.62, 0.9, Both), (5.9, 0.96, Both),
        (6.05, 0.86, Both), (6.14, 1.08, Out), (6.34, 1.0, Both), (6.4, 0.86, Out),
        (6.55, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.34, -0.12, Both), (0.6, 0.0, Both), (1.3, 0.04, Both),
        (1.6, -0.04, Both), (1.85, 0.13, Both), (2.1, 0.02, Both), (2.38, -0.06, Both),
        (2.64, 0.15, Both), (2.92, 0.05, Both), (3.24, -0.1, Both), (3.5, 0.2, Both),
        (3.82, 0.0, Both), (4.05, 0.0, Both), (4.3, 0.1, Both), (4.45, 0.03, Both),
        (4.75, 0.06, Both), (5.1, 0.02, Both), (5.55, 0.0, Both), (6.1, 0.1, Both),
        (6.36, 0.0, Both)],
    spread: &[(2.95, 0.0, Both), (3.2, 5.0, Both), (3.28, 5.0, Both), (3.36, 0.0, Both)],
    up: [
        &[(0.24, 0.0, Both), (0.36, 15.75, Out), (0.6, 0.0, Both), (0.95, -10.35, Both),
            (1.6, -10.35, Both), (1.7, -8.0, Both), (2.0, -10.35, Both), (2.4, -10.35, Both),
            (2.5, -7.5, Both), (2.86, -10.35, Both), (3.28, -10.35, Both), (3.42, -7.5, Out),
            (3.8, -10.35, Both), (5.6, -10.35, Both), (5.8, 0.0, Both)],
        &[(0.24, 0.0, Both), (0.36, 15.75, Out), (0.6, -10.0, Both), (0.95, -10.35, Both),
            (1.6, -10.35, Both), (1.7, -8.0, Both), (2.0, -10.35, Both), (2.4, -10.35, Both),
            (2.5, -7.5, Both), (2.86, -10.35, Both), (3.28, -10.35, Both), (3.42, -7.5, Out),
            (3.8, -10.35, Both), (4.82, -10.35, Both), (4.92, -0.75, Both), (5.0, -10.5, In),
            (5.2, -10.35, Both), (5.98, -10.35, Both), (6.1, 11.25, Out),
            (6.36, 0.0, Both)],
    ],
    over: [
        &[(0.76, 0.0, Both), (0.92, 14.0, Both), (5.62, 14.0, Both), (5.76, 0.0, Both)],
        &[(0.8, 0.0, Both), (0.95, 14.0, Both), (5.64, 14.0, Both), (5.8, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.54, 1.0, Both), (0.62, 0.3, Both), (0.76, 1.0, Both), (5.84, 1.0, Both),
            (5.96, 0.3, Both), (5.98, 0.3, Both), (6.1, 1.0, Both)],
    ],
    look: [
        &[(0.06, 0.0, Both), (0.2, 4.5, Both), (0.4, 5.0, Both), (3.8, 5.0, Both),
            (4.04, 2.5, Both), (4.18, 5.0, Out), (4.46, 5.0, Both), (4.56, 0.0, Both),
            (4.8, 0.0, Both), (4.9, 1.0, Both), (5.02, 5.0, Out), (5.6, 5.0, Both),
            (5.75, 2.5, Both), (6.1, 4.0, Both), (6.45, 0.0, Both)],
        &[(0.0, 0.0, Both), (0.08, -4.8, Both), (0.24, -4.8, Both), (0.44, 0.0, Both),
            (1.1, -1.2, Both), (3.3, -1.2, Both), (3.84, 0.0, Both), (4.46, -1.2, Both),
            (4.56, 3.0, Both), (4.88, 3.0, Both), (5.02, -0.8, Both), (5.6, 0.0, Both),
            (6.1, -3.2, Both), (6.32, -4.8, Both), (6.5, 0.0, Both)],
    ],
    open: &[(1.02, 1.0, Both), (1.1, 1.25, Both), (1.4, 1.1, Both), (4.12, 1.0, Both),
        (4.2, 1.35, Out), (4.5, 1.3, Both), (4.58, 1.0, Both), (5.3, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.98, Angry, Angry), (3.3, Squeeze, Squeeze),
        (3.84, Happy, Happy), (4.12, Dot, Dot), (5.36, Flat, Flat), (6.02, Dot, Dot)],
    blinks: &[0.78, 4.7, 5.62, 6.7],
    breath: &[(2.9, 1.0, Both), (3.0, 0.0, Both), (4.0, 0.0, Both), (5.2, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const FALL: &[Key] = &[(0.02, -230.0, Both), (0.44, 0.0, In), (0.52, -8.0, Out), (0.6, 0.0, In),
    (5.98, 0.0, Both), (6.08, 4.0, Out), (6.36, -230.0, In)];
#[rustfmt::skip]
const DRAWN: &[Key] = &[(0.6, 0.0, Both), (0.78, 1.0, Both), (5.83, 1.0, Both), (5.98, 0.0, Both)];
#[rustfmt::skip]
const HELD: &[Key] = &[(OUT, 0.0, Both), (0.95, 1.0, Both), (5.64, 1.0, Both), (IN, 0.0, Both)];
/// Beside the body the pad comes from behind it to the front, and goes back.
const OUT: f64 = 0.79;
const IN: f64 = 5.82;
#[rustfmt::skip]
const POWER: &[Key] = &[(1.0, 0.0, Both), (1.12, 1.0, Out), (5.72, 1.0, Both), (5.84, 0.0, Both)];
/// Jumps of the hero: long enough to clear the box under it.
const HOPS: [(f64, f64, f64); 2] = [(1.53, 2.13, 17.5), (2.3, 2.96, 24.5)];
const BOXES: [(f64, f64); 3] = [(1.83, 8.0), (2.63, 14.0), (LOST, 22.0)];
/// The hero runs into the third box.
const LOST: f64 = 3.5;
/// Screen pixels a second.
const RUN: f64 = 44.0;

const FLOOR: f64 = 216.0;
const TV: f64 = 214.0;
const CASE: u32 = 0x8390A6;
const CASE_LIGHT: u32 = 0xB3BECE;
const CASE_DARK: u32 = 0x5D6A80;
const PAD: [&str; 10] = [
    "..XXXXXX.....XXXXXX..",
    ".XLLLLLLXXXXXLLLLLLX.",
    "XLLLWLLLLLLLLLLRLLLLX",
    "XLLWWWLLLXLXLLLLLGLLX",
    "XLLLWLLLLLLLLLLGLLLLX",
    "XLLLLLLLXXXXXLLLLLLLX",
    "XLLLLLLX.....XLLLLLLX",
    "XLLLLLX.......XLLLLLX",
    "XLLLLX.........XLLLLX",
    ".XXXX...........XXXX.",
];
const BUTTONS: Colors = &[
    (b'X', CASE_DARK),
    (b'L', 0x8F9DB4),
    (b'W', 0xF3EDE4),
    (b'R', ALARM),
    (b'G', 0xF2BC4B),
];
const HERO: [&str; 5] = ["AAAAAAA", "AKAAAKA", "AAAAAAA", "DDDDDDD", "D.D.D.D"];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[
        (0.24, 0.52, 12.0),
        (1.62, 2.04, 11.0),
        (2.4, 2.86, 17.0),
        (3.26, 3.8, 30.0),
        (6.08, 6.34, 10.0),
    ]);
    act.tuck = 1.0;
    if (3.02..3.24).contains(&t) {
        act.shake = 0.9 * (t * 75.0).sin();
    }
    // The hands stay at the pad when a squeezed body gets wider.
    let wider = f64::from(Body::of(&act.pose()).width - 60) / 2.0;
    for over in act.over.iter_mut().filter(|over| **over > 1.0) {
        *over += wider;
    }
    act.pose()
}

/// The part of the picture inside the screen.
struct Screen {
    x: f64,
    y: f64,
}

impl Screen {
    const W: f64 = 80.0;
    const H: f64 = 54.0;

    /// A rectangle in screen coordinates, cut by its frame.
    fn bar(&self, b: &mut Brush<'_>, x: f64, y: f64, (w, h): (f64, f64), rgb: u32) {
        let (x, end) = (f64::from(px(x)), f64::from(px(x + w)));
        let (x, end) = (x.max(0.0), end.min(Self::W));
        b.bar(self.x + x, self.y + y, (end - x) as i32, h as i32, rgb);
    }
}

fn television(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let y = FLOOR + f64::from(px(sample(t, FALL).min(0.0)));
    if y < 10.0 {
        return;
    }
    let body = [stage.palette.body, stage.palette.shadow].map(|color| color & 0xFF_FFFF);
    let b = &mut *stage.brush;
    b.bar(TV - 26.0, y - 4.0, 52, 4, CASE_DARK);
    b.bar(TV - 6.0, y - 12.0, 12, 8, CASE_DARK);
    let (x, y) = (TV - 46.0, y - 82.0);
    b.bar(x, y, 92, 70, CASE);
    b.bar(x, y, 92, 4, CASE_LIGHT);
    b.bar(x, y + 66.0, 92, 4, CASE_DARK);
    let s = Screen {
        x: x + 6.0,
        y: y + 8.0,
    };
    s.bar(b, 0.0, 0.0, (Screen::W, Screen::H), 0x22304A);
    let on = sample(t, POWER);
    if on <= 0.0 {
        return;
    }
    if on < 1.0 {
        // The picture opens from a line and shuts to one.
        let h = f64::from(px(Screen::H * on / 4.0) * 4 + 2).min(Screen::H);
        s.bar(b, 0.0, (Screen::H - h) / 2.0, (Screen::W, h), 0xDDF3F7);
        return;
    }
    let lost = t > LOST;
    let flash = (LOST..3.86).contains(&t) && ((t - LOST) * 14.0) as i32 % 2 == 0;
    let (sky, cloud, ground) = if flash {
        (0x7A2740, 0x9A4058, ALARM)
    } else if lost {
        (0x3A3550, 0x55506E, 0x8A7F96)
    } else {
        (0x2B4A78, 0x4A6EA4, 0x57B560)
    };
    let way = t.min(LOST) * RUN;
    let floor = Screen::H - 8.0;
    s.bar(b, 0.0, 0.0, (Screen::W, Screen::H), sky);
    for k in 0..5 {
        let x = (27.0 * f64::from(k) - way * 0.3).rem_euclid(Screen::W + 20.0) - 14.0;
        s.bar(b, x, 8.0 + 7.0 * f64::from(k % 3), (12.0, 2.0), cloud);
    }
    s.bar(b, 0.0, floor, (Screen::W, 8.0), ground);
    for k in 0..9 {
        let x = (12.0 * f64::from(k) - way).rem_euclid(Screen::W + 12.0) - 8.0;
        s.bar(b, x, floor + 2.0, (4.0, 2.0), sky);
    }
    for (at, h) in BOXES {
        let x = 24.0 + at * RUN - way - 5.0;
        s.bar(b, x, floor - h, (10.0, h), 0xF2BC4B);
        s.bar(b, x, floor - h, (10.0, 2.0), 0xFFF3C4);
    }
    let colors = [(b'A', body[0]), (b'K', 0x1B1B1B), (b'D', body[1])];
    let hero = Art::new(&HERO, &colors);
    let (x, y) = (s.x + 17.0, s.y + floor - 5.0);
    if lost {
        // Head over heels, and one late little jump.
        let v = part(t, LOST, LOST + 0.5);
        let up = 62.0 * v * (1.0 - v) + 10.0 * bump(t, 5.02, 5.28);
        b.art(x - 6.0 * v, y - up, &hero.turn(PI * Ease::Out.at(v)));
    } else {
        let up: f64 = HOPS.iter().map(|&(a, z, h)| h * bump(t, a, z).sqrt()).sum();
        b.art(x, y - f64::from(px(up / 2.0) * 2), &hero);
    }
    for k in 0..3 {
        let left = k < if lost { 2 } else { 3 };
        let color = [(b'X', if left { ALARM } else { 0x4A3A55 })];
        let x = s.x + 10.0 + 12.0 * f64::from(k);
        b.art(x, s.y + 7.0, &Art::new(&TINY_HEART, &color));
    }
}

fn pad(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // Out past the side with the hand on its horn, then over the belly.
    let (out, k) = (sample(t, DRAWN), sample(t, HELD));
    let body = stage.body;
    let [back, front] = [0, 1].map(|side| stage.palm(side).y);
    let side = f64::from(body.right());
    let x = side - 25.0 + 47.0 * out;
    let x = x + (f64::from(body.center) - x) * k;
    // It goes up and down with the hands.
    let y = front + ((back - front) / 2.0 + 1.0) * k;
    let y = y
        .min(FLOOR - 14.0)
        .min(f64::from(body.bottom) - 10.0 + 6.0 * k);
    let art = Art::new(&PAD, BUTTONS);
    let art = if k > 0.9 { art.on(body) } else { art };
    stage.brush.art(x, y, &art);
}

fn behind(stage: &mut Stage<'_, '_>) {
    television(stage);
    if (0.6..OUT).contains(&stage.t) || (IN..5.98).contains(&stage.t) {
        pad(stage);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, body) = (stage.t, stage.body);
    let (x, y) = (f64::from(body.center), f64::from(body.bottom));
    let b = &mut *stage.brush;
    b.kick(TV, FLOOR, (t - 0.44) / 0.4, 44.0, 8);
    b.kick(x, FLOOR, (t - 3.8) / 0.35, 34.0, 6);
    let u = (t - 5.0) / 0.3;
    if (0.0..1.0).contains(&u) {
        // One lonely click.
        for k in 0..3 {
            let angle = -0.3 + 0.6 * f64::from(k);
            let r = 22.0 + 8.0 * Ease::Out.at(u);
            let on = |r: f64| Vec2::new(x + 10.0 + r * angle.cos(), y - 10.0 - r * angle.sin());
            b.line(on(r), on(r + 6.0), 4, 0xF2BC4B);
        }
    }
}
