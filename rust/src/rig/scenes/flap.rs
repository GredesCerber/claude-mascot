//! On a folder of the desktop: it lifts a flap, peeps in, dives in head first
//! and hides inside. Nothing is painted below the rim, so whatever goes down
//! there is in the folder.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM};
use super::social::whirl;
use super::{Scene, Stage};
use crate::rig::keys::{bump, part, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out};
use Mood::{Dot, Flat, Happy, Squeeze};

const CX: f64 = 140.0;
const FLOOR: f64 = 216.0;
const END: f64 = 7.0;
const CARD: u32 = 0xF2BC4B;
const CARD_DARK: u32 = 0xC98F2B;
const CARD_LIGHT: u32 = 0xF9DB8E;
const PAPER: u32 = 0xFFFDF5;
const PAPER_DARK: u32 = 0xD9D5C7;
const INK: u32 = 0x8D96A8;
const DARK: u32 = 0x2E1F12;
const GLOW: u32 = 0xFFE07A;
const GLARE: u32 = 0xFFF6CF;
const GOLD: u32 = 0xF6C343;

pub(super) static FLAP: [Scene; 5] = [
    Scene {
        pose: peeps,
        behind: peeped_behind,
        front: peeped,
        inside: |_| true,
        ..Scene::BARE
    },
    Scene {
        pose: stuck,
        behind: stuck_behind,
        front: stuck_front,
        inside: |_| true,
        ..Scene::BARE
    },
    Scene {
        pose: hides,
        behind: hides_behind,
        front: hides_front,
        inside: |_| true,
        ..Scene::BARE
    },
    Scene {
        pose: crawls,
        behind: oven,
        front: crawled,
        ..Scene::BARE
    },
    Scene {
        pose: marvels,
        front: flown,
        ..Scene::BARE
    },
];

fn at(t: f64) -> Act {
    let tracks = Tracks {
        end: END,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

/// From 0 to 1 between two moments.
fn go(t: f64, from: f64, to: f64) -> f64 {
    Both.at(part(t, from, to))
}

fn mix(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// The lid of the folder: hinged at the right, `angle` 0 lies flat towards the
/// left.
fn lid(stage: &mut Stage<'_, '_>, hinge: Vec2, long: f64, angle: f64) {
    if long < 4.0 {
        return;
    }
    let (cos, sin) = (angle.cos(), angle.sin());
    let end = Vec2::new(hinge.x - long * cos, hinge.y - long * sin);
    let b = &mut *stage.brush;
    b.line(hinge, end, 8, CARD_DARK);
    b.line(hinge, end, 4, CARD);
    // Light on its upper side.
    let lift = |p: Vec2| Vec2::new(p.x + 2.0 * sin, p.y - 2.0 * cos);
    b.line(lift(hinge), lift(end), 2, CARD_LIGHT);
}

fn sheet(stage: &mut Stage<'_, '_>, x: f64, y: f64, turn: f64, size: f64) {
    const SHEET: [&str; 10] = [
        "DDDDDDDD", "DPPPPPPD", "DPIIIPPD", "DPPPPPPD", "DPIIIIPD", "DPPPPPPD", "DPIIPPPD",
        "DPPPPPPD", "DPPPPPPD", "DDDDDDDD",
    ];
    let colors = [(b'P', PAPER), (b'I', INK), (b'D', PAPER_DARK)];
    let art = Art::new(&SHEET, &colors).turn(turn).size(size, size);
    stage.brush.art(x, y, &art);
}

// ------------------------------------------------------------------ peeps in

/// The lid of this folder: the whole of it, hinged at the back.
const LEFT: f64 = 112.0;
const RIGHT: f64 = 168.0;

/// How high its front edge is.
fn gap(t: f64) -> f64 {
    let lifted = go(t, 1.05, 1.55) * (1.0 - In.at(part(t, 4.7, 4.92)));
    14.0 * lifted
}

fn peeps(t: f64) -> Pose {
    let mut act = at(t);
    let sits = hold(t, 0.45, 5.05, 0.3) + hold(t, 5.35, 6.5, 0.25);
    act.crouch += 7.0 * sits;
    let looks = hold(t, 0.55, 4.6, 0.25);
    act.look.y += 3.0 * looks;
    // Its face down to the slit.
    let peers = hold(t, 1.9, 2.75, 0.2);
    act.crouch += 2.0 * peers;
    act.sq -= 0.03 * peers;
    act.look.x += 4.0 * peers * (t * 8.0).sin();
    // Both hands under the front edge.
    let holds = hold(t, 0.6, 5.1, 0.35);
    let grip = 213.0 - gap(t);
    act.touch(0, Vec2::new(LEFT - 2.0, grip), holds);
    act.touch(1, Vec2::new(RIGHT + 2.0, grip), holds);
    // One goes in, and comes up with paper.
    let dips = hold(t, 2.35, 2.95, 0.25);
    act.touch(1, Vec2::new(160.0, 213.0), dips);
    let pulls = go(t, 2.85, 3.65) * (1.0 - go(t, 4.2, 4.7));
    act.touch(1, Vec2::new(172.0, 154.0), pulls);
    act.look.x += 6.0 * pulls;
    act.look.y -= 9.0 * pulls;
    let stuffs = hold(t, 4.2, 4.75, 0.1);
    act.sq += 0.05 * stuffs * (t * 26.0).sin();
    act.hop(&[(3.75, 4.02, 7.0)]);
    let amazed = hold(t, 1.4, 2.0, 0.12) + hold(t, 3.7, 4.2, 0.08);
    act.open += 0.35 * amazed;
    // Nothing happened here.
    let innocent = hold(t, 5.35, 6.4, 0.2);
    act.look.x -= 6.0 * innocent;
    act.look.y -= 5.0 * innocent;
    act.lean += 0.06 * innocent * (t * 6.0).sin();
    act.up[0] -= 5.0 * innocent;
    act.mood = [match t {
        _ if (4.25..4.75).contains(&t) => Squeeze,
        _ if (5.5..6.35).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

/// The front edge of the lid, `gap` over the rim.
fn front_edge(stage: &mut Stage<'_, '_>, gap: f64, wide: f64) {
    let w = (wide / 2.0) as i32 * 2;
    if w < 4 {
        return;
    }
    let x = CX - f64::from(w);
    let top = FLOOR - 6.0 - gap;
    let b = &mut *stage.brush;
    // Its upper side shows as it tips.
    let back = f64::from((gap / 8.0) as i32 * 2);
    b.bar(x + 2.0, top - back, 2 * w - 4, back as i32, CARD_DARK);
    b.bar(x, top, 2 * w, 6, CARD);
    b.bar(x, top, 2 * w, 2, CARD_LIGHT);
}

fn lid_wide(t: f64) -> f64 {
    (RIGHT - LEFT) / 2.0 * pop(t, 0.3, 6.85).min(1.0)
}

fn peeped_behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if gap(t) < 2.0 {
        front_edge(stage, 0.0, lid_wide(t));
    }
}

fn peeped(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let open = gap(t);
    let shine = (open / 14.0) * (1.0 - go(t, 4.3, 4.7));
    if open >= 2.0 {
        // Warm light on its face, in two soft steps.
        let body = stage.body;
        let low = (FLOOR - 6.0 - open) as i32;
        let eyes = body.top + 23;
        if shine > 0.4 && low > eyes {
            let (x0, x1) = (body.left + 6, body.right() - 6);
            body.band(stage.brush, x0, x1, eyes, low - eyes, 0xFFEA9560);
            let from = (low - 4).max(eyes);
            body.band(stage.brush, x0 + 4, x1 - 4, from, low - from, 0xFFF7B266);
        }
        // The slit: dark, with light from the bottom.
        let h = (open / 2.0) as i32 * 2;
        let top = FLOOR - f64::from(h);
        let b = &mut *stage.brush;
        b.bar(LEFT, top, 56, h, DARK);
        b.bar(
            LEFT + 4.0,
            FLOOR - f64::from(h * 2 / 3 / 2 * 2),
            48,
            h * 2 / 3 / 2 * 2,
            0xC9761F,
        );
        b.bar(
            LEFT + 10.0,
            FLOOR - f64::from(h / 3 / 2 * 2),
            36,
            h / 3 / 2 * 2,
            GLOW,
        );
        front_edge(stage, open, lid_wide(t));
        stage.arm(0);
        if !(2.4..4.7).contains(&t) {
            stage.arm(1);
        }
    }
    // A chain of paper on its hand, out to the front and up.
    if (2.8..4.7).contains(&t) {
        let palm = stage.palm(1);
        let out = go(t, 2.85, 3.3) * (1.0 - go(t, 4.35, 4.7));
        let mouth = Vec2::new(146.0, FLOOR + 10.0);
        let from = Vec2::new(palm.x - 8.0, palm.y + 14.0 * (1.0 - out));
        for i in (0..4).rev() {
            let u = f64::from(i) / 3.0;
            let sway = 4.0 * (t * 8.0 + 2.0 * f64::from(i)).sin() * u * (1.0 - u) * 2.0;
            let x = mix(from.x, mouth.x, u) + sway;
            let y = mix(from.y, mouth.y, u);
            sheet(stage, x, y, 0.0, 1.0);
        }
        stage.arm(1);
    }
    let head = stage.head();
    let bang = pop(t, 3.75, 4.3);
    stage.brush.bang(head.x - 12.0, head.y - 8.0, bang, ALARM);
    const NOTE: [&str; 7] = [
        "..XXX", "..X.X", "..X..", "..X..", "XXX..", "XXX..", ".....",
    ];
    for i in 0..2 {
        if let Some(u) = life(t, 5.45 + 0.45 * f64::from(i), 0.8) {
            let size = (3.0 * (1.0 - u)).min(1.0) * (6.0 * u).min(1.0);
            let art = Art::new(&NOTE, &[(b'X', 0x5AA9F0)]).size(size, size).sign();
            let x = head.x - 30.0 - 14.0 * u + 3.0 * (u * 12.0).sin();
            stage.brush.art(x, head.y + 6.0 - 24.0 * u, &art);
        }
    }
}

// ---------------------------------------------------------------- gets stuck

/// Head over heels: from this moment to that one it is painted here.
const DIVES: f64 = 0.95;
const LANDS: f64 = 4.8;
const PLOP: f64 = 4.2;
/// Middle of the body as it stands, and as it sticks in the folder.
const MIDDLE: f64 = FLOOR - 35.0;
const STUCK: f64 = FLOOR + 1.0;

fn stuck(t: f64) -> Pose {
    let mut act = at(t);
    let looks = hold(t, 0.1, 0.9, 0.2);
    act.look.y += 5.0 * looks;
    act.open += 0.3 * looks;
    let ducks = hold(t, 0.55, DIVES, 0.18);
    act.sq -= 0.14 * ducks;
    act.up[0] += 14.0 * ducks;
    act.up[1] += 14.0 * ducks;
    act.hidden = (DIVES..LANDS).contains(&t);
    // It lands, and everything goes round.
    act.sq -= 0.22 * bump(t, LANDS, LANDS + 0.3);
    let dizzy = hold(t, LANDS, 6.3, 0.2);
    act.lean += 0.13 * dizzy * (t * 7.0).sin();
    act.x += 3.0 * dizzy * (t * 7.0).sin();
    act.up[0] += 7.0 * dizzy * (1.0 - hold(t, 5.4, 6.2, 0.2));
    // Takes the sheet off, and throws it back in.
    let grabs = hold(t, 5.35, 6.25, 0.25);
    let off = go(t, 5.65, 6.0);
    act.touch(
        1,
        Vec2::new(mix(166.0, 172.0, off), mix(178.0, 205.0, off)),
        grabs,
    );
    act.look.y += 4.0 * hold(t, 5.85, 6.45, 0.15);
    act.mood = [match t {
        _ if (LANDS..5.8).contains(&t) => Squeeze,
        _ if (5.8..6.5).contains(&t) => Flat,
        _ => Dot,
    }; 2];
    act.pose()
}

/// Where the middle of the diving body is, and how far it has turned.
fn tumble(t: f64) -> (f64, f64) {
    if t < PLOP {
        let u = part(t, DIVES, 1.55);
        let turn = PI * Both.at(u);
        let up = mix(MIDDLE, 140.0, Out.at((u / 0.45).min(1.0)));
        let y = mix(up, STUCK, In.at(part(u, 0.45, 1.0)));
        // Straining upwards before it comes free.
        let y = y - 9.0 * go(t, 3.55, 4.15);
        (y, turn)
    } else {
        let u = part(t, PLOP, LANDS);
        let up = mix(STUCK - 9.0, 122.0, Out.at((u / 0.55).min(1.0)));
        let y = mix(up, MIDDLE, In.at(part(u, 0.55, 1.0)));
        (y, PI + PI * Both.at(u))
    }
}

/// The pet upside down: legs that kick, stretch and brace.
fn upended(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let (y, turn) = tumble(t);
    let palette = *stage.palette;
    let mut x = CX;
    let kicks = hold(t, 1.55, 2.4, 0.08) + 1.5 * hold(t, 3.0, 3.55, 0.08);
    let sags = hold(t, 2.4, 3.05, 0.2);
    let braces = hold(t, 3.5, PLOP + 0.05, 0.2);
    if (1.55..PLOP).contains(&t) {
        x += 3.0 * kicks * (t * 14.0).sin() + 2.0 * braces * (t * 37.0).sin();
    }
    // Every leg: how long, and how far aside its foot is.
    let legs: [(f64, f64, f64); 4] = std::array::from_fn(|i| {
        let k = i as f64;
        let toe = [-23.0, -13.0, 7.0, 17.0][i];
        let swing = (t * 19.0 + 2.2 * k).sin();
        let mut long = 21.0 + 8.0 * kicks * swing.max(-0.6);
        let mut aside = 8.0 * kicks * (t * 15.0 + 1.7 * k).cos();
        long += 2.0 * sags;
        aside += sags * [-7.0, -3.0, 3.0, 7.0][i];
        if i == 0 || i == 3 {
            // The outer ones push on the rim.
            long *= 1.0 - braces;
        }
        (toe, long, aside)
    });
    let body = palette.body;
    let cell = move |u: f64, v: f64| {
        if u.abs() < 30.0 && v.abs() < 20.0 {
            let eye = (-20.0..-15.0).contains(&u) || (15.0..20.0).contains(&u);
            return Some(if eye && (0.0..10.0).contains(&v) {
                palette.eyes
            } else if v < -15.0 {
                palette.shadow
            } else if v > 15.0 && (-5.0..10.0).contains(&u) {
                palette.highlight
            } else {
                body
            });
        }
        if (30.0..40.0).contains(&u.abs()) && (-5.0..5.0).contains(&v) {
            return Some(body);
        }
        legs.iter().find_map(|&(toe, long, aside)| {
            let down = -20.0 - v;
            let left = toe + aside * down / long;
            // The soles are wider than the legs.
            let wide = if down > long - 4.0 { 2.0 } else { 0.0 };
            (down >= 0.0 && down < long && (left - wide..left + 6.0 + wide).contains(&u))
                .then_some(palette.shadow)
        })
    };
    stage.brush.figure(x, y, 62.0, turn, cell);
    if braces > 0.05 {
        for out in [-1.0, 1.0] {
            // Two legs step out and push against the rim.
            let knee = Vec2::new(x + out * (26.0 + 16.0 * braces), y - 30.0);
            let hip = Vec2::new(x + out * 22.0, y - 16.0);
            let sole = Vec2::new(x + out * (26.0 + 22.0 * braces), FLOOR - 8.0);
            stage.brush.line(hip, knee, 6, palette.shadow);
            stage.brush.line(knee, sole, 6, palette.shadow);
            stage
                .brush
                .bar(sole.x - 6.0, FLOOR - 8.0, 12, 4, palette.shadow);
        }
    }
}

fn stuck_lid(t: f64) -> (f64, f64) {
    let open = go(t, 0.25, 0.7) * (1.0 - go(t, 6.35, 6.6));
    (LID * pop(t, 0.2, 6.75).min(1.0), 1.95 * open)
}

const HINGE: Vec2 = Vec2 { x: 166.0, y: 213.0 };

fn stuck_behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let (long, angle) = stuck_lid(t);
    lid(stage, HINGE, long, angle);
    if angle > 0.6 {
        stage.brush.bar(112.0, FLOOR - 6.0, 58, 6, DARK);
    }
}

fn stuck_front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (DIVES..LANDS).contains(&t) {
        upended(stage);
        if (1.6..PLOP).contains(&t) {
            // The front lip of the folder before it.
            stage.brush.bar(112.0, FLOOR - 6.0, 56, 6, CARD);
            stage.brush.bar(112.0, FLOOR - 6.0, 56, 2, CARD_LIGHT);
        }
    }
    // What a kick looks like from outside.
    for i in 0..6 {
        let from = 1.65 + 0.27 * f64::from(i) + if i > 2 { 0.7 } else { 0.0 };
        if let Some(u) = life(t, from, 0.3) {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = CX + side * (36.0 + 12.0 * u);
            let y = FLOOR - 36.0 - 7.0 * f64::from(i % 3);
            stage
                .brush
                .line(Vec2::new(x, y), Vec2::new(x + side * 8.0, y - 5.0), 2, GOLD);
        }
    }
    // Stuck: it thinks about it.
    for i in 0..3 {
        let from = 2.45 + 0.18 * f64::from(i);
        if (from..3.05).contains(&t) {
            let x = 110.0 + 10.0 * f64::from(i);
            stage.brush.bar(x + 20.0, 160.0, 4, 4, PAPER);
        }
    }
    for (from, x) in [(1.35, CX), (PLOP, CX)] {
        if let Some(u) = life(t, from, 0.5) {
            for side in [-1.0, 1.0] {
                let puff = Puff {
                    r: 12.0,
                    ..Puff::SMOKE
                };
                stage.brush.puff(x + side * 30.0, FLOOR - 10.0, u, &puff);
            }
        }
    }
    if let Some(u) = life(t, PLOP, 0.6) {
        for i in 0..7 {
            let angle = PI * (0.08 + 0.14 * f64::from(i));
            let r = 30.0 + 40.0 * Out.at(u);
            let size = if u > 0.7 { 2 } else { 3 };
            let (x, y) = (CX + r * angle.cos(), FLOOR - 8.0 - r * angle.sin());
            stage.brush.star(x, y, size, GOLD);
        }
    }
    let head = stage.head();
    if (LANDS..6.1).contains(&t) {
        for i in 0..3 {
            let angle = t * 6.0 + TAU / 3.0 * f64::from(i);
            let x = head.x + 30.0 * angle.cos();
            let y = head.y - 10.0 + 6.0 * angle.sin();
            stage.brush.star(x, y, 3, GOLD);
        }
    }
    // A sheet came out with it, and lands on its face.
    if (PLOP + 0.05..6.3).contains(&t) {
        let face = Vec2::new(head.x, head.y + 15.0);
        let u = part(t, PLOP + 0.05, LANDS + 0.15);
        let up = mix(FLOOR + 14.0, 110.0, Out.at((u / 0.55).min(1.0)));
        let mut x = mix(170.0, face.x, Both.at(u)) + 14.0 * (u * PI).sin();
        let mut y = mix(up, face.y, In.at(part(u, 0.55, 1.0)));
        let mut turn = 4.0 * (1.0 - u) + 0.17 * u;
        let mut size = 2.6 - 1.6 * (1.0 - Both.at(u));
        if t > 5.55 {
            let palm = stage.palm(1);
            let taken = go(t, 5.55, 5.7);
            x = mix(x, palm.x, taken);
            y = mix(y, palm.y, taken);
            turn = -0.5 * taken;
            size = mix(size, 1.2, taken);
            let thrown = In.at(part(t, 5.95, 6.25));
            x = mix(x, 158.0, thrown);
            y = mix(y, FLOOR + 16.0, thrown);
        }
        // Wide enough for both eyes.
        const WIDE: [&str; 6] = [
            "DDDDDDDDDD",
            "DPIIIPPPPD",
            "DPPPPPPPPD",
            "DPIIIIIPPD",
            "DPPPPPPPPD",
            "DDDDDDDDDD",
        ];
        let colors = [(b'P', PAPER), (b'I', INK), (b'D', PAPER_DARK)];
        let art = Art::new(&WIDE, &colors)
            .turn(turn)
            .size(size, size.max(1.0));
        stage.brush.art(x, y, &art);
    }
}

// --------------------------------------------------------------------- hides

/// How deep it goes.
const DEEP: f64 = 66.0;
const UNDER: (f64, f64) = (2.3, 4.9);

fn depth(t: f64) -> f64 {
    let down = DEEP * Both.at(part(t, 1.35, 2.2));
    // Out like a cork, above the folder, and down on its feet.
    let out = Out.at(part(t, UNDER.1, 5.3));
    let back = In.at(part(t, 5.3, 5.57));
    if t < UNDER.1 {
        down
    } else {
        mix(mix(DEEP, -24.0, out), 0.0, back)
    }
}

fn hides(t: f64) -> Pose {
    let mut act = at(t);
    let left = hold(t, 0.15, 0.65, 0.12);
    let right = hold(t, 0.65, 1.2, 0.12);
    act.look.x += 8.0 * (right - left);
    act.lean += 0.07 * (right - left);
    let sinks = hold(t, 1.25, 2.3, 0.2);
    act.up[0] += 16.0 * sinks;
    act.up[1] += 16.0 * sinks;
    act.x += 2.0 * sinks * (t * 24.0).sin();
    let peekaboo = hold(t, UNDER.1, 6.0, 0.14);
    act.up[0] += 27.0 * peekaboo;
    act.up[1] += 27.0 * peekaboo;
    act.out[0] += 4.0 * peekaboo;
    act.out[1] += 4.0 * peekaboo;
    act.open += 0.3 * hold(t, UNDER.1, 5.45, 0.08);
    act.sq -= 0.16 * bump(t, 5.54, 5.8);
    let laughs = hold(t, 5.75, 6.6, 0.12);
    act.sq += 0.06 * laughs * (t * 30.0).sin();
    act.lift += 3.0 * laughs * (t * 30.0).sin().max(0.0);
    act.lean -= 0.08 * laughs;
    act.mood = [if (5.5..6.6).contains(&t) { Happy } else { Dot }; 2];
    let mut pose = act.pose();
    let d = depth(t);
    pose.y -= d;
    for foot in &mut pose.feet {
        foot.y -= d;
    }
    pose
}

const LID: f64 = 52.0;

fn hides_lid(t: f64) -> (f64, f64) {
    let open = go(t, 0.7, 1.15) * (1.0 - In.at(part(t, 2.15, 2.4)));
    let again = Out.at(part(t, UNDER.1, 5.05)) * (1.0 - go(t, 6.35, 6.6));
    (LID * pop(t, 0.65, 6.75).min(1.0), 1.95 * open.max(again))
}

fn hides_behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let (long, angle) = hides_lid(t);
    if angle > 0.6 {
        stage.brush.bar(112.0, FLOOR - 6.0, 58, 6, DARK);
    }
    if !(UNDER.0..UNDER.1).contains(&t) {
        lid(stage, HINGE, long, angle);
    }
}

fn hides_front(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (UNDER.0..UNDER.1).contains(&t) {
        // Raised a little, with somebody looking out from under it.
        let gap = 12.0 * hold(t, 2.4, UNDER.1 + 0.02, 0.2);
        let crawls = hold(t, 2.75, 4.75, 0.25);
        let way = -(TAU * (t - 2.75) / 1.6).cos();
        let over = 8.0 * way * crawls;
        let (long, angle) = hides_lid(t);
        let hinge = Vec2::new(HINGE.x + over, HINGE.y - gap);
        if gap > 2.0 {
            stage
                .brush
                .bar(114.0 + over, FLOOR - gap, 52, gap as i32 / 2 * 2, DARK);
        }
        lid(stage, hinge, long, angle);
        let shut = bump(t, 3.2, 3.34) + bump(t, 4.25, 4.39);
        if gap > 9.0 {
            let x = 140.0 + over + 9.0 * way * crawls;
            let tall = if shut > 0.4 { 2 } else { 8 };
            for side in [-9.0, 5.0] {
                let y = FLOOR - 6.0 - f64::from(tall / 2);
                stage.brush.bar(x + side, y, 6, tall, GLARE);
                if tall > 4 {
                    let look = 2.0 * (t * 4.0).sin().signum() * crawls;
                    stage.brush.bar(x + side + 2.0 + look, y + 2.0, 2, 4, DARK);
                }
            }
        }
    }
    if let Some(u) = life(t, UNDER.1 + 0.08, 0.7) {
        for i in 0..8 {
            let angle = PI * (0.06 + 0.125 * f64::from(i));
            let r = 34.0 + 46.0 * Out.at(u);
            let size = if u > 0.7 { 2 } else { 3 };
            let color = [GOLD, 0x5AA9F0, 0xF0718A][i as usize % 3];
            let (x, y) = (CX + r * angle.cos(), FLOOR - 20.0 - r * angle.sin());
            stage.brush.star(x, y, size, color);
        }
    }
}

// ------------------------------------------- no room above: in through the front

/// The pet hangs before the picture of the folder. Its front folds down like
/// the door of an oven, round its lower edge.
const SILL: f64 = 212.0;
const TALL: f64 = 36.0;
/// How far the door swings.
const DOWN: f64 = 2.16;
/// From this moment to that one the pet is painted here.
const IN: f64 = 1.5;
const BACK: f64 = 6.1;

fn crawls(t: f64) -> Pose {
    let mut act = at(t);
    let ready = hold(t, 0.8, IN, 0.2);
    act.up[0] += 8.0 * ready;
    act.up[1] += 8.0 * ready;
    act.hidden = (IN..BACK).contains(&t);
    // Sits down, and pats it shut.
    let sits = hold(t, BACK, 6.9, 0.16);
    act.crouch += 9.0 * sits;
    let pats = hold(t, 6.15, 6.85, 0.14);
    let tap = bump(t, 6.52, 6.62) + bump(t, 6.64, 6.74);
    let lift = go(t, 6.25, 6.5);
    act.touch(
        1,
        Vec2::new(168.0, mix(212.0, 190.0, lift) + 6.0 * tap),
        pats,
    );
    act.look.x += 5.0 * pats;
    act.look.y += 4.0 * pats;
    act.mood = [if (6.5..6.9).contains(&t) { Happy } else { Dot }; 2];
    let mut pose = act.pose();
    let turned = go(t, 0.15, 0.75) * if t < BACK { 1.0 } else { 0.0 };
    whirl(&mut pose, PI * turned);
    pose
}

/// How far the door is open, and how much of it there is.
fn door(t: f64) -> (f64, f64) {
    let first = go(t, 0.95, 1.4) * (1.0 - In.at(part(t, 4.2, 4.45)));
    let second = go(t, 5.45, 5.75) * (1.0 - go(t, 6.25, 6.5));
    (DOWN * first.max(second), pop(t, 0.6, 6.9).min(1.0))
}

fn oven(stage: &mut Stage<'_, '_>) {
    let (angle, size) = door(stage.t);
    if size < 0.1 {
        return;
    }
    let half = (24.0 * size / 2.0) as i32 * 2;
    let tall = (TALL * size / 2.0) as i32 * 2;
    let x = CX - f64::from(half);
    let b = &mut *stage.brush;
    if angle > 0.05 {
        // The inside: dark, and warm further in.
        let top = SILL - f64::from(tall);
        b.bar(x - 2.0, top - 2.0, 2 * half + 4, tall + 2, CARD_DARK);
        b.bar(x, top, 2 * half, tall, DARK);
        if tall > 24 {
            b.bar(x + 6.0, SILL - 22.0, 2 * half - 12, 22, 0x8A4F14);
            b.bar(x + 12.0, SILL - 12.0, 2 * half - 24, 12, 0xC9761F);
            b.bar(x + 16.0, SILL - 4.0, 2 * half - 32, 4, GLOW);
        }
    }
    // The door itself, wider as it comes nearer.
    let reach = f64::from(tall) * angle.cos();
    let (from, to) = (SILL - reach.max(0.0), SILL - reach.min(0.0));
    let rows = (((to - from) / 2.0) as i32).max(2);
    let inner = angle > PI / 2.0;
    for row in 0..rows {
        let y = from + 2.0 * f64::from(row);
        // 0 at the hinge, 1 at the free edge.
        let u = if inner {
            f64::from(row + 1) / f64::from(rows)
        } else {
            f64::from(rows - row) / f64::from(rows)
        };
        let wide = half + (8.0 * angle.sin() * u / 2.0) as i32 * 2;
        let color = if u > 0.94 || (inner && u < 0.1) {
            CARD_DARK
        } else if inner {
            CARD_LIGHT
        } else {
            CARD
        };
        b.bar(CX - f64::from(wide), y, 2 * wide, 2, color);
    }
    if angle <= 0.05 && tall > 20 {
        b.bar(x, SILL - f64::from(tall) + 6.0, 2 * half, 2, CARD_LIGHT);
    }
}

/// The pet on its way in or out: the block of its body and its legs.
#[derive(Clone, Copy)]
struct Shape {
    half: f64,
    top: f64,
    bottom: f64,
    legs: f64,
}

/// As it stands, as it sticks out of the oven, and gone.
const STANDS: Shape = Shape {
    half: 30.0,
    top: 161.0,
    bottom: 201.0,
    legs: 15.0,
};
const STICKS: Shape = Shape {
    half: 20.0,
    top: 190.0,
    bottom: 214.0,
    legs: 15.0,
};
const GONE: Shape = Shape {
    half: 8.0,
    top: 194.0,
    bottom: 198.0,
    legs: 0.0,
};

fn between(a: Shape, b: Shape, u: f64) -> Shape {
    Shape {
        half: mix(a.half, b.half, u),
        top: mix(a.top, b.top, u),
        bottom: mix(a.bottom, b.bottom, u),
        legs: mix(a.legs, b.legs, u),
    }
}

fn climber(stage: &mut Stage<'_, '_>, shape: Shape, x: f64, kick: f64, face: bool) {
    let t = stage.t;
    let palette = *stage.palette;
    let b = &mut *stage.brush;
    let half = (shape.half / 2.0) as i32 * 2;
    let top = (shape.top / 2.0) as i32 * 2;
    let h = ((shape.bottom - shape.top) / 2.0) as i32 * 2;
    let (left, top) = (x - f64::from(half), f64::from(top));
    let bottom = top + f64::from(h);
    let scale = shape.half / 30.0;
    for (i, toe) in [-25.0, -15.0, 10.0, 20.0].into_iter().enumerate() {
        let swing = (t * 17.0 + 2.1 * i as f64).sin();
        let long = (shape.legs + 7.0 * kick * swing) as i32;
        let aside = 4.0 * kick * (t * 13.0 + 1.6 * i as f64).cos();
        if long > 1 {
            let at = x + toe * scale;
            b.bar(at, bottom - 1.0, 5, long / 2, palette.shadow);
            b.bar(
                at + aside,
                bottom - 1.0 + f64::from(long / 2),
                5,
                long - long / 2,
                palette.shadow,
            );
        }
    }
    // Stumps of arms, while there is room for them.
    let arm = (10.0 * ((shape.half - 20.0) / 10.0).clamp(0.0, 1.0)) as i32;
    if arm > 0 {
        b.bar(left - f64::from(arm), top + 15.0, arm, 10, palette.body);
        b.bar(x + f64::from(half), top + 15.0, arm, 10, palette.body);
    }
    b.bar(left, top, 2 * half, h, palette.body);
    if h > 10 {
        b.bar(left, bottom - 5.0, 2 * half, 5, palette.shadow);
        b.bar(
            x - 5.0 * scale,
            top,
            (15.0 * scale) as i32,
            5,
            palette.highlight,
        );
    }
    if face && h > 16 {
        for side in [-20.0, 15.0] {
            b.bar(x + side * scale, top + h as f64 / 4.0, 5, 10, palette.eyes);
        }
    }
}

fn crawled(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    // In head first: the bottom and the legs stay out for a while.
    if (IN..4.2).contains(&t) {
        let enters = go(t, IN, 2.45);
        let goes = In.at(part(t, 3.7, 4.2));
        let mut shape = between(between(STANDS, STICKS, enters), GONE, goes);
        shape.top -= 8.0 * bump(t, IN, 1.85);
        shape.bottom -= 8.0 * bump(t, IN, 1.85);
        let wriggles = hold(t, 2.35, 3.8, 0.15);
        let x = CX + 5.0 * wriggles * (t * 14.0).sin();
        climber(stage, shape, x, wriggles, false);
    }
    // Out again, looking at us.
    if (5.65..BACK).contains(&t) {
        let u = part(t, 5.65, BACK);
        let shape = if u < 0.45 {
            between(GONE, STICKS, Out.at(u / 0.45))
        } else {
            between(STICKS, STANDS, Both.at((u - 0.45) / 0.55))
        };
        climber(stage, shape, CX, 0.0, true);
    }
    // What it pushes aside in there.
    for i in 0..4 {
        if let Some(u) = life(t, 2.55 + 0.3 * f64::from(i), 0.8) {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = CX + side * (22.0 + 34.0 * Out.at(u));
            let y = 190.0 - 22.0 * (u * PI).sin() + 34.0 * u * u;
            let size = 1.0 - In.at(part(u, 0.75, 1.0));
            sheet(stage, x, y, side * 3.0 * u, size);
        }
    }
    // Somebody looks out of the closed front.
    let slit = pop(t, 4.45, 5.5);
    if slit > 0.1 {
        let half = (18.0 * slit / 2.0) as i32 * 2;
        stage
            .brush
            .bar(CX - f64::from(half), 182.0, 2 * half, 12, DARK);
        if slit > 0.9 {
            let way = go(t, 4.75, 4.9) - 2.0 * go(t, 5.05, 5.2) + go(t, 5.3, 5.4);
            let tall = if bump(t, 4.98, 5.1) > 0.4 { 2 } else { 8 };
            for side in [-9.0, 5.0] {
                let x = CX + side + 6.0 * way;
                stage
                    .brush
                    .bar(x, 188.0 - f64::from(tall / 2), 6, tall, GLARE);
                if tall > 4 {
                    stage
                        .brush
                        .bar(x + 2.0 + 2.0 * way.signum(), 186.0, 2, 4, DARK);
                }
            }
        }
    }
    // A small cloud where the door bangs.
    for from in [4.42, 6.5] {
        if let Some(u) = life(t, from, 0.35) {
            for side in [-1.0, 1.0] {
                let puff = Puff {
                    r: 7.0,
                    rise: 5.0,
                    ..Puff::SMOKE
                };
                stage.brush.puff(CX + side * 28.0, 204.0, u, &puff);
            }
        }
    }
}

// --------------------------------------------------------------- a paper plane

/// It comes out of the folder, goes round the pet and flies back in.
const FLIES: (f64, f64) = (1.45, 5.2);
const CATCHES: f64 = 3.35;

/// Where the plane is, and where it is heading (an angle, 0 to the right).
fn plane(t: f64) -> Option<(Vec2, f64)> {
    let place = |u: f64| {
        // Twice round the head, out of the right side and into the left one.
        let angle = 0.9 - (std::f64::consts::TAU * 2.0 - 1.3) * u;
        let wide = (6.0 * u).min(1.0) * (6.0 * (1.0 - u)).min(1.0);
        let round = Vec2::new(
            CX + (30.0 + 32.0 * wide) * angle.cos(),
            142.0 + (34.0 - 8.0 * wide) * angle.sin(),
        );
        let low = (1.0 - 5.0 * u).max(1.0 - 5.0 * (1.0 - u)).clamp(0.0, 1.0);
        Vec2::new(round.x, round.y + (176.0 - round.y) * low)
    };
    if !(FLIES.0..FLIES.1).contains(&t) {
        return None;
    }
    let u = part(t, FLIES.0, FLIES.1);
    let (a, b) = (place(u), place((u + 0.01).min(1.0)));
    Some((a, (b.y - a.y).atan2(b.x - a.x)))
}

fn marvels(t: f64) -> Pose {
    let mut act = at(t);
    // It drums on the folder with both paws.
    let drums = hold(t, 0.3, 1.45, 0.15);
    for side in [0, 1] {
        let beat = (t * 17.0 + 3.1 * side as f64).sin();
        act.up[side] += drums * (3.0 + 6.0 * beat);
        act.out[side] += 2.0 * drums;
    }
    act.look.y += 3.0 * drums;
    if let Some((at, _)) = plane(t) {
        let soft = hold(t, FLIES.0, FLIES.1, 0.2);
        act.look.x += soft * ((at.x - CX) / 9.0).clamp(-6.0, 6.0);
        act.look.y += soft * ((at.y - 176.0) / 9.0).clamp(-4.5, 0.0);
        act.lean += 0.05 * soft * ((at.x - CX) / 60.0).clamp(-1.0, 1.0);
    }
    // Nearly caught.
    act.sq -= 0.1 * bump(t, CATCHES - 0.3, CATCHES);
    act.hop(&[(CATCHES, CATCHES + 0.45, 20.0)]);
    let grabs = hold(t, CATCHES - 0.05, CATCHES + 0.5, 0.12);
    let shrugs = hold(t, 5.45, 6.4, 0.18);
    for side in [0, 1] {
        act.up[side] += 17.0 * grabs + 12.0 * shrugs;
        act.out[side] += 3.0 * shrugs;
    }
    act.sq += 0.05 * shrugs;
    act.mood = [match t {
        _ if (CATCHES..CATCHES + 0.5).contains(&t) => Squeeze,
        _ if (5.4..6.5).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

fn flown(stage: &mut Stage<'_, '_>) {
    const PLANE: [&str; 7] = [
        "WW.........",
        "WWWWW......",
        ".WWWWWWWW..",
        "..DDDDDDWWW",
        "..WWWWWWW..",
        "..WWWW.....",
        ".WW........",
    ];
    let t = stage.t;
    let colors = [(b'W', PAPER), (b'D', INK)];
    if let Some((at, turn)) = plane(t) {
        let u = part(t, FLIES.0, FLIES.1);
        let size = 1.7 * (12.0 * u).min(1.0).min(12.0 * (1.0 - u));
        // A dotted line behind it.
        for back in 1..=4 {
            if let Some((was, _)) = plane(t - 0.09 * f64::from(back)) {
                stage.brush.bar(was.x, was.y, 3, 3, PAPER_DARK);
            }
        }
        let art = Art::new(&PLANE, &colors).turn(turn).size(size, size);
        stage.brush.art(at.x, at.y, &art);
    }
    for (from, x) in [(FLIES.0, CX + 26.0), (FLIES.1 - 0.05, CX - 26.0)] {
        if let Some(u) = life(t, from, 0.35) {
            for side in [-1.0, 0.0, 1.0] {
                let far = 5.0 + 11.0 * u;
                stage.brush.bar(x + side * far, 172.0 - far, 3, 3, GOLD);
            }
        }
    }
}
