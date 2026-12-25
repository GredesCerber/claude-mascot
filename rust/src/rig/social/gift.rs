//! A present: brought out, pushed over the floor and opened by the friend.
//! There is never the same thing in it twice in a row.
//!
//! The box belongs to the friend and has its size. Up to the middle of the way
//! the giver paints it, from there on the one who gets it: never both.
use super::super::duck;
use super::super::paint::{life, Art, Colors, Puff, TINY_HEART};
use super::snow::{glee, hit};
use super::*;
use crate::rig::keys::part;

use Ease::{In, Out3};
use Mood::{Flat, Happy};

const DUCK: usize = 0;
const GLOVE: usize = 1;
// The third way: a box in a box in a box.

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Present,
    pose,
    front,
    ..Duet::BARE
};

/// The middle of the box, ahead of whoever has it, if there is room.
const PLACE: f64 = 58.0;
/// It is brought out, pushed over, opened and gone.
const OUT: f64 = 0.45;
const PUSH: (f64, f64) = (1.05, 1.8);
const OPEN: f64 = 2.64;
const GONE: (f64, f64) = (6.25, 6.55);
/// The smaller ones, when they are opened, and what is in the last one.
const INNER: [(f64, f64); 2] = [(3.5, 0.7), (4.3, 0.46)];
const HEART: f64 = 4.42;
/// Height of a closed box without its lid.
const TALL: f64 = 24.0;

const LID: [&str; 6] = [
    "......GGG...GGG......",
    ".....GG.GG.GG.GG.....",
    "......GGGGGGGGG......",
    "LLLLLLLLLGGGLLLLLLLLL",
    "BBBBBBBBBGGGBBBBBBBBB",
    "DDDDDDDDDGGGDDDDDDDDD",
];
const BOX: [&str; 12] = [
    "DDDDDDDDGGGDDDDDDDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "BBBBBBBBGGGBBBBBBDD",
    "DDDDDDDDGGGDDDDDDDD",
];
/// Paper, its shade, its light side and the ribbon.
const PAPERS: [Colors<'static>; 3] = [
    &[
        (b'B', 0x3B9A5C),
        (b'D', 0x2B7344),
        (b'L', 0x74C58D),
        (b'G', GOLD),
    ],
    &[
        (b'B', 0xD8343E),
        (b'D', 0xA82330),
        (b'L', 0xEE6A6A),
        (b'G', GOLD),
    ],
    &[
        (b'B', 0x4C78C9),
        (b'D', 0x37589A),
        (b'L', 0x86A8E6),
        (b'G', 0xF0718A),
    ],
];
/// The fist is on the left: it goes for whoever looks into the box.
const FIST: [&str; 8] = [
    "..RRRRR..",
    ".RRRRRRR.",
    "RRLRRRRRW",
    "RLRRRRRRW",
    "RRRRRRRRW",
    "RRRDRRRRW",
    ".RDRRRRR.",
    "..RRRR...",
];
const LEATHER: Colors<'static> = &[
    (b'R', 0xD8343E),
    (b'D', 0xA82330),
    (b'L', 0xF29A9A),
    (b'W', 0xF4E3C1),
];
const STEEL: u32 = 0x8C96A8;

fn pose(cue: &Cue) -> Pose {
    let t = cue.t;
    let tracks = Tracks {
        end: crate::social::duration(SocialKind::Present),
        ..Tracks::REST
    };
    let mut act = Act::at(t, &tracks);
    act.look.x += 7.0 * hold(t, if cue.lead { 0.02 } else { 0.2 }, 6.7, 0.14);
    if cue.lead {
        gives(&mut act, t);
        looks_on(&mut act, t, cue.way);
    } else {
        waits(&mut act, t);
        opens(&mut act, t, cue.way);
    }
    act.pose()
}

/// From behind the back to the floor, and over to the friend.
fn gives(act: &mut Act, t: f64) {
    let behind = hold(t, 0.1, OUT, 0.14);
    act.lean -= 0.12 * behind;
    act.up[0] -= 5.0 * behind;
    act.sq += 0.05 * behind;
    let down = hold(t, OUT - 0.05, PUSH.0, 0.16);
    act.lean += 0.12 * down;
    act.crouch += 4.0 * down;
    act.up[1] += 6.0 * down;
    let push = hold(t, PUSH.0 - 0.1, PUSH.1, 0.2);
    let way = 10.0;
    act.x += way * (rise(t, PUSH.0, 1.6) - rise(t, 2.0, 2.45));
    act.stride((PUSH.0, 1.6), (0.0, way));
    act.stride((2.0, 2.45), (way, 0.0));
    act.lean += 0.17 * push;
    act.crouch += 3.0 * push;
    act.up[1] += 4.0 * push;
    act.look.y += 3.0 * hold(t, OUT, PUSH.1, 0.2);
    // Go on, open it!
    let eager = hold(t, 2.05, OPEN, 0.12);
    act.sq += 0.04 * eager * (t * 19.0).sin();
}

fn looks_on(act: &mut Act, t: f64, way: usize) {
    match way {
        DUCK => {
            hop(act, t, 3.3, 3.54, 7.0);
            hop(act, t, 3.62, 3.84, 6.0);
            let proud = hold(t, 4.1, 5.9, 0.2);
            act.lean += 0.05 * proud * (t * 6.0).sin();
            act.up[0] += 9.0 * proud;
            act.up[1] += 9.0 * proud;
            if (3.2..6.0).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        GLOVE => {
            // It knows what comes next.
            if (1.9..OPEN).contains(&t) {
                act.mood = [Flat; 2];
            }
            laugh(act, t, 2.95, 4.4, false);
            laugh(act, t, 4.8, 6.1, false);
            hop(act, t, 3.0, 3.24, 7.0);
            if (2.9..6.2).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        _ => {
            laugh(act, t, 2.95, 3.45, false);
            laugh(act, t, 3.8, 4.25, false);
            // That is what it is about, and now it is shy.
            let shy = hold(t, HEART + 0.35, 6.1, 0.2);
            act.look.y += 3.0 * shy;
            act.sq -= 0.06 * shy;
            act.lean += 0.05 * shy * (t * 4.5).sin();
            if (2.9..6.15).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
    }
}

/// For me?
fn waits(act: &mut Act, t: f64) {
    act.open += 0.3 * hold(t, 0.5, 1.9, 0.12);
    hop(act, t, 0.72, 0.94, 6.0);
    hop(act, t, 1.02, 1.24, 6.0);
    act.look.y += 4.0 * hold(t, 1.5, OPEN, 0.2);
    // It rubs its hands and takes hold of the lid.
    let rub = hold(t, 1.88, 2.42, 0.12);
    let to_and_fro = (t * 22.0).sin();
    act.lean += 0.10 * rub;
    act.crouch += 3.0 * rub;
    act.up[0] += rub * (7.0 + 4.0 * to_and_fro);
    act.up[1] += rub * (7.0 - 4.0 * to_and_fro);
    pull(act, t, OPEN);
}

/// Off with the lid.
fn pull(act: &mut Act, t: f64, at: f64) {
    #[rustfmt::skip]
    let k = sample(t, &[(at - 0.24, 0.0, Both), (at - 0.1, -0.3, Both), (at + 0.02, 1.0, Out),
        (at + 0.3, 0.0, Both)]);
    act.up[1] += 20.0 * k;
    act.lean -= 0.07 * k;
    act.sq += 0.04 * k;
}

fn opens(act: &mut Act, t: f64, way: usize) {
    match way {
        DUCK => {
            act.open += 0.35 * hold(t, OPEN + 0.06, 3.15, 0.1);
            glee(act, t, 3.2);
            // It gets a pat, and another one.
            let near = hold(t, 4.15, 5.95, 0.25);
            act.lean += 0.10 * near;
            act.up[1] += near * (13.0 + 4.0 * (t * 9.0).sin());
            if (3.2..6.1).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        GLOVE => {
            hit(act, t - HIT);
            // Very funny. All right, it is.
            if (HIT + 0.98..4.75).contains(&t) {
                act.mood = [Flat; 2];
            }
            act.sq -= 0.05 * hold(t, HIT + 1.0, 4.7, 0.15);
            laugh(act, t, 4.8, 6.1, true);
            hop(act, t, 5.0, 5.24, 6.0);
            if (4.75..6.2).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
        _ => {
            act.open += 0.3 * hold(t, OPEN + 0.04, 3.05, 0.1);
            for (at, _) in INNER {
                pull(act, t, at);
            }
            // Another box. And another one.
            act.sq -= 0.06 * hold(t, 3.05, HEART, 0.15);
            if (3.05..HEART + 0.1).contains(&t) {
                act.mood = [Flat; 2];
            }
            act.look.y += 2.0 * hold(t, OPEN, HEART, 0.15);
            act.look.y -= 2.0 * hold(t, HEART + 0.2, 6.1, 0.2);
            glee(act, t, HEART + 0.4);
            let moved = hold(t, 5.4, 6.2, 0.15);
            act.up[0] += 10.0 * moved;
            act.up[1] += 10.0 * moved;
            act.lean += 0.05 * moved * (t * 8.0).sin();
            if (HEART + 0.35..6.2).contains(&t) {
                act.mood = [Happy; 2];
            }
        }
    }
}

// ---- the box

/// The fist arrives.
const HIT: f64 = OPEN + 0.09;

/// Where the box stands and how large everything in it is painted.
#[derive(Clone, Copy)]
struct Spot {
    x: f64,
    /// Over the floor of the one who paints.
    up: f64,
    size: f64,
}

/// Close friends have it between them. The same share of the gap for both, by
/// their sizes.
fn place(cue: &Cue) -> f64 {
    PLACE.min(0.97 * cue.gap / (1.0 + cue.peer))
}

fn spot(cue: &Cue) -> Option<Spot> {
    let t = cue.t;
    let u = rise(t, PUSH.0, PUSH.1);
    if !(OUT - 0.1..GONE.1).contains(&t) || cue.lead != (u < 0.5) {
        return None;
    }
    let place = place(cue);
    let there = cue.gap - place * cue.peer;
    let (own, over, size) = if cue.lead {
        (1.0 - u, u, cue.peer)
    } else {
        (u, 1.0 - u, 1.0)
    };
    let grown = Over.at(part(t, OUT - 0.1, OUT + 0.12)) * (1.0 - In.at(part(t, GONE.0, GONE.1)));
    Some(Spot {
        x: CX + place * own + there * over,
        up: cue.rise * over,
        size: size * grown,
    })
}

/// One box: `up` from the floor, `k` its size, `off` when its lid goes.
fn parcel(stage: &mut Stage<'_, '_>, at: Spot, up: f64, k: f64, off: f64, paper: Colors<'_>) {
    let t = stage.t;
    let size = at.size * k;
    // Something in there cannot wait: it hops from corner to corner.
    let shaken = hold(t, (off - 0.6).max(PUSH.1), off, 0.1);
    let base = GROUND - at.up - (up + 2.0 * shaken.ceil()) * at.size;
    let turn = 0.05 * shaken * (t * 44.0).sin();
    let art = |rows| Art::new(rows, paper).size(size, size).turn(turn);
    stage.brush.art(at.x, base, &art(&BOX).row(12.0));
    let rim = base - TALL * size;
    if t < off {
        stage.brush.art(at.x, rim + 2.0 * size, &art(&LID).row(6.0));
    } else if let Some(u) = life(t, off, 0.6) {
        let x = at.x + 30.0 * u * at.size;
        let y = rim - (104.0 * u - 92.0 * u * u) * at.size;
        let left = size * (1.0 - In.at(u));
        let lid = Art::new(&LID, paper).size(left, left).turn(-5.0 * u);
        stage.brush.art(x, y, &lid);
    }
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    if cue.way == GLOVE && !cue.lead {
        circling(stage, t, hold(t, HIT + 0.08, HIT + 1.1, 0.12));
    }
    let Some(at) = spot(cue) else {
        puff(stage, cue);
        return;
    };
    let paper = PAPERS[cue.way % PAPERS.len()];
    if t >= OPEN {
        // What comes out is behind the front of the box.
        match cue.way {
            DUCK => bath(stage, at),
            GLOVE => fist(stage, at),
            _ => boxes(stage, at),
        }
    }
    parcel(stage, at, 0.0, 1.0, OPEN, paper);
    if !cue.lead && (OPEN - 0.24..OPEN + 0.3).contains(&t) {
        stage.arm(1);
    }
    if cue.way == GLOVE && t >= OPEN {
        glove(stage, at);
    }
    puff(stage, cue);
}

/// And away with all of it.
fn puff(stage: &mut Stage<'_, '_>, cue: &Cue) {
    if !cue.lead {
        let u = (cue.t - GONE.0 - 0.05) / 0.5;
        let cloud = Puff {
            r: 13.0,
            ..Puff::SMOKE
        };
        stage.brush.puff(CX + place(cue), GROUND - 14.0, u, &cloud);
    }
}

fn hearts(stage: &mut Stage<'_, '_>, x: f64, y: f64, from: f64) {
    for i in 0..3 {
        if let Some(u) = life(stage.t, from + 0.2 * f64::from(i), 0.8) {
            let x = x + 15.0 * f64::from(i - 1) + 3.0 * (u * 7.0).sin();
            let heart = Art::new(&TINY_HEART, &[(b'X', 0xF0718A)]);
            stage.brush.art(x, y - 30.0 * u, &heart);
        }
    }
}

/// Just what every programmer wants: a rubber duck.
fn bath(stage: &mut Stage<'_, '_>, at: Spot) {
    let t = stage.t;
    let out = Over.at(part(t, OPEN, OPEN + 0.3));
    let nod: f64 = [4.4, 5.2]
        .into_iter()
        .map(|from| crate::rig::keys::bump(t, from, from + 0.24))
        .sum();
    let y = GROUND - at.up - 18.0 * out * at.size;
    let k = 0.86 * at.size;
    for rows in [&duck::TRUNK, &duck::HEAD] {
        let base = if rows == &duck::HEAD { 16.0 } else { 8.0 };
        let art = Art::new(rows, &duck::RUBBER)
            .row(base)
            .size(k * (1.0 + 0.1 * nod), k * (1.0 - 0.14 * nod));
        stage.brush.art(at.x, y, &art);
    }
    hearts(stage, at.x, y - 30.0, 3.3);
    hearts(stage, at.x, y - 30.0, 5.0);
}

/// How far the spring is out: to the face at once, and then it swings.
fn reach_of_the_fist(t: f64) -> f64 {
    let late = (t - HIT).max(0.0);
    Out.at(part(t, OPEN, HIT)) + 0.22 * (-3.0 * late).exp() * (late * 17.0).sin()
}

/// From the box to the nose of the one who opened it, and then upright.
fn knuckles(at: Spot, t: f64) -> Vec2 {
    let k = reach_of_the_fist(t);
    let back = rise(t, HIT + 0.05, HIT + 0.5);
    let sway = 5.0 * back * (t * 5.0).sin() * (1.0 - rise(t, 4.6, 6.0));
    let aside = -24.0 * (1.0 - back) + sway;
    let high = 14.0 + (30.0 + 8.0 * back) * k;
    Vec2::new(at.x + aside * k * at.size, GROUND - at.up - high * at.size)
}

fn fist(stage: &mut Stage<'_, '_>, at: Spot) {
    let tip = knuckles(at, stage.t);
    let foot = Vec2::new(at.x, GROUND - at.up - 12.0 * at.size);
    let coils = 7;
    let mut last = foot;
    for i in 1..=coils {
        let u = f64::from(i) / f64::from(coils);
        let side = if i % 2 == 0 { 5.0 } else { -5.0 } * at.size;
        let side = if i == coils { 0.0 } else { side };
        let next = Vec2::new(
            foot.x + (tip.x - foot.x) * u + side,
            foot.y + (tip.y - foot.y) * u,
        );
        stage.brush.line(last, next, 2, STEEL);
        last = next;
    }
}

fn glove(stage: &mut Stage<'_, '_>, at: Spot) {
    let tip = knuckles(at, stage.t);
    let k = 1.15 * at.size;
    let art = Art::new(&FIST, LEATHER).size(k, k);
    stage.brush.art(tip.x, tip.y - 6.0 * at.size, &art);
    if let Some(u) = life(stage.t, HIT, 0.3) {
        let r = 8.0 + 16.0 * Out3.at(u);
        stage.brush.star(tip.x - r, tip.y - r, 3, GOLD);
        stage.brush.star(tip.x - r - 4.0, tip.y + 6.0, 2, GOLD);
    }
}

/// One stands in the other, and in the last one there is a heart.
fn boxes(stage: &mut Stage<'_, '_>, at: Spot) {
    let t = stage.t;
    let mut floor = 0.0;
    let mut tall = TALL;
    let mut opened = OPEN;
    let mut places = [(0.0, 0.0, 0.0); 2];
    for (place, (off, k)) in places.iter_mut().zip(INNER) {
        // It comes up as soon as the one around it is open.
        let out = Over.at(part(t, opened + 0.05, opened + 0.35));
        *place = (floor + tall - 4.0 - (tall - 6.0) * (1.0 - out), k, off);
        floor += tall - 4.0;
        tall = TALL * k;
        opened = off;
    }
    let grown = Over.at(part(t, HEART, HEART + 0.4));
    if grown > 0.0 {
        let beat = 1.0 + 0.09 * (t * 9.0).sin() * rise(t, HEART + 0.4, HEART + 0.6);
        let size = 3.0 * grown * beat * at.size;
        let up = floor + tall + 24.0 * grown + 2.0 * (t * 3.0).sin() * grown;
        let heart = Art::new(&TINY_HEART, &[(b'X', 0xE5405E)]).size(size, size);
        stage.brush.art(at.x, GROUND - at.up - up * at.size, &heart);
        hearts(
            stage,
            at.x,
            GROUND - at.up - (up + 6.0) * at.size,
            HEART + 0.5,
        );
    }
    for (i, (up, k, off)) in places.into_iter().enumerate().rev() {
        let around = if i == 0 { OPEN } else { INNER[0].0 };
        if t >= around {
            parcel(stage, at, up, k, off, PAPERS[1 - i]);
        }
    }
}
