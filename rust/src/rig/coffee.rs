//! Scene 1, strong coffee: half asleep, catches a mug, sips, wide awake.
//!
//! The acting is a keyframe table; nothing here keeps state, so the Gallery can
//! scrub it. The first and the last key of every track are the neutral pose.
use super::draw::{hand, px, Body, Brush};
use super::keys::{part, sample, Ease, Key};
use super::scenes::{Scene, Stage};
use super::Pose;
use crate::palette::Palette;
use crate::Vec2;

use Ease::{Both, In, Out, Over};

pub(super) const SCENE: Scene = Scene {
    id: 1,
    pose,
    hides: |t| {
        let props = props(t);
        [props.carries(0), props.carries(1)]
    },
    holds: |t| {
        let mouth = props(t).carries(1);
        [false, !mouth && ((0.45..TOSS).contains(&t))]
    },
    front: draw,
    loose: |body, pose, t| {
        let p = props(t);
        (p.shown > 0.0 && p.fly < 150.0).then(|| place(body, pose, &p))
    },
    fallen,
    ..Scene::BARE
};

/// The mug lands in the hand at this moment.
const CATCH: f64 = 0.40;
const TOSS: f64 = 2.93;

const SQ: &[Key] = &[
    (0.0, 1.0, Both),
    (0.30, 0.955, Both),
    (CATCH, 0.965, Both),
    (0.46, 0.87, Out),
    (0.60, 0.97, Both),
    // The head sinks, then jerks up again.
    (0.93, 0.89, Both),
    (1.02, 1.05, Out),
    (1.16, 0.98, Both),
    (1.42, 1.02, Both),
    // Three gulps.
    (1.52, 0.97, Both),
    (1.62, 1.035, Both),
    (1.72, 0.97, Both),
    (1.82, 1.04, Both),
    (1.92, 0.975, Both),
    (2.06, 0.93, Both),
    // It works.
    (2.16, 0.84, Both),
    (2.25, 1.17, Out),
    (2.42, 1.03, Both),
    (2.55, 1.08, Both),
    (2.60, 0.82, Out),
    (2.74, 1.06, Both),
    (2.84, 0.99, Both),
    (2.91, 0.93, Both),
    (3.01, 1.06, Out),
    (3.20, 0.985, Both),
    (3.34, 1.0, Both),
];
const LEAN: &[Key] = &[
    (0.0, 0.0, Both),
    (0.30, 0.03, Both),
    (0.46, 0.055, Out),
    (0.62, 0.025, Both),
    (0.93, 0.075, Both),
    (1.02, -0.03, Out),
    (1.18, 0.0, Both),
    (1.45, -0.075, Both),
    (1.92, -0.095, Both),
    (2.12, 0.03, Both),
    (2.30, 0.0, Both),
    (3.40, 0.0, Both),
];
/// Hop height of the whole pet.
const HOP: &[Key] = &[
    (0.0, 0.0, Both),
    (2.18, 0.0, Both),
    (2.38, 13.0, Out),
    (2.58, 0.0, In),
    (3.40, 0.0, Both),
];
const LEFT_X: &[Key] = &[
    (0.0, 0.0, Both),
    (2.18, 0.0, Both),
    (2.32, 3.0, Out),
    (2.60, 2.0, Both),
    (2.90, 0.0, Both),
];
const LEFT_Y: &[Key] = &[
    (0.0, 0.0, Both),
    (0.32, -3.0, Both),
    (0.46, -5.0, Out),
    (0.62, -3.0, Both),
    (0.93, -5.0, Both),
    (1.02, 2.0, Out),
    (1.20, 0.0, Both),
    (2.10, -2.0, Both),
    (2.18, -5.0, Both),
    (2.34, 21.0, Over),
    (2.52, 23.0, Both),
    (2.66, 11.0, Both),
    (2.76, 15.0, Both),
    (2.86, 11.0, Both),
    (3.10, -2.0, Both),
    (3.30, 0.0, Both),
];
const RIGHT_X: &[Key] = &[
    (0.0, 0.0, Both),
    (0.26, 3.0, Both),
    (0.60, 2.0, Both),
    (2.90, 2.0, Both),
    (3.20, 0.0, Both),
];
const RIGHT_Y: &[Key] = &[
    (0.0, 0.0, Both),
    // Reaches for the mug and gives way under it.
    (0.30, 6.0, Both),
    (CATCH, 6.0, Both),
    (0.47, -3.0, Out),
    (0.62, 2.0, Both),
    (0.93, -2.0, Both),
    (1.02, 4.0, Out),
    (1.18, 2.0, Both),
    (2.18, -1.0, Both),
    (2.36, 13.0, Over),
    (2.54, 14.0, Both),
    (2.64, 1.0, Out),
    (2.80, 4.0, Both),
    (2.88, -3.0, Both),
    (2.98, 15.0, Out),
    (3.12, 6.0, Both),
    (3.32, 0.0, Both),
];
const LOOK_X: &[Key] = &[
    (0.0, 0.0, Both),
    (0.14, 0.0, Both),
    (0.24, 4.0, Out),
    (1.20, 4.0, Both),
    (1.34, 0.0, Both),
    (2.72, 0.0, Both),
    (2.84, 3.0, Out),
    (3.10, 3.0, Both),
    (3.28, 0.0, Both),
];
const LOOK_Y: &[Key] = &[
    (0.0, 0.0, Both),
    (0.14, 0.0, Both),
    (0.22, -4.0, Out),
    (CATCH, 2.0, In),
    (1.20, 3.0, Both),
    (1.34, 0.0, Both),
    (2.20, 0.0, Both),
    (2.30, -2.0, Out),
    (2.62, 0.0, Both),
    (2.90, 1.0, Both),
    (3.02, -4.0, Out),
    (3.28, 0.0, Both),
];
const OPEN: &[Key] = &[
    (0.0, 1.0, Both),
    (0.12, 0.55, Both),
    (CATCH, 0.65, Both),
    (0.47, 0.35, Out),
    (0.62, 0.55, Both),
    (0.84, 0.2, Both),
    (0.96, 0.0, Both),
    (1.02, 1.1, Out),
    (1.16, 0.6, Both),
    (1.36, 0.45, Both),
    (1.44, 0.0, Both),
    (2.06, 0.0, Both),
    (2.17, 0.4, In),
    (2.24, 1.35, Out),
    (2.58, 1.35, Both),
    (2.86, 1.1, Both),
    (3.28, 1.0, Both),
];
/// The mug's way from the hand at the side to the mouth.
const SIP: &[Key] = &[
    (0.0, 0.0, Both),
    (1.14, 0.0, Both),
    (1.40, 1.0, Both),
    (1.94, 1.0, Both),
    (2.14, 0.0, Both),
];
const TILT: &[Key] = &[
    (0.0, 0.0, Both),
    (1.36, 0.0, Both),
    (1.52, -0.07, Both),
    (1.92, -0.15, Both),
    (2.04, 0.0, Both),
];
/// Height of the mug over its place: thrown in from above, thrown out again.
const FLY: &[Key] = &[
    (0.0, HIGH, Both),
    (0.04, HIGH, Both),
    (CATCH, 0.0, In),
    (TOSS, 0.0, Both),
    (3.26, HIGH, Out),
];
/// Over the edge of the canvas.
const HIGH: f64 = 190.0;

fn pose(t: f64) -> Pose {
    let mut pose = Pose::NEUTRAL;
    let hop = sample(t, HOP);
    pose.sq = sample(t, SQ);
    // The legs take part of every compression.
    pose.y = hop + (pose.sq - 1.0).min(0.0) * 26.0;
    pose.lean = sample(t, LEAN);
    pose.x = pose.lean * 22.0;
    // Too much energy for standing still.
    let buzz = sample(
        t,
        &[(2.60, 0.0, Both), (2.68, 1.0, Both), (2.88, 0.0, Both)],
    );
    pose.x += 1.6 * buzz * (t * 75.0).sin();
    let tuck = (hop / 13.0).clamp(0.0, 1.0);
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        *foot = Vec2::new(
            [-4.0, -1.0, 1.0, 4.0][i] * tuck,
            hop + [3.0, 0.0, 1.5, 0.0][i] * tuck,
        );
    }
    pose.hands = [
        Vec2::new(sample(t, LEFT_X), sample(t, LEFT_Y)),
        Vec2::new(sample(t, RIGHT_X), sample(t, RIGHT_Y)),
    ];
    pose.look = Vec2::new(sample(t, LOOK_X), sample(t, LOOK_Y));
    pose.open = sample(t, OPEN);
    pose.eyes_both(|eye| eye.happy = f64::from((2.62..2.90).contains(&t)));
    pose.cheeks = sample(
        t,
        &[
            (2.05, 0.0, Both),
            (2.35, 1.0, Both),
            (2.95, 1.0, Both),
            (3.30, 0.0, Both),
        ],
    );
    pose
}

struct Props {
    t: f64,
    sip: f64,
    tilt: f64,
    fly: f64,
    shown: f64,
}

impl Props {
    /// Whether this arm reaches to the mug at the mouth.
    fn carries(&self, side: usize) -> bool {
        self.shown > 0.0 && self.sip > [0.7, 0.12][side]
    }
}

fn props(t: f64) -> Props {
    Props {
        t,
        sip: sample(t, SIP),
        tilt: sample(t, TILT),
        fly: sample(t, FLY),
        shown: f64::from((0.04..3.26).contains(&t)),
    }
}

const MUG: [&str; 8] = [
    "DBBBBBBD...",
    "DDDDDDDDDD.",
    "DHDDDDDD.DD",
    "DHDWWWDD.DD",
    "DHDWWWDD.DD",
    "DHDDDDDDDD.",
    "DDDDDDDD...",
    ".DDDDDD....",
];

fn faded(rgb: u32, alpha: f64) -> u32 {
    ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb
}

fn glaze(alpha: f64) -> [(u8, u32); 4] {
    [
        (b'D', faded(0x35506B, alpha)),
        (b'H', faded(0x6F93B3, alpha)),
        (b'B', faded(0x4A2A1B, alpha)),
        (b'W', faded(0xF6F1E7, alpha)),
    ]
}

/// Top left corner of the mug.
fn place(body: &Body, pose: &Pose, p: &Props) -> (i32, i32) {
    let (hx, hy, hw) = hand(body, pose, 1);
    let mix = |a: i32, b: i32| f64::from(a) + f64::from(b - a) * p.sip;
    // In an arc: under the eye, not over it.
    let arc = 12.0 * (std::f64::consts::PI * p.sip).sin().max(0.0).sqrt();
    (
        px(mix(hx + hw - 5, body.center - 9)),
        px(mix(hy - 5, body.top + px(17.0 * body.sq)) + arc - 18.0 * p.tilt - p.fly),
    )
}

/// The mug without a hand, upright or lying with its mouth forward.
fn fallen(b: &mut Brush<'_>, (x, y): (i32, i32), tipped: bool, alpha: f64) {
    let ink = glaze(alpha);
    if !tipped {
        b.sprite((x, y), &MUG, &ink, 0.0);
        return;
    }
    for (row, line) in MUG.iter().enumerate() {
        for (column, key) in line.bytes().enumerate() {
            if let Some(&(_, color)) = ink.iter().find(|(k, _)| *k == key) {
                let (row, column) = (row as i32, column as i32);
                // A quarter turn; the handle points up.
                b.rect(x + 2 * (7 - row), y + 2 * (column - 3), 2, 2, color);
            }
        }
    }
}

/// The arms while they bring the mug to the mouth, outlined like every arm
/// laid over the body.
fn carry(b: &mut Brush<'_>, body: &Body, palette: &Palette, p: &Props, x: i32, y: i32) {
    let line = y + 5;
    let elbow = px(6.0 * part(p.sip, 0.3, 0.7));
    let mut arm = |from: i32, to: i32, tip: i32| {
        b.rect(from, line, to - from, 10, palette.body);
        if p.sip > 0.4 {
            b.rect(from, line + 10, to - from, 2, palette.shadow);
            b.rect(tip, line, 2, 12, palette.shadow);
        }
    };
    if p.carries(1) {
        // The hand goes round the mug to its handle.
        let palm = x + px(22.0 * part(p.sip, 0.12, 0.6));
        let (from, right) = ((palm - 5).min(body.right() - 1), body.right());
        arm(from, (palm + 5).max(right + elbow), from - 2);
    }
    if p.carries(0) {
        // The other one comes to help.
        let reach = part(p.sip, 0.7, 1.0);
        let palm = body.left + px(f64::from(x - body.left) * reach);
        arm(body.left - elbow, palm, palm);
    }
}

fn draw(stage: &mut Stage<'_, '_>) {
    let Stage {
        brush: b,
        body,
        pose,
        palette,
        ..
    } = stage;
    let p = props(stage.t);
    if p.shown <= 0.0 {
        return;
    }
    let (x, y) = place(body, pose, &p);
    // While it is at the side the mug lies over the hand, then under it.
    let laid = p.sip > 0.4;
    if !laid {
        carry(b, body, palette, &p, x, y);
    }
    b.sprite((x, y), &MUG, &glaze(p.shown), p.tilt);
    if laid {
        carry(b, body, palette, &p, x, y);
    }
    // Steam only while the mug is calm.
    let hot = p.shown * (1.0 - p.sip * 2.0).max(0.0) * (1.0 - p.fly / 12.0).max(0.0);
    if hot > 0.05 {
        for i in 0..3 {
            let rise = (p.t * 0.9 + f64::from(i) / 3.0).fract();
            let drift = px((rise * 7.0 + f64::from(i)).sin() * 1.5) * 2;
            let h = if rise < 0.6 { 6 } else { 4 };
            b.rect(
                x + 3 + 4 * i + drift,
                y - 6 - px(rise * 9.0) * 2,
                2,
                h,
                faded(0xB9B2A8, 0.85 * hot * (1.0 - rise)),
            );
        }
    }
    // The jolt.
    let jolt = (p.t - 2.22) / 0.30;
    if (0.0..1.0).contains(&jolt) {
        let far = px(6.0 + 14.0 * (1.0 - (1.0 - jolt) * (1.0 - jolt)));
        let long = px(10.0 * (1.0 - jolt)).max(3);
        let color = faded(0xF2BC4B, 1.4 - jolt);
        let (top, center) = (body.top - far, body.center);
        b.rect(center - 2, top - long, 4, long, color);
        for side in [-1, 1] {
            for n in 0..long / 3 + 1 {
                let dx = side * (22 + far / 2 + 3 * n);
                b.rect(center + dx - 2, top + 3 - 3 * n, 4, 4, color);
            }
        }
    }
}
