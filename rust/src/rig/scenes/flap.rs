//! On a folder of the desktop: it lifts a flap, peeps in, dives in head first
//! and hides inside. Nothing is painted below the rim, so whatever goes down
//! there is in the folder.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM};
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

pub(super) static FLAP: [Scene; 4] = [
    Scene {
        pose: peeps,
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
    Scene::BARE,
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

/// Where it sits to look, left of the middle.
const ASIDE: f64 = -30.0;

fn peeps(t: f64) -> Pose {
    let mut act = at(t);
    act.x += ASIDE * (go(t, 0.15, 0.65) - go(t, 4.85, 5.35));
    act.stride((0.15, 0.65), (0.0, ASIDE));
    act.stride((4.85, 5.35), (ASIDE, 0.0));
    let sits = hold(t, 0.6, 4.9, 0.3) + hold(t, 5.35, 6.5, 0.25);
    act.crouch += 9.0 * sits;
    let peers = hold(t, 0.7, 4.7, 0.25);
    act.look.x += 6.0 * peers;
    act.look.y += 4.0 * peers;
    act.lean += 0.14 * hold(t, 0.8, 2.3, 0.25);
    // Lifts the flap, then the arm goes in.
    let lifts = hold(t, 0.8, 1.75, 0.25);
    let end = flap_end(t);
    act.touch(1, Vec2::new(end.x, end.y), lifts);
    let dips = hold(t, 1.75, 2.75, 0.3);
    act.touch(1, Vec2::new(148.0, 213.0), dips);
    act.lean += 0.1 * dips;
    act.sq -= 0.04 * dips;
    // Up with the paper, and down with it again.
    let pulls = go(t, 2.45, 3.45) * (1.0 - go(t, 4.0, 4.55));
    act.touch(1, Vec2::new(152.0, 168.0), pulls);
    act.look.y -= 8.0 * hold(t, 3.0, 3.9, 0.2);
    let stuffs = hold(t, 4.0, 4.65, 0.1);
    act.up[0] += stuffs * (8.0 + 12.0 * (t * 26.0).sin());
    act.sq += 0.05 * stuffs * (t * 26.0).sin();
    act.hop(&[(3.5, 3.78, 7.0)]);
    let amazed = hold(t, 1.3, 2.0, 0.12) + hold(t, 3.45, 4.0, 0.08);
    act.open += 0.35 * amazed;
    // Nothing happened here.
    let innocent = hold(t, 5.35, 6.4, 0.2);
    act.look.x -= 6.0 * innocent;
    act.look.y -= 5.0 * innocent;
    act.lean += 0.06 * innocent * (t * 6.0).sin();
    act.up[0] -= 5.0 * innocent;
    act.mood = [match t {
        _ if (4.05..4.65).contains(&t) => Squeeze,
        _ if (5.5..6.35).contains(&t) => Happy,
        _ => Dot,
    }; 2];
    act.pose()
}

fn flap_hinge(t: f64) -> Vec2 {
    Vec2::new(mix(176.0, 156.0, go(t, 4.85, 5.35)), 213.0)
}

fn flap_angle(t: f64) -> f64 {
    let open = go(t, 1.0, 1.45) * (1.0 - In.at(part(t, 4.55, 4.75)));
    1.05 * open + 0.03 * (t * 7.0).sin() * open
}

fn flap_long(t: f64) -> f64 {
    mix(30.0, 44.0, go(t, 4.85, 5.35)) * pop(t, 0.35, 6.75).min(1.0)
}

fn flap_end(t: f64) -> Vec2 {
    let (hinge, angle) = (flap_hinge(t), flap_angle(t));
    Vec2::new(hinge.x - 30.0 * angle.cos(), hinge.y - 30.0 * angle.sin())
}

fn peeped(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let hinge = flap_hinge(t);
    let open = flap_angle(t) / 1.05;
    if open > 0.05 {
        // The mouth, and warm light in it.
        stage.brush.bar(134.0, FLOOR - 6.0, 42, 6, DARK);
        let w = (34.0 * open) as i32 / 2 * 2;
        stage
            .brush
            .bar(154.0 - f64::from(w / 2), FLOOR - 4.0, w, 4, GLOW);
        let shine = open * (1.0 - go(t, 3.9, 4.4));
        for i in 0..5 {
            let k = f64::from(i);
            let flicker = 0.75 + 0.25 * (t * 9.0 + 2.1 * k).sin();
            let angle = PI * (0.66 - 0.085 * k);
            let long = (26.0 + 16.0 * chance(i as usize, 3)) * shine * flicker;
            if long > 8.0 {
                let on = |r: f64| {
                    let x = 146.0 + 4.0 * k + r * angle.cos();
                    Vec2::new(x, FLOOR - 7.0 - r * angle.sin())
                };
                let color = if i % 2 == 0 { GLOW } else { GLARE };
                stage.brush.line(on(6.0), on(long), 2, color);
            }
        }
        // It shines on the side of its face.
        if shine > 0.5 {
            let body = stage.body;
            let x = body.right() - 4;
            body.band(stage.brush, x, x + 4, body.top + 6, 28, 0xFFF2A35E);
        }
    }
    lid(stage, hinge, flap_long(t), flap_angle(t));
    // A chain of paper on its hand: what is still down there is not seen.
    if (2.3..4.6).contains(&t) {
        let palm = stage.palm(1);
        let sway = (t * 8.0).sin() * go(t, 2.6, 3.2);
        for i in (0..3).rev() {
            let k = f64::from(i);
            let x = palm.x + 10.0 + 9.0 * (k % 2.0) + 2.0 * sway * k;
            let y = palm.y + 8.0 + 19.0 * k;
            let turn = -0.13 + 0.26 * (k % 2.0);
            sheet(stage, x, y, turn, 1.0);
        }
        stage.arm(1);
    }
    let head = stage.head();
    let bang = pop(t, 3.5, 4.05);
    stage.brush.bang(head.x - 6.0, head.y - 8.0, bang, ALARM);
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
    (56.0 * pop(t, 0.2, 6.75).min(1.0), 1.95 * open)
}

const HINGE: Vec2 = Vec2 { x: 170.0, y: 213.0 };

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
            stage.brush.bar(106.0, FLOOR - 6.0, 68, 6, CARD);
            stage.brush.bar(106.0, FLOOR - 6.0, 68, 2, CARD_LIGHT);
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

const LID: f64 = 56.0;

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
                .bar(116.0 + over, FLOOR - gap, 52, gap as i32 / 2 * 2, DARK);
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
