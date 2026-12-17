//! Local direction and prop art for Gallery cards 46–50.
//! Animation keys use the permanent foot anchors. Props either stay at an
//! authored support or get their position from the rendered paw that moves them.
use super::{cell, Frame};
use crate::{render::Canvas, Vec2};

const PINK: u32 = 0xE776A5;
const GOLD: u32 = 0xF2BD6D;
const INK: u32 = 0x423B60;
const PAPER: u32 = 0xFFDEB1;
const AQUA: u32 = 0x7CDAC7;
const DENIM: u32 = 0x607BA4;

#[derive(Clone, Copy)]
struct Key(f64, f64, f64, (f64, f64), (f64, f64));

const fn rest(q: f64) -> Key {
    Key(q, 0., 0., (-8., -8.), (6., -8.))
}

const LOVE: &[Key] = &[
    rest(0.00),
    rest(0.07),
    Key(0.19, -1., 2., (-4., -4.), (3., -4.)),
    Key(0.30, 0., 0., (-5., -7.), (5., -8.)),
    Key(0.39, 1., 0., (-5., -7.), (7., -10.)),
    Key(0.49, 1., 1., (-5., -6.), (9., -9.)),
    Key(0.62, 0., 0., (-5., -7.), (10., -11.)),
    Key(0.72, 0., 0., (-6., -7.), (9., -10.)),
    Key(0.84, 0., 1., (-7., -6.), (7., -6.)),
    rest(0.94),
    rest(1.00),
];
const WINDOW: &[Key] = &[
    rest(0.00),
    rest(0.07),
    Key(0.19, 1., 1., (-7., -6.), (8., -8.)),
    Key(0.28, 1., 1., (-7., -6.), (8., -8.)),
    Key(0.40, 1., 0., (-7., -7.), (8., -14.)),
    Key(0.50, 0., 0., (-8., -7.), (9., -16.)),
    Key(0.60, -1., 0., (-8., -8.), (7., -12.)),
    Key(0.68, 0., 0., (-8., -8.), (9., -16.)),
    Key(0.80, 1., 1., (-7., -6.), (8., -10.)),
    Key(0.87, 0., 1., (-7., -6.), (8., -8.)),
    rest(0.97),
    rest(1.00),
];
const RACK: &[Key] = &[
    rest(0.00),
    rest(0.07),
    Key(0.19, 0., 2., (-7., -5.), (8., -5.)),
    Key(0.28, 1., 1., (-7., -6.), (9., -6.)),
    Key(0.43, 1., 0., (-7., -7.), (11., -8.)),
    Key(0.49, 1., 0., (-7., -7.), (10., -9.)),
    Key(0.59, 0., 1., (-7., -6.), (8., -5.)),
    Key(0.65, 0., 1., (-8., -6.), (8., -6.)),
    Key(0.78, 1., 0., (-7., -7.), (11., -11.)),
    Key(0.83, 1., 0., (-7., -7.), (10., -11.)),
    Key(0.91, 0., 1., (-8., -7.), (8., -8.)),
    rest(0.97),
    rest(1.00),
];
const NOTE: &[Key] = &[
    rest(0.00),
    rest(0.07),
    Key(0.17, 1., 1., (-7., -6.), (7., -8.)),
    Key(0.29, 1., 0., (-7., -7.), (8., -11.)),
    Key(0.36, 1., 0., (-7., -7.), (9., -10.)),
    Key(0.43, 1., 0., (-7., -7.), (10., -9.)),
    Key(0.53, 1., 0., (-7., -7.), (12., -11.)),
    Key(0.63, 1., 0., (-7., -7.), (14., -13.)),
    Key(0.72, 1., 0., (-7., -7.), (13., -11.)),
    Key(0.81, 0., 1., (-7., -6.), (10., -8.)),
    Key(0.90, 0., 1., (-7., -6.), (8., -7.)),
    rest(0.97),
    rest(1.00),
];
const MANY: &[Key] = &[
    rest(0.00),
    rest(0.07),
    Key(0.17, 1., 1., (-7., -7.), (8., -7.)),
    Key(0.28, 1., 0., (-6., -7.), (10., -7.)),
    Key(0.40, 1., 0., (-5., -7.), (12., -9.)),
    Key(0.51, 0., 0., (-5., -8.), (13., -10.)),
    Key(0.59, 1., 1., (-6., -7.), (11., -9.)),
    Key(0.68, 1., 1., (-7., -6.), (9., -7.)),
    Key(0.78, 1., 0., (-7., -7.), (8., -7.)),
    Key(0.87, 0., 1., (-7., -6.), (7., -7.)),
    rest(0.96),
    rest(1.00),
];

fn swing(q: f64, a: f64, b: f64) -> f64 {
    let t = ((q - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn lerp(a: f64, b: f64, u: f64) -> f64 {
    (a + (b - a) * u).round()
}
pub(super) fn frame(id: usize, t: f64, duration: f64) -> Option<Frame> {
    let keys = match id {
        45 => LOVE,
        46 => WINDOW,
        47 => RACK,
        48 => NOTE,
        49 => MANY,
        _ => return None,
    };
    let mut f = Frame::neutral();
    if !t.is_finite() || duration <= 0. || t <= 0. || t >= duration {
        return Some(f);
    }
    let q = t / duration;
    let pair = keys.windows(2).find(|keys| q <= keys[1].0)?;
    let (Key(a, xa, ya, la, ra), Key(b, xb, yb, lb, rb)) = (pair[0], pair[1]);
    let u = swing(q, a, b);
    let mix = |a, b| lerp(a, b, u);
    f.body.body_x = mix(xa, xb);
    f.body.bob = mix(ya, yb);
    f.body.hands = [
        Vec2::new(mix(la.0, lb.0), mix(la.1, lb.1)),
        Vec2::new(mix(ra.0, rb.0), mix(ra.1, rb.1)),
    ];
    if (0.16..0.87).contains(&q) {
        f.gaze = Vec2::new(
            1.,
            match id {
                45 if q > 0.42 => -0.8,
                46 if (0.38..0.74).contains(&q) => -0.6,
                47 if q < 0.27 || (0.52..0.66).contains(&q) => 0.7,
                48 => -0.6,
                _ => 0.1,
            },
        );
    }
    Some(f)
}
fn hand(f: &Frame, side: usize) -> Vec2 {
    Vec2::new(
        f.body.hands[side].x + f.body.body_x,
        f.body.hands[side].y + f.body.bob,
    )
}
struct Pen<'c> {
    c: &'c mut Canvas,
    facing: f64,
    alpha: u32,
}
impl Pen<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, rgb: u32) {
        cell(self.c, self.facing, x, y, w, h, rgb, self.alpha);
    }
    fn d(&mut self, x: f64, y: f64, col: u32) {
        self.r(x, y, 1., 1., col);
    }
    fn heart(&mut self, x: f64, y: f64, col: u32) {
        self.d(x, y, col);
        self.d(x + 2., y, col);
        self.r(x, y + 1., 3., 1., col);
        self.d(x + 1., y + 2., col);
    }
    fn pixel_window(&mut self, x: f64, y: f64, w: f64, h: f64, edge: u32, fill: u32) {
        self.r(x, y, w, h, INK);
        self.r(x + 1., y + 1., w - 2., h - 2., fill);
        self.r(x + 1., y + 1., w - 2., 1., edge);
        self.d(x + 2., y + 1., PAPER);
    }
    fn tile(&mut self, x: f64, y: f64, color: u32) {
        self.r(x, y, 3., 3., INK);
        self.r(x, y, 3., 2., color);
        self.d(x + 1., y, PAPER);
    }
}

fn love(p: &mut Pen<'_>, f: &Frame, q: f64, front: bool) {
    let h = hand(f, 1);
    if front {
        if (0.16..0.45).contains(&q) {
            // A tiny bubble sits at the outside fingertips during the inhalation.
            p.heart(h.x + 1., h.y - 2., PINK);
        }
        return;
    }
    if q < 0.45 {
        return;
    }
    let open = swing(q, 0.45, 0.62);
    let rise = swing(q, 0.52, 0.86);
    let x = 11. + (5. * open + 3. * rise).round();
    let y = -10. - (3. * open + 8. * rise).round();
    let w = 3. + (4. * open).round();
    p.r(x, y + 1., w, 2., 0xBE85B4);
    p.r(x + 1., y, (w - 2.).max(1.), 2., 0xEFACBD);
    if open > 0.45 {
        p.d(x + 1., y + 3., 0xBE85B4);
        p.d(x - 2., y + 4., 0xE295AC);
        p.heart(x + 1., y - 3., PINK);
    }
    if rise > 0.25 {
        p.heart(x + 5., y - 5., GOLD);
    }
}

fn window(p: &mut Pen<'_>, f: &Frame, q: f64, front: bool) {
    let h = hand(f, 1);
    // Stays open while the visitor takes the hand off the latch to watch.
    let lift = if (0.50..=0.68).contains(&q) {
        8.
    } else {
        (-h.y - 8.).clamp(0., 8.)
    };
    let latch_y = -9. - lift;
    if front {
        if (0.19..0.51).contains(&q) || (0.68..0.89).contains(&q) {
            p.d(10., latch_y, GOLD);
        }
        return;
    }
    p.pixel_window(9., -20., 16., 15., 0xA58BA7, 0x354862);
    p.r(11., -9., 12., 2., 0x686A91);
    p.r(11., -8., 3., 2., 0x9A7294);
    p.r(20., -9., 3., 3., 0xC586A0);
    let star = swing(q, 0.36, 0.73);
    let sx = 12. + (9. * star).round();
    let sy = -12. - (2. * star).round();
    p.d(sx, sy, PAPER);
    if lift >= 5. && star > 0.35 {
        p.d(sx - 3., sy + 1., AQUA);
    }
    p.r(10., -18., 14., latch_y + 18., 0x3B5475);
    p.r(10., latch_y, 14., 1., DENIM);
    p.d(10., latch_y, GOLD);
}

fn rack(p: &mut Pen<'_>, f: &Frame, q: f64, front: bool) {
    const COL: [u32; 2] = [AQUA, PINK];
    let h = hand(f, 1);
    for (i, (pick, drop)) in [(0.22, 0.43), (0.62, 0.78)].into_iter().enumerate() {
        let held = (pick..drop).contains(&q);
        if held {
            if front {
                p.tile(h.x + 2., h.y - 1., COL[i]);
            }
        } else if !front {
            if q >= drop {
                p.tile(14., -9. - 3. * i as f64, COL[i]);
            } else if i == 0 || q >= 0.51 {
                p.tile(10., -4., COL[i]);
            }
        }
    }
    if !front {
        p.r(13., -14., 8., 1., DENIM);
        p.r(13., -13., 1., 12., INK);
        p.r(20., -13., 1., 12., INK);
        p.r(13., -6., 8., 1., DENIM);
        p.r(13., -3., 8., 2., DENIM);
        p.r(18., -12., 1., 6., 0x637397);
        if q >= 0.78 {
            p.d(19., -12., GOLD);
        }
    }
}
fn stylus_tip(f: &Frame) -> Vec2 {
    let h = hand(f, 1);
    Vec2::new(h.x + 3., h.y - 3.)
}
fn note(p: &mut Pen<'_>, f: &Frame, q: f64, front: bool) {
    let h = hand(f, 1);
    let tip = stylus_tip(f);
    if front {
        if (0.22..0.89).contains(&q) {
            p.d(h.x + 1., h.y - 1., GOLD);
            p.d(h.x + 2., h.y - 1., GOLD);
            p.d(h.x + 2., h.y - 2., GOLD);
            p.d(tip.x, h.y - 2., GOLD);
            p.d(tip.x, tip.y, INK);
        }
        return;
    }
    p.pixel_window(9., -19., 16., 12., PINK, 0xE4B896);
    p.r(11., -16., 12., 7., PAPER);
    for n in 0..=27 {
        let u = 0.29 + f64::from(n) * 0.012;
        if q < u {
            break;
        }
        let pen = stylus_tip(&frame(48, u, 1.).unwrap());
        p.d(pen.x, pen.y, 0x69618D);
    }
    if q > 0.64 {
        p.r(11., -10., 5., 1., DENIM);
        p.d(22., -16., AQUA);
    }
}

fn many(p: &mut Pen<'_>, f: &Frame, q: f64, front: bool) {
    let h = hand(f, 1);
    if front {
        if (0.27..0.59).contains(&q) {
            p.d(h.x + 2., h.y, PAPER);
        }
        return;
    }
    let fan = swing(q, 0.21, 0.46) * (1. - swing(q, 0.63, 0.87));
    // Two lower cards pivot from a stationary back card. The warm card ends
    // up on top rather than teleporting in or erasing the stack.
    let hx = (h.x - 8.).clamp(0., 5.);
    let places = [
        (8., -22., 0xA88DC3, 0x44506F),
        (
            8. + (4. * fan).round(),
            -20. + (2. * fan).round(),
            AQUA,
            0x385C71,
        ),
        (
            8. + (hx * fan + 3. * fan).round(),
            -18. + (3. * fan).round(),
            GOLD,
            0x746079,
        ),
    ];
    for (i, (x, y, bar, sheet)) in places.into_iter().enumerate() {
        p.pixel_window(x, y, 11., 10., bar, sheet);
        p.r(x + 2., y + 4., if i == 2 { 7. } else { 4. }, 1., bar);
        p.r(x + 2., y + 6., 4., 1., PAPER);
    }
    if (0.45..0.73).contains(&q) {
        let (x, y, _, _) = places[2];
        p.d(x + 8., y + 6., AQUA);
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64, front: bool) {
    let Some(f) = frame(id, t, duration) else {
        return;
    };
    if t <= 0. || t >= duration {
        return;
    }
    let q = t / duration;
    let emergence = swing(q, 0.085, 0.22);
    let dissolve = 1. - swing(q, 0.86, 0.96);
    let alpha = (emergence * dissolve * 3.).round() as u32 * 85;
    if alpha == 0 {
        return;
    }
    let mut p = Pen { c, facing, alpha };
    match id {
        45 => love(&mut p, &f, q, front),
        46 => window(&mut p, &f, q, front),
        47 => rack(&mut p, &f, q, front),
        48 => note(&mut p, &f, q, front),
        49 => many(&mut p, &f, q, front),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activities::CATALOG;

    #[test]
    fn both_wrists_through_each_native_pose_avoid_one_frame_teleports() {
        for (id, spec) in CATALOG.iter().enumerate().take(50).skip(45) {
            let d = spec.duration;
            let mut previous = [Vec2::new(-8., -8.), Vec2::new(6., -8.)];
            let mut active = 0;
            for t in (0..=(d * 1000.) as u32).step_by(83) {
                let f = frame(id, crate::render::pose_time(f64::from(t) / 1000.), d).unwrap();
                for (side, old) in previous.iter_mut().enumerate() {
                    let h = hand(&f, side);
                    let delta = (h.x - old.x).abs() + (h.y - old.y).abs();
                    assert!(
                        delta <= 4.,
                        "scene {id}, side {side}, at {t}ms step {delta}"
                    );
                    active += usize::from(delta != 0.);
                    *old = h;
                }
            }
            assert!(active >= 16, "static choreography {id}");
        }
    }

    #[test]
    fn poster_note_writes_a_check_with_a_paw_shared_tip() {
        let written: Vec<_> = [0.29, 0.36, 0.43, 0.53, 0.61]
            .into_iter()
            .map(|t| stylus_tip(&frame(48, t, 1.).unwrap()))
            .collect();
        for pair in written.windows(2) {
            assert!(pair[0].x < pair[1].x);
        }
        assert!(written[0].y < written[2].y && written[4].y < written[2].y);
    }
}
