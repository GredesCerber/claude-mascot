use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

const NAVY: u32 = 0x425671;
const TEAL: u32 = 0x65C59A;
const BLUE: u32 = 0x7597D7;
const PURPLE: u32 = 0x9C78CF;
const GOLD: u32 = 0xF0C861;
const PAPER: u32 = 0xDCE4D4;
const METAL: u32 = 0xABC3C9;
const PINK: u32 = 0xD47DAD;
type Key = (u8, [i8; 6]);
const NEUTRAL: [i8; 6] = [0, 0, -8, -8, 6, -8];
const REFRESH: &[Key] = &[
    (2, NEUTRAL),
    (6, [1, 2, -6, -6, 10, -8]),
    (10, [1, 1, -7, -7, 12, -9]),
    (13, [1, -1, -7, -9, 12, -10]),
    (17, [0, -1, -9, -15, 8, -16]),
    (21, [-1, 1, -11, -13, 8, -11]),
    (25, [-1, 2, -12, -8, 9, -5]),
    (28, [1, 1, -10, -6, 9, -7]),
    (33, [0, -1, -9, -12, 8, -12]),
    (37, [0, 1, -8, -6, 6, -6]),
    (42, NEUTRAL),
];
const REPAIR: &[Key] = &[
    (2, NEUTRAL),
    (7, [-1, 3, -11, -4, 9, -5]),
    (11, [0, 1, -10, -8, 12, -9]),
    (15, [1, -1, -9, -11, 14, -14]),
    (18, [1, 2, -9, -9, 16, -8]),
    (20, [1, 2, -9, -9, 16, -8]),
    (23, [0, -1, -10, -12, 13, -15]),
    (26, [1, 2, -9, -9, 16, -8]),
    (28, [1, 2, -9, -9, 16, -8]),
    (32, [0, 0, -8, -11, 12, -10]),
    (37, [0, 2, -10, -5, 9, -5]),
    (42, NEUTRAL),
];
const FEED: &[Key] = &[
    (2, NEUTRAL),
    (7, [-1, 1, -11, -10, 5, -7]),
    (11, [-1, -1, -13, -21, 5, -12]),
    (15, [-1, 1, -13, -17, 5, -8]),
    (19, [-1, 2, -13, -14, 4, -8]),
    (23, [-1, 0, -13, -11, 5, -12]),
    (27, [-1, 2, -13, -8, 5, -8]),
    (31, [0, 1, -11, -7, 7, -11]),
    (34, [0, -1, -9, -11, 8, -13]),
    (39, [0, 1, -8, -6, 6, -6]),
    (42, NEUTRAL),
];
const ROCKET: &[Key] = &[
    (2, NEUTRAL),
    (6, [1, 2, -7, -6, 10, -7]),
    (10, [1, 1, -7, -8, 13, -8]),
    (14, [1, 2, -7, -7, 13, -7]),
    (17, [1, 1, -7, -8, 12, -8]),
    (20, [-1, 3, -10, -12, 8, -12]),
    (23, [-1, 2, -10, -12, 8, -13]),
    (28, [0, -1, -7, -12, 9, -15]),
    (33, [1, 0, -7, -10, 10, -17]),
    (37, [0, 1, -8, -8, 7, -10]),
    (42, NEUTRAL),
];
const LOCK: &[Key] = &[
    (2, NEUTRAL),
    (7, [0, 2, 2, -5, 10, -7]),
    (11, [1, 1, 5, -5, 13, -8]),
    (16, [1, 0, 8, -8, 14, -8]),
    (20, [1, 1, 10, -8, 14, -8]),
    (23, [1, 2, 10, -8, 14, -8]),
    (27, [0, 1, 9, -8, 14, -8]),
    (31, [0, -1, 4, -9, 13, -8]),
    (36, [0, 2, 2, -5, 10, -6]),
    (42, NEUTRAL),
];

pub(super) fn owns(id: usize) -> bool {
    matches!(id, 55..=59)
}
fn progress(t: f64, a: f64, b: f64) -> f64 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    (a + (b - a) * t).round()
}
fn beat(t: f64, d: f64) -> f64 {
    if !t.is_finite() || !d.is_finite() || t <= 0.0 || d - t <= 0.17 {
        0.
    } else {
        44. * t / d
    }
}
fn alpha(t: f64, a: f64, b: f64, c: f64, d: f64) -> u32 {
    (progress(t, a, b).min(1.0 - progress(t, c, d)) * 4.).ceil() as u32 * 63
}
pub(super) fn frame(id: usize, t: f64, d: f64) -> Frame {
    let u = beat(t, d);
    let mut f = Frame::neutral();
    let keys = match id {
        55 => REFRESH,
        56 => REPAIR,
        57 => FEED,
        58 => ROCKET,
        59 => LOCK,
        _ => unreachable!(),
    };
    if let Some(pair) = keys
        .windows(2)
        .find(|k| u >= f64::from(k[0].0) && u <= f64::from(k[1].0))
    {
        let v = progress(u, f64::from(pair[0].0), f64::from(pair[1].0));
        let k = |i: usize| lerp(f64::from(pair[0].1[i]), f64::from(pair[1].1[i]), v);
        f.body.body_x = k(0);
        f.body.bob = k(1);
        f.body.hands = [
            Vec2::new(k(2) - k(0), k(3) - k(1)),
            Vec2::new(k(4) - k(0), k(5) - k(1)),
        ];
    }
    if (4.0..41.0).contains(&u) {
        f.gaze = match id {
            55 => Vec2::new(
                if u < 17. { 2. } else { -2. },
                if u < 25. { -2. } else { 1. },
            ),
            56 => Vec2::new(2., 2.),
            57 => Vec2::new(-2., lerp(-2., 2., progress(u, 11., 29.))),
            58 => Vec2::new(2., if u < 20. { 1. } else { -3. }),
            59 => Vec2::new(2., 1.),
            _ => unreachable!(),
        };
    }
    f
}
struct Paint<'a> {
    c: &'a mut Canvas,
    facing: f64,
    opacity: u32,
}
impl Paint<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        if w > 0. && h > 0. && self.opacity > 0 {
            cell(self.c, self.facing, x, y, w, h, color, self.opacity);
        }
    }
    fn star(&mut self, x: f64, y: f64, color: u32) {
        self.r(x + 1., y, 1., 3., color);
        self.r(x, y + 1., 3., 1., color);
    }
}
fn palm(f: &Frame, n: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[n].x + f.body.body_x,
        f.body.hands[n].y + f.body.bob,
    )
}
pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64, front: bool) {
    let u = beat(t, d);
    if u < 3.0 {
        return;
    }
    let mut p = Paint {
        c,
        facing,
        opacity: alpha(u, 3., 8., 36., 42.),
    };
    let f = frame(id, t, d);
    match (id, front) {
        (55, false) => refresh(&mut p, u),
        (56, false) => repair(&mut p, u, &f),
        (57, false) => feed(&mut p, u),
        (58, false) => rocket(&mut p, u),
        (59, false) => {
            lock_case(&mut p, u);
            // The closed paw must stay in front of the key's near cutout;
            // painting the key over it can erase the visible forearm bridge.
            key(&mut p, u, &f);
        }
        _ => {}
    }
}
fn refresh(p: &mut Paint<'_>, u: f64) {
    // Button press starts the relay. Both arrow heads are drawn only as their path reaches them.
    p.r(12., -10., 7., 5., NAVY);
    p.r(13., -9., 5., 3., if u < 10. { PAPER } else { TEAL });
    p.r(15., -9., 1., 3., BLUE);
    let top = progress(u, 10., 20.);
    let down = progress(u, 19., 25.);
    let bottom = progress(u, 22., 31.);
    let up = progress(u, 29., 36.);
    p.r(-15., -26., lerp(0., 30., top), 1., TEAL);
    p.r(14., -25., 1., lerp(0., 8., down), 0x87D0B3);
    if u >= 24. {
        p.r(13., -19., 3., 1., TEAL);
        p.r(14., -18., 1., 1., TEAL);
    }
    let span = lerp(0., 29., bottom);
    p.r(14. - span, -4., span, 1., TEAL);
    let rise = lerp(0., 10., up);
    p.r(-15., -4. - rise, 1., rise, 0x87D0B3);
    if u >= 34. {
        p.r(-16., -12., 3., 1., TEAL);
        p.r(-15., -13., 1., 1., TEAL);
        p.star(18., -15., TEAL);
    }
}
fn repair(p: &mut Paint<'_>, u: f64, f: &Frame) {
    let l = palm(f, 0);
    let r = palm(f, 1);
    p.r(17., -5., 8., 2., METAL);
    p.r(19., -3., 4., 2., NAVY);
    p.r(18., -1., 6., 1., NAVY);
    // The tool handles sit in the paw, the head reaches the anvil on the impact frame.
    p.r(l.x - 1., l.y - 4., 1., 5., METAL);
    p.r(l.x - 3., l.y - 6., 4., 2., METAL);
    p.r(l.x - 2., l.y - 6., 2., 1., NAVY);
    p.r(r.x + 1., r.y, 4., 1., GOLD);
    p.r(r.x + 4., r.y - 1., 2., 4., METAL);
    if (18.0..20.5).contains(&u) || (26.0..28.5).contains(&u) {
        p.star(23., -9., GOLD);
        p.r(26., -8., 1., 1., PAPER);
    }
}
fn feed_rows(u: f64) -> f64 {
    lerp(0., 11., progress(u, 10., 27.))
}
fn feed(p: &mut Paint<'_>, u: f64) {
    // Immutable viewport. The rows move under the down-going thumb.
    p.r(-25., -25., 13., 22., NAVY);
    p.r(-24., -24., 11., 20., PAPER);
    p.r(-24., -24., 11., 2., PURPLE);
    p.r(-14., -21., 1., 14., 0xAC9ABE);
    let scroll = feed_rows(u);
    p.r(-14., -21. + scroll, 1., 3., GOLD);
    for row in 0..=9 {
        let y = -20. + 3. * f64::from(row) - scroll;
        if (-20.0..=-7.0).contains(&y) {
            p.r(
                -23.,
                y,
                5. + f64::from(row % 3),
                1.,
                if row == 5 { TEAL } else { NAVY },
            );
            p.r(-23., y + 1., 3. + f64::from(row % 4), 1., PURPLE);
        }
    }
    if (28.0..35.0).contains(&u) {
        p.star(-11., -14., TEAL);
    }
}
fn rocket(p: &mut Paint<'_>, u: f64) {
    // Toy-pad switch and tail flame are stage cues, not changes to mascot physics.
    let y = -14. - lerp(0., 18., progress(u, 20., 35.));
    p.r(17., -2., 10., 1., NAVY);
    p.r(13., -8., 4., 3., BLUE);
    p.r(14., -8., 2., 1., if u < 18. { GOLD } else { TEAL });
    p.r(22., y, 2., 2., PINK);
    p.r(21., y + 2., 4., 8., PAPER);
    p.r(22., y + 4., 2., 2., BLUE);
    p.r(20., y + 7., 1., 3., PURPLE);
    p.r(25., y + 7., 1., 3., PURPLE);
    if (18.0..36.0).contains(&u) {
        p.r(22., y + 10., 2., 2., GOLD);
        if (18.0..24.0).contains(&u) {
            p.r(19., -4., 2., 1., 0x9FA8BD);
            p.r(25., -3., 2., 1., 0x9FA8BD);
        }
    } else if (11.0..18.0).contains(&u) {
        for n in 0..((18. - u) / 2.5).ceil() as usize {
            p.r(15. + n as f64 * 3., -17., 1., 1., GOLD);
        }
    }
}
fn lock_closed(u: f64) -> bool {
    u >= 23.0
}
fn lock_case(p: &mut Paint<'_>, u: f64) {
    let y = lerp(-9., -12., progress(u, 7., 16.)) + lerp(0., 3., progress(u, 31., 37.));
    p.r(16., y, 9., 7., NAVY);
    p.r(17., y + 1., 7., 5., PINK);
    p.r(18., y - 4., 5., 1., METAL);
    p.r(18., y - 3., 1., if lock_closed(u) { 3. } else { 1. }, METAL);
    p.r(22., y - 3., 1., 3., METAL);
    p.r(19., y + 3., 2., 2., PAPER);
    if lock_closed(u) && u < 32. {
        p.star(23., y - 7., TEAL);
    }
}
fn key(p: &mut Paint<'_>, u: f64, f: &Frame) {
    if !(7.0..36.0).contains(&u) {
        return;
    }
    let l = palm(f, 0);
    p.r(l.x + 1., l.y - 2., 3., 3., GOLD);
    p.r(l.x + 2., l.y - 1., 1., 1., NAVY);
    if (21.0..25.0).contains(&u) {
        p.r(l.x + 4., l.y - 1., 4., 1., GOLD);
        p.r(l.x + 6., l.y, 1., 1., GOLD);
    } else {
        p.r(l.x + 4., l.y - 2., 4., 1., GOLD);
        p.r(l.x + 7., l.y - 1., 1., 1., GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FEET_Y, HEIGHT, WIDTH};
    #[test]
    fn wave_b_actor_pixels_stay_connected_on_both_facings() {
        use crate::engine::{Pet, Skin, State};
        let mut renderer = crate::render::Renderer::new().unwrap();
        renderer.old_drawing = true;
        let rgb = 0x609BD5;
        let palette = crate::palette::Palette::from_rgb(rgb);
        let colors = [palette.body, palette.highlight, palette.shadow];
        for id in 55..=59 {
            let spec = &crate::activities::CATALOG[id];
            let mut p = Pet::new(7, Skin::Claude, Vec2::default());
            p.body_color = rgb;
            p.state = State::Activity;
            p.activity = Some(spec.id);
            for facing in [-1., 1.] {
                p.facing = facing;
                for stamp in (0..(spec.duration * 1000.).round() as u32).step_by(83) {
                    p.time = f64::from(stamp) / 1000.;
                    p.state_time = p.time;
                    let c = renderer.frame(&p, false);
                    assert!(
                        (0..HEIGHT)
                            .all(|y| c.pixels[y * WIDTH] == 0
                                && c.pixels[y * WIDTH + WIDTH - 1] == 0)
                            && c.pixels[..WIDTH].iter().all(|&px| px == 0)
                            && c.pixels[FEET_Y as usize * WIDTH..]
                                .iter()
                                .all(|&px| px == 0),
                        "clipped/off-support prop at {} {stamp}ms facing={facing}",
                        spec.slug
                    );
                    let mut mask: Vec<_> = c.pixels.iter().map(|px| colors.contains(px)).collect();
                    let expected = mask.iter().filter(|&&marked| marked).count();
                    let mut stack = vec![mask.iter().position(|&marked| marked).unwrap()];
                    mask[stack[0]] = false;
                    let mut reached = 0;
                    while let Some(i) = stack.pop() {
                        reached += 1;
                        for neighbor in [
                            i.checked_sub(WIDTH),
                            (i + WIDTH < mask.len()).then_some(i + WIDTH),
                            (!i.is_multiple_of(WIDTH)).then(|| i - 1),
                            (!(i + 1).is_multiple_of(WIDTH)).then_some(i + 1),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            if mask[neighbor] {
                                mask[neighbor] = false;
                                stack.push(neighbor);
                            }
                        }
                    }
                    assert_eq!(
                        reached, expected,
                        "detached actor at {} {stamp}ms facing={facing}",
                        spec.slug
                    );
                }
            }
        }
    }

    #[test]
    fn actual_feed_viewport_keeps_its_bounds_as_rows_scroll() {
        use crate::render::HEIGHT;
        let spec = &crate::activities::CATALOG[57];
        let frame = |beat: f64| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(
                &mut c,
                57,
                spec.duration * beat / 44.,
                1.,
                spec.duration,
                false,
            );
            c
        };
        let extents = |c: &Canvas| {
            let mut b = (WIDTH, HEIGHT, 0, 0);
            for (i, _) in c.pixels.iter().enumerate().filter(|(_, px)| **px != 0) {
                let (x, y) = (i % WIDTH, i / WIDTH);
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
            b
        };
        let before = frame(12.);
        let after = frame(25.);
        assert_ne!(
            before.pixels, after.pixels,
            "scroll must change actual props"
        );
        assert_eq!(
            extents(&before),
            extents(&after),
            "the viewport must not resize"
        );
    }

    #[test]
    fn second_wave_feed_moves_rows_and_lock_responds_after_key_approach() {
        assert_eq!(feed_rows(7.), 0.);
        assert!(feed_rows(19.) > feed_rows(14.));
        assert_eq!(feed_rows(31.), 11.);
        assert!(!lock_closed(22.));
        assert!(lock_closed(23.));
        for id in 55..=59 {
            let d = crate::activities::CATALOG[id].duration;
            let mut c = Canvas::new(280, 240);
            for t in [0., d - 0.06, d] {
                assert_eq!(frame(id, t, d).body.hands, Frame::neutral().body.hands);
                c.clear();
                draw(&mut c, id, t, 1., d, false);
                draw(&mut c, id, t, 1., d, true);
                assert!(c.pixels.iter().all(|&p| p == 0));
            }
        }
    }
}
