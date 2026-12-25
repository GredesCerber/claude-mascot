//! What the computer does, and what a pet makes of it: music, the full hour,
//! the battery, and the user who is back.
use super::cast::{chance, Act, Mood, Tracks};
use super::paint::{life, pop, Art, Puff, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::Brush;
use crate::rig::keys::{bump, part, sample, Ease, Key};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

use Ease::{Both, In, Out, Over};
use Mood::{Angry, Dot, Flat, Happy, Sad, Squeeze};

const GOLD: u32 = 0xF6B23C;
const GREEN: u32 = 0x3BAF93;
const DARK: u32 = 0x3A3D46;
const STEEL: u32 = 0x8A93A8;
const SHINE: u32 = 0xD5DAE6;
const WHITE: u32 = 0xFFF8EA;
const WOOD: u32 = 0xA8703F;
const WOOD_DARK: u32 = 0x6A4224;

pub(super) static LISTEN: [Scene; 3] = [
    Scene {
        pose: |t| grooving(t).pose(),
        front: headphones,
        ..Scene::BARE
    },
    Scene {
        pose: |t| conducting(t).pose(),
        front: conductor,
        ..Scene::BARE
    },
    Scene {
        pose: |t| rocking(t).pose(),
        hides: |t| [false, windmill(t) > 0.02],
        front: rocker,
        ..Scene::BARE
    },
];
pub(super) static DRAINED: Scene = Scene {
    pose: |t| drained(t).pose(),
    front: drained_props,
    ..Scene::BARE
};
pub(super) static CHARGED: Scene = Scene {
    pose: |t| charged(t).pose(),
    front: charged_props,
    ..Scene::BARE
};
pub(super) static WELCOME: Scene = Scene {
    pose: |t| welcome(t).pose(),
    behind: tail,
    front: welcome_props,
    ..Scene::BARE
};

/// `CUCKOO[n]` calls n + 1 times.
static CUCKOO: [Scene; 12] = [
    clock::<1>(),
    clock::<2>(),
    clock::<3>(),
    clock::<4>(),
    clock::<5>(),
    clock::<6>(),
    clock::<7>(),
    clock::<8>(),
    clock::<9>(),
    clock::<10>(),
    clock::<11>(),
    clock::<12>(),
];

pub(super) fn cuckoo(calls: u8) -> &'static Scene {
    &CUCKOO[usize::from(calls.clamp(1, 12)) - 1]
}

fn act(t: f64, end: f64) -> Act {
    let tracks = Tracks {
        end,
        ..Tracks::REST
    };
    Act::at(t, &tracks)
}

/// 1 between two moments, with soft ends of `edge` seconds.
fn hold(t: f64, from: f64, to: f64, edge: f64) -> f64 {
    Both.at(part(t, from, from + edge)) * (1.0 - Both.at(part(t, to - edge, to)))
}

fn mix(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

const NOTE: [&str; 7] = [
    "..XXXX", "..X..X", "..X..X", "..X..X", ".XX.XX", "XXXXXX", ".X..X.",
];

/// A note that leaves a point and floats up.
fn note(stage: &mut Stage<'_, '_>, from: f64, at: Vec2, drift: f64, color: u32) {
    if let Some(u) = life(stage.t, from, 1.1) {
        let size = (u * 6.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0);
        let colors = [(b'X', color)];
        let art = Art::new(&NOTE, &colors).size(size, size).sign();
        let x = at.x + drift * u + 4.0 * (u * 8.0).sin();
        stage.brush.art(x, at.y - 36.0 * u, &art);
    }
}

/// A twinkle: it grows and shrinks over its life.
fn twinkle(stage: &mut Stage<'_, '_>, from: f64, length: f64, x: f64, y: f64) {
    if let Some(u) = life(stage.t, from, length) {
        let size = 1 + (bump(u, 0.0, 1.0) * 2.4) as usize;
        stage.brush.star(x, y, size, GOLD);
    }
}

// ----------------------------------------------------------------- headphones

/// How high the headphones are over their place.
fn lifted(t: f64) -> f64 {
    let keys = [
        (0.3, 30.0, Both),
        (0.6, 34.0, Both),
        (1.15, 0.0, In),
        (6.9, 0.0, Both),
        (7.4, 30.0, Both),
    ];
    sample(t, &keys)
}

fn grooving(t: f64) -> Act {
    let mut act = act(t, 8.0);
    // The hands put them on and take them off.
    let puts = hold(t, 0.15, 1.6, 0.3) + hold(t, 6.6, 7.8, 0.35);
    for side in [0, 1] {
        act.up[side] += puts * (4.0 + lifted(t));
    }
    act.sq -= 0.07 * bump(t, 1.12, 1.45);

    // Two beats a second: first a nod, then a foot, then all of it.
    let beat = TAU * 2.0 * (t - 1.6);
    let nod = hold(t, 1.6, 6.6, 0.4);
    let on = 0.5 - 0.5 * beat.cos();
    act.sq -= 0.07 * nod * on;
    act.look.y += 2.5 * nod * on;
    let tap = hold(t, 2.3, 4.0, 0.3);
    let big = 0.4 + 0.6 * part(t, 2.3, 3.6);
    act.feet[3] += 7.0 * tap * big * on;
    act.spread += 3.0 * tap * big;
    let dance = hold(t, 3.7, 6.6, 0.45);
    let sway = (beat / 2.0).sin();
    act.lean += 0.16 * dance * sway;
    act.up[0] += dance * (20.0 + 13.0 * sway);
    act.up[1] += dance * (20.0 - 13.0 * sway);
    act.out[0] += 3.0 * dance;
    act.out[1] += 3.0 * dance;
    act.feet[0] += 7.0 * dance * sway.max(0.0);
    act.feet[3] += 7.0 * dance * (-sway).max(0.0);
    act.lift += 6.0 * dance * (beat / 2.0).cos().abs() * on;
    act.open *= 1.0 - hold(t, 1.3, 3.8, 0.15);
    if (3.8..6.5).contains(&t) {
        act.mood = [Happy; 2];
    }
    act.open *= 1.0 - bump(t, 6.5, 6.75);
    act
}

fn headphones(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 0.25, 7.65);
    if size < 0.1 {
        return;
    }
    let body = stage.body;
    let cup = |x: i32| {
        let inward = if x < body.center { 1 } else { -1 };
        Vec2::new(
            f64::from(x + 2 * inward),
            f64::from(body.top + body.tilt(x + inward)) + 13.0 - lifted(t),
        )
    };
    let ends = [cup(body.left), cup(body.right())];
    // The band, high over the head.
    let top = f64::from(body.top) - 15.0 - lifted(t);
    let on_band = |u: f64| {
        let x = mix(ends[0].x, ends[1].x, u);
        let side = mix(ends[0].y, ends[1].y, u);
        let arch = (1.0 - (2.0 * u - 1.0).powi(4)) * size;
        Vec2::new(x, mix(side, top, arch))
    };
    let b = &mut *stage.brush;
    for k in 0..24 {
        let from = on_band(f64::from(k) / 24.0);
        let to = on_band(f64::from(k + 1) / 24.0);
        b.line(from, to, 6, DARK);
    }
    for k in 2..22 {
        let at = on_band(f64::from(k) / 24.0);
        b.bar(at.x - 1.0, at.y - 3.0, 4, 2, STEEL);
    }
    // Big cups, the cushion towards the head.
    let (w, h) = ((14.0 * size) as i32, (26.0 * size) as i32);
    for (side, at) in ends.iter().enumerate() {
        let out = if side == 0 { -1.0 } else { 1.0 };
        let x = at.x + out * 4.0 - f64::from(w) / 2.0;
        let y = at.y - f64::from(h) / 2.0;
        b.bar(x, y + 2.0, w, h - 4, DARK);
        b.bar(x + 2.0, y, w - 4, h, DARK);
        b.bar(x + 2.0, y + 2.0, w - 4, h - 4, ALARM);
        b.bar(x + 4.0, y + 4.0, 2, h / 2 - 2, 0xFF98AA);
        let cushion = if side == 0 { x + f64::from(w) - 2.0 } else { x };
        b.bar(cushion, y + 4.0, 2, h - 8, SHINE);
    }
    stage.arm(0);
    stage.arm(1);
    let head = stage.head();
    for (from, x, color) in [
        (1.9, 44.0, GREEN),
        (2.9, -46.0, GOLD),
        (3.7, 46.0, ALARM),
        (4.2, -48.0, GREEN),
        (4.7, 50.0, GOLD),
        (5.2, -46.0, ALARM),
        (5.7, 46.0, GREEN),
    ] {
        let at = Vec2::new(head.x + x, head.y - 4.0);
        note(stage, from, at, x * 0.25, color);
    }
}

// ------------------------------------------------------------------ conductor

/// How wild it gets.
fn wild(t: f64) -> f64 {
    hold(t, 2.3, 5.9, 0.35) * (0.7 + 0.3 * part(t, 2.3, 4.5))
}

fn conducting(t: f64) -> Act {
    let mut act = act(t, 8.0);
    // The baton comes up and taps twice.
    let ready = hold(t, 0.3, 2.35, 0.3);
    let taps = bump(t, 1.1, 1.35) + bump(t, 1.45, 1.7);
    act.up[1] += 18.0 * ready - 9.0 * taps;
    act.out[1] += 3.0 * ready;
    act.sq -= 0.04 * taps;
    act.look.x += 4.0 * hold(t, 0.4, 1.75, 0.2);
    // Breathes in, both arms up.
    let lift = hold(t, 1.8, 2.45, 0.25);
    act.up[0] += 24.0 * lift;
    act.up[1] += 8.0 * lift;
    act.sq += 0.08 * lift;

    let w = wild(t);
    let a = TAU * 1.8 * (t - 2.3);
    act.up[0] += w * (16.0 + 18.0 * (a * 0.5 + 1.0).sin());
    act.up[1] += w * (18.0 + 20.0 * a.sin());
    act.out[0] += w * 5.0 * (a * 0.5).cos();
    act.out[1] += w * 6.0 * (a * 2.0).sin();
    act.lean += 0.2 * w * (a * 0.5).sin();
    act.sq += 0.08 * w * (a * 2.0).cos();
    act.look.x += 3.0 * w * (a * 0.5).sin();
    act.feet[0] += 5.0 * w * (a * 0.5).sin().max(0.0);
    act.feet[3] += 5.0 * w * (-(a * 0.5).sin()).max(0.0);
    act.lift += 5.0 * w * a.sin().max(0.0);
    // The last chord.
    let chord = hold(t, 5.75, 6.45, 0.18);
    act.up[0] += 30.0 * chord;
    act.up[1] += 30.0 * chord;
    act.sq += 0.1 * chord;
    // And the bow.
    let bow = hold(t, 6.5, 7.7, 0.35);
    act.sq -= 0.13 * bow;
    act.crouch += 7.0 * bow;
    act.lean += 0.2 * bow;
    act.feet[3] += 6.0 * bow;
    act.look.y += 8.0 * bow;
    act.over[0] += 16.0 * bow;
    act.out[1] += 6.0 * bow;
    act.up[1] += 6.0 * bow;
    act.open *= 1.0 - hold(t, 1.8, 2.4, 0.1);
    if (2.6..5.75).contains(&t) {
        act.mood = [Squeeze; 2];
    }
    if (5.75..6.45).contains(&t) || (6.6..7.55).contains(&t) {
        act.mood = [Happy; 2];
    }
    act
}

fn conductor(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    // A lock of hair comes loose, and swings.
    let loose = hold(t, 2.8, 7.6, 0.35);
    if loose > 0.05 {
        let swing = 11.0 * (TAU * 1.8 * t).sin() * wild(t);
        let root = Vec2::new(head.x - 6.0, head.y + 2.0);
        let mut last = root;
        for k in 1..=10 {
            let u = f64::from(k) / 10.0;
            let curl = 7.0 * (u * PI * 1.7).sin();
            let at = Vec2::new(
                root.x + (-10.0 * u + curl + swing * u * u) * loose,
                root.y + (-18.0 * (u * PI).sin() + 26.0 * u * u) * loose,
            );
            stage
                .brush
                .line(last, at, if k < 8 { 6 } else { 4 }, 0x5A3526);
            last = at;
        }
    }
    let size = pop(t, 0.45, 7.55);
    if size < 0.1 {
        return;
    }
    let palm = stage.palm(1);
    let w = wild(t);
    let a = TAU * 1.8 * (t - 2.3);
    let taps = bump(t, 1.1, 1.35) + bump(t, 1.45, 1.7);
    let angle = 0.9 - 0.9 * taps + 1.1 * w * (a + 0.9).sin() - 0.3 * hold(t, 6.5, 7.7, 0.3);
    let way = Vec2::new(angle.cos(), -angle.sin());
    let along = |far: f64| Vec2::new(palm.x + way.x * far, palm.y + way.y * far);
    let tip = along(30.0 * size);
    let b = &mut *stage.brush;
    b.line(palm, tip, 4, DARK);
    b.line(along(4.0), tip, 2, WHITE);
    b.disc(palm.x - way.x * 4.0, palm.y - way.y * 4.0, 4.0, WOOD);
    stage.arm(1);
    // Tap, tap.
    for from in [1.22, 1.57] {
        if let Some(u) = life(t, from, 0.22) {
            for k in 0..3 {
                let a = 0.2 + 0.9 * f64::from(k);
                for far in [6.0 + 10.0 * u, 9.0 + 10.0 * u] {
                    let (x, y) = (tip.x + far * a.cos(), tip.y + far * a.sin());
                    stage.brush.star(x, y, 1, GOLD);
                }
            }
        }
    }
    for i in 0..10_u8 {
        let from = 2.55 + 0.33 * f64::from(i);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let color = [GREEN, GOLD, ALARM][usize::from(i) % 3];
        let at = Vec2::new(head.x + side * 48.0, head.y + 8.0);
        note(stage, from, at, side * 20.0, color);
    }
    // Bravo.
    for i in 0..6_u8 {
        let x = 70.0 + 140.0 * chance(usize::from(i), 1);
        let y = 112.0 + 34.0 * chance(usize::from(i), 2);
        twinkle(stage, 6.55 + 0.11 * f64::from(i), 0.55, x, y);
    }
}

// --------------------------------------------------------------------- guitar

/// How much the arm goes round.
fn windmill(t: f64) -> f64 {
    hold(t, 3.55, 4.95, 0.22)
}

/// Down on the knees.
fn kneels(t: f64) -> f64 {
    hold(t, 4.95, 6.15, 0.3)
}

const SLIDE: &[Key] = &[
    (5.0, 0.0, Both),
    (5.4, -22.0, Both),
    (6.0, -22.0, Both),
    (6.4, 0.0, Both),
];

fn rocking(t: f64) -> Act {
    let mut act = act(t, 8.0);
    act.x = sample(t, SLIDE);
    act.hop(&[(5.0, 5.4, 16.0), (6.0, 6.4, 12.0)]);
    // As if it had one.
    let plays = hold(t, 0.3, 6.2, 0.35);
    let fast = (TAU * 3.0 * t).sin();
    act.over[0] += 9.0 * plays;
    act.up[0] += 9.0 * plays;
    act.over[1] += 17.0 * plays;
    act.up[1] += plays * (-4.0 + 6.0 * fast * (1.0 - windmill(t)));
    act.spread += 6.0 * plays * (1.0 - kneels(t));
    let riff = hold(t, 0.8, 4.9, 0.3);
    let bang = 0.5 - 0.5 * (TAU * 2.0 * t).cos();
    act.sq -= 0.08 * riff * bang;
    act.look.y += 3.0 * riff * bang;
    act.lean -= 0.09 * riff;
    let k = kneels(t);
    act.crouch += 11.0 * k;
    act.spread += 5.0 * k;
    act.lean -= 0.22 * k;
    act.look.y -= 4.0 * k;
    // Horns up.
    let horns = hold(t, 6.35, 7.6, 0.25);
    act.up[1] += 36.0 * horns;
    act.out[1] += 5.0 * horns;
    let keeps = hold(t, 6.0, 7.55, 0.3);
    act.over[0] += 9.0 * keeps;
    act.up[0] += 9.0 * keeps;
    act.sq += 0.07 * bump(t, 6.45, 6.8) + 0.06 * bump(t, 6.9, 7.25);
    if (1.0..1.75).contains(&t) || (6.4..7.5).contains(&t) {
        act.mood = [Happy; 2];
    } else if (2.2..5.0).contains(&t) {
        act.mood = [Squeeze; 2];
    } else if (5.0..6.2).contains(&t) {
        act.mood = [Flat; 2];
    }
    act.open += 0.35 * hold(t, 1.75, 2.2, 0.1);
    act
}

/// The guitar: its body at `at`, the neck towards the other side and up.
fn guitar(stage: &mut Stage<'_, '_>, at: Vec2, size: f64) {
    let turn = PI - 0.4;
    stage.brush.shape(at.x, at.y, 62.0 * size, turn, |x, y| {
        let (x, y) = (x / size, y / size);
        let round = |cx: f64, r: f64| (x - cx).hypot(y) < r;
        let body = round(-4.0, 15.0) || round(12.0, 11.0);
        let inner = round(-4.0, 13.0) || round(12.0, 9.0);
        if (46.0..58.0).contains(&x) && y.abs() < 7.0 {
            let peg = x > 52.0 && y.abs() > 3.0;
            Some(if peg { SHINE } else { DARK })
        } else if (-10.0..48.0).contains(&x) && y.abs() < 1.2 {
            Some(SHINE)
        } else if (16.0..46.0).contains(&x) && y.abs() < 4.0 {
            let fret = (x as i32) % 8 < 2;
            Some(if fret { STEEL } else { WOOD_DARK })
        } else if !body {
            None
        } else if !inner || ((-9.0..-5.0).contains(&x) && y.abs() < 8.0) {
            Some(DARK)
        } else if (x + 2.0).hypot(y + 2.0) < 8.0 {
            Some(WHITE)
        } else {
            Some(0x2F8FE0)
        }
    });
}

fn rocker(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let body = stage.body;
    let size = pop(t, 1.65, 7.65);
    let at = Vec2::new(
        f64::from(body.center) + 16.0,
        f64::from(body.top) + 31.0 * body.sq,
    );
    if size > 0.1 {
        guitar(stage, at, size);
        stage.arm(0);
    }
    let w = windmill(t);
    if w > 0.02 {
        // The arm goes round, painted here.
        let rest = stage.palm(1);
        let root = Vec2::new(f64::from(body.right()) - 4.0, f64::from(body.top) + 18.0);
        let round = |t: f64| {
            let a = TAU * 1.25 * (t - 3.55) - PI / 2.0;
            Vec2::new(
                root.x + 24.0 + 18.0 * a.cos(),
                root.y - 12.0 + 38.0 * a.sin(),
            )
        };
        let goal = round(t);
        let palm = Vec2::new(mix(rest.x, goal.x, w), mix(rest.y, goal.y, w));
        if w > 0.8 {
            for k in 2..9 {
                let p = round(t - 0.035 * f64::from(k));
                let size = if k < 6 { 2 } else { 1 };
                stage.brush.star(p.x + 3.0, p.y, size, GOLD);
            }
        }
        let color = stage.palette.body & 0xFF_FFFF;
        stage.brush.line(root, palm, 10, color);
        stage.brush.bar(palm.x - 8.0, palm.y - 7.0, 16, 14, color);
    } else {
        stage.arm(1);
    }
    let head = stage.head();
    if let Some(u) = life(t, 1.6, 0.7) {
        let puff = Puff {
            r: 15.0,
            colors: [0xFFF3C4, 0xF6B23C, 0xFFE07A],
            ..Puff::SMOKE
        };
        stage.brush.puff(at.x + 22.0, at.y - 6.0, u, &puff);
        stage.brush.puff(at.x - 32.0, at.y - 16.0, u, &puff);
    }
    for i in 0..9_u8 {
        let from = 2.0 + 0.4 * f64::from(i);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let color = [GREEN, GOLD, ALARM][usize::from(i) % 3];
        let at = Vec2::new(head.x + side * 50.0, head.y + 6.0);
        note(stage, from, at, side * 20.0, color);
    }
    // Sparks under the knees.
    if (5.05..5.95).contains(&t) {
        for i in 0..14 {
            let u = ((t - 5.05) * 3.2 + chance(i, 1)).fract();
            let side = if i % 3 == 0 { -1.0 } else { 1.0 };
            let x = head.x + side * (30.0 + 46.0 * u * (0.4 + chance(i, 2)));
            let y = 213.0 - 104.0 * u * (1.0 - u) * chance(i, 3);
            let color = if i % 2 == 0 { GOLD } else { 0xEE5A2E };
            stage.brush.star(x, y, if u < 0.6 { 2 } else { 1 }, color);
        }
    }
    // Two fingers.
    let horns = hold(t, 6.35, 7.6, 0.25);
    if horns > 0.6 {
        let palm = stage.palm(1);
        let long = (12.0 * part(horns, 0.6, 1.0)) as i32 / 2 * 2;
        let color = stage.palette.body & 0xFF_FFFF;
        for x in [palm.x - 5.0, palm.x + 3.0] {
            let y = palm.y - 4.0 - f64::from(long);
            stage.brush.bar(x, y, 4, long, color);
        }
        for (from, dx) in [(6.5, -18.0), (6.7, 20.0), (6.9, 2.0)] {
            twinkle(stage, from, 0.6, palm.x + dx, palm.y - 24.0);
        }
    }
}

// --------------------------------------------------------------------- cuckoo

/// The first call, and the time from one to the next.
const FIRST: f64 = 1.1;
const EVERY: f64 = 0.8;

const fn clock<const N: usize>() -> Scene {
    Scene {
        pose: |t| calling(t, N).pose(),
        front: |stage| {
            cuckoo_clock(stage, N);
            if N == 12 {
                breathless(stage);
            }
        },
        ..Scene::BARE
    }
}

fn length(calls: usize) -> f64 {
    2.4 + EVERY * calls as f64
}

/// Which call runs, and how far it is.
fn call(t: f64, calls: usize) -> Option<(usize, f64)> {
    let i = ((t - FIRST) / EVERY).floor();
    (i >= 0.0 && (i as usize) < calls).then(|| (i as usize, (t - FIRST) / EVERY - i))
}

/// 0 to 1: how far the bird is out.
fn out(u: f64) -> f64 {
    Over.at(part(u, 0.06, 0.26)) * (1.0 - In.at(part(u, 0.6, 0.78)))
}

fn calling(t: f64, calls: usize) -> Act {
    let end = length(calls);
    let mut act = act(t, end);
    let puts = hold(t, 0.1, 1.05, 0.25) + hold(t, end - 1.0, end - 0.05, 0.3);
    act.up[0] += 14.0 * puts;
    act.up[1] += 14.0 * puts;
    act.look.y -= 3.0 * hold(t, 0.8, end - 1.0, 0.25);
    let tired = if calls == 12 { 1.0 } else { 0.0 };
    if let Some((i, u)) = call(t, calls) {
        // It flaps along, less and less lively.
        let spent = tired * i as f64 / 11.0;
        let flap = bump(u, 0.05, 0.62);
        act.up[0] += (16.0 - 10.0 * spent) * flap;
        act.up[1] += (16.0 - 10.0 * spent) * flap;
        act.out[0] += 4.0 * flap;
        act.out[1] += 4.0 * flap;
        act.sq += 0.08 * flap - 0.05 * bump(u, 0.55, 0.9);
        act.crouch += 4.0 * spent * bump(u, 0.0, 1.0);
        act.lean += if i % 2 == 0 { 0.06 } else { -0.06 } * flap;
        if (0.1..0.6).contains(&u) {
            act.mood = [Happy; 2];
        }
        if spent > 0.6 {
            act.mood = [if u < 0.6 { Squeeze } else { Flat }; 2];
        }
    }
    // Phew.
    let done = FIRST + EVERY * calls as f64;
    let pants = tired * hold(t, done - 0.1, end - 0.05, 0.2);
    act.sq += 0.07 * pants * (TAU * 2.6 * t).sin();
    act.crouch += 6.0 * pants;
    act.look.y += 6.0 * pants;
    if pants > 0.5 {
        act.mood = [Flat; 2];
    }
    act.open *= 1.0 - 0.45 * pants;
    act
}

const BIRD_SHUT: [&str; 8] = [
    "....XXXX....",
    "...XXXXXX...",
    "...XXXXEXX..",
    "...XXXXXXBBB",
    "TTXXWWWXXX..",
    ".TXXXWWWXX..",
    "..XXXXXXXX..",
    "...XXXXXX...",
];
const BIRD_OPEN: [&str; 8] = [
    "....XXXX....",
    "...XXXXXXBB.",
    "...XXXXEXBBB",
    "...XXXXXBB..",
    "TTXXWWWXX...",
    ".TXXXWWWXBB.",
    "..XXXXXXXXBB",
    "...XXXXXX...",
];

fn cuckoo_clock(stage: &mut Stage<'_, '_>, calls: usize) {
    let t = stage.t;
    let end = length(calls);
    let size = pop(t, 0.2, end - 0.2).min(1.1);
    if size < 0.1 {
        return;
    }
    let comes = 1.0 - Both.at(part(t, 0.35, 0.95));
    let goes = Both.at(part(t, end - 0.7, end - 0.25));
    let head = stage.head();
    let base = Vec2::new(head.x, head.y + 2.0 - 16.0 * (comes + goes));
    let mirrored = stage.brush.flip;
    let b = &mut *stage.brush;
    // A box from its middle, `up` over the base.
    let block = |b: &mut Brush<'_>, x: f64, up: f64, w: f64, h: f64, color: u32| {
        b.bar(
            base.x + (x - w / 2.0) * size,
            base.y - (up + h) * size,
            (w * size).ceil() as i32,
            (h * size).ceil() as i32,
            color,
        );
    };
    block(b, 0.0, 0.0, 52.0, 54.0, WOOD_DARK);
    block(b, 0.0, 2.0, 48.0, 50.0, WOOD);
    // The roof.
    for k in 0..11 {
        let half = 34.0 - 3.0 * f64::from(k);
        let up = 50.0 + 2.0 * f64::from(k);
        block(b, 0.0, up, 2.0 * half + 4.0, 2.0, WOOD_DARK);
        block(b, 0.0, up, (2.0 * half - 6.0).max(0.0), 2.0, 0xC2473F);
    }
    block(b, 0.0, 72.0, 6.0, 4.0, WOOD_DARK);
    // The dial: the hands show the full hour, whichever way the pet faces.
    let dial = Vec2::new(base.x, base.y - 16.0 * size);
    b.disc(dial.x, dial.y, 15.0 * size, WOOD_DARK);
    b.disc(dial.x, dial.y, 13.0 * size, WHITE);
    for (dx, dy) in [(0.0, -10.0), (10.0, 0.0), (0.0, 10.0), (-10.0, 0.0)] {
        let (x, y) = (dial.x + dx * size, dial.y + dy * size);
        b.bar(x - 1.0, y - 1.0, 2, 2, STEEL);
    }
    let side = if mirrored { -1.0 } else { 1.0 };
    let hour = TAU * calls as f64 / 12.0;
    b.line(dial, Vec2::new(dial.x, dial.y - 11.0 * size), 2, ALARM);
    let short = Vec2::new(
        dial.x + side * 8.0 * size * hour.sin(),
        dial.y - 8.0 * size * hour.cos(),
    );
    b.line(dial, short, 4, DARK);
    // The door, and the bird that comes through it.
    let now = call(t, calls);
    let open = now.map_or(0.0, |(_, u)| {
        Out.at(part(u, 0.0, 0.1)) * (1.0 - In.at(part(u, 0.78, 0.9)))
    });
    block(b, 0.0, 30.0, 22.0, 20.0, WOOD_DARK);
    if open < 0.05 {
        block(b, 0.0, 30.0, 18.0, 18.0, 0x8A5730);
        block(b, 5.0, 37.0, 4.0, 4.0, GOLD);
        return;
    }
    block(b, 0.0, 30.0, 18.0, 18.0, 0x2A1A10);
    // The two wings of the door swing out.
    let wing = mix(9.0, 6.0, open);
    for s in [-1.0, 1.0] {
        let x = s * mix(4.5, 13.0, open);
        block(b, x, 29.0, wing, 22.0, 0x8A5730);
    }
    let Some((i, u)) = now else { return };
    let far = out(u);
    if far < 0.1 {
        return;
    }
    let spent = if calls == 12 && i >= 9 { 1.0 } else { 0.0 };
    let perch = Vec2::new(base.x, base.y - 38.0 * size);
    let bird = Vec2::new(base.x + 34.0 * far, perch.y + (2.0 + 8.0 * spent) * far);
    // On a spring.
    let mut last = perch;
    for k in 1..=6 {
        let v = f64::from(k) / 6.0;
        let zig = match k {
            6 => 0.0,
            2 | 4 => -5.0,
            _ => 5.0,
        };
        let next = Vec2::new(mix(perch.x, bird.x - 8.0, v), mix(perch.y, bird.y, v) + zig);
        b.line(last, next, 2, STEEL);
        last = next;
    }
    let colors = [
        (b'X', 0xFFD23F),
        (b'W', 0xE59A22),
        (b'T', 0xE59A22),
        (b'E', 0x2A1A10),
        (b'B', 0xEE5A2E),
    ];
    let grown = (0.5 + 0.9 * far).min(1.45);
    let shouts = (0.2..0.56).contains(&u);
    let rows: &[&str] = if shouts { &BIRD_OPEN } else { &BIRD_SHUT };
    let art = Art::new(rows, &colors)
        .size(grown, grown)
        .turn(-0.4 * spent);
    b.art(bird.x, bird.y, &art);
    // The call goes out as rings.
    if let Some(v) = life(u, 0.2, 0.42) {
        for ring in 0..2 {
            let r = 18.0 + 14.0 * v + 9.0 * f64::from(ring);
            for k in -4..=4 {
                let a = f64::from(k) * 0.17;
                let (x, y) = (bird.x + 2.0 + r * a.cos(), bird.y - 4.0 + r * a.sin());
                b.bar(x, y, 4, 4, GOLD);
            }
        }
    }
    if spent > 0.0 {
        b.drop(bird.x - 10.0, bird.y - 18.0 + 8.0 * u);
    }
    if calls == 12 && i >= 7 {
        b.drop(head.x - 40.0, head.y - 6.0 + 14.0 * u);
        b.drop(head.x + 40.0, head.y - 2.0 + 14.0 * u);
    }
}

/// Twelve calls: it puffs.
fn breathless(stage: &mut Stage<'_, '_>) {
    let done = FIRST + EVERY * 12.0;
    let head = stage.head();
    for (from, side) in [(done - 0.1, -1.0), (done + 0.3, 1.0), (done + 0.7, -1.0)] {
        if let Some(u) = life(stage.t, from, 0.55) {
            let puff = Puff {
                r: 8.0,
                n: 4,
                rise: 8.0,
                colors: [0xE9EDF5, 0xC6CCDA, 0xFFFFFF],
                seed: 1,
            };
            let x = head.x + side * (42.0 + 16.0 * u);
            stage.brush.puff(x, head.y + 24.0, u, &puff);
        }
    }
}

// -------------------------------------------------------------------- battery

/// The battery over its head, with so many of its four cells filled.
fn battery(stage: &mut Stage<'_, '_>, at: Vec2, size: f64, cells: usize, color: u32) {
    if size < 0.1 {
        return;
    }
    let b = &mut *stage.brush;
    let mut block = |x: f64, y: f64, w: f64, h: f64, color: u32| {
        b.bar(
            at.x + x * size,
            at.y + y * size,
            (w * size) as i32,
            (h * size) as i32,
            color,
        );
    };
    block(-24.0, -12.0, 46.0, 24.0, DARK);
    block(22.0, -6.0, 6.0, 12.0, DARK);
    block(-22.0, -10.0, 42.0, 20.0, WHITE);
    block(22.0, -4.0, 4.0, 8.0, WHITE);
    block(-20.0, -8.0, 38.0, 16.0, DARK);
    for k in 0..cells.min(4) {
        block(-18.0 + 9.0 * k as f64, -6.0, 7.0, 12.0, color);
    }
}

/// A plug with its prongs towards `way`, the cable behind it to `from`.
fn plug(stage: &mut Stage<'_, '_>, at: Vec2, way: Vec2, from: Vec2, size: f64) {
    if size < 0.1 {
        return;
    }
    let on = |a: f64, s: f64| {
        Vec2::new(
            at.x + (way.x * a - way.y * s) * size,
            at.y + (way.y * a + way.x * s) * size,
        )
    };
    let b = &mut *stage.brush;
    // The cable sags.
    let tail = on(-10.0, 0.0);
    let mut last = tail;
    for k in 1..=14 {
        let u = f64::from(k) / 14.0;
        let next = Vec2::new(
            mix(tail.x, from.x, u),
            (mix(tail.y, from.y, u) + 20.0 * (u * PI).sin()).min(213.0),
        );
        b.line(last, next, 6, DARK);
        b.line(last, next, 2, STEEL);
        last = next;
    }
    for s in [-5.0, 5.0] {
        b.line(on(6.0, s), on(16.0, s), 4, SHINE);
        b.line(on(14.0, s), on(16.0, s), 4, STEEL);
    }
    for k in -8..=8 {
        let s = f64::from(k);
        b.line(on(-7.0, s), on(7.0, s), 4, DARK);
    }
    for k in -6..=6 {
        let s = f64::from(k);
        b.line(on(-5.0, s), on(5.0, s), 4, WHITE);
    }
    b.line(on(4.0, -6.0), on(4.0, 6.0), 2, SHINE);
}

const DRAG: &[Key] = &[
    (1.55, 0.0, Both),
    (2.15, -11.0, Both),
    (2.55, -11.0, Both),
    (3.15, -22.0, Both),
    (5.95, -22.0, Both),
    (6.75, 0.0, Both),
];

/// Flat on its tummy.
fn flat(t: f64) -> f64 {
    In.at(part(t, 3.3, 3.7)) * (1.0 - Both.at(part(t, 5.8, 6.3)))
}

/// The plug is held up.
fn begs(t: f64) -> f64 {
    Both.at(part(t, 3.95, 4.45)) * (1.0 - In.at(part(t, 5.15, 5.6)))
}

fn drained(t: f64) -> Act {
    let mut act = act(t, 7.0);
    act.x = sample(t, DRAG);
    act.step = 3.0;
    act.stride((1.55, 2.15), (0.0, -11.0));
    act.stride((2.55, 3.15), (-11.0, -22.0));
    act.stride((5.95, 6.75), (-22.0, 0.0));
    let weak = hold(t, 0.4, 6.5, 0.9);
    let slow = 0.5 + 0.5 * part(t, 0.4, 3.0);
    let hopeful = begs(t);
    act.sq -= 0.09 * weak * slow;
    act.crouch += 5.0 * weak * slow;
    act.look.y += 4.0 * weak * (1.0 - hopeful);
    act.up[0] -= 6.0 * weak;
    act.up[1] -= 6.0 * weak * (1.0 - hopeful);
    act.lean -= 0.12 * (bump(t, 1.55, 2.15) + bump(t, 2.55, 3.15));
    act.open *= 1.0 - 0.45 * weak;
    let k = flat(t);
    act.sq -= 0.24 * k;
    act.crouch += 9.0 * k;
    act.spread += 11.0 * k;
    act.out[0] += 6.0 * k;
    act.up[0] -= 5.0 * k;
    act.out[1] += 6.0 * k;
    act.up[1] -= 5.0 * k * (1.0 - hopeful);
    act.sq += 0.05 * bump(t, 3.65, 3.95);
    act.up[1] += hopeful * (24.0 + 1.5 * (t * 34.0).sin());
    act.look.x += 4.0 * hopeful;
    act.look.y -= 3.0 * hopeful;
    act.mood = [match t {
        _ if (0.8..3.3).contains(&t) => Sad,
        _ if (3.3..4.0).contains(&t) => Squeeze,
        _ if (4.0..5.25).contains(&t) => Sad,
        _ => Dot,
    }; 2];
    act.open *= 1.0 - hold(t, 5.3, 6.0, 0.2);
    act
}

fn drained_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    // One red bar, blinking.
    let size = pop(t, 0.35, 6.35).min(1.1);
    let on = (t * 2.2).fract() < 0.6;
    let at = Vec2::new(head.x, head.y - 30.0);
    battery(stage, at, size, usize::from(on), ALARM);
    let size = pop(t, 3.85, 5.85).min(1.0);
    if size > 0.1 {
        let palm = stage.palm(1);
        let up = begs(t);
        // Lies on the floor until it is held up.
        let at = Vec2::new(palm.x + 8.0 * up, palm.y - 8.0 * up - 2.0);
        let way = Vec2::new(up.cos(), -up.sin());
        let socket = Vec2::new(head.x + 104.0, 212.0);
        plug(stage, at, way, socket, size * 1.15);
        stage.arm(1);
    }
    for from in [1.0, 2.3, 3.8] {
        if let Some(u) = life(t, from, 0.8) {
            stage.brush.drop(head.x - 36.0, head.y + 2.0 + 14.0 * u * u);
        }
    }
}

/// The current runs through.
fn jolt(t: f64) -> f64 {
    hold(t, 1.0, 2.2, 0.12)
}

fn flexes(t: f64) -> f64 {
    hold(t, 3.7, 4.75, 0.2)
}

fn charged(t: f64) -> Act {
    let mut act = act(t, 5.0);
    act.look.x += 6.0 * hold(t, 0.15, 1.05, 0.2);
    act.open += 0.25 * hold(t, 0.3, 1.0, 0.15);
    act.sq += 0.06 * bump(t, 0.93, 1.1);
    let j = jolt(t);
    act.shake += 2.5 * j * (t * 70.0).sin();
    act.sq += j * (0.12 + 0.04 * (t * 53.0).sin());
    act.spread += 7.0 * j;
    act.out[0] += 6.0 * j;
    act.out[1] += 6.0 * j;
    act.up[0] += j * (8.0 + 3.0 * (t * 47.0).sin());
    act.up[1] += j * (8.0 - 3.0 * (t * 47.0).sin());
    act.open += 0.4 * j;
    // Twice up.
    act.hop(&[(2.7, 3.15, 24.0), (3.2, 3.68, 30.0)]);
    act.sq -= 0.14 * (bump(t, 2.5, 2.75) + bump(t, 3.1, 3.25) + bump(t, 3.62, 3.82));
    let air = bump(t, 2.7, 3.15) + bump(t, 3.2, 3.68);
    act.up[0] += 22.0 * air;
    act.up[1] += 22.0 * air;
    let f = flexes(t);
    let pump = 0.5 + 0.5 * (TAU * 2.0 * (t - 3.8)).sin();
    for side in [0, 1] {
        act.out[side] += 6.0 * f;
        act.up[side] += f * (5.0 + 4.0 * pump);
    }
    act.sq += 0.06 * f * pump;
    act.spread += 5.0 * f;
    if (2.3..3.75).contains(&t) {
        act.mood = [Happy; 2];
    }
    if (3.75..4.7).contains(&t) {
        act.mood = [Angry; 2];
    }
    act
}

fn zigzag(stage: &mut Stage<'_, '_>, at: Vec2, way: f64, long: f64) {
    let points = [(0.0, 0.0), (0.45, -7.0), (0.5, 5.0), (1.0, -2.0)];
    let on = |(u, s): (f64, f64)| Vec2::new(at.x + way * long * u, at.y + s - 8.0 * u);
    for (w, color) in [(6, 0xD98A12), (2, 0xFFF0A0)] {
        for pair in points.windows(2) {
            stage.brush.line(on(pair[0]), on(pair[1]), w, color);
        }
    }
}

fn charged_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    let body = stage.body;
    // Comes from the side, stays, and is pulled out again.
    let size = pop(t, 0.15, 2.65).min(1.0);
    let way_in = In.at(part(t, 0.45, 0.95));
    let gone = Both.at(part(t, 2.25, 2.55));
    let tip = Vec2::new(
        f64::from(body.right()) + 34.0 * (1.0 - way_in) - 2.0 + 30.0 * gone,
        f64::from(body.top) + 30.0,
    );
    let at = Vec2::new(tip.x + 12.0, tip.y);
    let socket = Vec2::new(250.0, 212.0);
    plug(stage, at, Vec2::new(-1.0, 0.0), socket, size);
    // Click.
    if let Some(u) = life(t, 0.93, 0.35) {
        for k in 0..5 {
            let a = -1.4 + 0.7 * f64::from(k);
            let on = |r: f64| Vec2::new(tip.x + 4.0 + r * a.cos(), tip.y + r * a.sin());
            stage
                .brush
                .line(on(14.0 + 8.0 * u), on(20.0 + 14.0 * u), 4, GOLD);
        }
    }
    if jolt(t) > 0.5 {
        let flick = ((t * 11.0) as usize) % 2;
        let places = [
            (-34.0, 8.0, -1.0),
            (34.0, 4.0, 1.0),
            (-34.0, 32.0, -1.0),
            (32.0, 24.0, 1.0),
        ];
        for (i, (dx, dy, way)) in places.into_iter().enumerate() {
            if i % 2 == flick || i < 2 {
                let at = Vec2::new(head.x + dx, head.y + dy);
                zigzag(stage, at, way, 22.0 + 6.0 * chance(i + flick, 1));
            }
        }
    }
    // Hair on end.
    let hair = hold(t, 1.0, 2.6, 0.2);
    if hair > 0.05 {
        for i in 0..7 {
            let dx = -24.0 + 8.0 * i as f64;
            let long = hair * (10.0 + 7.0 * chance(i, (t * 12.0) as usize));
            let root = Vec2::new(head.x + dx, head.y + 2.0);
            let end = Vec2::new(root.x + dx * 0.25 * hair, root.y - long);
            stage.brush.line(root, end, 2, 0xE08A20);
        }
    }
    let size = pop(t, 1.15, 4.8).min(1.1);
    let cells = 1 + (3.0 * part(t, 1.45, 2.6)) as usize;
    let at = Vec2::new(head.x, head.y - 34.0 - 3.0 * bump(t, 2.6, 2.85));
    let color = if cells < 2 { ALARM } else { 0x3CC45A };
    battery(stage, at, size, cells, color);
    let f = flexes(t);
    if f > 0.3 {
        // Forearms up, with a muscle.
        let color = stage.palette.body & 0xFF_FFFF;
        let grown = part(f, 0.3, 1.0);
        for (side, sign) in [(0, -1.0), (1, 1.0)] {
            let palm = stage.palm(side);
            let elbow = Vec2::new(palm.x + sign * 3.0, palm.y);
            let fist = Vec2::new(elbow.x - sign * 2.0, elbow.y - 22.0 * grown);
            stage.brush.line(elbow, fist, 8, color);
            stage.brush.bar(fist.x - 6.0, fist.y - 6.0, 12, 10, color);
            let muscle = palm.x - sign * 8.0;
            stage.brush.disc(muscle, palm.y - 4.0, 7.0 * grown, color);
        }
    }
    for i in 0..8 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = head.x + side * (48.0 + 22.0 * chance(i, 2));
        let y = head.y - 16.0 + 48.0 * chance(i, 3);
        twinkle(stage, 2.65 + 0.24 * i as f64, 0.55, x, y);
    }
}

// -------------------------------------------------------------------- welcome

fn welcome(t: f64) -> Act {
    let mut act = act(t, 4.0);
    // Is it really? Rubs its eyes.
    let rubs = hold(t, 0.3, 1.0, 0.18);
    for (side, shift) in [(0, 0.0), (1, 3.0)] {
        act.over[side] += 17.0 * rubs;
        act.up[side] += rubs * (5.0 + 3.0 * (TAU * 4.0 * t + shift).sin());
    }
    act.look.y -= 3.0 * hold(t, 0.1, 1.4, 0.2);
    act.sq += 0.06 * hold(t, 1.0, 1.3, 0.1);
    act.open += 0.4 * hold(t, 1.0, 1.45, 0.08);
    // The big jump.
    act.sq -= 0.18 * bump(t, 1.28, 1.52);
    act.hop(&[(1.45, 2.05, 36.0)]);
    act.sq += 0.09 * bump(t, 1.48, 1.75);
    act.sq -= 0.16 * bump(t, 2.0, 2.25);
    let waves = hold(t, 1.4, 3.6, 0.3);
    let a = TAU * 2.4 * t;
    act.up[0] += waves * (28.0 + 9.0 * a.sin());
    act.up[1] += waves * (28.0 - 9.0 * a.sin());
    act.out[0] += waves * (3.0 + 3.0 * a.cos());
    act.out[1] += waves * (3.0 - 3.0 * a.cos());
    // And wags.
    let wags = hold(t, 2.15, 3.65, 0.25);
    act.lean += 0.11 * wags * (TAU * 2.8 * t).sin();
    act.hop(&[(2.55, 2.9, 9.0), (3.0, 3.35, 9.0)]);
    if (0.35..0.95).contains(&t) {
        act.mood = [Squeeze; 2];
    }
    if (1.5..3.7).contains(&t) {
        act.mood = [Happy; 2];
    }
    act
}

/// A tail, only for as long as it is this happy.
fn tail(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let size = pop(t, 1.7, 3.8).min(1.1);
    if size < 0.1 {
        return;
    }
    let body = stage.body;
    let color = stage.palette.shadow & 0xFF_FFFF;
    let root = Vec2::new(f64::from(body.right()) - 6.0, f64::from(body.bottom) - 8.0);
    let wag = (TAU * 3.4 * t).sin();
    let mut last = root;
    for k in 1..=9 {
        let u = f64::from(k) / 9.0;
        // Out of the side and curled up, with a light tip.
        let a = 0.1 + 0.55 * wag * u + 1.7 * u;
        let next = Vec2::new(last.x + 5.5 * size * a.cos(), last.y - 5.5 * size * a.sin());
        let tip = if k < 8 { color } else { WHITE };
        stage
            .brush
            .line(last, next, if k < 5 { 10 } else { 8 }, tip);
        last = next;
    }
    // Which way it swung.
    if wag.abs() < 0.7 {
        for a in [0.5_f64, 0.9, 1.3] {
            let (x, y) = (root.x + 50.0 * a.cos(), root.y - 44.0 * a.sin());
            stage.brush.bar(x, y, 4, 4, STEEL);
        }
    }
}

const HEART: [&str; 7] = [
    ".XX.XX.", "XLLXXXX", "XLXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X...",
];

fn welcome_props(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let head = stage.head();
    let bang = pop(t, 1.0, 1.55) * 1.4;
    stage.brush.bang(head.x, head.y - 8.0, bang, ALARM);
    if (0.3..1.0).contains(&t) {
        stage.arm(0);
        stage.arm(1);
    }
    let size = pop(t, 1.95, 3.75).min(1.2);
    if size > 0.1 {
        let beat = 1.0 + 0.18 * bump((t * 2.4).fract(), 0.0, 0.5);
        let colors = [(b'X', ALARM), (b'L', 0xFFB3C0)];
        let art = Art::new(&HEART, &colors).size(2.0 * size * beat, 2.0 * size * beat);
        stage.brush.art(head.x, head.y - 34.0, &art);
    }
    let colors = [(b'X', 0xF0718A), (b'L', 0xFFC4D0)];
    let little = Art::new(&HEART, &colors);
    for (from, side) in [(2.1, 1.0), (2.5, -1.0), (2.9, 1.0)] {
        if let Some(u) = life(t, from, 0.9) {
            let x = head.x + side * (28.0 + 14.0 * u);
            stage.brush.art(x, head.y - 24.0 - 24.0 * u, &little);
        }
    }
}
