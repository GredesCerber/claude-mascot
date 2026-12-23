//! Scene 54, book: the scary page is best turned without looking.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, Colors, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 54,
    pose,
    holds: |t| {
        let carried = (0.38..0.5).contains(&t) || (5.94..6.04).contains(&t);
        let page = (2.1..2.18).contains(&t) || (4.1..4.3).contains(&t);
        [false, carried || page]
    },
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(2.44, 0.0, Both), (2.72, -26.0, Out), (3.5, -26.0, Both), (3.94, -4.0, Both),
        (6.2, -4.0, Both), (6.6, 0.0, Both)],
    sq: &[(0.05, 1.0, Both), (0.2, 0.92, Both), (0.42, 1.05, Both), (0.6, 0.9, In),
        (0.8, 1.0, Both), (1.12, 1.0, Both), (1.18, 0.92, Out), (1.3, 0.97, Both),
        (1.9, 0.95, Both), (2.3, 0.94, Both), (2.42, 0.9, Both), (2.5, 1.16, Out),
        (2.7, 1.0, Both), (2.76, 0.8, Out), (4.1, 0.82, Both), (4.5, 0.84, Both),
        (4.72, 0.9, Both), (4.86, 1.1, Out), (5.1, 1.0, Both), (5.6, 0.97, Both),
        (5.76, 1.0, Both), (6.6, 1.0, Both)],
    lean: &[(0.05, 0.0, Both), (0.2, -0.08, Both), (0.42, 0.05, Both), (0.6, 0.14, In),
        (0.8, 0.04, Both), (1.3, 0.13, Both), (2.35, 0.18, Both), (2.45, -0.2, Out),
        (2.75, -0.06, Both), (3.5, -0.06, Both), (3.95, 0.04, Both), (4.1, 0.12, Both),
        (4.36, 0.12, Both), (4.6, 0.0, Both), (4.95, 0.1, Over), (5.6, 0.1, Both),
        (5.8, 0.04, Both), (6.2, 0.0, Both)],
    crouch: &[(2.72, 0.0, Both), (2.8, 3.0, Both), (4.4, 3.0, Both), (4.7, 0.0, Both)],
    up: [
        &[(2.4, 0.0, Both), (2.5, 21.75, Out), (2.75, 3.75, Both), (3.0, -2.25, Both),
            (4.5, -5.25, Both), (4.8, 12.75, Over), (5.1, 0.0, Both), (6.05, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.2, -3.75, Both), (0.36, 8.25, Both), (0.5, 11.25, Both),
            (0.62, -9.75, In), (0.8, 0.0, Both), (2.4, -0.75, Both), (2.5, 21.75, Out),
            (2.75, 3.75, Both), (3.0, -2.25, Both), (4.5, -5.25, Both), (4.8, 12.75, Over),
            (5.1, 0.0, Both), (5.6, -3.75, Both), (5.76, -9.75, Both), (5.94, 2.25, Both),
            (6.04, 2.25, Both), (6.2, -3.75, Both), (6.5, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.04, 1.0, Both), (0.16, 0.3, Both), (0.24, 0.3, Both), (0.36, 1.0, Both),
            (6.04, 1.0, Both), (6.18, 0.3, Both), (6.26, 0.3, Both), (6.45, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (0.8, 4.5, Both), (0.92, 0.0, Both),
            (1.2, 0.0, Both), (1.32, 4.5, Both), (2.44, 5.0, Both), (2.56, 0.0, Both),
            (2.66, -12.0, In), (4.6, -12.0, Both), (4.72, 0.0, Out), (4.86, 4.5, Both),
            (5.6, 4.5, Both), (6.0, 3.5, Both), (6.3, 0.0, Both)],
        &[(0.05, 0.0, Both), (0.6, 2.4, Both), (0.8, 2.4, Both), (0.92, -4.0, Both),
            (1.02, -4.0, Both), (1.12, 0.0, Both), (1.32, 3.6, Both), (2.35, 3.6, Both),
            (2.46, -1.6, Out), (2.7, 0.0, Both), (4.7, 0.0, Both), (4.85, 0.4, Both),
            (5.5, 0.8, Both), (5.95, 0.0, Both), (6.05, -4.4, Both), (6.2, -4.4, Both),
            (6.35, 0.0, Both)],
    ],
    open: &[(1.9, 1.0, Both), (2.1, 1.1, Both), (2.4, 1.1, Both), (2.46, 1.35, Out),
        (2.9, 1.35, Both), (4.6, 1.3, Both), (5.0, 1.2, Both), (5.2, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.12, Squeeze, Squeeze), (1.2, Dot, Dot), (5.05, Happy, Happy),
        (5.6, Dot, Dot)],
    blinks: &[0.85, 1.65, 6.4, 6.6],
    ..Tracks::REST
};
#[rustfmt::skip]
const MONSTER: &[Key] = &[(2.36, 0.0, Both), (2.5, 1.15, Out), (2.62, 1.0, Both),
    (4.2, 1.0, Both), (4.34, 0.0, In)];
#[rustfmt::skip]
const KITTY: &[Key] = &[(4.56, 0.0, Both), (4.68, 1.12, Out), (4.78, 0.95, Both),
    (4.86, 1.0, Both), (5.52, 1.0, Both), (5.66, 0.0, In)];
#[rustfmt::skip]
const OPEN: &[Key] = &[(0.72, 0.0, Both), (0.92, 1.0, Out), (5.58, 1.0, Both), (5.76, 0.0, In)];
#[rustfmt::skip]
const GLASSES: &[Key] = &[(0.9, -170.0, Both), (1.12, 0.0, In), (1.18, -5.0, Out),
    (1.24, 0.0, In), (5.94, 0.0, Both), (6.14, -190.0, In)];
/// The page goes over, twice.
const TURNS: [(f64, f64); 2] = [(2.12, 2.44), (4.24, 4.6)];
const LANDS: f64 = 0.62;
const TAKEN: f64 = 5.76;
/// Beside the body the book changes from behind it to the front, and back.
const OUT: f64 = 0.36;
const IN: f64 = 6.05;

const FLOOR: f64 = 216.0;
const SPINE: f64 = 214.0;
const HALF: f64 = 42.0;
/// Middle of the shut book on the ground.
const SHUT: Vec2 = Vec2 { x: 192.0, y: FLOOR };
/// Behind the back, not a corner in sight.
const HIDDEN: Vec2 = Vec2 { x: 144.0, y: 199.0 };
const PAGE: [u32; 2] = [0xFFF8E6, 0xDCCFB0];
const COVER: [u32; 3] = [0x3F6E96, 0x2C5274, 0x6F9CC4];
const PRINT: u32 = 0xB9AE9E;
const SCARE: [&str; 15] = [
    "....X..........X....",
    "...XX..X....X..XX...",
    "...XXXXXXXXXXXXXX...",
    "..XXXXXXXXXXXXXXXX..",
    ".XXWWWWXXXXXXWWWWXX.",
    ".XXWWKKXXXXXXKKWWXX.",
    "XXXWWKKXXXXXXKKWWXXX",
    "XXXXXXXXXXXXXXXXXXXX",
    "XXWWWWWWWWWWWWWWWWXX",
    "XXRWRRWRRWRRWRRWRRXX",
    "XXRRRRRRRRRRRRRRRRXX",
    "XXWRRWRRWRRWRRWRRWXX",
    "XXWWWWWWWWWWWWWWWWXX",
    ".XXXXXXXXXXXXXXXXXX.",
    "..XXXXXXXXXXXXXXXX..",
];
const SCARY: Colors = &[
    (b'X', 0x7A5BC0),
    (b'W', 0xFFFFFF),
    (b'K', 0x211A1C),
    (b'R', 0xB2324A),
];
const CAT: [&str; 11] = [
    "..Y......Y....",
    "..YY....YY....",
    "..YYYYYYYY....",
    "..YKYYYYKY..Y.",
    "..YYYPPYYY..YY",
    "..YYYYYYYY...Y",
    "...YYYYYY...YY",
    "..YYYYYYYYYYY.",
    "..YYYYYYYYYY..",
    "..YY.YY.YYYY..",
    "..YY.YY.YY.YY.",
];
const CUTE: Colors = &[(b'Y', 0xF2A93B), (b'K', 0x211A1C), (b'P', 0xEE6C9A)];

/// Where a hand holds the page that it turns.
fn corner(t: f64, (from, to): (f64, f64)) -> Vec2 {
    let a = PI * (1.0 - Both.at(part(t, from, to)));
    Vec2::new(SPINE + 34.0 * a.cos(), FLOOR - 23.0 - 34.0 * a.sin())
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(2.44, 2.72, 16.0), (4.52, 4.7, 5.0)]);
    act.steps(&[(3.48, 3.96), (6.18, 6.62)]);
    if (2.72..3.96).contains(&t) {
        act.shake = 1.2 * (t * 85.0).sin();
    }
    if (1.3..2.0).contains(&t) {
        // Line after line.
        act.look.x += 3.5 * ((t - 1.3) / 0.35).fract() - 1.75;
    }
    let line = [
        (1.98, 0.0, Both),
        (2.1, 1.0, Both),
        (2.2, 1.0, Both),
        (2.34, 0.0, Both),
    ];
    act.touch(1, corner(t, TURNS[0]), sample(t, &line));
    // Behind its back, by feel.
    let feel = [
        (3.8, 0.0, Both),
        (3.94, 0.7, Both),
        (4.0, 0.6, Both),
        (4.1, 1.0, Both),
        (4.36, 1.0, Both),
        (4.5, 0.0, Both),
    ];
    act.touch(1, corner(t, TURNS[1]), sample(t, &feel));
    act.back = (2.64..4.62).contains(&t);
    act.fat = sample(
        t,
        &[
            (2.5, 1.0, Both),
            (2.63, 0.82, In),
            (2.76, 1.0, Out),
            (4.5, 1.0, Both),
            (4.61, 0.82, In),
            (4.74, 1.0, Out),
        ],
    );
    act.pose()
}

fn shut(b: &mut Brush<'_>, at: Vec2) {
    let (x, y) = (at.x - 22.0, at.y);
    b.bar(x, y - 20.0, 44, 20, COVER[0]);
    b.bar(x, y - 16.0, 40, 12, PAGE[0]);
    b.bar(x, y - 12.0, 40, 2, PAGE[1]);
    b.bar(x, y - 8.0, 40, 2, PAGE[1]);
    b.bar(x, y - 20.0, 44, 2, COVER[2]);
    b.bar(x, y - 2.0, 44, 2, COVER[1]);
}

/// Carried from behind the back to the ground, and back.
fn carried(hand: Vec2, t: f64) -> Vec2 {
    let held = Vec2::new(hand.x + 17.0, hand.y + 11.0);
    let (hop, from, to) = if t < 1.0 {
        let hop = [
            (0.2, 0.0, Both),
            (0.37, 1.0, Both),
            (0.5, 1.0, Both),
            (LANDS, 2.0, In),
        ];
        (sample(t, &hop), HIDDEN, SHUT)
    } else {
        let hop = [
            (TAKEN, 0.0, Both),
            (5.94, 1.0, Out),
            (6.04, 1.0, Both),
            (6.22, 2.0, Both),
        ];
        (sample(t, &hop), SHUT, HIDDEN)
    };
    let (a, z, k) = if hop < 1.0 {
        (from, held, hop)
    } else {
        (held, to, hop - 1.0)
    };
    Vec2::new(a.x + (z.x - a.x) * k, (a.y + (z.y - a.y) * k).min(FLOOR))
}

/// Seen from the side of the reader and a little from above.
fn open(b: &mut Brush<'_>, t: f64) {
    let swing = sample(t, OPEN);
    let right = -HALF * (PI * swing).cos();
    for (side, wide) in [(-1.0, HALF), (1.0, right)] {
        if wide < 2.0 {
            continue;
        }
        let from = |w: f64| if side > 0.0 { SPINE } else { SPINE - w };
        b.bar(from(wide + 2.0), FLOOR - 4.0, px(wide) + 2, 4, COVER[1]);
        for i in (0..px(wide)).step_by(2) {
            let v = f64::from(i) / HALF;
            let h = 5.0 + (3.0 * (PI * (v * 1.1).min(1.0)).sin()).round() - (2.0 * v).round();
            let x = SPINE + side * f64::from(i) - if side < 0.0 { 2.0 } else { 0.0 };
            b.bar(x, FLOOR - 14.0 - h, 2, px(h) + 10, PAGE[1]);
            b.bar(x, FLOOR - 16.0 - h, 2, 14, PAGE[0]);
        }
        for k in 0..3 {
            let long = px(wide) - 16 - if k == 2 { 8 } else { 0 };
            if long > 0 {
                let x = if side > 0.0 {
                    SPINE + 8.0
                } else {
                    SPINE - wide + 6.0
                };
                b.bar(x, FLOOR - 18.0 + 4.0 * f64::from(k), long, 2, PRINT);
            }
        }
    }
    b.bar(SPINE - 1.0, FLOOR - 22.0, 2, 18, PRINT);
    if swing < 0.99 {
        let a = PI * swing;
        let hinge = Vec2::new(SPINE, FLOOR - 16.0);
        let edge = Vec2::new(SPINE - HALF * a.cos(), hinge.y - HALF * a.sin());
        b.line(hinge, edge, 6, COVER[0]);
    }
    for (from, to) in TURNS {
        if let Some(u) = life(t, from, to - from) {
            let a = PI * (1.0 - Both.at(u));
            for i in 0..=20 {
                // A sheet that bends while it goes over.
                let f = f64::from(i) / 20.0;
                let x = SPINE + 40.0 * f * a.cos();
                let y = FLOOR - 22.0 - (40.0 * f + 8.0 * (PI * f).sin()) * a.sin();
                b.bar(x - 2.0, y, 4, 8, PAGE[usize::from(i > 17)]);
            }
        }
    }
}

fn pictures(b: &mut Brush<'_>, t: f64) {
    let (scare, cat) = (sample(t, MONSTER), sample(t, KITTY));
    if scare > 0.05 {
        let shake = if (2.5..4.3).contains(&t) { 0.07 } else { 0.0 };
        let art = Art::new(&SCARE, SCARY).row(15.0);
        let art = art.size(1.4 * (0.5 + 0.5 * scare), 1.4 * scare);
        b.art(SPINE, FLOOR - 20.0, &art.turn(shake * (t * 30.0).sin()));
    }
    if cat > 0.05 {
        let art = Art::new(&CAT, CUTE).row(11.0);
        let art = art.size(2.0 * (0.5 + 0.5 * cat.min(1.0)), 2.0 * cat);
        b.art(SPINE + 2.0, FLOOR - 20.0, &art);
        let k = pop(t, 4.86, 5.62);
        if k > 0.05 {
            let heart = Art::new(&TINY_HEART, &[(b'X', 0xE5405E)]);
            let y = 142.0 + 2.0 * (t * 5.0).sin();
            b.art(SPINE + 34.0, y, &heart.size(2.0 * k, 2.0 * k));
        }
    }
}

fn glasses(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(0.9..6.14).contains(&t) || stage.pose.back > 0.5 {
        return;
    }
    let raised = sample(t, GLASSES);
    // They follow the eyes halfway.
    let half = Vec2::new(stage.pose.look.x * 0.5, stage.pose.look.y * 0.5);
    let lens = [0, 1].map(|side| {
        let eye = stage.eye(side);
        Vec2::new(eye.x + 2.5 - half.x, eye.y + 5.0 - half.y + raised)
    });
    const FRAME: u32 = 0x5F84B8;
    let b = &mut *stage.brush;
    for at in lens {
        b.shape(at.x, at.y, 12.0, 0.0, |x, up| {
            let r = x.hypot(up);
            (7.6..10.8).contains(&r).then_some(FRAME)
        });
    }
    let bridge = lens[1].x - lens[0].x - 18.0;
    let y = (lens[0].y + lens[1].y) / 2.0;
    b.bar(lens[0].x + 9.0, y - 1.0, px(bridge), 2, FRAME);
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.2..OUT).contains(&t) || (IN..6.22).contains(&t) {
        let at = carried(stage.palm(1), t);
        shut(stage.brush, at);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let at = carried(stage.palm(1), t);
    if (OUT..0.72).contains(&t) || (TAKEN..IN).contains(&t) {
        let place = if (LANDS..1.0).contains(&t) { SHUT } else { at };
        shut(stage.brush, place);
        stage.arm(1);
    } else if (0.72..TAKEN).contains(&t) {
        open(stage.brush, t);
        pictures(stage.brush, t);
        stage.arm(1);
    }
    glasses(stage);
    let b = &mut *stage.brush;
    b.kick(SHUT.x, FLOOR, (t - LANDS) / 0.35, 50.0, 8);
    for from in [2.8, 3.1, 3.4] {
        if let Some(u) = life(t, from, 0.4) {
            let y = head.y + 4.0 - 30.0 * u * (1.0 - u) + 24.0 * u * u;
            b.drop(head.x - 34.0 - 14.0 * u, y);
        }
    }
}
