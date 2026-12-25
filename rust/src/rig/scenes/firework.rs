//! What pets light at New Year, or whenever the user likes: rockets, two
//! sparklers, a cracker. And the one who counts down to it.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art};
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{bump, part, sample, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Out3, Over};
use Mood::{Dot, Happy, Squeeze};

const LONG: f64 = 6.0;
const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
const GOLD: u32 = 0xF6C343;
const WHITE: u32 = 0xFFF6D8;
const RED: u32 = 0xF0506A;
const GREEN: u32 = 0x4FCB8D;
const BLUE: u32 = 0x5AA9F0;
const PINK: u32 = 0xE58AD8;
const WOOD: u32 = 0x8A5C3C;

static WAYS: [Scene; 3] = [
    Scene {
        pose: watches,
        behind: rockets,
        ..Scene::BARE
    },
    Scene {
        pose: waves,
        holds: |t| [(0.4..5.2).contains(&t); 2],
        front: sparklers,
        ..Scene::BARE
    },
    Scene {
        pose: pulls,
        holds: |t| [false, (0.3..2.2).contains(&t)],
        front: cracker,
        ..Scene::BARE
    },
];

pub(super) fn drawing(way: u8) -> &'static Scene {
    &WAYS[usize::from(way) % WAYS.len()]
}

fn at(t: f64) -> Act {
    let tracks = Tracks {
        end: LONG,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

// ------------------------------------------------------------------- rockets

struct Rocket {
    /// When it takes off, from where, and where it bursts.
    at: f64,
    x: f64,
    to: (f64, f64),
    colors: [u32; 2],
}

const ROCKETS: [Rocket; 3] = [
    Rocket {
        at: 1.2,
        x: 62.0,
        to: (44.0, 60.0),
        colors: [RED, GOLD],
    },
    Rocket {
        at: 2.3,
        x: -62.0,
        to: (-46.0, 66.0),
        colors: [GREEN, WHITE],
    },
    Rocket {
        at: 3.4,
        x: 62.0,
        to: (6.0, 52.0),
        colors: [BLUE, PINK],
    },
];
/// Seconds of flight, and of the stars.
const CLIMB: f64 = 0.42;
const BLOOM: f64 = 1.25;

fn watches(t: f64) -> Pose {
    let mut act = at(t);
    for rocket in &ROCKETS {
        let side = rocket.x.signum();
        // A glance at the fuse, away from it, and up after the rocket.
        let fuse = hold(t, rocket.at - 0.75, rocket.at, 0.14);
        act.look.x += 5.0 * side * fuse;
        act.look.y += 2.0 * fuse;
        act.lean -= 0.09 * side * fuse;
        act.sq -= 0.07 * fuse;
        let up = hold(t, rocket.at + 0.02, rocket.at + 1.05, 0.12);
        act.look.y -= 4.0 * up;
        act.look.x += 0.06 * rocket.to.0 * up;
        act.open += 0.25 * hold(t, rocket.at + 0.05, rocket.at + CLIMB, 0.08);
        let burst = rocket.at + CLIMB;
        act.hop(&[(burst + 0.08, burst + 0.32, 8.0)]);
        let cheer = hold(t, burst, burst + 0.66, 0.14);
        act.up[0] += 19.0 * cheer;
        act.up[1] += 19.0 * cheer;
        act.sq += 0.04 * cheer;
        if (rocket.at - 0.2..rocket.at).contains(&t) {
            act.mood = [Squeeze; 2];
        } else if (burst + 0.1..burst + 0.66).contains(&t) {
            act.mood = [Happy; 2];
        }
    }
    let glad = hold(t, 4.75, 5.7, 0.15);
    act.lean += 0.06 * glad * (t * 7.0).sin();
    act.up[0] += 8.0 * glad;
    act.up[1] += 8.0 * glad;
    if (4.8..5.6).contains(&t) {
        act.mood = [Happy; 2];
    }
    act.pose()
}

fn rockets(stage: &mut Stage<'_, '_>) {
    const CASE: [&str; 9] = [
        "..X..", ".XXX.", "XXXXX", ".CCC.", ".CWC.", ".CCC.", ".CWC.", ".CCC.", ".CCC.",
    ];
    let t = stage.t;
    for (k, rocket) in ROCKETS.iter().enumerate() {
        let b = &mut *stage.brush;
        let from = Vec2::new(CX + rocket.x, FLOOR - 26.0);
        let to = Vec2::new(CX + rocket.to.0, rocket.to.1);
        let u = part(t, rocket.at, rocket.at + CLIMB);
        let place = |u: f64| {
            let up = 0.35 * u + 0.65 * u * u;
            let aside = u * u;
            Vec2::new(
                from.x + (to.x - from.x) * aside,
                from.y + (to.y - from.y) * up,
            )
        };
        let here = place(u);
        let size = Over.at(part(t, rocket.at - 0.95, rocket.at - 0.75));
        if size > 0.1 && u < 1.0 {
            let long = f64::from(px(13.0 * size) * 2);
            b.bar(here.x - 1.0, here.y, 2, long as i32, WOOD);
            let colors = [
                (b'X', rocket.colors[1]),
                (b'C', rocket.colors[0]),
                (b'W', WHITE),
            ];
            b.art(
                here.x,
                here.y + 2.0,
                &Art::new(&CASE, &colors).size(size, size),
            );
        }
        // The fuse, and then the tail.
        let lit = t - (rocket.at - 0.6);
        if lit > 0.0 && u < 1.0 {
            for i in 0..5 {
                let tick = (t * 14.0) as usize;
                let (a, c) = (chance(i, tick + k), chance(i + 9, tick));
                let away = if u > 0.0 { 6.0 } else { 5.0 };
                b.star(
                    here.x + away * (2.0 * a - 1.0),
                    here.y + 14.0 + 8.0 * c,
                    1 + usize::from(i == 0),
                    [GOLD, WHITE][i % 2],
                );
            }
        }
        for i in 1..7 {
            let past = u - 0.09 * f64::from(i);
            if u > 0.0 && past > 0.0 && u < 1.0 {
                let trail = place(past);
                b.star(trail.x, trail.y + 16.0, 1, [GOLD, 0xE88B3A][i as usize % 2]);
            }
        }
        if let Some(u) = life(t, rocket.at + CLIMB, BLOOM) {
            stars(stage, to, u, rocket.colors, k);
        }
    }
}

/// Stars fly apart, slow down, sink and go out.
fn stars(stage: &mut Stage<'_, '_>, at: Vec2, u: f64, colors: [u32; 2], seed: usize) {
    let b = &mut *stage.brush;
    if u < 0.09 {
        b.disc(at.x, at.y, 6.0 + 90.0 * u, WHITE);
        return;
    }
    for (ring, (n, far)) in [(14, 40.0), (8, 21.0)].into_iter().enumerate() {
        for i in 0..n {
            let angle = TAU * (i as f64 + 0.5 * ring as f64) / n as f64 + 0.3 * seed as f64;
            // The last ones glitter before they are gone.
            let out = 0.55 + 0.4 * chance(i, seed + 5 * ring);
            if u > out && (chance(i, (u * 24.0) as usize) < 0.55 || u > out + 0.25) {
                continue;
            }
            for tail in 0..3 {
                let v = u - 0.05 * f64::from(tail);
                if v < 0.05 {
                    continue;
                }
                let r = far * Out3.at(v.min(1.0));
                let x = at.x + r * angle.cos();
                let y = at.y - r * angle.sin() + 26.0 * v * v;
                let size = if tail == 0 && u < 0.6 { 2 } else { 1 };
                let color = if tail == 0 {
                    colors[ring]
                } else {
                    colors[1 - ring]
                };
                if tail == 0 || u < 0.5 {
                    b.star(grid(x), grid(y), size, color);
                }
            }
        }
    }
}

// ----------------------------------------------------------------- sparklers

const BURN: (f64, f64) = (0.75, 5.0);

fn waves(t: f64) -> Pose {
    let mut act = at(t);
    let up = hold(t, 0.35, 5.35, 0.22);
    let on = hold(t, 0.8, 5.0, 0.3);
    let beat = (t * 5.2).sin();
    act.up[0] += up * 13.0 + 6.0 * on * beat;
    act.up[1] += up * 13.0 - 6.0 * on * beat;
    act.lean += 0.08 * on * beat;
    act.sq += 0.04 * on * (t * 10.4).cos();
    act.look.x += 4.0 * on * (t * 2.6).sin();
    act.open += 0.3 * hold(t, 0.76, 1.3, 0.1);
    act.hop(&[
        (1.6, 1.86, 7.0),
        (2.5, 2.76, 7.0),
        (3.4, 3.66, 7.0),
        (4.3, 4.56, 8.0),
    ]);
    act.mood = [if (1.35..5.1).contains(&t) { Happy } else { Dot }; 2];
    act.pose()
}

fn sparklers(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.3, 5.45);
    if size < 0.15 {
        return;
    }
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let palm = stage.palm(side);
        let sway = 0.35 + 0.18 * (t * 5.2 + sign).sin();
        let way = Vec2::new(sign * sway.sin(), -sway.cos());
        let burnt = part(t, BURN.0, BURN.1);
        let long = 30.0 * size;
        let on = |r: f64| Vec2::new(palm.x + way.x * r, palm.y + way.y * r);
        let b = &mut *stage.brush;
        b.line(on(-4.0), on(long), 2, 0x7D8798);
        // The part that has not burnt yet is thicker.
        let tip = on(long * (1.0 - 0.55 * burnt));
        b.line(on(10.0 * size), tip, 4, 0xA9B0BC);
        if (BURN.0..BURN.1).contains(&t) {
            let tick = (t * 15.0) as usize;
            b.disc(tip.x, tip.y, 4.0, WHITE);
            for i in 0..13 {
                let angle = TAU * (i as f64 / 13.0 + chance(tick, 3));
                let r = 6.0 + 13.0 * chance(i, tick + 40 * side);
                let color = [GOLD, WHITE, 0xF2913A][i % 3];
                let spark = usize::from(chance(i, tick + 7) > 0.7) + 1;
                b.star(
                    tip.x + r * angle.cos(),
                    tip.y + r * angle.sin(),
                    spark,
                    color,
                );
            }
        }
        stage.arm(side);
    }
}

// ------------------------------------------------------------------- cracker

const BANG: f64 = 1.35;

fn pulls(t: f64) -> Pose {
    let mut act = at(t);
    let holds = hold(t, 0.25, 2.25, 0.2);
    act.up[1] += 14.0 * holds;
    // It winds up, looks away and pulls the string.
    let brave = hold(t, 0.75, BANG, 0.2);
    act.lean -= 0.10 * brave;
    act.sq -= 0.08 * brave;
    act.shake += 0.8 * brave * (t * 42.0).sin();
    let push = sample(
        t,
        &[
            (BANG, 0.0, Out),
            (BANG + 0.07, 1.0, Out),
            (BANG + 0.6, 0.0, Both),
        ],
    );
    act.lean -= 0.20 * push;
    act.sq -= 0.13 * push;
    act.up[0] += 14.0 * push;
    act.open += 0.35 * hold(t, BANG + 0.1, 2.3, 0.1);
    act.look.y -= 4.0 * hold(t, BANG + 0.1, 3.2, 0.15);
    let glad = hold(t, 2.35, 5.2, 0.18);
    act.up[0] += glad * (15.0 + 5.0 * (t * 11.0).sin());
    act.up[1] += glad * (15.0 - 5.0 * (t * 11.0).sin());
    act.hop(&[(2.45, 2.7, 9.0), (3.1, 3.35, 8.0), (4.0, 4.25, 8.0)]);
    act.lean += 0.05 * glad * (t * 5.5).sin();
    act.mood = [match t {
        _ if (0.8..BANG + 0.1).contains(&t) => Squeeze,
        _ if (2.4..5.3).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

fn cracker(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // Everything that flew out of it, and lies about until it is swept up.
    const PIECES: usize = 46;
    let colors = [RED, GOLD, GREEN, BLUE, PINK, WHITE];
    let gone = 1.0 - In.at(part(t, 5.1, 5.6));
    if t > BANG {
        let v = t - BANG;
        for i in 0..PIECES {
            if chance(i, 8) > gone {
                continue;
            }
            // Out of the paper at once, then it is only air.
            let fast = Out.at((v / 0.45).min(1.0));
            let x = 34.0 + (125.0 * chance(i, 1) - 88.0) * fast;
            let top = 70.0 + 92.0 * chance(i, 2);
            let falls = (v - 0.3).max(0.0) * (38.0 + 34.0 * chance(i, 3));
            let up = 58.0 + (top - 58.0) * fast - falls;
            let flying = up > 2.0;
            let sway = if flying {
                5.0 * (v * 5.0 + i as f64).sin() * fast
            } else {
                0.0
            };
            let turned = flying && (v * 7.0 + chance(i, 4) * 4.0).sin() > 0.0;
            let (w, h) = if turned { (2, 4) } else { (4, 2) };
            let y = FLOOR - up.max(2.0);
            let b = &mut *stage.brush;
            b.bar(grid(CX + x + sway), grid(y), w, h, colors[i % colors.len()]);
        }
    }
    let size = pop(t, 0.2, 2.25);
    if size > 0.15 {
        let palm = stage.palm(1);
        let kick = 0.4 * bump(t, BANG, BANG + 0.4);
        let turn = -0.55 + kick + 0.03 * (t * 40.0).sin() * hold(t, 0.8, BANG, 0.1);
        let paper = [(b'P', 0x7D5BD0), (b'L', 0xA98BEB), (b'G', GOLD)];
        const CONE: [&str; 11] = [
            "GGGGGGGGG",
            "LLPPPPPPP",
            ".LPPPPPP.",
            ".GGGGGGG.",
            ".LPPPPPP.",
            "..PPPPP..",
            "..GGGGG..",
            "..LPPPP..",
            "...PPP...",
            "...PPP...",
            "....G....",
        ];
        let art = Art::new(&CONE, &paper).row(8.0).turn(turn).size(size, size);
        stage.brush.art(palm.x, palm.y, &art);
        stage.arm(1);
        if let Some(u) = life(t, BANG, 0.3) {
            let from = Vec2::new(palm.x + 12.0, palm.y - 18.0);
            for i in 0..5 {
                let angle = PI * (0.12 + 0.15 * f64::from(i));
                let r = 10.0 + 20.0 * Out3.at(u);
                let at = Vec2::new(from.x + r * angle.cos(), from.y - r * angle.sin());
                stage.brush.star(at.x, at.y, 3 - usize::from(u > 0.6), GOLD);
            }
        }
    }
}
