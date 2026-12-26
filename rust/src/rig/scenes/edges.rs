//! On a window that is being dragged, behind the edge of one, and beside the
//! mouse that lies still.
use super::cast::{chance, Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::{life, pop, Art, Puff, QUESTION, TINY_HEART};
use super::{Scene, Stage};
use crate::engine::{EDGE_AT, POINTER_AT};
use crate::rig::draw::px;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
const INK: u32 = 0x2E1F12;
const WHITE: u32 = 0xFFF8EA;
const FOAM: u32 = 0xD5DAE6;
const WATER: u32 = 0x6DB9E4;
const TEAL: u32 = 0x3BAF93;
const GOLD: u32 = 0xF6B23C;
const WOOD: u32 = 0xA8703F;
const WOOD_DARK: u32 = 0x6A4224;
const BLUE: u32 = 0x5C9CFA;
const RED: u32 = 0xE5405E;

pub(super) static SURF: [Scene; 2] = [
    Scene {
        pose: surfs,
        behind: wake,
        front: surfed,
        ..Scene::BARE
    },
    Scene {
        pose: clings,
        behind: gale,
        front: clung,
        ..Scene::BARE
    },
];
pub(super) static DIZZY: Scene = Scene {
    pose: dizzy,
    behind: |stage| halo(stage, false),
    front: dizzied,
    ..Scene::BARE
};
/// The point of the mouse is `engine::POINTER_AT` from the feet.
pub(super) static POINTER: [Scene; 3] = [
    Scene {
        pose: pokes,
        front: poked,
        ..Scene::BARE
    },
    Scene {
        pose: leans,
        front: leaned,
        ..Scene::BARE
    },
    // It lies high above.
    Scene {
        pose: stretches,
        front: stretched,
        ..Scene::BARE
    },
];
/// The edge is `engine::EDGE_AT` before the feet, the window beyond it.
pub(super) static HIDE: [Scene; 2] = [
    Scene {
        pose: peeps,
        front: peeped,
        ..Scene::BARE
    },
    Scene {
        pose: teases,
        front: teased,
        ..Scene::BARE
    },
];

/// On at `from`, off at `to`, with soft ends.
fn hold(t: f64, from: f64, to: f64, soft: f64) -> f64 {
    Both.at(part(t, from, from + soft)) * (1.0 - Both.at(part(t, to - soft, to)))
}

fn act(t: f64, end: f64) -> Act {
    let tracks = Tracks {
        end,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// A hand: further outwards and up.
fn arms(a: &mut Act, side: usize, out: f64, up: f64) {
    a.out[side] += out;
    a.up[side] += up;
}

// ---------------------------------------------------------------- surfing

const SURF_END: f64 = 8.0;
/// The jump on the board.
const LEAP: (f64, f64) = (4.6, 5.4);

/// How high the board is over the floor, the water under it included.
fn swell(t: f64) -> f64 {
    let on = hold(t, 0.15, 7.45, 0.3);
    on * (9.0 + 2.0 * (t * 7.0).sin()) + 22.0 * bump(t, LEAP.0, LEAP.1)
}

fn surfs(t: f64) -> Pose {
    let mut a = act(t, SURF_END);
    let ride = hold(t, 0.5, 7.3, 0.35);
    let proud = hold(t, 2.6, 4.4, 0.3);
    let wave = (t * TAU / 1.1).sin() * (1.0 - proud);
    let leap = bump(t, LEAP.0, LEAP.1);
    a.hop(&[(0.1, 0.6, 14.0), (7.3, 7.7, 8.0)]);
    a.sq = 1.0 - ride * 0.14 + 0.16 * proud + 0.12 * leap
        - 0.18 * bump(t, 4.4, 4.62)
        - 0.2 * bump(t, 5.32, 5.62);
    a.lean = ride * (0.2 * wave - 0.07 * proud);
    a.shake = ride * 5.0 * wave;
    a.spread = ride * 8.0;
    arms(&mut a, 0, ride * 5.0, ride * (10.0 + 12.0 * wave));
    arms(&mut a, 1, ride * 5.0, ride * (10.0 - 12.0 * wave));
    // One arm points ahead, the other one is thrown back and up.
    arms(&mut a, 1, 5.0 * proud, -proud * 4.0);
    arms(&mut a, 0, -proud * 3.0, proud * 22.0);
    a.arm[1] += proud * 0.5;
    arms(&mut a, 0, 0.0, leap * 10.0);
    arms(&mut a, 1, 0.0, leap * 10.0);
    a.look = Vec2::new(ride * 3.0, -2.0 * proud);
    let eyes = if proud > 0.4 || leap > 0.3 {
        Happy
    } else {
        Dot
    };
    a.mood = [eyes; 2];
    let mut pose = a.pose();
    if t > 0.0 && t < SURF_END {
        let h = swell(t);
        pose.y += h;
        for foot in &mut pose.feet {
            foot.y += h;
        }
    }
    pose
}

/// A board with its nose up at the front.
fn board(stage: &mut Stage<'_, '_>, size: f64, y: f64, tip: f64) {
    if size <= 0.05 {
        return;
    }
    let half = 46.0 * size;
    let x = CX + stage.pose.x * 0.5;
    let mut u = -half;
    while u < half {
        let v = u / half;
        let nose = 11.0 * ((v - 0.55) / 0.45).max(0.0).powi(2);
        let thin = if v.abs() > 0.88 { 2.0 } else { 0.0 };
        let top = (y - nose + tip * v + thin).min(FLOOR - 8.0 + thin);
        stage.brush.bar(x + u, top, 2, 3, WHITE);
        let under = if thin > 0.0 { 2 } else { 4 };
        stage.brush.bar(x + u, top + 3.0, 2, under, TEAL);
        u += 2.0;
    }
}

/// Speed lines that trail behind.
fn wind(stage: &mut Stage<'_, '_>, strength: f64, high: f64) {
    let t = stage.t;
    for k in 0..6 {
        let u = (t * (1.6 + 0.5 * chance(k, 1)) + chance(k, 2)).fract();
        let long = (10.0 + 16.0 * chance(k, 3)) * strength * (PI * u).sin();
        let x = CX - 34.0 - 62.0 * u;
        let y = FLOOR - 8.0 - high * (k as f64 + 0.5) / 6.0;
        if long > 3.0 {
            stage.brush.bar(x - long, y, long as i32, 2, FOAM);
        }
    }
}

fn wake(stage: &mut Stage<'_, '_>) {
    let ride = hold(stage.t, 0.4, 7.4, 0.3);
    wind(stage, ride, 66.0);
}

fn surfed(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.12, 7.55);
    let tip = 3.0 * (t * TAU / 1.1).sin() - 6.0 * bump(t, LEAP.0, LEAP.1);
    board(stage, size, FLOOR - swell(t) - 1.0, tip);
    let in_water = t > 0.5 && t < 7.2 && !(LEAP.0 + 0.1..LEAP.1 - 0.1).contains(&t);
    if in_water {
        // Spray thrown back from the tail, and foam along the water.
        for k in 0..12 {
            let u = (t * 1.9 + k as f64 / 12.0).fract();
            let far = 10.0 + 52.0 * u * (0.6 + 0.4 * chance(k, 4));
            let up = (10.0 + 26.0 * chance(k, 5)) * bump(u, 0.0, 1.15);
            if u < 0.9 {
                let color = if k % 3 == 0 { WHITE } else { WATER };
                let s = if u < 0.5 { 4 } else { 2 };
                stage
                    .brush
                    .bar(CX - 40.0 - far, FLOOR - 6.0 - up, s, s, color);
            }
        }
        for k in 0..9 {
            let x = CX - 52.0 + 13.0 * k as f64 - (t * 60.0 + 7.0 * k as f64) % 13.0;
            let r = 3.0 + 2.0 * (t * 11.0 + k as f64 * 2.0).sin();
            stage.brush.bar(x, FLOOR - r, 8, r as i32, WATER);
            stage.brush.bar(x + 2.0, FLOOR - r - 2.0, 4, 2, WHITE);
        }
    }
    // Splash of the landing.
    if let Some(u) = life(t, LEAP.1 - 0.05, 0.4) {
        stage.brush.kick(CX, FLOOR, u, 52.0, 6);
    }
    if let Some(u) = life(t, 7.5, 0.4) {
        let puff = Puff {
            r: 9.0,
            ..Puff::SMOKE
        };
        stage.brush.puff(CX, FLOOR - 4.0, u, &puff);
    }
}

// ---------------------------------------------------------------- holding on

/// How flat the pet lies, 0 to 1.
fn flat(t: f64) -> f64 {
    sample(
        t,
        &[
            (0.1, 0.0, Both),
            (0.45, 1.0, Over),
            (6.3, 1.0, Both),
            (6.6, 0.55, Out),
            (6.9, 0.6, Both),
            (7.25, 0.0, Over),
        ],
    )
}

/// How far it slipped back.
fn slip(t: f64) -> f64 {
    sample(
        t,
        &[
            (3.0, 0.0, Both),
            (3.3, 9.0, Out),
            (3.6, 9.0, Both),
            (3.8, 22.0, Out),
            (4.4, 22.0, Both),
            (4.6, 14.0, Out),
            (4.8, 14.0, Both),
            (5.0, 6.0, Out),
            (5.2, 6.0, Both),
            (5.45, 0.0, Out),
        ],
    )
}

/// Lying down the rig cannot, so the scene paints it meanwhile.
fn clings(t: f64) -> Pose {
    let mut pose = act(t, SURF_END).pose();
    if t > 0.1 && t < 7.25 {
        pose.hidden = 1.0;
    }
    pose
}

fn gale(stage: &mut Stage<'_, '_>) {
    let strength = hold(stage.t, 0.2, 6.5, 0.3);
    wind(stage, strength, 58.0);
}

fn clung(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if stage.pose.hidden > 0.5 {
        lying(stage);
    }
    if let Some(u) = life(t, 7.2, 0.6) {
        let puff = Puff {
            r: 9.0,
            n: 4,
            ..Puff::SMOKE
        };
        stage
            .brush
            .puff(CX + 46.0 + 8.0 * u, FLOOR - 36.0, u, &puff);
    }
}

fn lying(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let p = stage.palette;
    let (skin, shadow) = (p.body & 0xFF_FFFF, p.shadow & 0xFF_FFFF);
    let f = flat(t);
    let low = f.clamp(0.0, 1.0);
    let back = slip(t);
    let flutter = low * (1.0 - 0.6 * part(t, 6.0, 6.5));
    let sq = 1.0 - 0.38 * f;
    let (w, h) = (sq.powf(-0.55), sq);
    let x = CX - back - 6.0 * low;
    let bottom = FLOOR - 15.0 + 12.0 * low;
    let middle = bottom - 15.0 * h;
    // Legs: down at first, then streaming behind like two ribbons.
    for (i, toe) in [-25.0, -15.0, 10.0, 20.0].into_iter().enumerate() {
        let stand = x + toe + 2.5;
        let row = [-20.0, -4.0][i % 2];
        let hip = Vec2::new(
            stand + (x - 30.0 * w + 6.0 - stand) * low,
            bottom + row * low,
        );
        let long = 15.0 + 19.0 * low;
        let mut last = hip;
        for n in 1..=8 {
            let u = f64::from(n) / 8.0;
            let flap = flutter * 6.0 * u * (t * 23.0 - u * 6.0 + (i % 2) as f64 * 1.4).sin();
            let y = hip.y + 15.0 * u * (1.0 - low) - 6.0 * u * flutter + flap;
            let next = Vec2::new(hip.x - long * u * low, y.min(FLOOR - 3.0));
            stage.brush.line(last, next, 6, shadow);
            last = next;
        }
    }
    let doll = Doll {
        mood: if t > 6.6 { Flat } else { Squeeze },
        look: Vec2::new(3.0 * low, 0.0),
        ..Doll::STANDING
    };
    let colors = [p.body, p.shadow, p.highlight, p.eyes];
    stage.brush.figure(x, middle, 62.0, 0.0, |u, v| {
        // The rear end is lifted by the wind and flaps.
        let rear = ((12.0 - u) / (42.0 * w)).clamp(0.0, 1.0);
        let wave = 5.0 * rear * (t * 19.0 + rear * 5.0).sin() + 7.0 * rear;
        let (u, v) = (u / w, (v - flutter * wave) / h);
        if u.abs() >= 30.0 || v < -15.0 {
            return None;
        }
        doll.cell(u, v).map(|c| colors[c] & 0xFF_FFFF)
    });
    // Arms: from the sides to the ground ahead, where they hold on.
    let grab = bump(t, 4.4, 4.6).max(bump(t, 5.2, 5.45));
    for side in [0, 1] {
        let near = side as f64;
        let rest = if side == 0 { -35.0 } else { 35.0 };
        let stand = Vec2::new(x + rest, middle - 5.0);
        let mix = |a: Vec2, b: Vec2| Vec2::new(a.x + (b.x - a.x) * low, a.y + (b.y - a.y) * low);
        let front = x + 30.0 * w;
        let high = middle - 1.0 - 7.0 * near;
        let lifted = if (t * 2.5) as usize % 2 == side {
            9.0 * grab
        } else {
            0.0
        };
        let shoulder = mix(stand, Vec2::new(front - 12.0, high));
        let elbow = mix(stand, Vec2::new(front + 8.0 + 12.0 * near, high - lifted));
        let palm = mix(
            stand,
            Vec2::new(front + 14.0 + 14.0 * near, FLOOR - 5.0 - lifted),
        );
        // A dark underside sets the arm off the body.
        let under = |v: Vec2| Vec2::new(v.x, v.y + 2.0);
        stage.brush.line(under(shoulder), under(elbow), 8, shadow);
        stage.brush.line(shoulder, elbow, 8, skin);
        stage.brush.line(elbow, palm, 8, skin);
        stage.brush.bar(palm.x - 4.0, palm.y - 3.0, 10, 8, skin);
        if low > 0.9 {
            stage.brush.bar(palm.x - 4.0, palm.y + 3.0, 10, 2, shadow);
        }
    }
    // Scratches where the hands slid.
    if back > 2.0 && t < 5.6 {
        let from = CX - 6.0 + 30.0 * w + 32.0;
        for (dx, dy) in [(0.0, 4.0), (9.0, 2.0)] {
            stage.brush.bar(
                from - back + dx + 8.0,
                FLOOR - dy,
                back as i32,
                2,
                WOOD_DARK,
            );
        }
    }
    // Sweat flies back.
    if t > 0.8 && t < 6.2 {
        for k in 0..3 {
            let u = (t * 1.4 + k as f64 / 3.0).fract();
            let y = middle - 26.0 - 12.0 * bump(u, 0.0, 1.0) + 6.0 * k as f64;
            stage.brush.drop(x + 14.0 - 66.0 * u, y);
        }
    }
}

// ---------------------------------------------------------------- dizzy

const DIZZY_END: f64 = 4.0;

fn dizzy(t: f64) -> Pose {
    let mut a = act(t, DIZZY_END);
    let spin = hold(t, 0.0, 2.75, 0.35);
    let phase = t * TAU / 0.95;
    let tip = hold(t, 1.65, 2.35, 0.25);
    let shake = hold(t, 2.7, 3.25, 0.08);
    a.shake = spin * 9.0 * phase.sin() - 12.0 * tip + 5.0 * shake * (t * 38.0).sin();
    a.lean = spin * 0.2 * phase.cos() - 0.42 * tip;
    a.sq = 1.0 - spin * 0.07 * (1.0 + (phase * 2.0).cos()) / 2.0 + 0.1 * bump(t, 3.2, 3.6);
    a.spread = 6.0 * spin;
    a.feet[2] = 9.0 * tip;
    a.feet[3] = 13.0 * tip;
    let turn = spin * 5.0 * phase.sin();
    let flail = 8.0 * tip * (t * 26.0).sin();
    arms(&mut a, 0, 3.0 * spin, turn + tip * 4.0);
    arms(&mut a, 1, 3.0 * spin, -turn + tip * 16.0 + flail);
    a.hop(&[(3.3, 3.65, 9.0)]);
    let eyes = match () {
        () if t > 3.3 && t < 3.8 => Happy,
        () if (2.7..3.3).contains(&t) => Squeeze,
        () => Dot,
    };
    a.mood = [eyes; 2];
    a.pose()
}

const SPIRAL: [&str; 6] = ["XXXXXX", ".....X", "XXXX.X", "X..X.X", "X....X", "XXXXXX"];
const BIRD: [[&str; 5]; 2] = [
    ["X....X..", "XX..XX..", ".XXXXXE.", "..XXXXXY", "...XX..."],
    ["........", "......E.", "XXXXXXXY", ".XXXXXX.", "XX..XX.."],
];

/// Stars and a bird that circle the head, the far half or the near one.
fn halo(stage: &mut Stage<'_, '_>, front: bool) {
    let t = stage.t;
    let size = pop(t, 0.15, 3.3);
    if size <= 0.0 {
        return;
    }
    let head = stage.head();
    for k in 0..4 {
        let angle = t * 4.4 + k as f64 * TAU / 4.0;
        if (angle.sin() > 0.0) != front {
            continue;
        }
        let x = head.x + 40.0 * angle.cos() * size;
        let y = head.y - 9.0 + 11.0 * angle.sin();
        if k == 0 {
            let wings = &BIRD[(t * 9.0) as usize % 2];
            let art = Art::new(wings, &[(b'X', BLUE), (b'E', INK), (b'Y', GOLD)]);
            // It flies the way it circles.
            stage.brush.art(x, y, &art.flip(angle.sin() > 0.0));
        } else {
            stage.brush.star(x, y, if front { 3 } else { 2 }, GOLD);
        }
    }
}

fn dizzied(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.15..2.7).contains(&t) {
        let skin = stage.palette.body & 0xFF_FFFF;
        for side in [0, 1] {
            let e = stage.eye(side);
            stage.brush.bar(e.x, e.y - 1.0, 5, 12, skin);
            let way = if side == 0 { 1.0 } else { -1.0 };
            let turn = (t * 9.0).floor() * way * PI / 2.0;
            let art = Art::new(&SPIRAL, &[(b'X', INK)]).turn(turn);
            stage.brush.art(e.x + 2.0, e.y + 5.0, &art);
        }
    }
    halo(stage, true);
}

// ---------------------------------------------------------------- the pointer

const POINTER_END: f64 = 7.0;

/// The point of the mouse on the canvas.
fn mouse() -> Vec2 {
    Vec2::new(CX + POINTER_AT.0, FLOOR + POINTER_AT.1)
}

/// Where `way` says at `t`, on foot between the moments of `walks`.
fn walk(a: &mut Act, t: f64, way: &[Key], walks: &[(f64, f64)]) {
    a.x = sample(t, way);
    for &(from, to) in walks {
        a.stride((from, to), (sample(from, way), sample(to, way)));
    }
}

fn pokes(t: f64) -> Pose {
    const WAY: &[Key] = &[
        (0.35, 0.0, Both),
        (0.95, -36.0, Both),
        (3.75, -36.0, Both),
        (4.15, -54.0, Out),
        (4.9, -54.0, Both),
        (5.35, -24.0, Both),
        (6.55, -24.0, Both),
        (6.95, 0.0, Both),
    ];
    let mut a = act(t, POINTER_END);
    walk(&mut a, t, WAY, &[(0.35, 0.95), (4.9, 5.35), (6.55, 6.95)]);
    a.hop(&[(3.75, 4.15, 18.0)]);
    let watch = hold(t, 0.1, 6.1, 0.2);
    let tilt = hold(t, 1.05, 1.9, 0.25);
    a.look = Vec2::new(5.0 * watch, 3.0 * watch);
    a.lean = -0.2 * tilt + 0.1 * hold(t, 2.2, 3.7, 0.2) - 0.14 * hold(t, 4.15, 4.85, 0.15);
    // The arm with the stick.
    let armed = hold(t, 1.9, 3.85, 0.2);
    arms(&mut a, 1, 2.0 * armed, 5.0 * armed);
    a.sq = 1.0 - 0.1 * bump(t, 4.1, 4.4) + 0.08 * bump(t, 3.75, 3.95);
    // A hand waved before the arrow.
    let wave = hold(t, 5.3, 6.1, 0.15);
    if wave > 0.0 {
        let y = FLOOR - 42.0 + 16.0 * (t * 12.0).sin();
        a.touch(1, Vec2::new(mouse().x - 7.0, y), wave);
    }
    let shrug = hold(t, 6.1, 6.6, 0.15);
    for side in [0, 1] {
        arms(&mut a, side, 4.0 * shrug, 13.0 * shrug);
    }
    a.sq += 0.07 * shrug;
    if (3.75..4.5).contains(&t) {
        a.open = 1.35;
    }
    a.mood = [if shrug > 0.3 { Flat } else { Dot }; 2];
    a.pose()
}

/// How far the stick is put out: its tip is at the arrow at 1.
fn jab(t: f64) -> f64 {
    sample(
        t,
        &[
            (2.15, 0.0, Both),
            (2.55, 1.0, In),
            (2.8, 0.35, Out),
            (3.05, 0.3, Both),
            (3.4, 1.0, In),
            (3.55, 1.0, Both),
            (3.75, 0.0, Out),
        ],
    )
}

fn poked(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let asks = pop(t, 1.0, 2.0);
    if asks > 0.0 {
        let head = stage.head();
        let art = Art::new(&QUESTION, &[(b'X', GOLD)])
            .sign()
            .size(1.5 * asks, 1.5 * asks);
        stage.brush.art(head.x + 6.0, head.y - 17.0, &art);
    }
    let size = pop(t, 1.8, 4.05);
    if size > 0.0 {
        let hand = stage.palm(1);
        let point = mouse();
        let u = jab(t);
        // Held up first, then down to the point.
        let rest = Vec2::new(hand.x + 16.0, hand.y - 18.0);
        let ready = part(t, 1.95, 2.2);
        let near = Vec2::new(point.x - 9.0, point.y - 1.0);
        let aim = Vec2::new(
            rest.x + (near.x - rest.x) * ready + 8.0 * u,
            rest.y + (near.y - rest.y) * ready + u,
        );
        let tip = Vec2::new(
            hand.x + (aim.x - hand.x) * size,
            hand.y + (aim.y - hand.y) * size,
        );
        stage.brush.line(hand, tip, 4, WOOD);
        stage
            .brush
            .line(hand, Vec2::new(tip.x, tip.y - 2.0), 2, 0xD9A066);
        stage.brush.bar(tip.x - 2.0, tip.y - 2.0, 4, 4, WOOD_DARK);
        stage.arm(1);
    }
    // A touch: a little spark beside the point.
    for touch in [2.55, 3.4] {
        if let Some(u) = life(t, touch, 0.28) {
            let p = mouse();
            let far = 5.0 + 9.0 * u;
            for (dx, dy) in [(-0.3, -1.0), (0.7, -0.8), (-1.0, -0.4)] {
                stage.brush.bar(p.x + dx * far, p.y + dy * far, 3, 3, GOLD);
            }
        }
    }
    if (4.3..5.1).contains(&t) {
        let head = stage.head();
        let y = head.y + 4.0 + 10.0 * part(t, 4.3, 5.1);
        stage.brush.drop(head.x - 36.0, y);
    }
}

/// How much the pet rests on the arrow.
fn rests(t: f64) -> f64 {
    sample(
        t,
        &[
            (0.8, 0.0, Both),
            (1.25, 1.0, Both),
            (3.3, 1.0, Both),
            (3.5, 0.0, In),
            (5.2, 0.0, Both),
            (5.65, 1.0, Both),
            (6.25, 1.0, Both),
            (6.55, 0.0, Both),
        ],
    )
}

fn leans(t: f64) -> Pose {
    const WAY: &[Key] = &[
        (0.2, 0.0, Both),
        (0.75, -12.0, Both),
        (6.55, -12.0, Both),
        (6.95, 0.0, Both),
    ];
    let mut a = act(t, POINTER_END);
    walk(&mut a, t, WAY, &[(0.2, 0.75), (6.55, 6.95)]);
    let lean = rests(t);
    let fall = hold(t, 3.3, 3.95, 0.18);
    let round = hold(t, 4.1, 5.2, 0.12);
    let glance = sample(
        t,
        &[
            (4.15, 0.0, Both),
            (4.3, -6.0, Out),
            (4.6, -6.0, Both),
            (4.75, 6.0, Out),
            (5.05, 6.0, Both),
            (5.2, 0.0, Both),
        ],
    );
    a.sq = 1.0 - 0.04 * lean - 0.22 * bump(t, 3.35, 3.75) + 0.12 * bump(t, 3.7, 4.1);
    a.look = Vec2::new(
        glance - 2.0 * lean + 4.0 * fall,
        -2.0 * lean + 3.0 * fall - round,
    );
    a.hop(&[(3.75, 4.05, 9.0)]);
    if (3.35..4.1).contains(&t) {
        a.open = 1.35;
    }
    let eyes = if lean > 0.6 && round < 0.5 {
        Happy
    } else {
        Dot
    };
    a.mood = [eyes; 2];
    if lean > 0.0 {
        a.touch(1, Vec2::new(mouse().x + 1.0, mouse().y - 3.0), lean);
    }
    a.up[1] -= 12.0 * bump(t, 3.35, 3.75);
    arms(&mut a, 0, 2.0 * fall, 20.0 * fall);
    let mut pose = a.pose();
    if t > 0.0 && t < POINTER_END {
        // The head goes towards the arm; the legs cross.
        pose.skew = 0.3 * lean + 0.42 * fall;
        pose.lean += 0.06 * lean + 0.2 * fall;
        pose.feet[0].x += 13.0 * lean;
        pose.feet[1].x -= 5.0 * lean;
        pose.feet[0].y += 4.0 * lean;
    }
    pose
}

/// Three leaps, each one higher than the one before.
const LEAPS: [(f64, f64, f64); 3] = [(1.0, 1.4, 22.0), (1.85, 2.3, 32.0), (2.85, 3.4, 48.0)];

fn stretches(t: f64) -> Pose {
    let mut a = act(t, POINTER_END);
    let watch = hold(t, 0.1, 6.0, 0.25);
    a.look = Vec2::new(0.0, -4.5 * watch);
    a.hop(&LEAPS);
    for (from, to, high) in LEAPS {
        let up = hold(t, from - 0.08, to + 0.04, 0.1);
        for side in [0, 1] {
            arms(&mut a, side, 0.0, (12.0 + 0.14 * high) * up);
        }
        a.sq -= 0.13 * bump(t, from - 0.26, from) + 0.11 * bump(t, to - 0.02, to + 0.22);
        a.sq += 0.08 * bump(t, from, to);
    }
    // Hands on the hips, so to speak. And then, nicely.
    let thinks = hold(t, 3.7, 4.5, 0.15);
    a.lean -= 0.1 * thinks;
    let calls = hold(t, 4.55, 5.9, 0.15);
    arms(
        &mut a,
        1,
        calls * (1.0 + 2.5 * (t * 14.0).sin()),
        calls * (17.0 + 3.0 * (t * 14.0).sin()),
    );
    let shrug = hold(t, 6.0, 6.6, 0.15);
    for side in [0, 1] {
        arms(&mut a, side, 4.0 * shrug, 12.0 * shrug);
    }
    a.mood = [match t {
        _ if (2.85..3.4).contains(&t) => Squeeze,
        _ if thinks > 0.4 || shrug > 0.4 => Flat,
        _ if calls > 0.4 => Happy,
        _ => Dot,
    }; 2];
    a.pose()
}

fn stretched(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for (_, lands, high) in LEAPS {
        if let Some(u) = life(t, lands, 0.4) {
            stage.brush.kick(CX, FLOOR, u, 14.0 + 0.3 * high, 4);
        }
    }
    let head = stage.head();
    let asks = pop(t, 3.65, 4.5);
    if asks > 0.0 {
        let art = Art::new(&QUESTION, &[(b'X', GOLD)])
            .sign()
            .size(1.5 * asks, 1.5 * asks);
        stage.brush.art(head.x + 6.0, head.y - 17.0, &art);
    }
    if (3.35..4.2).contains(&t) {
        let y = head.y + 4.0 + 12.0 * part(t, 3.35, 4.2);
        stage.brush.drop(head.x - 36.0, y);
    }
}

const NOTE: [&str; 6] = ["..XXX", "..X.X", "..X..", "..X..", "XXX..", "XXX.."];

fn leaned(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (1.35..3.3).contains(&t) || (5.7..6.3).contains(&t) {
        // A round mouth, and notes that float away.
        let x = stage.head().x + stage.pose.look.x;
        let y = f64::from(stage.body.top) + 23.0;
        stage.brush.bar(x - 3.0, y, 6, 6, INK);
    }
    for (k, born) in [1.4, 2.0, 2.6, 5.75].into_iter().enumerate() {
        if let Some(u) = life(t, born, 1.1) {
            let x = f64::from(stage.body.left) - 4.0 - 28.0 * u + 6.0 * (u * 9.0).sin();
            let y = f64::from(stage.body.top) + 12.0 - 40.0 * u;
            let color = if k % 2 == 0 { BLUE } else { TEAL };
            let size = pop(t, born, born + 1.1);
            let ink = [(b'X', color)];
            let art = Art::new(&NOTE, &ink).size(size, size);
            stage.brush.art(x, y, &art);
        }
    }
    let head = stage.head();
    stage
        .brush
        .bang(head.x, head.y - 6.0, pop(t, 3.35, 4.1), RED);
    if (3.7..4.9).contains(&t) {
        let y = head.y + 2.0 + 12.0 * part(t, 3.7, 4.9);
        stage.brush.drop(head.x - 34.0, y);
    }
}

// ---------------------------------------------------------------- hiding

const HIDE_END: f64 = 9.0;
/// So far the pet is gone behind the edge, hands and all.
const GONE: f64 = 86.0;

/// The first canvas column of the window.
fn edge() -> i32 {
    px(CX + EDGE_AT)
}

/// Looks round and tiptoes from the middle to behind the edge.
fn sneak(a: &mut Act, t: f64) {
    const LOOKS: &[Key] = &[
        (0.1, 0.0, Both),
        (0.25, -6.0, Out),
        (0.55, -6.0, Both),
        (0.7, 6.0, Out),
        (0.95, 6.0, Both),
        (1.1, 0.0, Both),
        (1.4, -4.0, Both),
        (2.4, -4.0, Both),
        (2.6, 3.0, Both),
    ];
    a.x = GONE * part(t, 1.1, 3.1);
    a.step = 9.0;
    a.stride((1.1, 3.1), (0.0, GONE));
    a.look.x = sample(t, LOOKS);
    let creeps = hold(t, 1.0, 3.2, 0.2);
    a.lean = 0.1 * creeps;
    for side in [0, 1] {
        arms(a, side, 2.0 * creeps, 9.0 * creeps);
    }
}

/// The sneaking pose, up on its toes.
fn tiptoe(a: &Act, t: f64) -> Pose {
    let mut pose = a.pose();
    pose.y += 4.0 * hold(t, 1.1, 3.1, 0.2);
    pose
}

/// Hidden from the rig once it is at the edge: the scene paints it, cut.
fn cut(mut pose: Pose, inside: bool) -> Pose {
    if inside || pose.x > 1.0 {
        pose.hidden = 1.0;
    }
    pose
}

/// A rectangle, as far as it is left of the window.
fn slab(stage: &mut Stage<'_, '_>, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    let w = w.min(edge() - x);
    stage.brush.rect(x, y, w, h, 0xFF00_0000 | rgb);
}

/// The pet as a double: middle, size, turn and face.
#[derive(Clone, Copy)]
struct Ghost {
    at: Vec2,
    size: (f64, f64),
    turn: f64,
    mood: Mood,
    look: Vec2,
    /// No eyes: a peeping pet has them drawn together.
    blank: bool,
    arms: [f64; 2],
}

impl Ghost {
    /// Where the rig would have the body.
    fn of(stage: &Stage<'_, '_>) -> Self {
        let body = stage.body;
        let size = (
            f64::from(body.width) / 60.0,
            f64::from(body.bottom - body.top) / 40.0,
        );
        Self {
            at: Vec2::new(
                f64::from(body.center),
                f64::from(body.bottom) - 15.0 * size.1,
            ),
            size,
            turn: 0.0,
            mood: Dot,
            look: stage.pose.look,
            blank: false,
            arms: [0, 1].map(|side| (stage.pose.hands[side].y / 15.0).clamp(0.0, 1.0)),
        }
    }

    /// A shape in the coordinates of the turned body, cut along the window.
    fn shape(&self, stage: &mut Stage<'_, '_>, cell: impl Fn(f64, f64) -> Option<u32>) {
        let (sin, cos) = self.turn.sin_cos();
        let middle = f64::from(px(self.at.x));
        let edge = f64::from(edge());
        stage
            .brush
            .figure(self.at.x, self.at.y, 62.0, self.turn, |u, v| {
                // Back to the screen.
                if middle + u * cos - v * sin >= edge {
                    return None;
                }
                cell(u, v)
            });
    }

    /// The body and the arms.
    fn body(&self, stage: &mut Stage<'_, '_>) {
        let p = stage.palette;
        let colors = [p.body, p.shadow, p.highlight, p.eyes];
        let doll = Doll {
            mood: self.mood,
            look: self.look,
            blank: self.blank,
            arms: self.arms,
            ..Doll::STANDING
        };
        let (w, h) = self.size;
        self.shape(stage, |u, v| {
            let (u, v) = (u / w, v / h);
            if v < -15.0 {
                return None;
            }
            doll.cell(u, v).map(|c| colors[c] & 0xFF_FFFF)
        });
    }

    /// Two eyes close to the back side, for a peep.
    fn peep(&self, stage: &mut Stage<'_, '_>, shut: bool) {
        let ink = stage.palette.eyes & 0xFF_FFFF;
        let (look, high) = (self.look, 10.0 * self.size.1);
        self.shape(stage, |u, v| {
            let up = v - high + look.y;
            let eye = [-21.0, -6.0].into_iter().any(|at| {
                let x = u - at - look.x * 0.5;
                if shut {
                    x.abs() < 4.0 && up.abs() < 1.0
                } else {
                    x.abs() < 2.5 && up.abs() < 5.0
                }
            });
            eye.then_some(ink)
        });
    }

    /// Legs from the belly to the soles of the pose.
    fn legs(stage: &mut Stage<'_, '_>) {
        let shadow = stage.palette.shadow & 0xFF_FFFF;
        let (width, center, bottom) = (stage.body.width, stage.body.center, stage.body.bottom);
        for (i, toe) in [-25.0, -15.0, 10.0, 20.0].into_iter().enumerate() {
            let foot = stage.pose.feet[i];
            let sole = px(CX + toe + foot.x);
            let floor = px(FLOOR - foot.y);
            let hip = center + px(toe * f64::from(width) / 60.0);
            let top = (bottom - 1).min(floor - 5);
            let rows = ((floor - top) / 5).max(1);
            for n in 0..rows {
                let y = top + (floor - top) * n / rows;
                let next = top + (floor - top) * (n + 1) / rows;
                let x = hip + (sole - hip) * (n + 1) / rows;
                slab(stage, x, y, 5, next - y, shadow);
            }
        }
    }

    fn whole(&self, stage: &mut Stage<'_, '_>) {
        Self::legs(stage);
        self.body(stage);
    }
}

/// The two peeps, the second one low.
const PEEPS: [(f64, f64); 2] = [(3.5, 4.9), (5.15, 6.55)];
/// So much of the body is out for a peep.
const SHOWS: f64 = 34.0;
const BACK: f64 = 6.8;

fn peeps(t: f64) -> Pose {
    let mut a = act(t, HIDE_END);
    if t < 3.3 {
        sneak(&mut a, t);
        return cut(tiptoe(&a, t), false);
    }
    if t < BACK {
        let out: f64 = PEEPS
            .iter()
            .map(|&(from, to)| {
                Over.at(part(t, from, from + 0.3)) * (1.0 - In.at(part(t, to - 0.22, to)))
            })
            .sum();
        a.x = GONE - (GONE - (EDGE_AT + 30.0 - SHOWS)) * out;
        a.sq = 1.0 - 0.3 * hold(t, 5.05, 6.6, 0.1);
        return cut(a.pose(), true);
    }
    // Comes out giggling.
    a.x = GONE * (1.0 - Both.at(part(t, BACK, 8.1)));
    a.stride((BACK, 8.1), (GONE, 0.0));
    let giggle = hold(t, 6.9, 8.6, 0.2);
    a.sq = 1.0 - 0.07 * giggle * (1.0 - (t * 24.0).cos()) / 2.0;
    for side in [0, 1] {
        arms(&mut a, side, giggle, 7.0 * giggle);
    }
    a.mood = [if giggle > 0.3 { Happy } else { Dot }; 2];
    cut(a.pose(), false)
}

/// Little strokes of laughter beside the head.
fn giggles(stage: &mut Stage<'_, '_>, at: Vec2, from: f64) {
    for k in 0..3 {
        if let Some(u) = life(stage.t, from + 0.28 * k as f64, 0.6) {
            let x = at.x - 10.0 * k as f64 - 10.0 * u;
            let y = at.y - 6.0 - 16.0 * u + 4.0 * (k % 2) as f64;
            stage.brush.bar(x, y, 3, 7, GOLD);
            stage.brush.bar(x - 7.0, y + 4.0, 3, 6, GOLD);
        }
    }
}

fn peeped(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    if stage.pose.hidden > 0.5 {
        let mut ghost = Ghost::of(stage);
        if (3.3..BACK).contains(&t) {
            // The head comes first, tipped out of the window.
            ghost.turn = 0.16;
            ghost.blank = true;
            let second = t > 5.0;
            let glance = sample(
                t,
                &[
                    (3.95, -5.0, Both),
                    (4.1, 0.0, Out),
                    (5.6, -5.0, Both),
                    (5.75, 1.0, Out),
                ],
            );
            ghost.look = Vec2::new(glance, if second { -2.0 } else { 0.0 });
            Ghost::legs(stage);
            ghost.body(stage);
            let shut = (4.3..4.42).contains(&t) || (6.0..6.1).contains(&t);
            ghost.peep(stage, shut);
        } else {
            ghost.mood = if t > BACK { Happy } else { Dot };
            ghost.whole(stage);
        }
    }
    if t > 7.5 {
        giggles(stage, Vec2::new(head.x - 30.0, head.y + 2.0), 7.5);
    }
}

/// The arm, the foot, the whole pet, the fall and getting up again.
const WAVES: (f64, f64) = (3.2, 4.4);
const KICKS: (f64, f64) = (4.55, 5.65);
const BOO: f64 = 5.8;
const FALLS: f64 = 6.5;
const LANDS: f64 = 6.85;
const RISES: f64 = 7.35;
const UP: f64 = 7.85;

fn teases(t: f64) -> Pose {
    let mut a = act(t, HIDE_END);
    if t < 3.1 {
        sneak(&mut a, t);
        return cut(tiptoe(&a, t), false);
    }
    if t < BOO {
        a.x = GONE;
        return cut(a.pose(), true);
    }
    // Brushes itself down.
    let dust = hold(t, UP, 8.7, 0.12);
    a.sq = 1.0 - 0.1 * bump(t, RISES + 0.3, UP + 0.15);
    for side in [0, 1] {
        let pat = (t * 22.0 + side as f64 * PI).sin().max(0.0);
        a.over[side] = dust * (8.0 + 8.0 * pat);
        a.up[side] -= dust * (4.0 + 8.0 * pat);
    }
    a.look.y = 4.0 * dust;
    let eyes = match () {
        () if t > 8.55 => Happy,
        () if t > UP => Flat,
        () => Dot,
    };
    a.mood = [eyes; 2];
    let mut pose = a.pose();
    if t < UP {
        pose.hidden = 1.0;
    }
    pose
}

/// Out from the edge, and back.
fn reaches(t: f64, (from, to): (f64, f64)) -> f64 {
    if !(from..to).contains(&t) {
        return 0.0;
    }
    Over.at(part(t, from, from + 0.3)) * (1.0 - In.at(part(t, to - 0.2, to)))
}

/// Only an arm, waving, and then only a foot.
fn limbs_out(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let p = stage.palette;
    let (skin, shadow) = (p.body & 0xFF_FFFF, p.shadow & 0xFF_FFFF);
    let e = edge();
    let reach = reaches(t, WAVES);
    if reach > 0.0 {
        let swing = (t * 14.0).sin() * part(t, WAVES.0 + 0.2, WAVES.0 + 0.4);
        let long = px(30.0 * reach);
        let y = px(FLOOR) - 40;
        slab(stage, e - long, y, long, 10, skin);
        slab(stage, e - long, y + 10, long, 2, shadow);
        if long > 12 {
            // The forearm goes up and swings.
            let x = e - long;
            for n in 0..5 {
                let dx = px(swing * f64::from(n) * 2.2);
                slab(stage, x + dx, y - 5 * n, 9, 9, skin);
            }
            let dx = px(swing * 11.0);
            slab(stage, x + dx - 3, y - 35, 15, 14, skin);
        }
    }
    let reach = reaches(t, KICKS);
    if reach > 0.0 {
        let wiggle = (t * 19.0).sin();
        let long = px(28.0 * reach);
        let y = px(FLOOR) - 26 + px(3.0 * wiggle);
        slab(stage, e - long, y, long, 11, shadow);
        let tip = px(5.0 * wiggle);
        slab(stage, e - long - 10, y - 9 + tip, 12, 22, shadow);
        slab(stage, e - long - 10, y - 9 + tip, 12, 3, skin);
    }
}

/// A wide half moon with teeth.
fn grin(stage: &mut Stage<'_, '_>, ghost: &Ghost) {
    ghost.shape(stage, |u, v| {
        let inside = u.abs() < 11.0 && v < 1.0 && v > -9.0 + u * u / 20.0;
        inside.then_some(if v > -3.0 { WHITE } else { INK })
    });
}

fn teased(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if stage.pose.hidden > 0.5 && t < 3.3 {
        Ghost::of(stage).whole(stage);
    }
    limbs_out(stage);
    if (BOO..UP).contains(&t) {
        boo(stage);
    }
    dusts(stage);
}

/// Pats the dust off, left and right.
fn dusts(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for (k, from) in [7.9, 8.1, 8.3, 8.5].into_iter().enumerate() {
        if let Some(u) = life(t, from, 0.35) {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let puff = Puff {
                r: 7.0,
                n: 4,
                seed: k,
                ..Puff::SMOKE
            };
            let x = CX - 24.0 + side * (18.0 + 8.0 * u);
            // Never to the front: the window is there.
            let y = FLOOR - if k % 2 == 0 { 26.0 } else { 58.0 };
            stage.brush.puff(x, y, u, &puff);
        }
    }
}

/// Leans out, falls flat on its face and gets up.
fn boo(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let shadow = stage.palette.shadow & 0xFF_FFFF;
    let mut ghost = Ghost::of(stage);
    let x = sample(
        t,
        &[
            (BOO, 76.0, Both),
            (BOO + 0.3, 34.0, Over),
            (FALLS, 34.0, Both),
            (LANDS, -6.0, In),
            (RISES, -6.0, Both),
            (UP, 0.0, Both),
        ],
    );
    ghost.turn = sample(
        t,
        &[
            (BOO, 0.2, Both),
            (BOO + 0.3, 0.6, Over),
            (FALLS, 0.55, Both),
            (FALLS + 0.12, 0.42, Both),
            (LANDS, 1.2, In),
            (LANDS + 0.06, 0.0, Out),
        ],
    );
    let tall = sample(
        t,
        &[
            (FALLS + 0.12, 1.0, Both),
            (LANDS, 1.0, Both),
            (LANDS + 0.08, 0.42, Out),
            (LANDS + 0.2, 0.58, Out),
            (LANDS + 0.3, 0.5, In),
            (RISES, 0.5, Both),
            (RISES + 0.3, 1.12, Out),
            (UP, 1.0, Both),
        ],
    );
    ghost.size = (1.0 + (1.0 - tall).max(0.0) * 0.6, tall);
    // How far the feet are under the body again: 0 lies on the floor.
    let stands = sample(
        t,
        &[
            (FALLS, 1.0, Both),
            (LANDS, 0.0, In),
            (RISES, 0.0, Both),
            (RISES + 0.3, 1.0, Out),
        ],
    );
    let bottom = FLOOR - 15.0 * stands;
    ghost.at = Vec2::new(CX + x, bottom - 15.0 * tall);
    ghost.mood = match () {
        () if t < FALLS => Happy,
        () if t < RISES => Squeeze,
        () => Dot,
    };
    ghost.arms = [if t < LANDS { 1.0 } else { 0.0 }; 2];
    let lies = (LANDS..RISES + 0.1).contains(&t);
    let (sin, cos) = ghost.turn.sin_cos();
    for (i, toe) in [-22.5, -12.5, 12.5, 22.5].into_iter().enumerate() {
        if lies {
            // Up in the air behind it.
            let kick = (t * 20.0 + i as f64 * 2.0).sin();
            let top = px(bottom - 40.0 * tall);
            for n in 0..4 {
                let x = ghost.at.x + toe + 2.5 * kick * f64::from(n);
                slab(stage, px(x) - 2, top - 5 * n - 3, 5, 6, shadow);
            }
            let x = ghost.at.x + toe + 7.5 * kick;
            slab(stage, px(x) - 4, top - 21, 9, 5, shadow);
        } else {
            for n in 0..6 {
                let down = 15.0 + 2.8 * f64::from(n);
                let x = ghost.at.x + toe * cos + down * sin;
                let y = ghost.at.y - toe * sin + down * cos;
                let y = (px(y) - 2).min(px(FLOOR) - 5);
                slab(stage, px(x) - 2, y, 5, 5, shadow);
            }
        }
    }
    ghost.body(stage);
    if t < FALLS {
        grin(stage, &ghost);
        let size = pop(t, BOO + 0.3, FALLS);
        let art = Art::new(&TINY_HEART, &[(b'X', RED)]).size(size, size);
        stage
            .brush
            .art(f64::from(edge()) - 76.0, FLOOR - 66.0, &art);
    }
    if let Some(u) = life(t, LANDS, 0.45) {
        stage.brush.kick(CX - 12.0, FLOOR, u, 44.0, 8);
    }
    if (LANDS..RISES).contains(&t) {
        for k in 0..3 {
            let angle = t * 8.0 + k as f64 * TAU / 3.0;
            let x = ghost.at.x - 14.0 + 18.0 * angle.cos();
            let y = FLOOR - 56.0 + 5.0 * angle.sin();
            stage.brush.star(x, y, 3, GOLD);
        }
    }
}
