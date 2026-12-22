//! Individually authored small-prop scenes.
use super::{alpha, cell, Frame};
use crate::{render::Canvas, Vec2};

const IDS: [usize; 23] = [
    1, 3, 5, 6, 11, 16, 18, 20, 23, 30, 36, 37, 38, 40, 42, 45, 54, 59, 61, 64, 67, 72, 73,
];
type Track = [(f64, f64); 8];
const REST_L: (f64, f64) = (-8.0, -8.0);
const REST_R: (f64, f64) = (6.0, -8.0);

// Stage zero and seven are genuinely neutral. All seven boundaries belong to
// this particular scene, including the lengths of its main holds and recovery.
fn boundaries(id: usize) -> [f64; 7] {
    match id {
        1 => [0.06, 0.18, 0.34, 0.44, 0.50, 0.73, 0.92],
        3 => [0.08, 0.20, 0.32, 0.44, 0.61, 0.78, 0.93],
        5 => [0.07, 0.20, 0.35, 0.51, 0.68, 0.86, 0.95],
        6 => [0.09, 0.21, 0.33, 0.47, 0.61, 0.76, 0.94],
        16 => [0.07, 0.22, 0.35, 0.49, 0.63, 0.78, 0.94],
        18 => [0.05, 0.17, 0.29, 0.42, 0.64, 0.80, 0.94],
        20 => [0.08, 0.19, 0.33, 0.48, 0.65, 0.81, 0.95],
        23 => [0.07, 0.17, 0.29, 0.45, 0.60, 0.79, 0.94],
        30 => [0.08, 0.21, 0.34, 0.46, 0.60, 0.76, 0.92],
        36 => [0.07, 0.20, 0.34, 0.47, 0.62, 0.79, 0.94],
        37 => [0.08, 0.17, 0.31, 0.44, 0.57, 0.76, 0.95],
        38 => [0.09, 0.21, 0.34, 0.47, 0.62, 0.78, 0.94],
        40 => [0.05, 0.18, 0.31, 0.47, 0.66, 0.81, 0.94],
        42 => [0.07, 0.18, 0.30, 0.45, 0.63, 0.80, 0.93],
        54 => [0.07, 0.20, 0.34, 0.48, 0.67, 0.83, 0.94],
        59 => [0.06, 0.18, 0.32, 0.46, 0.60, 0.77, 0.93],
        61 => [0.04, 0.16, 0.28, 0.46, 0.68, 0.83, 0.95],
        64 => [0.07, 0.20, 0.33, 0.45, 0.59, 0.78, 0.94],
        67 => [0.08, 0.20, 0.33, 0.44, 0.63, 0.79, 0.94],
        _ => [0.07, 0.20, 0.34, 0.48, 0.62, 0.77, 0.93],
    }
}
fn page_turn(fraction: f64) -> f64 {
    // Signed projected width crossing the fixed spine at a single edge-on pose.
    let beat = (((fraction - 0.34) / 0.33) * 9.).floor().clamp(0., 8.) as usize;
    [7., 5., 3., 1., 0., -1., -3., -5., -7.][beat]
}

pub(super) fn cue(id: usize, t: f64, d: f64) -> usize {
    boundaries(id).iter().filter(|&&cut| t >= cut * d).count()
}

fn tracks(id: usize) -> (Track, Track) {
    let l = [REST_L; 8];
    let r = [REST_R; 8];
    match id {
        1 => (
            l,
            [
                REST_R,
                (8., -5.),
                (6., -7.),
                (1., -7.),
                (0., -6.),
                (5., -7.),
                (7., -5.),
                REST_R,
            ],
        ),
        3 => (
            [
                REST_L,
                (-9., -10.),
                (-9., -14.),
                (-9., -14.),
                (-9., -14.),
                (-9., -14.),
                (-9., -10.),
                REST_L,
            ],
            [
                REST_R,
                (7., -9.),
                (8., -11.),
                (8., -14.),
                (8., -14.),
                (8., -14.),
                (7., -9.),
                REST_R,
            ],
        ),
        5 => (
            [
                REST_L,
                (-6., -9.),
                (-5., -10.),
                (-5., -8.),
                (-5., -8.),
                (-7., -7.),
                (-9., -10.),
                REST_L,
            ],
            [
                REST_R,
                (5., -8.),
                (3., -9.),
                (4., -8.),
                (4., -8.),
                (5., -7.),
                (7., -10.),
                REST_R,
            ],
        ),
        6 => (
            [
                REST_L,
                (-7., -6.),
                (-7., -7.),
                (-6., -8.),
                (-9., -6.),
                (-7., -8.),
                (-7., -7.),
                REST_L,
            ],
            [
                REST_R,
                (8., -6.),
                (9., -8.),
                (11., -10.),
                (10., -9.),
                (10., -10.),
                (8., -7.),
                REST_R,
            ],
        ),
        16 => (
            [
                REST_L,
                (-6., -8.),
                (-4., -11.),
                (-4., -15.),
                (-4., -15.),
                (-4., -13.),
                (-6., -9.),
                REST_L,
            ],
            [
                REST_R,
                (4., -8.),
                (2., -11.),
                (2., -15.),
                (2., -15.),
                (2., -13.),
                (4., -9.),
                REST_R,
            ],
        ),
        18 => (
            l,
            [
                REST_R,
                (8., -8.),
                (8., -12.),
                (8., -12.),
                (8., -12.),
                (8., -12.),
                (8., -8.),
                REST_R,
            ],
        ),
        20 => (
            [
                REST_L,
                (-7., -9.),
                (-6., -12.),
                (-5., -8.),
                (-4., -7.),
                (-4., -6.),
                (-6., -8.),
                REST_L,
            ],
            [
                REST_R,
                (7., -9.),
                (4., -12.),
                (3., -8.),
                (2., -7.),
                (2., -6.),
                (4., -8.),
                REST_R,
            ],
        ),
        23 => (
            [
                REST_L,
                (-8., -9.),
                (-8., -9.),
                (-7., -9.),
                (-6., -9.),
                (-6., -9.),
                (-7., -8.),
                REST_L,
            ],
            [
                REST_R,
                (6., -8.),
                (6., -7.),
                (6., -9.),
                (4., -10.),
                (0., -9.),
                (4., -6.),
                REST_R,
            ],
        ),
        36 => (
            [
                REST_L,
                (-7., -7.),
                (4., -7.),
                (-3., -6.),
                (-6., -6.),
                (-1., -7.),
                (4., -7.),
                REST_L,
            ],
            [
                REST_R,
                (9., -7.),
                (8., -7.),
                (6., -6.),
                (6., -6.),
                (8., -7.),
                (8., -7.),
                REST_R,
            ],
        ),
        37 => (
            [
                REST_L,
                (-9., -5.),
                (-10., -8.),
                (-12., -10.),
                (-8., -13.),
                (-12., -11.),
                (-9., -7.),
                REST_L,
            ],
            [
                REST_R,
                (5., -8.),
                (5., -7.),
                (5., -8.),
                (2., -5.),
                (6., -8.),
                (7., -9.),
                REST_R,
            ],
        ),
        38 => (
            [
                REST_L,
                (-7., -7.),
                (-6., -7.),
                (8., -6.),
                (4., -8.),
                (2., -7.),
                (-7., -7.),
                REST_L,
            ],
            [
                REST_R,
                (9., -7.),
                (10., -9.),
                (9., -8.),
                (8., -13.),
                (10., -11.),
                (8., -8.),
                REST_R,
            ],
        ),
        54 => (
            [
                REST_L,
                (-7., -8.),
                (-3., -7.),
                (6., -9.),
                (9., -10.),
                (3., -7.),
                (-4., -8.),
                REST_L,
            ],
            [
                REST_R,
                (8., -7.),
                (8., -9.),
                (8., -10.),
                (8., -10.),
                (8., -9.),
                (8., -7.),
                REST_R,
            ],
        ),
        59 => (
            [
                REST_L,
                (-6., -8.),
                (3., -12.),
                (8., -12.),
                (8., -12.),
                (3., -12.),
                (-6., -8.),
                REST_L,
            ],
            [
                REST_R,
                (9., -7.),
                (9., -10.),
                (9., -10.),
                (9., -10.),
                (9., -9.),
                (9., -7.),
                REST_R,
            ],
        ),
        61 => (
            [
                REST_L,
                (-6., -8.),
                (-4., -9.),
                (-3., -9.),
                (-3., -9.),
                (-4., -9.),
                (-6., -8.),
                REST_L,
            ],
            [
                REST_R,
                (4., -8.),
                (2., -9.),
                (1., -9.),
                (1., -9.),
                (2., -9.),
                (4., -8.),
                REST_R,
            ],
        ),
        64 => (
            [
                REST_L,
                (-9., -9.),
                (-9., -13.),
                (-9., -13.),
                (-9., -13.),
                (-9., -13.),
                (-9., -9.),
                REST_L,
            ],
            r,
        ),
        67 => (
            [
                REST_L,
                (-7., -7.),
                (-7., -8.),
                (-8., -8.),
                (-8., -10.),
                (-8., -9.),
                (-7., -7.),
                REST_L,
            ],
            [
                REST_R,
                (4., -8.),
                (2., -10.),
                (5., -12.),
                (7., -14.),
                (7., -10.),
                (6., -8.),
                REST_R,
            ],
        ),
        _ => (l, r),
    }
}

pub(crate) fn frame(id: usize, t: f64, duration: f64) -> Option<Frame> {
    if IDS.contains(&id) && super::wave41::owns(id) {
        return Some(super::wave41::frame(id, t, duration));
    }
    if id == 30 {
        return Some(super::advanced::gallery_31_35::frame(id, t, duration));
    }
    if matches!(id, 16 | 18) {
        return super::restaged::frame(id, t, duration);
    }
    if matches!(id, 61 | 64) {
        return Some(super::gallery_61_65::frame(id, t, duration));
    }
    if !IDS.contains(&id) {
        return None;
    }
    if id == 11 {
        return Some(super::revised::frame(id, t, duration));
    }
    if super::wave71::owns(id) {
        return Some(super::wave71::frame(id, t, duration));
    }
    let mut f = Frame::neutral();
    if id == 45 {
        return super::gallery_46_50::frame(id, t, duration);
    }
    if t <= 0. || t >= duration || duration <= 0. {
        return Some(f);
    }
    let s = cue(id, t, duration);
    let (l, r) = tracks(id);
    f.body.hands = [Vec2::new(l[s].0, l[s].1), Vec2::new(r[s].0, r[s].1)];
    if s > 0 && s < 7 {
        // Pose ticks until the next stage, including this sample.
        let remaining = || ((boundaries(id)[s] * duration - t) * 12.).ceil() as usize;
        // Hearts must clear the forehead in preparation and recovery too,
        // rather than becoming a pair of partially hidden pink protrusions.
        let hand_raise = match id {
            16 => 2.,
            45 => 3.,
            _ => 0.,
        };
        for palm in &mut f.body.hands {
            palm.y -= hand_raise;
        }
        match id {
            1 => {
                // Lift the cup toward the face, dip once to sip, then
                // withdraw before dropping the wrist back to rest.
                f.gaze = Vec2::new(1., f64::from(s == 4));
                if s == 3 {
                    f.body.body_x = -1.;
                } else if s == 4 {
                    f.body.bob = 1.;
                }
            }
            5 => {
                // Rub one eye, sink onto all paws, breathe once and stretch.
                f.body.bob = [0., 1., 2., 3., 2., 1., -1., 0.][s];
                f.gaze.y = if s <= 4 { 1. } else { 0. };
                if s == 5 && cue(id, t + 1. / 12., duration) > s {
                    for palm in &mut f.body.hands {
                        palm.y = -8. - f.body.bob;
                    }
                }
            }
            6 => {
                // Lead with the loaded wrist; recoil is carried by the body,
                // keeping the shield with the hand instead of on its own track.
                f.body.body_x = [0., -1., 0., 1., -1., 0., 0., 0.][s];
                f.body.bob = [0., 1., 0., 0., 1., 0., 1., 0.][s];
                f.gaze = Vec2::new(1., if s < 3 { 1. } else { 0. });
            }
            3 if s == 4 => f.body.bob = -1.,
            72 if s == 4 => {
                f.body.bob = -1.;
                f.gaze.y = -1.;
            }
            16 | 42 | 72 => {
                f.gaze = Vec2::new(0., -1.);
            }
            18 => {
                f.gaze = Vec2::new(1., -1.);
            }
            20 => {
                // Flinch before raising the halves, then tuck them in.
                f.body.bob = [0., 1., -1., 0., 0., 1., 0., 0.][s];
                f.gaze = Vec2::new([0., 0., -1., 1., 0., 0., 1., 0.][s], 1.);
                if matches!(s, 1 | 2) && cue(id, t + 1. / 12., duration) > s {
                    for palm in &mut f.body.hands {
                        palm.y = -10. - f.body.bob;
                    }
                }
            }
            23 => {
                // A little shudder precedes one deliberate wipe.
                f.body.bob = [0., 1., 2., 1., 0., 1., 0., 0.][s];
                f.body.body_x = [0., 0., -1., 0., 1., 0., 0., 0.][s];
                f.gaze = Vec2::new(1., 1.);
                if s == 4 && cue(id, t + 1. / 12., duration) > s {
                    f.body.hands[1] = Vec2::new(3. - f.body.body_x, -9.);
                }
            }
            30 => {
                f.gaze = Vec2::new(-1., -1.);
            }
            36 => {
                // Follow the unrolling rod down to the text instead of
                // holding a permanent upright placard.
                f.body.bob = [0., 1., 0., 1., 1., 0., 1., 0.][s];
                f.gaze = Vec2::new(if s == 4 { -1. } else { 1. }, 1.);
                // Reach the roller, guide the sheet, then let go before rest.
                match (s, remaining()) {
                    (1, 2) => f.body.hands[0].x = -3.,
                    (1, 1) => f.body.hands[0].x = 1.,
                    (2, 1) => f.body.hands[0].x = 0.,
                    (4, 1) => f.body.hands[0].x = -3.,
                    (5, 1) => f.body.hands[0].x = 2.,
                    (6, 2) => f.body.hands[0].x = 0.,
                    (6, 1) => f.body.hands[0].x = -4.,
                    _ => {}
                }
            }
            37 => {
                if cue(id, t + 1. / 12., duration) > s {
                    let wrist = &mut f.body.hands[0];
                    match s {
                        3 => *wrist = Vec2::new(-10., -12.),
                        4 => *wrist = Vec2::new(-11., -12.),
                        5 => *wrist = Vec2::new(-10., -9.),
                        _ => {}
                    }
                }
                f.body.body_x = if s == 3 || s == 5 { -1. } else { 0. };
                f.body.bob = if s == 1 || s == 6 { 1. } else { 0. };
                f.gaze = Vec2::new(-1., if s < 3 { 1. } else { -1. });
            }
            38 => {
                f.body.bob = [0., 1., 0., 0., -1., 0., 1., 0.][s];
                f.body.body_x = if s == 5 { -1. } else { 0. };
                f.gaze = Vec2::new(1., if s == 3 || s == 4 { -1. } else { 1. });
                // Only the tapping hand crosses the torso.
                match (s, remaining()) {
                    (2, 3) => f.body.hands[0].x = -2.,
                    (2, 2) => f.body.hands[0].x = 2.,
                    (2, 1) => f.body.hands[0].x = 5.,
                    (5, 1) => f.body.hands[0].x = -3. - f.body.body_x,
                    _ => {}
                }
            }
            54 => {
                // Follow the lines down the sheet; glancing up is the result,
                // not a head snap in the middle of the page movement.
                f.body.bob = [0., 1., 1., 0., 0., 1., 1., 0.][s];
                f.gaze = Vec2::new(2., [0., 1., 2., 1., 0., 1., 0., 0.][s]);
                // Move the page finger independently of the spine.
                match (s, remaining()) {
                    (2, 2) | (5, 1) => f.body.hands[0].x = 0.,
                    (2, 1) => f.body.hands[0].x = 3.,
                    (4, 1) => f.body.hands[0].x = 6.,
                    _ => {}
                }
            }
            45 => {
                f.gaze = Vec2::new(0., -1.);
                if s == 4 {
                    f.body.bob = -1.;
                }
            }
            59 => {
                f.gaze = Vec2::new(1., 0.);
                if s == 5 {
                    f.body.body_x = -1.;
                }
            }
            61 => {
                if (2..=5).contains(&s) {
                    f.body.bob = 2.;
                }
                f.gaze = Vec2::new(0., 1.);
            }
            64 => {
                f.gaze = Vec2::new(-1., -1.);
            }
            67 => {
                if s == 5 && cue(id, t - 1. / 12., duration) == 4 {
                    f.body.hands[1].y = -13.;
                }
                // Gather a thought at the chin, then point upward and watch
                // it dissolve before lowering both paws.
                f.body.bob = [0., 1., 2., 0., -1., 0., 1., 0.][s];
                f.body.body_x = if s == 3 { -1. } else { 0. };
                f.gaze = Vec2::new(if s < 3 { 0. } else { 1. }, if s < 3 { 1. } else { -1. });
            }
            _ => {}
        }
    }
    Some(f)
}

struct Pen<'a> {
    c: &'a mut Canvas,
    f: f64,
    a: u32,
}
impl Pen<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        cell(self.c, self.f, x, y, w, h, color, self.a);
    }
    fn dot(&mut self, x: f64, y: f64, color: u32) {
        self.r(x, y, 1., 1., color);
    }
    fn check(&mut self, x: f64, y: f64, color: u32) {
        self.dot(x, y + 2., color);
        self.dot(x + 1., y + 3., color);
        self.dot(x + 2., y + 2., color);
        self.dot(x + 3., y + 1., color);
        self.dot(x + 4., y, color);
    }
    fn heart(&mut self, x: f64, y: f64, color: u32) {
        self.r(x + 1., y, 2., 1., color);
        self.r(x + 4., y, 2., 1., color);
        self.r(x, y + 1., 7., 2., color);
        self.r(x + 1., y + 3., 5., 1., color);
        self.r(x + 2., y + 4., 3., 1., color);
        self.dot(x + 3., y + 5., color);
    }
    fn z(&mut self, x: f64, y: f64, color: u32) {
        self.r(x, y, 3., 1., color);
        self.dot(x + 1., y + 1., color);
        self.r(x, y + 2., 3., 1., color);
    }
    fn text(&mut self, x: f64, y: f64, text: &str, color: u32) {
        // The board mirrors as a prop, but its letters remain readable.
        let width = text.chars().count() as f64 * 4. - 1.;
        let origin = if self.f < 0. { -x - width } else { x };
        for (i, ch) in text.chars().enumerate() {
            let rows = match ch {
                'A' => [2, 5, 7, 5, 5],
                'P' => [6, 5, 6, 4, 4],
                'I' => [7, 2, 2, 2, 7],
                'T' => [7, 2, 2, 2, 2],
                'D' => [6, 5, 5, 5, 6],
                'E' => [7, 4, 6, 4, 7],
                'N' => [5, 7, 7, 7, 5],
                'S' => [3, 4, 2, 1, 6],
                'W' => [5, 5, 7, 7, 5],
                'L' => [4, 4, 4, 4, 7],
                'C' => [3, 4, 4, 4, 3],
                'O' => [2, 5, 5, 5, 2],
                'M' => [5, 7, 7, 5, 5],
                _ => [0; 5],
            };
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        cell(
                            self.c,
                            1.,
                            origin + i as f64 * 4. + col as f64,
                            y + row as f64,
                            1.,
                            1.,
                            color,
                            self.a,
                        );
                    }
                }
            }
        }
    }
}
fn hand(f: &Frame, n: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[n].x + f.body.body_x,
        f.body.hands[n].y + f.body.bob,
    )
}

/// Rim origin in the same foot-local grid as the body and the gripping palm.
fn coffee_rim(f: &Frame) -> Vec2 {
    let palm = hand(f, 1);
    Vec2::new(palm.x + 1., (palm.y + 1.).min(-5.))
}

pub(crate) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64) {
    draw_layer(c, id, t, facing, duration, false);
}
pub(crate) fn draw_foreground(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64) {
    draw_layer(c, id, t, facing, duration, true);
}

fn draw_layer(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64, front: bool) {
    if IDS.contains(&id) && super::wave41::owns(id) {
        if !front {
            super::wave41::draw(c, id, t, facing, duration);
        }
        return;
    }
    if id == 30 {
        return super::advanced::gallery_31_35::draw(c, id, t, facing, duration, front);
    }
    if id == 11 {
        if !front {
            super::revised::draw(c, id, t, facing, duration);
        }
        return;
    }
    if matches!(id, 16 | 18) {
        return super::restaged::draw(c, id, t, facing, duration, front);
    }
    if IDS.contains(&id) && super::wave71::owns(id) {
        if !front {
            super::wave71::draw(c, id, t, facing, duration);
        }
        return;
    }
    if matches!(id, 61 | 64) {
        super::gallery_61_65::draw(c, id, t, facing, duration, front);
        return;
    }
    let Some(f) = frame(id, t, duration) else {
        return;
    };
    if id == 45 {
        return super::gallery_46_50::draw(c, id, t, facing, duration, front);
    }
    let bounds = boundaries(id);
    let appear = bounds[0] * duration;
    let retire = bounds[6] * duration;
    let a = alpha(t, duration).min(alpha(t - appear, retire - appear));
    if a == 0 {
        return;
    }
    let s = cue(id, t, duration);
    if s == 0 || s == 7 {
        return;
    }
    let mut p = Pen { c, f: facing, a };
    let l = hand(&f, 0);
    let r = hand(&f, 1);
    // These objects cross in front of the body. Drawing them in exactly one
    // pass prevents alpha from being composited twice during appearance.
    if front {
        if id == 54 && (2..=5).contains(&s) {
            let x = f.body.body_x;
            let y = f.body.bob - 11.;
            // Open frames preserve the common renderer's eyes underneath.
            for left in [-6., 1.] {
                p.r(x + left, y, 5., 1., 0x6A45AA);
                p.r(x + left, y + 5., 5., 1., 0x6A45AA);
                p.r(x + left, y + 1., 1., 4., 0x6A45AA);
                p.r(x + left + 4., y + 1., 1., 4., 0x6A45AA);
            }
            p.r(x - 1., y + 1., 2., 1., 0x6A45AA);
        }
        if ![1, 20, 23, 36].contains(&id) {
            return;
        }
    } else if [1, 20, 23, 36].contains(&id) {
        return;
    }
    match id {
        1 => {
            // Hold by the handle; keep the rim below the eyes during the sip.
            let rim = coffee_rim(&f);
            let (x, y) = (rim.x, rim.y);
            p.r(x, y, 5., 4., 0xA5C7AB);
            p.r(x, y + 4., 4., 1., 0x526C64);
            p.r(x - 2., y + 1., 2., 1., 0x526C64);
            p.dot(x - 2., y + 2., 0x526C64);
            p.r(x - 2., y + 3., 2., 1., 0x526C64);
            p.r(x, y, 5., 1., 0xF2D4A2);
            p.r(x + 1., y, 3., 1., 0x704C36);
            if s == 4 {
                // One raised corner conveys the tilt without rotating the
                // entire sprite or obscuring the eyes.
                p.dot(x, y - 1., 0xF2D4A2);
            }
            if s == 2 || s == 5 {
                p.dot(x + 2., y - 2., 0xD4DAD4);
                p.dot(x + 3., y - 3., 0xD4DAD4);
            }
        }
        3 => {
            // Raise API placard, then reveal a checked response card.
            p.r(l.x - 10., l.y - 6., 12., 7., 0xC2B7DF);
            p.text(l.x - 9., l.y - 5., "API", 0x5D43AA);
            if (2..=5).contains(&s) {
                p.r(r.x + 1., r.y - 5., 7., 7., 0xA6D9CB);
                p.r(r.x + 1., r.y - 5., 7., 1., 0x34BFA6);
                if s >= 3 {
                    p.check(r.x + 2., r.y - 3., 0x20A78A);
                }
            }
        }
        5 => {
            // Z's only appear once Claude has visibly sunk into the posture.
            if (3..=5).contains(&s) {
                let step = ((t - 0.35 * duration) * 6.).floor().clamp(0., 8.);
                p.a = p.a.min(if s == 5 { 170 } else { 255 });
                if step < 2. {
                    p.dot(2. + step, -16. - step, 0xB7AEC7);
                } else {
                    p.z(3. + step, -16. - step, 0xB7AEC7);
                    if s == 4 && step >= 4. {
                        p.dot(8. + step, -22., 0xB7AEC7);
                    }
                }
            }
        }
        6 => {
            let x = r.x + 1.;
            let y = r.y - 6.;
            let w = match s {
                1 => 2.,
                2 => 4.,
                3 | 4 => 8.,
                5 => 6.,
                _ => 3.,
            };
            p.r(x - 1., r.y - 1., 2., 2., 0x128E80);
            p.r(x + 1., y, w - 1., 1., 0x57D5BC);
            p.r(x, y + 1., w, 5., 0x17AFA4);
            p.r(x + 1., y + 6., (w - 2.).max(1.), 2., 0x17AFA4);
            if w >= 4. {
                p.r(x + 1., y + 1., w - 2., 4., 0x128E80);
            }
            if w >= 6. {
                p.check(x + 1., y + 2., 0x57D5BC);
            }
            if s == 4 && t < 0.55 * duration {
                p.r(x + w + 1., y + 1., 2., 1., 0xC0E6BD);
                p.dot(x + w + 2., y + 3., 0xC0E6BD);
            }
        }
        20 => {
            // Both fragments follow their own palm. Close the seam once,
            // then lower the mended icon instead of repeatedly splitting it.
            let (x, y) = (l.x + 2., l.y - 1.);
            let x2 = r.x - 4.;
            let y2 = r.y - 1.;
            if s < 4 {
                p.r(x, y, 2., 1., 0xEF83B1);
                p.r(x - 1., y + 1., 4., 2., 0xDA438F);
                p.r(x, y + 3., 2., 1., 0xDA438F);
                p.r(x2 + 2., y2 - 1., 2., 1., 0xEF83B1);
                p.r(x2 + 1., y2, 4., 2., 0xDA438F);
                p.r(x2 + 2., y2 + 2., 2., 1., 0xDA438F);
            } else {
                let x = (l.x + r.x) * 0.5 + 1.;
                // Keep the finished heart in the lower embrace, off the eyes.
                let y = -5.;
                p.r(x - 3., y, 2., 1., 0xEF83B1);
                p.r(x + 1., y, 2., 1., 0xEF83B1);
                p.r(x - 3., y + 1., 6., 1., 0xDA438F);
                p.r(x - 2., y + 2., 4., 1., 0xDA438F);
                p.r(x - 1., y + 3., 2., 1., 0xDA438F);
                if s == 4 {
                    p.dot(x - 2., y + 1., 0xEF83B1);
                }
            }
        }
        23 => {
            // A tear starts at the outer eye edge; the same tissue travels
            // in the right paw from retrieval through wipe to folded exit.
            let body = f.body.body_x;
            let bob = f.body.bob;
            if s <= 4 {
                let fall = [0., 0., 2., 4., 6., 0., 0., 0.][s];
                p.r(body - 5., bob - 8. + fall, 1., 2., 0x66BCF4);
                if s != 4 {
                    p.r(body + 5., bob - 9. + fall, 1., 2., 0x66BCF4);
                }
            }
            if (3..=6).contains(&s) {
                let (x, y) = (r.x + 1., r.y - 1.);
                p.r(x, y, if s == 6 { 2. } else { 3. }, 2., 0xECE5DB);
                p.dot(x, y + 1., 0xCCC3BA);
                if s == 4 || s == 5 {
                    p.dot(x + 1., y - 1., 0xFAF3E1);
                }
            }
        }
        36 => {
            // Open the parchment toward the opposite hand while keeping
            // the roller in the right grip. The writing stays below the face.
            let w = match s {
                1 => 3.,
                6 => 4.,
                _ => r.x + 1. - l.x,
            };
            let x = r.x + 2. - w;
            let y = (r.y - 1.).min(-5.);
            let roll = s == 1 || s == 6;
            let height = if roll { 4. } else { 5. };
            p.r(x, y, w, height, 0xF3D17C);
            p.r(r.x + 1., y - 1., 1., height + 1., 0xDDB75A);
            p.r(x, y - 1., 1., height + 1., 0xFFE3A0);
            if w >= 10. {
                p.r(
                    x + 2.,
                    y + 1.,
                    w - 5.,
                    1.,
                    if s == 3 { 0xAF8540 } else { 0xD6AD57 },
                );
                p.r(
                    x + 2.,
                    y + 3.,
                    w - 6.,
                    1.,
                    if s == 4 { 0xAF8540 } else { 0xD6AD57 },
                );
            }
        }
        37 => {
            // Keep the stem in the pinching palm as the leaf turns toward
            // and away from the nose. One short shake lets a dew drop go.
            let dy = match (s, cue(id, t + 1. / 12., duration)) {
                (3, 4) => -4.,
                (4, 5) => -3.,
                (5, 6) => -1.,
                _ => [0., -1., -2., -3., -5., -2., -1., 0.][s],
            };
            let x = l.x - 8.;
            let y = l.y + dy;
            let h = if s == 4 { 4. } else { 3. };
            p.r(x + 1., y, 5., 1., 0x4CA74D);
            p.r(x, y + 1., 6., h - 1., 0x4CA74D);
            p.r(x + 3., y + h, 4., 1., 0x4CA74D);
            for k in 0..5 {
                p.dot(x + 1. + k as f64, y + 1. + (k / 3) as f64, 0x96CE65);
            }
            p.r(l.x - 3., l.y - 1., 4., 1., 0x78A34C);
            p.r(l.x - 3., y + 2., 1., (l.y - y - 2.).max(1.), 0x78A34C);
            if s == 4 || s == 5 {
                let fallen = ((t / duration - 0.44) * 24.).floor().clamp(0., 5.);
                // Once loose, the drop follows its own path through the shake.
                let (drop_x, drop_y) = if s == 4 { (-14., -13.) } else { (-19., -9.) };
                p.dot(drop_x, (drop_y + fallen).min(-2.), 0x93DADC);
            }
        }
        38 => {
            // Lift the dark bulb, tap the base from underneath, then
            // turn it off and carry the dim bulb back down.
            let x = r.x - 1.;
            let y = r.y - 9.;
            let lit = s == 4;
            let glass = match s {
                3 => 0xEED69F,
                4 => 0xFFCF38,
                5 => 0xD4C4A1,
                _ => 0xAAB6CC,
            };
            p.r(x + 1., y, 5., 1., glass);
            p.r(x, y + 1., 7., 4., glass);
            p.r(x + 1., y + 5., 5., 1., glass);
            p.r(x + 2., y + 6., 3., 2., 0x8373A4);
            p.r(x + 2., y + 8., 3., 1., 0x53476F);
            if s >= 3 {
                p.r(
                    x + 2.,
                    y + 2.,
                    3.,
                    1.,
                    if lit { 0xFFE78B } else { 0x948582 },
                );
            }
            if lit {
                let pulse = ((t / duration - 0.47) * 24.).floor().clamp(0., 3.);
                for (dx, dy) in [(-2. - pulse, 2.), (8. + pulse, 2.), (3., -1. - pulse)] {
                    p.dot(x + dx, y + dy, 0xEABC4F);
                }
            }
        }
        45 => {
            // Form a heart between palms and release it into a warm cloud.
            let rise = match s {
                1 => 0.,
                2 => 1.,
                3 => 3.,
                4 => 5.,
                5 => 7.,
                _ => 9.,
            };
            p.heart(-3., -19. - rise, 0xDE4D82);
            if (3..=5).contains(&s) {
                p.r(-10., -6., 20., 1., 0xF5EC70);
                p.r(-12., -5., 24., 2., 0xF5EC70);
                p.r(-10., -3., 20., 1., 0xF5EC70);
            }
        }
        54 => {
            // The bottom spine belongs to the right palm. The opposite
            // index finger lifts one leaf; the hinge itself never moves.
            let x = r.x + 1.;
            let y = r.y - 7.;
            let closed = s == 1 || s == 6;
            let width = if closed { 5. } else { 9. };
            p.r(x, y, width, 7., 0xE3DC9A);
            p.r(x, y + 7., width, 1., 0xAFA956);
            p.r(x, y, 1., 8., 0xAFA956);
            if closed {
                p.r(x + 2., y + 1., 2., 1., 0xF1EBC5);
                p.r(x + 4., y + 2., 1., 4., 0x9A7950);
            } else if s < 4 {
                for row in 0..3 {
                    p.r(
                        x + 2.,
                        y + 1. + row as f64 * 2.,
                        3. + f64::from(row % 2 == 0),
                        1.,
                        0xA1A86C,
                    );
                }
            } else {
                for (n, h) in [2., 3., 5.].into_iter().enumerate() {
                    p.r(x + 2. + n as f64 * 2., y + 6. - h, 1., h, 0x65A68E);
                }
                p.r(x + 2., y + 6., 6., 1., 0xAFA956);
            }
            if (3..=4).contains(&s) {
                let leaf = page_turn(t / duration);
                if leaf > 0. {
                    p.r(x + 1., y, leaf, 6., 0xFFF1C2);
                    p.r(x + leaf, y + 1., 1., 5., 0xC9C086);
                } else if leaf < 0. {
                    p.r(x + leaf, y, -leaf, 6., 0xFFF1C2);
                    p.r(x + leaf, y + 1., 1., 5., 0xC9C086);
                } else {
                    p.r(x, y, 1., 6., 0xFFF1C2);
                }
            }
        }
        59 => {
            // Insert key, close shackle, turn key, tug-test the locked lock.
            let x = r.x + 1.;
            let y = r.y - 4.;
            p.r(x, y, 7., 6., 0xBE1689);
            p.r(x + 1., y + 1., 5., 4., 0xD542A1);
            let open = s < 3;
            let lift = if open { 2. } else { 0. };
            p.r(x + 1., y - 4. - lift, 5., 1., 0xB4CFCA);
            p.r(x + 1., y - 3. - lift, 1., 3. + lift, 0xB4CFCA);
            p.r(
                x + 5.,
                y - 3. - lift,
                1.,
                if open { 2. } else { 3. },
                0xB4CFCA,
            );
            p.r(x + 3., y + 2., 1., 2., 0xF9E1DF);
            if s <= 4 {
                let kx = l.x + 1.;
                let ky = l.y;
                p.r(kx - 2., ky - 1., 2., 2., 0xE9C76E);
                p.r(kx, ky, if s == 3 || s == 4 { 4. } else { 3. }, 1., 0xE9C76E);
                p.dot(kx + 2., ky + if s == 4 { -1. } else { 1. }, 0xE9C76E);
            }
            if s == 5 {
                p.dot(x + 1., y + 2., 0xF9E1DF);
            }
        }
        61 => {
            // Settle into sleep, one rising Z trail, then release the pose.
            if (2..=5).contains(&s) {
                let dy = match s {
                    2 => 0.,
                    3 => -2.,
                    4 => -4.,
                    _ => -6.,
                };
                p.z(1., -18. + dy, 0x7564C7);
                if s >= 3 {
                    p.z(6., -22. + dy, 0xD8AD68);
                }
                if s == 4 {
                    p.z(-6., -18., 0x51B569);
                }
            }
        }
        64 => {
            // Raise alert window, flash the alert, fold the window away.
            let w = if s == 6 { 7. } else { 13. };
            let x = l.x + 1. - w;
            let y = l.y - 8.;
            p.r(x, y, w, 10., 0xE94CC8);
            p.r(x, y, w, 2., 0xB937A7);
            p.dot(x + 1., y + 1., 0xF6B4DE);
            p.dot(x + 3., y + 1., 0xF6B4DE);
            if s <= 4 {
                p.r(x + 5., y + 3., 2., 3., 0xFFF1ED);
                p.r(x + 5., y + 7., 2., 1., 0xFFF1ED);
            }
            if s == 4 {
                p.r(x + w - 2., y, 2., 2., 0xF9D3E9);
            }
            if s == 5 {
                p.r(x + 2., y + 5., 9., 1., 0xF6B4DE);
            }
        }
        67 => {
            let mint = 0x70CAB0;
            match s {
                2 => {
                    p.dot(r.x + 5., -15., mint);
                }
                3 => {
                    p.dot(7., -16., mint);
                    p.r(9., -19., 2., 2., mint);
                    p.r(11., -23., 4., 2., 0x59CCA4);
                }
                4 | 5 => {
                    p.dot(7., -16., mint);
                    p.r(9., -19., 2., 2., mint);
                    let top = if s == 4 { -27. } else { -26. };
                    p.r(11., top, 7., 1., 0x59CCA4);
                    p.r(10., top + 1., 9., 4., 0x59CCA4);
                    p.r(11., top + 5., 7., 1., 0x59CCA4);
                    let count = ((t / duration - 0.44) * 17.).floor().clamp(0., 3.) as usize;
                    for x in [12., 14., 16.].into_iter().take(count) {
                        p.dot(x, top + 3., 0x278D76);
                    }
                }
                6 => {
                    p.a = p.a.min(170);
                    p.dot(7., -16., mint);
                    if t < 0.86 * duration {
                        p.r(9., -19., 2., 2., mint);
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

pub(super) fn draw_dependency_lettering(c: &mut Canvas, facing: f64, a: u32, y: f64) {
    Pen { c, f: facing, a }.text(-19., y, "IT DEPENDS", 0xE5F05F);
}

pub(super) fn draw_welcome_lettering(c: &mut Canvas, facing: f64, a: u32, y: f64) {
    Pen { c, f: facing, a }.text(-13., y, "WELCOME", 0x95406D);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FEET_X, FEET_Y, UNIT};
    fn paint(id: usize, t: f64, f: f64) -> Canvas {
        let mut c = Canvas::new(280, 240);
        draw(&mut c, id, t, f, 4.);
        draw_foreground(&mut c, id, t, f, 4.);
        c
    }
    #[test]
    fn only_owned_ids_have_frames() {
        for id in 0..78 {
            assert_eq!(frame(id, 1., 4.).is_some(), IDS.contains(&id));
        }
    }
    #[test]
    fn beginnings_and_ends_are_neutral_and_empty() {
        for id in IDS {
            for t in [-1., 0., 3.99, 4., 5.] {
                let f = frame(id, t, 4.).unwrap();
                assert_eq!(f.body.hands[0].x, -8., "id {id}");
                assert_eq!(f.body.hands[1].y, -8., "id {id}");
                assert_eq!(f.body.body_x, 0.);
                assert_eq!(f.body.bob, 0.);
                assert!(
                    paint(id, t, 1.).pixels.iter().all(|&v| v == 0),
                    "id {id}, t {t}"
                );
            }
        }
    }
    #[test]
    fn held_heart_keeps_both_eyes_visible() {
        use crate::{
            activities::CATALOG,
            engine::{Pet, Skin, State},
            render::Renderer,
            Vec2,
        };
        let spec = &CATALOG[20];
        assert_eq!(spec.slug, "broken-heart-sad");
        let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
        pet.body_color = 0x609BD5;
        pet.activity = Some(spec.id);
        pet.state = State::Activity;
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        for stamp in [2.49, 2.66, 2.82, 2.98, 3.15] {
            pet.time = stamp;
            pet.state_time = stamp;
            for facing in [-1., 1.] {
                pet.facing = facing;
                let canvas = renderer.frame(&pet, false);
                let w = canvas.width;
                assert!(
                    canvas.pixels[w * 150..w * 191]
                        .iter()
                        .filter(|&&c| c == 0xFF1B1B1B)
                        .count()
                        >= 90,
                    "face masked at {stamp}s in direction {facing}"
                );
                assert!(canvas.pixels[w * 191..w * FEET_Y as usize].contains(&0xFFDA438F));
                assert!(!canvas.pixels[w * FEET_Y as usize..].contains(&0xFFDA438F));
            }
        }
    }

    #[test]
    fn held_objects_remain_in_reach_of_the_rendered_palms() {
        for id in [1, 6, 18, 36, 38, 54, 59] {
            for t in [0.8, 1.5, 2.5, 3.4] {
                let f = frame(id, t, 4.).unwrap();
                let h = hand(&f, 1);
                let c = paint(id, t, 1.);
                let mut grip = false;
                for dx in 0..4 {
                    for dy in -2..2 {
                        let x = (FEET_X + (h.x + dx as f64) * UNIT) as usize;
                        let y = (FEET_Y + (h.y + dy as f64) * UNIT) as usize;
                        grip |= c.pixels[y * c.width + x] >> 24 > 0;
                    }
                }
                assert!(grip, "id {id}, t {t}: palm-side grip lost");
            }
        }
    }
    #[test]
    fn geometry_mirrors_and_every_scene_stays_above_the_floor() {
        for id in IDS {
            for t in [0.8, 1.5, 2., 2.7, 3.4] {
                let a = paint(id, t, 1.);
                let b = paint(id, t, -1.);
                for y in 0..a.height {
                    for x in 0..a.width {
                        let v = a.pixels[y * a.width + x];
                        let mirrored = b.pixels[y * b.width + (a.width - 1 - x)];
                        // Glyphs stay readable when the card changes sides. The
                        // card's silhouette still mirrors exactly around FEET_X.
                        if [3, 42, 72, 73].contains(&id) {
                            assert_eq!(v >> 24, mirrored >> 24, "id {id}");
                        } else {
                            assert_eq!(v, mirrored, "id {id}, t {t}, x {x}, y {y}");
                        }
                        if y >= FEET_Y as usize {
                            assert_eq!(v, 0, "id {id} below floor");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actions_have_individual_keyframes() {
        let signatures: Vec<_> = IDS
            .iter()
            .map(|&id| {
                (1..=12)
                    .map(|n| {
                        let f = frame(id, n as f64 / 4., 4.).unwrap();
                        (
                            f.body.hands[0].x as i32,
                            f.body.hands[0].y as i32,
                            f.body.hands[1].x as i32,
                            f.body.hands[1].y as i32,
                            f.body.bob as i32,
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        for i in 0..signatures.len() {
            for j in i + 1..signatures.len() {
                assert_ne!(
                    signatures[i], signatures[j],
                    "IDs {} and {} share a timeline",
                    IDS[i], IDS[j]
                );
            }
        }
    }
    #[test]
    fn key_reaches_the_keyhole_before_the_turn() {
        let f = frame(59, 2., 4.).unwrap();
        let key = hand(&f, 0);
        let lock = hand(&f, 1);
        assert_eq!(key.x + 5., lock.x + 4.);
        assert_eq!(key.y, lock.y - 2.);
    }
    #[test]
    fn one_reader_leaf_passes_the_hinge_without_a_width_jump() {
        let beats: Vec<_> = (0..9)
            .map(|n| page_turn(0.34 + 0.33 * (n as f64 + 0.5) / 9.))
            .collect();
        assert_eq!(beats, [7., 5., 3., 1., 0., -1., -3., -5., -7.]);
        assert!(beats.windows(2).all(|pair| (pair[0] - pair[1]).abs() <= 2.));
    }

    #[test]
    fn scroll_unrolls_between_both_hands_and_closes_below_the_face() {
        let f = frame(36, 2., 4.).unwrap();
        let left = hand(&f, 0);
        let right = hand(&f, 1);
        let opened = paint(36, 2., 1.);
        let rolled = paint(36, 3.4, 1.);
        for h in [left, right] {
            let x = (FEET_X + (h.x + 1.5) * UNIT) as usize;
            let y = (FEET_Y + (h.y - 0.5) * UNIT) as usize;
            assert_ne!(
                opened.pixels[y * opened.width + x],
                0,
                "grip slips from scroll"
            );
        }
        assert!(
            rolled.pixels.iter().filter(|&&p| p != 0).count() * 2
                < opened.pixels.iter().filter(|&&p| p != 0).count()
        );
    }

    #[test]
    fn bulb_click_precedes_the_overhead_flash() {
        let click = frame(38, 1.6, 4.).unwrap();
        let (l, r) = (hand(&click, 0), hand(&click, 1));
        assert!((r.x - l.x).abs() <= 2. && (r.y - l.y).abs() <= 2.);
        assert!(!paint(38, 1.6, 1.).pixels.contains(&0xFFFFCF38));
        assert!(paint(38, 2.1, 1.).pixels.contains(&0xFFFFCF38));
        assert!(hand(&frame(38, 2.1, 4.).unwrap(), 1).y < r.y - 4.);
    }

    #[test]
    fn thought_dots_grow_into_a_bubble_and_dissolve_before_replay() {
        assert!(frame(67, 1.1, 4.).unwrap().body.bob >= 2.);
        assert!(!paint(67, 1.2, 1.).pixels.contains(&0xFF59CCA4));
        assert!(paint(67, 2.4, 1.).pixels.contains(&0xFF59CCA4));
        let resolving = paint(67, 2.55, 1.);
        assert!(resolving.pixels.contains(&0xFF278D76));
        let dissolve = paint(67, 3.35, 1.);
        assert!(dissolve.pixels.iter().any(|p| *p != 0));
        assert!(!dissolve.pixels.contains(&0xFF59CCA4));
        assert!(paint(67, 3.99, 1.).pixels.iter().all(|p| *p == 0));
    }

    #[test]
    fn a_leaf_has_two_waves_but_document_has_one_page_turn() {
        let leaf: Vec<_> = [1.4, 1.9, 2.4]
            .iter()
            .map(|&t| hand(&frame(37, t, 4.).unwrap(), 0).x)
            .collect();
        assert!(leaf[0] < leaf[1] && leaf[2] < leaf[1]);
        let doc = frame(54, 2., 4.).unwrap();
        assert_eq!(hand(&doc, 1).x, 8.);
        assert_eq!(hand(&doc, 0).x, 9.);
    }
}

#[cfg(test)]
mod coffee_tests {
    use super::*;
    use crate::render::{HEIGHT, WIDTH};

    #[test]
    fn coffee_reaches_the_face_once_then_lowers() {
        const DURATION: f64 = 3.5;
        let pose = |time| frame(1, time, DURATION).unwrap();
        let lift = pose(10. / 12.);
        let approach = pose(16. / 12.);
        let sip = pose(19. / 12.);
        let withdraw = pose(23. / 12.);
        let lower = pose(34. / 12.);
        assert!(coffee_rim(&approach).x < coffee_rim(&lift).x);
        assert!(coffee_rim(&sip).x - sip.body.body_x <= 1.4);
        let face_bottom = sip.body.bob - 11. + 5.1;
        assert!((coffee_rim(&sip).y - face_bottom).abs() < 1.0);
        assert!(coffee_rim(&withdraw).x > coffee_rim(&sip).x);
        assert!(coffee_rim(&lower).y >= coffee_rim(&withdraw).y);
        assert!([lift, approach, sip, withdraw, lower]
            .iter()
            .all(|p| p.body.lifted_pair.is_none()));
    }

    #[test]
    fn coffee_foreground_rim_mirrors_and_releases_before_idle() {
        let mut a = Canvas::new(WIDTH, HEIGHT);
        let mut b = Canvas::new(WIDTH, HEIGHT);
        let when = 19. / 12.;
        draw_foreground(&mut a, 1, when, 1.0, 3.5);
        draw_foreground(&mut b, 1, when, -1.0, 3.5);
        assert!(a.pixels.contains(&0xFFF2D4A2));
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                assert_eq!(a.pixels[y * WIDTH + x], b.pixels[y * WIDTH + WIDTH - 1 - x]);
            }
        }
        a.clear();
        draw_foreground(&mut a, 1, 3.5, 1.0, 3.5);
        assert!(a.pixels.iter().all(|x| *x == 0));
    }
}
