//! Gallery 41–45: authored one-off actions; these only draw props and drive the common actor rig.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

const PAPER: u32 = 0xEDE0B9;
const BLUE: u32 = 0x668ED4;
const GREEN: u32 = 0x63C493;
const PINK: u32 = 0xDE78A8;
const INK: u32 = 0x44506C;
const PURPLE: u32 = 0x9873D2;
const GOLD: u32 = 0xE7BF57;
const REST: [f64; 8] = [0., 0., -8., -8., 6., -8., 0., 0.];
const GLOW: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.10, [0., 1., -7., -6., 5., -6., 0., 1.]),
    (0.24, [0., 2., -4., -9., 2., -9., 0., 2.]),
    (0.34, [0., 0., -6., -13., 4., -13., 0., -1.]),
    (0.49, [0., -1., -13., -17., 11., -17., 0., -2.]),
    (0.61, [0., 0., -12., -14., 10., -14., 0., -1.]),
    (0.76, [0., 1., -7., -9., 5., -9., 0., 1.]),
    (0.94, REST),
];
const SERVER: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.12, [-1., 1., -7., -6., 5., -8., -2., 1.]),
    (0.25, [-1., 0., -11., -10., 6., -8., -2., -1.]),
    (0.33, [0., 0., -10., -12., 6., -9., -1., -1.]),
    (0.43, [0., -1., -7., -10., 7., -13., 1., -2.]),
    (0.53, [1., 0., -7., -8., 6., -10., 2., 0.]),
    (0.64, [1., 0., -8., -8., 11., -10., 2., -1.]),
    (0.73, [0., -1., -8., -10., 9., -13., 2., -2.]),
    (0.86, [0., 1., -8., -7., 6., -8., 1., 0.]),
    (0.94, REST),
];
const PLACARD: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.12, [0., 2., -7., -5., 5., -5., 0., 2.]),
    (0.29, [0., 1., -8., -12., 6., -12., 0., -1.]),
    (0.41, [0., -1., -10., -17., 8., -17., 0., -2.]),
    (0.53, [0., 0., -10., -16., 8., -16., 2., 0.]),
    (0.64, [0., 1., -10., -16., 8., -16., -2., 0.]),
    (0.73, [0., 0., -9., -13., 7., -13., 0., 1.]),
    (0.86, [0., 1., -7., -6., 5., -6., 0., 2.]),
    (0.96, REST),
];
const LAB: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.11, [0., 2., -9., -6., 8., -6., 0., 2.]),
    (0.22, [0., 0., -10., -8., 9., -8., 2., 0.]),
    (0.35, [-1., 0., -10., -8., 1., -14., -2., -1.]),
    (0.44, [-1., 0., -10., -8., -2., -16., -2., -2.]),
    (0.57, [-1., 1., -10., -9., -2., -17., -2., -1.]),
    (0.66, [0., 0., -10., -8., 2., -13., -2., 0.]),
    (0.73, [0., -1., -9., -9., 9., -9., -1., -2.]),
    (0.84, [0., 2., -9., -6., 8., -6., 0., 2.]),
    (0.96, REST),
];
const LIFT: &[(f64, [f64; 8])] = &[
    (0.00, REST),
    (0.10, [0., 2., -9., -5., 7., -5., 0., 2.]),
    (0.24, [0., 3., -10., -6., 8., -6., 0., 2.]),
    (0.35, [0., 1., -10., -9., 8., -9., 0., 0.]),
    (0.48, [0., -1., -10., -21., 8., -21., 0., -2.]),
    (0.59, [0., 0., -10., -20., 8., -20., 0., -2.]),
    (0.69, [0., 1., -10., -16., 8., -16., 0., -1.]),
    (0.78, [0., 2., -10., -8., 8., -8., 0., 1.]),
    (0.88, [0., 3., -10., -6., 8., -6., 0., 2.]),
    (0.97, REST),
];
pub(super) fn owns(id: usize) -> bool {
    (40..=44).contains(&id)
}
fn progress(t: f64, d: f64) -> f64 {
    if d > 0.0 {
        (t / d).clamp(0., 1.)
    } else {
        1.
    }
}
fn sample<const N: usize>(keys: &[(f64, [f64; N])], p: f64) -> [f64; N] {
    let (a, first) = keys[0];
    if p <= a {
        return first;
    }
    for w in keys.windows(2) {
        let [(a, v), (b, next)] = [w[0], w[1]];
        if p <= b {
            let t = (p - a) / (b - a);
            let s = t * t * (3. - 2. * t);
            return std::array::from_fn(|i| (v[i] + (next[i] - v[i]) * s).round());
        }
    }
    keys[keys.len() - 1].1
}
pub(super) fn height(p: f64) -> f64 {
    sample(
        &[
            (0.09, [-4.]),
            (0.24, [-4.]),
            (0.35, [-8.]),
            (0.48, [-21.]),
            (0.60, [-20.]),
            (0.71, [-14.]),
            (0.81, [-6.]),
            (0.89, [-4.]),
        ],
        p,
    )[0]
}
pub(super) fn frame(id: usize, time: f64, duration: f64) -> Frame {
    let p = progress(time, duration);
    let mut f = Frame::neutral();
    let track = match id {
        40 => GLOW,
        41 => SERVER,
        42 => PLACARD,
        43 => LAB,
        44 => LIFT,
        _ => return f,
    };
    let [dx, bob, lx, ly, rx, ry, gx, gy] = sample(track, p);
    f.body.body_x = dx;
    f.body.bob = bob;
    f.body.hands = [Vec2::new(lx, ly), Vec2::new(rx, ry)];
    f.gaze = Vec2::new(gx, gy);
    if id == 44 && (0.13..0.89).contains(&p) {
        let y = height(p) - 1. - bob;
        f.body.hands = [Vec2::new(-10., y), Vec2::new(8., y)];
    }
    f
}
fn palm(f: &Frame, side: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[side].x + f.body.body_x,
        f.body.hands[side].y + f.body.bob,
    )
}
fn alpha(p: f64, start: f64, end: f64) -> u32 {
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
    fn check(&mut self, x: f64, y: f64) {
        for (dx, dy) in [(0., 1.), (1., 2.), (2., 1.), (3., 0.), (4., -1.)] {
            self.dot(x + dx, y + dy, GREEN);
        }
    }
}
fn glow(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let a = palm(f, 0);
    let b = palm(f, 1);
    let rank = sample(
        &[
            (0.15, [0.]),
            (0.25, [2.]),
            (0.48, [10.]),
            (0.62, [9.]),
            (0.82, [0.]),
        ],
        p,
    )[0];
    let l = if rank > 3. { a.x - 2. } else { a.x + 2. };
    let r = if rank > 3. { b.x + 2. } else { b.x - 1. };
    ink.r(l, a.y - 3., 2., 1., PAPER);
    ink.r(r, b.y - 3., 2., 1., PAPER);
    // The seeds separate into a shallow arc and return as the palms close.
    if rank >= 2. {
        let top_y = -14. - rank;
        for (x, y, w) in [
            (-rank - 2., top_y + 4., 2.),
            (-rank / 2., top_y + 1., 2.),
            (-1., top_y, 2.),
            (rank / 2. - 1., top_y + 1., 2.),
            (rank, top_y + 4., 2.),
        ] {
            ink.r(x.round(), y, w, 1., 0xD3CFCD);
        }
        if (0.44..0.62).contains(&p) {
            ink.dot(-rank - 3., top_y + 6., GOLD);
            ink.dot(rank + 2., top_y + 6., GOLD);
        }
    }
}
const PORTS: [(f64, f64, f64, f64, u32); 3] = [
    (0.13, 0.265, -20., -17., BLUE),
    (0.34, 0.445, -4., -23., GREEN),
    (0.52, 0.655, 11., -18., PURPLE),
];
fn servers(ink: &mut Ink<'_>, p: f64) {
    let original = ink.a;
    for (i, (entry, seat, x, y, tint)) in PORTS.into_iter().enumerate() {
        if p < entry {
            continue;
        }
        ink.a = original.min(alpha(p, entry, 0.90));
        let lit = p >= seat;
        let port = x + 5.;
        let low = if i == 1 { -12. } else { -10. };
        ink.r(x, y, 9., 5., tint);
        ink.r(x + 1., y + 1., 5., 1., PAPER);
        ink.r(x + 1., y + 3., 3., 1., INK);
        ink.dot(x + 7., y + 3., if lit { GOLD } else { INK });
        let count = sample(&[(entry, [1.]), (seat, [low - y - 5.])], p)[0];
        ink.r(port, y + 5., 1., count, INK);
        if lit {
            let (x0, x1) = match i {
                0 => (port, -10.),
                1 => (port, 8.),
                _ => (8., port),
            };
            ink.r(x0, low, (x1 - x0).max(1.), 1., tint);
            ink.dot(x1, low, GOLD);
        }
    }
    ink.a = original;
    if (0.71..0.85).contains(&p) {
        ink.check(-3., -30.);
    }
}
fn sign(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let l = palm(f, 0);
    let r = palm(f, 1);
    let w = sample(
        &[
            (0.13, [17.]),
            (0.26, [18.]),
            (0.42, [41.]),
            (0.70, [41.]),
            (0.86, [18.]),
        ],
        p,
    )[0];
    let x = -(w / 2.).floor();
    let bottom = l.y;
    let y = bottom - 8.;
    ink.r(x, y, w, 7., 0xE9459B);
    ink.r(x, y, w, 1., PINK);
    // The two short dowels start inside the board and terminate inside each hand.
    ink.r(l.x + 1., bottom - 2., 1., 3., 0xAC875D);
    ink.r(r.x + 1., bottom - 2., 1., 3., 0xAC875D);
    if w >= 40. {
        super::simple::draw_dependency_lettering(ink.c, ink.facing, ink.a, y + 1.);
    } else if w > 21. {
        ink.r(x + 3., y + 3., w - 6., 1., GOLD);
    }
}
const GLASS: u32 = 0xA6C8CA;
fn flask(ink: &mut Ink<'_>, anchor: Vec2, fill: f64, color: u32) {
    ink.r(anchor.x - 3., anchor.y - 3., 7., 4., GLASS);
    ink.r(anchor.x - 1., anchor.y - 6., 3., 4., GLASS);
    ink.r(anchor.x - 2., anchor.y - 6., 5., 1., INK);
    if fill > 0. {
        ink.r(anchor.x - 2., anchor.y - fill, 5., fill, color);
    }
}
fn pour(ink: &mut Ink<'_>, l: Vec2, r: Vec2, p: f64) {
    let neck = Vec2::new(r.x - 4., r.y - 2.);
    let target = Vec2::new(l.x, l.y - 6.);
    ink.r(r.x - 1., r.y - 4., 6., 5., GLASS);
    ink.r(r.x - 2., r.y - 3., 2., 3., GLASS);
    ink.r(neck.x, neck.y - 1., 2., 2., GLASS);
    let fill = if p < 0.50 { 2. } else { 1. };
    ink.r(r.x, r.y - fill, 4., fill, BLUE);
    let distance = (target.x - neck.x).abs().max((target.y - neck.y).abs());
    let show = ((p - 0.41) / 0.06).clamp(0., 1.);
    let steps = distance.max(1.) as usize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        if t <= show {
            let x = (neck.x + (target.x - neck.x) * t).round();
            let y = (neck.y + (target.y - neck.y) * t - 2. * t * (1. - t)).round();
            ink.r(x, y, 1., 2., BLUE);
        }
    }
}
fn lab(ink: &mut Ink<'_>, f: &Frame, p: f64) {
    let l = palm(f, 0);
    let r = palm(f, 1);
    let fill = sample(&[(0.42, [1.]), (0.55, [3.])], p)[0];
    flask(ink, l, fill, if p > 0.53 { GREEN } else { PURPLE });
    if (0.41..0.61).contains(&p) {
        pour(ink, l, r, p);
    } else {
        flask(ink, r, if p < 0.41 { 3. } else { 1. }, BLUE);
    }
    if (0.62..0.76).contains(&p) {
        let phase = sample(&[(0.62, [0.]), (0.76, [5.])], p)[0];
        ink.dot(l.x + 1., l.y - 9. - phase, GREEN);
        ink.dot(l.x - 2., l.y - 8. - phase, GOLD);
    }
}
fn lifting(ink: &mut Ink<'_>, p: f64) {
    let h = height(p);
    ink.r(-14., h, 28., 1., 0xBCC4D2);
    for x in [-14., 11.] {
        ink.r(x, h - 2., 3., 5., BLUE);
        ink.r(x + 1., h - 3., 1., 7., INK);
        ink.dot(x + 1., h, 0xBCC4D2);
    }
    if (0.48..0.65).contains(&p) {
        ink.r(-17., h - 1., 1., 2., GOLD);
        ink.r(16., h - 1., 1., 2., GOLD);
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64) {
    let p = progress(t, d);
    let (start, end) = match id {
        40 => (0.14, 0.87),
        41 => (0.12, 0.90),
        42 => (0.13, 0.88),
        43 => (0.12, 0.90),
        44 => (0.095, 0.94),
        _ => return,
    };
    let a = alpha(p, start, end);
    if a == 0 {
        return;
    }
    let mut ink = Ink { c, facing, a };
    let f = frame(id, t, d);
    match id {
        40 => glow(&mut ink, &f, p),
        41 => servers(&mut ink, p),
        42 => sign(&mut ink, &f, p),
        43 => lab(&mut ink, &f, p),
        44 => lifting(&mut ink, p),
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
        let i = (FEET_X + x * UNIT) as usize;
        let j = (FEET_Y + y * UNIT) as usize;
        c.pixels[j * WIDTH + i] & 0xffffff
    }
    #[test]
    fn glow_opens_from_the_cupped_palms_and_contracts() {
        let p = |t| frame(40, t, 1.);
        let gather = p(0.24);
        let open = p(0.49);
        let close = p(0.76);
        let distance = |f: &Frame| palm(f, 1).x - palm(f, 0).x;
        assert!(distance(&open) > distance(&gather) + 12.);
        assert!(distance(&open) > distance(&close) + 10.);
        let left = palm(&open, 0);
        assert_eq!(at(&props(40, 0.49), left.x - 2., left.y - 3.), PAPER);
        assert!(props(40, 0.93).pixels.iter().all(|&px| px == 0));
    }
    #[test]
    fn server_ports_light_in_order_before_confirmation() {
        for (n, p) in [0.28, 0.47, 0.66].into_iter().enumerate() {
            let c = props(41, p);
            for (i, (_, _, x, y, _)) in PORTS.into_iter().enumerate() {
                assert_eq!(at(&c, x + 7., y + 3.) == GOLD, i <= n, "port {i} at {p}");
            }
            assert_eq!(at(&c, -3., -29.), 0);
        }
        assert_eq!(at(&props(41, 0.75), -3., -29.), GREEN);
    }
    #[test]
    fn both_sign_handles_share_the_palms_and_the_board_edge() {
        for p in [0.28, 0.44, 0.57, 0.72] {
            let f = frame(42, p, 1.);
            let c = props(42, p);
            for side in [0, 1] {
                let h = palm(&f, side);
                assert_eq!(at(&c, h.x + 1., h.y - 1.), 0xAC875D);
                assert_ne!(at(&c, h.x + 1., h.y - 3.), 0);
            }
        }
    }
    #[test]
    fn fluid_connects_the_tipped_neck_to_the_receiving_flask() {
        let p = 0.53;
        let f = frame(43, p, 1.);
        let left = palm(&f, 0);
        let right = palm(&f, 1);
        let c = props(43, p);
        assert_eq!(at(&c, right.x - 4., right.y - 2.), BLUE);
        assert_eq!(at(&c, left.x, left.y - 6.), BLUE);
        assert_ne!(at(&props(43, 0.68), left.x, left.y - 6.), BLUE);
    }
    #[test]
    fn heavy_bar_has_clear_support_and_one_unbroken_lift() {
        assert_eq!(height(0.21), -4.);
        assert_eq!(height(0.49), -21.);
        assert_eq!(height(0.87), -4.);
        for p in [0.21, 0.36, 0.49, 0.65, 0.85] {
            let f = frame(44, p, 1.);
            let h = height(p);
            let c = props(44, p);
            for side in [0, 1] {
                let hand = palm(&f, side);
                assert_eq!(h, hand.y + 1.);
                assert_eq!(at(&c, hand.x, h), 0xBCC4D2);
            }
            assert!(c.pixels[FEET_Y as usize * WIDTH..].iter().all(|&x| x == 0));
        }
    }
    #[test]
    fn exact_gallery_staged_actor_keeps_all_limbs_connected_and_support_clear() {
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
        pet.body_color = 0x609BD5;
        let pal = Palette::from_rgb(pet.body_color);
        let colors = [pal.body, pal.shadow, pal.highlight];
        for spec in &CATALOG[40..45] {
            for facing in [-1., 1.] {
                pet.state = State::Activity;
                pet.activity = Some(spec.id);
                pet.facing = facing;
                for tick in (0..(spec.duration * 1000.).round() as u32).step_by(83) {
                    let t = tick as f64 / 1000.;
                    pet.time = t;
                    pet.state_time = t;
                    let f = renderer.frame(&pet, false);
                    let mut mask = f
                        .pixels
                        .iter()
                        .map(|px| colors.contains(px))
                        .collect::<Vec<_>>();
                    let first = mask.iter().position(|&on| on).expect("actor");
                    mask[first] = false;
                    let mut stack = vec![first];
                    while let Some(i) = stack.pop() {
                        for (j, valid) in [
                            (i.wrapping_sub(1), i % WIDTH > 0),
                            (i + 1, i % WIDTH < WIDTH - 1),
                            (i.wrapping_sub(WIDTH), i >= WIDTH),
                            (i + WIDTH, i < WIDTH * (HEIGHT - 1)),
                        ] {
                            if valid && mask[j] {
                                mask[j] = false;
                                stack.push(j);
                            }
                        }
                    }
                    assert!(
                        !mask.iter().any(|&on| on),
                        "detached limb {} {tick} {facing}",
                        spec.slug
                    );
                    assert!(
                        f.pixels[FEET_Y as usize * WIDTH..]
                            .iter()
                            .all(|&px| px == 0),
                        "below support {} {tick} {facing}",
                        spec.slug
                    );
                }
            }
        }
    }
}
