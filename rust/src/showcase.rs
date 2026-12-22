//! The three procedural Gallery specials. They animate the pixel body and
//! local props only; the desktop position still belongs to the pet engine.
use crate::{
    render::{pose_time, Canvas, FEET_X, FEET_Y, UNIT},
    Vec2,
};

pub(crate) const FLAG: usize = 75;
pub(crate) const CONFETTI: usize = 76;
pub(crate) const GYM: usize = 77;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub body_x: f64,
    pub bob: f64,
    pub hands: [Vec2; 2],
    pub lifted_pair: Option<usize>,
}

#[derive(Clone, Copy)]
struct Key(f64, f64, f64, (f64, f64), (f64, f64));

const fn rest(at: f64) -> Key {
    Key(at, 0., 0., (-8., -8.), (6., -8.))
}

const LIFT_FLAG: &[Key] = &[
    rest(0.00),
    rest(0.06),
    Key(0.18, 1., 2., (-7., -6.), (8., -5.)),
    Key(0.22, 1., 2., (-7., -6.), (8., -5.)),
    Key(0.33, 1., 1., (-6., -7.), (9., -7.)),
    Key(0.43, 0., 0., (-6., -9.), (9., -11.)),
    Key(0.49, -1., 0., (-7., -8.), (9., -12.)),
    Key(0.55, 0., 1., (-6., -7.), (10., -11.)),
    Key(0.64, 1., 0., (-6., -9.), (10., -11.)),
    Key(0.71, 0., 0., (-7., -8.), (9., -10.)),
    Key(0.80, 0., 1., (-7., -7.), (9., -8.)),
    Key(0.86, 1., 2., (-7., -6.), (8., -5.)),
    Key(0.90, 1., 2., (-7., -6.), (8., -5.)),
    rest(0.97),
    rest(1.00),
];

const STOMPS: [usize; 2] = [18, 36];
const STOMP: &[Key] = &[
    rest(0.00),
    rest(0.06),
    Key(0.16, -1., 2., (-6., -6.), (6., -6.)),
    Key(0.23, -1., 0., (-7., -7.), (8., -12.)),
    Key(0.27, -1., -1., (-7., -8.), (8., -12.)),
    Key(0.30, 1., 2., (-7., -6.), (8., -7.)),
    Key(0.36, 1., 1., (-7., -7.), (8., -7.)),
    Key(0.44, 1., 1., (-7., -6.), (7., -6.)),
    Key(0.51, 1., 0., (-10., -10.), (6., -7.)),
    Key(0.55, 1., -1., (-9., -12.), (7., -7.)),
    Key(0.60, -1., 2., (-9., -7.), (6., -6.)),
    Key(0.65, -1., 2., (-8., -6.), (6., -5.)),
    Key(0.73, -1., 1., (-7., -8.), (6., -7.)),
    Key(0.83, 0., 0., (-7., -7.), (7., -7.)),
    rest(0.92),
    rest(1.00),
];

const CURL: &[Key] = &[
    rest(0.00),
    rest(0.06),
    Key(0.13, 1., 2., (-6., -5.), (8., -5.)),
    Key(0.17, 1., 2., (-6., -5.), (8., -5.)),
    Key(0.24, 1., 1., (-5., -5.), (10., -8.)),
    Key(0.30, 0., 0., (-6., -6.), (11., -10.)),
    Key(0.35, -1., 0., (-7., -7.), (11., -14.)),
    Key(0.40, -1., 0., (-7., -7.), (11., -14.)),
    Key(0.47, 0., 1., (-6., -6.), (11., -10.)),
    Key(0.52, 1., 2., (-6., -5.), (9., -7.)),
    Key(0.55, 1., 2., (-6., -5.), (9., -7.)),
    Key(0.61, 0., 1., (-6., -6.), (11., -10.)),
    Key(0.66, -1., 1., (-7., -7.), (11., -15.)),
    Key(0.72, -1., 0., (-7., -7.), (11., -14.)),
    Key(0.77, 0., 1., (-6., -6.), (11., -10.)),
    Key(0.81, 1., 1., (-6., -6.), (9., -7.)),
    Key(0.86, 1., 2., (-6., -5.), (8., -5.)),
    Key(0.89, 1., 2., (-6., -5.), (8., -5.)),
    Key(0.92, 0., 1., (-7., -6.), (7., -6.)),
    rest(0.97),
    rest(1.00),
];

fn tick(t: f64) -> usize {
    (pose_time(t) * 12.0 + 1e-8).floor() as usize
}

fn ease(q: f64, a: f64, b: f64) -> f64 {
    let u = ((q - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub(crate) fn pose(id: usize, time: f64) -> Option<Pose> {
    let keys = match id {
        FLAG => LIFT_FLAG,
        CONFETTI => STOMP,
        GYM => CURL,
        _ => return None,
    };
    let t = pose_time(time);
    let q = (t / crate::activities::CATALOG[id].duration).clamp(0., 1.);
    let pair = keys.windows(2).find(|pair| q <= pair[1].0)?;
    let (Key(a, sa, ba, la, ra), Key(b, sb, bb, lb, rb)) = (pair[0], pair[1]);
    let u = ease(q, a, b);
    let blend = |a: f64, b: f64| (a + (b - a) * u).round();
    let beat = tick(t);
    Some(Pose {
        body_x: blend(sa, sb),
        bob: blend(ba, bb),
        hands: [
            Vec2::new(blend(la.0, lb.0), blend(la.1, lb.1)),
            Vec2::new(blend(ra.0, rb.0), blend(ra.1, rb.1)),
        ],
        lifted_pair: if id == CONFETTI && (12..STOMPS[0]).contains(&beat) {
            Some(1)
        } else if id == CONFETTI && (29..STOMPS[1]).contains(&beat) {
            Some(0)
        } else {
            None
        },
    })
}

fn held(p: Pose) -> Vec2 {
    Vec2::new(p.hands[1].x + p.body_x + 1., p.hands[1].y + p.bob + 1.)
}

fn flag_origin(p: Pose, q: f64) -> Vec2 {
    if (0.205..0.895).contains(&q) {
        held(p)
    } else {
        Vec2::new(10., -2.)
    }
}

fn weight_origin(p: Pose, q: f64) -> Vec2 {
    if (0.16..0.885).contains(&q) {
        held(p)
    } else {
        Vec2::new(10., -2.)
    }
}

struct Brush<'a> {
    c: &'a mut Canvas,
    facing: f64,
    opacity: u32,
}

impl Brush<'_> {
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, rgb: u32) {
        let x = if self.facing < 0. { -x - w } else { x };
        self.c.rect(
            FEET_X + x * UNIT,
            FEET_Y + y * UNIT,
            w * UNIT,
            h * UNIT,
            self.opacity << 24 | rgb,
        );
    }
    fn dot(&mut self, x: f64, y: f64, rgb: u32) {
        self.rect(x, y, 1., 1., rgb);
    }
    /// Orthogonal join cells keep the pole solid at every intermediate tilt.
    fn rigid(&mut self, a: Vec2, b: Vec2, rgb: u32) {
        let (mut x, mut y) = (a.x as i32, a.y as i32);
        let (tx, ty) = (b.x as i32, b.y as i32);
        let dx = (tx - x).abs();
        let dy = -(ty - y).abs();
        let sx = (tx - x).signum();
        let sy = (ty - y).signum();
        let mut err = dx + dy;
        loop {
            self.dot(f64::from(x), f64::from(y), rgb);
            if (x, y) == (tx, ty) {
                break;
            }
            let prev_y = y;
            let twice = 2 * err;
            if twice >= dy {
                err += dy;
                x += sx;
            }
            if twice <= dx {
                err += dx;
                y += sy;
            }
            if prev_y != y && dx != 0 {
                self.dot(f64::from(x), f64::from(prev_y), rgb);
            }
        }
    }
}

fn paint_flag(b: &mut Brush<'_>, p: Pose, t: f64, q: f64) {
    let grip = flag_origin(p, q);
    let upright = ease(q, 0.23, 0.43) * (1. - ease(q, 0.71, 0.87));
    let wave = ((t - 2.2) * 5.).sin() * upright;
    let tilt = (5. * (1. - upright) + 2. * wave).round();
    let top = Vec2::new(grip.x + tilt, grip.y - 7. - (5. * upright).round());
    let butt = Vec2::new(grip.x - (tilt / 3.).round(), (grip.y + 4.).min(-1.));
    b.rigid(top, grip, 0xB88760);
    b.rigid(grip, butt, 0xB88760);
    b.dot(top.x, top.y, 0xFFE8AF);
    let width = 2 + (8. * upright).round() as i32;
    for col in 0..width {
        let x = f64::from(col);
        let ripple = if col == 0 {
            0.
        } else {
            ((t * 7. - x * 0.78).sin() * upright).round()
        };
        let h = if col >= width - 2 && width >= 7 {
            3.
        } else {
            5.
        };
        let y = top.y + ripple;
        b.rect(top.x + 1. + x, y, 1., h, 0xBA6978);
        if h > 3. {
            b.dot(top.x + 1. + x, y + 1., 0xF2BD74);
        }
        if (3..=5).contains(&col) && width >= 8 {
            b.dot(top.x + 1. + x, y + 2., 0xFFF0BC);
        }
    }
}

fn paint_stomp(b: &mut Brush<'_>, time: f64) {
    let stamp = tick(time);
    for (n, impact) in STOMPS.into_iter().enumerate() {
        let side = if n == 0 { 1. } else { -1. };
        let anchor = if n == 0 { 4. } else { -5. };
        if stamp < impact {
            if stamp + 9 >= impact {
                // The little floor packet anticipates which foot will hit.
                // It doesn't throw any paper until the toe actually lands.
                b.rect(anchor + 2. * side - 1., -1., 3., 1., 0x775E7C);
                if stamp + 4 >= impact {
                    b.rect(anchor + 2. * side - 1., -2., 2., 1., 0x947A9E);
                }
            }
            continue;
        }
        let age = stamp - impact;
        if age >= 15 {
            continue;
        }
        let u = age as f64;
        if age < 5 {
            let x = anchor + side * (u + 2.);
            b.rect(x - 1., -1., 2., 1., 0xE7AB69);
            b.dot(anchor + side * (u + 6.), -1., 0x886A9E);
        }
        for (k, (dx, launch_y, arc, col)) in [
            (1., -2., 9., 0xF4BA72),
            (4., -3., 7., 0x72D9B6),
            (6., -2., 4., 0xF195AA),
            (2., -4., 12., 0xA895EC),
            (8., -2., 7., 0xFFE0A2),
        ]
        .into_iter()
        .enumerate()
        {
            let flight = 7 + k;
            let fade = age.saturating_sub(flight);
            if fade > 2 {
                continue;
            }
            let flight_age = age.min(flight) as f64;
            let l = flight_age / flight as f64;
            let y = (launch_y * (1. - l) - l - arc * 4. * l * (1. - l)).round();
            let x = anchor + side * (dx + flight_age * (0.34 + k as f64 * 0.09)).round();
            let alpha = b.opacity;
            b.opacity = alpha.min((3 - fade as u32) * 85);
            b.dot(x, y, col);
            if age < 4 && k.is_multiple_of(2) {
                b.dot(x + side, y, col);
            }
            b.opacity = alpha;
        }
    }
}

fn paint_weight(b: &mut Brush<'_>, p: Pose, q: f64) {
    let at = weight_origin(p, q);
    let x = at.x;
    let y = at.y;
    b.rect(x - 3., y, 9., 1., 0xADADC1);
    for (dx, inset) in [(-3., 0.), (3., 2.)] {
        b.rect(x + dx, y - 2., 3., 4., 0x4D5575);
        b.rect(x + dx + inset, y - 2., 1., 4., 0x8FA5B1);
        b.rect(x + dx + 1., y - 1., 1., 2., 0xA4C6C3);
    }
    if (0.865..0.90).contains(&q) {
        b.dot(x + 7., -1., 0xB8A892);
    }
}

pub(crate) fn draw(c: &mut Canvas, id: usize, elapsed: f64, facing: f64, duration: f64) {
    let time = pose_time(elapsed);
    if !time.is_finite() || duration <= 0. || time <= 0. || time >= duration {
        return;
    }
    let Some(p) = pose(id, time) else {
        return;
    };
    let q = time / duration;
    let strength = match id {
        CONFETTI => 1.,
        _ => ease(q, 0.07, 0.17) * (1. - ease(q, 0.90, 0.97)),
    };
    let opacity = (strength * 3.).round() as u32 * 85;
    if opacity == 0 {
        return;
    }
    let mut b = Brush { c, facing, opacity };
    match id {
        FLAG => paint_flag(&mut b, p, time, q),
        CONFETTI => paint_stomp(&mut b, time),
        GYM => paint_weight(&mut b, p, q),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::{Pet, Skin, State},
        render::{Renderer, HEIGHT, WIDTH},
    };

    #[test]
    fn props_mirror_hold_each_pose_tick_and_never_paint_below_floor() {
        for id in FLAG..=GYM {
            let duration = crate::activities::CATALOG[id].duration;
            for t in [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 4.75, 5.5, 6.75, 7.5] {
                let mut right = Canvas::new(WIDTH, HEIGHT);
                let mut left = Canvas::new(WIDTH, HEIGHT);
                let mut held = Canvas::new(WIDTH, HEIGHT);
                draw(&mut right, id, t, 1., duration);
                draw(&mut left, id, t, -1., duration);
                draw(&mut held, id, t + 0.02, 1., duration);
                assert_eq!(right.pixels, held.pixels);
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        assert_eq!(
                            right.pixels[y * WIDTH + x],
                            left.pixels[y * WIDTH + WIDTH - 1 - x],
                            "mirror {id} at {t}"
                        );
                    }
                }
                assert!(right.pixels[(FEET_Y as usize) * WIDTH..]
                    .iter()
                    .all(|&p| p == 0));
            }
        }
    }

    fn solid(c: &Canvas) -> bool {
        let Some(first) = c.pixels.iter().position(|&v| v != 0) else {
            return false;
        };
        let mut work = vec![(first % WIDTH, first / WIDTH)];
        let mut seen = vec![false; c.pixels.len()];
        seen[first] = true;
        let mut count = 0;
        while let Some((x, y)) = work.pop() {
            count += 1;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let x = x.saturating_add_signed(dx);
                let y = y.saturating_add_signed(dy);
                if x < WIDTH && y < HEIGHT && !seen[y * WIDTH + x] && c.pixels[y * WIDTH + x] != 0 {
                    seen[y * WIDTH + x] = true;
                    work.push((x, y));
                }
            }
        }
        c.pixels.iter().filter(|&&v| v != 0).count() == count
    }

    #[test]
    fn flag_staff_is_solid_and_remains_inside_the_carrying_palm_in_both_facings() {
        let duration = crate::activities::CATALOG[FLAG].duration;
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Activity;
        pet.activity = crate::activities::ActivityId::new(FLAG);
        let mut checked = 0;
        for facing in [-1., 1.] {
            pet.facing = facing;
            for frame in 1..72 {
                let t = frame as f64 / 12.;
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c, FLAG, t, facing, duration);
                if c.pixels.iter().all(|&v| v == 0) {
                    continue;
                }
                assert!(solid(&c), "torn banner or staff at {t}/{facing}");
                let q = t / duration;
                if !(0.22..0.86).contains(&q) {
                    continue;
                }
                let h = flag_origin(pose(FLAG, t).unwrap(), q);
                let x = (FEET_X + facing * (h.x + 0.5) * UNIT).floor() as usize;
                let y = (FEET_Y + (h.y + 0.5) * UNIT).floor() as usize;
                assert_ne!(c.pixels[y * WIDTH + x], 0, "held pole lost contact");
                pet.time = t;
                pet.state_time = t;
                assert_eq!(
                    renderer.frame(&pet, false).pixels[y * WIDTH + x],
                    0xFFD97757,
                    "palm should occlude pole"
                );
                checked += 1;
            }
        }
        assert!(checked >= 80);
    }

    #[test]
    fn confetti_begins_on_each_planted_impact_then_clears_before_the_long_rest() {
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Activity;
        pet.activity = crate::activities::ActivityId::new(CONFETTI);
        for facing in [-1., 1.] {
            pet.facing = facing;
            for (n, impact) in STOMPS.into_iter().enumerate() {
                let side = 1 - n;
                let x = if n == 0 { 4.5 } else { -4.5 };
                let x = (FEET_X + facing * x * UNIT).floor() as usize;
                for d in [-1, 0] {
                    let stamp = (impact as i32 + d) as f64 / 12.;
                    pet.time = stamp;
                    pet.state_time = stamp;
                    let f = pose(CONFETTI, stamp).unwrap();
                    assert_eq!(f.lifted_pair, if d < 0 { Some(side) } else { None });
                    let mut c = Canvas::new(WIDTH, HEIGHT);
                    draw(&mut c, CONFETTI, stamp, facing, 5.);
                    let ground = (FEET_Y as usize - 1) * WIDTH;
                    assert_eq!(
                        c.pixels[ground..ground + WIDTH].contains(&0xFFE7AB69),
                        d == 0
                    );
                    assert_eq!(
                        renderer.frame(&pet, false).pixels[ground + x] == 0xFFB85C3E,
                        d == 0
                    );
                }
            }
        }
        for i in 55..60 {
            let t = i as f64 / 12.;
            let p = pose(CONFETTI, t).unwrap();
            assert_eq!((p.body_x, p.bob, p.lifted_pair), (0., 0., None));
            assert_eq!(p.hands, [Vec2::new(-8., -8.), Vec2::new(6., -8.)]);
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, CONFETTI, t, 1., 5.);
            assert!(c.pixels.iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn weighted_curl_stays_grounded_until_grip_then_moves_twice_and_releases_only_after_put_down() {
        let mut ascents = 0;
        let mut on_top = false;
        let mut high_ticks = 0;
        for frame in 0..96 {
            let t = frame as f64 / 12.;
            let q = t / 8.;
            let p = pose(GYM, t).unwrap();
            let anchor = weight_origin(p, q);
            let top = anchor.y <= -12.;
            ascents += usize::from(top && !on_top);
            high_ticks += usize::from(top);
            on_top = top;
            assert_eq!(p.lifted_pair, None);
            assert!(anchor.y <= -2., "weight below floor at {t}");
            if !(0.17..0.86).contains(&q) {
                assert_eq!(anchor, Vec2::new(10., -2.));
            }
        }
        assert_eq!(ascents, 2);
        assert!(
            high_ticks >= 9,
            "both loads must read as held before lowering"
        );
        assert_eq!(
            weight_origin(pose(GYM, 7.1).unwrap(), 7.1 / 8.),
            Vec2::new(10., -2.)
        );
    }

    #[test]
    fn residual_world_squash_does_not_separate_activity_hands_and_props() {
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Activity;
        for id in FLAG..=GYM {
            for facing in [-1., 1.] {
                for t in [0.75, 1.5, 2.5, 4.5] {
                    pet.activity = crate::activities::ActivityId::new(id);
                    pet.facing = facing;
                    pet.time = t;
                    pet.state_time = t;
                    pet.squash = 0.0;
                    let normal = renderer.frame(&pet, false).pixels.clone();
                    pet.squash = 1.0;
                    assert_eq!(normal, renderer.frame(&pet, false).pixels);
                }
            }
        }
    }
}
