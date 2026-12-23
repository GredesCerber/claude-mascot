//! Scene 60, server stack: strokes the ill server, and now all the others are
//! "ill" too.
use super::cast::{Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM, TINY_HEART};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{sample, Ease};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 60,
    pose,
    // The hand on the rack.
    holds: |t| {
        [
            false,
            PATS.iter().any(|&(at, _)| (at..at + 0.7).contains(&t)),
        ]
    },
    behind: |stage| rack(stage.brush, stage.t),
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 7.0,
    x: &[(1.0, 0.0, Both), (1.2, 8.0, Both), (4.1, 8.0, Both), (4.3, 0.0, Both),
        (4.38, 0.0, Both), (4.66, 72.0, Out), (5.7, 72.0, Both), (5.96, 8.0, Both),
        (6.3, 0.0, Both)],
    sq: &[(0.62, 1.0, Both), (0.66, 0.95, Both), (0.82, 0.93, Out), (0.95, 1.0, Both),
        (1.02, 1.05, Out), (1.3, 1.0, Both), (2.0, 0.98, Both), (2.3, 1.0, Both),
        (2.38, 1.08, Out), (2.7, 1.04, Both), (3.5, 1.0, Both), (3.74, 1.0, Both),
        (3.82, 1.06, Out), (4.02, 1.02, Both), (4.1, 1.12, Out), (4.35, 0.78, Both),
        (4.46, 1.12, Out), (4.7, 0.98, Both), (5.0, 1.02, Both), (5.2, 0.97, Both),
        (5.4, 1.02, Both), (5.7, 1.0, Both), (5.92, 1.04, Both), (5.98, 0.82, Out),
        (6.2, 1.0, Both)],
    lean: &[(0.95, 0.0, Both), (1.1, 0.08, Both), (2.0, 0.1, Both), (2.2, 0.0, Both),
        (2.34, -0.05, Out), (2.7, 0.06, Both), (3.45, 0.05, Both), (3.7, 0.0, Both),
        (3.8, -0.06, Out), (4.06, -0.12, Out), (4.3, 0.16, Both), (4.6, 0.1, Both),
        (4.75, 0.0, Both), (4.95, -0.07, Both), (5.2, 0.07, Both), (5.45, -0.07, Both),
        (5.7, 0.0, Both), (5.84, -0.1, Both), (6.0, 0.0, Both)],
    up: [
        &[(0.95, 0.0, Both), (3.74, 0.0, Both), (3.82, 8.25, Out), (4.04, 8.25, Both),
            (4.12, 21.75, Out), (4.35, -3.75, Both), (4.48, 18.75, Out), (4.66, 9.75, Both),
            (5.65, 9.75, Both), (5.96, 0.0, Both)],
        &[(0.95, 0.0, Both), (2.3, 0.0, Both), (2.4, 8.25, Both), (2.7, 0.0, Both),
            (3.74, 0.0, Both), (3.82, 8.25, Out), (4.04, 8.25, Both), (4.12, 21.75, Out),
            (4.35, -3.75, Both), (4.48, 18.75, Out), (4.66, 9.75, Both), (5.65, 9.75, Both),
            (5.96, 0.0, Both)],
    ],
    arm: [
        &[(4.44, 1.0, Both), (4.62, 1.9, Over), (5.62, 1.9, Both), (5.8, 1.0, Both)],
        &[(4.44, 1.0, Both), (4.62, 1.9, Over), (5.62, 1.9, Both), (5.8, 1.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 4.0, Both), (1.0, 5.0, Both), (2.05, 5.0, Both),
            (2.15, 2.5, Both), (2.32, 2.5, Both), (2.4, 5.0, Out), (3.5, 5.0, Both),
            (4.3, 5.0, Both), (4.7, 0.0, Both), (5.7, 0.0, Both), (6.0, 4.5, Both),
            (6.4, 4.5, Both), (6.55, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.1, -4.4, Both), (0.5, -3.2, Both), (0.7, -0.8, Both),
            (1.0, 2.0, Both), (2.3, 1.6, Both), (2.42, -1.2, Both), (3.5, -1.2, Both),
            (3.74, -3.6, Both), (3.84, 2.4, Out), (3.98, -0.8, Both), (4.1, -3.6, Both),
            (4.4, -1.6, Both), (4.7, 0.0, Both), (6.0, -0.8, Both), (6.36, -4.8, Both),
            (6.55, 0.0, Both)],
    ],
    open: &[(0.95, 1.0, Both), (1.02, 1.3, Out), (1.3, 1.0, Both), (2.3, 1.0, Both),
        (2.38, 1.3, Out), (2.7, 1.0, Both), (3.72, 1.0, Both), (3.8, 1.3, Out),
        (4.3, 1.35, Both), (4.6, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (1.66, Happy, Happy), (2.06, Dot, Dot), (3.1, Happy, Happy),
        (3.52, Dot, Dot), (4.34, Squeeze, Squeeze), (4.72, Happy, Happy), (5.74, Dot, Dot)],
    blinks: &[0.8, 2.2, 6.0, 6.75],
    ..Tracks::REST
};
/// When a unit is stroked, and which.
const PATS: [(f64, usize); 2] = [(1.3, 1), (2.75, 2)];
/// All of them ask, all of them get it.
const HUG: f64 = 5.0;

const FLOOR: f64 = 216.0;
const RACK: f64 = 212.0;
const UNIT: f64 = 24.0;

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.hop(&[(0.66, 0.8, 5.0), (4.36, 4.66, 10.0)]);
    act.lift += sample(
        t,
        &[
            (4.36, 0.0, Both),
            (4.62, 26.0, Out),
            (5.7, 26.0, Both),
            (5.97, 0.0, In),
        ],
    );
    act.tuck = 0.5;
    act.steps(&[(1.0, 1.2), (4.1, 4.3), (5.96, 6.32)]);
    if (4.62..5.7).contains(&t) {
        act.shake = 0.7 * (t * 40.0).sin();
    }
    for (from, i) in PATS {
        let u = t - from;
        let reach = sample(
            u,
            &[
                (-0.2, 0.0, Both),
                (0.0, 1.0, Both),
                (0.7, 1.0, Both),
                (0.85, 0.0, Both),
            ],
        );
        let x = RACK - 21.0 + 6.0 * (u * 17.0).sin();
        act.touch(1, Vec2::new(x, FLOOR - UNIT * i as f64 - 12.0), reach);
    }
    act.pose()
}

/// Red and trembling. The ones that saw it work are peeking.
fn ill(t: f64, i: usize) -> bool {
    let (one, from) = [
        ((9.0, 9.0), 3.72),
        ((0.95, 2.05), 3.86),
        ((2.3, 3.5), 4.0),
        ((9.0, 9.0), 3.72),
    ][i];
    (one.0..one.1).contains(&t) || (from..HUG).contains(&t)
}

fn unit(b: &mut Brush<'_>, x: f64, y: f64, red: bool, happy: bool, blink: bool) {
    b.bar(x - 34.0, y - 24.0, 68, 22, 0x4E5B70);
    b.bar(x - 34.0, y - 24.0, 68, 2, 0x8FA0B8);
    b.bar(x - 34.0, y - 4.0, 68, 2, 0x364152);
    b.bar(x - 30.0, y - 19.0, 60, 12, 0x2C3646);
    for k in 0..5 {
        b.bar(x + 6.0 + f64::from(5 * k), y - 17.0, 2, 8, 0x5D6A80);
    }
    let (color, light) = if red {
        (ALARM, 0xFFB3BF)
    } else {
        (0x5CD07F, 0xC9F7D3)
    };
    for side in [0.0, 1.0] {
        let x = x - 24.0 + 13.0 * side;
        if happy {
            b.bar(x, y - 13.0, 2, 2, color);
            b.bar(x + 2.0, y - 15.0, 3, 2, color);
            b.bar(x + 5.0, y - 13.0, 2, 2, color);
        } else if red {
            b.bar(x + 2.0 * side, y - 16.0, 4, 2, color);
            b.bar(x, y - 14.0, 6, 4, color);
            b.bar(x, y - 14.0, 2, 2, light);
        } else if blink {
            b.bar(x, y - 13.0, 6, 2, color);
        } else {
            b.bar(x, y - 17.0, 6, 8, color);
            b.bar(x, y - 17.0, 2, 2, light);
        }
    }
}

fn rack(b: &mut Brush<'_>, t: f64) {
    for i in 0..4 {
        let k = i as f64;
        // Dropped one by one, taken away together.
        let y = sample(
            t,
            &[
                (0.04 + 0.07 * k, -230.0, Both),
                (0.36 + 0.09 * k, 0.0, In),
                (0.42 + 0.09 * k, -5.0, Out),
                (0.50 + 0.09 * k, 0.0, In),
                (6.1, 0.0, Both),
                (6.42, -240.0, In),
            ],
        );
        let y = FLOOR - UNIT * k + f64::from(px(y));
        if y < -4.0 {
            continue;
        }
        let pat = PATS.iter().find(|pat| pat.1 == i).map(|pat| t - pat.0);
        let stroked = pat.is_some_and(|u| (0.0..0.75).contains(&u));
        let red = ill(t, i);
        let tremble = if (4.7..5.9).contains(&t) || stroked {
            1.2 * (t * 40.0 + k).sin()
        } else if red {
            1.6 * (t * 70.0 + k).sin()
        } else {
            0.0
        };
        let red = red && !pat.is_some_and(|u| (0.45..0.75).contains(&u));
        let glad = pat.is_some_and(|u| (0.45..1.25).contains(&u));
        let happy = glad || (HUG..5.95).contains(&t);
        let blink = (t * 1.3 + k * 0.37).fract() < 0.07;
        unit(b, RACK + f64::from(px(tremble)), y, red, happy, blink);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if PATS
        .iter()
        .any(|&(at, _)| (at - 0.2..at + 0.85).contains(&t))
    {
        stage.arm(1);
    }
    let b = &mut *stage.brush;
    b.kick(RACK, FLOOR, (t - 0.36) / 0.3, 40.0, 6);
    let red = [(b'X', ALARM)];
    for (from, long, y) in [(1.7, 0.9, 166.0), (3.15, 0.85, 142.0)] {
        if let Some(u) = life(t, from, long) {
            let x = RACK + 40.0 + 4.0 * (u * 8.0).sin();
            b.art(x, y - 34.0 * u, &Art::new(&TINY_HEART, &red));
        }
    }
    for (seed, (from, x, y)) in [
        (0.98, 30.0, 174.0),
        (2.33, 30.0, 150.0),
        (3.75, 30.0, 118.0),
        (3.95, -30.0, 118.0),
        (4.15, 30.0, 118.0),
    ]
    .into_iter()
    .enumerate()
    {
        let smoke = Puff {
            r: 7.0,
            n: 4,
            rise: 12.0,
            seed,
            ..Puff::SMOKE
        };
        b.puff(RACK + x, y, (t - from) / 0.5, &smoke);
    }
    for i in 0..7 {
        let k = f64::from(i);
        if let Some(u) = life(t, HUG + 0.02 + 0.07 * k, 0.8) {
            let x = RACK + 13.0 * (k - 3.0) + 4.0 * (u * 7.0 + k).sin();
            let y = 116.0 - 40.0 * u - 6.0 * f64::from(i % 2);
            let color = [(b'X', if i % 2 == 1 { ALARM } else { 0xF58AA0 })];
            b.art(x, y, &Art::new(&TINY_HEART, &color));
        }
    }
    b.bang(head.x, head.y - 6.0, pop(t, 4.04, 4.32), ALARM);
}
