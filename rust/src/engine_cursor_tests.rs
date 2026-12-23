use super::*;
fn grounded() -> (Pet, World) {
    let world = World::default();
    let mut pet = Pet::new(44, Skin::Claude, Vec2::new(200.0, 1040.0));
    pet.state = State::Idle;
    pet.auto_activities = false;
    pet.frequencies.wandering = 0;
    pet.frequencies.exploration = 0;
    (pet, world)
}
#[test]
fn slow_cursor_motion_is_not_lost_at_high_physics_rates() {
    for fps in [60, 120, 240] {
        let (mut pet, mut world) = grounded();
        pet.cursor_play_cooldown = 1e6;
        pet.activity_intensity = 0;
        for frame in 0..fps {
            world.cursor = Vec2::new(300.0 + 50.0 * frame as f64 / fps as f64, 1020.0);
            pet.update(1.0 / fps as f64, &world);
        }
        assert!(
            pet.cursor_dwell > 0.8,
            "dwell at {fps}Hz: {}",
            pet.cursor_dwell
        );
        assert!(pet.cursor_motion_recent > 0.0);
    }
}
#[test]
fn cursor_games_complete_one_two_or_three_runs_then_rest() {
    for total in 1..=3 {
        let (mut pet, mut world) = grounded();
        pet.cursor_play_runs_left = total - 1;
        pet.cursor_play_remaining = 20.0;
        pet.cursor_play_cooldown = 180.0;
        pet.start_cursor_run();
        let mut runs = 1;
        for tick in 0..4800 {
            let motion = 12.0 * (tick as f64 / 240.0 * std::f64::consts::TAU).sin();
            world.cursor = Vec2::new(pet.pos.x + 110.0 + motion, 1020.0);
            let running = pet.auto_pursuit;
            pet.update(1.0 / 240.0, &world);
            if !running && pet.auto_pursuit {
                runs += 1;
            }
            if pet.cursor_play_remaining == 0.0 {
                break;
            }
        }
        assert_eq!(runs, total);
        assert_eq!(pet.state, State::Sit);
        assert_eq!(pet.cursor_play_runs_left, 0);
        assert!(!pet.chase && !pet.auto_pursuit);
        assert!(pet.cursor_play_cooldown > 150.0);
    }
}
#[test]
fn manual_sleep_cancels_pending_runs() {
    let (mut pet, world) = grounded();
    pet.cursor_play_runs_left = 2;
    pet.cursor_play_remaining = 20.0;
    pet.start_cursor_run();
    pet.command(Command::Sleep, &world);
    assert_eq!(pet.cursor_play_runs_left, 0);
    assert!(!pet.auto_pursuit);
    assert_eq!(pet.state, State::Sleep);
}
#[test]
fn smooth_shakes_throw_in_the_final_flick_direction_at_all_frame_rates() {
    for fps in [60, 120, 240] {
        for axis in [
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(1.0, 1.0),
        ] {
            let (mut pet, mut world) = grounded();
            world.cursor = Vec2::new(700.0, 500.0);
            pet.chase = true;
            pet.initialized = true;
            pet.pos = Vec2::new(700.0, 570.0);
            assert!(pet.try_catch_cursor(&world));
            let mut thrown = false;
            for frame in 1..=fps * 2 {
                let previous = world.cursor;
                let offset = 80.0 * (frame as f64 / fps as f64 * 5.0 * std::f64::consts::TAU).sin();
                world.cursor = Vec2::new(700.0 + axis.x * offset, 500.0 + axis.y * offset);
                pet.update(1.0 / fps as f64, &world);
                if pet.state == State::Thrown {
                    let delta = Vec2::new(world.cursor.x - previous.x, world.cursor.y - previous.y);
                    assert!(
                        pet.vel.x * delta.x + pet.vel.y * delta.y > 0.0,
                        "wrong flick at {fps}Hz"
                    );
                    if axis.x == 0.0 {
                        assert_eq!(pet.vel.x, 0.0);
                    }
                    if axis.y == 0.0 {
                        assert_eq!(pet.vel.y, 0.0);
                    }
                    assert!(pet.vel.x.hypot(pet.vel.y) > 50.0);
                    thrown = true;
                    break;
                }
            }
            assert!(thrown, "smooth shake not detected at {fps}Hz on {axis:?}");
        }
    }
}
#[test]
fn hold_follows_a_pointer_sampled_every_frame() {
    // The host reads the pointer once per frame. Hold must move with every
    // sample, and the grab slack must still ease out.
    for fps in [60, 144, 240] {
        let (mut pet, mut world) = grounded();
        world.cursor = Vec2::new(700.0, 500.0);
        pet.chase = true;
        pet.initialized = true;
        pet.pos = Vec2::new(712.0, 580.0);
        assert!(pet.try_catch_cursor(&world));
        let settle = (CURSOR_HOLD_SETTLE * fps as f64).ceil() as usize + 1;
        let mut previous = pet.pos;
        for frame in 1..=fps as usize {
            // 240 px/s, slow enough never to count as a shake.
            world.cursor = Vec2::new(700.0 + 240.0 * frame as f64 / fps as f64, 500.0);
            pet.update(1.0 / fps as f64, &world);
            assert_eq!(pet.state, State::Hold, "dropped at {fps}Hz frame {frame}");
            assert_ne!(pet.pos.x, previous.x, "stalled at {fps}Hz frame {frame}");
            if frame > settle {
                assert_eq!(pet.pos.x, world.cursor.x, "lags at {fps}Hz frame {frame}");
            }
            previous = pet.pos;
        }
    }
}
#[test]
fn shake_off_speed_does_not_depend_on_pointer_sampling_rate() {
    // Physics always runs at 240 Hz; the pointer may be read every step or
    // only every few steps (a 60 Hz frame loop, or a 30 Hz snapshot).
    let mut speeds = Vec::new();
    for sample_every in [1usize, 4, 8] {
        let (mut pet, mut world) = grounded();
        world.cursor = Vec2::new(700.0, 500.0);
        pet.chase = true;
        pet.initialized = true;
        pet.pos = Vec2::new(700.0, 570.0);
        assert!(pet.try_catch_cursor(&world));
        let mut thrown = None;
        for step in 1..=480 {
            if step % sample_every == 0 {
                let t = step as f64 / 240.0;
                let offset = 60.0 * (t * 4.0 * std::f64::consts::TAU).sin();
                world.cursor = Vec2::new(700.0 + offset, 500.0);
            }
            pet.update(1.0 / 240.0, &world);
            if pet.state == State::Thrown {
                thrown = Some(pet.vel.x.abs());
                break;
            }
        }
        let speed =
            thrown.unwrap_or_else(|| panic!("no shake-off when sampled every {sample_every}"));
        // A 60 px, 4 Hz shake peaks near 1500 px/s.
        assert!(
            speed > 300.0 && speed < 1800.0,
            "speed {speed} at 1/{sample_every}"
        );
        speeds.push(speed);
    }
    let (min, max) = speeds
        .iter()
        .fold((f64::MAX, 0.0f64), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    assert!(
        max / min < 1.6,
        "throw speed depends on sampling: {speeds:?}"
    );
}

/// A hand does not shake along a line: it draws narrow loops, a little tilted,
/// never twice the same. `None` if the pet still hangs after three seconds.
fn shaken_by_hand(hertz: f64, reach: f64, round: f64, tilt: f64, fps: usize) -> Option<f64> {
    let (mut pet, mut world) = grounded();
    world.cursor = Vec2::new(900.0, 500.0);
    pet.chase = true;
    pet.initialized = true;
    pet.pos = Vec2::new(900.0, 570.0);
    assert!(pet.try_catch_cursor(&world));
    for step in 1..=240 * 3 {
        let t = step as f64 / 240.0;
        if step % (240 / fps) == 0 {
            let phase = t * hertz * std::f64::consts::TAU;
            let along = reach * (1.0 + 0.15 * (t * 2.3).sin()) * phase.sin();
            let across = reach * round * phase.cos() + 6.0 * (t * 17.0).sin();
            world.cursor = Vec2::new(
                900.0 + along * tilt.cos() - across * tilt.sin(),
                500.0 + along * tilt.sin() + across * tilt.cos(),
            );
        }
        pet.update(1.0 / 240.0, &world);
        if pet.state == State::Thrown {
            return Some(t);
        }
    }
    None
}

#[test]
fn a_hand_shakes_a_pet_off_the_pointer() {
    let mut stuck = Vec::new();
    for fps in [60, 120, 240] {
        for hertz in [2.0, 3.0, 4.5, 6.0] {
            for reach in [35.0, 80.0, 200.0] {
                for round in [0.0, 0.2, 0.4] {
                    for tilt in [0.0, 0.5, 1.4] {
                        let off = shaken_by_hand(hertz, reach, round, tilt, fps);
                        if off.is_none_or(|t| t > 2.0) {
                            stuck.push(format!(
                                "{fps} fps, {hertz} Hz, {reach} px, round {round}, tilt {tilt}: {off:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(stuck.is_empty(), "{} of 324: {stuck:#?}", stuck.len());
}

/// What people do with the mouse all day must not throw a pet that hangs on it.
#[test]
fn everyday_mouse_moves_do_not_shake_a_pet_off() {
    let tau = std::f64::consts::TAU;
    type Way = Box<dyn Fn(f64) -> Vec2>;
    let ways: [(&str, Way); 6] = [
        ("still", Box::new(|_| Vec2::default())),
        // A trembling hand.
        (
            "tremble",
            Box::new(move |t| Vec2::new(9.0 * (t * 8.0 * tau).sin(), 7.0 * (t * 7.0 * tau).cos())),
        ),
        // To a target, a stop, to the next one.
        (
            "targets",
            Box::new(|t| {
                let places = [(0.0, 0.0), (400.0, 120.0), (90.0, 260.0), (520.0, 40.0)];
                let (a, b) = (places[t as usize % 4], places[(t as usize + 1) % 4]);
                let u = ((t.fract() - 0.4) / 0.5).clamp(0.0, 1.0);
                let u = u * u * (3.0 - 2.0 * u);
                Vec2::new(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
            }),
        ),
        // Reading along lines, there and back.
        (
            "lines",
            Box::new(move |t| Vec2::new(250.0 * (t * 0.9 * tau).sin(), 20.0 * t)),
        ),
        // Slow circles around something.
        (
            "circles",
            Box::new(move |t| {
                Vec2::new(120.0 * (t * 1.0 * tau).cos(), 120.0 * (t * 1.0 * tau).sin())
            }),
        ),
        // One long move with small stops.
        (
            "long",
            Box::new(|t| Vec2::new(160.0 * t + 14.0 * (t * 20.0).sin(), 30.0 * t)),
        ),
    ];
    for (name, way) in &ways {
        let (mut pet, mut world) = grounded();
        let start = way(0.0);
        world.cursor = Vec2::new(700.0, 400.0);
        pet.chase = true;
        pet.initialized = true;
        pet.pos = Vec2::new(700.0, 470.0);
        assert!(pet.try_catch_cursor(&world));
        for step in 1..=240 * 6 {
            let at = way(step as f64 / 240.0);
            world.cursor = Vec2::new(700.0 + at.x - start.x, 400.0 + at.y - start.y);
            pet.update(1.0 / 240.0, &world);
            assert_eq!(pet.state, State::Hold, "{name} at step {step}");
        }
    }
}
