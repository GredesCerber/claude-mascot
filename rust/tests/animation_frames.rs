use claude_mascot::{
    activities::CATALOG,
    engine::{Pet, Skin, State},
    render::{drawn_by_rig, Renderer},
    Vec2,
};

// Native grid coordinates of the readable passes. Inside each pass compare
// in reading order, everywhere else reflect around the feet.
fn lettering(id: usize, n: usize) -> Option<(usize, usize, usize, &'static str)> {
    match (id, n) {
        (3, 6..=16) => Some((
            [30, 30, 35, 35, 40, 40, 40, 40, 50, 50, 50][n - 6],
            [131, 131, 121, 121, 116, 116, 116, 116, 126, 126, 136][n - 6],
            55,
            "API",
        )),
        _ => None,
    }
}

// Where a scene drawn by the rig shows a readable sign: x, y, width, height.
// `rig::scenes::tests` checks the sign itself.
fn sign(id: usize) -> Option<(usize, usize, usize, usize)> {
    match id {
        0 => Some((130, 174, 20, 32)),
        7 => Some((172, 132, 28, 24)),
        18 => Some((206, 121, 38, 22)),
        26 => Some((44, 82, 18, 46)),
        34 => Some((160, 122, 36, 36)),
        42 => Some((100, 122, 38, 38)),
        62 => Some((168, 116, 20, 30)),
        64 => Some((134, 132, 42, 38)),
        68 => Some((58, 122, 40, 38)),
        74 => Some((192, 156, 32, 32)),
        _ => None,
    }
}

fn glyph(text: &str, x: usize, y: usize) -> bool {
    let rows = match text.as_bytes()[x / 20] as char {
        'A' => [2, 5, 7, 5, 5],
        'P' => [6, 5, 6, 4, 4],
        'I' => [7, 2, 2, 2, 7],
        'T' => [7, 2, 2, 2, 2],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'N' => [5, 7, 7, 7, 5],
        'S' => [3, 4, 2, 1, 6],
        'W' => [5, 5, 7, 7, 5],
        'L' => [4, 4, 4, 4, 7],
        'C' => [3, 4, 4, 4, 3],
        'O' => [2, 5, 5, 5, 2],
        'M' => [5, 7, 7, 5, 5],
        _ => [0; 5],
    };
    x % 20 < 15 && rows[y / 5] & (4 >> ((x % 20) / 5)) != 0
}

#[test]
fn every_catalog_tick_mirrors_with_readable_letters() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    for spec in &CATALOG {
        let id = spec.id.index();
        p.activity = Some(spec.id);
        for n in 0..=(spec.duration * 12.).ceil() as usize {
            p.time = n as f64 / 12.;
            p.state_time = p.time;
            p.facing = 1.;
            let right = r.frame(&p, false).pixels.clone();
            p.facing = -1.;
            let l = r.frame(&p, false);
            let text = lettering(id, n);
            let mut ink = 0;
            for (i, &v) in right.iter().enumerate() {
                let x = i % l.width;
                let y = i / l.width;
                let other = l.pixels[y * l.width + l.width - 1 - x];
                if let Some((x0, y0, w, word)) = text {
                    if (x0..x0 + w).contains(&x) && (y0..y0 + 25).contains(&y) {
                        assert_eq!(
                            v,
                            l.pixels[y * l.width + l.width - x0 - w + x - x0],
                            "reading order {id}/{n}"
                        );
                        // Top left of the A is blank. The other words start in ink.
                        let first = right[y0 * l.width + x0];
                        assert_eq!(
                            v == first,
                            glyph(word, x - x0, y - y0) == glyph(word, 0, 0),
                            "glyph {id}/{n}"
                        );
                        if other != v {
                            assert_ne!(
                                glyph(word, x - x0, y - y0),
                                glyph(word, w - 1 - (x - x0), y - y0),
                                "non-letter {id}/{n}"
                            );
                            ink += 1;
                        }
                        continue;
                    }
                }
                if sign(id).is_some_and(|(x0, y0, w, h)| {
                    (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y)
                }) {
                    continue;
                }
                assert_eq!(v, other, "scene {id}/{n} at {x},{y}");
            }
            if text.is_some() {
                assert_eq!(
                    ink,
                    match id {
                        3 => 750,
                        42 => 2200,
                        _ => 1200,
                    },
                    "glyphs {id}/{n}"
                );
            }
        }
    }
}

#[test]
fn endpoints_match_neutral_rig() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    for spec in &CATALOG {
        for n in [0., (spec.duration * 12.).ceil()] {
            for facing in [-1., 1.] {
                p.facing = facing;
                p.time = n / 12.;
                p.state_time = p.time;
                p.activity = Some(spec.id);
                let frame = r.frame(&p, false).pixels.clone();
                // A different track at its resting key. Only the pose clock resets,
                // preserving global blink time, skin and satisfaction.
                if drawn_by_rig(&p) {
                    // A redrawn scene starts and ends as the standing pet
                    // itself, without the light corners of the old scene hands.
                    p.state = State::Idle;
                } else {
                    let other = CATALOG.iter().find(|other| {
                        p.activity = Some(other.id);
                        other.id != spec.id && !drawn_by_rig(&p)
                    });
                    p.activity = Some(other.expect("another old scene").id);
                }
                p.state_time = 0.;
                assert!(
                    frame == r.frame(&p, false).pixels,
                    "{} tick {n} facing {facing}",
                    spec.slug
                );
                p.state = State::Activity;
            }
        }
    }
}

// States without preview effects must mirror exactly. States with effects
// that are not mirrored on purpose (stride edges, the readable sleep "z",
// floating hearts, velocity trails, the upper highlight) must still mirror
// every eye-coloured pixel (eyes and brows). Checking colours instead of a
// fingerprint of the differences keeps the test independent of
// floating-point differences between platforms.
fn check_base(r: &mut Renderer, p: &mut Pet) {
    const EYES: u32 = 0xFF1B_1B1B;
    p.facing = 1.;
    let right = r.frame(p, false);
    let w = right.width;
    let right = right.pixels.clone();
    p.facing = -1.;
    // The mirror image of a throw flies the other way.
    p.vel.x = -p.vel.x;
    let l = r.frame(p, false);
    let effects = matches!(
        p.state,
        State::Walk | State::Approach | State::Sleep | State::Happy | State::Thrown | State::Hold
    );
    assert!(right.contains(&EYES), "{:?}: no eyes drawn", p.state);
    for (i, &v) in right.iter().enumerate() {
        let other = l.pixels[i / w * w + w - 1 - i % w];
        if v == other || (effects && v != EYES && other != EYES) {
            continue;
        }
        // The sign on the lid of the laptop reads the same both ways.
        if p.state == State::Laptop && i / w > 180 && (i % w).abs_diff(w / 2) < 14 {
            continue;
        }
        panic!(
            "{:?} at {}: mirror differs at {},{}",
            p.state,
            p.time,
            i % w,
            i / w
        );
    }
    p.vel.x = -p.vel.x;
}

#[test]
fn preview_states_mirror_without_speech_bubbles() {
    let mut r = Renderer::new().unwrap();
    let states = [
        State::Idle,
        State::Walk,
        State::Run,
        State::Approach,
        State::Crouch,
        State::Chase,
        State::Sit,
        State::Sleep,
        State::Happy,
        State::Jump,
        State::Thrown,
        State::Hold,
        State::Dance,
        State::Wave,
        State::Climb,
        State::Laptop,
        State::Stretch,
        State::LookAround,
    ];

    for state in states {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.state = state;
        if state == State::Thrown {
            p.vel = Vec2::new(650., -180.);
        }
        if state == State::Happy {
            p.hearts = 1.;
        }
        let phases: &[f64] = match state {
            State::Laptop => &[0., 0.5, 1.5, 3., 9.5],
            State::Stretch => &[0.5, 0.2, 1.2, 2.3],
            State::LookAround => &[0.5, 0.2, 0.8, 1.8],
            _ => &[0.5],
        };
        for &t in phases {
            p.time = t;
            p.state_time = t;
            check_base(&mut r, &mut p);
        }
    }
    // Landing squash scales the face; it must still mirror exactly.
    for squash in [0.5, 1.0] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.squash = squash;
        check_base(&mut r, &mut p);
    }
    for satisfaction in [10., 50., 95.] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.satisfaction = satisfaction;
        check_base(&mut r, &mut p);
    }
}

#[test]
fn hold_keeps_four_slim_toes() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Hold;
    for facing in [-1., 1.] {
        p.facing = facing;
        for tick in 0..8 {
            p.time = tick as f64 / 12.;
            p.state_time = p.time;
            let c = r.frame(&p, false);
            let row = c.pixels.chunks_exact(c.width).nth(215).unwrap();
            let runs: Vec<_> = row
                .split(|&v| v == 0)
                .filter(|run| !run.is_empty())
                .map(|run| run.len())
                .collect();
            assert_eq!(runs, [5; 4], "{tick} facing {facing}");
        }
    }
}

#[test]
fn walking_stride_reflects_every_pixel() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(960., 1040.));
    p.auto_activities = false;
    p.auto_reactions = false;
    let world = claude_mascot::World::default();
    let start = p.pos.x;
    for tick in 0..=12 {
        for state in [State::Walk, State::Approach] {
            p.state = state;
            for scale in [1., 2., 3.] {
                p.facing = 1.;
                let right = r.frame_scaled(&p, false, scale).pixels.clone();
                p.facing = -1.;
                let left = r.frame_scaled(&p, false, scale);
                let w = left.width;
                for (i, &v) in right.iter().enumerate() {
                    assert_eq!(
                        v,
                        left.pixels[i / w * w + w - 1 - i % w],
                        "{state:?} tick {tick} scale {scale} at {},{}",
                        i % w,
                        i / w
                    );
                }
            }
        }
        // Drive the shared stride exactly as in motion_frames.
        p.state = State::Walk;
        p.facing = 1.;
        for _ in 0..20 {
            p.update(1. / 240., &world);
        }
    }
    assert!(p.pos.x - start >= 32.);
}

#[test]
fn gift_lid_clears_lower_face() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    let scene = &CATALOG[4];
    p.activity = Some(scene.id);
    for facing in [-1., 1.] {
        p.facing = facing;
        let mut lid_seen = false;
        for tick in 0..=(scene.duration * 12.).ceil() as usize {
            p.time = tick as f64 / 12.;
            p.state_time = p.time;
            let c = r.frame(&p, false);
            lid_seen |= c.pixels.contains(&0xFFED_A8B8);
            // Between the eyes, six cells above the soles.
            for y in 186..191 {
                let strip = &c.pixels[y * c.width + 125..y * c.width + 155];
                assert!(!strip.contains(&0xFFED_A8B8), "tick {tick} facing {facing}");
            }
        }
        assert!(lid_seen, "lid colour changed; update this test");
    }
}

#[test]
fn quiet_rest_handoffs_move_at_most_two_cells_per_pose() {
    use claude_mascot::{engine::Command, render::FEET_X, World};
    let world = World::default();
    let mut renderer = Renderer::new().unwrap();
    let mut torso_top = |pet: &Pet| {
        let frame = renderer.frame(pet, false);
        frame
            .pixels
            .chunks_exact(frame.width)
            .position(|row| row[FEET_X as usize] != 0)
            .unwrap()
    };
    for facing in [-1., 1.] {
        for (start, command, target) in [
            (Command::Sit, Command::Wander, State::Idle),
            (Command::Sleep, Command::Wander, State::Idle),
            (Command::Wander, Command::Laptop, State::Laptop),
        ] {
            let mut pet = Pet::new(1, Skin::Claude, Vec2::new(960., 1040.));
            pet.facing = facing;
            pet.auto_activities = false;
            pet.auto_reactions = false;
            // A sleeper that takes its time.
            pet.show_variant(Some(0));
            pet.command(start, &world);
            if target != State::Laptop {
                for _ in 0..480 {
                    pet.update(1. / 240., &world);
                }
            }
            let from = pet.state;
            assert_eq!(
                from,
                match start {
                    Command::Sit => State::Sit,
                    Command::Sleep => State::Sleep,
                    _ => State::Idle,
                }
            );
            let mut tops = vec![torso_top(&pet)];
            pet.command(command, &world);
            // A rise goes a little past the standing height and settles.
            let poses = match (target, start) {
                (State::Laptop, _) => 5,
                (_, Command::Sleep) => 33,
                _ => 9,
            };
            for _ in 0..poses {
                assert_eq!(pet.state, target);
                assert_eq!(pet.facing, facing);
                tops.push(torso_top(&pet));
                for _ in 0..20 {
                    pet.update(1. / 240., &world);
                }
            }
            assert!(
                tops.windows(2).all(|w| w[0].abs_diff(w[1]) <= 10),
                "{from:?} -> {target:?}, facing {facing}: {tops:?}"
            );
            let last = tops[tops.len() - 1];
            if target == State::Laptop {
                // It stands while a hand gets the laptop out.
                assert!(last.abs_diff(161) <= 10, "{tops:?}");
            } else {
                assert!(last.abs_diff(161) <= 1, "{tops:?}");
            }
        }
    }
}

#[test]
fn social_end_does_not_replay_an_old_rest_exit() {
    use claude_mascot::{
        engine::Command,
        render::FEET_X,
        social::{SocialCoordinator, SocialKind},
        Rect, World,
    };
    let world = World {
        work_areas: vec![Rect::new(0., 0., 1000., 700.)],
        ..World::default()
    };
    let mut renderer = Renderer::new().unwrap();
    let mut pets = vec![
        Pet::new(1, Skin::Claude, Vec2::new(300., 700.)),
        Pet::new(2, Skin::Claude, Vec2::new(410., 700.)),
    ];
    for pet in &mut pets {
        pet.auto_activities = false;
        pet.auto_reactions = false;
        pet.state = State::Idle;
    }
    // Get up from Sit, then stand long enough for the rise to finish.
    pets[0].command(Command::Sit, &world);
    for _ in 0..480 {
        pets[0].update(1. / 240., &world);
    }
    pets[0].command(Command::Wander, &world);
    for _ in 0..240 {
        pets[0].update(1. / 240., &world);
    }
    assert_eq!(pets[0].state, State::Idle);
    let mut coordinator = SocialCoordinator::new();
    coordinator.request_for(1, Some(SocialKind::Greeting));
    let mut started = false;
    for _ in 0..(30 * 240) {
        coordinator.update(1. / 240., pets.iter_mut(), &world);
        started |= pets[0].social.is_some();
        if started && pets[0].social.is_none() {
            break;
        }
    }
    assert!(started, "the greeting never started");
    assert_eq!(pets[0].state, State::Idle);
    let frame = renderer.frame(&pets[0], false);
    let top = frame
        .pixels
        .chunks_exact(frame.width)
        .position(|row| row[FEET_X as usize] != 0)
        .unwrap();
    assert_eq!(top, 161, "the pet sank back into its old seat");
}
