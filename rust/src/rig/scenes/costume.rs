//! Scene 12, ghost costume: so good that it scares the one inside.
use super::cast::{Act, Mood, Tracks};
use super::doll::Doll;
use super::paint::{life, pop, ALARM};
use super::{Scene, Stage};
use crate::rig::draw::{px, Brush};
use crate::rig::keys::{sample, Ease, Key};
use crate::rig::Pose;
use crate::Vec2;

use Ease::{Both, In, Lin, Out, Over};
use Mood::{Dot, Happy, Squeeze};

pub(super) const SCENE: Scene = Scene {
    id: 12,
    pose,
    // From the inside: it turns the cloth until the holes are at the eyes.
    holds: |t| [(1.16..1.42).contains(&t); 2],
    behind,
    front,
    ..Scene::BARE
};

#[rustfmt::skip]
const ACT: Tracks = Tracks {
    end: 6.9,
    x: &[(0.18, 0.0, Both), (0.44, -40.0, Lin), (2.42, -40.0, Both), (2.86, 2.0, Lin),
        (3.3, 2.0, Both), (3.78, -62.0, Lin), (4.6, -62.0, Both), (5.12, 0.0, Lin),
        (5.7, 0.0, Both), (6.3, 0.0, Both)],
    sq: &[(0.38, 1.0, Both), (0.44, 0.86, Out), (0.6, 1.03, Both), (0.75, 1.0, Both),
        (1.14, 0.95, Both), (1.24, 1.04, Both), (1.5, 1.0, Both), (1.62, 0.82, Both),
        (1.7, 1.12, Out), (1.92, 1.0, Both), (1.96, 0.82, Out), (2.06, 1.12, Out),
        (2.24, 1.0, Both), (2.3, 0.86, Out), (2.42, 1.0, Both), (2.8, 1.04, Both),
        (3.2, 1.04, Both), (3.27, 0.74, In), (3.36, 1.26, Out), (3.74, 1.0, Both),
        (3.82, 0.72, Out), (4.0, 0.82, Both), (4.5, 0.84, Both), (4.66, 1.0, Both),
        (5.2, 1.0, Both), (5.34, 0.88, Both), (5.42, 1.06, Out), (5.6, 1.0, Both)],
    lean: &[(1.1, 0.0, Both), (1.24, -0.07, Both), (1.36, 0.07, Both), (1.5, 0.0, Both),
        (2.4, 0.0, Both), (2.46, 0.12, Both), (2.72, 0.1, Both), (2.8, -0.06, Out),
        (3.0, 0.0, Both), (3.28, 0.04, Both), (3.36, -0.25, Out), (3.78, 0.0, Both),
        (4.0, -0.1, Both), (4.5, -0.08, Both), (4.68, 0.08, Both), (5.08, 0.08, Both),
        (5.2, 0.05, Both), (5.5, 0.0, Both)],
    up: [
        &[(1.1, 0.0, Both), (1.24, 9.75, Both), (1.4, 0.0, Both), (1.6, 0.0, Both),
            (1.7, 24.75, Out), (2.24, 23.25, Both), (2.4, 0.0, Both), (3.26, 0.0, Both),
            (3.36, 30.75, Out), (3.7, 21.75, Both), (3.84, 5.25, Both), (4.5, 5.25, Both),
            (4.7, 0.0, Both)],
        &[(1.1, 0.0, Both), (1.24, 9.75, Both), (1.4, 0.0, Both), (1.6, 0.0, Both),
            (1.7, 24.75, Out), (2.24, 23.25, Both), (2.4, 0.0, Both), (2.94, 0.0, Both),
            (3.08, 20.25, Over), (3.26, 20.25, Both), (3.36, 30.75, Out), (3.7, 21.75, Both),
            (3.84, 5.25, Both), (4.5, 5.25, Both), (4.7, 0.0, Both), (5.2, 0.0, Both),
            (5.34, 15.75, Over), (5.46, 9.75, Both), (5.58, 15.75, Both), (5.72, 0.0, Both)],
    ],
    over: [
        &[(3.8, 0.0, Both), (3.94, 20.0, Both), (4.4, 20.0, Both), (4.6, 0.0, Both)],
        &[(3.8, 0.0, Both), (3.94, 20.0, Both), (4.3, 20.0, Both), (4.45, 6.0, Both),
            (4.6, 0.0, Both)],
    ],
    look: [
        &[(0.05, 0.0, Both), (0.15, 2.5, Both), (0.4, 0.0, Both), (1.5, 0.0, Both),
            (2.3, 0.0, Both), (2.42, 5.0, Both), (3.3, 5.0, Both), (3.8, 5.0, Both),
            (5.7, 5.0, Both), (6.0, 4.0, Both), (6.3, 0.0, Both)],
        &[(0.02, 0.0, Both), (0.12, -4.8, Both), (0.38, -4.0, Both), (0.45, 0.0, Both)],
    ],
    open: &[(1.5, 1.0, Both), (2.7, 1.0, Both), (2.78, 1.35, Out), (3.3, 1.35, Both),
        (3.8, 1.2, Both), (4.6, 1.0, Both), (5.12, 1.0, Both), (5.2, 1.2, Both), (5.4, 1.0, Both)],
    mood: &[(0.0, Dot, Dot), (3.32, Squeeze, Squeeze), (3.7, Dot, Dot),
        (3.86, Squeeze, Squeeze), (4.28, Squeeze, Dot), (4.56, Dot, Dot), (5.3, Happy, Happy),
        (5.72, Dot, Dot)],
    blinks: &[1.56, 2.92, 4.72, 6.5],
    ..Tracks::REST
};
#[rustfmt::skip]
const SHEET: &[Key] = &[(0.12, -190.0, Both), (0.42, 0.0, In)];
#[rustfmt::skip]
const HOLES: &[Key] = &[(0.42, -20.0, Both), (1.12, -20.0, Both), (1.24, -12.0, Out),
    (1.32, -14.0, Both), (1.46, 0.0, Over)];
#[rustfmt::skip]
const OFF: &[Key] = &[(3.3, 0.0, Both), (3.6, 92.0, Out), (3.9, 84.0, Both), (4.5, 0.0, Both),
    (6.06, 0.0, Both), (6.14, -3.0, Out), (6.42, 260.0, In)];
#[rustfmt::skip]
const EMPTY: &[Key] = &[(3.3, 1.0, Both), (3.6, 0.9, Both), (4.4, 0.55, Both), (4.56, 0.2, In),
    (6.1, 0.2, Both), (6.3, 0.5, Both)];
#[rustfmt::skip]
const GLASS: &[Key] = &[(0.02, -240.0, Both), (0.4, 0.0, In), (0.47, -5.0, Out),
    (0.54, 0.0, In), (6.1, 0.0, Both), (6.18, 4.0, Out), (6.42, -250.0, In)];
const WEARS: f64 = 0.42;
const JUMPS_OUT: f64 = 3.3;

const FLOOR: f64 = 216.0;
const MIRROR: f64 = 226.0;
/// Shade, fold and edge of the cloth.
const CLOTH: [u32; 3] = [0xE4EAF8, 0xBFCAE4, 0x93A3C8];
const DARK: u32 = 0x3A2A3A;
const WOOD: [u32; 4] = [0x9A6236, 0xD9A06A, 0xB97A45, 0x7A4A2C];

fn pose(t: f64) -> Pose {
    let mut act = Act::at(t, &ACT);
    act.steps(&[(0.16, 0.46), (2.4, 2.88), (4.58, 5.14)]);
    act.hop(&[
        (1.66, 1.92, 11.0),
        (2.0, 2.24, 11.0),
        (JUMPS_OUT, 3.78, 44.0),
        (5.36, 5.56, 7.0),
    ]);
    if act.lift > 2.0 {
        act.tuck = 1.0;
    }
    if (3.86..4.5).contains(&t) {
        act.shake = 1.1 * (t * 85.0).sin();
    }
    act.pose()
}

/// Everything about the cloth over a pet; `facing` -1 is the one in the mirror.
struct Sheet {
    x: f64,
    top: f64,
    half: i32,
    hem: f64,
    arms: [f64; 2],
    holes: f64,
    look: f64,
    /// 0 is a blink, 1 open, 2 wide.
    eyes: i32,
    t: f64,
}

impl Sheet {
    fn worn(stage: &Stage<'_, '_>, x: f64, facing: f64) -> Self {
        let (t, body, pose) = (stage.t, stage.body, stage.pose);
        let raised = |side: usize| (pose.hands[side].y / 22.0).clamp(0.0, 1.0);
        let lift = pose
            .feet
            .iter()
            .fold(f64::MAX, |low, foot| low.min(foot.y))
            .max(0.0);
        let sides = if facing > 0.0 { [0, 1] } else { [1, 0] };
        Self {
            x,
            top: f64::from(body.top),
            half: body.width / 2 + 2,
            hem: FLOOR - 4.0 - lift,
            arms: sides.map(raised),
            holes: sample(t, HOLES) * facing,
            look: pose.look.x / 5.0 * 0.8 * facing,
            eyes: match pose.open {
                open if open > 1.15 => 2,
                open if open > 0.3 => 1,
                _ => 0,
            },
            t,
        }
    }

    /// `clip` is the part of the canvas it shows in: left, right, bottom.
    fn draw(&self, b: &mut Brush<'_>, clip: (f64, f64, f64)) {
        let wide = f64::from(self.half);
        let mut bar = |x: f64, y: f64, w: i32, h: i32, rgb: u32| {
            let w = w.min(px(clip.1 - x));
            let h = h.min(px(clip.2 - y));
            if x >= clip.0 && w > 0 && h > 0 {
                b.bar(x, y, w, h, rgb);
            }
        };
        for i in (-self.half - 12..self.half + 12).step_by(2) {
            let u = f64::from((i + 1).abs());
            let raised = self.arms[usize::from(i > 0)];
            let slack = ((u - wide * 0.5) / (wide * 0.5 + 12.0)).max(0.0);
            let bump = Both.at(((u - wide * 0.62) / (wide * 0.3)).clamp(0.0, 1.0));
            let tip = ((u - wide - 6.0) / 6.0).clamp(0.0, 1.0);
            let top = self.top - 7.0 + 18.0 * slack * slack * (1.0 - raised) - 22.0 * raised * bump
                + 8.0 * raised * tip * tip;
            let wave = f64::from(i) * 0.42;
            let hem = self.hem - 3.0 + 3.0 * (wave + self.t * 3.0).sin() - 5.0 * raised * bump;
            let (top, hem) = (top.round(), hem.round());
            let fold = wave.sin() > 0.72 && u > wide * 0.25;
            let shade = if u > wide + 9.0 { 2 } else { usize::from(fold) };
            let x = self.x + f64::from(i);
            bar(x, top, 2, px(hem - top), CLOTH[shade]);
            bar(x, top, 2, 2, CLOTH[2]);
            bar(x, hem - 2.0, 2, 2, CLOTH[2]);
        }
        for side in [-1.0, 1.0] {
            let at = Vec2::new(self.x + side * 17.0 + self.holes, self.top + 15.0);
            let fits = self.holes.abs() < 4.0;
            for j in -4..4 {
                // A round hole; the body shows until it is in place.
                let k = f64::from(2 * j + 1);
                let half = 2.0 * ((64.0 - k * k).sqrt() / 2.0).round();
                let rgb = if fits { DARK } else { 0xD97757 };
                bar(at.x - half, at.y + f64::from(2 * j), px(2.0 * half), 2, rgb);
            }
            if fits && self.eyes > 0 {
                let x = at.x + 3.0 * self.look;
                let (up, high) = if self.eyes == 1 { (5.0, 10) } else { (6.0, 12) };
                bar(x - 3.0, at.y - up, 6, high, 0xFFFFFF);
                bar(x - 1.0, at.y - 2.0, 4, 6, 0x211A1C);
            }
        }
    }
}

fn mirror(stage: &mut Stage<'_, '_>) {
    let t = stage.t;
    let foot = FLOOR + sample(t, GLASS).min(0.0);
    if foot < 4.0 {
        return;
    }
    let (x, y) = (MIRROR - 38.0, foot - 100.0);
    let b = &mut *stage.brush;
    b.bar(x - 4.0, y - 4.0, 84, 102, WOOD[0]);
    b.bar(x - 4.0, y - 4.0, 84, 4, WOOD[1]);
    b.bar(x - 4.0, y - 4.0, 4, 102, WOOD[2]);
    for side in [-34.0, 34.0] {
        b.bar(MIRROR + side - 4.0, foot - 6.0, 8, 6, WOOD[3]);
    }
    b.bar(x, y, 76, 94, 0xCFE4F2);
    for k in [0.0, 8.0] {
        let from = Vec2::new(x + 8.0 + k, y + 26.0);
        b.line(from, Vec2::new(from.x + 22.0, from.y - 22.0), 4, 0xEAF5FB);
    }
    // The closer it stands, the further the double comes into the glass.
    let head = stage.head();
    let far = ((144.0 - head.x) / 14.0).clamp(0.0, 4.0);
    if !(0.6..6.1).contains(&t) || far > 3.2 {
        return;
    }
    let double = MIRROR + 29.0 * far;
    let clip = (x, x + 76.0, y + 94.0);
    if (WEARS..JUMPS_OUT).contains(&t) {
        Sheet::worn(stage, double, -1.0).draw(stage.brush, clip);
        return;
    }
    let pose = stage.pose;
    let up = pose.feet[0].y.min(pose.feet[3].y).max(0.0);
    let raised = |side: usize| (pose.hands[side].y / 16.0).clamp(0.0, 1.0);
    let doll = Doll {
        arms: [raised(1), raised(0)],
        look: Vec2::new(-pose.look.x, -pose.look.y),
        mood: if (3.3..3.7).contains(&t) {
            Squeeze
        } else if pose.eyes[0].happy > 0.5 {
            Happy
        } else {
            Dot
        },
        ..Doll::STANDING
    };
    // The double is a little taller than the pet at rest.
    let sq = 0.93 * pose.sq.clamp(0.8, 1.2);
    let palette = stage.palette;
    let colors = [
        palette.body,
        palette.shadow,
        palette.highlight,
        palette.eyes,
    ];
    let at = Vec2::new(double, FLOOR - 30.0 * sq - up);
    stage.brush.shape(at.x, at.y, 60.0, 0.0, |u, v| {
        let (x, y) = (at.x + u, at.y - v);
        let inside = x > clip.0 && x < clip.1 && y < clip.2 && y > clip.2 - 94.0;
        let cell = doll.cell(u, v / sq).filter(|_| inside)?;
        Some(colors[cell] & 0xFF_FFFF)
    });
}

/// Left behind in the air it comes down empty.
fn empty(b: &mut Brush<'_>, t: f64) {
    if !(JUMPS_OUT..6.42).contains(&t) {
        return;
    }
    let (off, full) = (sample(t, OFF).max(0.0), sample(t, EMPTY));
    let (x, high) = (142.0, 58.0 * full);
    let foot = FLOOR - off;
    for i in (-38..38).step_by(2) {
        let v = f64::from(i).abs() / 38.0;
        let flutter = if off > 4.0 {
            3.0 * (f64::from(i) * 0.4 + t * 9.0).sin() - 3.0
        } else {
            0.0
        };
        let hem = (foot + flutter).round();
        let crumple = if full < 0.4 {
            3.0 * (f64::from(i) * 0.3).sin()
        } else {
            0.0
        };
        let top = (hem - high * (1.0 - v.powi(3)) - 3.0 - crumple).round();
        let x = x + f64::from(i) * (1.0 + 0.25 * (1.0 - full));
        let long = px(hem - top);
        if long > 0 {
            let fold = usize::from((f64::from(i) * 0.42).sin() > 0.7);
            b.bar(x, top, 4, long, CLOTH[fold]);
            b.bar(x, top, 4, 2, CLOTH[2]);
        }
    }
    if full > 0.5 && t < 5.0 {
        for side in [-15.0, 15.0] {
            b.disc(x + side, foot - high * 0.62, 6.0 * full, DARK);
        }
    }
}

fn behind(stage: &mut Stage<'_, '_>) {
    mirror(stage);
    if stage.t >= 4.5 {
        empty(stage.brush, stage.t);
    }
}

fn front(stage: &mut Stage<'_, '_>) {
    let (t, head) = (stage.t, stage.head());
    if (0.12..WEARS).contains(&t) {
        // Falls from above, still in a heap.
        let y = sample(t, SHEET);
        for i in (0..76).step_by(2) {
            let u = f64::from(i);
            let top = 154.0 + y + 8.0 * (u * 0.15 + t * 20.0).sin();
            let long = px(40.0 + 10.0 * (u * 0.1 + 1.0).sin());
            let long = long.min(px(FLOOR - top) - 2);
            if long > 0 {
                let fold = usize::from(i % 14 < 3);
                stage
                    .brush
                    .bar(head.x - 38.0 + u, top, 2, long, CLOTH[fold]);
            }
        }
    }
    if (WEARS..JUMPS_OUT).contains(&t) {
        let everywhere = (0.0, 280.0, FLOOR);
        Sheet::worn(stage, head.x, 1.0).draw(stage.brush, everywhere);
    }
    let b = &mut *stage.brush;
    if t < 4.5 {
        empty(b, t);
    }
    b.kick(MIRROR, FLOOR, (t - 0.4) / 0.35, 42.0, 6);
    b.kick(head.x, FLOOR, (t - 3.78) / 0.35, 50.0, 7);
    if (1.66..1.8).contains(&t) || (2.0..2.14).contains(&t) {
        for side in [-1.0, 1.0] {
            for k in [0.0, 1.0] {
                let from = Vec2::new(head.x + side * 50.0, head.y - 6.0 + 12.0 * k);
                let to = Vec2::new(head.x + side * 60.0, head.y - 11.0 + 15.0 * k);
                b.line(from, to, 2, 0xF2A93B);
            }
        }
    }
    let size = pop(t, 3.28, 3.7);
    for side in [-6.0, 6.0] {
        b.bang(head.x + side, head.y - 8.0, size, ALARM);
    }
    for i in 0..3 {
        if let Some(u) = life(t, 3.9 + 0.2 * f64::from(i), 0.4) {
            let x = head.x + if i % 2 == 1 { 36.0 } else { -36.0 };
            b.drop(x, head.y + 4.0 + 24.0 * u * u - 8.0 * u);
        }
    }
}
