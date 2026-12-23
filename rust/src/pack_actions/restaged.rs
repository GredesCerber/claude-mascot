//! New choreography for the five Gallery cards 16–20.
//! Body keys, prop anchors, and release beats use the same paw-local grid.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

#[derive(Clone, Copy)]
struct Key {
    at: f64,
    shift: f64,
    bob: f64,
    l: (f64, f64),
    r: (f64, f64),
    lift: Option<usize>,
}

const fn key(
    at: f64,
    shift: f64,
    bob: f64,
    l: (f64, f64),
    r: (f64, f64),
    lift: Option<usize>,
) -> Key {
    Key {
        at,
        shift,
        bob,
        l,
        r,
        lift,
    }
}

const fn neutral(at: f64) -> Key {
    key(at, 0., 0., (-8., -8.), (6., -8.), None)
}

const RAY: &[Key] = &[
    neutral(0.),
    neutral(0.07),
    key(0.17, -1., 1., (-7., -7.), (3., -6.), None),
    key(0.33, -2., 1., (-7., -7.), (6., -10.), None),
    key(0.47, 1., -1., (-8., -7.), (8., -13.), Some(0)),
    key(0.54, -1., 0., (-8., -7.), (6., -11.), None),
    key(0.67, 0., 0., (-8., -8.), (7., -11.), None),
    key(0.82, 0., 1., (-7., -7.), (5., -6.), None),
    neutral(0.95),
    neutral(1.),
];

const HEART: &[Key] = &[
    neutral(0.),
    neutral(0.06),
    key(0.16, -1., 2., (-3., -4.), (3., -4.), None),
    key(0.30, 0., 0., (-3., -9.), (3., -9.), None),
    key(0.44, 1., -1., (-3., -13.), (3., -13.), Some(0)),
    key(0.55, 0., 0., (-6., -12.), (6., -12.), None),
    key(0.66, 0., 0., (-3., -11.), (3., -11.), None),
    key(0.79, -1., 1., (-3., -6.), (3., -6.), None),
    key(0.88, 0., 1., (-3., -4.), (3., -4.), None),
    neutral(0.96),
    neutral(1.),
];

const FRENZY: &[Key] = &[
    neutral(0.),
    neutral(0.06),
    key(0.15, -2., 1., (-5., -7.), (3., -6.), None),
    // A lower torso at each wide reach keeps even the outside paw under
    // its hip; the planted pair still transfers weight to the standing side.
    key(0.24, -2., 0., (-11., -13.), (5., -7.), Some(1)),
    key(0.34, -1., 1., (-6., -8.), (4., -7.), None),
    key(0.44, 2., 0., (-6., -6.), (11., -13.), Some(0)),
    key(0.54, 1., 2., (-5., -5.), (5., -5.), None),
    key(0.66, 0., -1., (-10., -14.), (9., -14.), Some(1)),
    key(0.76, 0., 1., (-8., -9.), (7., -9.), None),
    key(0.86, 0., 0., (-8., -7.), (7., -7.), None),
    neutral(0.96),
    neutral(1.),
];

const HOURGLASS: &[Key] = &[
    neutral(0.),
    neutral(0.06),
    key(0.18, 1., 1., (-6., -7.), (7., -6.), None),
    key(0.31, 1., 0., (2., -11.), (8., -10.), None),
    key(0.42, 0., 1., (3., -12.), (6., -12.), None),
    key(0.52, -1., -1., (-1., -9.), (8., -10.), Some(0)),
    key(0.66, 0., 0., (-5., -8.), (8., -10.), None),
    key(0.76, 0., 0., (-5., -8.), (7., -9.), None),
    key(0.86, 1., 1., (-6., -7.), (7., -6.), None),
    neutral(0.96),
    neutral(1.),
];

const PIE: &[Key] = &[
    neutral(0.),
    neutral(0.06),
    key(0.18, 2., 2., (3., -4.), (12., -4.), None),
    key(0.30, 1., 0., (1., -8.), (10., -8.), None),
    key(0.42, -1., -1., (0., -10.), (9., -10.), Some(1)),
    key(0.54, 1., 1., (2., -9.), (10., -9.), None),
    key(0.66, 0., 0., (1., -9.), (10., -9.), None),
    key(0.79, 2., 2., (3., -3.), (12., -3.), None),
    key(0.86, 2., 1., (3., -2.), (12., -2.), None),
    neutral(0.95),
    neutral(1.),
];

fn ease(t: f64) -> f64 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

pub(super) fn frame(id: usize, t: f64, duration: f64) -> Option<Frame> {
    let keys = match id {
        15 => RAY,
        16 => HEART,
        17 => FRENZY,
        18 => HOURGLASS,
        19 => PIE,
        _ => return None,
    };
    let mut f = Frame::neutral();
    if t <= 0. || t >= duration || duration <= 0. || !t.is_finite() {
        return Some(f);
    }
    let q = t / duration;
    let pair = keys.windows(2).find(|s| q <= s[1].at)?;
    let (from, to) = (pair[0], pair[1]);
    let u = ease((q - from.at) / (to.at - from.at));
    let mix = |a: f64, b: f64| (a + (b - a) * u).round();
    f.body.body_x = mix(from.shift, to.shift);
    f.body.bob = mix(from.bob, to.bob);
    f.body.hands = [
        Vec2::new(mix(from.l.0, to.l.0), mix(from.l.1, to.l.1)),
        Vec2::new(mix(from.r.0, to.r.0), mix(from.r.1, to.r.1)),
    ];
    f.body.lifted_pair = if u < 0.5 { from.lift } else { to.lift };
    f.gaze = match id {
        15 if (0.30..0.78).contains(&q) => Vec2::new(0.9, -0.7),
        16 if (0.26..0.73).contains(&q) => Vec2::new(0., -0.8),
        17 if (0.20..0.70).contains(&q) => Vec2::new(f.body.body_x.signum(), -0.4),
        18 | 19 if (0.16..0.88).contains(&q) => Vec2::new(0.8, 0.2),
        _ => Vec2::default(),
    };
    Some(f)
}

fn palm(f: &Frame, side: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[side].x + f.body.body_x,
        f.body.hands[side].y + f.body.bob,
    )
}

struct Ink<'a> {
    c: &'a mut Canvas,
    facing: f64,
    a: u32,
}
impl Ink<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, rgb: u32) {
        cell(self.c, self.facing, x, y, w, h, rgb, self.a);
    }
    fn d(&mut self, x: f64, y: f64, rgb: u32) {
        self.r(x, y, 1., 1., rgb);
    }
    fn star(&mut self, x: f64, y: f64, rgb: u32) {
        self.r(x - 1., y, 3., 1., rgb);
        self.r(x, y - 1., 1., 3., rgb);
    }
}

fn ray(p: &mut Ink<'_>, f: &Frame, q: f64) {
    let h = palm(f, 1);
    let (x, y) = (h.x + 1., h.y - 3.);
    p.r(x, y + 1., 3., 2., 0xCC8C49);
    p.r(x + 1., y, 2., 2., 0xFFD985);
    p.d(x + 1., y + 1., 0xFFFFDC);
    let live = ease((q - 0.32) / 0.13) * (1. - ease((q - 0.65) / 0.16));
    let len = (10. * live).round() as i32;
    for i in 0..len {
        let i = f64::from(i);
        let yy = y - 1. - (i * 0.64).round();
        p.d(x + 2. + i, yy, if i < 5. { 0xFFF1AD } else { 0xEFC76D });
        if i < 7. {
            p.d(x + 2. + i, yy + 1., 0xE59457);
        }
    }
    if len >= 6 {
        p.star(x + 6., y - 7., 0xF9DA77);
        p.d(x + 11., y - 5., 0x98D6DD);
    }
}

fn heart(p: &mut Ink<'_>, f: &Frame, q: f64) {
    let l = palm(f, 0);
    let r = palm(f, 1);
    let float = ease((q - 0.45) / 0.11) * (1. - ease((q - 0.60) / 0.14));
    let x = ((l.x + r.x) * 0.5).round() - 3.;
    let raise = ease((q - 0.20) / 0.18) * (1. - ease((q - 0.76) / 0.12));
    let y = (((l.y + r.y) * 0.5).round() - 3. - (2. * raise + 3. * float).round()).min(-6.);
    p.r(x, y, 3., 2., 0xF26891);
    p.r(x + 4., y, 3., 2., 0xF26891);
    p.r(x, y + 1., 7., 2., 0xF26891);
    p.r(x + 1., y + 3., 5., 1., 0xEF527D);
    p.r(x + 2., y + 4., 3., 1., 0xDD4772);
    p.d(x + 3., y + 5., 0xDE4975);
    p.r(x + 1., y + 1., 2., 1., 0xFFC2BD);
    if float > 0.48 {
        p.star(x - 2., y - 2., 0xFFD178);
        p.d(x + 8., y - 1., 0xFFD178);
    }
}

fn frenzy(p: &mut Ink<'_>, q: f64) {
    for (when, side, hue) in [
        (0.24, 0, 0x67DCCD),
        (0.44, 1, 0xEF789F),
        (0.66, 0, 0xFFD077),
        (0.66, 1, 0x81BEFF),
    ] {
        let age = (q - when) / 0.22;
        if !(0.0..1.0).contains(&age) {
            continue;
        }
        let h = palm(&frame(17, when, 1.0).unwrap(), side);
        let direction = if side == 0 { -1. } else { 1. };
        for (spread, height, tint) in [(5., 5., hue), (8., 2., 0x9FE6B0), (3., 8., 0xFFF1BA)] {
            let x = h.x + (direction * spread * age).round();
            let y = (h.y - 1. - height * age + 12. * age * age).round().min(-1.);
            if age < 0.23 {
                p.star(x, y, tint);
            } else {
                p.d(x, y, tint);
            }
        }
    }
}

fn hourglass(p: &mut Ink<'_>, f: &Frame, q: f64) {
    const GLASS: [&[u8; 7]; 9] = [
        b"=======", b" .. .. ", b"  ...  ", b"   .   ", b"   .   ", b"   .   ", b"  ...  ",
        b" .. .. ", b"=======",
    ];
    let h = palm(f, 1);
    let turn = (ease((q - 0.24) / 0.25) * 4.).round();
    let a = turn * std::f64::consts::FRAC_PI_4;
    let (sn, cs) = a.sin_cos();
    let flow = ease((q - 0.49) / 0.28);
    let mut pixels = [(0_i32, 0_i32, 0_u32); 169];
    let mut count = 0;
    let mut grip = (0_i32, -8_i32);
    for y in -6_i32..=6 {
        for x in -6_i32..=6 {
            let gx = (f64::from(x) * cs + f64::from(y) * sn).round() as i32 + 3;
            let gy = (-f64::from(x) * sn + f64::from(y) * cs).round() as i32 + 4;
            if !(0..7).contains(&gx) || !(0..9).contains(&gy) {
                continue;
            }
            let char = GLASS[gy as usize][gx as usize];
            // Bottom glass holds the grains before the turn; after it, the
            // same grains visibly transfer across the still-solid throat.
            let high_sand = ((1. - flow) * 3.).round() as i32;
            let low_sand = (flow * 3.).round() as i32;
            let sand = (gy == 7 && (gx - 3).abs() <= high_sand / 2 && high_sand > 0)
                || (gx == 3 && gy == 6 && high_sand == 3)
                || (gy == 1 && (gx - 3).abs() <= low_sand / 2 && low_sand > 0)
                || (gx == 3 && gy == 2 && low_sand == 3)
                || (gx == 3 && gy == 4 && (0.05..0.95).contains(&flow));
            let color = if sand {
                0xF8D57D
            } else if char == b'=' {
                0x756AB9
            } else if char == b'.' {
                0xBFCBE7
            } else {
                continue;
            };
            pixels[count] = (x, y, color);
            count += 1;
            if y > grip.1 || (y == grip.1 && x.abs() < grip.0.abs()) {
                grip = (x, y);
            }
        }
    }
    let index = |x: i32, y: i32| ((y + 6) * 13 + x + 6) as usize;
    let mut drawn = [false; 169];
    for (x, y, _) in pixels[..count].iter().copied() {
        drawn[index(x, y)] = true;
    }
    // Nearest-neighbor turning puts thin diagonal edges on corners.
    // Join those corner-only steps with a glass cell so both bulbs still
    // read as one shape at 45° and 135°, not two pieces of trim.
    for (x, y, _) in pixels[..count].iter().copied() {
        for dx in [-1, 1] {
            let nx = x + dx;
            if !(-6..=6).contains(&nx) || y == 6 {
                continue;
            }
            if drawn[index(nx, y + 1)] && !drawn[index(nx, y)] && !drawn[index(x, y + 1)] {
                drawn[index(nx, y)] = true;
                p.d(
                    h.x + 1. + f64::from(nx - grip.0),
                    h.y.min(-1.) + f64::from(y - grip.1),
                    0xBFCBE7,
                );
            }
        }
    }
    // Place the actual lowest cell at the wrist, including angled poses.
    for (x, y, rgb) in pixels[..count].iter().copied() {
        p.d(
            h.x + 1. + f64::from(x - grip.0),
            h.y.min(-1.) + f64::from(y - grip.1),
            rgb,
        );
    }
}

fn pie(p: &mut Ink<'_>, f: &Frame, q: f64, front: bool) {
    let placed = frame(19, 0.86, 1.0).unwrap();
    let held = if q < 0.86 { *f } else { placed };
    let l = palm(&held, 0);
    let r = palm(&held, 1);
    let x = l.x.min(r.x) - 1.;
    let y = ((l.y + r.y) * 0.5).round().min(-1.);
    if front {
        p.r(x, y, 13., 1., 0x778CA5);
        p.r(x + 1., y - 2., 11., 2., 0xC98758);
        p.r(x + 2., y - 3., 9., 1., 0xF4BE79);
        for dx in [3., 6., 9.] {
            p.d(x + dx, y - 2., 0x985B45);
        }
    } else if (0.25..0.91).contains(&q) {
        // Steam moves behind the face; the weight-bearing tray stays in front.
        for i in 0..3 {
            let age = ((q * 6. + f64::from(i) / 3.) % 1.0).clamp(0., 1.);
            let bend =
                (ease((q - 0.46) / 0.14) * (1. - ease((q - 0.63) / 0.12)) * age * 4.).round();
            let xx = x + 3. + f64::from(i) * 3. + bend;
            let yy = y - 4. - (age * 5.).round();
            p.d(xx, yy, 0xE5EBE7);
            if age > 0.3 {
                p.d(xx - 1., yy - 1., 0xD2E0E4);
            }
        }
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64, front: bool) {
    if (!front && id != 19) || duration <= 0. || t <= 0. || t >= duration || !t.is_finite() {
        return;
    }
    let Some(f) = frame(id, t, duration) else {
        return;
    };
    let q = t / duration;
    let show = ease((q - 0.10) / 0.06) * (1. - ease((q - 0.87) / 0.09));
    let a = (3. * show).ceil() as u32 * 85;
    if a == 0 {
        return;
    }
    let mut p = Ink { c, facing, a };
    match id {
        15 => ray(&mut p, &f, q),
        16 => heart(&mut p, &f, q),
        17 => frenzy(&mut p, q),
        18 => hourglass(&mut p, &f, q),
        19 => pie(&mut p, &f, q, front),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{HEIGHT, WIDTH};

    #[test]
    fn five_restaged_scenes_have_separate_actions_and_mirrored_prop_cadence() {
        let mut rigs = Vec::new();
        for id in 15..=19 {
            let mut keys = Vec::new();
            for t in [0.18, 0.31, 0.48, 0.66, 0.82] {
                let f = frame(id, t, 1.).unwrap();
                keys.push([
                    f.body.body_x as i32,
                    f.body.bob as i32,
                    f.body.hands[0].x as i32,
                    f.body.hands[0].y as i32,
                    f.body.hands[1].x as i32,
                    f.body.hands[1].y as i32,
                ]);
                let mut a = Canvas::new(WIDTH, HEIGHT);
                let mut b = Canvas::new(WIDTH, HEIGHT);
                draw(&mut a, id, t, 1., 1., true);
                draw(&mut b, id, t, -1., 1., true);
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        assert_eq!(a.pixels[y * WIDTH + x], b.pixels[y * WIDTH + WIDTH - 1 - x]);
                    }
                }
            }
            assert!(keys.windows(2).all(|keys| keys[0] != keys[1]));
            rigs.push(keys);
        }
        for (i, a) in rigs.iter().enumerate() {
            assert!(rigs[i + 1..].iter().all(|b| a != b));
        }
    }

    #[test]
    fn frenzy_keeps_every_foot_joined_while_swaying_both_ways() {
        use crate::{
            activities::CATALOG,
            engine::{Pet, Skin, State},
            palette::Palette,
            render::Renderer,
        };
        let scene = &CATALOG[17];
        let body = Palette::from_rgb(0x609BD5);
        let mut renderer = Renderer::new().unwrap();
        renderer.old_drawing = true;
        for facing in [-1., 1.] {
            let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
            pet.body_color = 0x609BD5;
            pet.facing = facing;
            pet.state = State::Activity;
            pet.activity = Some(scene.id);
            for ms in (0..(scene.duration * 1000.) as u32).step_by(83) {
                pet.time = f64::from(ms) / 1000.;
                pet.state_time = pet.time;
                let frame = renderer.frame(&pet, false);
                let mut mask: Vec<_> = frame
                    .pixels
                    .iter()
                    .map(|p| [body.body, body.shadow, body.highlight].contains(p))
                    .collect();
                let hit = mask.iter().filter(|&&p| p).count();
                let first = mask.iter().position(|&p| p).unwrap();
                let mut work = vec![(first % WIDTH, first / WIDTH)];
                mask[first] = false;
                let mut reached = 0;
                while let Some((x, y)) = work.pop() {
                    reached += 1;
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let xx = x.saturating_add_signed(dx);
                        let yy = y.saturating_add_signed(dy);
                        if xx < WIDTH && yy < HEIGHT && mask[yy * WIDTH + xx] {
                            mask[yy * WIDTH + xx] = false;
                            work.push((xx, yy));
                        }
                    }
                }
                assert_eq!(reached, hit, "split body at {ms}ms, facing {facing}");
                let sole = crate::render::FEET_Y as usize - 1;
                assert!(
                    frame.pixels[sole * WIDTH..(sole + 1) * WIDTH]
                        .iter()
                        .filter(|&&p| p == body.shadow)
                        .count()
                        >= 10,
                    "no planted pair at {ms}ms, facing {facing}"
                );
            }
        }
    }

    #[test]
    fn turned_hourglass_is_one_shape_before_after_and_during_the_flip() {
        for t in [0.19, 0.32, 0.37, 0.41, 0.48, 0.58, 0.74, 0.83] {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw(&mut c, 18, t, 1., 1., true);
            let painted = c.pixels.iter().filter(|&&v| v != 0).count();
            let first = c.pixels.iter().position(|&v| v != 0).unwrap();
            let mut stack = vec![(first % WIDTH, first / WIDTH)];
            c.pixels[first] = 0;
            let mut reached = 0;
            while let Some((x, y)) = stack.pop() {
                reached += 1;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let xx = x.saturating_add_signed(dx);
                    let yy = y.saturating_add_signed(dy);
                    if xx < WIDTH && yy < HEIGHT {
                        let p = &mut c.pixels[yy * WIDTH + xx];
                        if *p != 0 {
                            *p = 0;
                            stack.push((xx, yy));
                        }
                    }
                }
            }
            assert_eq!(reached, painted, "glass split at {t}");
        }
    }
}
