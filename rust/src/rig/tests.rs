use super::draw::px;
use super::*;
use crate::activities::CATALOG;
use crate::engine::{Command, Skin, CURSOR_HOLD_DY};
use crate::palette::Palette;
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
    p.activity = (state == State::Activity).then_some(CATALOG[coffee::SCENE.id].id);
    p
}

fn picture(p: &Pet) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    draw(&mut c, p, Vec2::default());
    c
}

const STATES: [State; 17] = [
    State::Idle,
    State::Walk,
    State::Approach,
    State::Run,
    State::Chase,
    State::Crouch,
    State::Jump,
    State::Fall,
    State::Thrown,
    State::Land,
    State::Dizzy,
    State::Climb,
    State::Ledge,
    State::Hold,
    State::Sit,
    State::Sleep,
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
            4100 => p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w),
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

/// The look that the owner decided to keep: the standing sprite of 0.17.1.
#[test]
fn neutral_pose_is_the_sprite_of_0_17_pixel_for_pixel() {
    for color in [crate::palette::DEFAULT_BODY_COLOR, 0x565D69, 0x101010] {
        let tone = Palette::from_rgb(color);
        let mut sprite = Canvas::new(WIDTH, HEIGHT);
        // From the feet anchor: left, top, width, height.
        for (x, y, w, h, color) in [
            (-30, -55, 60, 35, tone.body),
            (-25, -55, 15, 5, tone.highlight),
            (-40, -40, 10, 10, tone.body),
            (30, -40, 10, 10, tone.body),
            (-20, -45, 5, 10, tone.eyes),
            (15, -45, 5, 10, tone.eyes),
            (-30, -20, 60, 5, tone.shadow),
            (-25, -15, 5, 15, tone.shadow),
            (-15, -15, 5, 15, tone.shadow),
            (10, -15, 5, 15, tone.shadow),
            (20, -15, 5, 15, tone.shadow),
        ] {
            sprite.fill(FEET_X as i32 + x, FEET_Y as i32 + y, w, h, color);
        }
        let mut p = pet(State::Idle);
        p.body_color = color;
        assert!(picture(&p).pixels == sprite.pixels);
        p.facing = -1.0;
        for row in sprite.pixels.as_chunks_mut::<WIDTH>().0 {
            row.reverse();
        }
        assert!(picture(&p).pixels == sprite.pixels);
    }
}

/// The knuckles as they appear on the desktop, against the real pointer.
fn painted_palms(renderer: &mut Renderer, p: &Pet, cursor: Vec2) {
    let scale = p.display_scale;
    let left = (p.pos.x - FEET_X * scale).round();
    let top = (p.pos.y - FEET_Y * scale).round();
    let color = crate::palette::Palette::from_rgb(p.body_color).highlight;
    let c = renderer.frame_scaled(p, false, scale);
    // Within one sprite pixel; the window adds its own rounding.
    let near = scale.max(1.0) + 0.5;
    for side in [-1.0, 1.0] {
        let palm = Vec2::new(cursor.x + side * 10.0 * scale, cursor.y);
        // Knuckles: 6 px wide around the point, from 3 px above to 1 below.
        let (mut low, mut high) = (Vec2::new(1e9, 1e9), Vec2::new(-1e9, -1e9));
        for (i, _) in c.pixels.iter().enumerate().filter(|(_, &v)| v == color) {
            let x = left + (i % c.width) as f64;
            let y = top + (i / c.width) as f64;
            if (x + 0.5 - palm.x).abs() < 7.0 * scale && (y + 0.5 - palm.y).abs() < 9.0 * scale {
                low = Vec2::new(low.x.min(x), low.y.min(y));
                high = Vec2::new(high.x.max(x + 1.0), high.y.max(y + 1.0));
            }
        }
        for (what, seen, wanted) in [
            ("left", low.x, palm.x - 3.0 * scale),
            ("right", high.x, palm.x + 3.0 * scale),
            ("top", low.y, palm.y - 3.0 * scale),
            ("bottom", high.y, palm.y + scale),
        ] {
            assert!(
                (seen - wanted).abs() <= near,
                "{what} {side} at {scale}, facing {}: {seen} for {wanted}",
                p.facing
            );
        }
    }
}

#[test]
fn pins_are_the_engine_point_at_every_scale() {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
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
                let [Some(rear), Some(front)] = pins(&p).hands else {
                    panic!("no grip")
                };
                assert!(rear.firm && front.firm);
                // The pointer of the desktop, not the engine's own idea of it.
                let middle = Vec2::new((rear.at.x + front.at.x) / 2.0, rear.at.y);
                let at = Vec2::new(
                    p.pos.x + middle.x * scale * p.facing,
                    p.pos.y + middle.y * scale,
                );
                assert!(
                    (at.x - w.cursor.x).abs() < 1e-6 && (at.y - w.cursor.y).abs() < 1e-6,
                    "{scale} {side} {step}: {at:?} {:?}",
                    w.cursor
                );
                if step % 5 == 0 {
                    painted_palms(&mut renderer, &p, w.cursor);
                }
            }
            assert!(p.rig.sway.offset.abs() > 0.01);
        }
    }
}

#[test]
fn a_scrubbed_pet_has_no_inertia_and_shows_the_target() {
    for state in STATES {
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
    for scene in 0..4 {
        let mut runs = Vec::new();
        for fps in [30, 60, 144, 240] {
            let mut w = world();
            let mut p = pet([State::Walk, State::Hold, State::Idle, State::Idle][scene]);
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
                if scene == 3 {
                    // Every rate sees the same smooth way of the hand.
                    let t = f64::from(n) / f64::from(fps);
                    let x = 900.0 + 90.0 * corner_ease((t - 0.2) / 0.5);
                    p.drag_from_pointer(
                        Vec2::new(x, FLOOR - 100.0),
                        Vec2::new(x, FLOOR - 150.0),
                        Vec2::default(),
                    );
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
fn every_picture_mirrors_exactly_and_stays_on_the_canvas() {
    for state in STATES {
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
                    let rows = |c: &'_ Canvas| c.pixels.as_chunks::<WIDTH>().0.to_vec();
                    for (y, (a, b)) in rows(&right).iter().zip(&rows(&left)).enumerate() {
                        assert!(a.iter().eq(b.iter().rev()), "{state:?} {tick} row {y}");
                        let empty = if y == 0 || y == HEIGHT - 1 {
                            a.iter().all(|&v| v == 0)
                        } else {
                            a[0] == 0 && a[WIDTH - 1] == 0
                        };
                        assert!(empty, "{state:?} {tick} touches the border");
                    }
                }
            }
        }
    }
}

#[test]
fn coffee_starts_and_ends_neutral_and_never_jumps() {
    let end = CATALOG[coffee::SCENE.id].duration;
    assert_eq!((coffee::SCENE.pose)(0.0), Pose::NEUTRAL);
    assert_eq!((coffee::SCENE.pose)(end), Pose::NEUTRAL);
    let mut p = pet(State::Activity);
    let neutral = picture(&pet(State::Idle)).pixels;
    for t in [0.0, end - 0.05, end] {
        p.state_time = t;
        assert!(picture(&p).pixels == neutral, "{t}");
    }
    for n in 1..(end * 120.0) as usize {
        let (a, b) = (n as f64 / 120.0, (n - 1) as f64 / 120.0);
        let (a, b) = ((coffee::SCENE.pose)(a), (coffee::SCENE.pose)(b));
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
                if tick > 2750 || !matches!(p.state, State::Idle | State::Walk) {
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
    for (scale, gait) in [0.75, 1.0, 2.0, 3.0]
        .into_iter()
        .flat_map(|scale| [(scale, State::Walk), (scale, State::Run)])
    {
        let mut p = pet(gait);
        p.pos.x = 300.0;
        p.display_scale = scale;
        let w = world();
        let mut planted = [None; 4];
        let mut contacts = 0;
        for _ in 0..960 {
            // Neither a decision to stop nor to turn.
            (p.state, p.facing) = (gait, 1.0);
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
                if !landing {
                    // A sole comes down on the floor at once, never later.
                    for foot in d.feet {
                        assert!(
                            foot.x.max(foot.y) < 4.5,
                            "{id} {tick} {state:?} -> {:?}: {d:?}",
                            p.state
                        );
                    }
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
fn a_landing_compresses_rebounds_and_settles() {
    let w = world();
    let mut heights = Vec::new();
    for drop in [30.0, 330.0] {
        let mut p = pet(State::Fall);
        p.show_variant(Some(0));
        p.pos.y = FLOOR - drop;
        while p.state != State::Land {
            p.update(STEP, &w);
        }
        let first = pose(&p).sq;
        let (mut low, mut high, mut lowest) = (first, 0.0_f64, 0);
        for tick in 1..=120 {
            p.update(STEP, &w);
            let sq = pose(&p).sq;
            if sq < low {
                (low, lowest) = (sq, tick);
            }
            if tick > 30 {
                high = high.max(sq);
            }
        }
        // Down in about three pictures of 20 ms: neither at once nor late.
        assert!((10..=18).contains(&lowest), "{lowest}");
        assert!(low < 1.0 && high > 1.0);
        assert!((pose(&p).sq - 1.0).abs() < 0.01);
        heights.push(low);
    }
    assert!(heights[1] + 0.08 < heights[0], "{heights:?}");
}

#[test]
fn a_heavy_landing_stays_down_and_a_rubber_one_bounces() {
    let w = world();
    let sq = |way: usize| {
        let mut p = pet(State::Fall);
        p.show_variant(Some(way));
        p.pos.y = FLOOR - 330.0;
        while p.state != State::Land {
            p.update(STEP, &w);
        }
        let mut track = Vec::new();
        while p.state == State::Land {
            track.push(pose(&p).sq);
            assert!(pose(&p).feet.iter().all(|foot| foot.y >= 0.0));
            p.update(STEP, &w);
        }
        assert!(track.windows(2).all(|v| (v[0] - v[1]).abs() * BODY_H < 2.5));
        assert!((track[track.len() - 1] - 1.0).abs() < 0.01);
        track
    };
    let [soft, heavy, rubber] = [0, 1, 2].map(sq);
    let at = |track: &[f64], t: f64| track[(t / STEP) as usize];
    assert!(at(&heavy, 0.2) < 0.85 && at(&soft, 0.2) > 1.0);
    let turns = |track: &[f64]| {
        let up = track.windows(2).map(|v| v[1] > v[0]).collect::<Vec<_>>();
        up.windows(2).filter(|v| v[0] != v[1]).count()
    };
    assert!(turns(&rubber) > turns(&soft), "bounces");
}

/// Screen columns where each planted sole starts, as the application shows it.
fn soles(renderer: &mut Renderer, p: &Pet) -> [Option<i64>; 4] {
    let scale = p.display_scale;
    let left = (p.pos.x - FEET_X * scale).round() as i64;
    let feet = pose(p).feet;
    let c = renderer.frame_scaled(p, false, scale);
    let y = ((FEET_Y - 2.0) * scale).ceil() as usize;
    let row = &c.pixels[y * c.width..(y + 1) * c.width];
    std::array::from_fn(|i| {
        if feet[i].y > 0.0 {
            return None;
        }
        // The run of sole pixels around the expected middle of this foot.
        let middle = FEET_X + (TOES[i] + 2.5 + feet[i].x) * facing(p);
        let near = |d: f64| ((middle + d) * scale).round() as usize;
        (near(-4.0)..near(4.0))
            .find(|&x| row[x] != 0 && row[x - 1] == 0)
            .map(|x| left + x as i64)
    })
}

/// How far a sole may wander because its window sits on whole screen pixels
/// while its own pixels are `scale` wide.
fn grid(scale: f64) -> i64 {
    [1, 0, 1, 2][[0.75, 1.0, 2.0, 3.0]
        .iter()
        .position(|&s| s == scale)
        .unwrap()]
}

#[test]
fn a_planted_sole_is_painted_on_the_same_screen_pixel() {
    let w = world();
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for side in [-1.0, 1.0] {
            let mut p = pet(State::Walk);
            p.display_scale = scale;
            p.facing = side;
            let mut planted: [Option<(i64, i64)>; 4] = [None; 4];
            let mut held = 0;
            for _ in 0..600 {
                p.update(STEP, &w);
                for (i, x) in soles(&mut renderer, &p).into_iter().enumerate() {
                    let Some(x) = x else {
                        if pose(&p).feet[i].y > 0.0 {
                            planted[i] = None;
                        }
                        continue;
                    };
                    let (low, high) = planted[i].get_or_insert((x, x));
                    (*low, *high) = ((*low).min(x), (*high).max(x));
                    let slip = *high - *low;
                    assert!(slip <= grid(scale), "{scale} {side} leg {i}: {slip}");
                    held += 1;
                }
            }
            assert!(held > 600, "{scale}: {held}");
        }
    }
}

#[test]
fn soles_ride_on_a_moving_window_without_shimmer() {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    for scale in [0.75, 1.0, 2.0, 3.0] {
        let mut w = world();
        let mut p = walker_on_window(&mut w, scale);
        p.set_state_for_test(State::Idle);
        let mut planted: [Option<(i64, i64)>; 4] = [None; 4];
        for tick in 0..240 {
            w.windows[0].rect.x += f64::from(tick % 3);
            p.update(STEP, &w);
            let on = w.windows[0].rect.x as i64;
            for (i, x) in soles(&mut renderer, &p).into_iter().enumerate() {
                let Some(x) = x else {
                    if pose(&p).feet[i].y > 0.0 {
                        planted[i] = None;
                    }
                    continue;
                };
                let x = x - on;
                let (low, high) = planted[i].get_or_insert((x, x));
                (*low, *high) = ((*low).min(x), (*high).max(x));
                assert!(*high - *low <= grid(scale), "{scale} {tick} leg {i}");
            }
        }
        assert!(planted.iter().all(Option::is_some));
    }
}

#[test]
fn feet_in_the_air_do_not_follow_the_window_grid() {
    let mut plain = Renderer::new().unwrap();
    let mut windowed = Renderer::new().unwrap();
    windowed.in_window = true;
    for (state, vy) in [
        (State::Jump, -300.0),
        (State::Jump, 200.0),
        (State::Fall, 700.0),
        (State::Hold, 0.0),
    ] {
        let mut p = pet(state);
        p.state_time = 0.4;
        p.vel.y = vy;
        for step in 0..10 {
            p.pos.x = 900.0 + f64::from(step) / 10.0;
            let same = plain.frame(&p, false).pixels == windowed.frame(&p, false).pixels;
            assert!(same, "{state:?} {step}");
        }
    }
}

fn window(x: f64) -> crate::WindowInfo {
    crate::WindowInfo {
        id: 7,
        rect: crate::Rect::new(x, 700.0, 900.0, 300.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }
}

/// A pet that walks on a window, already caught in the middle of a step.
fn walker_on_window(w: &mut World, scale: f64) -> Pet {
    w.windows = vec![window(500.0)];
    let mut p = pet(State::Fall);
    p.display_scale = scale;
    p.pos = Vec2::new(900.0, 690.0);
    for _ in 0..200 {
        p.update(STEP, w);
    }
    assert!(p.surface.is_some());
    p.set_state_for_test(State::Walk);
    for _ in 0..150 {
        p.update(STEP, w);
    }
    assert_eq!((p.state, p.pos.y), (State::Walk, 700.0));
    p
}

/// Largest offset of a foot from its resting toe.
fn stretch(p: &Pet) -> f64 {
    pose(p).feet.iter().fold(0.0, |far, f| f.x.abs().max(far))
}

/// Largest change of a visible channel between two pictures of one pet.
fn pop(a: (Pose, f64), b: (Pose, f64)) -> f64 {
    let old = if a.1 == b.1 { a.0 } else { a.0.mirrored() };
    let d = old.zip(b.0, |a, b| (a - b).abs());
    let mut worst = d.x.max(d.y).max(d.sq * BODY_H).max(d.lean * BODY_W / 2.0);
    for v in d.feet.into_iter().chain(d.hands) {
        worst = worst.max(v.x).max(v.y);
    }
    worst
}

fn shown(p: &Pet) -> (Pose, f64) {
    (pose(p), facing(p))
}

#[test]
fn a_moving_window_carries_the_feet() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        let mut w = world();
        let mut still = walker_on_window(&mut w, scale);
        still.set_state_for_test(State::Idle);
        let mut moved = still.clone();
        let mut far = w.clone();
        for _ in 0..60 {
            far.windows[0].rect.x += 5.0;
            still.update(STEP, &w);
            moved.update(STEP, &far);
            assert_eq!((still.state, moved.state), (State::Idle, State::Idle));
            assert!((moved.pos.x - far.windows[0].rect.x - still.pos.x + 500.0).abs() < 1e-6);
            for (a, b) in pose(&still).feet.iter().zip(pose(&moved).feet) {
                assert!((a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
            }
        }
    }
}

#[test]
fn legs_never_stretch_past_a_stride() {
    let w = world();
    // Pushed along the floor in small jumps while it closes its stance.
    for shift in [-15.0, 15.0] {
        let mut p = pet(State::Walk);
        for _ in 0..150 {
            p.update(STEP, &w);
        }
        p.set_state_for_test(State::Idle);
        for _ in 0..8 {
            p.pos.x += shift;
            p.update(STEP, &w);
            assert!(stretch(&p) <= STRIDE, "{}", stretch(&p));
        }
    }
    // A fast landing slides over its own soles.
    let mut p = pet(State::Fall);
    p.pos.y -= 300.0;
    p.vel.x = 1200.0;
    let mut landed = 0;
    for _ in 0..200 {
        p.update(STEP, &w);
        if p.state == State::Land {
            landed += 1;
            assert!(stretch(&p) <= STRIDE, "{landed}: {}", stretch(&p));
        }
    }
    assert!(landed > 10);
}

#[test]
fn a_teleport_drops_the_hand_off() {
    let w = world();
    let mut p = pet(State::Walk);
    for _ in 0..150 {
        p.update(STEP, &w);
    }
    p.set_state_for_test(State::Idle);
    p.update(STEP, &w);
    assert_ne!(pose(&p).feet, target(&p).feet);
    p.pos.x += 400.0;
    p.update(STEP, &w);
    assert_eq!(pose(&p).feet, target(&p).feet);
}

#[test]
fn activities_hand_over_and_a_restarted_scene_does_not_pop() {
    let w = world();
    let scene = CATALOG[coffee::SCENE.id].id;
    for next in [CATALOG[coffee::SCENE.id].id, CATALOG[20].id] {
        for facing in [-1.0, 1.0] {
            let mut p = pet(State::Idle);
            p.facing = facing;
            p.command(Command::Activity(scene), &w);
            for _ in 0..(2.42 / STEP) as usize {
                p.update(STEP, &w);
            }
            // Mid hop, arms up.
            assert!(pose(&p).hands[0].y > 15.0);
            let before = shown(&p);
            p.command(Command::Activity(next), &w);
            assert_eq!(p.state, State::Activity);
            assert!(p.state_time < STEP);
            let mut last = before;
            for n in 0..60 {
                let now = shown(&p);
                assert!(pop(last, now) < 4.0, "{n}: {}", pop(last, now));
                last = now;
                p.update(STEP, &w);
            }
            assert_eq!(pose(&p).hands, target(&p).hands);
        }
    }
}

#[test]
fn pair_scenes_never_show_a_pose_for_one_step() {
    use crate::social::{SocialCoordinator, SocialKind};
    for kind in [SocialKind::Tower, SocialKind::Leapfrog, SocialKind::Tag] {
        let w = world();
        let mut pets: Vec<Pet> = (0..2)
            .map(|i| {
                let mut p = pet(State::Idle);
                p.id = i + 1;
                p.pos.x += 82.0 * i as f64;
                p
            })
            .collect();
        let mut c = SocialCoordinator::new();
        c.request_for(1, Some(kind));
        c.update(0.0, pets.iter_mut(), &w);
        let mut flights = 0;
        let mut before: Vec<_> = pets.iter().map(|p| (shown(p), p.state)).collect();
        for tick in 0..12 * 240 {
            for p in &mut pets {
                p.update(STEP, &w);
            }
            c.update(STEP, pets.iter_mut(), &w);
            for (p, before) in pets.iter().zip(&mut before) {
                let now = (shown(p), p.state);
                flights += usize::from(before.1 != now.1 && now.1 == State::Jump);
                if before.1 != now.1 && now.1 != State::Land {
                    let far = pop(before.0, now.0);
                    assert!(
                        far < 2.0,
                        "{kind:?} {tick} {:?} -> {:?}: {far}",
                        before.1,
                        now.1
                    );
                }
                *before = now;
            }
        }
        assert_eq!(c.stats.completed, 1);
        assert!(flights > 0 || kind == SocialKind::Tag);
    }
}

#[test]
fn moving_a_paused_or_hidden_pet_gives_it_no_kick() {
    let w = world();
    for hidden in [false, true] {
        for shift in [-12.0, 12.0, 700.0] {
            for state in [State::Idle, State::Walk] {
                let mut p = pet(state);
                for _ in 0..150 {
                    p.update(STEP, &w);
                }
                p.set_state_for_test(State::Idle);
                p.update(STEP, &w);
                let mut free = p.clone();
                if hidden {
                    p.note_desktop_hidden();
                } else {
                    p.note_desktop_presented(true);
                }
                p.pos.x += shift;
                for _ in 0..40 {
                    p.update(STEP, &w);
                    free.update(STEP, &w);
                    assert!(pop(shown(&p), shown(&free)) < 0.8, "{hidden} {shift}");
                }
            }
        }
    }
}

#[test]
fn hand_offs_are_mirror_images() {
    let run = |side: f64| {
        let w = World {
            work_areas: vec![crate::Rect::new(-600.0, 0.0, 1200.0, FLOOR)],
            ..world()
        };
        let mut p = pet(State::Idle);
        (p.pos.x, p.facing) = (0.0, side);
        let mut seen = Vec::new();
        for tick in 0..1500 {
            match tick {
                10 | 300 => p.set_state_for_test(State::Walk),
                // Stops mid-step, turns while closing the stance, turns in
                // the middle of a step.
                160 | 500 => p.set_state_for_test(State::Idle),
                175 | 400 => p.facing = -p.facing,
                520 => p.jump(),
                800 | 1200 => p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w),
                1210 => p.facing = -p.facing,
                1300 => p.set_state_for_test(State::Walk),
                _ => {}
            }
            p.update(STEP, &w);
            seen.push((shown(&p), p.state, p.pos.x, picture(&p).pixels));
        }
        seen
    };
    let (right, left) = (run(1.0), run(-1.0));
    let mut landed = false;
    for (tick, (a, b)) in right.iter().zip(&left).enumerate() {
        assert_eq!(a.1, b.1, "{tick}");
        assert_eq!((a.0).1, -(b.0).1, "{tick}");
        assert!((a.2 + b.2).abs() < 1e-9, "{tick}: {} {}", a.2, b.2);
        assert!(pop(((a.0).0, 1.0), ((b.0).0, 1.0)) < 1e-9, "{tick}");
        for (i, &v) in a.3.iter().enumerate() {
            let (x, y) = (i % WIDTH, i / WIDTH);
            assert_eq!(v, b.3[y * WIDTH + WIDTH - 1 - x], "{tick}");
        }
        landed |= a.1 == State::Land;
    }
    assert!(landed);
}

fn paint(pose: &Pose, pins: &Pins, flip: bool) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    super::draw::paint_for_test(&mut c, *pose, pins, flip);
    c
}

#[test]
fn every_channel_shows_and_mirrors() {
    let neutral = paint(&Pose::NEUTRAL, &Pins::NONE, false).pixels;
    assert!(neutral == picture(&pet(State::Idle)).pixels);
    let changes: [fn(&mut Pose); 14] = [
        |p| p.eyes[0].open = 0.1,
        |p| p.eyes[1].open = 0.5,
        |p| p.eyes[0].happy = 1.0,
        |p| p.eyes[1].squeeze = 1.0,
        |p| p.eyes[0].angry = 1.0,
        |p| p.eyes[1].angry = 1.0,
        |p| p.eyes_both(|eye| eye.flat = 1.0),
        |p| p.over[0] = 16.0,
        |p| p.over = [20.0, 14.0],
        |p| p.arm[1] = 0.3,
        |p| p.soot = 0.4,
        |p| p.soot = 1.0,
        |p| p.hidden = 1.0,
        // Crouch and leg spread need no channel of their own.
        |p| {
            p.y = -7.0;
            p.feet = [-6.0, -2.0, 2.0, 6.0].map(|x| Vec2::new(x, 0.0));
        },
    ];
    for (n, change) in changes.iter().enumerate() {
        let mut pose = Pose::NEUTRAL;
        change(&mut pose);
        let right = paint(&pose, &Pins::NONE, false);
        let left = paint(&pose, &Pins::NONE, true);
        assert!(right.pixels != neutral, "channel {n} shows nothing");
        for (i, &v) in right.pixels.iter().enumerate() {
            let (x, y) = (i % WIDTH, i / WIDTH);
            assert_eq!(v, left.pixels[y * WIDTH + WIDTH - 1 - x], "channel {n}");
        }
        assert_eq!(pose.mirrored().mirrored(), pose);
    }
    assert!(paint(
        &Pose {
            hidden: 1.0,
            ..Pose::NEUTRAL
        },
        &Pins::NONE,
        false
    )
    .pixels
    .iter()
    .all(|&v| v == 0));
}

#[test]
fn pinned_parts_stay_put_whatever_the_body_does() {
    let ink = |c: &Canvas, x: f64, y: f64| {
        c.pixels[(FEET_Y + y) as usize * WIDTH + (FEET_X + x) as usize]
    };
    let palette = crate::palette::Palette::from_rgb(crate::palette::DEFAULT_BODY_COLOR);
    let hand = |x: f64, y: f64| {
        Some(Pin {
            at: Vec2::new(x, y),
            reach: 1.0,
            firm: true,
        })
    };
    let pins = Pins {
        hands: [None, hand(48.0, -52.0)],
        feet: [Some(Vec2::new(-30.0, -4.0)), None, None, None],
        head: Some(Vec2::new(3.0, -61.0)),
        far: None,
    };
    for (sq, y, lean) in [(1.0, 0.0, 0.0), (0.85, -3.0, 0.0), (1.1, 6.0, 0.0)] {
        let pose = Pose {
            sq,
            y,
            lean,
            ..Pose::NEUTRAL
        };
        let c = paint(&pose, &pins, false);
        // Knuckles, the sole's last row and the first row of the head.
        assert_eq!(ink(&c, 48.0, -52.0), palette.highlight);
        assert_eq!(ink(&c, -30.0, -5.0), palette.shadow);
        assert_eq!(ink(&c, -30.0, -4.0), 0);
        assert_ne!(ink(&c, 3.0, -61.0), 0);
        assert_eq!(ink(&c, 3.0, -62.0), 0);
    }
}

#[test]
fn a_run_flies_leans_and_is_not_a_fast_walk() {
    let w = world();
    let mut seen = Vec::new();
    for gait in [State::Walk, State::Run] {
        let mut p = pet(gait);
        p.pos.x = 300.0;
        let (mut flight, mut lean) = (0, 0.0);
        for _ in 0..720 {
            (p.state, p.facing) = (gait, 1.0);
            p.update(STEP, &w);
            if p.state != gait {
                continue;
            }
            let pose = pose(&p);
            flight += usize::from(pose.feet.iter().all(|foot| foot.y > 1.0));
            lean += pose.lean / 720.0;
        }
        seen.push((flight, lean));
    }
    // The step out of a stop may lift both pairs for a moment.
    assert!(seen[0].0 < 10, "{seen:?}");
    assert!(seen[1].0 > 60, "{seen:?}");
    assert!(seen[1].1 > 1.8 * seen[0].1, "{seen:?}");
}

/// A chase after a pointer on the floor; `at` moves it, `see` gets every step.
fn chase(scale: f64, at: impl Fn(usize) -> f64, mut see: impl FnMut(&Pet, usize)) {
    let mut w = world();
    let mut p = pet(State::Idle);
    p.display_scale = scale;
    p.pos.x = 600.0;
    w.cursor = Vec2::new(at(0), FLOOR - 12.0);
    p.command(Command::Chase, &w);
    for tick in 0..960 {
        w.cursor.x = at(tick);
        p.update(STEP, &w);
        see(&p, tick);
    }
}

#[test]
fn a_chase_turns_and_stops_without_a_pop_or_a_slide() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        let mut before: Option<(Pose, f64)> = None;
        let mut planted: [Option<f64>; 4] = [None; 4];
        let mut stops = 0;
        let turn = |tick| if tick < 400 { 1000.0 } else { 700.0 };
        chase(scale, turn, |p, tick| {
            let now = shown(p);
            if let Some(before) = before.replace(now) {
                assert!(
                    pop(before, now) < 4.5,
                    "{scale} {tick}: {}",
                    pop(before, now)
                );
            }
            stops += usize::from(p.rig.leaving.is_some_and(|from| from.brake));
            for (n, start) in planted.iter_mut().enumerate() {
                let i = if p.facing < 0.0 { 3 - n } else { n };
                if now.0.feet[i].y > 0.3 {
                    *start = None;
                    continue;
                }
                let x = p.pos.x + (TOES[i] + 2.5 + now.0.feet[i].x) * p.facing * scale;
                let slip = (x - *start.get_or_insert(x)).abs();
                assert!(
                    slip <= 1.0_f64.max(0.7 * scale),
                    "{scale} {tick} leg {i}: {slip}"
                );
            }
        });
        assert!(stops > 60, "{stops}");
    }
}

#[test]
fn a_slow_pointer_is_followed_by_a_walk() {
    for speed in [12.0, 40.0, 90.0] {
        let mut before: Option<(Pose, f64)> = None;
        let mut steps = 0;
        let mut lifted = false;
        chase(
            1.0,
            |tick| 600.0 + speed * tick as f64 / 240.0,
            |p, tick| {
                let now = shown(p);
                if let Some(before) = before.replace(now) {
                    assert!(
                        pop(before, now) < 3.0,
                        "{speed} {tick}: {}",
                        pop(before, now)
                    );
                }
                for foot in now.0.feet {
                    assert!(foot.x.abs() <= STRIDE && (-0.01..12.0).contains(&foot.y));
                }
                let up = now.0.feet[0].y > 1.0;
                steps += usize::from(up && !lifted);
                lifted = up;
            },
        );
        // Four seconds of travel, one step of this foot per cycle.
        let cycles = (speed * 4.0 / cycle(&pet(State::Walk))) as usize;
        assert!(
            (cycles..=cycles + 3).contains(&steps),
            "{speed}: {steps} {cycles}"
        );
    }
}

/// A pet in the hand of the user: `at` gives the pointer from the start.
fn carry(
    p: &mut Pet,
    w: &World,
    grip: Vec2,
    at: impl Fn(f64) -> Vec2,
    mut see: impl FnMut(&Pet, Vec2),
) {
    let (start, scale) = (p.pos, p.display_scale);
    for tick in 0..480 {
        let t = tick as f64 * STEP;
        if tick % 4 == 0 {
            let (now, old) = (at(t), at((t - 1.0 / 60.0).max(0.0)));
            let feet = Vec2::new(start.x + now.x, start.y + now.y);
            p.drag_from_pointer(
                feet,
                Vec2::new(feet.x + grip.x * scale, feet.y + grip.y * scale),
                Vec2::new((now.x - old.x) * 60.0, (now.y - old.y) * 60.0),
            );
        }
        p.update(STEP, w);
        let pointer = Vec2::new(p.pos.x + grip.x * scale, p.pos.y + grip.y * scale);
        see(p, pointer);
    }
}

fn shake(t: f64) -> Vec2 {
    let on = corner_ease((t - 0.2) / 0.3);
    Vec2::new(
        150.0 * on * (t * 9.0).sin(),
        -120.0 * on - 40.0 * on * (t * 13.0).sin(),
    )
}

#[test]
fn a_carried_body_hangs_from_the_pointer() {
    let w = world();
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for side in [-1.0, 1.0] {
            for grip in [
                Vec2::new(0.0, -50.0),
                Vec2::new(-26.0, -45.0),
                Vec2::new(22.0, -20.0),
            ] {
                let mut p = pet(State::Idle);
                p.display_scale = scale;
                p.facing = side;
                let mut turned: f64 = 0.0;
                let mut n = 0;
                carry(&mut p, &w, grip, shake, |p, pointer| {
                    n += 1;
                    if n < 40 {
                        return;
                    }
                    let pose = pose(p);
                    turned = turned.max(pose.lean.abs());
                    let (u, v) = (grip.x * side, -grip.y - LEG - BODY_H / 2.0);
                    let (u, v) = (u * pose.sq.powf(-0.55), v * pose.sq);
                    let x = pose.x + u + pose.skew * v;
                    let y = LEG + pose.y + BODY_H * pose.sq / 2.0 + v - pose.lean * u;
                    let at = Vec2::new(p.pos.x + x * side * scale, p.pos.y - y * scale);
                    assert!(
                        (at.x - pointer.x).abs() < 1e-6 && (at.y - pointer.y).abs() < 1e-6,
                        "{scale} {side} {grip:?}: {at:?} {pointer:?}"
                    );
                    if n % 7 == 0 {
                        // Something of the trunk is painted under the pointer.
                        let c = renderer.frame_scaled(p, false, scale);
                        let left = (p.pos.x - FEET_X * scale).round();
                        let top = (p.pos.y - FEET_Y * scale).round();
                        let (x, y) = (pointer.x - left, pointer.y - top);
                        assert_ne!(c.pixels[y as usize * c.width + x as usize], 0);
                    }
                });
                assert!(turned > 0.1, "{turned}");
            }
        }
    }
}

#[test]
fn carried_thrown_and_dizzy_hand_over_without_a_pop() {
    let w = world();
    for (id, throw) in [
        (1, Vec2::new(0.0, 0.0)),
        (2, Vec2::new(500.0, -500.0)),
        (3, Vec2::new(-900.0, -1300.0)),
        (4, Vec2::new(1500.0, 900.0)),
    ] {
        let mut p = pet(State::Walk);
        p.id = id;
        p.update(STEP, &w);
        let mut before = shown(&p);
        let mut state = p.state;
        let mut seen = Vec::new();
        let mut pos = p.pos;
        let mut check = |p: &Pet, held: bool| {
            let now = shown(p);
            let landing = p.state != state && matches!(p.state, State::Land | State::Dizzy);
            // A pointer jumps once per host frame and the body stays behind.
            let moved = (p.pos.x - pos.x).hypot(p.pos.y - pos.y);
            pos = p.pos;
            let limit = if held { 4.0 + 1.7 * moved } else { 6.0 };
            let far = pop(before, now);
            assert!(
                landing || far < limit,
                "{id} {state:?} -> {:?}: {far}",
                p.state
            );
            (before, state) = (now, p.state);
            if seen.last() != Some(&p.state) {
                seen.push(p.state);
            }
        };
        carry(&mut p, &w, Vec2::new(10.0, -48.0), shake, |p, _| {
            check(p, true)
        });
        p.release_from_pointer(throw);
        for _ in 0..1500 {
            p.update(STEP, &w);
            check(&p, false);
        }
        assert_eq!(p.state, State::Idle);
        assert!((pose(&p).lean - target(&p).lean).abs() < 1e-6);
        if id == 3 {
            assert!(seen.contains(&State::Dizzy), "{seen:?}");
        }
    }
}

#[test]
fn a_tumble_follows_the_angle_of_the_engine() {
    let w = world();
    let mut p = pet(State::Idle);
    p.pos.x = 960.0;
    assert!(p.knock_back(crate::engine::Knock {
        direction: 1.0,
        strength: 900.0,
    }));
    let mut angles = std::collections::BTreeSet::new();
    while p.state != State::Dizzy {
        p.update(STEP, &w);
        let Turn { angle, press, .. } = turn(&p);
        let off = (angle - p.tilt).rem_euclid(std::f64::consts::TAU);
        assert!(off.min(std::f64::consts::TAU - off) <= std::f64::consts::PI / 48.0 + 1e-9);
        assert!((0.6..=1.0).contains(&press));
        angles.insert((angle * 1000.0) as i64);
    }
    assert!(angles.len() > 20, "{}", angles.len());
}

/// From the floor up a side of a window (or its face) and onto its top.
fn ascent(scale: f64, side: f64, front: bool, see: impl FnMut(&Pet, &World, usize)) {
    ascent_with(scale, side, front, None, see);
}

fn ascent_with(
    scale: f64,
    side: f64,
    front: bool,
    way: Option<usize>,
    mut see: impl FnMut(&Pet, &World, usize),
) {
    let mut w = world();
    w.windows = vec![crate::WindowInfo {
        rect: crate::Rect::new(700.0, 500.0, 500.0, 540.0),
        ..window(0.0)
    }];
    let mut p = pet(State::Idle);
    p.display_scale = scale;
    p.facing = side;
    p.show_variant(way);
    if front {
        p.pos.x = 950.0;
        (p.surface, p.climb_front) = (Some(0), true);
        p.set_state_for_test(State::Climb);
    } else {
        p.pos.x = if side < 0.0 { 620.0 } else { 1280.0 };
        p.command(Command::Climb, &w);
    }
    let mut states = Vec::new();
    for tick in 0..3300 {
        if (300..360).contains(&tick) {
            // The user drags the window meanwhile.
            w.windows[0].rect.x += 1.0;
            w.windows[0].rect.y -= f64::from(u8::from(tick % 2 == 0));
        }
        p.update(STEP, &w);
        p.bubble = None;
        see(&p, &w, tick);
        if states.last() != Some(&p.state) {
            states.push(p.state);
        }
    }
    assert!(
        states.ends_with(&[State::Climb, State::Ledge, State::Idle]),
        "{states:?}"
    );
    assert_eq!(p.pos.y, w.windows[0].rect.y);
}

#[test]
fn climbing_hands_and_soles_hold_points_of_the_window() {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for side in [-1.0, 1.0] {
            // Held places from the corner of the window, and how often they changed.
            let mut hands: [Option<Vec2>; 2] = [None; 2];
            let mut feet: [Option<Vec2>; 4] = [None; 4];
            let (mut grabs, mut steps) = (0, 0);
            ascent(scale, side, false, |p, w, tick| {
                let rect = w.windows[0].rect;
                let corner = Vec2::new(if side < 0.0 { rect.x } else { rect.right() }, rect.y);
                if p.state != State::Climb || p.rig.finish.is_some() {
                    return;
                }
                // Forward is away from the window: x < 0 is over its edge.
                let place = |at: Vec2| {
                    Vec2::new(
                        (p.pos.x - corner.x) * p.facing + at.x * scale,
                        p.pos.y - corner.y + at.y * scale,
                    )
                };
                let pins = pins(p);
                for (hand, pin) in hands.iter_mut().zip([pins.hands[0], pins.far]) {
                    let Some(pin) = pin.filter(|pin| pin.reach == 1.0) else {
                        continue;
                    };
                    let at = place(pin.at);
                    if at.x > 1e-6 {
                        // Off the wall: it reaches for the next hold.
                        grabs += usize::from(hand.take().is_some());
                        continue;
                    }
                    assert!(at.y > 0.0 && at.x.abs() < 1e-6, "{scale} {tick}: {at:?}");
                    let from = *hand.get_or_insert(at);
                    assert!(
                        (at.y - from.y).abs() < 1e-6,
                        "{scale} {tick}: {from:?} {at:?}"
                    );
                }
                if p.state == State::Climb && p.state_time > 0.6 {
                    for (i, foot) in pose(p).feet.iter().enumerate() {
                        let at = place(Vec2::new(TOES[i] + 2.5 + foot.x, -foot.y));
                        if at.x > 3.0 * scale + 1e-6 || at.y < 20.0 * scale {
                            steps += usize::from(feet[i].take().is_some());
                            continue;
                        }
                        let from = *feet[i].get_or_insert(at);
                        assert!((at.y - from.y).abs() < 1e-6, "{scale} {tick} sole {i}");
                    }
                }
                if tick % 9 == 0 && pins.hands[0].is_some_and(|pin| pin.reach == 1.0) {
                    let c = renderer.frame_scaled(p, false, scale);
                    let left = (p.pos.x - FEET_X * scale).round();
                    let top = (p.pos.y - FEET_Y * scale).round();
                    let at = pins.hands[0].unwrap().at;
                    let x = p.pos.x + at.x * p.facing * scale - left;
                    // The knuckles reach from 3 px above the point to 1 below.
                    let y = p.pos.y + (at.y - 1.0) * scale - top;
                    let color = crate::palette::Palette::from_rgb(p.body_color).highlight;
                    // The window and the sprite round once each.
                    let seen = [-1.0, 0.0, 1.0]
                        .iter()
                        .any(|d| c.pixels[(y + d) as usize * c.width + x as usize] == color);
                    assert!(seen, "{scale} {side} {tick} {:?} {at:?}", p.state);
                }
            });
            assert!(grabs >= 2 && steps >= 5, "{scale}: {grabs} {steps}");
        }
    }
}

#[test]
fn every_way_over_the_rim_is_smooth_and_ends_on_planted_feet() {
    for scale in [0.75, 1.0, 3.0] {
        for (side, way) in [(-1.0, 0), (1.0, 0), (1.0, 1), (-1.0, 2), (1.0, 3)] {
            let mut before: Option<(Pose, f64)> = None;
            let mut stood: [Option<Vec2>; 4] = [None; 4];
            let (mut began, mut up) = (None, 0);
            ascent_with(scale, side, false, Some(way), |p, w, tick| {
                let now = shown(p);
                if let Some(before) = before.replace(now) {
                    // Quick, but always on the way: about 1000 px a second.
                    let far = pop(before, now);
                    assert!(far < 5.5, "{scale} {side} {way} {tick}: {far}");
                }
                if p.rig.finish.is_some() {
                    began.get_or_insert(p.time);
                }
                let late = [0.9, 0.8, 1.0, 1.6][way];
                let Some(from) = began.filter(|from| p.time > from + late) else {
                    return;
                };
                // On top, and it does not slide.
                let rect = w.windows[0].rect;
                for (i, foot) in now.0.feet.iter().enumerate() {
                    let at = Vec2::new(
                        p.pos.x + (TOES[i] + 2.5 + foot.x) * p.facing * scale,
                        p.pos.y - foot.y * scale - rect.y,
                    );
                    let first = *stood[i].get_or_insert(at);
                    assert!(
                        at.y.abs() < 0.01 && (at.x - first.x).abs() <= 1.0,
                        "{scale} {way} {tick} leg {i}: {at:?} {first:?}"
                    );
                    assert!((rect.x..rect.right()).contains(&at.x));
                }
                up += 1;
                if p.time > from + 3.5 {
                    assert!(now.0.y.abs() < 2.0 && now.0.x.abs() < 5.0, "{:?}", now.0);
                }
            });
            assert!(up > 240);
        }
    }
    ascent(1.0, 1.0, true, |p, _, _| assert!(p.rig.finish.is_none()));
}

#[test]
fn hands_hold_the_rim_and_the_whole_turn_fits_the_canvas() {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for (side, way) in [
            (-1.0, 0),
            (1.0, 1),
            (-1.0, 2),
            (1.0, 3),
            (1.0, 0),
            (-1.0, 1),
        ] {
            let (mut held, mut turned) = (0, 0);
            ascent_with(scale, side, false, Some(way), |p, w, tick| {
                let Some(from) = finish::since(p).filter(|t| *t < 1.6 && tick % 3 == 0) else {
                    return;
                };
                let color = crate::palette::Palette::from_rgb(p.body_color).highlight;
                let c = renderer.frame_scaled(p, false, scale);
                let (width, height) = (c.width, c.height);
                for (y, row) in c.pixels.chunks_exact(width).enumerate() {
                    let edge = y == 0 || y == height - 1;
                    assert!(row[0] == 0 && row[width - 1] == 0, "{scale} {way} {from}");
                    assert!(!edge || row.iter().all(|&v| v == 0), "{scale} {way} {from}");
                }
                turned += usize::from(finish::turn(p).is_some());
                let Some(rim) = finish::hold(p).filter(|_| from > 0.11) else {
                    return;
                };
                let rect = w.windows[0].rect;
                let corner = if side < 0.0 { rect.x } else { rect.right() };
                let left = (p.pos.x - FEET_X * scale).round();
                let top = (p.pos.y - FEET_Y * scale).round();
                let at = Vec2::new(corner + rim * side * scale - left, rect.y - top);
                // Knuckles on the edge, within two sprite pixels.
                let near = (2.0 * scale).ceil() as i32 + 1;
                let seen = (-near..=near).any(|dy| {
                    (-near..=near).any(|dx| {
                        let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                        c.pixels[y as usize * width + x as usize] == color
                    })
                });
                assert!(seen, "{scale} {side} {way} {from}");
                held += 1;
            });
            assert!(held >= 6, "{way}: {held}");
            assert!((turned > 10) == (way != 2), "{way}: {turned}");
        }
    }
}

/// Up the side of a window, from `gap` sprite pixels under its rim, until the
/// pet has stood on top for a while.
fn over_rim(
    scale: f64,
    side: f64,
    gap: f64,
    way: Option<usize>,
    mut see: impl FnMut(&Pet, &World),
) -> Pet {
    let mut w = world();
    w.windows = vec![crate::WindowInfo {
        rect: crate::Rect::new(700.0, 500.0, 500.0, 540.0),
        ..window(0.0)
    }];
    let edge = if side < 0.0 { 700.0 } else { 1200.0 };
    let mut p = pet(State::Idle);
    p.display_scale = scale;
    p.pos = Vec2::new(edge + side * 24.0 * scale, 500.0 + gap * scale);
    p.show_variant(way);
    p.command(Command::Climb, &w);
    assert_eq!(p.state, State::Climb);
    while p.state != State::Idle || p.state_time < 2.0 {
        p.update(STEP, &w);
        p.bubble = None;
        see(&p, &w);
        assert!(p.time < 9.0);
    }
    p
}

/// Rows from the feet down to the lowest painted one.
fn depth(renderer: &mut Renderer, p: &Pet) -> i64 {
    let c = renderer.frame(p, false);
    let low = c.pixels.iter().rposition(|&v| v != 0).unwrap() / WIDTH;
    low as i64 + 1 - FEET_Y as i64
}

/// The canvas ends 24 px under the feet.
const UNDER: i64 = (HEIGHT - FEET_Y as usize) as i64;

#[test]
fn the_picture_of_a_finish_stays_on_the_canvas_and_lands_with_the_engine() {
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 1.5, 2.0, 3.0] {
        for (side, way) in [(-1.0, 0), (1.0, 1), (-1.0, 2), (1.0, 3)] {
            let (mut deep, mut landed) = (0, 0);
            over_rim(scale, side, 100.0, Some(way), |p, _| {
                let Some(t) = finish::since(p) else { return };
                let low = depth(&mut renderer, p);
                deep = deep.max(low);
                assert!(low < UNDER - 4, "{scale} {way} at {t}: {low}");
                let Some(gap) = finish::gap(p).filter(|_| p.rig.finish.unwrap().landed(p.time))
                else {
                    return;
                };
                landed += 1;
                assert!(gap.x.hypot(gap.y) <= 1.0, "{scale} {way} at {t}: {gap:?}");
            });
            assert!(deep > 0 && landed > 180, "{way}: {deep} {landed}");
        }
    }
}

/// The head comes up over the rim three times, the hands stay on it, and then
/// it goes on like the ordinary way.
#[test]
fn chin_ups_are_three_and_end_on_top() {
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 2.0] {
        for side in [-1.0, 1.0] {
            let mut before: Option<(Pose, f64)> = None;
            let (mut above, mut times) = (false, 0);
            let mut last = 0.0;
            let p = over_rim(scale, side, 90.0, Some(4), |p, w| {
                let now = shown(p);
                if let Some(before) = before.replace(now) {
                    let far = pop(before, now);
                    assert!(far < 5.5, "{scale} {side} {}: {far}", p.time);
                }
                assert!(depth(&mut renderer, p) <= UNDER, "{scale} {side}");
                let Some(t) = finish::since(p) else { return };
                last = t;
                if t < 2.7 {
                    let feet = p.pos.y - now.0.y * scale;
                    let head = feet - 48.0 * scale;
                    let over = head < w.windows[0].rect.y;
                    times += usize::from(over && !above);
                    above = over;
                }
            });
            assert_eq!(times, 3, "{scale} {side}");
            assert_eq!(p.pos.y, 500.0);
            assert!((4.6..4.75).contains(&last), "{last}");
        }
    }
}

#[test]
fn a_rim_below_the_raised_hands_is_stepped_over_on_the_canvas() {
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for gap in [30.0, 40.0, 50.0, 60.0, 70.0] {
            let mut before: Option<(Pose, f64)> = None;
            over_rim(scale, 1.0, gap, None, |p, _| {
                assert!(finish::since(p).is_none());
                let low = depth(&mut renderer, p);
                assert!(low < UNDER / 2, "{scale} {gap} {:?}: {low}", p.state);
                let now = shown(p);
                if let Some(before) = before.replace(now) {
                    let far = pop(before, now);
                    assert!(
                        far < 4.0,
                        "{scale} {gap} {:?} {}: {far}",
                        p.state,
                        p.state_time
                    );
                }
            });
        }
    }
}

#[test]
fn a_flourish_ends_softly_and_at_once_when_the_pet_walks_off() {
    for scale in [0.75, 1.0, 3.0] {
        for way in 0..4 {
            let mut before: Option<(Pose, f64)> = None;
            let mut longest = 0.0_f64;
            let mut low = 0;
            over_rim(scale, 1.0, 90.0, Some(way), |p, _| {
                let now = shown(p);
                let old = before.replace(now);
                let since = finish::since(p);
                longest = longest.max(since.unwrap_or(0.0));
                // From the end of the clowning on it only stands there.
                if p.state == State::Idle && since.is_none_or(|t| t > 1.8) {
                    let far = pop(old.unwrap(), now);
                    assert!(far < 1.0, "{scale} {way} {}: {far}", p.state_time);
                    low += usize::from(since.is_none() && now.0.y < -4.0);
                }
            });
            // The one that sat down where it fell gets up like any other.
            assert_eq!((30..120).contains(&low), way == 3, "{way}: {low}");
            assert!((1.9..2.05).contains(&longest), "{way}: {longest}");
        }
    }
    // Called away in the middle of it.
    let mut left = None;
    over_rim(1.0, 1.0, 90.0, Some(0), |p, w| {
        if p.state == State::Idle && left.is_none() && finish::since(p).is_some_and(|t| t > 0.9) {
            let mut p = p.clone();
            let mut before = shown(&p);
            p.set_state_for_test(State::Walk);
            for _ in 0..120 {
                p.update(STEP, w);
                assert!(finish::since(&p).is_none());
                let now = shown(&p);
                assert!(pop(before, now) < 5.5);
                before = now;
            }
            left = Some(p.pos.x);
        }
    });
    assert!(left.is_some());
}

/// Where the trunk is in the world: half of the painted pixels lie to each side
/// of it, whatever a thin arm does.
pub(super) fn trunk(renderer: &mut Renderer, p: &Pet) -> Vec2 {
    let c = renderer.frame(p, false);
    let ink = c.pixels.iter().enumerate().filter(|(_, &v)| v != 0);
    let (mut x, mut y): (Vec<_>, Vec<_>) = ink.map(|(i, _)| (i % WIDTH, i / WIDTH)).unzip();
    x.sort_unstable();
    y.sort_unstable();
    let half = x.len() / 2;
    Vec2::new(x[half] as f64 + p.pos.x, y[half] as f64 + p.pos.y)
}

#[test]
fn an_interrupted_turn_is_handed_over_and_comes_upright() {
    use crate::engine::Knock;
    use std::f64::consts::{PI, TAU};
    let mut renderer = Renderer::new().unwrap();
    // How far two angles are apart, the short way.
    let apart = |a: f64, b: f64| ((a - b + PI).rem_euclid(TAU) - PI).abs();
    let phases = [0.05, 0.15, 0.21, 0.26, 0.33, 0.40, 0.50, 1.10, 1.22];
    for (way, side) in [
        (0, -1.0),
        (0, 1.0),
        (1, -1.0),
        (1, 1.0),
        (2, 1.0),
        (3, -1.0),
    ] {
        let mut starts = Vec::new();
        over_rim(1.0, side, 90.0, Some(way), |p, w| {
            let due = phases.get(starts.len()).copied().unwrap_or(f64::MAX);
            if finish::since(p).is_some_and(|t| t >= due) {
                starts.push((p.clone(), w.clone()));
            }
        });
        assert_eq!(starts.len(), phases.len());
        let turned = starts.iter().filter(|(p, _)| turn(p).angle != 0.0).count();
        assert_eq!(turned, [5, 5, 0, 2][way], "way {way}");
        let reasons = [
            "sit", "wander", "dance", "jump", "drag", "contact", "knock", "closed",
        ];
        for ((start, world), reason) in starts
            .iter()
            .flat_map(|start| reasons.map(|reason| (start, reason)))
        {
            let (mut p, mut w) = (start.clone(), world.clone());
            let place = format!("{reason} way {way} at {}", finish::since(&p).unwrap());
            let mut angle = turn(&p).angle;
            let mut at = trunk(&mut renderer, &p);
            match reason {
                "sit" => p.command(Command::Sit, &w),
                "wander" => p.command(Command::Wander, &w),
                "dance" => p.command(Command::Dance, &w),
                "jump" => p.jump(),
                "drag" => {
                    let hand = Vec2::new(p.pos.x, p.pos.y - 40.0);
                    p.drag_from_pointer(p.pos, hand, Vec2::default());
                }
                "contact" => p.contact_impact(Vec2::new(300.0, -100.0), true, None),
                "knock" => assert!(p.knock_back(Knock {
                    direction: side,
                    strength: 500.0,
                })),
                _ => w.windows.clear(),
            }
            for picture in 0..28 {
                // The very first one is painted before the next step.
                let from = p.pos;
                for _ in 0..if picture == 0 { 0 } else { 2 } {
                    p.update(STEP, &w);
                }
                let now = turn(&p).angle;
                let jump = apart(now, angle);
                assert!(jump < PI / 6.0, "{place} {picture}: {angle} {now}");
                angle = now;
                let to = trunk(&mut renderer, &p);
                let (x, y) = (to.x - at.x, to.y - at.y);
                // What a jump or a fall covers meanwhile is no pop.
                let own = (x - p.pos.x + from.x).hypot(y - p.pos.y + from.y);
                let far = x.hypot(y).min(own);
                assert!(far < 12.5, "{place} {picture}: {at:?} {to:?}");
                at = to;
            }
            assert!(p.rig.roll.is_none(), "{place}");
            // A gesture has to wait for the pet to be on top, and a pet that
            // stands there already may go on; a knock turns the body itself.
            let goes_on = finish::since(&p).is_some();
            assert!(!goes_on || ["dance", "wander"].contains(&reason), "{place}");
            assert!(
                angle == 0.0 || goes_on || reason == "knock",
                "{place}: {angle}"
            );
        }
    }
}

#[test]
fn a_flourish_goes_along_with_a_dragged_window() {
    let mut w = world();
    w.windows = vec![crate::WindowInfo {
        rect: crate::Rect::new(700.0, 500.0, 500.0, 540.0),
        ..window(0.0)
    }];
    let mut p = pet(State::Idle);
    p.pos = Vec2::new(1224.0, 590.0);
    p.show_variant(Some(0));
    p.command(Command::Climb, &w);
    let mut last = 0.0;
    while p.state != State::Idle || finish::since(&p).is_some() {
        // Dragged and at the end of it pulled wider.
        w.windows[0].rect.x += 1.0;
        w.windows[0].rect.w += f64::from(u8::from(p.state == State::Idle));
        p.update(STEP, &w);
        if let Some(t) = finish::since(&p) {
            last = t;
        }
        assert!(p.time < 9.0);
    }
    assert!((1.9..2.05).contains(&last), "{last}");
}

#[test]
fn ways_are_varied_repeatable_and_ask_for_room() {
    use variants::{variant, Action, Cast};
    let mut all = [0; 5];
    for id in 1..=40 {
        let mut p = pet(State::Climb);
        p.id = id;
        let ways = p.climb_ways(400.0);
        let play = || {
            let mut cast = Cast::default();
            (0..60).map(move |_| {
                cast.pick(id, Action::Climb, &ways);
                let mut p = pet(State::Climb);
                p.cast = cast;
                variant(&p, Action::Climb)
            })
        };
        let seen: Vec<_> = play().collect();
        assert!(seen.iter().copied().eq(play()), "a replay is the same");
        assert!(seen.windows(2).all(|two| two[0] != two[1]));
        for way in seen {
            all[way] += 1;
        }
        // No room, or a window on the move: hands on the rim and up.
        assert_eq!(p.climb_ways(60.0)[..2], [0, 0]);
        p.climb_shaken = Some(p.time);
        let ways = p.climb_ways(400.0);
        assert!(ways[0] + ways[1] + ways[3] + ways[4] == 0 && ways[2] > 0);
        for _ in 0..3 {
            p.cast.pick(id, Action::Climb, &ways);
            assert_eq!(variant(&p, Action::Climb), 2);
        }
    }
    let share = all.map(|n| f64::from(n) / 2400.0);
    assert!((0.28..0.45).contains(&share[0]), "{share:?}");
    assert!((0.15..0.35).contains(&share[4]), "{share:?}");
    assert!(share[1] > share[2] && share[2] > share[3], "{share:?}");
    assert!((0.04..0.15).contains(&share[3]), "{share:?}");
}

#[test]
fn a_finish_does_not_depend_on_the_frame_rate() {
    let mut runs = Vec::new();
    for fps in [30, 60, 144, 240] {
        let mut w = world();
        w.windows = vec![crate::WindowInfo {
            rect: crate::Rect::new(700.0, 500.0, 500.0, 540.0),
            ..window(0.0)
        }];
        let mut p = pet(State::Idle);
        (p.pos.x, p.facing) = (1230.0, 1.0);
        p.command(Command::Climb, &w);
        let mut began = None;
        for _ in 1..=fps * 12 {
            p.update(1.0 / f64::from(fps), &w);
            began = began.or(finish::since(&p).map(|t| p.time - t));
        }
        let way = variants::variant(&p, variants::Action::Climb);
        runs.push((fps, way, began.unwrap(), p.pos));
    }
    let (_, way, began, end) = runs[3];
    for (fps, other, at, pos) in runs {
        assert_eq!((way, end), (other, pos));
        // The engine gets off the ground on a frame of its own.
        assert!(
            (at - began).abs() < 1.5 / f64::from(fps),
            "{fps}: {at} {began}"
        );
    }
}

#[test]
fn a_pulled_window_tips_the_body_over_its_planted_pair() {
    use std::time::{Duration, Instant};
    let clock = Instant::now();
    for (step, lifts) in [(3.0, false), (9.0, true), (20.0, true)] {
        for scale in [0.75, 1.0, 2.0, 3.0] {
            for side in [-1.0, 1.0] {
                for facing in [-1.0, 1.0] {
                    let mut w = world();
                    let mut p = walker_on_window(&mut w, scale);
                    p.set_state_for_test(State::Idle);
                    (p.auto_reactions, p.facing) = (true, facing);
                    let pull = |tick: usize| (120..144).contains(&tick) && tick.is_multiple_of(6);
                    let mut before: Option<(Pose, f64)> = None;
                    let (mut leaned, mut stepped, mut reacted) = (0.0_f64, false, false);
                    for tick in 0..400 {
                        if pull(tick) {
                            w.windows[0].rect.x += step * side;
                        }
                        if tick.is_multiple_of(6) {
                            w.windows_sampled_at =
                                Some(clock + Duration::from_secs_f64(1.0 + tick as f64 * STEP));
                        }
                        p.update(STEP, &w);
                        assert_eq!(p.state, State::Idle);
                        let now = shown(&p);
                        if let Some(before) = before.replace(now) {
                            let far = pop(before, now);
                            // The body does not jump with the window at all.
                            let jerk = if pull(tick) { step / scale } else { 0.0 };
                            assert!(far < 3.5 + jerk, "{step} {scale} {side} {tick}: {far}");
                        }
                        let Some((way, ..)) = p.balance_cue().filter(|_| tick > 110) else {
                            continue;
                        };
                        reacted = true;
                        assert_eq!(way, -side, "the body stays behind");
                        leaned = leaned.max(now.0.lean * facing * way);
                        for (i, foot) in now.0.feet.iter().enumerate() {
                            let under = (i >= 2) == (way * facing > 0.0);
                            if under {
                                assert!(foot.x.abs() < 1e-6 && foot.y.abs() < 1e-6);
                            } else {
                                stepped |= foot.y > 4.0;
                            }
                        }
                    }
                    assert!(reacted && leaned > 0.03, "{step} {scale}: {leaned}");
                    assert_eq!(stepped, lifts, "{step} {scale}");
                    assert_eq!(pose(&p).feet, Pose::NEUTRAL.feet);
                }
            }
        }
    }
}

#[test]
fn an_interrupted_scene_drops_its_mug_where_it_was() {
    const GLAZE: u32 = 0xFF35506B;
    let mug = |c: &Canvas| {
        let spots = c.pixels.iter().enumerate().filter(|(_, &v)| v == GLAZE);
        let (mut left, mut right, mut low, mut n) = (WIDTH, 0, 0, 0);
        for (i, _) in spots {
            (left, right) = (left.min(i % WIDTH), right.max(i % WIDTH));
            (low, n) = (low.max(i / WIDTH), n + 1);
        }
        (n > 0).then_some(((left + right) as f64 / 2.0, low as f64))
    };
    let w = world();
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for facing in [-1.0, 1.0] {
            for leave in 0..2 {
                let mut p = pet(State::Idle);
                (p.display_scale, p.facing) = (scale, facing);
                let mut renderer = Renderer::new().unwrap();
                p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w);
                for _ in 0..(0.8 / STEP) as usize {
                    p.update(STEP, &w);
                }
                let held = mug(renderer.frame(&p, false)).expect("a mug in the hand");
                match leave {
                    0 => p.command(Command::Wander, &w),
                    _ => p.command(Command::Sit, &w),
                }
                // Screen place in sprite pixels, so that a leaving pet does not count.
                let place = |p: &Pet, at: (f64, f64)| {
                    Vec2::new(at.0 + p.pos.x / scale, at.1 + p.pos.y / scale)
                };
                let start = place(&p, held);
                let mut last = start;
                let mut seen = 0;
                for tick in 0..300 {
                    p.update(STEP, &w);
                    let Some(at) = mug(renderer.frame(&p, false)) else {
                        break;
                    };
                    let at = place(&p, at);
                    assert!(
                        (at.x - last.x).abs() < 6.0 && (at.y - last.y).abs() < 9.0,
                        "{leave} {tick}: {last:?} {at:?}"
                    );
                    (last, seen) = (at, tick);
                }
                assert!((140..260).contains(&seen), "{leave}: {seen}");
                // On the floor under the hand that held it.
                let floor = (FEET_Y - 1.0) + FLOOR / scale;
                assert!((last.y - floor).abs() <= 1.5, "{leave}: {last:?} {floor}");
                assert!((last.x - start.x).abs() < 24.0);
                for _ in 0..200 {
                    p.update(STEP, &w);
                }
                assert!(p.rig.lost.is_none() && mug(renderer.frame(&p, false)).is_none());
            }
        }
    }
}

#[test]
fn props_are_tucked_away_and_a_finished_scene_leaves_nothing() {
    let w = world();
    let ids = [21, 25].map(|n: usize| CATALOG[n].id);
    let ink = |c: &Canvas| c.pixels.iter().filter(|&&v| v != 0).count();
    for id in ids {
        let mut renderer = Renderer::new().unwrap();
        let mut p = pet(State::Idle);
        p.command(Command::Activity(id), &w);
        for _ in 0..480 {
            p.update(STEP, &w);
        }
        let before = ink(renderer.frame(&p, false));
        p.command(Command::Wander, &w);
        p.update(STEP, &w);
        let mut props = Canvas::new(WIDTH, HEIGHT);
        let size = tucked(&p, &mut props).expect("a prop on its way");
        assert!(size > 0.9 && ink(&props) > 100, "{id:?}");
        let after = ink(renderer.frame(&p, false));
        assert!(after as f64 > before as f64 * 0.75, "gone in one frame");
        for _ in 0..60 {
            p.update(STEP, &w);
        }
        assert!(tucked(&p, &mut props).is_none() && p.rig.lost.is_none());
    }

    for id in [ids[0], CATALOG[coffee::SCENE.id].id] {
        let mut p = pet(State::Idle);
        p.command(Command::Activity(id), &w);
        for _ in 0..2000 {
            p.update(STEP, &w);
            assert!(p.rig.lost.is_none(), "{id:?}");
        }
        assert_eq!(p.state, State::Idle);
    }
}

#[test]
fn a_pet_that_leaves_the_ground_takes_its_mug_along() {
    let w = world();
    for lift in 0..2 {
        let mut p = pet(State::Idle);
        p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w);
        for _ in 0..(0.8 / STEP) as usize {
            p.update(STEP, &w);
        }
        if lift == 0 {
            p.jump();
        } else {
            let hand = Vec2::new(p.pos.x, p.pos.y - 45.0);
            p.drag_from_pointer(p.pos, hand, Vec2::default());
        }
        let blue = |p: &Pet| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            fallen(&mut c, p);
            c.pixels.iter().filter(|&&v| v != 0).count()
        };
        p.update(STEP, &w);
        assert!(blue(&p) > 100);
        for _ in 0..24 {
            p.update(STEP, &w);
        }
        assert!(blue(&p) > 0, "still on its way");
        for _ in 0..24 {
            p.update(STEP, &w);
        }
        assert!(p.rig.lost.is_none());
    }
}

/// Middle of the painted columns, from the feet.
fn middle_of(paint: impl FnOnce(&mut Canvas)) -> Option<f64> {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    paint(&mut c);
    let columns = c.pixels.iter().enumerate().filter(|(_, &v)| v != 0);
    let (left, right) = columns.fold((WIDTH, 0), |(left, right), (i, _)| {
        (left.min(i % WIDTH), right.max(i % WIDTH))
    });
    (left <= right).then(|| (left + right) as f64 / 2.0 - FEET_X)
}

#[test]
fn a_dropped_mug_goes_along_with_a_dragged_window() {
    for scale in [0.75, 1.0, 2.0] {
        let mut w = world();
        let mut p = walker_on_window(&mut w, scale);
        p.set_state_for_test(State::Idle);
        p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w);
        for _ in 0..(0.8 / STEP) as usize {
            p.update(STEP, &w);
        }
        p.command(Command::Wander, &w);
        // Until it lies there.
        for _ in 0..120 {
            p.update(STEP, &w);
        }
        let mug = |p: &Pet| middle_of(|c| fallen(c, p)).expect("a mug") * scale + p.pos.x;
        let (before, from) = (mug(&p), p.pos);
        for _ in 0..12 {
            w.windows[0].rect.x += 4.0;
            w.windows[0].rect.y -= 1.0;
            p.update(STEP, &w);
        }
        assert_eq!(p.pos, Vec2::new(from.x + 48.0, from.y - 12.0));
        let moved = mug(&p) - before;
        assert!((moved - 48.0).abs() <= 2.0 * scale, "{scale}: {moved}");
        let mut c = Canvas::new(WIDTH, HEIGHT);
        fallen(&mut c, &p);
        let low = c.pixels.iter().rposition(|&v| v != 0).unwrap() / WIDTH;
        assert_eq!(low as f64, FEET_Y - 1.0, "still on the window");
    }
}

#[test]
fn a_kept_mug_and_braking_dust_stay_on_their_side_when_the_pet_turns() {
    let w = world();
    let mut p = pet(State::Idle);
    p.command(Command::Activity(CATALOG[coffee::SCENE.id].id), &w);
    for _ in 0..(0.8 / STEP) as usize {
        p.update(STEP, &w);
    }
    p.jump();
    for _ in 0..4 {
        p.update(STEP, &w);
    }
    let mug = |p: &Pet| middle_of(|c| fallen(c, p)).expect("a mug");
    let before = mug(&p);
    assert!(before.abs() > 5.0, "{before}");
    p.facing = -p.facing;
    assert_eq!(mug(&p), before);

    let mut p = pet(State::Run);
    for _ in 0..240 {
        p.update(STEP, &w);
    }
    p.set_state_for_test(State::Idle);
    for _ in 0..30 {
        p.update(STEP, &w);
    }
    let dust = |p: &Pet| {
        middle_of(|c| run::dust(&mut super::draw::Brush::new(c, facing(p) < 0.0), p)).expect("dust")
    };
    let before = dust(&p);
    assert!(before > 20.0, "{before}");
    p.facing = -p.facing;
    assert_eq!(dust(&p), before);
}

/// Commands at fixed ticks, `see` after every step.
fn rehearse(
    p: &mut Pet,
    w: &World,
    ticks: usize,
    script: &[(usize, Command)],
    mut see: impl FnMut(&Pet, usize),
) {
    for tick in 0..ticks {
        for (_, command) in script.iter().filter(|(at, _)| *at == tick) {
            p.command(*command, w);
        }
        p.update(STEP, w);
        see(p, tick);
    }
}

#[test]
fn rests_hand_over_without_a_pop_and_never_stand_up_in_between() {
    use Command::{Sit, Sleep, Wander};
    let w = world();
    let script = [
        (200, Sit),
        (900, Sleep),
        (1700, Sit),
        (1760, Sleep),
        (1800, Sit),
        (2300, Wander),
        // Changes its mind on the way up, and again on the way down.
        (2340, Sit),
        (2380, Wander),
        (3000, Sleep),
        (3300, Wander),
        (3700, Sleep),
        (4600, Wander),
    ];
    for id in 1..=4 {
        let mut p = pet(State::Idle);
        p.id = id;
        let mut last = shown(&p);
        rehearse(&mut p, &w, 5400, &script, |p, tick| {
            let now = shown(p);
            let far = pop(last, now);
            // Some wake up with a start.
            let limit = if calm::waking(p).is_some() { 4.0 } else { 2.0 };
            assert!(far < limit, "{id} {tick} {:?}: {far}", p.state);
            last = now;
            let hip = now.0.y;
            if (1100..2300).contains(&tick) {
                assert!(hip < -SEATED, "{id} {tick}: stood up to {hip}");
            }
            let up = calm::waking(p).is_none();
            if p.state == State::Idle && p.state_time > 1.2 && up {
                assert!(hip.abs() < 3.0, "{id} {tick}: still low, {hip}");
            }
        });
    }
}

/// A hip that is clearly down.
const SEATED: f64 = 10.0;

#[test]
fn sleep_comes_in_stages_and_breathes() {
    let w = world();
    let mut p = pet(State::Idle);
    let mut track = Vec::new();
    rehearse(&mut p, &w, 3000, &[(200, Command::Sleep)], |p, _| {
        track.push((pose(p), asleep(p)));
    });
    let at = |t: f64| track[200 + (t / STEP) as usize];
    assert!(at(0.05).0.open > 0.9);
    assert!(at(0.95).0.open < 0.1 && at(0.95).0.y > -SEATED, "nods");
    assert!(at(1.12).0.open > 1.0, "starts up");
    assert!(at(2.0).0.open < 0.1 && at(2.0).0.y < -SEATED, "is down");
    assert!(at(2.0).1.is_none() && at(2.3).1.is_some());
    let deep = &track[200 + (3.4 / STEP) as usize..];
    let chest = |f: fn(f64, f64) -> f64, from: f64| deep.iter().map(|s| s.0.sq).fold(from, f);
    let breath = (chest(f64::max, 0.0) - chest(f64::min, 9.0)) * BODY_H;
    assert!((2.0..6.0).contains(&breath), "{breath}");
    assert!(deep.iter().all(|s| s.0.open < 0.1));
}

#[test]
fn legs_hang_over_a_rim_and_come_back_up() {
    let mut w = world();
    let mut p = walker_on_window(&mut w, 1.0);
    p.set_state_for_test(State::Idle);
    let mut last = shown(&p);
    let mut swing = 0.0_f64;
    let script = [(100, Command::Sit), (1900, Command::Wander)];
    rehearse(&mut p, &w, 2500, &script, |p, tick| {
        assert_eq!(p.surface, Some(0));
        let now = shown(p);
        assert!(pop(last, now) < 2.0, "{tick}: {}", pop(last, now));
        last = now;
        if (400..1900).contains(&tick) {
            assert!(now.0.feet.iter().all(|foot| foot.y < -10.0), "{tick}");
            swing = swing.max(now.0.feet[0].x.abs());
        }
    });
    assert!(swing > 4.0);
    assert!(last.0.feet.iter().all(|foot| foot.y.abs() < 0.01));
}

/// Rows of the painted body: first, and one past the last.
fn rows(c: &Canvas) -> (usize, usize) {
    let full = |row: &[u32]| row.iter().any(|pixel| pixel >> 24 == 255);
    let seen = || c.pixels.chunks(c.width).map(full);
    (
        seen().position(|row| row).unwrap(),
        c.height - seen().rev().position(|row| row).unwrap(),
    )
}

/// A hard fall: a thrown pet rolls over on the ground, one that only falls
/// (`State::Fall`) bounces off it upright first.
fn toss(from: State, scale: f64, mut see: impl FnMut(&Pet, usize)) {
    let w = world();
    let mut p = pet(from);
    p.display_scale = scale;
    p.pos.y = FLOOR - 200.0;
    p.vel = Vec2::new(-420.0, -1500.0);
    for tick in 0..900 {
        p.update(STEP, &w);
        see(&p, tick);
        if p.state == State::Idle {
            return;
        }
    }
}

#[test]
fn a_bounce_is_seen_on_the_ground_and_flattened() {
    let mut renderer = Renderer::new().unwrap();
    for (from, scale) in [State::Thrown, State::Fall]
        .into_iter()
        .flat_map(|from| [0.75, 1.0, 2.0, 3.0].map(|scale| (from, scale)))
    {
        // Tick of the last contact, height and stretch of the body before it.
        let mut hit = None;
        let (mut bounces, mut falling) = (0, 0.0);
        let mut before = (0.0, 0.0, 1.0);
        toss(from, scale, |p, tick| {
            let c = renderer.frame(p, false);
            let (top, bottom) = rows(c);
            // From the ground, in sprite pixels.
            let low = (FLOOR - p.pos.y) / scale + FEET_Y - bottom as f64;
            let tall = (bottom - top) as f64;
            if p.state == State::Thrown && falling > 200.0 && p.vel.y < 0.0 {
                hit = Some((tick, before.1, before.2));
                bounces += 1;
            }
            falling = p.vel.y;
            assert!(low > -1.6, "{scale} {tick}: {low} under the ground");
            if let Some((at, height, sq)) = hit.filter(|_| p.state == State::Thrown) {
                let age = tick - at;
                if age <= 8 {
                    // As long as the window has room below: a small pet
                    // that hits hard is off a little earlier.
                    let late = ((FLOOR - p.pos.y) / scale - 22.0).max(0.0);
                    assert!(
                        (low - late).abs() < 1.6,
                        "{scale} {tick} +{age}: {low} {late}"
                    );
                    assert!(age > 4 || late == 0.0, "{scale} +{age}: {late}");
                    // A turned body is taller again, however flat.
                    if age <= 2 {
                        assert!(tall < 0.95 * height, "{scale} +{age}: {tall} {height}");
                    }
                    let flat = turn(p).press * pose(p).sq;
                    assert!(flat < 0.9 * sq, "{scale} +{age}: {flat} {sq}");
                } else if age <= 30 {
                    // Then up, without a jump.
                    let up: f64 = low - before.0;
                    assert!(up.abs() < 6.5, "{scale} {tick} +{age}: {up}");
                }
                let real = (FLOOR - p.pos.y) / scale;
                if age == 24 && real > 8.0 {
                    assert!(low > 0.5 * real, "{scale} +{age}: {low} {real}");
                }
            }
            before = (low, tall, pose(p).sq);
        });
        assert!(bounces >= 1, "{scale}: {bounces}");
    }
}

#[test]
fn the_middle_of_a_landing_tumbler_never_jumps_aside() {
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 2.0, 3.0] {
        // Where the middle was in the last five steps, one picture.
        let mut before = Vec::new();
        let (mut worst, mut landed): (f64, f64) = (0.0, 0.0);
        toss(State::Thrown, scale, |p, _| {
            let tumbling = p.is_tumbling() || p.state == State::Dizzy;
            if !tumbling || p.tilt.abs() < 0.3 {
                before.clear();
                return;
            }
            // Middle of the painted mass.
            let c = renderer.frame(p, false);
            let (mut sum, mut n) = (0.0, 0.0);
            for (i, pixel) in c.pixels.iter().enumerate() {
                if pixel >> 24 == 255 {
                    sum += (i % c.width) as f64;
                    n += 1.0;
                }
            }
            // Without the way of the engine, which is smooth.
            before.push(sum / n);
            if before.len() > 6 {
                before.remove(0);
            }
            if p.state == State::Dizzy {
                landed = landed.max(p.tilt.abs());
                worst = worst.max((before[before.len() - 1] - before[0]).abs());
            }
        });
        assert!(landed > 1.0, "{scale}: lands on its feet at {landed}");
        assert!(worst < 5.0, "{scale}: {worst} px aside in one picture");
    }
}

#[test]
fn a_jump_lands_on_the_floor_and_sinks_over_several_pictures() {
    let w = world();
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for fall in [None, Some(330.0)] {
            // The pictures of the comparison clips, at every possible phase.
            for phase in 0..5 {
                let mut p = pet(State::Idle);
                p.display_scale = scale;
                match fall {
                    None => p.jump(),
                    Some(height) => {
                        p.state = State::Fall;
                        p.pos.y -= height;
                    }
                }
                let mut before: Option<f64> = None;
                let (mut landed, mut speed) = (0, 0.0_f64);
                for tick in 0..400 {
                    p.update(STEP, &w);
                    speed = speed.max(p.vel.y);
                    if !airborne(p.state) {
                        landed += 1;
                    }
                    if tick % 5 != phase || landed > 60 {
                        continue;
                    }
                    let c = renderer.frame(&p, false);
                    let (top, bottom) = rows(c);
                    let floor = (FLOOR - p.pos.y) / scale + FEET_Y;
                    assert!(
                        bottom as f64 <= floor + 0.6,
                        "{scale} {tick} {:?}: soles {} under the floor",
                        p.state,
                        bottom as f64 - floor
                    );
                    let top = floor - top as f64;
                    // The push at the start is another matter.
                    let falls = p.vel.y > 100.0 || landed > 0;
                    if let Some(old) = before.replace(top).filter(|_| falls) {
                        // As fast as the fall itself; a big pet falls slowly
                        // for its size and is allowed to sink faster.
                        let fallen = (speed * 5.0 * STEP / scale + 5.0).max(18.0);
                        assert!(
                            old - top < fallen,
                            "{scale} {tick} {:?}: {} px in one picture",
                            p.state,
                            old - top
                        );
                    }
                }
                assert!(landed > 60);
            }
        }
    }
}

/// Both soles of a side on the ground.
fn planted(pose: &Pose) -> bool {
    [0, 2]
        .iter()
        .any(|&i| pose.feet[i].y < 0.3 && pose.feet[i + 1].y < 0.3)
}

#[test]
fn a_walk_turns_on_a_planted_pair() {
    let w = world();
    for (id, scale) in (1..=4).flat_map(|id| [0.75, 1.0, 2.0, 3.0].map(|scale| (id, scale))) {
        // A turn at any moment of the cycle.
        for n in 0..12 {
            let mut p = pet(State::Walk);
            (p.id, p.display_scale, p.facing) = (id, scale, 1.0);
            // No decision of its own to stop.
            p.state_duration = 1000.0;
            let begin = cycle(&p) * (1.0 + f64::from(n) / 12.0);
            let mut before = None;
            let mut since = 0;
            for tick in 0..1000 {
                p.state = State::Walk;
                if p.walk_distance >= begin {
                    p.facing = -1.0;
                    since += 1;
                }
                p.update(STEP, &w);
                let now = shown(&p);
                if let Some(before) = before.replace(now) {
                    let far = pop(before, now);
                    assert!(far < 2.0, "{id} {scale} {n} {tick}: {far}");
                }
                if (1..=60).contains(&since) {
                    assert!(
                        planted(&now.0),
                        "{id} {scale} {n} +{since}: {:?}",
                        now.0.feet
                    );
                }
            }
            assert!(since > 60);
        }
    }
}

/// Room between the hind and the front pair of soles.
fn gap(pose: &Pose) -> f64 {
    let at = |i: usize| TOES[i] + pose.feet[i].x;
    at(2).min(at(3)) - at(0).max(at(1))
}

#[test]
fn a_run_turns_with_a_push_from_the_ground() {
    let w = world();
    let mut faults = Vec::new();
    for (id, scale) in (1..=4).flat_map(|id| [0.75, 1.0, 2.0, 3.0].map(|scale| (id, scale))) {
        for n in 0..12 {
            let mut p = pet(State::Run);
            (p.id, p.display_scale, p.facing) = (id, scale, 1.0);
            // No decision of its own to stop.
            p.state_duration = 1000.0;
            p.pos.x = 600.0;
            let begin = run_cycle(&p) * (1.0 + f64::from(n) / 12.0);
            // In full run the pairs may pass each other by a pixel or two.
            let usual = (0..100).fold(99.0_f64, |least, n| {
                let mut p = p.clone();
                p.walk_distance = run_cycle(&p) * f64::from(n) / 100.0;
                least.min(gap(&target(&p)))
            });
            let mut before: Option<(Pose, f64)> = None;
            let mut spot: [Option<f64>; 4] = [None; 4];
            let (mut since, mut low) = (0, 1.0_f64);
            for tick in 0..700 {
                p.state = State::Run;
                if p.walk_distance >= begin {
                    p.facing = -1.0;
                    since += 1;
                }
                p.update(STEP, &w);
                let now = shown(&p);
                if let Some(before) = before.replace(now) {
                    let far = pop(before, now);
                    assert!(far < 4.5, "{id} {scale} {n} {tick} +{since}: {far}");
                }
                for (i, spot) in spot.iter_mut().enumerate() {
                    let i = if p.facing < 0.0 { 3 - i } else { i };
                    if now.0.feet[i].y > 0.3 {
                        *spot = None;
                        continue;
                    }
                    let x = p.pos.x + (TOES[i] + 2.5 + now.0.feet[i].x) * p.facing * scale;
                    let slip = (x - *spot.get_or_insert(x)).abs();
                    assert!(
                        slip <= 1.0_f64.max(0.7 * scale),
                        "{id} {scale} {n} +{since}: {slip}"
                    );
                }
                // One pair stands from the first picture on until the run goes
                // on, and the pairs do not meet under the belly.
                if (1..=62).contains(&since) {
                    // It may turn in the middle of such a step: then the legs
                    // are apart after two pictures.
                    let apart = (12..=45).contains(&since);
                    let least = if apart { 0.0 } else { usual - 0.1 };
                    let gap = gap(&now.0);
                    if gap <= least {
                        faults.push(format!(
                            "{id} {scale} {n} +{since}: gap {gap:.1} {least:.1}"
                        ));
                    }
                    low = low.min(now.0.sq);
                }
                if (6..=36).contains(&since) && !planted(&now.0) {
                    faults.push(format!("{id} {scale} {n} +{since}: in the air"));
                }
            }
            assert!(low < 0.94, "{id} {scale} {n}: {low}");
        }
    }
    assert!(
        faults.is_empty(),
        "{}: {:#?}",
        faults.len(),
        &faults[..faults.len().min(40)]
    );
}

#[test]
fn a_run_clears_the_ground_and_keeps_its_front_paws_in_sight() {
    for id in 1..=4 {
        let mut p = pet(State::Run);
        p.id = id;
        let length = run_cycle(&p);
        let mut clear: f64 = 0.0;
        for n in 0..200 {
            p.walk_distance = length * f64::from(n) / 200.0;
            let pose = pose(&p);
            clear = clear.max(pose.feet.iter().fold(99.0, |low, foot| foot.y.min(low)));
            for (foot, toe) in pose.feet.iter().zip(TOES).skip(2) {
                let belly = LEG + pose.y - 0.85 * pose.lean * (toe + 2.5);
                assert!(belly - foot.y > 4.9, "{id} {n}: {} {belly}", foot.y);
            }
        }
        assert!((4.5..9.0).contains(&clear), "{id}: {clear}");
    }
}

/// Called in the middle of a tumble a pet lands without being dizzy. The
/// engine drops the angle there, the picture does not.
#[test]
fn a_tumble_that_is_called_off_comes_upright_on_the_ground() {
    use std::f64::consts::{PI, TAU};
    let w = world();
    let mut turned = 0;
    for wait in (4..120).step_by(9) {
        let mut p = pet(State::Idle);
        assert!(p.knock_back(crate::engine::Knock {
            direction: 1.0,
            strength: 700.0,
        }));
        for _ in 0..wait {
            p.update(STEP, &w);
        }
        p.command(Command::Dance, &w);
        let mut last = turn(&p).angle;
        for n in 0..480 {
            let state = p.state;
            p.update(STEP, &w);
            if n % 4 == 3 {
                let now = turn(&p).angle;
                let off = ((now - last + PI).rem_euclid(TAU) - PI).abs();
                assert!(off < PI / 4.0, "{wait} {n}: {state:?} {last} {now}");
                turned += usize::from(p.state == State::Land && now != 0.0);
                last = now;
            }
        }
        assert_eq!(last, 0.0, "{wait}");
    }
    assert!(turned > 10, "{turned}");
}
