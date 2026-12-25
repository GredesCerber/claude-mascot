//! What a pet does with a window of the user's: it leafs through a folder,
//! reads along, knocks, polishes the pane. The window itself is never touched,
//! and what is in it nobody here knows: the papers are its own.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art, ALARM, QUESTION, TINY_HEART};
use super::social::whirl;
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{bump, part, sample, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
const CARD: u32 = 0xF2BC4B;
const CARD_DARK: u32 = 0xC98F2B;
const CARD_LIGHT: u32 = 0xF9DB8E;
const PAPER: u32 = 0xFFFDF5;
const PAPER_DARK: u32 = 0xD9D5C7;
const INK: u32 = 0x8D96A8;
const GOLD: u32 = 0xF6C343;

fn at(t: f64, end: f64) -> Act {
    let tracks = Tracks {
        end,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

/// Turned to the window behind it, and back again.
fn turned(act: &Act, t: f64, from: f64, to: f64) -> Pose {
    let mut pose = act.pose();
    whirl(&mut pose, PI * hold(t, from, to, 0.3));
    pose
}

fn question(stage: &mut Stage<'_, '_>, from: f64, to: f64) {
    let size = pop(stage.t, from, to);
    if size > 0.1 {
        let head = stage.head();
        let up = 18.0 + 2.0 * (stage.t * 5.0).sin();
        let art = Art::new(&QUESTION, &[(b'X', 0x5AA9F0)])
            .size(1.3 * size, 1.3 * size)
            .sign();
        stage.brush.art(head.x + 22.0, head.y - up, &art);
    }
}

// ------------------------------------------------------- leafs through a folder

pub(super) static LEAF: Scene = Scene {
    pose: leafs,
    front: folder,
    ..Scene::BARE
};
const LEAF_END: f64 = 6.6;
/// It is open between these moments; the pages go over one by one.
const READS: (f64, f64) = (1.1, 5.35);
const PAGE: f64 = 0.4;
const PAGES: usize = 7;
/// And there it stops: a picture.
const FOUND: f64 = 1.45 + PAGE * PAGES as f64;

fn leafs(t: f64) -> Pose {
    let mut act = at(t, LEAF_END);
    // Out of the window behind it, and back in there at the end.
    let behind = hold(t, 0.1, 0.72, 0.2) + hold(t, 5.6, 6.35, 0.2);
    act.lean -= 0.12 * behind;
    act.up[0] += 8.0 * behind;
    act.look.x -= 5.0 * behind;
    let held = hold(t, 0.62, 5.7, 0.16);
    for side in [0, 1] {
        let sign = [-1.0, 1.0][side];
        act.touch(side, Vec2::new(CX + sign * 33.0, 201.0), held);
    }
    let reads = hold(t, 0.95, 5.3, 0.2);
    act.look.y += 4.0 * reads;
    act.sq -= 0.03 * reads;
    // From line to line.
    let lines = ((t * 1.25).fract() - 0.5) * 8.0;
    act.look.x += lines * hold(t, 1.2, FOUND, 0.15);
    // A wet finger for every page.
    act.up[1] += 5.0 * hold(t, 1.35, FOUND, 0.1) * (PI * (t - 1.45) / PAGE).sin().abs();
    act.open += 0.3 * hold(t, FOUND + 0.05, FOUND + 0.5, 0.1);
    act.hop(&[(FOUND + 0.12, FOUND + 0.34, 6.0)]);
    act.mood = [match t {
        _ if (1.9..FOUND - 0.3).contains(&t) => Flat,
        _ if (FOUND + 0.3..5.5).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

/// A sheet lying in the folder: its lines, or the picture it was looking for.
fn page(stage: &mut Stage<'_, '_>, spine: Vec2, side: f64, wide: f64, n: usize) {
    let w = px(wide / 2.0) * 2;
    if w < 2 {
        return;
    }
    let left = if side < 0.0 {
        spine.x - f64::from(w)
    } else {
        spine.x
    };
    let b = &mut *stage.brush;
    b.bar(left, spine.y - 20.0, w, 18, PAPER);
    if w < 18 {
        b.bar(left, spine.y - 4.0, w, 2, PAPER_DARK);
        return;
    }
    if n == PAGES && side > 0.0 {
        // Is that me?
        let body = stage.palette.body;
        let (x, y) = (left + 6.0, spine.y - 15.0);
        b.bar(x, y, 14, 8, body);
        b.bar(x - 2.0, y + 2.0, 18, 2, body);
        for dx in [2.0, 10.0] {
            b.bar(x + dx, y + 2.0, 2, 2, 0x1B1B1B);
            b.bar(x + dx, y + 8.0, 2, 2, body);
        }
        return;
    }
    for j in 0..4 {
        let long = [16, 12, 18, 8][(n + j) % 4];
        let y = spine.y - 17.0 + 4.0 * j as f64;
        b.bar(left + 3.0, y, long.min(w - 6), 2, INK);
    }
}

fn folder(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.55, 5.95);
    if size < 0.15 {
        return;
    }
    // Up from behind the shoulder and down before the tummy.
    let k = Both.at(part(t, 0.55, 0.95)) * (1.0 - Both.at(part(t, 5.45, 5.9)));
    let spine = Vec2::new(
        CX + f64::from(stage.body.center) - 140.0 - 34.0 * (1.0 - k),
        FLOOR - 4.0 - 34.0 * (1.0 - k),
    );
    let open =
        Over.at(part(t, READS.0, READS.0 + 0.25)) * (1.0 - In.at(part(t, READS.1, READS.1 + 0.2)));
    let half = px((13.0 + 15.0 * open) * size / 2.0) * 2;
    let (w, tall) = (f64::from(half), px(12.0 * size) * 2);
    let top = spine.y - f64::from(tall);
    let b = &mut *stage.brush;
    b.bar(spine.x - w, top - 4.0, px(w * 0.35) * 2, 4, CARD_DARK);
    b.bar(spine.x - w, top, 2 * half, tall, CARD_DARK);
    b.bar(spine.x - w, top, 2 * half, tall - 2, CARD);
    b.bar(spine.x - w, top, 2 * half, 2, CARD_LIGHT);
    if open > 0.95 && size > 0.95 {
        let turned = ((t - 1.45) / PAGE).max(0.0);
        let done = (turned as usize).min(PAGES);
        page(stage, spine, -1.0, 25.0, done + 1);
        page(stage, spine, 1.0, 25.0, (done + 1).min(PAGES));
        if done < PAGES && turned > 0.0 {
            // The one on its way over stands up from the paper.
            let u = turned.fract();
            let angle = PI * Both.at((u / 0.7).min(1.0));
            let (side, wide) = (angle.cos(), 25.0 * angle.cos().abs());
            let up = Vec2::new(spine.x, spine.y - 5.0 * angle.sin());
            page(stage, up, side, wide, done + 2);
        }
        stage
            .brush
            .bar(spine.x - 1.0, top + 2.0, 2, tall - 4, PAPER_DARK);
    }
    if (0.62..5.7).contains(&t) {
        stage.arm(0);
        stage.arm(1);
    }
    for i in 0..3 {
        if let Some(u) = life(t, FOUND + 0.35 + 0.18 * f64::from(i), 0.8) {
            let head = stage.head();
            let x = head.x + 16.0 * f64::from(i - 1);
            let heart = Art::new(&TINY_HEART, &[(b'X', 0xF0718A)]);
            stage.brush.art(x, head.y - 6.0 - 24.0 * u, &heart);
        }
    }
}

// --------------------------------------------------- dives into a folder head on

pub(super) static DIVE: Scene = Scene {
    pose: dives,
    behind: |stage| pocket(stage, false),
    front: |stage| {
        pocket(stage, true);
        sheets(stage);
    },
    ..Scene::BARE
};
const DIVE_END: f64 = 5.8;
const POCKET: f64 = 52.0;
const DOWN: (f64, f64) = (1.0, 3.5);

fn dives(t: f64) -> Pose {
    let mut act = at(t, DIVE_END);
    act.look.x += 6.0 * hold(t, 0.1, 1.2, 0.15);
    act.open += 0.25 * hold(t, 0.4, 1.0, 0.1);
    let way = 20.0;
    act.x += way * (Both.at(part(t, 0.55, 0.85)) - Both.at(part(t, 4.3, 4.7)));
    act.stride((0.55, 0.85), (0.0, way));
    act.stride((4.3, 4.7), (way, 0.0));
    let down = hold(t, DOWN.0 - 0.1, DOWN.1, 0.2);
    act.lean += 0.34 * down;
    act.crouch += 5.0 * down;
    act.look.y += 4.0 * down;
    // Everything that is not it flies out over its shoulder.
    let busy = hold(t, 1.2, 3.3, 0.15);
    act.up[1] += busy * (9.0 + 9.0 * (t * 17.0).sin());
    act.up[0] += busy * (9.0 - 9.0 * (t * 17.0).sin());
    act.shake += 1.6 * busy * (t * 23.0).sin();
    act.feet[0] += 6.0 * busy * (t * 11.0).sin().max(0.0);
    let glad = hold(t, 3.5, 4.35, 0.12);
    act.up[1] += 21.0 * glad;
    act.up[0] += 15.0 * glad;
    act.hop(&[(3.55, 3.8, 9.0)]);
    act.sq += 0.05 * glad;
    // And what is that on its head?
    act.look.y -= 4.0 * hold(t, 4.45, 5.1, 0.12);
    act.mood = [match t {
        _ if (1.2..3.3).contains(&t) => Squeeze,
        _ if (3.5..4.4).contains(&t) => Happy,
        _ if (4.9..5.4).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    act.pose()
}

/// A folder as large as the pet stands on the floor, the front of it open.
fn pocket(stage: &mut Stage<'_, '_>, front: bool) {
    let t = stage.t;
    let size = pop(t, 0.12, 5.2);
    if size < 0.15 {
        return;
    }
    let jolt = 0.05 * hold(t, 1.2, 3.3, 0.1) * (t * 23.0).sin();
    let half = px(27.0 * size * (1.0 + jolt) / 2.0) * 2;
    let x = CX + POCKET - f64::from(half);
    let b = &mut *stage.brush;
    if front {
        let tall = px(13.0 * size) * 2;
        let y = FLOOR - f64::from(tall);
        b.bar(x - 2.0, y, 2 * half + 4, tall, CARD);
        b.bar(x - 2.0, y, 2 * half + 4, 2, CARD_LIGHT);
        b.bar(x - 2.0, FLOOR - 2.0, 2 * half + 4, 2, CARD_DARK);
        return;
    }
    let tall = px(19.0 * size) * 2;
    let y = FLOOR - f64::from(tall);
    b.bar(x, y - 6.0, px(f64::from(half) * 0.4) * 2, 6, CARD_DARK);
    b.bar(x, y, 2 * half, tall, CARD_DARK);
    for i in 0..3 {
        let dx = 5.0 + 7.0 * f64::from(i);
        let up = 6.0 - 3.0 * f64::from(i % 2);
        b.bar(x + dx, y - up + 6.0, 2 * half - 24, 14, PAPER);
        b.bar(x + dx, y - up + 6.0, 2 * half - 24, 2, PAPER_DARK);
    }
}

fn sheet(stage: &mut Stage<'_, '_>, x: f64, y: f64, turn: f64, size: f64) {
    const SHEET: [&str; 8] = [
        "PPPPPP", "PIIIPP", "PPPPPP", "PIIIIP", "PPPPPP", "PIIPPP", "PPPPPP", "DDDDDD",
    ];
    let colors = [(b'P', PAPER), (b'I', INK), (b'D', PAPER_DARK)];
    let art = Art::new(&SHEET, &colors).turn(turn).size(size, size);
    stage.brush.art(x, y, &art);
}

fn sheets(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for i in 0..9 {
        let from = 1.25 + 0.23 * i as f64;
        if let Some(u) = life(t, from, 1.15) {
            let far = 70.0 + 50.0 * chance(i, 1);
            let high = 92.0 + 46.0 * chance(i, 2);
            let x = CX + POCKET - 6.0 - far * u - 8.0 * (u * 9.0).sin() * u;
            let y = FLOOR - 26.0 - high * 4.0 * u * (1.0 - u) * 0.8;
            let y = (y + 18.0 * u * u).min(FLOOR - 9.0);
            let size = 1.0 - In.at(part(u, 0.85, 1.0));
            sheet(stage, x, y, 6.0 * u + i as f64, size);
        }
    }
    // The last one comes down on its head.
    if t > 3.75 {
        let head = stage.head();
        let falls = In.at(part(t, 3.75, 4.3));
        let slides = In.at(part(t, 5.05, 5.45));
        let y = head.y - 5.0 - 70.0 * (1.0 - falls) + 30.0 * slides;
        let x = head.x + 14.0 * (1.0 - falls) * (t * 9.0).sin() - 40.0 * slides;
        let turn = PI / 2.0 + 0.9 * (1.0 - falls) * (t * 7.0).sin() - 1.6 * slides;
        let size = 1.0 - In.at(part(t, 5.3, 5.45));
        sheet(stage, x, y, turn, size);
    }
}

// ----------------------------------------------------- reads what is in a window

const READ_END: f64 = 6.4;
const LINES: (f64, f64) = (0.7, 4.0);

pub(super) static READ: [Scene; 3] = [
    Scene {
        pose: |t| reads(t, 0),
        behind: line,
        front: |stage| question(stage, 4.5, 5.9),
        ..Scene::BARE
    },
    Scene {
        pose: |t| reads(t, 1),
        behind: line,
        front: |stage| {
            let head = stage.head();
            for (from, side) in [(4.6, -1.0), (4.95, 1.0), (5.3, -1.0)] {
                if let Some(u) = life(stage.t, from, 0.5) {
                    // Ha, ha, ha.
                    let far = 34.0 + 9.0 * u;
                    for dy in [-6.0, 2.0] {
                        let x = head.x + side * far;
                        stage.brush.bar(x - 3.0, head.y + 10.0 + dy, 6, 2, GOLD);
                    }
                }
            }
        },
        ..Scene::BARE
    },
    Scene {
        pose: |t| reads(t, 2),
        behind: line,
        front: |stage| {
            const ZED: [&str; 5] = ["XXXXX", "...X.", "..X..", ".X...", "XXXXX"];
            for i in 0..3 {
                if let Some(u) = life(stage.t, 3.5 + 0.45 * f64::from(i), 1.0) {
                    let head = stage.head();
                    let size = 0.6 + 0.6 * u;
                    let art = Art::new(&ZED, &[(b'X', 0x9FAABC)]).size(size, size).sign();
                    let x = head.x + 24.0 + 16.0 * u;
                    stage.brush.art(x, head.y - 6.0 - 26.0 * u, &art);
                }
            }
            let bang = pop(stage.t, 4.98, 5.6);
            let head = stage.head();
            stage.brush.bang(head.x, head.y - 10.0, bang, ALARM);
        },
        ..Scene::BARE
    },
];

/// Seconds for one line, the way back to the next one included.
const LINE: f64 = 0.82;

/// Where it is: a marker runs along over its head, line by line.
fn line(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(LINES.0..LINES.1 - 0.7).contains(&t) {
        return;
    }
    let at = (t - LINES.0) / LINE;
    let (row, u) = (at.floor(), at.fract());
    let long = px(54.0 * Both.at((u / 0.82).min(1.0))) * 2;
    let y = FLOOR - 92.0 + 9.0 * row;
    // The same way as the body goes.
    stage.brush.bar(CX - 54.0, y, long, 4, 0xE9C65B);
}

/// With the back to the user, from line to line. In the end it does not get
/// it, laughs about it, or has fallen asleep over it.
fn reads(t: f64, way: usize) -> Pose {
    let mut act = at(t, READ_END);
    let on = hold(t, LINES.0, LINES.1, 0.15);
    let line = (t - LINES.0) / LINE;
    let u = line.fract();
    let across = sample(
        u,
        &[(0.0, -1.0, Both), (0.82, 1.0, Both), (1.0, -1.0, Both)],
    );
    act.lean += 0.10 * on * across;
    act.sq += 0.05 * on * (0.5 - part(t, LINES.0, LINES.1));
    // A finger goes along, and later scratches the head.
    act.up[1] += on * (16.0 - 3.0 * line);
    let scratch = hold(t, 2.4, 3.6, 0.15);
    act.up[0] += scratch * (22.0 + 4.0 * (t * 21.0).sin());
    match way {
        0 => {
            let shrug = hold(t, 4.55, 5.8, 0.16);
            act.up[0] += 13.0 * shrug;
            act.up[1] += 13.0 * shrug;
            act.sq += 0.05 * shrug;
            act.lean += 0.09 * hold(t, 4.8, 5.6, 0.2);
            act.mood = [if (4.4..5.9).contains(&t) { Flat } else { Dot }; 2];
        }
        1 => {
            let laughs = hold(t, 4.45, 5.9, 0.12);
            act.sq += 0.05 * laughs * (t * 31.0).sin();
            act.lift += 2.0 * laughs * (t * 31.0).sin().max(0.0);
            act.lean -= 0.07 * laughs;
            act.over[1] += 18.0 * laughs;
            act.up[1] -= 9.0 * laughs;
            act.mood = [if (4.4..6.0).contains(&t) { Happy } else { Dot }; 2];
        }
        _ => {
            // Nods off with its nose on the pane.
            let off = hold(t, 3.3, 5.05, 0.5);
            act.sq -= 0.10 * off;
            act.crouch += 4.0 * off;
            act.lean += 0.07 * off * (1.0 + 0.4 * (t * 3.0).sin());
            act.up[0] *= 1.0 - off;
            act.hop(&[(5.0, 5.24, 9.0)]);
            act.open += 0.35 * hold(t, 5.02, 5.7, 0.08);
        }
    }
    let back = if way == 2 { 5.2 } else { 4.4 };
    turned(&act, t, 0.3, back)
}

// ------------------------------------------------------------- a magnifying glass

pub(super) static MAGNIFY: Scene = Scene {
    pose: searches,
    holds: |t| [false, (0.7..5.2).contains(&t)],
    front: lens,
    ..Scene::BARE
};
const MAGNIFY_END: f64 = 6.0;
/// It looks at the user through the glass.
const STARE: (f64, f64) = (3.2, 4.7);

fn searches(t: f64) -> Pose {
    let mut act = at(t, MAGNIFY_END);
    let held = hold(t, 0.35, 5.5, 0.2);
    let on = hold(t, 0.8, 3.1, 0.25);
    act.lean += 0.13 * on;
    act.crouch += 3.0 * on * (1.0 + (t * 4.0).sin());
    act.x += 9.0 * (Both.at(part(t, 1.0, 1.5)) - Both.at(part(t, 2.9, 3.3)));
    act.stride((1.0, 1.5), (0.0, 9.0));
    act.stride((2.9, 3.3), (9.0, 0.0));
    act.up[1] += 14.0 * held + 5.0 * on * (t * 4.0).sin();
    act.look.x += 7.0 * on;
    act.look.y += 2.0 * on * (t * 4.0).sin();
    // Over the eye with it.
    let stare = hold(t, STARE.0, STARE.1, 0.18);
    // The hand stays under the glass.
    act.over[1] += 6.0 * stare;
    act.up[1] -= 24.0 * stare;
    act.lean += 0.05 * stare * (t * 3.0).sin();
    act.open -= 0.25 * hold(t, 0.8, 3.1, 0.2);
    let eureka = hold(t, 4.85, 5.75, 0.12);
    act.up[0] += 19.0 * eureka;
    act.hop(&[(4.9, 5.14, 8.0)]);
    act.mood = [if (4.85..5.75).contains(&t) {
        Happy
    } else {
        Dot
    }; 2];
    act.pose()
}

fn lens(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.5, 5.3);
    if size < 0.15 {
        return;
    }
    let stare = hold(t, STARE.0, STARE.1, 0.18);
    let palm = stage.palm(1);
    let eye = stage.eye(1);
    // Before the hand, or before the eye.
    let free = Vec2::new(palm.x + 8.0, palm.y - 20.0);
    let near = Vec2::new(eye.x + 4.0, eye.y + 5.0);
    let at = Vec2::new(
        free.x + (near.x - free.x) * stare,
        free.y + (near.y - free.y) * stare,
    );
    let r = (12.0 + 3.0 * stare) * size;
    stage.brush.line(palm, at, 4, 0x8A5C3C);
    stage.brush.disc(at.x, at.y, r + 3.0, 0x4A5162);
    if stare > 0.6 {
        let body = stage.palette.body;
        stage.brush.disc(at.x, at.y, r, body);
        let blink = bump(t, 3.75, 3.9) + bump(t, 4.2, 4.35);
        let tall = px(10.0 * (1.0 - blink.min(0.85))) * 2;
        let roll = 3.0 * (t * 3.3).sin();
        let y = at.y - f64::from(tall / 2);
        stage.brush.bar(at.x - 7.0 + roll, y, 14, tall, 0x1B1B1B);
        if tall > 10 {
            stage.brush.bar(at.x - 4.0 + roll, y + 2.0, 4, 4, 0xFFFFFF);
        }
    } else {
        stage.brush.disc(at.x, at.y, r, 0xCFE6F5);
        stage
            .brush
            .bar(at.x - r * 0.5, at.y - r * 0.6, 6, 2, 0xFFFFFF);
        for j in 0..3 {
            let long = [10, 14, 8][(j + (t * 2.0) as usize) % 3];
            let y = at.y - 4.0 + 5.0 * j as f64;
            stage
                .brush
                .bar(at.x - 6.0, y, px(f64::from(long) * size), 2, INK);
        }
        stage.arm(1);
    }
}

// ------------------------------------------------------------- knock, knock

pub(super) static KNOCK: Scene = Scene {
    pose: knocks,
    front: |stage| {
        let t = stage.t;
        for from in RAPS {
            if let Some(u) = life(t, from, 0.28) {
                let palm = stage.palm(1);
                for k in 0..3 {
                    let angle = PI * (0.05 + 0.2 * f64::from(k));
                    let r = 9.0 + 9.0 * u;
                    let (x, y) = (palm.x + r * angle.cos(), palm.y - 4.0 - r * angle.sin());
                    stage.brush.star(x, y, 2 - usize::from(u > 0.6), GOLD);
                }
            }
        }
        question(stage, 3.55, 4.65);
    },
    ..Scene::BARE
};
const KNOCK_END: f64 = 5.0;
const RAPS: [f64; 5] = [0.86, 1.06, 1.26, 2.5, 2.66];

fn knocks(t: f64) -> Pose {
    let mut act = at(t, KNOCK_END);
    let raised = hold(t, 0.5, 1.6, 0.14) + hold(t, 2.3, 2.9, 0.12);
    act.up[1] += 17.0 * raised;
    act.out[1] += 3.0 * raised;
    for from in RAPS {
        act.up[1] += 7.0 * bump(t, from - 0.12, from);
        act.lean += 0.05 * bump(t, from - 0.05, from + 0.1);
    }
    // An ear to the pane.
    let listens = hold(t, 1.6, 2.35, 0.18);
    act.lean -= 0.16 * listens;
    act.up[0] += 17.0 * listens;
    act.sq -= 0.04 * listens;
    let shrug = hold(t, 3.6, 4.6, 0.15);
    act.up[0] += 14.0 * shrug;
    act.up[1] += 14.0 * shrug;
    act.sq += 0.05 * shrug;
    act.mood = [if (3.5..4.7).contains(&t) { Flat } else { Dot }; 2];
    turned(&act, t, 0.15, 3.45)
}

// -------------------------------------------------------- the pane has to shine

pub(super) static POLISH: Scene = Scene {
    pose: polishes,
    front: cloth,
    ..Scene::BARE
};
const POLISH_END: f64 = 5.8;
const WIPE: (f64, f64) = (0.7, 3.5);

fn round(t: f64) -> Vec2 {
    let angle = (t - WIPE.0) * 9.0;
    Vec2::new(angle.cos(), angle.sin())
}

fn polishes(t: f64) -> Pose {
    let mut act = at(t, POLISH_END);
    let on = hold(t, WIPE.0 - 0.2, WIPE.1, 0.2);
    let way = round(t);
    act.up[1] += on * (17.0 + 8.0 * way.y);
    act.out[1] += on * (2.0 + 3.0 * way.x);
    act.lean += on * 0.05 * way.x;
    act.sq += on * 0.03 * way.y;
    // Up on its toes for the last bit.
    let high = hold(t, 2.5, 3.4, 0.2);
    act.sq += 0.09 * high;
    act.up[1] += 5.0 * high;
    let proud = hold(t, 3.95, 5.4, 0.16);
    act.up[0] += 15.0 * proud;
    act.up[1] += 15.0 * proud;
    act.hop(&[(4.05, 4.3, 8.0)]);
    act.lean += 0.05 * proud * (t * 6.0).sin();
    act.mood = [if (3.9..5.5).contains(&t) { Happy } else { Dot }; 2];
    turned(&act, t, 0.2, 3.9)
}

fn cloth(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.45, 3.75);
    if size > 0.15 {
        const RAG: [&str; 7] = [
            ".CCCCC..", "CCCLCCC.", "CCLCCCCC", ".CCCCDCC", "CCCCDCCC", "CCCCCCC.", ".CC.CC..",
        ];
        let palm = stage.palm(1);
        let colors = [(b'C', 0x6DB9E4), (b'L', 0xA9DBF5), (b'D', 0x4A92BF)];
        let art = Art::new(&RAG, &colors)
            .turn(0.4 * round(t).x)
            .size(1.5 * size, 1.5 * size);
        stage.brush.art(palm.x + 4.0, palm.y - 2.0, &art);
        stage.arm(1);
    }
    for (i, (from, x, y)) in [
        (1.3, 58.0, 62.0),
        (2.1, 72.0, 44.0),
        (2.9, 54.0, 84.0),
        (3.6, 66.0, 66.0),
        (4.1, 50.0, 92.0),
        (4.6, 74.0, 78.0),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(u) = life(t, from, 0.7) {
            let size = [1, 2, 3, 3, 2, 1][(u * 6.0) as usize];
            let color = if i % 2 == 0 { 0xFFFFFF } else { 0xBFE4F7 };
            let x = CX + x;
            stage.brush.star(grid(x), grid(FLOOR - y), size, color);
        }
    }
}

// ------------------------------------------------------------ hey, I was reading

pub(super) static STARTLE: Scene = Scene {
    pose: startles,
    front: |stage| {
        let head = stage.head();
        let size = pop(stage.t, 0.04, 0.75);
        stage.brush.bang(head.x, head.y - 8.0, size, ALARM);
        question(stage, 1.5, 2.5);
    },
    ..Scene::BARE
};

fn startles(t: f64) -> Pose {
    let mut act = at(t, 2.8);
    act.hop(&[(0.04, 0.3, 11.0)]);
    let fright = sample(t, &[(0.0, 0.0, Out), (0.1, 1.0, Out), (0.6, 0.0, Both)]);
    act.up[0] += 15.0 * fright;
    act.up[1] += 15.0 * fright;
    act.open += 0.35 * hold(t, 0.03, 1.4, 0.06);
    // Where is it? There? Or there?
    act.look.x -= 7.0 * hold(t, 0.55, 0.98, 0.1);
    act.look.x += 7.0 * hold(t, 1.0, 1.45, 0.1);
    let shrug = hold(t, 1.55, 2.5, 0.14);
    act.up[0] += 13.0 * shrug;
    act.up[1] += 13.0 * shrug;
    act.sq += 0.04 * shrug;
    act.mood = [if (1.5..2.5).contains(&t) { Flat } else { Dot }; 2];
    act.pose()
}
