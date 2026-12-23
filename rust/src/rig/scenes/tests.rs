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
                assert!(gap > 5.5, "{} at {t:.3}: a pair {gap:.1}", slug(scene));
            }
            if pose.feet.iter().any(|foot| foot.y > 0.3) {
                stood = None;
                continue;
            }
            // A wider stance moves the feet apart, not the middle of them.
            let middle = at.iter().sum::<f64>() / 4.0;
            let slid = middle - *stood.get_or_insert(middle);
            assert!(
                slid.abs() < 1.5,
                "{} at {t:.3}: slid {slid:.1}",
                slug(scene)
            );
        }
    }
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
