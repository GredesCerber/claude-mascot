//! Five 12 Hz performances with separate anticipation, action and recovery.
//! Props share the authored hand anchors; only the canonical renderer draws Claude.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

const REST: [f64; 8] = [0., 0., -8., -8., 6., -8., 0., 0.];
const INK: u32 = 0x44506C;
const GREEN: u32 = 0x63C493;
const GOLD: u32 = 0xE7BF57;
const PAPER: u32 = 0xEDE0B9;
const PINK: u32 = 0xDE78A8;
const PURPLE: u32 = 0x9873D2;
const BLUE: u32 = 0x668ED4;

// Fields: body shift, body bob, left x/y, right x/y, gaze x/y.
// Sampling uses whole logical pixels, but not one static silhouette per phase.
const CHART: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.09, [-1., 1., -8., -7., 5., -7., 1., 1.]),
    (0.20, [0., 0., -7., -8., 8., -6., 2., 0.]),
    (0.28, [1., 0., -7., -8., 10., -10., 2., 0.]),
    (0.37, [0., 0., -7., -8., 7., -10., 2., -1.]),
    (0.45, [1., 0., -8., -8., 10., -13., 2., -1.]),
    (0.53, [0., 0., -8., -8., 7., -12., 2., -2.]),
    (0.61, [1., -1., -8., -10., 10., -15., 2., -2.]),
    (0.70, [0., -1., -9., -12., 7., -14., 2., -2.]),
    (0.81, [-1., 1., -8., -8., 6., -8., 1., 0.]),
    (0.92, REST),
];
const SIGN: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.11, [-1., 2., -9., -5., 5., -7., -2., 2.]),
    (0.22, [-1., 1., -10., -6., 6., -8., -2., 1.]),
    (0.36, [0., -1., -10., -15., 7., -10., -1., -2.]),
    (0.47, [1., 1., -10., -13., 7., -12., -2., -1.]),
    (0.59, [0., 0., -11., -14., 6., -9., -2., -1.]),
    (0.70, [-1., 1., -11., -9., 6., -8., -2., 1.]),
    (0.85, [-1., 1., -8., -5., 6., -8., -1., 1.]),
    (0.94, REST),
];
const SUIT: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.06, [1., 1., -6., -6., 8., -5., 2., 2.]),
    (0.15, [1., 1., 6., -7., 16., -7., 2., 2.]),
    (0.25, [1., 0., -6., -9., 8., -11., 2., -1.]),
    (0.39, [0., 1., -8., -14., 7., -14., 0., -2.]),
    (0.49, [0., 0., -8., -11., 7., -12., 0., 0.]),
    (0.60, [-1., 0., -8., -6., 8., -10., 1., 0.]),
    (0.69, [1., -1., -9., -8., 9., -13., 1., 0.]),
    (0.75, [1., 0., -6., -13., 6., -13., 2., -1.]),
    (0.88, [0., 1., 4., -12., 14., -12., 1., 1.]),
    (0.92, [0., 1., -2., -8., 10., -8., 1., 1.]),
    (0.96, REST),
];
// Left pickup, lift high enough to clear the head, slide to center, seat,
// then remove to the pickup side after the one-handed presentation.
const HAT: &[(f64, [f64; 2])] = &[
    (0.08, [7., -5.]),
    (0.23, [7., -12.]),
    (0.34, [2., -18.]),
    (0.41, [-5., -16.]),
    (0.47, [-5., -13.]),
    (0.73, [-5., -13.]),
    (0.79, [-4., -17.]),
    (0.85, [5., -15.]),
    (0.94, [7., -6.]),
];
const CHAT: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.10, [-1., 1., -8., -8., 6., -7., -1., 0.]),
    (0.23, [-1., 0., -11., -13., 6., -8., -2., -2.]),
    (0.36, [-1., 0., -9., -9., 6., -8., -2., -1.]),
    (0.44, [0., 1., -8., -6., 6., -8., -1., 1.]),
    (0.54, [1., 0., -8., -8., 9., -12., 2., -2.]),
    (0.65, [1., -1., -8., -8., 10., -14., 2., -2.]),
    (0.76, [0., 0., -8., -8., 8., -10., 2., -1.]),
    (0.86, [0., 1., -8., -7., 6., -9., 0., 0.]),
    (0.96, REST),
];
const SPARKS: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.10, [0., 1., -8., -5., 6., -6., -1., 1.]),
    (0.20, [-1., 2., -11., -8., 6., -7., -2., 1.]),
    (0.28, [-1., 0., -12., -15., 7., -8., -2., -2.]),
    (0.37, [-1., -1., -9., -13., 7., -8., -2., -2.]),
    (0.46, [1., 2., -8., -8., 10., -8., 2., 1.]),
    (0.54, [1., 0., -8., -8., 11., -15., 2., -2.]),
    (0.64, [1., -1., -9., -10., 9., -13., 2., -2.]),
    (0.74, [0., -1., -10., -12., 8., -11., 0., -1.]),
    (0.84, [0., 1., -8., -8., 6., -8., 0., 0.]),
    (0.95, REST),
];

pub(super) fn owns(id: usize) -> bool {
    (10..=14).contains(&id)
}
fn sample<const N: usize>(keys: &[(f64, [f64; N])], p: f64) -> [f64; N] {
    let (start, first) = keys[0];
    if p <= start {
        return first;
    }
    for w in keys.windows(2) {
        let [(a, v), (b, next)] = [w[0], w[1]];
        if p <= b {
            let t = (p - a) / (b - a);
            let ease = t * t * (3. - 2. * t);
            return std::array::from_fn(|i| (v[i] + (next[i] - v[i]) * ease).round());
        }
    }
    keys[keys.len() - 1].1
}
pub(super) fn hat(f: &Frame, p: f64) -> Vec2 {
    let [x, y] = sample(HAT, p);
    Vec2::new(x + f.body.body_x, y + f.body.bob)
}
fn ratio(t: f64, duration: f64) -> f64 {
    if duration > 0. {
        (t / duration).clamp(0., 1.)
    } else {
        1.
    }
}
pub(super) fn frame(id: usize, t: f64, duration: f64) -> Frame {
    let mut f = Frame::neutral();
    let p = ratio(t, duration);
    let track = match id {
        10 => CHART,
        11 => SIGN,
        12 => SUIT,
        13 => CHAT,
        14 => SPARKS,
        _ => return f,
    };
    let [x, bob, lx, ly, rx, ry, gx, gy] = sample(track, p);
    f.body.body_x = x;
    f.body.bob = bob;
    f.body.hands = [Vec2::new(lx, ly), Vec2::new(rx, ry)];
    f.gaze = Vec2::new(gx, gy);
    if id == 12 && ((0.15..0.48).contains(&p) || (0.76..0.89).contains(&p)) {
        let b = hat(&f, p);
        let x = b.x - f.body.body_x;
        let y = b.y - f.body.bob + 1.;
        f.body.hands = [Vec2::new(x - 1., y), Vec2::new(x + 9., y)];
    }
    if id == 14 {
        f.body.lifted_pair = if (0.25..0.34).contains(&p) {
            Some(1)
        } else if (0.52..0.64).contains(&p) {
            Some(0)
        } else {
            None
        };
    }
    f
}
fn palm(f: &Frame, side: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[side].x + f.body.body_x,
        f.body.hands[side].y + f.body.bob,
    )
}
fn fade(p: f64, start: f64, end: f64) -> u32 {
    if p <= start || p >= end {
        return 0;
    }
    let gain = ((p - start).min(end - p) / 0.10).clamp(0., 1.);
    (gain * 3.).ceil() as u32 * 85
}
struct Ink<'a> {
    canvas: &'a mut Canvas,
    facing: f64,
    alpha: u32,
}
impl Ink<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, col: u32) {
        cell(self.canvas, self.facing, x, y, w, h, col, self.alpha);
    }
    fn plus(&mut self, x: f64, y: f64, col: u32) {
        self.r(x + 1., y, 1., 3., col);
        self.r(x, y + 1., 3., 1., col);
    }
}
fn chart(ink: &mut Ink<'_>, p: f64) {
    let w = sample(
        &[(0.09, [5.]), (0.23, [13.]), (0.79, [13.]), (0.91, [5.])],
        p,
    )[0];
    let origin = (11., -21.);
    ink.r(origin.0, origin.1, w, 15., 0xD9E7D3);
    ink.r(origin.0, origin.1, w, 2., INK);
    ink.r(origin.0 + 1., origin.1, 1., 1., PINK);
    if p >= 0.23 && w >= 12. {
        ink.r(12., -8., 10., 1., 0x829691);
        for (i, (start, top)) in [(0.27, 3.), (0.44, 5.), (0.60, 8.)].into_iter().enumerate() {
            if p >= start {
                let h = (1. + (top - 1.) * ((p - start) / 0.09).clamp(0., 1.)).round();
                ink.r(13. + i as f64 * 3., -8. - h, 2., h, GREEN);
            }
        }
    }
    // Confirmation belongs at the top of the chart, not away from the work.
    if (0.68..0.82).contains(&p) {
        for (dx, dy) in [(0., 1.), (1., 2.), (2., 1.), (3., 0.)] {
            ink.r(18. + dx, -25. + dy, 1., 1., GREEN);
        }
    }
}
fn sign(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let grip = palm(f, 0);
    let shift = f64::from((0.43..0.53).contains(&p));
    let x = grip.x - 5. - shift;
    let y = grip.y - 8.;
    ink.r(grip.x, grip.y - 2., 1., 3., 0x8F638A);
    ink.r(x, y, 7., 7., 0xC4237D);
    ink.r(x + 1., y, 5., 1., PINK);
    ink.r(x + 3., y + 1., 1., 3., PAPER);
    ink.r(x + 3., y + 5., 1., 1., PAPER);
    if (0.43..0.57).contains(&p) {
        ink.r(x - 2., y + 1., 1., 1., GOLD);
        ink.r(x - 3., y + 3., 1., 1., GOLD);
    }
}
fn suit(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let x = f.body.body_x;
    let y = f.body.bob;
    if p >= 0.22 {
        ink.r(-8. + x, -6. + y, 16., 3., BLUE);
        ink.r(-8. + x, -4. + y, 16., 1., PURPLE);
        ink.r(x, -6. + y, 1., 2., GOLD);
    }
    let b = hat(f, p);
    ink.r(b.x, b.y, 10., 2., PURPLE);
    ink.r(b.x + 2., b.y - 2., 6., 2., PURPLE);
    ink.r(b.x + 2., b.y - 1., 6., 1., BLUE);
    if (0.59..0.72).contains(&p) {
        ink.plus(x + 13., y - 14., GOLD);
    }
}
fn speech(ink: &mut Ink<'_>, p: f64) {
    for (i, (start, end, x, y, color, tail)) in [
        (0.20, 0.55, -21., -23., GREEN, 8.),
        (0.51, 0.84, 9., -26., PINK, 2.),
    ]
    .into_iter()
    .enumerate()
    {
        ink.alpha = fade(p, start, end);
        if ink.alpha == 0 {
            continue;
        }
        let shift = sample(&[(start, [2.]), (start + 0.14, [0.])], p)[0];
        let y = y + shift;
        let dots = 1 + usize::from(p > start + 0.10) + usize::from(p > start + 0.17);
        ink.r(x + 1., y, 10., 6., color);
        ink.r(x, y + 1., 12., 4., color);
        ink.r(x + tail, y + 6., 2., 1., color);
        ink.r(x + tail + i as f64, y + 7., 1., 1., color);
        for n in 0..dots {
            ink.r(x + 2. + n as f64 * 3., y + 2., 2., 2., PAPER);
        }
    }
}
const RELEASES: [(f64, f64, usize); 2] = [(0.28, -1., 0), (0.54, 1., 1)];
fn sparks(ink: &mut Ink<'_>, p: f64) {
    for (start, direction, side) in RELEASES {
        let age = (p - start) / 0.29;
        if !(0. ..1.).contains(&age) {
            continue;
        }
        let launch = palm(&frame(14, start, 1.), side);
        ink.alpha = if age > 0.83 {
            85
        } else if age > 0.65 {
            170
        } else {
            255
        };
        for (i, color) in [GREEN, GOLD, PINK].into_iter().enumerate() {
            let speed = [10., 6., 12.][i];
            let lift = [13., 21., 10.][i];
            let x = launch.x + direction * (speed * age).round() + 1. - age.round();
            let y = launch.y - 1. + (-lift * age + 14. * age * age).round();
            ink.r(x, y, 1., 1. + f64::from(i == 1), color);
        }
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, time: f64, facing: f64, duration: f64) {
    let p = ratio(time, duration);
    let alpha = match id {
        10 => fade(p, 0.09, 0.91),
        11 => fade(p, 0.12, 0.87),
        12 => fade(p, 0.15, 0.89),
        13 | 14 => 255,
        _ => 0,
    };
    if alpha == 0 {
        return;
    }
    let mut ink = Ink {
        canvas: c,
        facing,
        alpha,
    };
    let f = frame(id, time, duration);
    match id {
        10 => chart(&mut ink, p),
        11 => sign(&mut ink, &f, p),
        12 => suit(&mut ink, &f, p),
        13 => speech(&mut ink, p),
        14 => sparks(&mut ink, p),
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        activities::CATALOG,
        engine::{Pet, Skin, State},
        palette::Palette,
        render::{Renderer, FEET_X, FEET_Y, HEIGHT, UNIT, WIDTH},
    };

    fn props(id: usize, p: f64) -> Canvas {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw(&mut c, id, p, 1., 1.);
        c
    }
    fn at(c: &Canvas, x: f64, y: f64) -> u32 {
        let ix = (FEET_X + x * UNIT) as usize;
        let iy = (FEET_Y + y * UNIT) as usize;
        c.pixels[iy * c.width + ix]
    }

    #[test]
    fn chart_taps_the_bezel_at_each_growth_beat() {
        for (n, p) in [0.28, 0.45, 0.61].into_iter().enumerate() {
            let f = frame(10, p, 1.);
            let hand = palm(&f, 1);
            let c = props(10, p);
            assert_eq!(hand.x, 11.);
            assert!(at(&c, hand.x, hand.y) >> 24 > 0);
            assert_eq!(at(&c, 13. + 3. * n as f64, -9.) & 0xFFFFFF, GREEN);
            if n != 2 {
                assert_ne!(at(&c, 16. + 3. * n as f64, -9.) & 0xFFFFFF, GREEN);
            }
        }
    }

    #[test]
    fn sign_moves_with_the_same_grip() {
        for p in [0.22, 0.36, 0.47, 0.59, 0.70] {
            let f = frame(11, p, 1.);
            let hand = palm(&f, 0);
            let c = props(11, p);
            assert_eq!(at(&c, hand.x, hand.y - 1.) & 0xFFFFFF, 0x8F638A);
            assert_eq!(at(&c, hand.x - 1., hand.y - 3.) & 0xFFFFFF, 0xC4237D);
        }
    }

    #[test]
    fn hat_is_lifted_by_both_hands_then_seated_without_covering_eyes() {
        for p in [0.20, 0.34, 0.43, 0.79, 0.85] {
            let f = frame(12, p, 1.);
            let b = hat(&f, p);
            let left = palm(&f, 0);
            let right = palm(&f, 1);
            assert_eq!((left.x, left.y), (b.x - 1., b.y + 1.));
            assert_eq!((right.x, right.y), (b.x + 9., b.y + 1.));
        }
        let spec = &CATALOG[12];
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
        pet.body_color = 0x609BD5;
        pet.state = State::Activity;
        pet.activity = Some(spec.id);
        let eyes = Palette::from_rgb(pet.body_color).eyes;
        for facing in [-1., 1.] {
            pet.facing = facing;
            for p in [0.52, 0.60, 0.68, 0.72] {
                pet.time = p * spec.duration;
                pet.state_time = pet.time;
                let sprite = renderer.frame(&pet, false);
                let x = FEET_X as usize;
                let forehead = (0..HEIGHT)
                    .find(|&y| {
                        let px = sprite.pixels[y * WIDTH + x];
                        px == 0xFF609BD5 || px == Palette::from_rgb(pet.body_color).highlight
                    })
                    .expect("visible forehead");
                assert_eq!(sprite.pixels[(forehead - 1) * WIDTH + x] & 0xFFFFFF, PURPLE);
                assert!(sprite.pixels.contains(&eyes));
            }
        }
    }

    #[test]
    fn speech_answers_left_then_right_and_cleans_up() {
        for (p, left, right) in [
            (0.14, false, false),
            (0.33, true, false),
            (0.53, true, true),
            (0.72, false, true),
            (0.90, false, false),
        ] {
            let c = props(13, p);
            assert_eq!(at(&c, -19., -19.) >> 24 > 0, left, "left at {p}");
            assert_eq!(at(&c, 11., -22.) >> 24 > 0, right, "right at {p}");
        }
    }

    #[test]
    fn sparks_start_at_each_releasing_paw_and_travel_outward() {
        for (start, direction, side) in RELEASES {
            let launch = palm(&frame(14, start, 1.), side);
            let c = props(14, start);
            assert!(at(&c, launch.x + 1., launch.y - 1.) >> 24 > 0);
            let traveled = props(14, start + 0.12);
            assert_ne!(c.pixels, traveled.pixels);
            let x = launch.x + direction * 4. + 1.;
            let y =
                launch.y - 1. + (-13_f64 * (0.12 / 0.29) + 14. * (0.12_f64 / 0.29).powi(2)).round();
            assert!(at(&traveled, x, y) >> 24 > 0);
        }
        assert!(props(14, 0.91).pixels.iter().all(|&p| p == 0));
    }
}
