use super::draw::px;
use super::*;
use crate::activities::CATALOG;
use crate::engine::{Command, Skin, CURSOR_HOLD_DY};
use crate::render::{Canvas, Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH};
use crate::World;

const FLOOR: f64 = 1040.0;
const STEP: f64 = 1.0 / 240.0;

fn world() -> World {
    World {
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    }
}

fn pet(state: State) -> Pet {
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(900.0, FLOOR));
    p.state = state;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.activity = (state == State::Activity).then_some(CATALOG[COFFEE].id);
    p
}

fn picture(p: &Pet) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    draw(&mut c, p, 0.0);
    c
}

const OWNED: [State; 8] = [
    State::Idle,
    State::Walk,
    State::Crouch,
    State::Jump,
    State::Fall,
    State::Land,
    State::Hold,
    State::Activity,
];

/// One pet through everything the rig draws; `see` runs after every step.
fn tour(id: u64, scale: f64, mut see: impl FnMut(&Pet, usize)) {
    let mut w = world();
    w.work_areas = vec![crate::Rect::new(820.0, 0.0, 170.0, FLOOR)];
    let mut p = pet(State::Idle);
    p.id = id;
    p.display_scale = scale;
    for tick in 0..6000 {
        match tick {
            300 | 2300 => p.state = State::Walk,
            1700 | 2700 | 4000 => p.command(Command::Wander, &w),
            1900 => p.jump(),
            2800 => {
                p.state = State::Fall;
                p.pos.y -= 420.0;
            }
            3300 => {
                p.set_state_for_test(State::Crouch);
            }
            3360 => p.jump(),
            4100 => p.command(Command::Activity(CATALOG[COFFEE].id), &w),
            5000 => {
                w.cursor = Vec2::new(p.pos.x + 20.0, FLOOR - 118.0 * scale);
                p.command(Command::Chase, &w);
            }
            5400..=5500 => w.cursor.x += 0.7,
            5700 => p.command(Command::Chase, &w),
            _ => {}
        }
        if (300..1700).contains(&tick) && p.state == State::Idle {
            p.state = State::Walk;
        }
        p.update(STEP, &w);
        see(&p, tick);
    }
}

#[test]
fn neutral_pose_is_the_old_sprite_pixel_for_pixel() {
    let mut old = Renderer::new().unwrap();
    old.old_drawing = true;
    for color in [crate::palette::DEFAULT_BODY_COLOR, 0x565D69, 0x101010] {
        for side in [-1.0, 1.0] {
            let mut p = pet(State::Idle);
            p.facing = side;
            p.body_color = color;
            assert!(picture(&p).pixels == old.frame(&p, false).pixels);
        }
    }
}

#[test]
fn pins_are_the_engine_point_at_every_scale() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for side in [-1.0, 1.0] {
            let mut w = world();
            w.cursor = Vec2::new(900.0, 500.0);
            let mut p = pet(State::Jump);
            p.display_scale = scale;
            p.facing = side;
            p.chase = true;
            p.pos = Vec2::new(908.0, 500.0 + CURSOR_HOLD_DY * scale + 4.0);
            for step in 0..240 {
                // A glide with a sudden stop: the springs are busy.
                if step < 60 {
                    w.cursor.x += 1.5;
                }
                p.update(STEP, &w);
                assert_eq!(p.state, State::Hold);
                let grip = grip(&p).unwrap();
                let at = Vec2::new(
                    p.pos.x + grip.aim.x * scale * p.facing,
                    p.pos.y + grip.aim.y * scale,
                );
                assert!(
                    (at.x - w.cursor.x).abs() < 1e-6 && (at.y - w.cursor.y).abs() < 1e-6,
                    "{scale} {side} {step}: {at:?} {:?}",
                    w.cursor
                );
                // And the painted palms sit on both sides of that point.
                let c = picture(&p);
                let row = ((FEET_Y + grip.aim.y).round() as usize + 2) * WIDTH;
                let center = (FEET_X + grip.aim.x * p.facing).round() as usize;
                for palm in [center - 10, center + 9] {
                    assert_ne!(c.pixels[row + palm], 0, "{scale} {side} {step}");
                }
                assert_eq!(c.pixels[row + center], 0, "pointer covered");
            }
            assert!(p.rig.sway.offset.abs() > 0.01);
        }
    }
}

#[test]
fn a_scrubbed_pet_has_no_inertia_and_shows_the_target() {
    for state in OWNED {
        let mut p = pet(state);
        for tick in 0..40 {
            p.time = f64::from(tick) / 12.0;
            p.state_time = p.time;
            assert_eq!(p.rig.sway.offset, 0.0);
            assert_eq!(p.rig.dip.offset, 0.0);
            assert_eq!(pose(&p), target(&p), "{state:?}");
        }
    }
}

#[test]
fn poses_do_not_depend_on_the_frame_rate() {
    let channels = |p: &Pet| {
        let pose = pose(p);
        let mut v = vec![pose.x, pose.y, pose.sq * BODY_H, pose.lean * BODY_W / 2.0];
        for hand in pose.hands {
            v.extend([hand.x, hand.y]);
        }
        v
    };
    for scene in 0..3 {
        let mut runs = Vec::new();
        for fps in [30, 60, 144, 240] {
            let mut w = world();
            let mut p = pet([State::Walk, State::Hold, State::Idle][scene]);
            p.time = 1.0;
            if scene == 1 {
                w.cursor = Vec2::new(900.0, 500.0);
                p.chase = true;
                p.pos.y = 500.0 + CURSOR_HOLD_DY;
            }
            let mut seen = Vec::new();
            for n in 1..=fps {
                if scene == 1 {
                    let t = (f64::from(n) / f64::from(fps)).min(0.5);
                    w.cursor.x = 900.0 + 160.0 * (t - 0.2).max(0.0);
                }
                p.update(1.0 / f64::from(fps), &w);
                if n % (fps / 6) == 0 {
                    seen.push(channels(&p));
                }
            }
            runs.push(seen);
        }
        for run in &runs[1..] {
            for (a, b) in run.iter().flatten().zip(runs[0].iter().flatten()) {
                assert!((a - b).abs() <= 1.0, "scene {scene}: {a} {b}");
            }
        }
    }
}

#[test]
fn every_owned_picture_mirrors_exactly_and_stays_on_the_canvas() {
    for state in OWNED {
        for scale in [0.5, 0.75, 1.0, 2.0, 3.0] {
            for (squash, vy) in [(0.0, 0.0), (0.8, -720.0), (0.3, 900.0), (0.0, 1800.0)] {
                let mut p = pet(state);
                p.display_scale = scale;
                p.squash = squash;
                p.vel.y = vy;
                p.gaze = Vec2::new(0.0, -0.7);
                for tick in 0..90 {
                    p.time = f64::from(tick) / 24.0;
                    p.state_time = p.time;
                    p.walk_distance = p.time * 55.0;
                    p.facing = 1.0;
                    let right = picture(&p);
                    p.facing = -1.0;
                    let left = picture(&p);
                    for (i, &v) in right.pixels.iter().enumerate() {
                        let (x, y) = (i % WIDTH, i / WIDTH);
                        assert_eq!(
                            v,
                            left.pixels[y * WIDTH + WIDTH - 1 - x],
                            "{state:?} {tick}"
                        );
                        let edge = x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1;
                        assert!(!edge || v == 0, "{state:?} {tick} touches the border");
                    }
                }
            }
        }
    }
}

#[test]
fn coffee_starts_and_ends_neutral_and_never_jumps() {
    let end = CATALOG[COFFEE].duration;
    assert_eq!(coffee::pose(0.0), Pose::NEUTRAL);
    assert_eq!(coffee::pose(end), Pose::NEUTRAL);
    let mut p = pet(State::Activity);
    let neutral = picture(&pet(State::Idle)).pixels;
    for t in [0.0, end - 0.05, end] {
        p.state_time = t;
        assert!(picture(&p).pixels == neutral, "{t}");
    }
    for n in 1..(end * 120.0) as usize {
        let (a, b) = (n as f64 / 120.0, (n - 1) as f64 / 120.0);
        let (a, b) = (coffee::pose(a), coffee::pose(b));
        assert!((a.y - b.y).abs() < 4.0 && (a.sq - b.sq).abs() * BODY_H < 4.0);
        for side in 0..2 {
            assert!((a.hands[side].y - b.hands[side].y).abs() < 6.0, "{n}");
        }
    }
}

#[test]
fn a_planted_foot_does_not_move_in_the_world() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for id in 1..=4 {
            // Where each sole touched down, in world order.
            let mut planted: [Option<f64>; 4] = [None; 4];
            let mut worst = (0.0, 0, State::Idle);
            let mut contacts = 0;
            tour(id, scale, |p, tick| {
                if tick > 2750 || !matches!(p.state, State::Idle | State::Walk) || !owns(p) {
                    planted = [None; 4];
                    return;
                }
                let pose = pose(p);
                for (n, start) in planted.iter_mut().enumerate() {
                    let i = if p.facing < 0.0 { 3 - n } else { n };
                    if pose.feet[i].y > 0.3 {
                        contacts += usize::from(start.take().is_some());
                        continue;
                    }
                    let x = p.pos.x + (TOES[i] + 2.5 + pose.feet[i].x) * p.facing * scale;
                    let slip = (x - *start.get_or_insert(x)).abs();
                    if slip > worst.0 {
                        worst = (slip, tick, p.state);
                    }
                }
            });
            assert!(contacts > 20, "{contacts}");
            assert!(
                worst.0 <= 1.0_f64.max(0.7 * scale),
                "{scale} {id}: {worst:?}"
            );
        }
    }
}

#[test]
fn a_foot_holds_its_place_through_a_whole_contact() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        let mut p = pet(State::Walk);
        p.display_scale = scale;
        let w = world();
        let mut planted = [None; 4];
        let mut contacts = 0;
        for _ in 0..960 {
            p.update(STEP, &w);
            let pose = pose(&p);
            for (i, start) in planted.iter_mut().enumerate() {
                if pose.feet[i].y > 0.0 {
                    contacts += usize::from(start.take().is_some());
                    continue;
                }
                let x = p.pos.x + pose.feet[i].x * scale;
                let from: f64 = *start.get_or_insert(x);
                assert!((x - from).abs() <= 1.0, "{scale} leg {i}: {from} -> {x}");
            }
        }
        assert!(contacts >= 8, "{contacts}");
    }
}

#[test]
fn states_hand_over_without_a_pop_and_limbs_stay_attached() {
    for id in 1..=4 {
        let mut before: Option<(Pose, State, f64)> = None;
        tour(id, 1.0, |p, tick| {
            if !owns(p) {
                before = None;
                return;
            }
            let now = pose(p);
            if let Some((old, state, side)) = before {
                let old = if side == p.facing {
                    old
                } else {
                    old.mirrored()
                };
                let landing = state != State::Land && p.state == State::Land;
                let d = old.zip(now, |a, b| (a - b).abs());
                assert!(d.lean < 0.06 && d.x < 3.5, "{id} {tick} {state:?}: {d:?}");
                if !landing {
                    assert!(
                        d.sq * BODY_H < 4.5 && d.y < 4.5,
                        "{id} {tick} {state:?} -> {:?}: {d:?}",
                        p.state
                    );
                }
                // On the touch the hands drop with the head at once.
                let limit = if landing { 14.0 } else { 4.5 };
                for hand in d.hands {
                    assert!(hand.x.max(hand.y) < limit, "{id} {tick} {state:?}: {d:?}");
                }
            }
            before = Some((now, p.state, p.facing));
            if tick % 3 != 0 || p.state == State::Activity {
                return;
            }
            let mut c = picture(p);
            let mut stack =
                vec![(FEET_Y as usize - 26) * WIDTH + px(FEET_X + now.x * p.facing) as usize];
            while let Some(i) = stack.pop() {
                if std::mem::take(&mut c.pixels[i]) != 0 {
                    stack.extend([i - 1, i + 1, i - WIDTH, i + WIDTH]);
                }
            }
            assert!(
                c.pixels.iter().all(|&v| v == 0),
                "loose pixels: {id} {tick} {:?}",
                p.state
            );
        });
    }
}

#[test]
fn a_landing_compresses_at_once_rebounds_and_settles() {
    let w = world();
    let mut heights = Vec::new();
    for drop in [30.0, 330.0] {
        let mut p = pet(State::Fall);
        p.pos.y = FLOOR - drop;
        while p.state != State::Land {
            p.update(STEP, &w);
        }
        let first = pose(&p).sq;
        let (mut low, mut high) = (first, first);
        for _ in 0..120 {
            p.update(STEP, &w);
            let sq = pose(&p).sq;
            (low, high) = (low.min(sq), high.max(sq));
        }
        assert!(first < 1.0 && low < first && high > 1.0);
        assert!((pose(&p).sq - 1.0).abs() < 0.01);
        heights.push(low);
    }
    assert!(heights[1] + 0.08 < heights[0], "{heights:?}");
}

#[test]
fn a_planted_sole_is_painted_on_the_same_screen_pixel() {
    let w = world();
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    let mut p = pet(State::Walk);
    let mut planted: [Option<i64>; 4] = [None; 4];
    let mut held = 0;
    for _ in 0..960 {
        p.update(STEP, &w);
        let left = (p.pos.x - FEET_X).round() as i64;
        let feet = pose(&p).feet;
        let c = renderer.frame(&p, false);
        let row = &c.pixels[(FEET_Y as usize - 1) * WIDTH..FEET_Y as usize * WIDTH];
        for (i, start) in planted.iter_mut().enumerate() {
            if feet[i].y > 0.0 {
                *start = None;
                continue;
            }
            // The run of sole pixels around the expected middle of this foot.
            let near = (FEET_X + TOES[i] + 2.5 + feet[i].x) as usize;
            let first = (near - 4..near + 4).find(|&x| row[x] != 0 && row[x - 1] == 0);
            let Some(first) = first else { continue };
            let x = left + first as i64;
            assert_eq!(x, *start.get_or_insert(x), "leg {i}");
            held += 1;
        }
    }
    assert!(held > 1000);
}
