use super::{palm, Canvas, Frame, Ink, Vec2, BLUE, GOLD, GREEN, INK, PAPER, PINK, PURPLE};

type Key = (u8, [i8; 6]); // Logical body x/y, then world-space left and right palms.
const REST: [i8; 6] = [0, 0, -8, -8, 6, -8];
const DEBUG: &[Key] = &[
    (2, REST),
    (6, [0, 2, -7, -7, 8, -5]),
    (9, [1, 2, 7, -7, 10, -6]),
    (14, [2, 0, 8, -7, 12, -14]),
    (18, [2, 1, 8, -7, 14, -13]),
    (23, [3, 1, 8, -7, 17, -11]),
    (26, [2, 0, 8, -7, 17, -11]),
    (31, [1, -1, 8, -8, 12, -13]),
    (35, [1, 1, 8, -8, 10, -8]),
    (40, [0, 2, -4, -7, 8, -5]),
    (45, REST),
];
const LAPTOP: &[Key] = &[
    (2, REST),
    (6, [0, 2, -3, -6, 8, -5]),
    (9, [1, 3, 9, -5, 13, -5]),
    (15, [2, 2, 9, -5, 14, -12]),
    (18, [2, 2, 10, -5, 14, -5]),
    (25, [2, 2, 10, -5, 14, -5]),
    (27, [1, 0, -6, -13, 13, -5]),
    (29, [1, 1, -6, -13, 13, -5]),
    (31, [2, 2, 10, -5, 14, -5]),
    (34, [2, 2, 10, -5, 14, -5]),
    (36, [1, 1, 9, -5, 14, -12]),
    (41, [1, 2, 9, -5, 13, -6]),
    (44, [0, 1, 7, -5, 10, -5]),
    (47, REST),
];
const PLUG: &[Key] = &[
    (2, REST),
    (5, [-1, 2, -7, -7, 7, -5]),
    (8, [0, 3, -5, -6, 8, -4]),
    (11, [0, 1, -3, -5, 9, -8]),
    (14, [1, -1, 2, -6, 11, -10]),
    (17, [2, 1, 4, -5, 13, -9]),
    (20, [3, 2, 5, -5, 15, -9]),
    (23, [2, 1, 4, -5, 15, -9]),
    (25, [1, -1, -6, -12, 13, -8]),
    (28, [0, 0, -7, -13, 9, -7]),
    (31, [0, 1, -7, -9, 7, -7]),
    (35, REST),
];
const DIZZY: &[Key] = &[
    (2, REST),
    (6, [-1, 2, -8, -5, 8, -9]),
    (9, [-3, 1, -11, -11, 6, -6]),
    (12, [2, -1, -4, -8, 11, -14]),
    (15, [3, 2, -4, -5, 11, -11]),
    (18, [-2, 0, -11, -14, 4, -9]),
    (21, [-3, 2, -11, -11, 5, -6]),
    (24, [1, -1, -7, -14, 10, -14]),
    (27, [0, 2, -7, -13, 7, -13]),
    (30, [0, 3, -7, -6, 7, -6]),
    (34, [0, 1, -7, -5, 7, -5]),
    (39, [0, -1, -8, -9, 6, -9]),
    (42, REST),
];
const ALERT: &[Key] = &[
    (2, REST),
    (5, [-2, -1, -11, -11, 8, -15]),
    (8, [0, 2, 9, -9, 9, -12]),
    (12, [1, 2, 10, -9, 11, -12]),
    (15, [2, 1, 10, -9, 14, -10]),
    (17, [2, 1, 10, -9, 15, -9]),
    (21, [1, 1, 10, -9, 11, -10]),
    (24, [0, -1, -6, -12, 10, -9]),
    (28, [0, 2, -7, -8, 9, -6]),
    (33, REST),
];

fn progress(t: f64, start: f64, end: f64) -> f64 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}
fn tween(a: f64, b: f64, t: f64) -> f64 {
    (a + (b - a) * t).round()
}
fn beat(id: usize, t: f64, duration: f64) -> f64 {
    let ticks = [48., 49., 37., 44., 36.][id - 25];
    if !t.is_finite()
        || !duration.is_finite()
        || duration <= 0.0
        || t <= 0.0
        || duration - t <= 0.16
    {
        0.0
    } else {
        ticks * t / duration
    }
}
// Independent left-palm segments in world cells. Keep the setup, typing
// and exit silhouettes at preview ticks 4, 24 and 45 respectively.
fn left_palm(id: usize, t: f64) -> Option<Vec2> {
    let segments: &[(f64, f64, [f64; 2], [f64; 2])] = match id {
        25 => &[
            (4., 5., [-8., -8.], [-7., -7.]),
            (5., 9., [-7., -7.], [7., -7.]),
        ],
        26 => &[
            (24., 28., [10., -5.], [-6., -13.]),
            (29., 33., [-6., -13.], [10., -5.]),
            // The last live tick is beat 46.81; the next sample is neutral.
            (44., 47.5, [7., -5.], [-8., -8.]),
        ],
        29 => &[
            (4., 9., [-10., -10.], [9., -9.]),
            (9., 12., [9., -9.], [10., -9.]),
            (20., 24., [10., -9.], [-6., -12.]),
        ],
        _ => return None,
    };
    let &(start, end, a, b) = segments
        .iter()
        .find(|&&(start, end, _, _)| (start..=end).contains(&t))?;
    let v = progress(t, start, end);
    Some(Vec2::new(tween(a[0], b[0], v), tween(a[1], b[1], v)))
}

fn pose(id: usize, keys: &[Key], t: f64) -> Frame {
    let mut f = Frame::neutral();
    let Some(pair) = keys
        .windows(2)
        .find(|k| t >= f64::from(k[0].0) && t <= f64::from(k[1].0))
    else {
        return f;
    };
    let v = progress(t, f64::from(pair[0].0), f64::from(pair[1].0));
    let k = |i: usize| tween(f64::from(pair[0].1[i]), f64::from(pair[1].1[i]), v);
    let left = left_palm(id, t).unwrap_or_else(|| Vec2::new(k(2), k(3)));
    // The common feet stay anchored. A two-cell torso shift can uncover
    // the outer toe as a separate island; let the reach carry the extra weight.
    let body_x = k(0).clamp(-1.0, 1.0);
    f.body.body_x = body_x;
    f.body.bob = k(1);
    f.body.hands = [
        Vec2::new(left.x - body_x, left.y - k(1)),
        Vec2::new(k(4) - body_x, k(5) - k(1)),
    ];
    f
}

pub(super) fn frame(id: usize, t: f64, duration: f64) -> Frame {
    let u = beat(id, t, duration);
    let mut f = pose(
        id,
        match id {
            25 => DEBUG,
            26 => LAPTOP,
            27 => PLUG,
            28 => DIZZY,
            29 => ALERT,
            _ => unreachable!(),
        },
        u,
    );
    if u < 3.0 || u >= [45., 47., 35., 42., 33.][id - 25] {
        return f;
    }
    let mut gaze = match id {
        25 => Vec2::new(2., if (10.0..32.0).contains(&u) { -2. } else { 1. }),
        26 => Vec2::new(2., if (25.0..31.0).contains(&u) { -2. } else { 2. }),
        27 => Vec2::new(2., if (8.0..23.0).contains(&u) { 0. } else { 2. }),
        28 => Vec2::new(-f.body.body_x, if u < 28. { -2. } else { 1. }),
        29 => Vec2::new(2., if u < 23. { -2. } else { 1. }),
        _ => unreachable!(),
    };
    if id == 26 && ((18.0..25.0).contains(&u) || (31.0..34.0).contains(&u)) {
        // The tiny parallel cursor panes answer the paw that actually taps.
        let tap = if (u / 2.).floor() % 2.0 == 0.0 { 0 } else { 1 };
        f.body.hands[tap].y += 1.0;
        gaze.y = 1.0;
    }
    f.gaze = gaze;
    f
}

fn pixels(t: f64, in_at: f64, in_end: f64, out_at: f64, out_end: f64) -> u32 {
    let fade = progress(t, in_at, in_end).min(1.0 - progress(t, out_at, out_end));
    (fade * 4.).ceil() as u32 * 63
}
fn layered(p: &mut Ink<'_>, opacity: u32, paint: impl FnOnce(&mut Ink<'_>)) {
    if opacity > 0 {
        let previous = p.a;
        p.a = opacity.min(previous);
        paint(p);
        p.a = previous;
    }
}

pub(super) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, duration: f64) {
    let u = beat(id, t, duration);
    if u <= 2.0 {
        return;
    }
    let f = frame(id, t, duration);
    let mut p = Ink { c, facing, a: 255 };
    match id {
        25 => debug(&mut p, u, &f),
        26 => laptop(&mut p, u),
        27 => plug(&mut p, u, &f),
        28 => dizzy(&mut p, u, &f),
        29 => alert(&mut p, u, &f),
        _ => unreachable!(),
    }
}

fn debug(p: &mut Ink<'_>, u: f64, f: &Frame) {
    // A folded diagnostic screen rises first, then the lantern-sized loupe follows the right wrist.
    let reveal = progress(u, 4., 11.);
    let close = progress(u, 35., 43.);
    let height = tween(2., 13., reveal.min(1.0 - close));
    let y = -5. - height;
    layered(p, pixels(u, 4., 9., 36., 44.), |p| {
        p.r(9., y, 16., height, INK);
        p.r(10., y + 1., 14., height - 1., 0xC5DCD9);
        if height > 7. {
            p.line(11., y + 3., 11., 0x6D88A0);
            p.line(11., y + 4., 5., BLUE);
            if (13.0..29.0).contains(&u) {
                let x = tween(12., 19., progress(u, 15., 25.));
                let v = tween(-13., -10., progress(u, 16., 24.));
                p.r(x, v, 3., 3., PURPLE);
                p.line(x - 1., v + 1., 5., PURPLE);
                p.r(x + 1., v - 1., 1., 1., PURPLE);
                if u > 23.0 {
                    p.r(21., -13., 1., 1., GOLD);
                }
            } else if u >= 29.0 {
                p.check(15., -12.);
            }
        }
    });
    let r = palm(f, 1);
    layered(p, pixels(u, 7., 11., 33., 41.), |p| {
        let x = r.x + 2.;
        let y = r.y - 4.;
        p.line(x + 1., y - 1., 4., BLUE);
        p.line(x + 1., y + 4., 4., BLUE);
        p.r(x, y, 1., 4., INK);
        p.r(x + 5., y, 1., 4., INK);
        p.r(x + 1., y + 1., 4., 3., 0x74BABA);
        p.r(x + 2., y + 1., 2., 1., 0xD5EFE3);
        p.r(r.x + 1., r.y, 3., 1., BLUE);
    });
}

fn lid_height(u: f64) -> f64 {
    tween(
        1.,
        8.,
        progress(u, 9., 15.).min(1.0 - progress(u, 36., 42.)),
    )
}
fn laptop(p: &mut Ink<'_>, u: f64) {
    let height = lid_height(u);
    let x = 8. - tween(0., 2., progress(u, 42., 46.));
    layered(p, pixels(u, 5., 9., 43., 47.), |p| {
        p.r(x, -3., 17., 2., INK);
        p.line(x + 1., -4., 15., 0xA8B2CF);
        for n in 0..5 {
            p.r(x + 2. + 2. * f64::from(n), -4., 1., 1., 0x566886);
        }
        p.r(x + 3., -4. - height, 12., height, BLUE);
        p.line(x + 4., -4. - height, 10., 0xB1C6DF);
        if height >= 4. {
            p.r(x + 13., -3. - height, 1., height - 2., INK);
            p.r(x + 8., -4. - (height / 2.).round(), 2., 1., 0xDBE4EE);
        }
    });
    // The two remote cursors are pixels in a window, not extra drawn mascots.
    layered(p, pixels(u, 15., 19., 31., 36.), |p| {
        let h = tween(
            2.,
            8.,
            progress(u, 15., 19.).min(1. - progress(u, 32., 36.)),
        );
        let y = -15. - h;
        p.r(9., y, 15., h, INK);
        p.r(10., y + 1., 13., h - 1., 0xC0D9D7);
        if h >= 5. {
            p.r(16., y + 2., 1., h - 3., 0x8DAEB7);
            p.line(11., y + 2., tween(1., 4., progress(u, 18., 22.)), GREEN);
            p.line(18., y + 2., tween(1., 4., progress(u, 21., 26.)), GOLD);
            p.line(11., y + 4., tween(1., 4., progress(u, 23., 29.)), BLUE);
            p.line(18., y + 4., tween(1., 4., progress(u, 28., 32.)), GREEN);
        }
    });
}

fn plug_end(u: f64, f: &Frame) -> Vec2 {
    if u < 8.0 {
        return Vec2::new(8., -4.); // The loose plug is visibly resting before it is caught.
    }
    if u >= 23.0 {
        return Vec2::new(15., -9.); // Keep the successful connection when the paw lets go.
    }
    palm(f, 1)
}
fn plug(p: &mut Ink<'_>, u: f64, f: &Frame) {
    let grip = plug_end(u, f);
    let seated = u >= 20.0;
    layered(p, pixels(u, 3., 8., 30., 35.), |p| {
        p.r(21., -13., 5., 9., INK);
        p.r(21., -12., 4., 7., PAPER);
        p.r(21., -9., 2., 1., INK);
        p.r(21., -7., 2., 1., INK);
        p.line(21., -5., 3., 0xA59982);
        let sag_y = if grip.x < 12.0 { -2. } else { -3. };
        p.r(4., sag_y - 1., 2., 1., PURPLE);
        p.line(5., sag_y, grip.x - 3., PURPLE);
        p.r(grip.x + 1., grip.y + 1., 1., sag_y - grip.y, PURPLE);
        p.r(grip.x + 2., grip.y - 1., 3., 4., BLUE);
        p.line(grip.x + 2., grip.y + 2., 3., INK);
        p.r(grip.x + 5., grip.y, 2., 1., GOLD);
        p.r(grip.x + 5., grip.y + 2., 2., 1., GOLD);
        if seated {
            p.r(22., -12., 2., 1., GREEN);
            if (20.0..27.0).contains(&u) {
                p.plus(22., -17. - tween(0., 2., progress(u, 21., 26.)), GREEN);
            }
        }
    });
}

fn dizzy(p: &mut Ink<'_>, u: f64, f: &Frame) {
    // Small travelling band offsets above the head; the canvas never flashes.
    layered(p, pixels(u, 5., 10., 34., 40.), |p| {
        let x = if u < 10.0 {
            tween(7., -6., progress(u, 5., 10.))
        } else {
            -6. + f.body.body_x
        };
        let y = if u < 10.0 {
            -19. - tween(0., 7., progress(u, 5., 10.))
        } else {
            -26.
        };
        let skew = if u < 27. {
            [-2., 0., 2.][(u.floor() as usize / 3) % 3]
        } else {
            0.
        };
        p.line(x + skew, y, 12., PURPLE);
        p.r(x, y + 1., 1., 4., BLUE);
        p.r(x + 11., y + 1., 1., 4., PINK);
        p.line(x - skew, y + 5., 12., PURPLE);
        if u < 28.0 {
            p.line(x + 2. + skew, y + 2., 3., PINK);
            p.line(x + 6. - skew, y + 3., 4., BLUE);
            p.r(x + 13., y + 1., 2., 1., 0x6B9EEE);
            p.r(x - 4., y + 4., 2., 1., 0xAA85CF);
        } else {
            p.line(x + 3., y + 3., tween(2., 6., progress(u, 28., 34.)), GREEN);
        }
    });
}

fn alert(p: &mut Ink<'_>, u: f64, f: &Frame) {
    let r = palm(f, 1);
    let x = tween(15., 11., progress(u, 5., 9.)) + tween(0., 2., progress(u, 25., 30.));
    const PLACARD_H: f64 = 11.;
    let y = (tween(-12., -19., progress(u, 3., 8.)) + tween(0., 7., progress(u, 24., 31.)))
        .min(-PLACARD_H - 1.);
    layered(p, pixels(u, 3., 8., 26., 32.), |p| {
        p.r(x + 1., y, 10., PLACARD_H, INK);
        p.r(x, y + 2., 12., 7., INK);
        p.r(x + 1., y + 1., 10., 9., PINK);
        p.line(x + 3., y + 2., 6., 0xF1AFCB);
        p.r(x + 2., y + 7., 8., 2., 0x965982);
        if u < 18.0 {
            p.r(x + 5., y + 3., 2., 2., PAPER);
            p.r(x + 5., y + 6., 2., 1., PAPER);
        } else if u < 21.0 {
            p.r(x + 3., y + 5., 2., 2., GREEN);
            p.line(x + 5., y + 5., 4., GREEN);
        } else {
            p.check(x + 3., y + 4.);
        }
        if (15.0..21.0).contains(&u) {
            p.r(x + 4., y + 9., 2., 1., GOLD);
            p.line(r.x + 1., r.y, 2., 0xF0AED0);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FEET_Y, HEIGHT, WIDTH};
    #[test]
    fn five_storyboards_stage_distinct_paws_and_body_then_clear_all_props() {
        for id in 25..=29 {
            let spec = &crate::activities::CATALOG[id];
            let mut torso = std::collections::HashSet::new();
            let mut hands = std::collections::HashSet::new();
            let mut card = Canvas::new(WIDTH, HEIGHT);
            for tick in 0..=((spec.duration * 12.).floor() as u32) {
                let t = f64::from(tick) / 12.;
                let authored = frame(id, t, spec.duration);
                torso.insert((authored.body.body_x as i8, authored.body.bob as i8));
                let l = palm(&authored, 0);
                let r = palm(&authored, 1);
                hands.insert((l.x as i8, l.y as i8, r.x as i8, r.y as i8));
                if tick % 3 == 0 {
                    for facing in [-1., 1.] {
                        card.clear();
                        draw(&mut card, id, t, facing, spec.duration);
                        assert!((0..HEIGHT).all(|y| {
                            card.pixels[y * WIDTH] == 0 && card.pixels[y * WIDTH + WIDTH - 1] == 0
                        }));
                        assert!(card.pixels[..WIDTH].iter().all(|&px| px == 0));
                        assert!(
                            card.pixels[FEET_Y as usize * WIDTH..]
                                .iter()
                                .all(|&px| px == 0),
                            "prop below support: {} tick={tick} facing={facing}",
                            spec.slug
                        );
                    }
                }
            }
            assert!(torso.len() >= 5 && hands.len() >= 12, "{}", spec.slug);
            for t in [0., spec.duration - 0.08, spec.duration] {
                let f = frame(id, t, spec.duration);
                assert_eq!(f.body.body_x, 0.);
                assert_eq!(f.body.bob, 0.);
                assert_eq!(f.body.hands, Frame::neutral().body.hands);
                card.clear();
                draw(&mut card, id, t, 1., spec.duration);
                assert!(card.pixels.iter().all(|&px| px == 0));
            }
        }
    }

    #[test]
    fn exact_redraw_gallery_keeps_all_actor_pixels_connected_on_both_facings() {
        use crate::engine::{Pet, Skin, State};
        let mut renderer = crate::render::Renderer::new().unwrap();
        let rgb = 0x609BD5;
        let palette = crate::palette::Palette::from_rgb(rgb);
        let colors = [palette.body, palette.highlight, palette.shadow];
        for id in 25..=29 {
            let spec = &crate::activities::CATALOG[id];
            let mut p = Pet::new(7, Skin::Claude, Vec2::default());
            p.body_color = rgb;
            p.state = State::Activity;
            p.activity = Some(spec.id);
            if crate::rig::owns(&p) {
                continue; // Checked by rig::scenes::tests.
            }
            for facing in [-1., 1.] {
                p.facing = facing;
                for stamp in (0..(spec.duration * 1000.).round() as u32).step_by(83) {
                    p.time = f64::from(stamp) / 1000.;
                    p.state_time = p.time;
                    let c = renderer.frame(&p, false);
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
    fn cable_is_caught_and_follows_each_palm_sample_into_a_fixed_socket() {
        let d = 3.1;
        let sample = |u: u32| {
            let t = f64::from(u) * d / 37.;
            let f = frame(27, t, d);
            (plug_end(f64::from(u), &f), palm(&f, 1))
        };
        assert_eq!(sample(6).0, Vec2::new(8., -4.));
        for u in 8..20 {
            let (tip, hand) = sample(u);
            let (next, _) = sample(u + 1);
            assert_eq!(tip, hand);
            assert!((next.x - tip.x).abs() <= 1. && (next.y - tip.y).abs() <= 2.);
        }
        assert_eq!(sample(20).0, Vec2::new(15., -9.));
        assert_eq!(sample(28).0, sample(20).0);
        assert_ne!(sample(28).1, sample(20).1);
    }

    #[test]
    fn laptop_lid_has_intermediate_positions_and_ends_closed() {
        assert_eq!(lid_height(8.), 1.);
        assert_eq!(lid_height(15.), 8.);
        assert_eq!(lid_height(36.), 8.);
        assert!((1.0..8.).contains(&lid_height(39.)));
        assert_eq!(lid_height(42.), 1.);
        assert_eq!(pixels(36., 15., 19., 31., 36.), 0);
    }
}
