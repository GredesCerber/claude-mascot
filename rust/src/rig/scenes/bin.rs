//! In the recycle bin. The pet stands on the icon, so the floor is the rim of
//! the bin: whatever goes below it is inside. Head first the rig cannot go, so
//! for that the pet is painted here, turning over.
use super::cast::{Act, Mood, Tracks};
use super::paint::{grid, life, pop, Art, Colors, Puff, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::keys::{bump, part, sample, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out};
use Mood::{Dot, Flat, Happy, Sad, Squeeze};

const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
/// So far down nothing of it is left to see, a hat included.
const GONE: f64 = 92.0;
/// Down to the eyes.
const PEEK: f64 = 25.0;
/// The middle of the body when the pet leaves the ground for the dive.
const TAKEOFF: f64 = 154.0;
/// And while it is head down in the bin.
const HEAD_DOWN: f64 = 217.0;

pub(super) static BIN: [Scene; 6] = [
    Scene {
        pose: full,
        behind: |stage| mouth(stage, rim_full(stage.t)),
        front: full_props,
        inside: |_| true,
        ..Scene::BARE
    },
    Scene {
        pose: empty,
        behind: |stage| mouth(stage, rim_empty(stage.t)),
        front: empty_props,
        inside: |_| true,
        ..Scene::BARE
    },
    Scene {
        pose: thrown,
        hides: |t| [false, (REACH.0..REACH.1).contains(&t)],
        behind: |stage| mouth(stage, rim_thrown(stage.t)),
        front: thrown_props,
        inside: |_| true,
        ..Scene::BARE
    },
    // Bin(3) and Bin(4): no room above, so it goes in through a hatch.
    Scene {
        pose: hatch_full,
        behind: |stage| hatch(stage, &CORNER_FULL),
        front: hatch_full_props,
        ..Scene::BARE
    },
    Scene {
        pose: hatch_empty,
        behind: |stage| hatch(stage, &CORNER_EMPTY),
        front: hatch_empty_props,
        ..Scene::BARE
    },
    // Bin(5): from outside, for the same place.
    Scene {
        pose: knocks,
        front: knocks_props,
        ..Scene::BARE
    },
];

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

fn act_at(t: f64, end: f64) -> Act {
    let tracks = Tracks {
        end,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

fn sink(pose: &mut Pose, by: f64) {
    pose.y -= by;
    for foot in &mut pose.feet {
        foot.y -= by;
    }
}

// ------------------------------------------------------------- in and out of it

/// When it leaves the ground, when the legs go under, when it comes up and
/// when it jumps out.
#[derive(Clone, Copy)]
struct Visit {
    dive: f64,
    under: f64,
    up: f64,
    out: f64,
}

/// Looking down, a happy hop, the dive, the eyes over the rim and out again.
fn visit(act: &mut Act, t: f64, v: Visit) -> f64 {
    let looks = hold(t, 0.08, v.dive - 0.55, 0.16);
    act.look.y += 7.0 * looks;
    act.lean += 0.10 * looks;
    act.sq -= 0.03 * looks;
    // Oh, look at all that!
    let glad = hold(t, v.dive - 0.62, v.dive - 0.22, 0.08);
    act.hop(&[(v.dive - 0.58, v.dive - 0.28, 13.0)]);
    act.open += 0.3 * glad;
    act.up[0] += 17.0 * glad;
    act.up[1] += 17.0 * glad;
    act.sq -= 0.13 * bump(t, v.dive - 0.3, v.dive - 0.08);
    let jump = Out.at(part(t, v.dive - 0.14, v.dive));
    if t < v.dive {
        act.lift += 30.0 * jump;
        act.sq += 0.06 * bump(t, v.dive - 0.14, v.dive);
        act.up[0] += 14.0 * jump;
        act.up[1] += 14.0 * jump;
    }
    // In there it is narrow: no room for the arms.
    let inside = if t < v.dive {
        0.0
    } else {
        1.0 - Both.at(part(t, v.out + 0.05, v.out + 0.3))
    };
    act.fat = 1.0 - 0.2 * inside;
    act.arm[0] *= 1.0 - inside;
    act.arm[1] *= 1.0 - inside;
    if t >= v.up && t < v.out + 0.5 {
        act.breath = 0.0;
    }
    act.lift += 24.0 * bump(t, v.out, v.out + 0.42);
    act.sq += 0.08 * bump(t, v.out, v.out + 0.3) - 0.12 * bump(t, v.out + 0.36, v.out + 0.56);
    // How deep it is.
    if t < v.dive {
        0.0
    } else if t < v.up {
        GONE
    } else {
        sample(
            t,
            &[
                (v.up, GONE, Out),
                (v.up + 0.3, PEEK, Out),
                (v.out, PEEK, Both),
                (v.out + 0.05, PEEK + 5.0, Both),
                (v.out + 0.3, 0.0, Out),
            ],
        )
    }
}

fn finish(act: &Act, t: f64, v: Visit, deep: f64) -> Pose {
    let mut pose = act.pose();
    sink(&mut pose, deep);
    if t >= v.dive && t < v.up {
        pose.hidden = 1.0;
    }
    pose
}

/// The whole pet, turned by `turn`, with the middle of its body at (x, y).
/// `narrow` squeezes it, `kick` is how wildly the legs go.
fn tumble(stage: &mut Stage<'_, '_>, x: f64, y: f64, turn: f64, narrow: f64, kick: f64) {
    let t = stage.t;
    let p = stage.palette;
    let (body, shadow, light, ink) = (p.body, p.shadow, p.highlight, p.eyes);
    let k = 1.0 - 0.2 * narrow;
    let arm = 10.0 * (1.0 - narrow);
    stage.brush.figure(x, y, 68.0, turn, |u, v| {
        let u = u / k;
        if v.abs() <= 20.0 && u.abs() <= 30.0 {
            if (15.0..20.0).contains(&u.abs()) && (0.0..10.0).contains(&v) {
                return Some(ink);
            }
            if v < -15.0 {
                return Some(shadow);
            }
            if v > 15.0 && (-25.0..-10.0).contains(&u) {
                return Some(light);
            }
            return Some(body);
        }
        if (-5.0..5.0).contains(&v) && u.abs() > 30.0 && u.abs() <= 30.0 + arm {
            return Some(body);
        }
        if v >= -20.0 {
            return None;
        }
        let down = -20.0 - v;
        for (i, toe) in [-25.0, -15.0, 10.0, 20.0].into_iter().enumerate() {
            // Every leg on its own: bent to the side and stretched.
            let wave = (t * 17.0 + [0.0, 2.6, 1.3, 3.9][i]).sin();
            let long = 15.0 + kick * (5.0 + 6.0 * wave);
            let bend = kick * wave * down * 0.45;
            if down <= long && (toe..toe + 6.0).contains(&(u - bend)) {
                return Some(shadow);
            }
        }
        None
    });
}

/// The turn over and the time head down.
fn head_first(stage: &mut Stage<'_, '_>, v: Visit, kick: f64, shake: f64) {
    let t = stage.t;
    if !(v.dive..v.under + 0.34).contains(&t) {
        return;
    }
    let y = sample(
        t,
        &[
            (v.dive, TAKEOFF, Out),
            (v.dive + 0.16, TAKEOFF - 17.0, Out),
            (v.dive + 0.44, HEAD_DOWN + 5.0, In),
            (v.dive + 0.56, HEAD_DOWN - 6.0, Out),
            (v.dive + 0.7, HEAD_DOWN, Both),
            (v.under, HEAD_DOWN, Both),
            (v.under + 0.1, HEAD_DOWN - 7.0, Out),
            (v.under + 0.34, 266.0, In),
        ],
    );
    let turn = PI * Both.at(part(t, v.dive, v.dive + 0.4));
    let x = CX + 3.0 * shake * (t * 19.0).sin();
    let wag = 0.13 * shake * (t * 12.0).sin();
    let narrow = Both.at(part(t, v.dive + 0.1, v.dive + 0.42));
    tumble(
        stage,
        x,
        y + 3.0 * shake * (t * 25.0).sin(),
        turn + wag,
        narrow,
        kick,
    );
    // Speed lines over the legs as they go in.
    if let Some(u) = life(t, v.dive + 0.38, 0.3) {
        for side in [-1.0, 1.0] {
            for k in 0..3 {
                let out = 30.0 + 14.0 * u + 3.0 * f64::from(k);
                let y = FLOOR - 10.0 - 11.0 * f64::from(k) - 6.0 * u;
                let from = Vec2::new(CX + side * out, y);
                let to = Vec2::new(CX + side * (out + 10.0 * (1.0 - u)), y - 3.0);
                stage.brush.line(from, to, 2, 0x7C9CC4);
            }
        }
    }
}

// ----------------------------------------------------------------- the bin's rim

/// The dark mouth of the bin, `size` 0 to 1.
fn mouth(stage: &mut Stage<'_, '_>, size: f64) {
    let half = (13.0 * size).round() * 2.0;
    if half >= 4.0 {
        let w = half as i32 * 2;
        stage
            .brush
            .bar(CX - half + 4.0, FLOOR - 6.0, w - 8, 2, 0x2B3342);
        stage.brush.bar(CX - half, FLOOR - 4.0, w, 4, 0x2B3342);
    }
}

/// The near edge of the mouth, before whatever is in it.
fn lip(stage: &mut Stage<'_, '_>, size: f64) {
    let half = (14.0 * size).round() * 2.0;
    if half >= 4.0 {
        let w = half as i32 * 2;
        stage.brush.bar(CX - half, FLOOR - 2.0, w, 2, 0xE6ECF0);
        stage.brush.bar(CX - half, FLOOR, w, 2, 0xA9B6C1);
    }
}

/// Crumpled paper up to the rim, before whoever is in it.
fn papers(stage: &mut Stage<'_, '_>, size: f64) {
    const PAPERS: [&str; 3] = [
        "...P.......PP......P.....P.",
        ".PPPG..PP.PPPG..P.PPG..PPPG",
        "PPPPGGPPPGPPPGGPPGPPPGPPPGG",
    ];
    if size > 0.3 {
        let art = Art::new(&PAPERS, &[(b'P', 0xF7F9FA), (b'G', 0xCBD3D9)]).size(size, size);
        stage.brush.art(CX, FLOOR - 4.0, &art);
    }
}

/// Hands on the rim while it looks out.
fn paws(stage: &mut Stage<'_, '_>, from: f64, to: f64) {
    let size = pop(stage.t, from, to);
    if size > 0.3 {
        let (body, shadow) = (stage.palette.body, stage.palette.shadow);
        let tall = (5.0 * size).round() as i32 * 2;
        for side in [-1.0, 1.0] {
            let x = CX + side * 23.0 - 6.0;
            let y = FLOOR - 2.0 - f64::from(tall);
            stage.brush.bar(x, y, 12, tall, shadow & 0xFF_FFFF);
            stage.brush.bar(x + 2.0, y, 8, tall - 2, body & 0xFF_FFFF);
        }
    }
}

// ---------------------------------------------------------------------- rubbish

const PAPER_BALL: [&str; 7] = [
    "..OOOO..", ".OPPPGO.", "OPPGPPPO", "OPGPPGGO", "OGPPGPPO", ".OPGPPO.", "..OOOO..",
];
const CORE: [&str; 10] = [
    "....K..", "...KG..", ".RRRRR.", "RRRRRRR", "..CCC..", "..CKC..", "..CCC..", "RRRRRRR",
    ".RRRRR.", "..R.R..",
];
const PEEL: [&str; 10] = [
    ".....KK......",
    ".....YY......",
    "....DYYD.....",
    "...DYYYYD....",
    "..DYYLLYYD...",
    ".DYYLDDLYYD..",
    "DYYLDYYDLYYD.",
    "DYYD.DYD.DYYD",
    "DKD..DYD..DKD",
    "......K......",
];
const BONE: [&str; 7] = [
    ".OOO..O..O..O....",
    "OWWWO.OW.OW.OW.OO",
    "OWKWWOOWOOWOOWOWO",
    "OWWWWWWWWWWWWWWWO",
    "OWWWWOOWOOWOOWOWO",
    "OWWWO.OW.OW.OW.OO",
    ".OOO..O..O..O....",
];
const RUBBISH: [(&[&str], Colors<'static>); 4] = [
    (
        &PAPER_BALL,
        &[(b'O', 0x6B7385), (b'P', 0xFFFDF5), (b'G', 0xC9C5B8)],
    ),
    (
        &CORE,
        &[
            (b'R', 0xD8343E),
            (b'C', 0xF7E7B4),
            (b'K', 0x5A3A22),
            (b'G', 0x4FA64A),
        ],
    ),
    (&PEEL, BANANA),
    (
        &BONE,
        &[(b'O', 0x4A5162), (b'W', 0xF1F4F8), (b'K', 0x1B1B1B)],
    ),
];
const BANANA: Colors<'static> = &[
    (b'Y', 0xFFD933),
    (b'L', 0xFFF09A),
    (b'D', 0xB98A12),
    (b'K', 0x6A4A14),
];

/// Something thrown out of the bin: an arc to one side, and gone.
fn flung(stage: &mut Stage<'_, '_>, from: f64, what: usize, far: f64, high: f64) {
    let Some(u) = life(stage.t, from, 1.05) else {
        return;
    };
    let side = far.signum();
    let x = CX + side * 8.0 + far * u;
    let y = FLOOR - 10.0 - high * 4.0 * u * (1.0 - u) - 6.0 * u;
    let size = (0.5 + 4.0 * u).min(1.0) * (1.0 - In.at(part(u, 0.8, 1.0)));
    let (rows, colors) = RUBBISH[what];
    let art = Art::new(rows, colors)
        .size(1.4 * size, 1.4 * size)
        .turn(-side * (TAU * u * 0.9));
    stage.brush.art(x, y, &art);
}

// ------------------------------------------------------------------ a full bin

const FULL_END: f64 = 8.0;
const FULL: Visit = Visit {
    dive: 1.55,
    under: 4.55,
    up: 5.0,
    out: 6.25,
};
/// The skin leaves its head.
const SHAKEN: f64 = 7.35;

fn rim_full(t: f64) -> f64 {
    pop(t, FULL.dive - 0.15, FULL.out + 0.55)
}

fn full(t: f64) -> Pose {
    let mut act = act_at(t, FULL_END);
    let deep = visit(&mut act, t, FULL);
    // Anybody there?
    let left = hold(t, 5.35, 5.8, 0.1);
    let right = hold(t, 5.8, 6.22, 0.1);
    act.look.x += 8.0 * (right - left);
    act.x += 4.0 * (right - left);
    act.open += 0.2 * hold(t, 5.25, 6.2, 0.1);
    let happy = hold(t, 6.6, 6.98, 0.08);
    act.up[0] += 16.0 * happy;
    act.up[1] += 16.0 * happy;
    // What is that?
    let notices = hold(t, 6.98, SHAKEN, 0.1);
    act.look.y -= 4.0 * notices;
    let shakes = hold(t, SHAKEN - 0.05, SHAKEN + 0.4, 0.08);
    act.shake += 5.0 * shakes * (t * 38.0).sin();
    act.lean += 0.14 * shakes * (t * 38.0).sin();
    act.mood = [match t {
        _ if (FULL.dive - 0.6..FULL.dive).contains(&t) => Happy,
        _ if (6.45..6.98).contains(&t) => Happy,
        _ if (6.98..SHAKEN - 0.05).contains(&t) => Flat,
        _ if (SHAKEN - 0.05..SHAKEN + 0.35).contains(&t) => Squeeze,
        _ => Dot,
    }; 2];
    finish(&act, t, FULL, deep)
}

fn full_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let busy = hold(t, 2.2, 4.5, 0.15);
    head_first(stage, FULL, hold(t, 1.9, FULL.under + 0.2, 0.2), busy);
    for (from, what, far, high) in [
        (2.3, 0, -82.0, 70.0),
        (2.65, 1, 78.0, 84.0),
        (3.0, 2, -70.0, 96.0),
        (3.35, 3, 86.0, 62.0),
        (3.7, 0, 58.0, 100.0),
        (4.0, 1, -92.0, 50.0),
    ] {
        flung(stage, from, what, far, high);
    }
    papers(stage, rim_full(t).min(1.0));
    lip(stage, rim_full(t));
    paws(stage, FULL.up + 0.2, FULL.out + 0.12);
    // The skin it brought up with it.
    if (FULL.up..SHAKEN + 0.55).contains(&t) {
        let head = stage.head();
        let off = part(t, SHAKEN, SHAKEN + 0.55);
        let x = head.x + 76.0 * off;
        let y = head.y - 90.0 * off * (1.0 - off) + 30.0 * off * off;
        let size = 1.0 - In.at(part(off, 0.6, 1.0));
        skin(stage, Vec2::new(x, y), off, size);
    }
}

/// A banana skin on a head, or on its way off it (`off` 0 to 1).
fn skin(stage: &mut Stage<'_, '_>, head: Vec2, off: f64, size: f64) {
    const HAT: [&str; 12] = [
        "............KKK............",
        "............KKD............",
        "...........DYYYD...........",
        ".......DDDDYYYYYDDDD.......",
        "....DDYYYYYYYYYYYYYYYDD....",
        "..DYYYYYLLLLYYYLLLLYYYYYD..",
        ".DYYYLLLDDDDYYYDDDDLLLYYYD.",
        ".DYYLDD....DYLYD....DDLYYD.",
        "DYYLD......DYLYD......DLYYD",
        "DYYD........DYD........DYYD",
        "DYYD.........K.........DYYD",
        "DKKD...................DKKD",
    ];
    let swing = 0.06 * (stage.t * 7.0).sin() * (1.0 - off);
    let art = Art::new(&HAT, BANANA)
        .row(4.0)
        .size(size, size)
        .turn(swing - 4.0 * off);
    stage.brush.art(head.x, head.y + 2.0, &art);
}

// ----------------------------------------------------------------- an empty bin

const EMPTY_END: f64 = 6.0;
const EMPTY: Visit = Visit {
    dive: 1.25,
    under: 3.2,
    up: 3.6,
    out: 4.1,
};
const SNEEZE: f64 = 4.95;

fn rim_empty(t: f64) -> f64 {
    pop(t, EMPTY.dive - 0.15, EMPTY.out + 0.55)
}

fn empty(t: f64) -> Pose {
    let mut act = act_at(t, EMPTY_END);
    let deep = visit(&mut act, t, EMPTY);
    // After the moth.
    let follows = hold(t, EMPTY.up + 0.15, EMPTY.out, 0.1);
    act.look.x += 7.0 * follows;
    // Ah, ah...
    let ah = hold(t, 4.6, SNEEZE, 0.14);
    act.lean -= 0.14 * ah;
    act.sq += 0.12 * ah;
    act.up[0] += 8.0 * ah;
    act.up[1] += 8.0 * ah;
    // ...choo!
    let choo = sample(
        t,
        &[
            (SNEEZE - 0.02, 0.0, Out),
            (SNEEZE + 0.08, 1.0, Out),
            (SNEEZE + 0.34, 0.0, Both),
        ],
    );
    act.sq -= 0.2 * choo;
    act.lean += 0.2 * choo;
    let shrug = hold(t, 5.3, 5.88, 0.13);
    act.up[0] += 16.0 * shrug;
    act.up[1] += 16.0 * shrug;
    act.sq += 0.06 * shrug;
    act.mood = [match t {
        _ if (EMPTY.dive - 0.6..EMPTY.dive).contains(&t) => Happy,
        _ if (4.65..SNEEZE + 0.28).contains(&t) => Squeeze,
        _ if (5.28..5.9).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    finish(&act, t, EMPTY, deep)
}

/// Rings of an echo, rising from the rim.
fn echo(stage: &mut Stage<'_, '_>, from: f64) {
    let Some(u) = life(stage.t, from, 0.9) else {
        return;
    };
    let grown = Out.at(u);
    let (rx, ry) = (34.0 + 42.0 * grown, 26.0 + 46.0 * grown);
    let w = if u < 0.55 { 4 } else { 2 };
    let n = 30;
    for i in 0..=n {
        // Towards the end only pieces of it are left.
        if u > 0.75 && i % 3 == 0 {
            continue;
        }
        let a = PI * (0.06 + 0.88 * f64::from(i) / f64::from(n));
        let x = CX + rx * a.cos();
        let y = FLOOR - 8.0 - ry * a.sin();
        stage.brush.bar(x - 2.0, y, w, w, 0x5A9BE0);
    }
}

/// A moth at (x, y), flapping.
fn moth_at(stage: &mut Stage<'_, '_>, x: f64, y: f64, size: f64) {
    const OPEN: [&str; 7] = [
        ".OO.....OO.",
        "OWWO.K.OWWO",
        "OWWWOKOWWWO",
        ".OWWWKWWWO.",
        "..OOOKOOO..",
        ".OWWOKOWWO.",
        "..OO...OO..",
    ];
    const SHUT: [&str; 7] = [
        "....O.O....",
        "...OWKWO...",
        "...OWKWO...",
        "...OWKWO...",
        "....OKO....",
        "...OWKWO...",
        "....O.O....",
    ];
    let t = stage.t;
    let rows: &[&str] = if (t * 11.0).fract() < 0.5 {
        &OPEN
    } else {
        &SHUT
    };
    let colors = [(b'O', 0x5A5046), (b'W', 0xD6C7A8), (b'K', 0x3A322A)];
    let art = Art::new(rows, &colors).size(1.6 * size, 1.6 * size);
    stage.brush.art(x, y, &art);
}

fn moth(stage: &mut Stage<'_, '_>) {
    let Some(u) = life(stage.t, 3.0, 1.7) else {
        return;
    };
    let x = CX + 74.0 * u + 13.0 * (u * 15.0).sin();
    let y = FLOOR - 10.0 - 82.0 * Out.at(u) + 7.0 * (u * 23.0).sin() * u;
    let size = (0.4 + 4.0 * u).min(1.0) * (1.0 - In.at(part(u, 0.85, 1.0)));
    moth_at(stage, x, y, size);
}

/// A web over a corner of the head, with its owner on a thread.
fn cobweb(stage: &mut Stage<'_, '_>, head: Vec2, sneeze: f64, grown: f64) {
    let t = stage.t;
    let off = part(t, sneeze, sneeze + 0.5);
    let size = 0.85 * grown * (1.0 - In.at(part(off, 0.5, 1.0)));
    if size < 0.1 {
        return;
    }
    let c = Vec2::new(
        head.x + 14.0 * grown + 52.0 * off,
        head.y - 2.0 - 40.0 * off,
    );
    let spoke = |i: usize, r: f64| {
        let a = -0.5 + 0.68 * i as f64;
        let long = [30.0, 26.0, 28.0, 24.0, 30.0, 34.0, 26.0][i];
        Vec2::new(
            c.x + r * long * size * a.cos(),
            c.y - r * long * size * a.sin() * 0.7,
        )
    };
    for (shade, rgb) in [(2.0, 0x66728A), (0.0, 0xF4F6FA)] {
        let down = |p: Vec2| Vec2::new(p.x, p.y + shade);
        for i in 0..7 {
            stage.brush.line(down(c), down(spoke(i, 1.0)), 2, rgb);
        }
        for i in 0..6 {
            for r in [0.45, 0.82] {
                let (a, b) = (spoke(i, r), spoke(i + 1, r));
                stage.brush.line(down(a), down(b), 2, rgb);
            }
        }
    }
    // The spider swings.
    let end = spoke(0, 1.0);
    let at = Vec2::new(end.x + 4.0 * (t * 5.0).sin(), end.y + 18.0 * size);
    stage.brush.line(end, at, 2, 0x66728A);
    stage.brush.disc(at.x, at.y + 3.0, 5.0 * size, 0x2B2F3A);
    for side in [-1.0, 1.0] {
        for dy in [0.0, 4.0] {
            stage
                .brush
                .bar(at.x + side * 6.0 - 1.0, at.y + dy, 2, 2, 0x2B2F3A);
        }
    }
}

fn empty_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // It kicks at first, then hangs there, baffled.
    let kick = hold(t, 1.6, 2.15, 0.2) + 0.35 * hold(t, 2.9, EMPTY.under + 0.2, 0.15);
    head_first(stage, EMPTY, kick, 0.0);
    for from in [1.95, 2.3, 2.65] {
        echo(stage, from);
    }
    lip(stage, rim_empty(t));
    paws(stage, EMPTY.up + 0.2, EMPTY.out + 0.12);
    moth(stage);
    if (EMPTY.up..SNEEZE + 0.5).contains(&t) {
        let head = stage.head();
        cobweb(stage, head, SNEEZE, 1.0);
    }
    let u = (t - SNEEZE) / 0.55;
    let head = stage.head();
    let cloud = Puff {
        r: 12.0,
        n: 6,
        rise: 6.0,
        ..Puff::SMOKE
    };
    stage.brush.puff(head.x + 40.0, head.y + 30.0, u, &cloud);
}

// ---------------------------------------------------- something just thrown away

const THROWN_END: f64 = 5.0;
/// The scene paints the front arm itself.
const REACH: (f64, f64) = (0.55, 1.95);
/// The sheet: out of the bin as a ball, open, and back in as a ball.
const SHEET_OUT: f64 = 1.55;
const UNFOLD: f64 = 2.05;
const FOLD: f64 = 3.45;

fn rim_thrown(t: f64) -> f64 {
    pop(t, 0.2, 4.2)
}

fn thrown(t: f64) -> Pose {
    let mut act = act_at(t, THROWN_END);
    let over = hold(t, 0.12, 1.85, 0.3);
    act.lean += 0.22 * over;
    act.crouch += 8.0 * over;
    act.sq -= 0.07 * over;
    act.look.y += 6.0 * over;
    act.look.x += 3.0 * over;
    // Deeper, where is it?
    let digs = hold(t, 0.8, 1.5, 0.12);
    act.lean += 0.05 * digs * (t * 21.0).sin();
    act.shake += 1.2 * digs * (t * 27.0).sin();
    act.crouch += 3.0 * digs;
    // Both hands to the sheet.
    let holds = hold(t, UNFOLD - 0.15, FOLD + 0.2, 0.18);
    act.over[0] += 17.0 * holds;
    act.over[1] += 17.0 * holds;
    act.up[0] -= 15.0 * holds;
    act.up[1] -= 15.0 * holds;
    // From the sheet to you, and back, and to you.
    let reads = hold(t, UNFOLD, 2.55, 0.1) + hold(t, 2.95, 3.25, 0.08);
    act.look.y += 7.0 * reads;
    act.open += 0.3 * (hold(t, 2.55, 2.95, 0.1) + hold(t, 3.25, FOLD, 0.08));
    act.sq += 0.04 * hold(t, 2.55, 2.95, 0.1);
    // Phew.
    let wipe = hold(t, 3.95, 4.65, 0.16);
    act.up[1] += 13.0 * wipe;
    act.over[1] += wipe * (30.0 + 18.0 * ((t - 3.95) * 11.0).sin());
    act.lean -= 0.07 * wipe;
    let down = hold(t, 3.55, 3.95, 0.14);
    act.look.y += 5.0 * down;
    act.lean += 0.10 * down;
    act.mood = [match t {
        _ if (0.25..1.9).contains(&t) => Sad,
        _ if (4.05..4.8).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    let mut pose = act.pose();
    // Over the rim, half into the bin.
    sink(&mut pose, 9.0 * over);
    pose
}

/// The front arm, down into the bin up to the shoulder and out again.
fn reach(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(REACH.0..REACH.1).contains(&t) {
        return;
    }
    let body = stage.body;
    let rest = Vec2::new(f64::from(body.right()) + 5.0, f64::from(body.top) + 20.0);
    let shoulder = Vec2::new(f64::from(body.right()) - 6.0, f64::from(body.top) + 22.0);
    let wild = hold(t, 0.85, 1.45, 0.1);
    let deep = Vec2::new(148.0 + 9.0 * wild * (t * 19.0).sin(), FLOOR + 10.0);
    let k = Both.at(part(t, REACH.0, 0.85)) * (1.0 - Both.at(part(t, SHEET_OUT - 0.1, REACH.1)));
    let hand = Vec2::new(
        rest.x + (deep.x - rest.x) * k,
        rest.y + (deep.y - rest.y) * k,
    );
    let elbow = Vec2::new(
        (shoulder.x + hand.x) / 2.0 + 10.0 * k,
        (shoulder.y + hand.y) / 2.0 - 4.0 * k,
    );
    let (fill, edge) = (stage.palette.body, stage.palette.shadow);
    for (w, rgb) in [(12, edge), (8, fill)] {
        stage.brush.line(shoulder, elbow, w, rgb & 0xFF_FFFF);
        stage.brush.line(elbow, hand, w, rgb & 0xFF_FFFF);
    }
}

fn thrown_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    reach(stage);
    lip(stage, rim_thrown(t));
    // Ripples in the rubbish while it digs.
    for from in [0.9, 1.1, 1.3] {
        if let Some(u) = life(t, from, 0.4) {
            for side in [-1.0, 1.0] {
                let x = CX + side * (30.0 + 14.0 * u);
                stage.brush.star(x, FLOOR - 12.0 - 8.0 * u, 2, 0x8D96A8);
            }
        }
    }
    let head = stage.head();
    for (from, side) in [(0.35, -1.0), (1.0, 1.0), (2.6, -1.0), (4.35, 1.0)] {
        if let Some(u) = life(t, from, 0.6) {
            let x = head.x + side * (34.0 + 12.0 * u);
            stage.brush.drop(x, head.y + 4.0 + 18.0 * u * u);
        }
    }
    let held = Vec2::new(head.x, head.y + 38.0);
    let (rows, colors) = RUBBISH[0];
    // Up out of the bin, and later back.
    let ball = |stage: &mut Stage<'_, '_>, x: f64, y: f64, turn: f64| {
        let art = Art::new(rows, colors).size(1.3, 1.3).turn(turn);
        stage.brush.art(x, y, &art);
    };
    if (SHEET_OUT..UNFOLD).contains(&t) {
        let u = Both.at(part(t, SHEET_OUT, UNFOLD));
        let x = 152.0 + (held.x - 152.0) * u;
        let y = FLOOR + 8.0 + (held.y - FLOOR - 8.0) * u - 34.0 * (PI * u).sin();
        ball(stage, x, y, 4.0 * u);
    }
    if (FOLD + 0.12..FOLD + 0.6).contains(&t) {
        let u = part(t, FOLD + 0.12, FOLD + 0.6);
        let y = held.y - 24.0 * 4.0 * u * (1.0 - u) + (FLOOR + 16.0 - held.y) * u * u;
        ball(stage, CX, y, -5.0 * u);
    }
    let open = Ease::Over.at(part(t, UNFOLD - 0.04, UNFOLD + 0.2))
        * (1.0 - In.at(part(t, FOLD, FOLD + 0.14)));
    if open > 0.1 {
        const SHEET: [&str; 17] = [
            "OOOOOOOOOOOOOOOOO",
            "OPPPPPPPPPPPPPPPO",
            "OPIIIIIIPIIIIPPPO",
            "OPPPPPPPPPPPPPPPO",
            "OPIIIPIIIIIIIIPPO",
            "OPPPPPPPGPPPPPPPO",
            "OPPPPPPGPPPPPPPPO",
            "OPPPHHPPPHHPPPPPO",
            "OPPHHHHPHHHHPPPPO",
            "OPPHHHHHHHHHPGPPO",
            "OPPPHHHHHHHPPPGPO",
            "OPPPPHHHHHPPPPPPO",
            "OPPPPPHHHPPPPPPPO",
            "OPPPPPPHPPPPPPPPO",
            "OPIIIIPPIIIIIIPPO",
            "OPPPPPPPPPPPPPPPO",
            "OOOOOOOOOOOOOOOOO",
        ];
        let paper = [
            (b'O', 0x5A6375),
            (b'P', 0xFFFDF5),
            (b'I', 0x8D96A8),
            (b'G', 0xD9D5C7),
            (b'H', 0xE5405E),
        ];
        let art = Art::new(&SHEET, &paper).size(open, open);
        stage.brush.art(held.x, held.y - 1.0, &art);
        if open > 0.9 {
            stage.arm(0);
            stage.arm(1);
        }
    }
    // A small heart for what was on it.
    if let Some(u) = life(t, 2.6, 0.9) {
        let art = Art::new(&TINY_HEART, &[(b'X', 0xF0718A)]).size(1.5, 1.5);
        stage
            .brush
            .art(head.x + 24.0, head.y - 6.0 - 20.0 * u, &art);
    }
}

// ------------------------------------------------- through a hatch in its wall

/// A bin in the corner of the screen: the pet hangs before it, and whatever it
/// does has to happen at its height and to the sides.
struct Corner {
    end: f64,
    /// It steps aside to open the hatch.
    aside: f64,
    /// Into the hole.
    enter: f64,
    /// Backing out, and the moment it is itself again.
    out: f64,
    front: f64,
    /// It steps aside once more and shuts it with a foot.
    close: f64,
    /// Size, place and hidden part of the body while it is in the hole.
    size: f64,
    low: f64,
    deep: f64,
}

const CORNER_FULL: Corner = Corner {
    end: FULL_END,
    aside: 0.75,
    enter: 1.75,
    out: 4.6,
    front: 5.2,
    close: 6.75,
    size: 0.86,
    low: 195.0,
    deep: 0.42,
};
const CORNER_EMPTY: Corner = Corner {
    end: EMPTY_END,
    aside: 0.5,
    enter: 1.35,
    out: 3.1,
    front: 3.6,
    close: 4.95,
    size: 0.9,
    low: 195.0,
    deep: 0.36,
};
/// How far it steps aside.
const ASIDE: f64 = 46.0;
/// The middle of the hole.
const HOLE: f64 = 192.0;

/// Turning to the wall, aside, in, out, to the user and shutting the hatch.
fn at_hatch(act: &mut Act, t: f64, c: &Corner) {
    let first = Both.at(part(t, c.aside, c.aside + 0.35));
    if t < c.enter {
        act.x += ASIDE * first;
    }
    act.hop(&[(c.aside, c.aside + 0.35, 9.0)]);
    let opens = hold(t, c.aside + 0.36, c.aside + 0.82, 0.12);
    act.arm[0] += 0.5 * opens;
    act.lean -= 0.1 * opens;
    act.sq -= 0.08 * bump(t, c.enter - 0.22, c.enter);
    // Once more, and a kick.
    act.x += ASIDE * hold(t, c.close, c.close + 1.0, 0.3);
    act.hop(&[
        (c.close, c.close + 0.3, 9.0),
        (c.close + 0.7, c.close + 1.0, 9.0),
    ]);
    let kick = bump(t, c.close + 0.26, c.close + 0.62);
    act.feet[0] += 10.0 * kick;
    act.walk[0].x -= 16.0 * kick;
    act.lean += 0.12 * kick;
}

/// The back to the user from the first turn until it is done in there.
fn turned_away(act: &Act, t: f64, c: &Corner) -> Pose {
    let mut pose = act.pose();
    let back = Both.at(part(t, 0.3, 0.7)) - Both.at(part(t, c.front, c.front + 0.4));
    crate::rig::scenes::social::whirl(&mut pose, PI * back);
    if t >= c.enter && t < c.front {
        sink(&mut pose, GONE);
        pose.hidden = 1.0;
    }
    pose
}

/// Seen from behind, `size` small, the upper `cut` of the body gone into the
/// dark.
fn rear(stage: &mut Stage<'_, '_>, at: Vec2, size: f64, cut: f64, kick: f64) {
    let t = stage.t;
    let p = stage.palette;
    let (body, shadow, light) = (p.body, p.shadow, p.highlight);
    let top = 20.0 - 40.0 * cut;
    stage.brush.figure(at.x, at.y, 56.0, 0.0, |u, v| {
        let (u, v) = (u / size, v / size);
        // Round where it goes in.
        let edge = if cut > 0.05 {
            top - (u.abs() - 18.0).max(0.0) * 0.6
        } else {
            top
        };
        if v > edge {
            return None;
        }
        if v >= -20.0 && u.abs() <= 30.0 {
            if v < -15.0 || (cut > 0.05 && v > edge - 4.0) {
                return Some(shadow);
            }
            if v > 15.0 && u > 15.0 {
                return Some(light);
            }
            return Some(body);
        }
        if (-5.0..5.0).contains(&v) && u.abs() <= 40.0 {
            return Some(body);
        }
        None
    });
    // The legs hang out over the words, lower than the pet's own floor: a
    // figure would be cut off there.
    for (i, toe) in [-25.0, -15.0, 10.0, 20.0].into_iter().enumerate() {
        let wave = (t * 17.0 + [0.0, 2.6, 1.3, 3.9][i]).sin();
        let long = (15.0 + 6.0 * cut + kick * (3.0 + 4.0 * wave)) * size;
        let bend = kick * wave * long * 0.6;
        let wide = if size > 0.93 { 6 } else { 4 };
        let rows = (long / 2.0) as i32;
        for j in 0..rows {
            let x = at.x + toe * size + bend * f64::from(j) / f64::from(rows);
            let y = at.y + 20.0 * size + 2.0 * f64::from(j);
            stage
                .brush
                .bar(grid(x), grid(y), wide, 2, shadow & 0xFF_FFFF);
        }
    }
}

/// The way in and out. Says where the top of the head is and how much of it is
/// out of the dark, from the moment it backs out.
fn crawl(stage: &mut Stage<'_, '_>, c: &Corner, kick: f64, shake: f64) -> Option<(Vec2, f64)> {
    let t = stage.t;
    if !(c.enter..c.front).contains(&t) {
        return None;
    }
    let go = part(t, c.enter, c.enter + 0.4);
    let back = Both.at(part(t, c.out + 0.2, c.front));
    let way = Both.at(go);
    let size = 1.0 + (c.size - 1.0) * way * (1.0 - back);
    let x = CX + ASIDE * (1.0 - way) + 3.0 * shake * (t * 19.0).sin();
    let y = 181.0 + (c.low - 181.0) * way * (1.0 - back) - 16.0 * (PI * go).sin()
        + 2.0 * shake * (t * 25.0).sin();
    let gone = Both.at(part(t, c.enter + 0.32, c.enter + 0.7))
        * (1.0 - Both.at(part(t, c.out, c.out + 0.35)));
    let cut = c.deep * gone;
    rear(stage, Vec2::new(x, y), size, cut, kick);
    let head = Vec2::new(x, y - 20.0 * size + 40.0 * size * cut);
    (t >= c.out).then_some((head, 1.0 - gone))
}

fn rounded(stage: &mut Stage<'_, '_>, w: f64, h: f64, rgb: u32) {
    let (x, y) = (CX - w / 2.0, HOLE - h / 2.0);
    let (w, h) = (w as i32, h as i32);
    stage.brush.bar(x + 6.0, y, w - 12, h, rgb);
    stage.brush.bar(x + 2.0, y + 2.0, w - 4, h - 4, rgb);
    stage.brush.bar(x, y + 6.0, w, h - 12, rgb);
}

/// The hole in the wall of the bin and its little door, hinged on the left.
fn hatch(stage: &mut Stage<'_, '_>, c: &Corner) {
    let t = stage.t;
    let size = pop(t, c.aside + 0.08, c.close + 0.82);
    if size < 0.15 {
        return;
    }
    let even = |v: f64| (v * size / 2.0).round() * 2.0;
    rounded(stage, even(56.0), even(50.0), 0x2F3A48);
    rounded(stage, even(52.0), even(46.0), 0xE4EDF4);
    rounded(stage, even(44.0), even(40.0), 0x1A1F2B);
    let open = Both.at(part(t, c.aside + 0.4, c.aside + 0.75))
        * (1.0 - In.at(part(t, c.close + 0.36, c.close + 0.52)));
    let angle = 0.72 * PI * open;
    let hinge = CX - even(44.0) / 2.0;
    let wide = even(44.0 * angle.cos());
    let tall = even(40.0 + 8.0 * angle.sin());
    let left = hinge + wide.min(0.0);
    let w = (wide.abs() as i32).max(4);
    let top = HOLE - tall / 2.0;
    // The inner side is in the shade.
    let face = if wide < 0.0 { 0x7D93A6 } else { 0xAFC3D2 };
    stage.brush.bar(left, top, w, tall as i32, 0x2F3A48);
    if w > 4 && tall > 4.0 {
        stage
            .brush
            .bar(left + 2.0, top + 2.0, w - 4, tall as i32 - 4, face);
        stage.brush.bar(left + 2.0, top + 2.0, w - 4, 2, 0xE4EDF4);
    }
    if w > 10 {
        // The knob, at the free edge.
        let x = if wide < 0.0 {
            left + 4.0
        } else {
            left + f64::from(w) - 10.0
        };
        stage.brush.bar(x, HOLE - 4.0, 6, 8, 0x2F3A48);
    }
    // A bang as it shuts.
    if let Some(u) = life(t, c.close + 0.52, 0.25) {
        for side in [-1.0, 1.0] {
            stage.brush.star(
                CX + side * (30.0 + 8.0 * u),
                HOLE - 22.0 - 4.0 * u,
                2,
                0xF6B23C,
            );
        }
    }
}

fn hatch_full(t: f64) -> Pose {
    let c = &CORNER_FULL;
    let mut act = act_at(t, c.end);
    at_hatch(&mut act, t, c);
    let happy = hold(t, 5.6, 6.05, 0.08);
    act.up[0] += 14.0 * happy;
    act.up[1] += 14.0 * happy;
    act.hop(&[(5.66, 5.94, 8.0)]);
    let notices = hold(t, 6.02, 6.42, 0.1);
    act.look.y -= 4.0 * notices;
    let shakes = hold(t, 6.34, 6.76, 0.08);
    act.shake += 5.0 * shakes * (t * 38.0).sin();
    act.lean += 0.14 * shakes * (t * 38.0).sin();
    act.mood = [match t {
        _ if (5.55..6.02).contains(&t) => Happy,
        _ if (6.05..6.36).contains(&t) => Flat,
        _ if (6.36..6.72).contains(&t) => Squeeze,
        _ if (7.4..7.85).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    turned_away(&act, t, c)
}

/// Out of the hole: sideways and down.
fn tossed(stage: &mut Stage<'_, '_>, from: f64, what: usize, far: f64, high: f64) {
    let Some(u) = life(stage.t, from, 1.0) else {
        return;
    };
    let side = far.signum();
    let x = CX + side * 12.0 + far * u;
    let y = HOLE + 4.0 - high * 4.0 * u * (1.0 - u) + 30.0 * u * u;
    let size = (0.4 + 4.0 * u).min(1.0) * (1.0 - In.at(part(u, 0.8, 1.0)));
    let (rows, colors) = RUBBISH[what];
    let art = Art::new(rows, colors)
        .size(1.4 * size, 1.4 * size)
        .turn(-side * (TAU * u * 0.9));
    stage.brush.art(x, y, &art);
}

fn hatch_full_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let c = &CORNER_FULL;
    let kick = hold(t, c.enter + 0.3, c.out + 0.2, 0.2);
    let out = crawl(stage, c, kick, hold(t, 2.4, c.out, 0.15));
    for (from, what, far, high) in [
        (2.35, 0, -84.0, 30.0),
        (2.7, 1, 80.0, 34.0),
        (3.05, 2, -76.0, 38.0),
        (3.4, 3, 88.0, 24.0),
        (3.7, 0, 66.0, 36.0),
        (3.9, 1, -90.0, 20.0),
    ] {
        tossed(stage, from, what, far, high);
    }
    let off = part(t, 6.45, 7.0);
    if let Some((head, grown)) = out {
        skin(stage, head, 0.0, grown);
    } else if t >= c.front && off < 1.0 {
        // Off to the side and down.
        let head = stage.head();
        let x = head.x - 76.0 * off;
        let y = head.y - 30.0 * 4.0 * off * (1.0 - off) + 56.0 * off * off;
        let size = 1.0 - In.at(part(off, 0.6, 1.0));
        skin(stage, Vec2::new(x, y), off, size);
    }
}

const CORNER_SNEEZE: f64 = 4.35;

fn hatch_empty(t: f64) -> Pose {
    let c = &CORNER_EMPTY;
    let mut act = act_at(t, c.end);
    at_hatch(&mut act, t, c);
    let ah = hold(t, 4.05, CORNER_SNEEZE, 0.12);
    act.lean -= 0.14 * ah;
    act.sq += 0.12 * ah;
    act.up[0] += 8.0 * ah;
    act.up[1] += 8.0 * ah;
    let choo = sample(
        t,
        &[
            (CORNER_SNEEZE - 0.02, 0.0, Out),
            (CORNER_SNEEZE + 0.08, 1.0, Out),
            (CORNER_SNEEZE + 0.34, 0.0, Both),
        ],
    );
    act.sq -= 0.2 * choo;
    act.lean += 0.2 * choo;
    let shrug = hold(t, 4.65, 5.05, 0.12);
    act.up[0] += 16.0 * shrug;
    act.up[1] += 16.0 * shrug;
    act.sq += 0.06 * shrug;
    act.mood = [match t {
        _ if (4.08..CORNER_SNEEZE + 0.28).contains(&t) => Squeeze,
        _ if (4.65..5.1).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    turned_away(&act, t, c)
}

/// Rings of an echo, out to both sides.
fn echo_aside(stage: &mut Stage<'_, '_>, from: f64) {
    let Some(u) = life(stage.t, from, 0.9) else {
        return;
    };
    let grown = Out.at(u);
    let (rx, ry) = (44.0 + 42.0 * grown, 18.0 + 24.0 * grown);
    let w = if u < 0.55 { 4 } else { 2 };
    for side in [-1.0, 1.0] {
        for i in 0..=12 {
            if u > 0.75 && i % 3 == 0 {
                continue;
            }
            let a = 1.9 * (f64::from(i) / 12.0 - 0.5);
            let x = CX + side * rx * a.cos();
            let y = HOLE + ry * a.sin();
            stage.brush.bar(x - 2.0, y, w, w, 0x5A9BE0);
        }
    }
}

fn hatch_empty_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let c = &CORNER_EMPTY;
    // Only the head is in; the rest stands and wonders.
    let kick = 0.5 * hold(t, c.enter + 0.4, 2.0, 0.2);
    let out = crawl(stage, c, kick, 0.0);
    for from in [1.9, 2.2, 2.5] {
        echo_aside(stage, from);
    }
    if let Some(u) = life(t, 2.55, 1.6) {
        let x = CX + 8.0 + 92.0 * u + 9.0 * (u * 15.0).sin();
        let y = HOLE - 32.0 * (PI * u).sin() + 6.0 * (u * 23.0).sin() * u;
        let size = (0.4 + 4.0 * u).min(1.0) * (1.0 - In.at(part(u, 0.85, 1.0)));
        moth_at(stage, x, y, size);
    }
    if let Some((head, grown)) = out {
        cobweb(stage, head, CORNER_SNEEZE, grown);
    } else if (c.front..CORNER_SNEEZE + 0.5).contains(&t) {
        let head = stage.head();
        cobweb(stage, head, CORNER_SNEEZE, 1.0);
    }
    let head = stage.head();
    let cloud = Puff {
        r: 12.0,
        n: 6,
        rise: 6.0,
        ..Puff::SMOKE
    };
    let u = (t - CORNER_SNEEZE) / 0.55;
    stage.brush.puff(head.x + 40.0, head.y + 30.0, u, &cloud);
}

// ------------------------------------------------------- knocks from outside

const KNOCKS_END: f64 = 7.0;
/// The rim of a bin that the pet stands before.
const RIM: f64 = FLOOR - 66.0;
const RAPS: [f64; 3] = [0.75, 1.05, 1.35];
/// A ball of paper: up out of the bin, down on the head, back in.
const POPS: f64 = 2.0;
const BONKS: f64 = 2.85;
const HELD: f64 = 3.3;
const THROWS: f64 = 5.0;
const HOME: f64 = 5.75;

fn knocks(t: f64) -> Pose {
    let mut act = act_at(t, KNOCKS_END);
    // Up on its toes, and a paw at the bin.
    let raps = hold(t, 0.35, 1.7, 0.18);
    let rap: f64 = RAPS
        .iter()
        .map(|&at| bump(t, at - 0.12, at + 0.1))
        .sum::<f64>();
    act.up[1] += raps * (15.0 + 5.0 * rap);
    act.look.y -= 4.0 * raps;
    act.sq += 0.05 * raps;
    // Is there somebody?
    let waits = hold(t, 1.6, 2.9, 0.15);
    act.look.y -= 4.0 * waits;
    act.lean += 0.08 * hold(t, 1.65, 2.2, 0.15);
    act.sq -= 0.2 * bump(t, BONKS - 0.02, BONKS + 0.34);
    // It looks at what it has caught.
    let holds = hold(t, HELD - 0.1, THROWS, 0.15);
    act.up[1] += 9.0 * holds;
    act.look.x += 5.0 * hold(t, HELD, 4.5, 0.15);
    act.lean -= 0.1 * bump(t, THROWS - 0.4, THROWS);
    act.sq -= 0.08 * bump(t, THROWS - 0.4, THROWS - 0.02);
    let swing = hold(t, THROWS - 0.05, THROWS + 0.4, 0.1);
    act.up[1] += 12.0 * swing;
    act.lean += 0.08 * swing;
    act.look.y -= 4.0 * hold(t, THROWS, HOME + 0.1, 0.12);
    act.hop(&[(5.95, 6.25, 10.0)]);
    let cheers = hold(t, 5.85, 6.55, 0.12);
    for side in [0, 1] {
        act.up[side] += 13.0 * cheers;
    }
    act.mood = [match t {
        _ if (BONKS..BONKS + 0.4).contains(&t) => Squeeze,
        _ if (3.6..4.4).contains(&t) => Flat,
        _ if (5.85..6.6).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

fn knocks_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    for at in RAPS {
        if let Some(u) = life(t, at, 0.25) {
            let hand = stage.palm(1);
            for (dx, dy) in [(-1.0, -0.6), (0.0, -1.1), (1.0, -0.6)] {
                let far = 6.0 + 8.0 * u;
                stage
                    .brush
                    .bar(hand.x + dx * far, hand.y + dy * far, 3, 3, 0xF6C343);
            }
        }
    }
    let head = stage.head();
    let ball = |stage: &mut Stage<'_, '_>, at: Vec2, turn: f64, size: f64| {
        let (rows, colors) = RUBBISH[0];
        let art = Art::new(rows, colors)
            .size(1.4 * size, 1.4 * size)
            .turn(turn);
        stage.brush.art(at.x, at.y, &art);
    };
    let arc = |from: Vec2, to: Vec2, high: f64, u: f64| {
        Vec2::new(
            from.x + (to.x - from.x) * u,
            from.y + (to.y - from.y) * u - high * 4.0 * u * (1.0 - u),
        )
    };
    let rim = Vec2::new(CX + 12.0, RIM);
    let crown = Vec2::new(head.x, head.y - 6.0);
    if (POPS..BONKS).contains(&t) {
        let u = part(t, POPS, BONKS);
        ball(stage, arc(rim, crown, 44.0, u), 7.0 * u, (5.0 * u).min(1.0));
    } else if (BONKS..HELD).contains(&t) {
        let u = part(t, BONKS, HELD);
        let hand = stage.palm(1);
        ball(stage, arc(crown, hand, 14.0, u), 7.0 + 3.0 * u, 1.0);
    } else if (HELD..THROWS).contains(&t) {
        let hand = stage.palm(1);
        ball(stage, Vec2::new(hand.x + 2.0, hand.y - 5.0), 10.0, 1.0);
    } else if (THROWS..HOME).contains(&t) {
        let u = part(t, THROWS, HOME);
        let hand = stage.palm(1);
        let size = 1.0 - In.at(part(u, 0.85, 1.0));
        ball(stage, arc(hand, rim, 46.0, u), 10.0 + 6.0 * u, size);
    }
    // Stars where it has hit the head.
    if let Some(u) = life(t, BONKS, 0.5) {
        for side in [-1.0, 1.0] {
            let x = head.x + side * (16.0 + 16.0 * u);
            stage.brush.star(x, head.y - 4.0 - 12.0 * u, 3, 0xF6C343);
        }
    }
    if let Some(u) = life(t, HOME, 0.35) {
        for side in [-1.0, 0.0, 1.0] {
            let x = rim.x + side * (6.0 + 12.0 * u);
            stage.brush.bar(x, rim.y - 6.0 - 10.0 * u, 3, 3, 0xFFFDF5);
        }
    }
}
