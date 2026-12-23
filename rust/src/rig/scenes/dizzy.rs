//! Scene 28, pirouette: perfect, if only the floor would stand still.
use super::cast::{Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::life;
use super::{Scene, Stage};
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use Ease::{Both, In, In3, Lin, Out, Over};
use Mood::{Dot, Flat, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 28,
    pose,
    // The last star comes down on the hand.
    holds: |t| [false, (CAUGHT..GONE).contains(&t)],
    behind: |stage| stars(stage, false),
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(3.9, 0.0, Both), (5.62, 0.0, Both)],
    sq: &[(0.3, 1.0, Both), (0.6, 0.84, Both), (0.8, 0.8, Both), (1.0, 1.1, Out),
        (1.4, 1.16, Both), (2.2, 1.16, Both), (2.4, 0.9, Out), (2.52, 1.08, Over),
        (2.7, 1.02, Both), (3.86, 1.0, Both), (4.0, 1.04, Both), (4.34, 1.0, Both),
        (5.4, 1.0, Both), (5.58, 0.86, Both), (5.7, 1.05, Out), (5.92, 1.04, Both),
        (5.98, 0.76, Out), (6.2, 1.02, Both), (6.35, 1.0, Both)],
    lean: &[(0.3, 0.0, Both), (0.6, 0.1, Both), (0.8, 0.14, Both), (1.0, 0.0, Both),
        (2.4, 0.0, Both), (2.7, 0.0, Both), (3.9, 0.0, Both)],
    spread: &[(2.2, 0.0, Both), (2.34, 5.0, Out), (2.8, 3.0, Both), (3.7, 3.0, Both),
        (3.86, 0.0, Both)],
    up: [
        &[(0.3, 0.0, Both), (0.6, 8.25, Both), (0.8, 3.75, Both), (1.1, 9.75, Both),
            (1.5, 24.75, Both), (2.2, 24.75, Both), (2.4, 21.75, Out), (2.66, 21.75, Both),
            (3.0, 5.25, Both), (3.3, 17.25, Both), (3.6, 5.25, Both), (3.86, 0.0, Both)],
        &[(0.3, 0.0, Both), (0.6, 14.25, Both), (0.8, 5.25, Both), (1.1, 9.75, Both),
            (1.5, 24.75, Both), (2.2, 24.75, Both), (2.4, 21.75, Out), (2.66, 21.75, Both),
            (3.0, 15.75, Both), (3.3, 5.25, Both), (3.6, 17.25, Both), (3.86, 0.0, Both),
            (5.94, 0.0, Both), (6.1, 11.25, Both), (6.16, 9.0, In), (6.3, 11.25, Both),
            (6.5, 11.25, Both), (6.66, 0.0, Both)],
    ],
    look: [
        &[(0.4, 0.0, Both), (0.55, -4.0, Both), (0.62, -4.0, Both), (0.75, 0.0, Both),
            (6.0, 0.0, Both), (6.1, 5.0, Both), (6.56, 5.0, Both), (6.7, 0.0, Both)],
        &[(2.4, 0.0, Both), (2.46, -2.0, Both), (2.7, -1.2, Both), (2.9, 0.0, Both),
            (6.0, 0.0, Both), (6.1, -1.2, Both), (6.56, -1.2, Both), (6.7, 0.0, Both)],
    ],
    open: &[(2.7, 1.0, Both), (3.0, 0.8, Both), (3.9, 0.8, Both), (4.0, 1.35, Out),
        (4.34, 1.2, Both), (4.4, 1.0, Both), (5.9, 1.0, Both), (6.02, 1.1, Both),
        (6.3, 1.0, Both)],
    lids: [
        &[(5.1, 1.0, Both), (5.14, 1.0, Both)],
        &[],
    ],
    mood: &[(0.0, Dot, Dot), (1.0, Flat, Flat), (2.42, Happy, Happy), (2.74, Dot, Dot),
        (5.94, Flat, Flat), (6.08, Dot, Dot), (6.22, Happy, Happy), (6.52, Dot, Dot)],
    blinks: &[0.3, 5.2, 6.2, 6.66],
    breath: &[(0.6, 1.0, Both), (0.9, 0.0, Both), (2.4, 0.0, Both), (2.6, 1.0, Both)],
    ..Tracks::REST
};
#[rustfmt::skip]
const TURN: &[Key] = &[(0.62, 0.0, Both), (0.8, -0.08, Out), (1.2, 1.0, In), (2.16, 5.0, Lin),
    (2.4, 6.0, Out)];
/// Hidden meanwhile: the rig cannot lie down.
const FALLS: f64 = 3.88;
const DOWN: f64 = 4.34;
const JUMPS: f64 = 5.62;
const STANDS: f64 = 5.94;
const CAUGHT: f64 = 6.14;
const GONE: f64 = 6.5;

const FLOOR: f64 = 216.0;
const STARS: [u32; 2] = [0xF2BC4B, 0x5C9CFA];
const AIR: [u32; 2] = [0xB4BAC6, 0x969DAC];

fn giddy(t: f64) -> f64 {
    sample(
        t,
        &[
            (2.66, 0.0, Both),
            (3.1, 1.0, Both),
            (4.34, 1.0, Both),
            (4.5, 0.6, Both),
            (5.3, 0.5, Both),
            (5.7, 0.0, Both),
        ],
    )
}

fn rolling(t: f64) -> Vec2 {
    let (sin, cos) = (t * 11.0).sin_cos();
    Vec2::new(4.0 * giddy(t) * cos, 4.0 * giddy(t) * sin)
}

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    if (0.62..2.4).contains(&t) {
        let (sin, cos) = (TAU * sample(t, TURN)).sin_cos();
        act.back = cos < 0.0;
        act.fat = 0.8 + 0.2 * cos.abs();
        act.look.x += 10.0 * act.fat * sin;
        if t > 0.8 {
            // The arms come round as well.
            act.arm = [0.45 + 0.9 * cos.abs(); 2];
        }
        let up = [
            (1.0, 0.0, Both),
            (1.3, 1.0, Both),
            (2.2, 1.0, Both),
            (2.36, 0.0, Both),
        ];
        act.lift = 3.0 * sample(t, &up);
    }
    let giddy = giddy(t);
    if (2.7..FALLS).contains(&t) {
        // Staggers from foot to foot.
        let beat = (t - 2.7) * 5.32;
        act.shake = 9.0 * giddy * beat.sin();
        act.lean += 0.24 * giddy * (beat + 0.5).sin() * (1.0 - part(t, 3.7, FALLS));
        let step = 8.0 * giddy * (2.0 * beat).sin();
        // The pair that the weight leaves goes up.
        act.feet = [-step, -step, step, step].map(|up| up.max(0.0));
    }
    act.hidden = (FALLS..STANDS).contains(&t);
    let mut pose = act.pose();
    let roll = rolling(t);
    for eye in &mut pose.eyes {
        eye.roll = roll;
    }
    pose
}

/// Falls over its side like a chair, and jumps up again.
fn lying(t: f64) -> Doll {
    let fall = [
        (FALLS, 0.0, Both),
        (4.0, -0.1, Both),
        (DOWN, FRAC_PI_2, In3),
    ];
    let up = Both.at(part(t, JUMPS, STANDS));
    let mut angle = sample(t, &fall) * (1.0 - up);
    if t > DOWN && t < JUMPS {
        let u = t - DOWN;
        angle -= 0.14 * (-8.0 * u).exp() * (u * 18.0).sin().abs();
    }
    let (sin, cos) = angle.sin_cos();
    // Over its corner, always on the ground.
    let high = 30.0 * (sin.abs() + cos.abs()) + 24.0 * (PI * up).sin();
    let crouch = 1.0 - 0.14 * bump(t, 5.44, 5.7);
    Doll {
        at: Vec2::new(140.0 + 26.0 * sin, FLOOR - high),
        turn: -angle,
        size: (crouch, 1.0),
        lies: angle > 0.8,
        arms: [0.6 * (part(t, FALLS, 4.1) - part(t, 4.4, 4.7)).max(0.0); 2],
        swing: 5.0 * (t * 30.0).sin() * (part(t, 4.2, DOWN) - part(t, 4.4, 4.8)),
        mood: match t {
            _ if t < DOWN => Dot,
            _ if t < 4.8 => Squeeze,
            _ if (5.16..5.24).contains(&t) => Flat,
            _ if t < 5.56 => Dot,
            _ => Squeeze,
        },
        look: rolling(t),
        ..Doll::STANDING
    }
}

/// What goes round the head; behind it or in front of it.
fn stars(stage: &mut Stage<'_, '_>, near: bool) {
    let t = stage.t;
    if !(2.8..6.4).contains(&t) {
        return;
    }
    let wide = sample(t, &[(2.8, 0.0, Both), (3.1, 1.0, Over)]);
    let head = stage.head();
    let down = part(t, FALLS, DOWN);
    let top = if t < FALLS { head.y - 10.0 } else { 146.0 };
    let middle = Vec2::new(140.0 + 22.0 * down, top + (138.0 - top) * down);
    let middle = if t < FALLS {
        Vec2::new(head.x, top)
    } else {
        middle
    };
    for k in 0..4 {
        let place = |t: f64| {
            let (sin, cos) = (t * 6.5 + k as f64 * TAU / 4.0).sin_cos();
            (
                Vec2::new(middle.x + 38.0 * wide * cos, middle.y + 9.0 * wide * sin),
                sin,
            )
        };
        // They get tired as well, and drop one by one.
        let tired = 5.0 + 0.16 * k as f64;
        let color = STARS[k % 2];
        if t <= tired || k == 3 {
            let (at, sin) = place(t);
            if wide > 0.3 && (sin > 0.0) == near && t < 5.9 {
                let size = if sin > -0.5 { 3 } else { 2 };
                stage.brush.star(at.x, at.y, size, color);
            }
        } else if near {
            let (from, _) = place(tired);
            let ground = FLOOR - 7.0;
            let falling = ((ground - from.y) / 420.0).max(0.0).sqrt();
            let v = t - tired;
            // Past the pet that lies there, not through its face.
            let side = if from.x > middle.x { 1.0 } else { -1.0 };
            let aside = middle.x + side * 54.0;
            if v < falling {
                let x = from.x + (aside - from.x) * v / falling;
                stage.brush.star(x, from.y + 420.0 * v * v, 3, color);
            } else if v < falling + 0.5 {
                let v = v - falling;
                let y = ground - 60.0 * (v * (1.0 - v / 0.26)).max(0.0);
                let size = 3 - usize::from(v > 0.3) - usize::from(v > 0.4);
                stage.brush.star(aside + 26.0 * v * side, y, size, color);
            }
        }
    }
}

/// The last star does not fall: it lands on the hand, and goes out there.
fn catch(stage: &mut Stage<'_, '_>) {
    let (t, hand) = (stage.t, stage.palm(1));
    let on = Vec2::new(hand.x + 2.0, hand.y - 8.0);
    if (5.9..GONE).contains(&t) {
        let u = Both.at(part(t, 5.9, CAUGHT));
        let from = Vec2::new(162.0 + 38.0 * (5.9_f64 * 6.5 + 1.5 * PI).cos(), 138.0);
        let x = from.x + (on.x - from.x) * u;
        let y = from.y + (on.y - from.y) * u - 14.0 * (PI * u).sin();
        let size = 3 - usize::from(t > 6.4);
        stage.brush.star(x, y, size, STARS[1]);
    }
    stage.brush.rays(on, (t - GONE) / 0.16, 5.0, 6);
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (FALLS..STANDS).contains(&t) {
        stage.doll(&lying(t));
    }
    let b = &mut *stage.brush;
    if (0.95..2.4).contains(&t) {
        // The air is taken along.
        for k in 0..5 {
            let (sin, cos) = (t * 24.0 + f64::from(k) * 1.3).sin_cos();
            if sin > -0.4 {
                let y = FLOOR - [8.0, 22.0, 38.0][k as usize % 3] + 5.0 * sin;
                b.bar(head.x + 46.0 * cos - 8.0, y, 16, 2, AIR[k as usize % 2]);
            }
        }
        b.kick(head.x, FLOOR, ((t - 0.95) * 3.0).fract(), 50.0, 6);
    }
    if let Some(u) = life(t, 2.42, 0.48) {
        for side in [-1.0, 1.0] {
            let x = head.x + side * (46.0 + 5.0 * u);
            b.star(
                x,
                head.y - 2.0 - 11.0 * u,
                if u < 0.6 { 3 } else { 2 },
                STARS[0],
            );
        }
    }
    b.kick(166.0, FLOOR, (t - DOWN) / 0.45, 70.0, 10);
    b.kick(140.0, FLOOR, (t - STANDS) / 0.3, 50.0, 6);
    stars(stage, true);
    catch(stage);
}
