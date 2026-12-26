//! Rules every redrawn scene keeps, checked for the whole table.
use super::{Scene, SCENES};
use crate::activities::CATALOG;
use crate::engine::{Pet, Skin, State};
use crate::palette::DEFAULT_BODY_COLOR;
use crate::render::{Canvas, FEET_X, FEET_Y, HEIGHT, WIDTH};
use crate::rig::draw::{self, hand, Body, RIM};
use crate::rig::{Pins, Pose, TOES};
use crate::Vec2;
use std::cell::RefCell;
use std::collections::BTreeSet;

/// A readable sign: the box it may fill and its colors.
type Sign = ([i32; 4], Vec<u32>);

thread_local! {
    static SIGNS: RefCell<Vec<Sign>> = const { RefCell::new(Vec::new()) };
}

/// Called by the brush for every sign, in forward coordinates.
pub(super) fn note_sign(x: i32, y: i32, colors: &[(u8, u32)]) {
    let colors = colors.iter().map(|&(_, rgb)| 0xFF00_0000 | rgb).collect();
    SIGNS.with_borrow_mut(|signs| signs.push(([x - 16, y - 16, 32, 32], colors)));
}

fn picture(scene: &Scene, t: f64, facing: f64) -> (Canvas, Vec<Sign>) {
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    p.activity = Some(CATALOG[scene.id].id);
    p.facing = facing;
    p.time = t;
    p.state_time = t;
    let mut c = Canvas::new(WIDTH, HEIGHT);
    SIGNS.with_borrow_mut(Vec::clear);
    draw::draw(&mut c, &p, Vec2::default());
    (c, SIGNS.with_borrow_mut(std::mem::take))
}

fn moments(scene: &Scene) -> impl Iterator<Item = f64> {
    let end = CATALOG[scene.id].duration;
    (0..=(end * 60.0).ceil() as usize).map(|n| n as f64 / 60.0)
}

fn slug(scene: &Scene) -> &'static str {
    CATALOG[scene.id].slug
}

#[test]
fn scenes_start_and_end_as_the_standing_pet() {
    let mut neutral = Canvas::new(WIDTH, HEIGHT);
    draw::paint_for_test(&mut neutral, Pose::NEUTRAL, &Pins::NONE, false);
    for scene in SCENES {
        let end = CATALOG[scene.id].duration;
        for t in [0.0, end, end + 0.08] {
            assert_eq!((scene.pose)(t), Pose::NEUTRAL, "{} {t}", slug(scene));
            let seen = picture(scene, t, 1.0).0;
            assert!(seen.pixels == neutral.pixels, "{} at {t}", slug(scene));
        }
    }
}

#[test]
fn scenes_stay_on_the_canvas_and_mirror_except_signs() {
    for scene in SCENES {
        for t in moments(scene) {
            let (right, signs) = picture(scene, t, 1.0);
            let (left, _) = picture(scene, t, -1.0);
            let pose = (scene.pose)(t);
            let body = Body::of(&pose);
            if pose.hidden <= 0.5 {
                let (x0, _, _) = hand(&body, &pose, 0);
                let (x1, _, w) = hand(&body, &pose, 1);
                let inside = x0 >= RIM && x1 + w <= WIDTH as i32 - RIM && body.top >= RIM;
                assert!(inside, "{} at {t:.3}: the pet fades", slug(scene));
            }
            for (i, &v) in right.pixels.iter().enumerate() {
                let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
                let edge = x == 0 || y == 0 || x == WIDTH as i32 - 1 || y == HEIGHT as i32 - 1;
                assert!(!edge || v == 0, "{} at {t:.3}: border", slug(scene));
                let under = y >= FEET_Y as i32;
                assert!(
                    !under || v == 0,
                    "{} at {t:.3}: under the floor",
                    slug(scene)
                );
                let other = left.pixels[i / WIDTH * WIDTH + WIDTH - 1 - i % WIDTH];
                let sign = signs.iter().find(|([x0, y0, w, h], _)| {
                    (*x0..x0 + w).contains(&x) && (*y0..y0 + h).contains(&y)
                });
                let Some(([x0, _, w, _], colors)) = sign else {
                    assert_eq!(v, other, "{} at {t:.3}: {x},{y}", slug(scene));
                    continue;
                };
                // The same letter in the mirrored place.
                let place = 2 * FEET_X as i32 - x0 - w + (x - x0);
                let same = left.pixels[i / WIDTH * WIDTH + place as usize];
                let ink = |v: u32| colors.contains(&v);
                assert_eq!(ink(v), ink(same), "{} at {t:.3}: sign", slug(scene));
            }
        }
    }
}

#[test]
fn carried_props_are_in_the_hand() {
    for scene in SCENES {
        let mut held = 0;
        for t in moments(scene) {
            let pose = (scene.pose)(t);
            let body = Body::of(&pose);
            let mut bare = Canvas::new(WIDTH, HEIGHT);
            draw::paint_for_test(&mut bare, pose, &Pins::NONE, false);
            let full = picture(scene, t, 1.0).0;
            for side in [0, 1] {
                if !(scene.holds)(t)[side] {
                    continue;
                }
                held += 1;
                let (x, y, w) = hand(&body, &pose, side);
                let touching = (y - 2..y + 12)
                    .flat_map(|y| (x - 2..x + w + 2).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let i = y as usize * WIDTH + x as usize;
                        full.pixels[i] != bare.pixels[i]
                    })
                    .count();
                assert!(touching >= 4, "{} at {t:.3}: hand {side}", slug(scene));
            }
        }
        assert!(held > 0, "{} holds nothing", slug(scene));
    }
}

/// Between two pictures nothing on the pet travels further than a quick
/// gesture does. A hidden pet may appear somewhere else.
#[test]
fn scenes_never_jump() {
    for scene in SCENES {
        let mut last = (scene.pose)(0.0);
        for t in moments(scene).skip(1) {
            let now = (scene.pose)(t);
            if now.hidden <= 0.5 && last.hidden <= 0.5 {
                let (a, b) = (Body::of(&last), Body::of(&now));
                let far = |a: i32, b: i32, limit: i32, what: &str| {
                    let way = (a - b).abs();
                    assert!(way <= limit, "{} at {t:.3}: {what} {way}", slug(scene));
                };
                far(a.top, b.top, 12, "head");
                far(a.center, b.center, 8, "body");
                for side in [0, 1] {
                    let (ha, hb) = (hand(&a, &last, side), hand(&b, &now, side));
                    far(ha.1, hb.1, 22, "hand");
                }
                for (a, b) in last.feet.iter().zip(&now.feet) {
                    // On the ground a foot is planted or trembles.
                    let grounded = a.y < 0.3 && b.y < 0.3;
                    let way = (a.x - b.x).abs();
                    assert!(
                        !grounded || way < 1.2,
                        "{} at {t:.3}: a foot slides {way:.2}",
                        slug(scene)
                    );
                }
            }
            last = now;
        }
    }
}

/// The two legs of a pair never meet in one point, and a pet that stands on
/// all four does not slide: whoever wants to be elsewhere takes a step.
#[test]
fn scenes_walk_on_four_feet() {
    let mut faults = Vec::new();
    for scene in SCENES {
        let mut stood: Option<f64> = None;
        for t in moments(scene) {
            let pose = (scene.pose)(t);
            if pose.hidden > 0.5 {
                stood = None;
                continue;
            }
            let at: [f64; 4] = std::array::from_fn(|i| TOES[i] + pose.feet[i].x);
            for pair in [0, 2] {
                let gap = at[pair + 1] - at[pair];
                // A foot is 5 px wide.
                if gap <= 5.5 {
                    faults.push(format!("{} at {t:.3}: a pair {gap:.1}", slug(scene)));
                }
            }
            if pose.feet.iter().any(|foot| foot.y > 0.3) {
                stood = None;
                continue;
            }
            // A wider stance moves the feet apart, not the middle of them.
            let middle = at.iter().sum::<f64>() / 4.0;
            let slid = middle - *stood.get_or_insert(middle);
            if slid.abs() >= 1.5 {
                faults.push(format!("{} at {t:.3}: slid {slid:.1}", slug(scene)));
                stood = Some(middle);
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// What may be there or gone at once: dust, smoke, rays, sparks and flashes.
const EFFECTS: [u32; 14] = [
    0xB9AE9E, 0x9C9184, 0x8A5C3C, 0x6F4A30, 0xB4BAC6, 0x969DAC, 0xCDD2DB, 0xC9CED8, 0xF6B23C,
    0xF2BC4B, 0xFFE07A, 0xFFF6CF, 0xF2A93B, 0xF9A03A,
];
/// The same in colors of their own: which scene, and when.
const AT_ONCE: [(usize, f64); 17] = [
    // Lit.
    (38, 2.13),
    (38, 4.23),
    // The popper, a burst of notes, the closed window, the bang of the wand.
    (76, 1.97),
    (76, 2.08),
    (39, 5.02),
    (64, 5.07),
    (64, 5.2),
    (2, 3.35),
    (2, 3.5),
    // Two blocks thrown over the shoulder.
    (21, 1.23),
    (21, 1.48),
    // The camera looks this way, and that way.
    (62, 3.47),
    (62, 4.07),
    // The ninja goes and comes in its smoke.
    (62, 3.93),
    (62, 4.30),
    (62, 5.98),
    // A snowball breaks on the shield.
    (6, 1.30),
];

/// A prop comes and goes by a motion: past the edge of the canvas, from behind
/// the pet, growing or shrinking. No color covers much of the bare ground in
/// one picture and is missing in the next.
#[test]
fn no_prop_comes_or_goes_at_once() {
    let palette = crate::palette::Palette::from_rgb(DEFAULT_BODY_COLOR);
    let pet = [
        palette.body,
        palette.shadow,
        palette.highlight,
        palette.eyes,
    ];
    let colors = |pixels: &[u32]| -> BTreeSet<u32> {
        let mut last = 0;
        let runs = pixels
            .iter()
            .filter(|&&v| std::mem::replace(&mut last, v) != v);
        runs.copied().filter(|v| v >> 24 == 0xFF).collect()
    };
    let inside = |i: usize| {
        let (x, y) = (i % WIDTH, i / WIDTH);
        (24..WIDTH - 24).contains(&x) && (44..200).contains(&y)
    };
    let mut faults = Vec::new();
    for scene in SCENES {
        let mut last: Option<(Vec<u32>, BTreeSet<u32>)> = None;
        for t in moments(scene) {
            let pixels = picture(scene, t, 1.0).0.pixels;
            let ink = colors(&pixels);
            let now = (pixels, ink);
            if let Some(before) = &last {
                for (seen, other, what) in [(before, &now, "gone"), (&now, before, "there")] {
                    let mut lost = seen.1.clone();
                    lost.retain(|v| !other.1.contains(v) && !pet.contains(v));
                    lost.retain(|v| !EFFECTS.contains(&(v & 0xFF_FFFF)));
                    if lost.is_empty() {
                        continue;
                    }
                    let on_ground = seen.0.iter().zip(&other.0).enumerate();
                    let area = on_ground
                        .filter(|&(i, (v, o))| o >> 24 == 0 && inside(i) && lost.contains(v))
                        .count();
                    let known = |&(id, at): &(usize, f64)| id == scene.id && (t - at).abs() < 0.03;
                    if area >= 150 && !AT_ONCE.iter().any(known) {
                        faults.push(format!("{} at {t:.3}: {area} px {what}", slug(scene)));
                    }
                }
            }
            last = Some(now);
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn the_sad_eye_is_cut_away_from_the_nose_and_mirrors() {
    let mut pose = Pose::NEUTRAL;
    pose.eyes_both(|eye| eye.sad = 1.0);
    let [right, left] = [false, true].map(|flip| {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw::paint_for_test(&mut c, pose, &Pins::NONE, flip);
        c.pixels
    });
    let ink = crate::palette::Palette::from_rgb(DEFAULT_BODY_COLOR).eyes;
    let rows = right.chunks(WIDTH).filter(|row| row.contains(&ink));
    let first = rows.map(|row| row.iter().position(|&v| v == ink)).next();
    // The top row of the back eye starts nearer to the nose than its place.
    assert_eq!(first, Some(Some(FEET_X as usize - 18)));
    for (a, b) in right.chunks(WIDTH).zip(left.chunks(WIDTH)) {
        assert!(a.iter().eq(b.iter().rev()));
    }
}

#[test]
fn the_held_heart_leaves_both_eyes_visible() {
    let scene = SCENES.iter().find(|scene| scene.id == 20).unwrap();
    let ink = crate::palette::Palette::from_rgb(DEFAULT_BODY_COLOR).eyes;
    for t in [0.9, 1.45, 1.9, 4.2, 4.6, 5.02, 5.3, 5.8] {
        for facing in [1.0, -1.0] {
            let seen = picture(scene, t, facing).0;
            let count = |side: usize| {
                let inside = |x: usize| (x < FEET_X as usize) == (side == 0);
                let dots = seen.pixels.iter().enumerate();
                dots.filter(|(i, &v)| v == ink && inside(i % WIDTH)).count()
            };
            let eyes = [count(0), count(1)];
            assert!(eyes[0].min(eyes[1]) >= 12, "at {t}, {facing}: {eyes:?}");
        }
    }
}

#[test]
fn the_smell_of_the_pie_moves_and_the_pie_does_not() {
    let scene = SCENES.iter().find(|scene| scene.id == 19).unwrap();
    let [first, second] = [1.25, 1.4].map(|t| picture(scene, t, 1.0).0);
    let same = |xs: std::ops::Range<usize>, ys: std::ops::Range<usize>| {
        ys.flat_map(|y| xs.clone().map(move |x| y * WIDTH + x))
            .all(|i| first.pixels[i] == second.pixels[i])
    };
    assert!(!same(180..230, 120..176), "the smell stands still");
    assert!(same(200..256, 186..216), "the pie moves");
}

#[test]
fn every_visible_scene_has_exactly_one_drawing() {
    for spec in &CATALOG {
        let id = spec.id.index();
        let drawn = SCENES.iter().filter(|scene| scene.id == id).count();
        let visible = spec.id.retired_into().is_none();
        assert_eq!(drawn, usize::from(visible), "{}", spec.slug);
    }
}

/// The table that keeps friends out of a scene has to know how wide it is.
#[test]
fn every_scene_keeps_to_the_floor_it_says_it_takes() {
    let mut renderer = crate::render::Renderer::new().unwrap();
    for spec in crate::activities::visible() {
        let mut ends = [Vec::new(), Vec::new()];
        for frame in 0..(spec.duration * 12.0) as usize {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            p.state = State::Activity;
            p.activity = Some(spec.id);
            p.time = frame as f64 / 12.0;
            p.state_time = p.time;
            let picture = renderer.frame(&p, false);
            // As high as a friend stands, and more than a stray spark.
            let solid = |x: &usize| {
                let column = (146..HEIGHT).filter(|y| picture.pixels[y * WIDTH + x] >> 24 != 0);
                column.count() >= 12
            };
            let left = (0..WIDTH).find(solid).unwrap_or(140);
            let right = (0..WIDTH).rev().find(solid).unwrap_or(140);
            ends[0].push(140.0 - left as f64);
            ends[1].push(right as f64 - 140.0);
        }
        let (behind, ahead) = crate::activities::reach(spec.id);
        for (ends, says) in ends.iter_mut().zip([behind, ahead]) {
            ends.sort_by(f64::total_cmp);
            // All but the widest moments, one in twenty.
            let seen = ends[(ends.len() - 1) * 19 / 20].max(38.0);
            assert!(
                (seen - 1.0..seen + 8.0).contains(&says),
                "{} takes {seen}, the table says {says}",
                spec.slug
            );
        }
    }
}

#[test]
fn every_answer_starts_and_ends_at_rest_and_stays_in_the_picture() {
    use crate::activities::Answer;
    let mut renderer = crate::render::Renderer::new().unwrap();
    for answer in Answer::ALL {
        let scene = super::answer(answer);
        assert_eq!((scene.pose)(0.0), Pose::NEUTRAL, "{answer:?}");
        assert_eq!((scene.pose)(answer.duration()), Pose::NEUTRAL, "{answer:?}");
        let mut seen = BTreeSet::new();
        for frame in 0..(answer.duration() * 60.0) as usize {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            p.state = State::Watch;
            p.watch = Some((2, answer));
            p.time = frame as f64 / 60.0;
            p.state_time = p.time;
            let picture = renderer.frame(&p, false);
            let edge = (0..WIDTH)
                .flat_map(|x| [(x, 0), (x, HEIGHT - 1)])
                .chain((0..HEIGHT).flat_map(|y| [(0, y), (WIDTH - 1, y)]));
            for (x, y) in edge {
                let there = picture.pixels[y * WIDTH + x] >> 24 != 0;
                assert!(!there, "{answer:?} at {:.2} touches ({x}, {y})", p.time);
            }
            seen.insert(picture.pixels.clone());
        }
        assert!(seen.len() > 60, "{answer:?} moves");
    }
}

/// The table that keeps scenes away from the edges of the screen.
#[test]
fn every_scene_is_as_large_as_it_says() {
    let mut renderer = crate::render::Renderer::new().unwrap();
    for spec in crate::activities::visible() {
        let mut sizes = [Vec::new(), Vec::new(), Vec::new()];
        for frame in 0..(spec.duration * 12.0) as usize {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            p.state = State::Activity;
            p.activity = Some(spec.id);
            p.time = frame as f64 / 12.0;
            p.state_time = p.time;
            let picture = renderer.frame(&p, false);
            let there = |x: usize, y: usize| picture.pixels[y * WIDTH + x] >> 24 != 0;
            // More than a stray spark.
            let column = |x: &usize| (0..HEIGHT).filter(|&y| there(*x, y)).count() >= 6;
            let row = |y: &usize| (0..WIDTH).filter(|&x| there(x, *y)).count() >= 6;
            sizes[0].push(140.0 - (0..WIDTH).find(column).unwrap_or(140) as f64);
            sizes[1].push((0..WIDTH).rev().find(column).unwrap_or(140) as f64 - 140.0);
            sizes[2].push(216.0 - (0..HEIGHT).find(row).unwrap_or(216) as f64);
        }
        let (behind, ahead, high) = crate::activities::extent(spec.id);
        for (sizes, says) in sizes.iter_mut().zip([behind, ahead, high]) {
            sizes.sort_by(f64::total_cmp);
            let seen = sizes[(sizes.len() - 1) * 19 / 20].max(38.0);
            assert!(
                (seen - 1.0..seen + 8.0).contains(&says),
                "{} takes {seen}, the table says {says}",
                spec.slug
            );
        }
    }
}
