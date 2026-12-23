//! What every calm state owes the pet that does it, whichever way it picks.
use super::super::super::*;
use super::{clock, told};
use crate::engine::{Command, Skin};
use crate::render::{Canvas, Renderer, FEET_Y, HEIGHT, WIDTH};
use crate::World;

const FLOOR: f64 = 1040.0;
const STEP: f64 = 1.0 / 240.0;
const TOLD: [State; 7] = [
    State::Dance,
    State::Wave,
    State::Laptop,
    State::Stretch,
    State::LookAround,
    State::Happy,
    State::Peek,
];

/// The way a pet gets into the state.
fn start(p: &mut Pet, state: State, w: &World) {
    let command = match state {
        State::Dance => Command::Dance,
        State::Wave => Command::Wave,
        State::Laptop => Command::Laptop,
        State::Stretch => Command::Stretch,
        State::LookAround => Command::LookAround,
        State::Happy => return p.pet(),
        _ => return p.set_state_for_test(state),
    };
    p.command(command, w);
}

fn world() -> World {
    World {
        cursor: Vec2::new(-5000.0, -5000.0),
        // Its window is not there: nobody goes to see the film by itself.
        video_window: Some(7),
        ..World::default()
    }
}

fn pet(id: u64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(900.0, FLOOR));
    p.state = State::Idle;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.frequencies.speech = 0;
    p
}

fn ways(state: State) -> usize {
    told(state).unwrap().odds[0].len()
}

/// Every state in every way by every temperament.
fn everyone(mut see: impl FnMut(State, usize, u64)) {
    for state in TOLD {
        for way in 0..ways(state) {
            for id in 1..=4 {
                see(state, way, id);
            }
        }
    }
}

/// Largest change of a visible channel, in pixels.
fn change(a: &(Pose, f64), b: &(Pose, f64)) -> f64 {
    let old = if a.1 == b.1 { a.0 } else { a.0.mirrored() };
    let d = old.zip(b.0, |a, b| (a - b).abs());
    let mut worst = d.x.max(d.y).max(d.sq * BODY_H).max(d.lean * BODY_W / 2.0);
    for foot in d.feet {
        worst = worst.max(foot.x).max(foot.y);
    }
    // A hand is light: it may be thrown twice as fast.
    for hand in d.hands {
        worst = worst.max(hand.x / 2.0).max(hand.y / 2.0);
    }
    worst
}

#[test]
fn a_way_begins_and_ends_neutral() {
    everyone(|state, way, id| {
        let calm = told(state).unwrap();
        let p = pet(id);
        for t in [0.0, calm.length, calm.length + 1.0] {
            let pose = (calm.pose)(&p, way, t);
            assert!(
                change(&(pose, 1.0), &(Pose::NEUTRAL, 1.0)) < 1e-6,
                "{state:?} {way} {id} at {t}: {pose:?}"
            );
        }
    });
}

#[test]
fn a_way_moves_without_a_jump_and_never_under_the_floor() {
    everyone(|state, way, id| {
        let w = world();
        let mut p = pet(id);
        p.show_variant(Some(way));
        let mut last = (pose(&p), facing(&p));
        for tick in 0..(12.0 / STEP) as usize {
            if tick == 100 {
                start(&mut p, state, &w);
            }
            p.update(STEP, &w);
            let now = (pose(&p), facing(&p));
            let far = change(&last, &now);
            assert!(
                far < 3.0,
                "{state:?} {way} {id} {tick}: {far}\n{last:?}\n{now:?}"
            );
            for foot in now.0.feet {
                assert!(foot.y > -1e-6, "{state:?} {way} {id} {tick}: {foot:?}");
            }
            last = now;
            if tick > 200 && p.state == State::Idle && p.state_time > 0.5 {
                break;
            }
        }
        assert_eq!(p.state, State::Idle);
    });
}

/// A sole on the ground stays where it is until it is lifted.
#[test]
fn soles_do_not_slide() {
    everyone(|state, way, id| {
        let calm = told(state).unwrap();
        let p = pet(id);
        let feet = |tick: usize| (calm.pose)(&p, way, tick as f64 * STEP).feet;
        let mut stood = [0.0_f64; 4];
        for tick in 1..(calm.length / STEP) as usize {
            for (i, foot) in feet(tick).into_iter().enumerate() {
                if foot.y > 0.4 {
                    stood[i] = foot.x;
                }
                assert!(
                    (foot.x - stood[i]).abs() < SLIDE,
                    "{state:?} {way} {id} foot {i} at {:.2}: {foot:?}",
                    tick as f64 * STEP
                );
            }
        }
    });
}
/// A stance may settle a little under the weight.
const SLIDE: f64 = 5.5;

#[test]
fn every_picture_mirrors_and_stays_on_the_canvas() {
    everyone(|state, way, id| {
        let calm = told(state).unwrap();
        let mut p = pet(id);
        p.show_variant(Some(way));
        p.state = state;
        for tick in 0..(calm.length * 24.0) as usize {
            p.time = tick as f64 / 24.0;
            p.state_time = p.time;
            assert_eq!(clock(&p, calm.length), p.time);
            let [right, left] = [1.0, -1.0].map(|side| {
                p.facing = side;
                let mut c = Canvas::new(WIDTH, HEIGHT);
                draw(&mut c, &p, Vec2::default());
                c
            });
            let rows = right.pixels.chunks(WIDTH).zip(left.pixels.chunks(WIDTH));
            for (y, (a, b)) in rows.enumerate() {
                // The sign on the lid reads the same both ways.
                let sign =
                    |x: &usize| state == State::Laptop && y > 180 && x.abs_diff(WIDTH / 2) < 14;
                assert!(
                    (0..WIDTH).all(|x| a[x] == b[WIDTH - 1 - x] || sign(&x)),
                    "{state:?} {way} {tick} row {y} is no mirror image"
                );
                let edge = y == 0 || y == HEIGHT - 1;
                let empty = a[0] == 0 && a[WIDTH - 1] == 0 && (!edge || a.iter().all(|v| *v == 0));
                assert!(empty, "{state:?} {way} {tick} touches the border");
                let below = y >= FEET_Y as usize && a.iter().any(|v| *v != 0);
                assert!(!below, "{state:?} {way} {tick} is in the floor at {y}");
            }
        }
    });
}

/// Whatever comes in between, at any moment: no limb jumps.
#[test]
fn an_interruption_never_pops() {
    use Command::{Sit, Sleep, Wander, Wave};
    everyone(|state, way, id| {
        let w = world();
        let mut acting = pet(id);
        acting.show_variant(Some(way));
        for _ in 0..60 {
            acting.update(STEP, &w);
        }
        start(&mut acting, state, &w);
        let mut tick = 0;
        while acting.state == state {
            acting.update(STEP, &w);
            tick += 1;
            if tick % 37 != 0 {
                continue;
            }
            for next in 0..6 {
                let mut p = acting.clone();
                let mut last = (pose(&p), facing(&p));
                match next {
                    0 => p.command(Sit, &w),
                    1 => p.command(Sleep, &w),
                    2 => p.command(Wander, &w),
                    3 => p.command(Wave, &w),
                    4 => p.jump(),
                    _ => p.drag_to(p.pos),
                }
                for after in 0..90 {
                    p.update(STEP, &w);
                    let now = (pose(&p), facing(&p));
                    let far = change(&last, &now);
                    // A jump leaves the ground at 3 px a step.
                    let limit = if next == 4 { 8.0 } else { 4.0 };
                    assert!(
                        far < limit,
                        "{state:?} {way} {id} cut at {tick} by {next}, {after}: {far}\n{last:?}\n{now:?}"
                    );
                    last = now;
                }
            }
        }
    });
}

/// Real pets take turns between the ways.
#[test]
fn no_way_twice_in_a_row() {
    for state in TOLD {
        let w = world();
        let mut seen = std::collections::HashSet::new();
        for id in 1..=4 {
            let mut p = pet(id);
            let mut last = None;
            for _ in 0..12 {
                start(&mut p, state, &w);
                assert_eq!(p.state, state);
                let now = variant(&p, told(state).unwrap().action);
                assert_ne!(last, Some(now), "{state:?} of pet {id}");
                last = Some(now);
                seen.insert(now);
                p.command(Command::Wander, &w);
                p.update(STEP, &w);
            }
        }
        assert_eq!(seen.len(), ways(state), "{state:?}");
    }
}

/// A sleeper of this depth of sleep, and the world it is in.
fn sleeper(id: u64, way: usize) -> (Pet, World) {
    let mut w = world();
    w.video_window = None;
    w.idle_seconds = 900.0;
    let mut p = pet(id);
    p.show_variant(Some(way));
    for _ in 0..1000 {
        p.update(STEP, &w);
    }
    assert_eq!(p.state, State::Sleep);
    (p, w)
}

#[test]
fn waking_up_is_one_movement_through_both_states() {
    for way in 0..3 {
        for (id, natural) in [(1, true), (2, false), (3, true), (4, false)] {
            let (mut p, mut w) = sleeper(id, way);
            w.idle_seconds = 0.0;
            (p.auto_activities, p.activity_intensity) = (natural, 1);
            let mut last = (pose(&p), facing(&p));
            let mut states = Vec::new();
            for tick in 0..(3.6 / STEP) as usize {
                p.update(STEP, &w);
                if tick == 20 {
                    p.auto_activities = false;
                }
                if states.last() != Some(&p.state) {
                    states.push(p.state);
                }
                let now = (pose(&p), facing(&p));
                let far = change(&last, &now);
                assert!(far < 4.0, "{way} {id} {tick}: {far}\n{last:?}\n{now:?}");
                assert!(now.0.feet.iter().all(|foot| foot.y > -1e-6));
                last = now;
            }
            let both = [State::Stretch, State::Idle];
            assert_eq!(states, both[usize::from(!natural)..], "{way} {id}");
            assert!(last.0.open > 0.0 && last.0.y.abs() < 3.0);
        }
    }
}

/// Called away in the middle of it: up from wherever it is, at once.
#[test]
fn a_sleeper_may_be_called_away_at_any_moment() {
    for way in 0..3 {
        let (mut p, mut w) = sleeper(1, way);
        w.idle_seconds = 0.0;
        for tick in 0..(3.2 / STEP) as usize {
            p.update(STEP, &w);
            if tick % 23 != 0 {
                continue;
            }
            for next in 0..6 {
                let mut p = p.clone();
                let mut last = (pose(&p), facing(&p));
                match next {
                    0 => p.command(Command::Sit, &w),
                    1 => p.command(Command::Dance, &w),
                    2 => p.set_state_for_test(State::Walk),
                    3 => p.command(Command::Laptop, &w),
                    4 => p.jump(),
                    _ => p.drag_to(p.pos),
                }
                for after in 0..150 {
                    p.update(STEP, &w);
                    let now = (pose(&p), facing(&p));
                    let far = change(&last, &now);
                    let limit = if next == 4 { 8.0 } else { 4.0 };
                    assert!(
                        far < limit,
                        "{way} at {tick} by {next}, {after}: {far}\n{last:?}\n{now:?}"
                    );
                    last = now;
                }
            }
        }
    }
}

/// The engine glances for a third of a second and looks for two.
#[test]
fn a_glance_fits_any_time_and_yields_to_what_the_pet_looks_at() {
    let w = world();
    for way in 0..3 {
        for given in [1.0 / 3.0, 0.8, 1.0, 1.8] {
            for gaze in [0.0, 1.0] {
                let mut p = pet(1);
                p.show_variant(Some(way));
                p.gaze = Vec2::new(0.65 * gaze, gaze);
                p.update(STEP, &w);
                p.set_state_for_test(State::LookAround);
                p.state_duration = given;
                let mut last = (pose(&p), 1.0);
                let mut away = 0.0_f64;
                while p.state == State::LookAround {
                    p.gaze = Vec2::new(0.65 * gaze, gaze);
                    p.update(STEP, &w);
                    let now = (pose(&p), 1.0);
                    let far = change(&last, &now);
                    assert!(far < 4.0, "{way} {given}: {far}\n{last:?}\n{now:?}");
                    away = away.max(now.0.look.x.abs());
                    if gaze > 0.0 && p.state_time > 0.2 && p.state_time < given - 0.05 {
                        let look = now.0.look;
                        assert!(look.x > 1.0 && look.y > 1.0, "{way} {given}: {look:?}");
                    }
                    last = now;
                }
                assert!(away > 2.0, "{way} {given}: {away}");
            }
        }
    }
}

/// A command to sit ends a dance on the beat it is on, never on an old one.
#[test]
fn a_dancer_sits_down_from_the_last_beat_onto_planted_paws() {
    let w = world();
    let mut renderer = Renderer::new().unwrap();
    for way in 0..3 {
        for (scale, side, beat) in [
            (0.75, -1.0, 1.05),
            (1.0, 1.0, 1.3),
            (1.0, -1.0, 1.6),
            (3.0, 1.0, 1.8),
        ] {
            let mut p = pet(1);
            p.show_variant(Some(way));
            p.display_scale = scale;
            p.facing = side;
            p.command(Command::Dance, &w);
            for _ in 0..(beat / STEP) as usize {
                p.update(STEP, &w);
            }
            let before = renderer.frame_scaled(&p, false, scale).pixels.clone();
            p.command(Command::Sit, &w);
            assert_eq!(p.state, State::Sit, "the command is immediate");
            let first = renderer.frame_scaled(&p, false, scale);
            assert!(first.pixels == before, "{way} popped at {beat}");
            let top = |c: &Canvas| c.pixels.iter().position(|&v| v != 0).unwrap() / c.width;
            let mut last = top(first);
            for picture in 1..=16 {
                for _ in 0..5 {
                    p.update(STEP, &w);
                }
                let frame = renderer.frame_scaled(&p, false, scale);
                let next = top(frame);
                assert!(
                    next.abs_diff(last) as f64 <= 10.0 * scale + 1.0,
                    "{way} at {beat}: {last} -> {next}"
                );
                last = next;
                let floor = ((FEET_Y * scale).ceil() as usize - 1) * frame.width;
                let planted = frame.pixels[floor..floor + frame.width]
                    .iter()
                    .any(|&v| v != 0);
                assert!(planted || picture < 11, "{way} at {beat}: {picture}");
            }
            // Up and down once more: a seat like any other.
            let settled = pose(&p);
            assert!(settled.y < -8.0, "{settled:?}");
        }
    }
}
