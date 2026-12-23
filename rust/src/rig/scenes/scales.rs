//! Scene 42, "it depends": scales that never settle, and shrug as well.
use super::cast::{Act, Mood, Tracks};
use super::paint::{pop, Art, Colors, QUESTION};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Flat, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 42,
    pose,
    holds: |t| {
        let apple = (0.76..0.84).contains(&t) || (1.46..1.56).contains(&t);
        [false, apple || (3.15..3.94).contains(&t)]
    },
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.2, 0.0, Both), (0.46, -50.0, Out), (2.82, -50.0, Both), (3.06, -38.0, Both),
        (3.95, -38.0, Both), (4.2, -50.0, Both), (6.28, -50.0, Both), (6.7, 0.0, Lin)],
    sq: &[(0.2, 1.0, Both), (0.3, 1.06, Both), (0.46, 0.9, Out), (0.64, 1.0, Both),
        (0.8, 0.93, Both), (0.92, 1.08, Out), (1.14, 1.0, Both), (1.42, 0.9, Both),
        (1.56, 1.12, Out), (1.86, 1.0, Both), (2.9, 1.0, Both), (3.12, 1.16, Both),
        (3.94, 1.18, Both), (4.1, 1.0, Both), (4.3, 1.05, Both), (4.48, 1.03, Both),
        (4.56, 0.95, Out), (4.9, 1.0, Both), (5.36, 0.98, Both), (5.46, 0.9, Both),
        (5.56, 1.1, Over), (5.86, 1.1, Both), (6.04, 0.97, Both), (6.2, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.34, -0.1, Both), (0.56, 0.0, Both), (0.8, -0.09, Both),
        (0.92, 0.1, Out), (1.12, 0.03, Both), (1.42, -0.12, Both), (1.56, 0.13, Out),
        (1.8, 0.04, Both), (2.0, 0.0, Both), (3.0, 0.05, Both), (3.94, 0.05, Both),
        (4.14, -0.06, Both), (4.5, -0.06, Both), (4.6, 0.0, Both), (6.2, 0.0, Both),
        (6.34, 0.08, Both), (6.56, 0.0, Both)],
    up: [
        &[(0.2, 0.0, Both), (0.3, 12.75, Out), (0.5, 0.0, Both), (3.94, 0.0, Both),
            (4.14, 15.75, Both), (4.4, 14.25, Both), (4.7, 0.0, Both), (5.4, -2.25, Both),
            (5.6, 22.5, Out), (5.86, 22.5, Both), (6.06, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.3, 12.75, Out), (0.5, 0.0, Both), (0.64, -3.75, Both),
            (0.8, -3.0, Both), (0.88, 21.75, Out), (1.1, 5.25, Both), (1.3, -3.75, Both),
            (1.44, -3.75, Both), (1.56, 26.25, Out), (1.8, 8.25, Both), (2.1, 0.0, Both),
            (4.1, 17.25, Both), (4.4, 14.25, Both), (4.7, 0.0, Both), (5.4, -2.25, Both),
            (5.6, 22.5, Out), (5.86, 22.5, Both), (6.06, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.5, 1.0, Both), (0.62, 0.3, Both), (0.7, 0.3, Both), (0.8, 1.0, Both),
            (1.18, 1.0, Both), (1.3, 0.3, Both), (1.38, 0.3, Both), (1.48, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (1.0, 5.0, Both), (1.9, 5.0, Both),
            (2.1, 3.5, Both), (2.3, 5.5, Both), (2.55, 2.5, Both), (2.8, 5.5, Both),
            (3.06, 4.5, Both), (5.3, 4.5, Both), (5.44, 0.0, Both), (5.92, 0.0, Both),
            (6.04, 4.5, Both), (6.4, 4.5, Both), (6.6, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.3, -3.6, Both), (0.6, -2.0, Both),
            (3.0, -2.0, Both), (3.2, -3.6, Both), (5.3, -2.0, Both), (5.44, 0.0, Both),
            (6.04, -1.2, Both), (6.4, -4.4, Both), (6.62, 0.0, Both)],
    ],
    open: &[(3.94, 1.0, Both), (4.06, 1.3, Both), (4.5, 1.3, Both), (4.62, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.1, Flat, Flat), (3.6, Squeeze, Squeeze), (3.92, Dot, Dot),
        (4.72, Flat, Flat), (5.06, Dot, Dot), (5.48, Flat, Flat), (6.02, Dot, Dot)],
    blinks: &[0.7, 2.44, 4.64, 6.72],
    breath: &[(3.0, 1.0, Both), (3.1, 0.0, Both), (4.5, 0.0, Both), (5.0, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const DROP: &[Key] = &[(0.02, -240.0, Both), (0.4, 0.0, In), (0.47, -6.0, Out), (0.54, 0.0, In),
    (6.3, 0.0, Both), (6.62, -250.0, In)];
#[rustfmt::skip]
const SHRUG: &[Key] = &[(5.4, 0.0, Both), (5.6, 1.0, Both), (5.86, 1.0, Both), (6.04, 0.0, In)];
/// An apple lands on a pan: when, and the side.
const APPLES: [(f64, f64); 2] = [(1.14, -1.0), (1.86, 1.0)];
/// So long before, it is in the hand beside the body.
const READY: f64 = 0.33;
const FREE: f64 = 4.5;

const FLOOR: f64 = 216.0;
const PLACE: f64 = 194.0;
const BRASS: [u32; 3] = [0xD9A23A, 0xFFE08A, 0xA87524];
const APPLE: [&str; 9] = [
    "....D...", "...DGG..", ".XXDXXX.", "XLXXXXXX", "XLXXXXXX", "XXXXXXXS", "XXXXXXSS", ".XXXXSS.",
    "..XX.S..",
];
const RED: Colors = &[
    (b'X', 0xE5405E),
    (b'L', 0xFFB3BF),
    (b'S', 0xB5284A),
    (b'D', 0x7A4A2C),
    (b'G', 0x57B560),
];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.2, 0.46, 13.0)]);
    act.steps(&[(2.8, 3.08), (3.94, 4.22), (6.27, 6.71)]);
    // The head goes along with the beam.
    let along = [
        (2.0, 0.0, Both),
        (2.3, 1.0, Both),
        (2.94, 1.0, Both),
        (3.06, 0.0, Both),
        (4.6, 0.0, Both),
        (4.9, 1.0, Both),
        (5.2, 1.0, Both),
        (5.34, 0.0, Both),
    ];
    act.lean += sample(t, &along) * beam(t);
    let hold = [
        (3.0, 0.0, Both),
        (3.15, 1.0, Both),
        (3.94, 1.0, Both),
        (4.12, 0.0, Both),
    ];
    act.touch(1, Vec2::new(PLACE - 43.0, FLOOR - 90.0), sample(t, &hold));
    if (3.2..3.95).contains(&t) {
        act.shake = 0.8 * (t * 75.0).sin();
    }
    act.pose()
}

/// Angle of the beam: thrown by each weight, damped, and yet never quite still.
fn beam(t: f64) -> f64 {
    if t >= FREE {
        let sway = [
            (FREE, 0.0, Both),
            (4.95, 1.0, Both),
            (5.3, 1.0, Both),
            (5.42, 0.0, Both),
        ];
        return 0.17 * ((t - FREE) * 6.2).sin() * sample(t, &sway);
    }
    let mut angle = 0.0;
    for (from, throw) in [(0.44, 0.1), (1.14, 0.42), (1.86, -0.42), (2.36, 0.14)] {
        let u = t - from;
        if u > 0.0 {
            angle += throw * (1.0 - (-9.0 * u).exp()) * (-u).exp() * (u * 7.5).cos();
        }
    }
    let loaded = [
        (1.14, 0.0, Both),
        (1.4, 1.0, Both),
        (1.86, 1.0, Both),
        (2.1, 0.0, Both),
    ];
    let restless = [(2.0, 0.0, Both), (2.5, 1.0, Both)];
    let angle =
        0.8 * angle + 0.34 * sample(t, &loaded) + 0.1 * (t * 6.2).sin() * sample(t, &restless);
    angle * (1.0 - Both.at(part(t, 3.06, 3.2)))
}

/// The end of the beam on a side; both go up when it shrugs.
fn end(t: f64, side: f64, foot: f64) -> Vec2 {
    let (angle, shrug) = (beam(t), sample(t, SHRUG));
    let top = foot - 92.0 + 5.0 * shrug;
    Vec2::new(
        PLACE + side * 46.0 * angle.cos(),
        top - side * 46.0 * angle.sin() - 20.0 * shrug,
    )
}

fn pan(t: f64, side: f64, foot: f64) -> Vec2 {
    let end = end(t, side, foot);
    let sway = 3.0 * (t * 6.2 + 1.0).sin() * (beam(t).abs() * 8.0).min(1.0);
    Vec2::new(end.x + sway, end.y + 38.0)
}

fn scales(b: &mut Brush<'_>, t: f64) {
    let foot = FLOOR + sample(t, DROP).min(0.0);
    if foot < 4.0 {
        return;
    }
    let top = foot - 92.0 + 5.0 * sample(t, SHRUG);
    b.bar(PLACE - 22.0, foot - 6.0, 44, 6, BRASS[2]);
    b.bar(PLACE - 22.0, foot - 6.0, 44, 2, BRASS[0]);
    b.bar(PLACE - 14.0, foot - 10.0, 28, 4, BRASS[0]);
    let long = px(foot - 10.0) - px(top);
    b.bar(PLACE - 3.0, top, 6, long, BRASS[0]);
    b.bar(PLACE - 3.0, top, 2, long, BRASS[1]);
    let hub = Vec2::new(PLACE, top);
    for (lands, side) in APPLES {
        let (end, pan) = (end(t, side, foot), pan(t, side, foot));
        b.line(hub, end, 6, BRASS[0]);
        let shine = |at: Vec2| Vec2::new(at.x, at.y - 2.0);
        b.line(shine(hub), shine(end), 2, BRASS[1]);
        for q in [-17.0, 17.0] {
            b.line(end, Vec2::new(pan.x + q, pan.y), 2, 0x8A7A5A);
        }
        for (j, w) in [20, 20, 16, 10].into_iter().enumerate() {
            let y = pan.y + 2.0 * j as f64;
            b.bar(
                pan.x - f64::from(w),
                y,
                2 * w,
                2,
                BRASS[usize::from(j == 0)],
            );
        }
        if t >= lands {
            let hop = 3.0 * bump(t, lands, lands + 0.14);
            b.art(pan.x, pan.y - 8.0 - hop, &Art::new(&APPLE, RED));
        }
    }
    b.disc(PLACE, top, 6.0, BRASS[1]);
    b.disc(PLACE, top, 3.0, BRASS[2]);
}

fn behind(stage: &mut Stage<'_, '_>) {
    let (t, hand) = (stage.t, stage.palm(1));
    scales(stage.brush, t);
    for (lands, _) in APPLES {
        if (lands - 0.48..lands - READY).contains(&t) {
            // The hand brings it out from behind the back.
            let hidden = 26.0 * (1.0 - Both.at(part(t, lands - 0.48, lands - READY)));
            let (x, y) = (hand.x + 2.0 - hidden, hand.y - 11.0);
            stage.brush.art(x, y, &Art::new(&APPLE, RED));
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    let hand = stage.palm(1);
    for (lands, side) in APPLES {
        // Thrown on the pan, flat enough to pass under the beam.
        if (lands - READY..lands).contains(&t) {
            let u = part(t, lands - 0.3, lands);
            let from = Vec2::new(hand.x + 2.0, hand.y - 11.0);
            let to = pan(lands, side, FLOOR);
            let x = from.x + (to.x - from.x) * u;
            let y = from.y + (to.y - 8.0 - from.y) * u - 44.0 * u * (1.0 - u);
            stage.brush.art(x, y, &Art::new(&APPLE, RED));
            stage.arm(1);
        }
    }
    if (2.98..4.12).contains(&t) {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(PLACE, FLOOR, (t - 0.4) / 0.35, 34.0, 6);
    let size = pop(t, 5.0, 5.42);
    let ask = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]).sign();
    b.art(head.x, head.y - 14.0, &ask.size(size, size));
}
