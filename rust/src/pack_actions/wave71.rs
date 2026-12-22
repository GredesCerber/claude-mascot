//! Gallery #71–75. These direct the shared actor rig while painting only authored props.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

const REST: [f64; 8] = [0., 0., -8., -8., 6., -8., 0., 0.];
const INK: u32 = 0x44506C;
const GREEN: u32 = 0x63C493;
const BLUE: u32 = 0x668ED4;
const GOLD: u32 = 0xE7BF57;
const PAPER: u32 = 0xEDE0B9;
const PURPLE: u32 = 0x9873D2;
const PINK: u32 = 0xDE78A8;
const AVATAR: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.11, [-1., 1., -9., -6., 6., -7., -2., 1.]),
    (0.23, [-1., 0., -10., -14., 7., -8., -2., -1.]),
    (0.39, [0., 1., -10., -12., 6., -8., -2., 0.]),
    (0.55, [-1., 0., -10., -9., 7., -8., -2., 1.]),
    (0.64, [0., -1., -10., -10., 8., -12., -1., -1.]),
    (0.77, [0., 0., -8., -9., 8., -9., -1., 0.]),
    (0.94, REST),
];
const TREE: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.12, [0., 1., -7., -6., 7., -7., 1., 1.]),
    (0.25, [1., 0., -8., -8., 9., -9., 2., 0.]),
    (0.33, [0., 1., -8., -8., 8., -10., 2., -1.]),
    (0.45, [1., 0., -8., -9., 12., -14., 2., -1.]),
    (0.55, [0., 1., -8., -8., 11., -13., 2., -1.]),
    (0.68, [1., -1., -9., -9., 14., -19., 2., -2.]),
    (0.77, [0., 0., -8., -11., 11., -13., 2., -1.]),
    (0.90, REST),
];
const WELCOME: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.12, [0., 2., -7., -6., 5., -6., 0., 1.]),
    (0.26, [0., 0., -8., -11., 6., -11., 0., -1.]),
    (0.43, [0., -1., -9., -17., 7., -17., 0., -2.]),
    (0.53, [0., 0., -7., -16., 6., -16., 0., 0.]),
    (0.56, [0., 0., -4., -16., 8., -17., 1., 0.]),
    (0.60, [0., 0., -1., -16., 10., -13., 1., 0.]),
    (0.66, [0., 0., -1., -16., 11., -17., 1., 0.]),
    (0.73, [0., 1., -6., -17., 9., -16., 1., 0.]),
    (0.77, [0., 0., -9., -15., 7., -15., 0., -1.]),
    (0.88, [0., 2., -7., -7., 5., -7., 0., 1.]),
    (0.97, REST),
];
const BADGE: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.11, [0., 2., -7., -6., 7., -7., 1., 1.]),
    (0.22, [0., 1., -3., -7., 8., -8., 1., 0.]),
    (0.33, [0., 0., 1., -9., 8., -12., 1., -1.]),
    (0.60, [0., 0., 1., -9., 9., -15., 1., -1.]),
    (0.72, [0., -1., 1., -10., 8., -12., 1., -1.]),
    (0.80, [0., 0., -2., -8., 8., -8., 1., 0.]),
    (0.91, [0., 1., -7., -6., 6., -7., 0., 1.]),
    (0.97, REST),
];
const CODE: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.12, [0., 1., -5., -6., 8., -5., 2., 2.]),
    (0.23, [1., 2., 6., -6., 10., -5., 2., 1.]),
    (0.37, [0., 2., 7., -6., 11., -6., 2., 0.]),
    (0.65, [0., 2., 7., -6., 11., -6., 2., 0.]),
    (0.72, [0., 0., -2., -10., 12., -5., 2., -2.]),
    (0.84, [1., 1., 4., -6., 12., -5., 2., 1.]),
    (0.93, [0., 1., -6., -6., 8., -6., 1., 1.]),
    (0.99, REST),
];

pub(super) fn owns(id: usize) -> bool {
    (70..=74).contains(&id)
}
fn phase(t: f64, d: f64) -> f64 {
    if d > 0. {
        (t / d).clamp(0., 1.)
    } else {
        1.
    }
}
fn curve<const N: usize>(keys: &[(f64, [f64; N])], p: f64) -> [f64; N] {
    if p <= keys[0].0 {
        return keys[0].1;
    }
    for pair in keys.windows(2) {
        let [(a, x), (b, y)] = [pair[0], pair[1]];
        if p <= b {
            let t = (p - a) / (b - a);
            let ease = t * t * (3. - 2. * t);
            return std::array::from_fn(|i| (x[i] + (y[i] - x[i]) * ease).round());
        }
    }
    keys[keys.len() - 1].1
}
pub(super) fn slider_y(p: f64) -> f64 {
    curve(&[(0.22, [-15.]), (0.55, [-9.])], p)[0]
}
pub(super) fn banner_bottom(p: f64) -> f64 {
    curve(
        &[
            (0.13, [-4.]),
            (0.31, [-12.]),
            (0.44, [-17.]),
            (0.72, [-17.]),
            (0.89, [-5.]),
        ],
        p,
    )[0]
}
pub(super) fn lid(p: f64) -> f64 {
    curve(&[(0.14, [1.]), (0.29, [8.]), (0.72, [8.]), (0.87, [1.])], p)[0]
}
fn palm(f: &Frame, i: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[i].x + f.body.body_x,
        f.body.hands[i].y + f.body.bob,
    )
}
fn badge_origin(f: &Frame) -> Vec2 {
    let l = palm(f, 0);
    Vec2::new(l.x + 1., l.y - 8.)
}
// One mark bends into the next, and the moving stylus tip is at the final drawn cell.
const CHECK: [(f64, f64); 6] = [(2., 3.), (3., 4.), (4., 5.), (5., 4.), (6., 3.), (7., 2.)];
fn written(p: f64) -> usize {
    if p < 0.36 {
        return 0;
    }
    (1 + ((p - 0.36) / 0.043).floor().max(0.) as usize).min(CHECK.len())
}
pub(super) fn check_tip(f: &Frame, p: f64) -> Vec2 {
    let origin = badge_origin(f);
    let (x, y) = CHECK[written(p).max(1) - 1];
    Vec2::new(origin.x + x, origin.y + y)
}
pub(super) fn frame(id: usize, t: f64, d: f64) -> Frame {
    let p = phase(t, d);
    let mut f = Frame::neutral();
    let keys = match id {
        70 => AVATAR,
        71 => TREE,
        72 => WELCOME,
        73 => BADGE,
        74 => CODE,
        _ => return f,
    };
    let [dx, bob, lx, ly, rx, ry, gx, gy] = curve(keys, p);
    f.body.body_x = dx;
    f.body.bob = bob;
    f.body.hands = [Vec2::new(lx, ly), Vec2::new(rx, ry)];
    f.gaze = Vec2::new(gx, gy);
    if id == 70 && (0.24..0.59).contains(&p) {
        f.body.hands[0].y = slider_y(p) - bob;
    }
    if id == 72 && (0.14..0.90).contains(&p) {
        f.body.hands[0].y = banner_bottom(p) - bob;
        if !(0.56..0.75).contains(&p) {
            f.body.hands[1].y = banner_bottom(p) - bob;
        }
    }
    if id == 73 && p + 1. / (12. * d) >= 0.36 && p < 0.61 {
        let mark = check_tip(&f, p);
        f.body.hands[1] = Vec2::new(mark.x + 2. - dx, mark.y - bob);
    }
    if id == 74 {
        if (0.16..0.29).contains(&p) || (0.76..0.88).contains(&p) {
            f.body.hands[1] = Vec2::new(11. - dx, -3. - lid(p) - bob);
        } else if (0.29..0.32).contains(&p) || (0.74..0.76).contains(&p) {
            f.body.hands[1] = Vec2::new(11. - dx, -8. - bob);
        } else if (0.32..0.67).contains(&p) {
            let left = ((t * 8.).floor() as u32).is_multiple_of(2);
            let (left_y, right_y) = if left { (-4., -6.) } else { (-6., -4.) };
            f.body.hands[0] = Vec2::new(7. - dx, left_y - bob);
            f.body.hands[1] = Vec2::new(12. - dx, right_y - bob);
        }
    }
    f
}
fn fade(p: f64, start: f64, end: f64) -> u32 {
    if p <= start || p >= end {
        return 0;
    }
    (((p - start).min(end - p) / 0.10).clamp(0., 1.) * 3.).ceil() as u32 * 85
}
struct Ink<'a> {
    c: &'a mut Canvas,
    facing: f64,
    a: u32,
}
impl Ink<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, col: u32) {
        cell(self.c, self.facing, x, y, w, h, col, self.a);
    }
    fn dot(&mut self, x: f64, y: f64, col: u32) {
        self.r(x, y, 1., 1., col);
    }
    fn tick(&mut self, x: f64, y: f64) {
        for (dx, dy) in [(0., 1.), (1., 2.), (2., 1.), (3., 0.), (4., -1.)] {
            self.dot(x + dx, y + dy, GREEN);
        }
    }
}
fn avatar(ink: &mut Ink<'_>, p: f64) {
    let w = curve(
        &[(0.12, [4.]), (0.24, [16.]), (0.78, [16.]), (0.90, [4.])],
        p,
    )[0];
    ink.r(-24., -20., w, 14., 0xE7BF57);
    ink.r(-24., -20., w, 2., INK);
    ink.dot(-23., -20., PINK);
    if w < 15. {
        return;
    }
    // Slider changes the preview only after the paw finishes its drag.
    ink.r(-22., -16., 7., 8., 0xBAA473);
    ink.r(-20., -15., 3., 3., if p >= 0.57 { GREEN } else { PURPLE });
    ink.r(-21., -12., 5., 3., if p >= 0.57 { GREEN } else { PURPLE });
    ink.r(-11., -16., 1., 8., INK);
    ink.r(-12., slider_y(p), 3., 1., PAPER);
    if (0.61..0.83).contains(&p) {
        ink.tick(-21., -24.);
    }
}
fn tree(ink: &mut Ink<'_>, p: f64) {
    if p >= 0.20 {
        ink.r(9., -10., 3., 3., BLUE);
        ink.r(12., -9., 3., 1., PURPLE);
    }
    if p >= 0.29 {
        let h = curve(&[(0.29, [1.]), (0.46, [6.])], p)[0];
        ink.r(14., -9. - h, 1., h, PURPLE);
    }
    if p >= 0.43 {
        ink.r(12., -16., 8., 1., PURPLE);
        ink.r(12., -16., 3., 3., BLUE);
        ink.r(19., -16., 2., 2., BLUE);
    }
    if p >= 0.52 {
        let h = curve(&[(0.52, [1.]), (0.67, [5.])], p)[0];
        ink.r(16., -15. - h, 1., h, PURPLE);
    }
    if p >= 0.66 {
        ink.r(11., -21., 13., 1., PURPLE);
        for x in [10., 16., 22.] {
            ink.r(x, -22., 2., 3., GREEN);
        }
        if p < 0.78 {
            ink.dot(14., -24., GOLD);
        }
    }
}
fn welcome(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let w = curve(
        &[
            (0.14, [16.]),
            (0.24, [16.]),
            (0.43, [32.]),
            (0.75, [32.]),
            (0.88, [16.]),
        ],
        p,
    )[0];
    let y = banner_bottom(p) - 8.;
    let x = -(w / 2.).floor();
    ink.r(x, y, w, 7., 0xF1C5DC);
    ink.r(x, y, 1., 7., 0xE996C2);
    ink.r(x + w - 1., y, 1., 7., 0xE996C2);
    if w >= 29. {
        super::simple::draw_welcome_lettering(ink.c, ink.facing, ink.a, y + 1.);
    } else {
        ink.r(x + 3., y + 3., w - 6., 1., 0xE996C2);
    }
    let l = palm(f, 0);
    let r = palm(f, 1);
    // The left dowel slides under the middle of the light banner for the wave.
    ink.r(l.x + 1., y + 6., 1., 3., 0xD49E7A);
    if !(0.56..0.75).contains(&p) {
        ink.r(r.x + 1., y + 6., 1., 3., 0xD49E7A);
    } else if (0.63..0.70).contains(&p) {
        ink.dot(r.x + 3., r.y - 1., GOLD);
        ink.dot(r.x + 4., r.y + 1., GOLD);
    }
}
fn badge(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let b = badge_origin(f);
    let x = b.x;
    let y = b.y;
    ink.r(x + 1., y, 8., 1., 0x159F65);
    ink.r(x, y + 1., 10., 6., 0x159F65);
    ink.r(x + 1., y + 7., 8., 1., 0x159F65);
    ink.r(x - 1., y + 7., 2., 1., INK);
    // Mirror the emerging strokes and the stylus together so they meet.
    for (dx, dy) in &CHECK[..written(p)] {
        ink.dot(x + dx, y + dy, 0x50DE9C);
    }
    if (0.35..0.61).contains(&p) {
        let tip = check_tip(f, p);
        ink.r(tip.x, tip.y, 3., 1., GOLD);
    }
    if (0.64..0.77).contains(&p) {
        ink.dot(x + 11., y - 1., PAPER);
        ink.dot(x + 12., y - 2., GOLD);
    }
}
fn code(ink: &mut Ink<'_>, p: f64) {
    let h = lid(p);
    ink.r(7., -2., 17., 1., INK);
    ink.r(8., -3., 15., 1., 0xB2A5C7);
    ink.r(9., -3. - h, 13., h, GREEN);
    ink.r(9., -3. - h, 13., 1., 0xC5DED1);
    if h >= 4. {
        ink.r(14., -3. - h / 2., 2., 1., PAPER);
    }
    ink.a = ink.a.min(fade(p, 0.29, 0.76));
    if ink.a == 0 {
        return;
    }
    ink.r(9., -27., 15., 11., INK);
    ink.r(9., -27., 15., 2., 0x637187);
    ink.dot(10., -27., PINK);
    ink.dot(12., -27., GOLD);
    for (n, start) in [0.36, 0.43, 0.51, 0.60].into_iter().enumerate() {
        if p >= start {
            ink.r(
                11. + (n % 2) as f64,
                -24. + n as f64 * 2.,
                6. + (n % 3) as f64,
                1.,
                GREEN,
            );
        }
    }
    if (0.67..0.75).contains(&p) {
        ink.tick(17., -31.);
    }
}
pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64) {
    let p = phase(t, d);
    let (start, end) = match id {
        70 => (0.13, 0.91),
        71 => (0.18, 0.91),
        72 => (0.14, 0.91),
        73 => (0.14, 0.91),
        74 => (0.13, 0.94),
        _ => return,
    };
    let a = fade(p, start, end);
    if a == 0 {
        return;
    }
    let mut ink = Ink { c, facing, a };
    let f = frame(id, t, d);
    match id {
        70 => avatar(&mut ink, p),
        71 => tree(&mut ink, p),
        72 => welcome(&mut ink, &f, p),
        73 => badge(&mut ink, &f, p),
        74 => code(&mut ink, p),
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
    fn art(id: usize, p: f64) -> Canvas {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw(&mut c, id, p, 1., 1.);
        c
    }
    fn at(c: &Canvas, x: f64, y: f64) -> u32 {
        let ix = (FEET_X + x * UNIT) as usize;
        let iy = (FEET_Y + y * UNIT) as usize;
        c.pixels[iy * WIDTH + ix] & 0xFFFFFF
    }
    #[test]
    fn avatar_slider_follows_paw_then_commits_one_preview_change() {
        for p in [0.26, 0.42, 0.55] {
            let f = frame(70, p, 1.);
            let h = palm(&f, 0);
            assert_eq!(h.y, slider_y(p));
            assert_eq!(at(&art(70, p), -12., h.y), PAPER);
            assert_eq!(at(&art(70, p), -20., -14.), PURPLE);
        }
        assert_eq!(at(&art(70, 0.67), -20., -14.), GREEN);
    }
    #[test]
    fn tree_keeps_root_fixed_as_paw_builds_middle_then_top() {
        for (p, middle, top) in [
            (0.26, false, false),
            (0.47, true, false),
            (0.69, true, true),
        ] {
            let c = art(71, p);
            assert_eq!(at(&c, 9., -9.), BLUE);
            assert_eq!(at(&c, 13., -15.) == BLUE, middle);
            assert_eq!(at(&c, 16., -21.) == GREEN, top);
            let h = palm(&frame(71, p, 1.), 1);
            assert!(
                at(&c, h.x, h.y) != 0 || at(&c, h.x + 1., h.y) != 0,
                "lost the node at {p}"
            );
        }
    }
    #[test]
    fn rolled_banner_hands_support_it_before_and_after_a_one_paw_wave() {
        for p in [0.29, 0.47, 0.64, 0.81] {
            let f = frame(72, p, 1.);
            let c = art(72, p);
            let l = palm(&f, 0);
            let r = palm(&f, 1);
            assert_eq!(l.y, banner_bottom(p));
            assert_eq!(at(&c, l.x + 1., l.y), 0xD49E7A);
            if p == 0.64 {
                assert_ne!(at(&c, r.x + 1., l.y), 0xD49E7A);
                assert_eq!(at(&c, -13., l.y - 7.), 0x95406D);
            } else {
                assert_eq!(r.y, l.y);
                assert_eq!(at(&c, r.x + 1., r.y), 0xD49E7A);
            }
        }
    }
    #[test]
    fn badge_grip_and_opposite_stylus_have_separate_roles() {
        for p in [0.38, 0.46, 0.55, 0.59] {
            let f = frame(73, p, 1.);
            let holder = palm(&f, 0);
            let tip = check_tip(&f, p);
            let marker = palm(&f, 1);
            let c = art(73, p);
            assert_eq!(at(&c, holder.x, holder.y - 1.), INK);
            assert_eq!(at(&c, tip.x, tip.y), GOLD);
            assert_eq!((tip.x + 2., tip.y), (marker.x, marker.y));
        }
        let result = 0.72;
        let f = frame(73, result, 1.);
        let orig = badge_origin(&f);
        let c = art(73, result);
        for (dx, dy) in CHECK {
            assert_eq!(at(&c, orig.x + dx, orig.y + dy), 0x50DE9C);
        }
    }
    #[test]
    fn code_lid_has_a_fixed_hinge_and_paws_alternate_at_the_keys() {
        for p in [0.24, 0.26, 0.78, 0.83] {
            let f = frame(74, p, 1.);
            let right = palm(&f, 1);
            let c = art(74, p);
            assert_eq!(right.y, -3. - lid(p));
            assert_eq!(at(&c, right.x, right.y), 0xC5DED1);
            assert_eq!(at(&c, 9., -2.), INK);
        }
        let a = frame(74, 0.43, 1.);
        let b = frame(74, 0.51, 1.);
        assert!(palm(&a, 0).y < palm(&a, 1).y && palm(&b, 0).y > palm(&b, 1).y);
        assert_eq!(at(&art(74, 0.68), 17., -30.), GREEN);
        assert_eq!(at(&art(74, 0.79), 10., -25.), 0);
    }
    #[test]
    fn exact_gallery_color_mask_remains_on_support_in_both_directions() {
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
        pet.body_color = 0x609BD5;
        let pal = Palette::from_rgb(pet.body_color);
        let colors = [pal.body, pal.shadow, pal.highlight];
        for spec in &CATALOG[70..75] {
            for facing in [-1., 1.] {
                pet.state = State::Activity;
                pet.activity = Some(spec.id);
                pet.facing = facing;
                for ms in (0..(spec.duration * 1000.).round() as u32).step_by(83) {
                    pet.time = ms as f64 / 1000.;
                    pet.state_time = pet.time;
                    let f = renderer.frame(&pet, false);
                    let mut mask = f
                        .pixels
                        .iter()
                        .map(|px| colors.contains(px))
                        .collect::<Vec<_>>();
                    let root = mask.iter().position(|&on| on).expect("actor");
                    mask[root] = false;
                    let mut stack = vec![root];
                    while let Some(i) = stack.pop() {
                        for (next, valid) in [
                            (i.wrapping_sub(1), i % WIDTH > 0),
                            (i + 1, i % WIDTH < WIDTH - 1),
                            (i.wrapping_sub(WIDTH), i >= WIDTH),
                            (i + WIDTH, i < WIDTH * (HEIGHT - 1)),
                        ] {
                            if valid && mask[next] {
                                mask[next] = false;
                                stack.push(next);
                            }
                        }
                    }
                    assert!(
                        !mask.iter().any(|&on| on),
                        "detached actor {} {ms} {facing}",
                        spec.slug
                    );
                    assert!(
                        f.pixels[FEET_Y as usize * WIDTH..]
                            .iter()
                            .all(|&px| px == 0),
                        "below support {} {ms} {facing}",
                        spec.slug
                    );
                }
            }
        }
    }
}
