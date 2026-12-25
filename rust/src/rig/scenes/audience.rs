//! What a friend does who watches a scene. Drawn like a scene of its own, from
//! the same parts, and always turned to the one that plays.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM, TINY_HEART};
use super::{bin, computer, edges, flap, icons, windows, Scene, Stage};
use crate::activities::Answer;
use crate::rig::draw::px;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::Vec2;
use std::f64::consts::TAU;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Flat, Happy, Sad, Squeeze};

const GOLD: u32 = 0xF6B23C;

pub(super) fn drawing(answer: Answer) -> &'static Scene {
    match answer {
        Answer::Marshmallow => &MARSHMALLOW,
        Answer::Cheer => &CHEER,
        Answer::Groove => &GROOVE,
        Answer::Applause => &APPLAUSE,
        Answer::Worry => &WORRY,
        Answer::Sniff => &SNIFF,
        Answer::Hush => &HUSH,
        Answer::Mark(mark) => super::marks::drawing(mark),
        Answer::Count(from) => super::marks::countdown(from),
        Answer::Firework(way) => super::firework::drawing(way),
        Answer::Leaf => &windows::LEAF,
        Answer::Dive => &windows::DIVE,
        Answer::Read(way) => &windows::READ[usize::from(way) % 3],
        Answer::Magnify => &windows::MAGNIFY,
        Answer::Knock => &windows::KNOCK,
        Answer::Polish => &windows::POLISH,
        Answer::Startle => &windows::STARTLE,
        Answer::Bin(way) => &bin::BIN[usize::from(way) % 5],
        Answer::Flap(way) => &flap::FLAP[usize::from(way) % 4],
        Answer::Door => &icons::DOOR,
        Answer::Nudge => &icons::NUDGE,
        Answer::Measure => &icons::MEASURE,
        Answer::Listen(way) => &computer::LISTEN[usize::from(way) % 3],
        Answer::Cuckoo(calls) => computer::cuckoo(calls),
        Answer::Drained => &computer::DRAINED,
        Answer::Charged => &computer::CHARGED,
        Answer::Welcome => &computer::WELCOME,
        Answer::Surf(way) => &edges::SURF[usize::from(way) % 2],
        Answer::Dizzy => &edges::DIZZY,
        Answer::Pointer(way) => &edges::POINTER[usize::from(way) % 2],
        Answer::Hide(way) => &edges::HIDE[usize::from(way) % 2],
    }
}

/// On at `from`, off at `to`, with soft ends.
fn between(t: f64, from: f64, to: f64, soft: f64) -> f64 {
    Both.at(part(t, from, from + soft)) * (1.0 - Both.at(part(t, to - soft, to)))
}

// ---------------------------------------------------------------- marshmallow

/// Toasts one over the friend's fire. It catches, is blown out and eaten.
static MARSHMALLOW: Scene = Scene {
    pose: |t| Act::at(t, &TOAST).pose(),
    holds: |t| [false, (0.7..4.0).contains(&t)],
    behind: |stage| {
        if stage.t < 0.55 || stage.t > 4.25 {
            stick(stage);
        }
    },
    front: |stage| {
        if (0.55..=4.25).contains(&stage.t) {
            stick(stage);
            stage.arm(1);
        }
    },
    ..Scene::BARE
};

#[rustfmt::skip]
const TOAST: Tracks = Tracks {
    end: 5.0,
    sq: &[(0.15, 1.0, Both), (0.35, 0.93, Both), (0.6, 1.03, Both), (0.8, 1.0, Both),
        (2.45, 1.0, Both), (2.55, 1.08, Out), (2.8, 1.0, Both), (2.95, 1.05, Both),
        (3.1, 0.93, Out), (3.4, 1.0, Both), (3.75, 1.04, Both), (3.95, 0.94, Both),
        (4.1, 1.03, Both), (4.25, 0.96, Both), (4.4, 1.03, Both), (4.6, 1.0, Both)],
    lean: &[(0.3, 0.0, Both), (0.7, 0.05, Both), (1.4, 0.09, Both), (2.45, 0.09, Both),
        (2.56, -0.1, Out), (2.9, -0.06, Both), (3.1, 0.07, Out), (3.4, 0.0, Both)],
    up: [
        &[],
        &[(0.2, 0.0, Both), (0.45, -5.0, Both), (0.75, 9.0, Over), (2.45, 7.0, Both),
            (2.6, 16.0, Out), (3.45, 14.0, Both), (3.75, 2.0, Both), (4.15, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(0.2, 1.0, Both), (0.45, 0.4, Both), (0.75, 1.3, Over), (2.45, 1.3, Both),
            (2.6, 1.0, Both), (3.45, 1.0, Both), (3.75, 0.6, Both), (4.2, 0.35, Both),
            (4.6, 1.0, Both)],
    ],
    look: [
        &[(0.2, 0.0, Both), (0.7, 4.5, Both), (4.3, 4.5, Both), (4.6, 0.0, Both)],
        &[(0.7, 0.0, Both), (1.0, 1.0, Both), (2.6, 0.0, Both), (3.4, 0.0, Both),
            (3.8, 1.5, Both), (4.5, 0.0, Both)],
    ],
    open: &[(2.44, 1.0, Both), (2.52, 1.35, Out), (2.9, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.5, Flat, Flat), (2.44, Dot, Dot), (3.0, Squeeze, Squeeze),
        (3.3, Dot, Dot), (3.82, Happy, Happy), (4.72, Dot, Dot)],
    blinks: &[0.95],
    ..Tracks::REST
};
const BURNS: (f64, f64) = (2.42, 3.12);
const EATEN: f64 = 3.86;

fn stick(stage: &mut Stage<'_, '_>) {
    #[rustfmt::skip]
    const LONG: &[Key] = &[(0.4, 0.0, Both), (0.75, 40.0, Over), (3.4, 40.0, Both),
        (3.8, 24.0, Both), (4.0, 24.0, Both), (4.5, 0.0, In)];
    #[rustfmt::skip]
    const ANGLE: &[Key] = &[(0.45, 0.9, Both), (0.8, 0.12, Over), (2.45, 0.05, Both),
        (2.6, 0.5, Out), (3.3, 0.42, Both), (3.8, 2.3, Both), (4.5, 2.6, Both)];
    let t = stage.t;
    let long = sample(t, LONG);
    if long < 6.0 {
        return;
    }
    let palm = stage.palm(1);
    // Turned over the fire slowly, all sides alike.
    let angle = sample(t, ANGLE) + 0.05 * (t * 3.1).sin() * between(t, 0.9, 2.4, 0.3);
    let way = Vec2::new(angle.cos(), -angle.sin());
    let tip = Vec2::new(palm.x + way.x * long, palm.y + way.y * long);
    let b = &mut *stage.brush;
    let handle = Vec2::new(palm.x - way.x * 6.0, palm.y - way.y * 6.0);
    b.line(handle, tip, 2, 0x8A5C3C);
    if t > EATEN {
        return;
    }
    let done = part(t, 1.0, 2.5);
    let skin = match (done * 4.0) as i32 {
        0 => 0xFFF6EA,
        1 => 0xFBE3BC,
        2 => 0xEFC07C,
        3 => 0xD79A52,
        _ => 0x9C6236,
    };
    let wide = 5.0;
    b.shape(tip.x, tip.y, 9.0, angle, |x, up| {
        let inside = x.abs() < wide + 1.0 && up.abs() < wide;
        let corner = x.abs() > wide - 1.0 && up.abs() > wide - 2.0;
        let light = up > wide - 3.0;
        (inside && !corner).then_some(if light && done < 1.0 { 0xFFFFFF } else { skin })
    });
    if (BURNS.0..BURNS.1).contains(&t) {
        let grown = pop(t, BURNS.0, BURNS.1);
        for (color, tall, wide) in [
            (0xEE5A2E, 20.0, 12.0),
            (GOLD, 13.0, 8.0),
            (0xFFE07A, 7.0, 4.0),
        ] {
            let rows = (tall * grown / 2.0) as i32;
            for j in 0..rows {
                let v = f64::from(j) / f64::from(rows.max(1));
                let half = px(wide * grown * (1.0 - v * v) / 2.0).max(1);
                let whip = 2.0 * (t * 21.0 + v * 4.0).sin() * v;
                let x = tip.x + whip - f64::from(half);
                b.bar(x, tip.y - 2.0 - f64::from(2 * j), 2 * half, 2, color);
            }
        }
    }
    // Blown out.
    let smoke = Puff {
        r: 7.0,
        n: 4,
        rise: 22.0,
        ..Puff::SMOKE
    };
    b.puff(tip.x, tip.y - 6.0, (t - 3.08) / 0.7, &smoke);
}

// ---------------------------------------------------------------------- cheer

/// Two little flags and a lot of noise.
static CHEER: Scene = Scene {
    pose: |t| {
        let mut act = Act::at(t, &FAN);
        act.hop(&[(0.85, 1.2, 12.0), (1.35, 1.7, 14.0), (2.35, 2.7, 16.0)]);
        // The flags take turns.
        let wave = between(t, 0.6, 3.1, 0.2);
        for (side, sign) in [(0, 1.0), (1, -1.0)] {
            act.up[side] += wave * 7.0 * (1.0 + sign * (TAU * 2.4 * t).sin());
        }
        act.pose()
    },
    holds: |t| [(0.5..3.2).contains(&t); 2],
    front: |stage| {
        let t = stage.t;
        let size = pop(t, 0.42, 3.3);
        for (side, sign, color) in [(0, -1.0, GOLD), (1, 1.0, ALARM)] {
            if size < 0.2 {
                continue;
            }
            let palm = stage.palm(side);
            let sway = 0.35 * (TAU * 2.4 * t + f64::from(side as u8) * 3.0).sin();
            let turn = sign * -0.25 + sway;
            let pole = Vec2::new(-turn.sin(), -turn.cos());
            let top = Vec2::new(palm.x + pole.x * 26.0 * size, palm.y + pole.y * 26.0 * size);
            let b = &mut *stage.brush;
            b.line(Vec2::new(palm.x, palm.y + 4.0), top, 2, 0xC99A6A);
            // A pennant that streams away from the body.
            for j in 0..7 {
                let v = f64::from(j) / 6.0;
                let long = 18.0 * size * (1.0 - (2.0 * v - 1.0).abs()) + 2.0;
                let flap = 1.5 * (t * 17.0 + v * 3.0).sin();
                let at = Vec2::new(
                    top.x - pole.x * 12.0 * v,
                    top.y - pole.y * 12.0 * v + flap * v,
                );
                let x = if sign > 0.0 { at.x } else { at.x - long };
                b.bar(x, at.y, px(long / 2.0).max(1) * 2, 2, color);
            }
            stage.arm(side);
        }
    },
    ..Scene::BARE
};
#[rustfmt::skip]
const FAN: Tracks = Tracks {
    end: 3.6,
    sq: &[(0.2, 1.0, Both), (0.4, 0.88, Both), (0.6, 1.1, Over), (0.8, 0.9, Both),
        (0.95, 1.08, Both), (1.22, 0.86, Out), (1.45, 1.08, Both), (1.72, 0.86, Out),
        (2.0, 1.0, Both), (2.3, 0.86, Both), (2.45, 1.1, Both), (2.72, 0.84, Out),
        (3.0, 1.0, Both)],
    lean: &[(1.75, 0.0, Both), (1.95, 0.1, Both), (2.2, 0.1, Both), (2.35, 0.0, Both)],
    up: [
        &[(0.25, 0.0, Both), (0.42, -4.0, Both), (0.62, 14.0, Over), (3.1, 14.0, Both),
            (3.4, 0.0, Both)],
        &[(0.25, 0.0, Both), (0.42, -4.0, Both), (0.62, 14.0, Over), (3.1, 14.0, Both),
            (3.4, 0.0, Both)],
    ],
    look: [
        &[(0.1, 0.0, Both), (0.3, 4.0, Both), (3.2, 4.0, Both), (3.5, 0.0, Both)],
        &[(0.5, 0.0, Both), (0.7, -1.5, Both), (3.1, -1.0, Both), (3.4, 0.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (0.6, Happy, Happy), (1.74, Dot, Dot), (2.32, Happy, Happy),
        (3.2, Dot, Dot)],
    blinks: &[0.36, 3.45],
    ..Tracks::REST
};

// --------------------------------------------------------------------- groove

/// The music is for everybody.
static GROOVE: Scene = Scene {
    pose: |t| {
        let mut act = Act::at(t, &DANCER);
        let on = between(t, 0.3, 4.1, 0.35);
        let beat = TAU * 1.15 * (t - 0.3);
        let sway = beat.sin();
        act.lean += 0.13 * on * sway;
        act.sq += 0.045 * on * (2.0 * beat).cos();
        act.crouch += 1.5 * on * (1.0 + (2.0 * beat).cos());
        // The free foot taps, the arms swing against the hips.
        act.feet[0] = 5.0 * on * sway.max(0.0);
        act.feet[3] = 5.0 * on * (-sway).max(0.0);
        act.up[0] += on * (8.0 + 9.0 * sway);
        act.up[1] += on * (8.0 - 9.0 * sway);
        // Once both go up.
        let up = bump(t, 2.3, 3.2);
        act.up[0] += 12.0 * up;
        act.up[1] += 12.0 * up;
        act.pose()
    },
    front: |stage| {
        let t = stage.t;
        for (from, x, color) in [
            (0.8, 34.0, 0x3BAF93),
            (1.9, -36.0, ALARM),
            (2.9, 30.0, GOLD),
        ] {
            if let Some(u) = life(t, from, 1.1) {
                let head = stage.head();
                let size = (u * 6.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0);
                let x = head.x + x + 5.0 * (u * 7.0).sin();
                stage.brush.art(
                    x,
                    head.y + 4.0 - 26.0 * u,
                    &Art::new(&NOTE, &[(b'X', color)]).size(size, size).sign(),
                );
            }
        }
    },
    ..Scene::BARE
};
const NOTE: [&str; 7] = [
    "..XXXX", "..X..X", "..X..X", "..X..X", ".XX.XX", "XXXXXX", ".X..X.",
];
#[rustfmt::skip]
const DANCER: Tracks = Tracks {
    end: 4.4,
    look: [
        &[(0.05, 0.0, Both), (0.2, 4.0, Both), (0.9, 4.0, Both), (1.2, 0.0, Both),
            (3.4, 0.0, Both), (3.6, 4.0, Both), (4.0, 4.0, Both), (4.3, 0.0, Both)],
        &[],
    ],
    mood: &[(0.0, Dot, Dot), (0.9, Happy, Happy), (3.45, Dot, Dot)],
    blinks: &[0.5, 3.9],
    ..Tracks::REST
};

// ------------------------------------------------------------------- applause

/// Cannot believe it, and claps.
static APPLAUSE: Scene = Scene {
    pose: |t| {
        let mut act = Act::at(t, &AMAZED);
        act.hop(&[(0.16, 0.42, 9.0)]);
        let clap = between(t, 1.3, 2.9, 0.14);
        let beat = clapping(t);
        act.sq += 0.03 * clap * beat;
        for over in &mut act.over {
            *over += clap * (21.0 + 8.0 * beat);
        }
        act.pose()
    },
    front: |stage| {
        let t = stage.t;
        stage.brush.bang(
            stage.head().x,
            stage.head().y - 8.0,
            pop(t, 0.14, 0.85),
            ALARM,
        );
        if (1.3..2.9).contains(&t) {
            stage.arm(0);
            stage.arm(1);
            let palms = [stage.palm(0), stage.palm(1)];
            let middle = Vec2::new((palms[0].x + palms[1].x) / 2.0, palms[0].y - 10.0);
            // A flash with every clap.
            let u = ((t - 1.3) * CLAPS).fract();
            if (0.5..0.8).contains(&u) {
                let far = 8.0 + 24.0 * (u - 0.5);
                for (dx, dy) in [(-1.0, -0.6), (0.0, -1.2), (1.0, -0.6)] {
                    let at = Vec2::new(middle.x + dx * far, middle.y + dy * far);
                    stage.brush.star(at.x, at.y, 2, GOLD);
                }
            }
        }
    },
    ..Scene::BARE
};
/// Claps a second.
const CLAPS: f64 = 4.0;
/// 1 with the hands together, -1 apart.
fn clapping(t: f64) -> f64 {
    -(TAU * CLAPS * (t - 1.3)).cos()
}
#[rustfmt::skip]
const AMAZED: Tracks = Tracks {
    end: 3.3,
    sq: &[(0.05, 1.0, Both), (0.14, 0.9, Both), (0.28, 1.12, Out), (0.46, 0.88, Both),
        (0.7, 1.03, Both), (1.0, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.3, -0.12, Out), (0.8, -0.1, Both), (1.15, 0.08, Both),
        (2.8, 0.06, Both), (3.1, 0.0, Both)],
    up: [
        &[(0.1, 0.0, Both), (0.28, 12.0, Out), (0.8, 9.0, Both), (1.25, 5.0, Both),
            (2.85, 5.0, Both), (3.1, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.28, 12.0, Out), (0.8, 9.0, Both), (1.25, 5.0, Both),
            (2.85, 5.0, Both), (3.1, 0.0, Both)],
    ],
    look: [
        &[(0.02, 0.0, Both), (0.14, 4.5, Both), (2.9, 4.5, Both), (3.15, 0.0, Both)],
        &[(0.1, 0.0, Both), (0.3, -1.5, Both), (1.2, 0.0, Both)],
    ],
    open: &[(0.1, 1.0, Both), (0.22, 1.35, Out), (0.95, 1.3, Both), (1.2, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.28, Happy, Happy), (2.86, Dot, Dot)],
    blinks: &[1.05, 3.1],
    ..Tracks::REST
};

// ---------------------------------------------------------------------- worry

/// Oh no. Hands to the face, and a word of comfort.
static WORRY: Scene = Scene {
    pose: |t| {
        let mut act = Act::at(t, &ANXIOUS);
        // Shifts from one foot to the other.
        let on = between(t, 0.7, 2.2, 0.3);
        act.lean += 0.05 * on * (TAU * 1.4 * t).sin();
        act.pose()
    },
    front: |stage| {
        let t = stage.t;
        if (0.4..2.4).contains(&t) {
            stage.arm(0);
            stage.arm(1);
        }
        for (from, dx) in [(0.55, -26.0), (1.25, 24.0)] {
            if let Some(u) = life(t, from, 0.6) {
                let head = stage.head();
                stage
                    .brush
                    .drop(head.x + dx, head.y - 2.0 + 16.0 * u * u - 6.0 * u);
            }
        }
        let heart = pop(t, 2.5, 3.5);
        if heart > 0.1 {
            let head = stage.head();
            let up = 10.0 * part(t, 2.5, 3.5);
            stage.brush.art(
                head.x + 30.0,
                head.y - 8.0 - up,
                &Art::new(&TINY_HEART, &[(b'X', 0xF0718A)]).size(1.4 * heart, 1.4 * heart),
            );
        }
    },
    ..Scene::BARE
};
#[rustfmt::skip]
const ANXIOUS: Tracks = Tracks {
    end: 3.7,
    sq: &[(0.1, 1.0, Both), (0.28, 1.07, Out), (0.5, 0.95, Both), (2.2, 0.95, Both),
        (2.5, 1.02, Both), (2.7, 0.97, Both), (2.9, 1.02, Both), (3.2, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.45, 0.06, Both), (2.2, 0.07, Both), (2.5, 0.12, Both),
        (3.1, 0.1, Both), (3.4, 0.0, Both)],
    // To the cheeks, then one hand reaches out.
    up: [
        &[(0.2, 0.0, Both), (0.5, 7.0, Over), (2.2, 7.0, Both), (2.5, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.5, 7.0, Over), (2.2, 7.0, Both), (2.5, 6.0, Both),
            (2.7, 1.0, Both), (2.9, 6.0, Both), (3.1, 1.0, Both), (3.4, 0.0, Both)],
    ],
    over: [
        &[(0.2, 0.0, Both), (0.5, 9.0, Both), (2.2, 9.0, Both), (2.45, 0.0, Both)],
        &[(0.2, 0.0, Both), (0.5, 9.0, Both), (2.2, 9.0, Both), (2.45, 0.0, Both)],
    ],
    arm: [
        &[],
        &[(2.3, 1.0, Both), (2.55, 1.6, Both), (3.1, 1.6, Both), (3.4, 1.0, Both)],
    ],
    look: [
        &[(0.02, 0.0, Both), (0.16, 4.5, Both), (3.2, 4.5, Both), (3.5, 0.0, Both)],
        &[],
    ],
    open: &[(0.1, 1.0, Both), (0.22, 1.25, Out), (0.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (0.36, Sad, Sad), (2.5, Happy, Happy), (3.35, Dot, Dot)],
    blinks: &[1.5, 2.46],
    ..Tracks::REST
};

// ---------------------------------------------------------------------- sniff

/// Something smells good over there.
static SNIFF: Scene = Scene {
    pose: |t| {
        let mut act = Act::at(t, &NOSY);
        // Three short breaths in.
        for from in [0.7, 1.15, 1.6] {
            act.sq += 0.05 * bump(t, from, from + 0.34);
            act.up[0] += 3.0 * bump(t, from, from + 0.34);
            act.up[1] += 3.0 * bump(t, from, from + 0.34);
        }
        act.pose()
    },
    behind: |stage| {
        let t = stage.t;
        // The smell comes along the ground and up to the nose.
        for i in 0..3 {
            let from = 0.25 + 0.42 * f64::from(i);
            if let Some(u) = life(t, from, 1.5) {
                let head = stage.head();
                for j in 0..8 {
                    let v = u - 0.035 * f64::from(j);
                    if v <= 0.0 {
                        continue;
                    }
                    let x = head.x + 92.0 - 62.0 * v;
                    let y = head.y + 26.0 - 14.0 * v + 5.0 * (v * 11.0 + f64::from(i)).sin();
                    let w = if (0.15..0.8).contains(&u) { 4 } else { 2 };
                    stage.brush.bar(x, y, w, 2, 0xE9D3A8);
                }
            }
        }
    },
    front: |stage| {
        let heart = pop(stage.t, 2.5, 3.6);
        if heart > 0.1 {
            let head = stage.head();
            let up = 12.0 * part(stage.t, 2.5, 3.6);
            stage.brush.art(
                head.x + 18.0,
                head.y - 8.0 - up,
                &Art::new(&TINY_HEART, &[(b'X', 0xF0718A)]).size(1.4 * heart, 1.4 * heart),
            );
        }
    },
    ..Scene::BARE
};
#[rustfmt::skip]
const NOSY: Tracks = Tracks {
    end: 3.9,
    sq: &[(0.3, 1.0, Both), (0.6, 1.05, Both), (2.0, 1.06, Both), (2.3, 0.92, Both),
        (2.55, 1.04, Over), (2.9, 1.0, Both)],
    lean: &[(0.2, 0.0, Both), (0.6, 0.12, Both), (2.0, 0.16, Both), (2.35, -0.06, Both),
        (3.2, -0.04, Both), (3.6, 0.0, Both)],
    // The tummy gets a rub.
    over: [
        &[],
        &[(2.3, 0.0, Both), (2.5, 14.0, Both), (2.7, 20.0, Both), (2.9, 14.0, Both),
            (3.1, 20.0, Both), (3.3, 14.0, Both), (3.55, 0.0, Both)],
    ],
    up: [
        &[],
        &[(2.3, 0.0, Both), (2.5, -3.0, Both), (3.3, -3.0, Both), (3.55, 0.0, Both)],
    ],
    look: [
        &[(0.02, 0.0, Both), (0.18, 4.5, Both), (3.3, 3.0, Both), (3.6, 0.0, Both)],
        &[(0.3, 0.0, Both), (0.6, -2.0, Both), (2.1, -2.0, Both), (2.4, 0.0, Both)],
    ],
    mood: &[(0.0, Dot, Dot), (0.62, Flat, Flat), (2.36, Happy, Happy), (3.5, Dot, Dot)],
    blinks: &[0.45],
    ..Tracks::REST
};

// ----------------------------------------------------------------------- hush

/// Somebody sleeps. A finger to the lips, for everybody else.
static HUSH: Scene = Scene {
    pose: |t| Act::at(t, &QUIET).pose(),
    front: |stage| {
        let t = stage.t;
        if (0.75..2.5).contains(&t) {
            stage.arm(1);
            // Three small strokes: shh.
            let head = stage.head();
            for (from, k) in [(1.0, 0.0), (1.65, 1.0)] {
                if let Some(u) = life(t, from, 0.5) {
                    for j in 0..3 {
                        let y = head.y + 14.0 + 6.0 * f64::from(j) + k;
                        let x = head.x + 34.0 + 8.0 * u;
                        let long = [8, 10, 8][j as usize];
                        stage.brush.bar(x, y, long, 2, 0x969DAC);
                    }
                }
            }
        }
    },
    ..Scene::BARE
};
#[rustfmt::skip]
const QUIET: Tracks = Tracks {
    end: 3.4,
    sq: &[(0.2, 1.0, Both), (0.6, 0.94, Both), (0.95, 1.0, Both), (2.5, 1.0, Both),
        (2.8, 0.95, Both), (3.1, 1.0, Both)],
    lean: &[(0.1, 0.0, Both), (0.45, 0.08, Both), (0.7, 0.08, Both), (0.95, 0.0, Both),
        (2.5, 0.0, Both), (2.75, 0.06, Both), (3.1, 0.0, Both)],
    crouch: &[(0.5, 0.0, Both), (0.8, 3.0, Both), (2.5, 3.0, Both), (2.9, 0.0, Both)],
    up: [
        &[],
        &[(0.6, 0.0, Both), (0.85, -5.0, Over), (2.4, -5.0, Both), (2.7, 0.0, Both)],
    ],
    over: [
        &[],
        &[(0.6, 0.0, Both), (0.85, 25.0, Both), (2.4, 25.0, Both), (2.7, 0.0, Both)],
    ],
    look: [
        &[(0.02, 0.0, Both), (0.2, 4.5, Both), (0.75, 4.5, Both), (0.95, 0.0, Both),
            (2.5, 0.0, Both), (2.7, 4.5, Both), (3.05, 4.5, Both), (3.3, 0.0, Both)],
        &[],
    ],
    open: &[(0.9, 1.0, Both), (1.05, 1.15, Both), (2.3, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (2.62, Happy, Happy), (3.15, Dot, Dot)],
    blinks: &[0.62, 1.55],
    ..Tracks::REST
};
