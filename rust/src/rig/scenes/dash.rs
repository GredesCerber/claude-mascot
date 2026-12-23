//! Scene 7, dash: so fast that the eyes come after.
use super::cast::{chance, Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::{life, pop, Art, Puff, QUESTION};
use super::{Scene, Stage};
use crate::rig::draw::{px, Body, Brush};
use crate::rig::keys::{bump, part, sample, Ease};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::PI;

use Ease::{Both, In, Lin, Out, Out3, Over};
use Mood::{Angry, Dot, Flat};

pub(super) const SCENE: Scene = Scene {
    id: 7,
    pose,
    // One of its own eyes.
    holds: |t| [false, (CAUGHT..4.14).contains(&t)],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.7,
    x: &[(0.3, 0.0, Both), (1.18, -10.0, Both), (2.0, -10.0, Both), (2.01, 10.0, Both),
        (2.4, 10.0, Both), (2.86, 44.0, Out3), (5.0, 44.0, Both), (5.9, 0.0, Lin)],
    sq: &[(0.2, 1.0, Both), (0.42, 0.88, Both), (0.9, 0.84, Both), (1.18, 0.78, Both),
        (1.3, 0.8, Out), (2.0, 0.82, Both), (2.4, 0.86, Both), (2.86, 1.12, Out),
        (3.0, 0.96, Both), (3.12, 1.0, Both), (3.86, 1.0, Both), (3.94, 1.08, Out),
        (4.05, 0.95, Both), (4.2, 1.0, Both), (4.5, 1.05, Both), (4.72, 0.9, Both),
        (4.95, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.42, -0.14, Both), (0.8, -0.2, Both), (1.16, -0.26, Both),
        (1.24, 0.1, In), (2.1, 0.1, Both), (2.38, -0.1, Both), (2.5, -0.34, Out),
        (2.8, -0.3, Both), (2.92, 0.1, Over), (3.08, 0.0, Both), (3.2, -0.07, Both),
        (3.34, 0.07, Both), (3.5, 0.0, Both), (3.84, 0.0, Both), (3.93, 0.14, Out),
        (4.06, -0.05, Both), (4.2, 0.0, Both), (5.02, 0.0, Both), (5.1, -0.08, Both),
        (5.8, -0.08, Both), (5.98, 0.0, Both)],
    spread: &[(2.2, 0.0, Both), (2.38, 9.0, Both), (2.8, 9.0, Both), (2.95, 0.0, Both)],
    up: [
        &[(0.2, 0.0, Both), (0.42, 11.25, Both), (0.7, 0.75, Both), (0.82, 12.75, Both),
            (0.94, 0.75, Both), (1.04, 14.25, Both), (1.14, 2.25, Both), (1.24, 12.75, Both),
            (2.3, 12.75, Both), (2.44, 24.75, Out), (2.8, 20.25, Both), (2.96, 0.0, Both),
            (3.22, 5.25, Both), (3.55, 5.25, Both), (3.7, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.42, -3.75, Both), (0.7, 11.25, Both), (0.82, -0.75, Both),
            (0.94, 12.75, Both), (1.04, -0.75, Both), (1.14, 14.25, Both), (1.24, 2.25, Both),
            (2.3, 12.75, Both), (2.44, 24.75, Out), (2.8, 20.25, Both), (2.96, 0.0, Both),
            (3.22, 5.25, Both), (3.55, 5.25, Both), (3.7, 5.25, Both), (4.3, 6.75, Both),
            (4.44, 2.25, Both), (4.6, 9.75, Both), (4.74, 9.75, Both), (4.88, 0.0, Both)],
    ],
    over: [
        &[(3.08, 0.0, Both), (3.22, 18.0, Both), (3.32, 26.0, Both), (3.42, 18.0, Both),
            (3.52, 24.0, Both), (3.62, 0.0, Both)],
        &[(3.08, 0.0, Both), (3.22, 18.0, Both), (3.32, 26.0, Both), (3.42, 18.0, Both),
            (3.52, 24.0, Both), (3.62, 0.0, Both), (4.14, 0.0, Both), (4.26, 20.0, Both),
            (4.3, 20.0, Both), (4.44, 0.0, Both), (4.5, 0.0, Both), (4.6, 24.0, Both),
            (4.72, 8.0, Both), (4.8, 0.0, Both)],
    ],
    look: [
        &[(0.08, 0.0, Both), (0.2, 5.0, Both), (1.3, 5.0, Both), (2.0, 0.0, Both),
            (4.44, 0.0, Both), (4.5, -5.0, Both), (4.6, -5.0, Both), (4.7, 0.0, Both),
            (5.02, -3.5, Both), (5.8, -3.5, Both), (6.0, 0.0, Both)],
        &[],
    ],
    open: &[(1.3, 1.0, Both), (3.6, 1.3, Both), (4.2, 1.3, Both), (4.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.44, Angry, Angry), (1.6, Dot, Dot), (4.7, Flat, Flat),
        (5.0, Dot, Dot)],
    blinks: &[0.14, 4.38, 5.9, 6.3],
    breath: &[(0.3, 1.0, Both), (0.5, 0.0, Both), (3.0, 0.5, Both), (4.4, 1.0, Both)],
    ..Tracks::REST
};
/// Too fast for the rig: the double runs out on one side and in on the other.
const LEAVES: f64 = 1.2;
const RETURNS: f64 = 2.12;
const BRAKES: f64 = 2.4;
/// The eyes set off after it; one of them is caught, and put back.
const EYES: f64 = 3.62;
const CAUGHT: f64 = 3.92;
const BACK_IN: f64 = 4.28;

const FLOOR: f64 = 216.0;
const MIDDLE: f64 = 140.0;
const AIR: [u32; 3] = [0xB4BAC6, 0xC9CED8, 0x969DAC];
/// Px per second.
const EYE_SPEED: f64 = 800.0;

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (0.42..LEAVES).contains(&t) {
        // Runs on the spot first.
        let speed = [(0.42, 0.0, Both), (0.7, 1.2, In), (1.2, 6.2, Lin)];
        let phase = PI * 2.0 * sample(t, &speed);
        let up = 9.0 * part(t, 0.42, 0.55) * (1.0 - part(t, 1.12, LEAVES));
        act.feet = [0.0, PI, 0.0, PI].map(|side| up * (phase + side).sin().max(0.0));
        act.shake = 0.9 * (t * 80.0).sin() * part(t, 0.6, LEAVES);
    }
    // Skids over the ground more than on it.
    act.lift = 4.0 * bump(t, BRAKES - 0.3, 2.92);
    act.steps(&[(4.98, 5.92)]);
    act.hidden = (LEAVES..BRAKES).contains(&t);
    act.back = (2.0..BACK_IN).contains(&t);
    let reach = [
        (3.74, 0.0, Both),
        (3.86, 1.0, Both),
        (4.02, 1.0, Both),
        (4.18, 0.0, Both),
    ];
    let body = Body::of(&act.pose());
    let at = Vec2::new(f64::from(body.right()) + 17.0, f64::from(body.top) + 16.0);
    act.touch(1, at, sample(t, &reach));
    act.pose()
}

fn runner(t: f64) -> Doll {
    let leaves = t < 1.6;
    let x = if leaves {
        MIDDLE - 10.0 + 230.0 * In.at(part(t, LEAVES, 1.38))
    } else {
        -70.0 + 220.0 * part(t, RETURNS, BRAKES)
    };
    let low = if leaves { 0.84 } else { 0.9 };
    Doll {
        at: Vec2::new(x, FLOOR - 30.0 * low - 2.0),
        turn: if leaves {
            0.24 - 0.34 * Both.at(part(t, LEAVES, 1.32))
        } else {
            -0.05
        },
        size: (1.2, low),
        swing: 9.0 * (t * 70.0).sin(),
        blank: !leaves,
        ..Doll::STANDING
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if (0.5..1.26).contains(&t) {
        for k in 0..3 {
            let u = (t * 5.0 + 0.33 * k as f64).fract();
            let smoke = Puff {
                r: 9.0 * sample(t, &[(0.5, 0.4, Both), (1.2, 1.2, Both)]),
                n: 4,
                rise: 8.0,
                seed: k,
                ..Puff::SMOKE
            };
            stage
                .brush
                .puff(MIDDLE - 34.0 - 26.0 * u, FLOOR - 14.0, u, &smoke);
        }
    }
    ghost(stage);
}

/// Its own shape in dust, eaten away cell by cell.
fn ghost(stage: &mut Stage<'_, '_>) {
    let Some(u) = life(stage.t, 1.24, 0.86) else {
        return;
    };
    for j in 0..15 {
        for i in 0..20 {
            let (x, up) = (4.0 * f64::from(i) - 38.0, 4.0 * f64::from(j) - 28.0);
            let k = (20 * j + i) as usize;
            if chance(k, 0) > u.powf(1.4) && Doll::STANDING.cell(x, up).is_some() {
                let x = MIDDLE - 10.0 + x - 2.0 + 14.0 * u * chance(k, 1);
                let y = 184.0 - up - 8.0 * u * chance(k, 2);
                stage
                    .brush
                    .bar(x, y, 4, 4, AIR[(chance(k, 3) * 3.0) as usize]);
            }
        }
    }
}

fn eye(b: &mut Brush<'_>, at: Vec2, outside: bool) {
    if outside {
        // A light rim: it has to be seen on a dark desktop.
        b.bar(at.x - 2.0, at.y - 2.0, 9, 14, 0xF3EDE4);
    }
    b.bar(at.x, at.y, 5, 10, 0x211A1C);
}

fn eyes(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    if !(EYES..BACK_IN).contains(&t) {
        return;
    }
    let (left, right) = (f64::from(stage.body.left), f64::from(stage.body.right()));
    let hand = stage.palm(1);
    let flown = EYE_SPEED * (t - EYES) - 200.0;
    let outside = |x: f64| x < left || x > right - 5.0;
    let home = [stage.eye(0), stage.eye(1)];
    // One stops where it belongs, the other one flies on.
    let settle = [
        (3.87, 0.0, Both),
        (3.92, 6.0, Out),
        (4.0, -2.0, Both),
        (4.08, 0.0, Both),
    ];
    let first = Vec2::new(home[0].x + flown.min(0.0) + sample(t, &settle), home[0].y);
    let caught = Vec2::new(hand.x - 5.0, hand.y - 7.0);
    let second = if t < CAUGHT {
        let u = part(t, EYES, CAUGHT);
        Vec2::new(
            (home[1].x + flown).min(caught.x),
            home[1].y + (caught.y - home[1].y) * u,
        )
    } else {
        Vec2::new(
            caught.x.max(home[1].x),
            if t < 4.16 { caught.y } else { home[1].y },
        )
    };
    for at in [first, second] {
        eye(stage.brush, at, outside(at.x));
        if flown < 0.0 {
            for j in 0..3 {
                let j = f64::from(j);
                let y = at.y + 2.0 + 4.0 * (j % 2.0);
                stage.brush.bar(at.x - 12.0 - 9.0 * j, y, 7, 2, AIR[0]);
            }
        }
    }
    if (CAUGHT..BACK_IN).contains(&t) {
        stage.arm(1);
        if t < 4.2 {
            eye(stage.brush, second, true);
        }
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (LEAVES..1.4).contains(&t) || (RETURNS..BRAKES).contains(&t) {
        stage.doll(&runner(t));
    }
    eyes(stage);
    let b = &mut *stage.brush;
    for (from, x) in [(1.22, 130.0), (2.12, -10.0)] {
        for i in 0..7 {
            if let Some(u) = life(t, from + 0.012 * i as f64, 0.32) {
                let y = 158.0 + 8.0 * i as f64;
                b.bar(
                    x + 170.0 * u,
                    y,
                    px(60.0 * (1.0 - u)) + 8,
                    2,
                    AIR[2 * (i % 2)],
                );
            }
        }
    }
    for i in 0..9 {
        let from = 2.36 + 0.05 * i as f64;
        let skid = Puff {
            r: 9.0,
            n: 4,
            rise: 8.0,
            seed: i,
            ..Puff::SMOKE
        };
        let x = MIDDLE + sample(from, ACT.x) + 32.0;
        b.puff(x, FLOOR - 14.0, (t - from) / 0.45, &skid);
    }
    if (BACK_IN..4.46).contains(&t) {
        for side in [-1.0, 1.0] {
            for k in [0.0, 1.0] {
                let from = Vec2::new(head.x + side * 42.0, head.y + 4.0 + 10.0 * k);
                let to = Vec2::new(head.x + side * 48.0, head.y + 1.0 + 13.0 * k);
                b.line(from, to, 2, 0xF2BC4B);
            }
        }
    }
    let size = pop(t, 2.96, 3.5);
    let ask = Art::new(&QUESTION, &[(b'X', 0xF2A93B)]).sign();
    b.art(head.x, head.y - 14.0, &ask.size(size, size));
    let phew = Puff {
        r: 7.0,
        n: 4,
        rise: 4.0,
        ..Puff::SMOKE
    };
    let u = (t - 4.8) / 0.5;
    let x = head.x + 10.0 + 38.0 * Out.at(u.clamp(0.0, 1.0));
    b.puff(x, head.y + 27.0, u, &phew);
}
