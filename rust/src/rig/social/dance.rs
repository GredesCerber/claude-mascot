//! Dancing together, half a second to the beat, from a distance.
//!
//! Three ways: one shows a step and the other copies it, until both have it; a
//! wave that runs through the arms of one and jumps over to the other; and a
//! contest, robot against headspin.
use super::super::paint::{life, Art};
use super::*;
use std::f64::consts::{PI, TAU};

use Ease::{In, Step};
use Mood::{Dot, Flat, Happy, Squeeze};

const COPY: usize = 0;
pub(super) const WAVE: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::DanceTogether,
    pose,
    turn,
    front,
    ..Duet::BARE
};

const END: f64 = 4.0;
const BEAT: f64 = 0.5;

#[rustfmt::skip]
const COPYING: [Tracks; 2] = [
    Tracks {
        end: END,
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (3.55, 7.0, Both), (3.8, 0.0, Both)],
            &[],
        ],
        open: &[(2.1, 1.0, Both), (2.2, 1.25, Both), (2.5, 1.2, Both), (2.6, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.2, Happy, Happy), (0.95, Dot, Dot), (1.7, Happy, Happy),
            (2.1, Dot, Dot), (2.62, Happy, Happy), (3.7, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        look: [
            &[(0.04, 0.0, Both), (0.14, 7.0, Both), (3.6, 7.0, Both), (3.85, 0.0, Both)],
            &[],
        ],
        open: &[(0.2, 1.0, Both), (0.3, 1.2, Both), (0.8, 1.15, Both), (0.95, 1.0, Both),
            (1.6, 1.0, Both), (1.7, 1.3, Out), (2.05, 1.2, Both), (2.15, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (1.0, Happy, Happy), (1.62, Dot, Dot), (2.2, Happy, Happy),
            (3.75, Dot, Dot)],
        ..Tracks::REST
    },
];
#[rustfmt::skip]
const WAVING: [Tracks; 2] = [
    Tracks {
        end: END,
        look: [
            &[(0.0, 0.0, Both), (0.12, -7.0, Both), (0.35, -7.0, Both), (0.85, 7.0, Both),
                (2.75, 7.0, Both), (3.2, -7.0, Both), (3.4, 7.0, Both), (3.65, 7.0, Both),
                (3.85, 0.0, Both)],
            &[(0.3, 0.0, Both), (0.6, -2.0, Both), (0.9, 0.0, Both)],
        ],
        mood: &[(0.0, Dot, Dot), (0.95, Happy, Happy), (1.35, Dot, Dot), (3.25, Happy, Happy),
            (3.75, Dot, Dot)],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        look: [
            &[(0.05, 0.0, Both), (0.15, 7.0, Both), (1.15, 7.0, Both), (1.6, -7.0, Both),
                (1.95, -7.0, Both), (2.45, 7.0, Both), (3.7, 7.0, Both), (3.87, 0.0, Both)],
            &[],
        ],
        open: &[(0.4, 1.0, Both), (0.6, 1.25, Both), (1.1, 1.25, Both), (1.3, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (1.65, Happy, Happy), (2.0, Dot, Dot), (3.3, Happy, Happy),
            (3.78, Dot, Dot)],
        ..Tracks::REST
    },
];
/// The robot holds every pose for a quarter of a second.
#[rustfmt::skip]
const CONTEST: [Tracks; 2] = [
    Tracks {
        end: END,
        sq: &[(0.0, 1.0, Both), (1.72, 1.0, Both), (1.86, 1.1, Out), (2.3, 1.04, Both),
            (2.6, 1.0, Both)],
        lean: &[(0.15, 0.0, Both), (0.2, -0.1, Out), (0.4, -0.1, Both), (0.45, 0.1, Out),
            (0.65, 0.1, Both), (0.7, -0.1, Out), (0.9, -0.1, Both), (0.95, 0.1, Out),
            (1.15, 0.1, Both), (1.24, 0.16, Out), (1.6, 0.14, Both), (1.72, 0.0, Both),
            (1.86, -0.12, Out), (2.4, -0.05, Both), (2.7, 0.0, Both)],
        out: [
            &[],
            &[(1.15, 0.0, Both), (1.24, 5.0, Out), (1.55, 5.0, Both), (1.72, 0.0, Both)],
        ],
        up: [
            &[(0.15, 0.0, Both), (0.2, 22.0, Out), (0.4, 22.0, Both), (0.45, -8.0, Out),
                (0.65, -8.0, Both), (0.7, 22.0, Out), (0.9, 22.0, Both), (0.95, -8.0, Out),
                (1.15, -8.0, Both), (1.3, 0.0, Both), (1.72, 0.0, Both), (1.86, 12.0, Out),
                (2.3, 10.0, Both), (2.5, 0.0, Both)],
            &[(0.15, 0.0, Both), (0.2, -8.0, Out), (0.4, -8.0, Both), (0.45, 22.0, Out),
                (0.65, 22.0, Both), (0.7, -8.0, Out), (0.9, -8.0, Both), (0.95, 22.0, Out),
                (1.15, 22.0, Both), (1.24, 4.0, Out), (1.55, 4.0, Both), (1.72, 0.0, Both),
                (1.86, 12.0, Out), (2.3, 10.0, Both), (2.5, 0.0, Both)],
        ],
        look: [
            &[(0.0, 0.0, Both), (0.1, 7.0, Both), (0.15, 7.0, Both), (0.2, -5.0, Out),
                (0.4, -5.0, Both), (0.45, 5.0, Out), (0.65, 5.0, Both), (0.7, -5.0, Out),
                (0.9, -5.0, Both), (0.95, 7.0, Out), (3.6, 7.0, Both), (3.85, 0.0, Both)],
            &[(1.7, 0.0, Both), (1.86, 3.0, Out), (2.85, 3.0, Both), (3.0, 0.0, Both)],
        ],
        open: &[(1.68, 1.0, Both), (1.8, 1.35, Out), (2.45, 1.35, Both), (2.6, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (0.18, Flat, Flat), (1.66, Dot, Dot), (2.6, Happy, Happy),
            (3.7, Dot, Dot)],
        blinks: &[2.1],
        ..Tracks::REST
    },
    Tracks {
        end: END,
        sq: &[(1.4, 1.0, Both), (1.54, 0.84, Both), (1.64, 1.06, Both), (1.86, 0.88, Out),
            (2.05, 1.0, Both), (2.8, 1.0, Both), (2.92, 0.86, Both), (3.02, 1.08, Both),
            (3.26, 0.8, Out), (3.44, 1.05, Both), (3.6, 1.0, Both)],
        up: [
            &[(1.4, 0.0, Both), (1.54, -6.0, Both), (1.7, 16.0, Both), (2.0, 4.0, Both),
                (2.8, 4.0, Both), (3.1, 0.0, Both), (3.26, 6.0, Both), (3.38, HIGH, Over),
                (3.62, HIGH, Both), (3.85, 0.0, Both)],
            &[(1.4, 0.0, Both), (1.54, -6.0, Both), (1.7, 16.0, Both), (2.0, 4.0, Both),
                (2.8, 4.0, Both), (3.1, 0.0, Both), (3.26, 6.0, Both), (3.38, HIGH, Over),
                (3.62, HIGH, Both), (3.85, 0.0, Both)],
        ],
        out: [
            &[(1.9, 0.0, Both), (2.05, 4.0, Both), (2.8, 4.0, Both), (2.95, 0.0, Both)],
            &[(1.9, 0.0, Both), (2.05, 4.0, Both), (2.8, 4.0, Both), (2.95, 0.0, Both)],
        ],
        look: [
            &[(0.05, 0.0, Both), (0.15, 7.0, Both), (1.5, 7.0, Both), (1.62, 0.0, Both),
                (3.25, 0.0, Both), (3.38, 7.0, Both), (3.7, 7.0, Both), (3.88, 0.0, Both)],
            &[],
        ],
        open: &[(0.2, 1.0, Both), (0.3, 1.2, Both), (1.1, 1.1, Both), (1.2, 1.0, Both)],
        mood: &[(0.0, Dot, Dot), (1.26, Flat, Flat), (1.6, Squeeze, Squeeze), (1.95, Dot, Dot),
            (2.85, Squeeze, Squeeze), (3.3, Happy, Happy), (3.8, Dot, Dot)],
        blinks: &[0.8],
        ..Tracks::REST
    },
];

/// Bounces with the beat; `k` is how much.
fn groove(act: &mut Act, t: f64, k: f64) {
    let down = (PI * t / BEAT).cos().powi(2);
    act.sq -= 0.075 * k * down;
}

/// The step that is shown and copied: from side to side, one arm up, the free
/// foot off the floor.
fn step(act: &mut Act, t: f64, (from, to): (f64, f64), size: f64) {
    let k = hold(t, from, to, 0.12);
    if k <= 0.0 {
        return;
    }
    let side = -(TAU * (t - from) / (2.0 * BEAT)).cos();
    act.lean += 0.13 * size * k * side;
    act.sq -= 0.07 * size * k * side.powi(2);
    let (left, right) = (side.max(0.0), (-side).max(0.0));
    act.up[0] += k * size * (24.0 * right - 4.0 * left);
    act.up[1] += k * size * (24.0 * left - 4.0 * right);
    act.feet[0] += 6.0 * k * size * left;
    act.feet[1] += 3.0 * k * size * left;
    act.feet[2] += 3.0 * k * size * right;
    act.feet[3] += 6.0 * k * size * right;
}

/// Where the wave is at `t`: -1 is the rear hand, 1 the front hand, and how
/// strong it is. Every run is a little faster than the one before.
const RUNS: [(f64, f64, bool, f64); 4] = [
    // From, to, played by the one who began, direction.
    (0.2, 0.9, true, 1.0),
    (1.14, 1.78, false, -1.0),
    (1.84, 2.34, false, 1.0),
    (2.6, 3.02, true, -1.0),
];

fn ripple(act: &mut Act, t: f64, lead: bool) {
    for (from, to, mine, way) in RUNS {
        if mine != lead {
            continue;
        }
        let u = (t - from) / (to - from);
        if !(-0.4..1.4).contains(&u) {
            continue;
        }
        let at = way * (2.0 * u - 1.0) * 1.15;
        let near = |place: f64| {
            let d = (at - place) / 0.62;
            (1.0 - d * d).max(0.0).powi(2) * hold(u, -0.4, 1.4, 0.2)
        };
        act.up[0] += 27.0 * near(-1.0);
        act.up[1] += 27.0 * near(1.0);
        act.out[0] += 4.0 * near(-1.0);
        act.out[1] += 4.0 * near(1.0);
        // Up under the head, the shoulders tip after it.
        let middle = near(0.0);
        act.sq += 0.13 * middle - 0.05 * (near(-0.75) + near(0.75));
        act.lean += 0.10 * (near(-0.7) - near(0.7));
        act.feet[0] += 3.0 * near(-0.6);
        act.feet[3] += 3.0 * near(0.6);
    }
}

fn pose(cue: &Cue) -> Pose {
    let (t, lead) = (cue.t, cue.lead);
    let mut act = Act::at(
        t,
        &[&COPYING, &WAVING, &CONTEST][cue.way][usize::from(!lead)],
    );
    let mut spun = 0.0;
    match cue.way {
        COPY => {
            let (show, twirl, eager) = if lead {
                ((0.12, 0.98), (1.62, 1.98), 1.0)
            } else {
                ((0.98, 1.72), (2.12, 2.52), 1.25)
            };
            step(&mut act, t, show, eager);
            let watching = if lead { (0.98, 1.6) } else { (0.15, 0.95) };
            groove(&mut act, t, hold(t, watching.0, watching.1, 0.15));
            hop(
                &mut act,
                t,
                twirl.0,
                twirl.1,
                13.0 + 5.0 * (eager - 1.0) * 4.0,
            );
            let u = ((t - twirl.0 + 0.04) / (twirl.1 - twirl.0 + 0.06)).clamp(0.0, 1.0);
            // The copy goes round the other way: like in a mirror.
            spun = TAU * Both.at(u);
            for side in [0, 1] {
                act.up[side] += 14.0 * hold(t, twirl.0 - 0.02, twirl.1 + 0.1, 0.1);
            }
            // Together, in step, and a pose at the end.
            step(&mut act, t, (2.62, 3.4), 1.15);
            let ta_da = hold(t, 3.34, 3.85, 0.13);
            for side in [0, 1] {
                act.up[side] += (HIGH + 1.0) * ta_da;
                act.out[side] += 3.0 * ta_da;
            }
            act.sq += 0.06 * ta_da;
            act.lean -= 0.05 * ta_da;
        }
        WAVE => {
            ripple(&mut act, t, lead);
            let (rest, last) = if lead {
                ((1.1, 2.5), (3.06, 3.38))
            } else {
                ((0.1, 1.05), (3.42, 3.64))
            };
            groove(&mut act, t, 0.7 * hold(t, rest.0, rest.1, 0.15));
            if !lead {
                // It tickles; and the last one is awaited with a grin.
                let tickled = hold(t, 1.16, 1.84, 0.1);
                act.shake += 1.3 * tickled * (t * 62.0).sin();
                if tickled > 0.4 {
                    act.mood = [Squeeze; 2];
                }
                groove(&mut act, t, 0.8 * hold(t, 2.6, 3.32, 0.12));
            }
            // It leaves through the soles of the one who began.
            hop(&mut act, t, last.0, last.1, if lead { 25.0 } else { 9.0 });
            let joy = hold(t, last.0, last.1 + 0.25, 0.12);
            for side in [0, 1] {
                act.up[side] += 20.0 * joy;
            }
        }
        _ => {
            if lead {
                groove(&mut act, t, hold(t, 2.55, 3.65, 0.2));
                // Cannot help clapping along.
                let clap = hold(t, 2.55, 3.6, 0.15);
                let beat = (PI * t / BEAT * 2.0).cos().abs();
                for side in [0, 1] {
                    act.over[side] += 29.0 * clap * beat;
                    act.up[side] -= 7.0 * clap;
                }
            } else {
                groove(&mut act, t, 0.6 * hold(t, 0.1, 1.2, 0.2));
                // Legs in the air: apart and together.
                let legs = hold(t, 1.8, 2.95, 0.12);
                let w = (t * 15.0).sin();
                act.spread += 9.0 * legs * (0.6 + 0.4 * w);
                act.feet = [5.0, 0.0, 0.0, 5.0].map(|up| up * legs * (0.5 - 0.5 * w));
                spun = 3.0 * TAU * sample(t, &[(1.98, 0.0, Both), (2.78, 1.0, Both)]);
            }
        }
    }
    let mut pose = act.pose();
    whirl(&mut pose, spun);
    if cue.way > WAVE && !lead {
        pose.cheeks = hold(t, 3.3, 3.85, 0.15);
    }
    pose
}

/// On its head for a second, and over it back onto its feet.
fn turn(cue: &Cue) -> Turn {
    if cue.way <= WAVE || cue.lead {
        return Turn::NONE;
    }
    let t = cue.t;
    let half = sample(
        t,
        &[
            (1.62, 0.0, Both),
            (1.84, 1.0, Both),
            (3.0, 1.0, Step),
            (3.22, 2.0, Both),
        ],
    );
    if half >= 2.0 {
        return Turn::NONE;
    }
    let lift = sample(
        t,
        &[
            (1.62, 0.0, Both),
            (1.72, 12.0, Out),
            (1.84, 0.0, In),
            (3.0, 0.0, Both),
            (3.11, 17.0, Out),
            (3.24, 0.0, In),
        ],
    );
    greet::tipped(half * PI, lift)
}

const NOTE: [&str; 7] = [
    "..XXXX", "..XXXX", "..X..X", "..X..X", ".XX.XX", "XXXXXX", "XX.XX.",
];
const SINGLE: [&str; 7] = [
    "..XX.", "..XXX", "..X.X", "..X..", ".XX..", "XXX..", "XX...",
];
const INKS: [u32; 3] = [0x7B6BD6, 0x2FA39A, 0xE0719A];

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let t = cue.t;
    // The music: a note on every other beat, from each side in turn.
    for n in 0..4 {
        let from = 0.3 + 0.85 * f64::from(n) + if cue.lead { 0.0 } else { 0.42 };
        if let Some(u) = life(t, from, 1.05).filter(|_| from < 3.1) {
            let sway = 6.0 * (u * 7.0 + f64::from(n)).sin();
            let x = CX - 58.0 + sway;
            let y = GROUND - 66.0 - 38.0 * u;
            let rows = if n % 2 == 0 { &NOTE } else { &SINGLE };
            let size = if u < 0.12 {
                u / 0.12
            } else {
                1.0 - (u - 0.75).max(0.0) * 1.6
            };
            let ink = INKS[(n as usize + usize::from(!cue.lead)) % 3];
            let colors = [(b'X', ink)];
            let art = Art::new(rows, &colors).sign();
            stage.brush.art(x, y, &art.size(size, size));
        }
    }
    if cue.way == WAVE {
        spark_over(stage, cue);
    }
    if cue.way > WAVE && !cue.lead {
        stage.brush.kick(CX, GROUND, (t - 3.24) / 0.4, 30.0, 7);
        if (2.05..2.75).contains(&t) {
            for i in 0..3 {
                let a = t * 15.0 + 2.1 * f64::from(i);
                let up = 14.0 + 15.0 * f64::from(i) - 4.0 * a.sin();
                stage
                    .brush
                    .bar(CX + 46.0 * a.cos() - 8.0, GROUND - up, 16, 2, WIND);
            }
        }
    }
}

/// The wave on its way from hand to hand: a spark in the air, painted by both.
/// It leaves the hand when that is highest and gets to the other one when that
/// is.
fn spark_over(stage: &mut Stage<'_, '_>, cue: &Cue) {
    const TOP: f64 = 0.935;
    for (i, pair) in RUNS.windows(2).enumerate() {
        let (one, two) = (pair[0], pair[1]);
        let from = one.0 + TOP * (one.1 - one.0);
        let to = two.0 + (1.0 - TOP) * (two.1 - two.0);
        // Turns round in the rear hand, crosses over only from front to front.
        let Some(u) = life(cue.t, from, to - from).filter(|_| i != 1) else {
            continue;
        };
        let mine = one.2 == cue.lead;
        let start = Vec2::new(41.0, 73.0);
        // The partner's hand, in own pixels.
        let end = Vec2::new(cue.gap - 41.0 * cue.peer, 73.0 * cue.peer + cue.rise);
        let (a, b) = if mine { (start, end) } else { (end, start) };
        let edge = (cue.t - from).min(to - cue.t);
        let size = 1 + (edge / 0.035) as usize;
        let x = a.x + (b.x - a.x) * u;
        let up = a.y + (b.y - a.y) * u + 20.0 * 4.0 * u * (1.0 - u);
        if x < 116.0 {
            stage.brush.star(CX + x, GROUND - up, size.min(3), GOLD);
        }
    }
}
