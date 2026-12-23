//! Scene 2, the wizard: a fizzle, an explosion, and a flower after all.
use super::cast::{chance, palm, Act, Mood, Tracks};
use super::paint::{life, Art, Colors, Puff};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, SOOT};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Over, Ring, Step};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 2,
    pose,
    holds: |t| [false, (0.95..6.2).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.4,
    sq: &[(0.42, 1.0, Both), (0.47, 0.82, Out), (0.6, 1.05, Both), (0.75, 1.0, Both),
        (0.95, 1.04, Both), (1.3, 1.02, Both), (1.6, 1.12, Both), (1.72, 0.9, In),
        (1.9, 1.0, Both), (2.1, 1.0, Both), (2.28, 0.96, Both), (2.7, 1.0, Both),
        (2.95, 0.93, Both), (3.34, 0.93, Both), (3.38, 0.62, Out), (3.5, 1.15, Both),
        (3.64, 1.05, Both), (3.7, 0.75, Out), (3.95, 0.98, Both), (4.08, 0.98, Both),
        (4.13, 0.85, Out), (4.3, 1.0, Both), (4.7, 0.97, Both), (4.76, 1.06, Out),
        (5.0, 1.0, Both), (5.12, 0.85, Both), (5.2, 1.06, Both), (5.5, 1.04, Both),
        (5.56, 0.85, Both), (5.65, 1.08, Both), (5.78, 0.85, Both), (5.88, 1.08, Both),
        (6.0, 0.88, Both), (6.15, 1.0, Both), (6.35, 1.0, Both), (6.46, 0.74, Both),
        (6.54, 1.16, Out), (6.7, 1.0, Both)],
    lean: &[(0.6, 0.0, Both), (0.75, -0.08, Both), (0.95, 0.05, Both), (1.1, -0.05, Both),
        (1.3, 0.05, Both), (1.6, -0.2, Both), (1.72, 0.2, In), (1.85, 0.12, Over),
        (2.15, 0.1, Both), (2.3, 0.0, Both), (2.7, 0.0, Both), (2.95, 0.1, Both),
        (3.33, 0.13, Both), (3.4, -0.3, Out), (3.75, 0.0, Over), (4.7, 0.0, Both),
        (4.95, 0.07, Both), (5.12, 0.0, Both), (5.2, 0.14, Both), (5.28, -0.14, Both),
        (5.36, 0.12, Both), (5.44, -0.1, Both), (5.52, 0.0, Both), (5.7, 0.06, Both),
        (5.9, -0.06, Both), (6.1, 0.0, Both), (6.25, 0.06, Both), (6.5, 0.0, Both)],
    out: [
        &[],
        &[(0.6, 0.0, Both), (0.95, 1.62, Both), (1.6, 0.0, Both), (1.72, 4.32, Both),
            (2.9, 3.42, Both), (3.4, 4.32, Both), (5.9, 2.52, Both), (6.4, 0.0, Both)],
    ],
    up: [
        &[(0.95, 0.0, Both), (1.6, 5.25, Both), (1.72, -5.25, In), (2.0, 0.0, Both),
            (3.34, 0.0, Both), (3.4, 20.25, Out), (3.8, -3.0, Both), (4.7, -3.0, Both),
            (5.1, 0.75, Both), (5.5, 3.75, Both), (5.65, 18.75, Both), (6.05, 15.75, Both),
            (6.2, 0.0, Both), (6.35, 0.0, Both), (6.46, -5.25, Both), (6.54, 20.25, Out),
            (6.85, 0.0, Both)],
        &[(0.6, 0.0, Both), (0.72, -4.5, Both), (0.95, 21.75, Over), (1.1, 24.75, Both),
            (1.3, 21.75, Both), (1.6, 27.0, Both), (1.72, 5.25, In), (2.2, 5.25, Both),
            (2.3, 11.25, Both), (2.7, 9.75, Both), (2.95, -3.0, Both), (3.33, -3.0, Both),
            (3.4, 18.75, Out), (3.8, -0.75, Both), (4.7, -0.75, Both), (4.95, 12.75, Over),
            (5.5, 12.75, Both), (5.65, 20.25, Both), (6.1, 12.75, Both), (6.3, -0.75, Both),
            (6.6, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.55, 1.0, Both), (0.72, 0.3, Both), (0.9, 1.0, Over), (6.15, 1.0, Both),
            (6.38, 0.3, Both), (6.5, 0.3, Both), (6.65, 1.0, Both)],
    ],
    look: [
        &[(0.6, 0.0, Both), (0.75, 4.0, Both), (1.0, 4.0, Both), (1.72, 5.0, Both),
            (2.15, 5.0, Both), (2.3, 4.0, Both), (2.9, 1.5, Both), (3.34, 1.5, Both),
            (3.4, 0.0, Both), (4.72, 0.0, Both), (4.84, 5.0, Out), (5.1, 5.0, Both),
            (5.2, 0.0, Both), (5.55, 3.0, Both), (6.2, 3.0, Both), (6.4, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.0, Both), (0.36, -4.0, Both), (0.44, 0.0, Both),
            (0.95, -3.2, Both), (1.6, -4.0, Both), (1.74, -0.8, Both), (1.95, 0.0, Both),
            (2.3, 4.0, Both), (2.5, 4.0, Both), (2.7, 0.0, Both), (2.9, 1.2, Both),
            (3.3, 1.2, Both), (3.4, 0.0, Both), (4.72, 0.0, Both), (4.84, -2.0, Both),
            (5.1, -2.0, Both), (5.2, 0.0, Both), (6.5, 0.0, Both), (6.6, -4.0, Both),
            (6.9, -4.0, Both), (7.0, 0.0, Both)],
    ],
    open: &[(1.7, 1.0, Both), (1.76, 1.3, Both), (1.95, 1.3, Both), (2.05, 0.6, Both),
        (2.25, 0.6, Both), (2.35, 1.0, Both), (4.7, 1.0, Both), (4.78, 1.35, Both),
        (5.1, 1.2, Both), (5.2, 1.0, Both)],
    lids: [
        &[(2.96, 1.0, Both), (3.0, 0.0, Both), (3.36, 0.0, Both), (3.4, 1.0, Both)],
        &[],
    ],
    mood: &[(0.0, Dot, Dot), (0.42, Squeeze, Squeeze), (0.54, Dot, Dot),
        (3.36, Squeeze, Squeeze), (3.9, Dot, Dot), (5.12, Squeeze, Squeeze),
        (5.52, Happy, Happy), (6.18, Dot, Dot), (6.42, Squeeze, Squeeze), (6.55, Dot, Dot)],
    blinks: &[0.88, 2.0, 4.3, 4.46, 7.1],
    soot: &[(3.44, 0.0, Both), (3.45, 1.0, Step), (5.14, 1.0, Both), (5.5, 2.0, Both),
        (5.51, 0.0, Step)],
    breath: &[(2.7, 1.0, Both), (2.9, 0.0, Both), (3.6, 0.0, Both), (4.0, 0.5, Both),
        (4.7, 0.0, Both), (5.2, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const HAT: &[Key] = &[(0.0, -190.0, Both), (0.42, 0.0, In), (0.5, -8.0, Out), (0.58, 0.0, In)];
#[rustfmt::skip]
const SLANT: &[Key] = &[(4.08, 0.2, Both), (6.2, 0.2, Both), (6.3, 0.0, Both)];
#[rustfmt::skip]
const WAND: &[Key] = &[(0.6, 3.4, Both), (0.74, 3.2, Both), (0.95, 0.9, Over), (1.1, 1.9, Both),
    (1.3, 0.7, Both), (1.5, 2.2, Both), (1.62, 2.4, Both), (1.72, 0.1, In), (1.8, 0.25, Over),
    (2.2, 0.1, Both), (2.3, 0.9, Both), (2.38, -0.3, Both), (2.46, 0.9, Both),
    (2.54, -0.3, Both), (2.62, 0.9, Both), (2.7, 0.4, Both), (2.95, 2.55, Both),
    (3.3, 2.55, Both), (3.42, 0.9, Out), (4.5, 0.7, Both), (5.0, 1.2, Over), (6.1, 1.2, Both),
    (6.4, 3.3, In)];
/// The wizard looks into the wand at the wrong moment. Another ending may take
/// over here.
const BOOM: f64 = 3.34;

const CENTER: f64 = 140.0;
const FLOOR: f64 = 216.0;
const GOLD: u32 = 0xF2BC4B;
const BLUE: u32 = 0x5C9CFA;
const PINK: u32 = 0xEE6C9A;

const HAT_ROWS: [&str; 16] = [
    "........................PPP...........",
    ".....................PPPPPPP..........",
    "...................PPPPPP..PP.........",
    "..................PPPPPP..............",
    ".................PPPPPPP..............",
    "................PPPPYPPPP.............",
    "...............PPPPYYYPPPP............",
    "...............PPPYYYYYPPP............",
    "..............PPPPPYYYPPPPP...........",
    "..............PPPPPPYPPPPPP...........",
    ".............PPPPPPPPPPPPPPP..........",
    "............PPPPPPPPPPPPPPPPP.........",
    "............GGGGGGGGGGGGGGGGG.........",
    "............GGGGGGGGGGGGGGGGG.........",
    "VVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVV",
    "..VVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVV..",
];
const BRIM: u32 = 0x4F3FA0;
const VELVET: Colors = &[
    (b'P', 0x6A56C8),
    (b'Y', 0xF6C24A),
    (b'G', GOLD),
    (b'V', BRIM),
];
const FLOWER: [&str; 7] = [
    "..PP.PP..",
    ".PPPPPPP.",
    ".PPYYYPP.",
    "..PYYYP..",
    ".PPYYYPP.",
    ".PPPPPPP.",
    "..PP.PP..",
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[
        (0.43, 0.55, 4.0),
        (3.36, 3.62, 14.0),
        (5.55, 5.75, 9.0),
        (5.78, 5.98, 9.0),
    ]);
    if (3.0..BOOM).contains(&t) {
        act.shake = 0.8 * (t * 70.0).sin();
    } else if (5.12..5.5).contains(&t) {
        // Like a wet dog.
        act.shake = 4.0 * ((t - 5.12) * 50.0).sin();
    }
    act.pose()
}

/// The point of the wand `far` from the hand.
fn along(hand: Vec2, t: f64, far: f64) -> Vec2 {
    let angle = sample(t, WAND);
    Vec2::new(hand.x + far * angle.cos(), hand.y - far * angle.sin())
}

/// Where the tip was at another moment.
fn tip(t: f64) -> Vec2 {
    let pose = pose(t);
    along(palm(&Body::of(&pose), &pose, 1), t, 28.0)
}

fn wand(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hand = stage.palm(1);
    let end = along(hand, t, 26.0);
    let b = &mut *stage.brush;
    let shaft = along(hand, t, 22.0);
    b.line(along(hand, t, -6.0), shaft, 4, 0x8A5C3C);
    b.bar(end.x - 2.0, end.y - 2.0, 4, 4, 0xE0B04A);
    if t > 4.72 {
        let size = sample(t, &[(4.72, 0.0, Both), (5.10, 1.0, Ring)]);
        let at = Vec2::new(
            end.x + (end.x - hand.x) * 0.15,
            end.y + (end.y - hand.y) * 0.23,
        );
        let art = Art::new(&FLOWER, &[(b'P', PINK), (b'Y', 0xF6C24A)]);
        b.art(at.x, at.y, &art.size(size, size));
        b.bar(end.x - 5.0, end.y + 4.0, 4, 2, 0x4DB56A);
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    if (0.62..0.8).contains(&stage.t) || (6.27..6.4).contains(&stage.t) {
        wand(stage);
    }
}

/// How far the hat that came down sits over the eyes.
fn low(t: f64) -> f64 {
    let low = [
        (4.08, 9.0, Both),
        (4.14, 4.0, Out),
        (4.20, 7.0, In),
        (5.10, 7.0, Both),
        (5.30, 0.0, Both),
    ];
    if (4.08..5.30).contains(&t) {
        sample(t, &low)
    } else {
        0.0
    }
}

fn hat(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if t < 3.38 || (4.08..6.52).contains(&t) {
        let (raised, slant) = if t < 1.0 {
            (-sample(t, HAT), 0.0)
        } else if t > 4.0 {
            // Came down askew, over the eyes.
            let (low, slant) = (low(t), sample(t, SLANT) / 2.0);
            // So low that the brim has to hide what would look out over it.
            let body = stage.body;
            for x in (body.left..body.right()).step_by(2) {
                let top = body.top + body.tilt(x);
                let brim = f64::from(body.top + body.slope(x)) + low;
                let brim = brim + f64::from(x - body.center) * slant;
                let h = px(brim) - top + 1;
                if low > 0.0 && h > 0 {
                    stage.brush.bar(f64::from(x), f64::from(top), 2, h, BRIM);
                }
            }
            (-low, slant)
        } else {
            (0.0, 0.0)
        };
        let lag = (sample(t, ACT.lean) - sample(t - 0.1, ACT.lean)) * 1.2;
        stage.hat(&HAT_ROWS, VELVET, raised, lag.clamp(-0.3, 0.3), slant);
    } else if let Some(u) = life(t, 3.38 - 1e-9, 0.70) {
        let art = Art::new(&HAT_ROWS, VELVET)
            .row(16.0 - 6.0 * (PI * u).sin())
            .turn(-TAU * Ease::Both.at(u));
        let y = 163.0 - 472.0 * u * (1.0 - u);
        stage.brush.art(CENTER + 10.0 * (PI * u).sin(), y, &art);
    } else if t < 6.95 {
        let u = part(t, 6.52, 6.85);
        let art = Art::new(&HAT_ROWS, VELVET).row(14.0).turn(0.5 * u);
        let x = stage.head().x;
        stage.brush.art(x, 160.0 - 230.0 * u, &art);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    hat(stage);
    if (0.8..6.27).contains(&t) {
        wand(stage);
        stage.arm(1);
    }
    let head = stage.head();
    let b = &mut *stage.brush;
    // The flourish leaves a trail.
    for i in 0..22 {
        let from = 0.98 + i as f64 * 0.033;
        if let Some(u) = life(t, from, 0.55) {
            let at = tip(from);
            b.star(
                at.x + 6.0 * (chance(i, 0) - 0.5),
                at.y + 14.0 * u * u,
                if u < 0.5 { 2 } else { 1 },
                [GOLD, BLUE, PINK][i % 3],
            );
        }
    }
    if (0.95..1.74).contains(&t) {
        let at = tip(t);
        let full = t > 1.6 || t > 1.35 && (t * 12.0) as i32 % 2 == 1;
        b.star(at.x, at.y, if full { 3 } else { 2 }, GOLD);
    }
    if t > 1.74 {
        // Pfft. One spark falls out and bounces away.
        let at = tip(1.76);
        let fizzle = Puff {
            r: 9.0,
            n: 4,
            rise: 8.0,
            ..Puff::SMOKE
        };
        b.puff(at.x + 6.0, at.y, (t - 1.76) / 0.5, &fizzle);
        if let Some(u) = life(t, 1.8, 0.75) {
            let fall = Ease::Bounce.at(part(u, 0.15, 0.75));
            let y = at.y - 16.0 * bump(u, 0.0, 0.4) + (FLOOR - 3.0 - at.y) * fall;
            b.star(at.x + 26.0 * u, y, if u < 0.8 { 2 } else { 1 }, GOLD);
        }
    }
    if (BOOM..3.5).contains(&t) {
        let r = [34.0, 74.0, 84.0, 46.0][(((t - BOOM) * 25.0 + 0.01) as usize).min(3)];
        b.burst(152.0, 176.0, r, 8.0, [0xF0642F, 0xF9A03A, 0xFFE07A]);
    }
    let cloud = Puff {
        r: 34.0,
        n: 12,
        rise: 34.0,
        colors: [0x6F6A72, 0x57525B, 0x8D8892],
        seed: 2,
    };
    b.puff(146.0, 182.0, (t - 3.42) / 0.95, &cloud);
    for k in 0..3 {
        let u = (t - 4.15 - 0.22 * k as f64) / 0.7;
        let wisp = Puff {
            r: 6.0,
            n: 3,
            rise: 6.0,
            seed: k,
            ..Puff::SMOKE
        };
        let y = head.y + 14.0 - 30.0 * u.clamp(0.0, 1.0);
        b.puff(head.x - 14.0 + 12.0 * k as f64, y, u, &wisp);
    }
    // Soot, shaken off.
    for i in 0..26 {
        if let Some(u) = life(t, 5.14 + i as f64 * 0.013, 0.42) {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let y = 164.0 + 34.0 * chance(i, 4) - 20.0 * u * (1.0 - u) + 40.0 * u * u;
            let size = if u < 0.6 { 4 } else { 2 };
            if y < FLOOR - 4.0 {
                let x = CENTER + side * (22.0 + 44.0 * chance(i, 0) * u);
                b.bar(x, y, size, size, SOOT[i % 2]);
            }
        }
    }
    for i in 0..7 {
        if let Some(u) = life(t, 4.76 + 0.02 * i as f64, 0.5) {
            let (at, angle) = (tip(4.8), i as f64 * TAU / 7.0);
            let far = 8.0 + 20.0 * u;
            b.star(
                at.x + far * angle.cos(),
                at.y - far * angle.sin(),
                if u < 0.5 { 2 } else { 1 },
                [GOLD, PINK][i % 2],
            );
        }
    }
}
