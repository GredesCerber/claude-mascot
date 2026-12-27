use claude_mascot::engine::{Command, Pet, Skin, State};
use claude_mascot::{Rect, Vec2, WindowInfo, World};

fn world() -> World {
    World {
        windows: vec![],
        ui_surfaces: vec![],
        work_areas: vec![Rect::new(0.0, 0.0, 1000.0, 700.0)],
        cursor: Vec2::new(500.0, 300.0),
        idle_seconds: 0.0,
        video_window: None,
        typing: None,
        icons: Default::default(),
        computer: Default::default(),
        windows_sampled_at: None,
    }
}

fn window(id: usize, rect: Rect) -> WindowInfo {
    WindowInfo {
        id,
        rect,
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }
}

fn step(p: &mut Pet, w: &World, n: usize) {
    for _ in 0..n {
        p.update(1.0 / 60.0, w);
    }
}

#[test]
fn falling_pet_lands_on_desktop_floor() {
    let w = world();
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(200.0, 100.0));
    step(&mut p, &w, 120);
    assert_eq!(p.surface, None);
    assert!((p.pos.y - 700.0).abs() < 0.1);
    assert_ne!(p.state, State::Fall);
}

#[test]
fn fast_thrown_pet_bounces_off_outer_wall_and_squashes() {
    let w = world();
    let mut p = Pet::new(201, Skin::Claude, Vec2::new(950.0, 300.0));
    p.release(Vec2::new(1200.0, 0.0));
    p.update(0.05, &w);
    assert!(p.pos.x <= 976.0);
    assert!(
        p.vel.x < 0.0,
        "wall impact should reverse horizontal velocity"
    );
    assert!(p.squash > 0.0, "wall impact should trigger squash feedback");
}

#[test]
fn slow_thrown_pet_keeps_horizontal_momentum_in_open_air() {
    let w = world();
    let mut p = Pet::new(211, Skin::Claude, Vec2::new(300.0, 300.0));
    p.release(Vec2::new(200.0, 0.0));
    p.update(1.0 / 60.0, &w);
    assert!(
        p.pos.x > 300.0,
        "slow horizontal throw should keep drifting"
    );
    assert_eq!(p.vel.x, 200.0, "only wall contact should stop the drift");
}

#[test]
fn thrown_pet_crosses_adjacent_monitor_seam_without_bouncing() {
    let mut w = world();
    w.work_areas = vec![
        Rect::new(0.0, 0.0, 500.0, 700.0),
        Rect::new(500.0, 0.0, 500.0, 700.0),
    ];
    let mut p = Pet::new(202, Skin::Claude, Vec2::new(450.0, 300.0));
    p.release(Vec2::new(900.0, 0.0));
    for _ in 0..40 {
        p.update(1.0 / 240.0, &w);
    }
    assert!(p.pos.x > 500.0);
    assert!(p.vel.x > 0.0, "monitor seam should remain traversable");
}

#[test]
fn walking_across_a_seam_with_a_floor_step_ends_on_a_valid_floor() {
    // (right floor, expected final side): a lower floor is stepped down to,
    // a higher one acts as a wall.
    for (right_floor, crosses) in [(850.0, true), (600.0, false)] {
        let mut w = world();
        w.work_areas = vec![
            Rect::new(0.0, 0.0, 500.0, 700.0),
            Rect::new(500.0, 0.0, 500.0, right_floor),
        ];
        let mut p = Pet::new(203, Skin::Claude, Vec2::new(400.0, 700.0));
        p.activity_intensity = 0;
        p.facing = 1.0;
        let mut crossed = false;
        let mut floating = 0;
        for _ in 0..720 {
            if p.state == State::Idle {
                p.state = State::Walk;
            }
            p.update(1.0 / 240.0, &w);
            crossed |= p.pos.x > 500.0;
            let area = w.area_at(p.pos);
            assert!(area.contains(p.pos) || p.pos.y == area.bottom());
            assert!(p.pos.y <= area.bottom(), "below the floor: {:?}", p.pos);
            // The step is noticed on the tick after the seam is crossed.
            let unsupported =
                p.pos.y < area.bottom() && !matches!(p.state, State::Fall | State::Land);
            floating = if unsupported { floating + 1 } else { 0 };
            assert!(floating <= 1, "floating in {:?} at {:?}", p.state, p.pos);
        }
        assert_eq!(crossed, crosses, "right floor {right_floor}");
        for _ in 0..720 {
            p.update(1.0 / 240.0, &w);
        }
        let area = w.area_at(p.pos);
        assert_eq!(p.pos.y, area.bottom(), "not settled: {:?}", p.state);
        assert!(p.pos.x >= 0.0 && p.pos.x <= 1000.0);
    }
}

#[test]
fn horizontal_floor_throw_rebounds_during_landing_slide() {
    let w = world();
    let mut p = Pet::new(221, Skin::Claude, Vec2::new(950.0, 700.0));
    p.release(Vec2::new(1200.0, 0.0));
    for _ in 0..12 {
        p.update(1.0 / 240.0, &w);
    }
    assert!(p.vel.x < 0.0, "a grounded throw should rebound too");
    assert!(p.pos.x <= 976.0);
}

#[test]
fn running_and_grounded_chase_plant_one_pair_at_a_time_and_fly_between() {
    use claude_mascot::render::{Renderer, FEET_X, FEET_Y};
    let mut renderer = Renderer::new().unwrap();
    for kind in [State::Run, State::Chase] {
        for facing in [-1., 1.] {
            for scale in [0.75, 1.0, 3.0] {
                let mut w = world();
                w.cursor = Vec2::new(500. + facing * 300., 700.);
                let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 700.));
                p.auto_activities = false;
                p.auto_reactions = false;
                p.facing = facing;
                p.display_scale = scale;
                if kind == State::Chase {
                    p.state = State::Idle;
                    p.command(Command::Chase, &w);
                } else {
                    p.state = State::Run;
                }
                let mut start = None;
                let (mut contacts, mut flights) = (0, 0);
                for frame in 0..160 {
                    p.update(1. / 240., &w);
                    assert_eq!((p.state, p.pos.y), (kind, 700.));
                    // The first step still grows out of standing.
                    if frame < 60 {
                        continue;
                    }
                    let f = renderer.frame_scaled(&p, false, scale);
                    let floor = (FEET_Y * scale).ceil() as usize - 1;
                    let row = &f.pixels[floor * f.width..(floor + 1) * f.width];
                    let paws: Vec<_> = row
                        .iter()
                        .enumerate()
                        .filter(|&(i, c)| *c != 0 && (i == 0 || row[i - 1] == 0))
                        .map(|(i, _)| p.pos.x + i as f64 - FEET_X * scale)
                        .collect();
                    assert!(
                        paws.len() <= 2,
                        "only one pair carries weight through the middle of the stride"
                    );
                    if paws.len() < 2 {
                        flights += usize::from(paws.is_empty());
                        start = None;
                        continue;
                    }
                    contacts += 1;
                    let prior = *start.get_or_insert(paws[0]);
                    assert!(
                        (prior - paws[0]).abs() <= scale + 0.65,
                        "{kind:?} {facing}/{scale}: the planted toe slipped from {prior} to {}",
                        paws[0]
                    );
                }
                assert!(contacts > 20 && flights > 5, "{contacts} {flights}");
            }
        }
    }
}

#[test]
fn walking_keeps_the_planted_pair_fixed_in_world_pixels() {
    use claude_mascot::render::{Renderer, FEET_X, FEET_Y};
    let mut w = world();
    w.cursor = Vec2::default();
    let mut renderer = Renderer::new().unwrap();
    for facing in [-1., 1.] {
        for scale in [0.75, 1., 3.] {
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 700.));
            p.state = State::Walk;
            p.facing = facing;
            p.display_scale = scale;
            p.auto_activities = false;
            p.auto_reactions = false;
            let mut first_support: Option<(f64, f64)> = None;
            let mut checked = 0;
            for _ in 0..80 {
                for _ in 0..4 {
                    p.update(1. / 240., &w);
                }
                assert_eq!(p.state, State::Walk);
                let frame = renderer.frame_scaled(&p, false, scale);
                let bottom = frame.pixels.iter().rposition(|&px| px != 0).unwrap() / frame.width;
                assert!((bottom as f64 - (FEET_Y * scale - 1.)).abs() <= 1.);
                let row = &frame.pixels[bottom * frame.width..(bottom + 1) * frame.width];
                let paws: Vec<_> = row
                    .iter()
                    .enumerate()
                    .filter(|&(i, px)| *px != 0 && (i == 0 || row[i - 1] == 0))
                    .map(|(i, _)| p.pos.x + i as f64 - FEET_X * scale)
                    .collect();
                if let [plant, _] = paws[..] {
                    let (initial_paw, initial_root) =
                        *first_support.get_or_insert((plant, p.pos.x));
                    if (p.pos.x - initial_root).abs() >= 3. {
                        checked += 1;
                        assert!((plant - initial_paw).abs() <= scale + 0.6,
                            "stance slides at {scale}/{facing}: {initial_paw} -> {plant}, body {initial_root} -> {}", p.pos.x);
                    }
                } else {
                    first_support = None;
                }
            }
            assert!(
                checked >= 4,
                "test must observe several complete planting ranges {scale}/{facing}"
            );
        }
    }
}

#[test]
fn walking_pet_turns_at_outer_wall_instead_of_walking_in_place() {
    let w = world();
    let mut p = Pet::new(222, Skin::Claude, Vec2::new(975.0, 700.0));
    p.state = State::Walk;
    p.facing = 1.0;
    p.update(0.05, &w);
    assert!(p.facing < 0.0);
    let boundary = p.pos.x;
    p.update(0.05, &w);
    assert!(p.pos.x < boundary);
}

#[test]
fn manual_chase_waits_at_mouse_then_runs_off_the_ledge_under_gravity() {
    let mut w = world();
    w.windows.push(window(3, Rect::new(200., 400., 300., 150.)));
    w.cursor = Vec2::new(450., 550.);
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(425., 400.));
    p.state = State::Idle;
    p.surface = Some(0);
    p.command(Command::Chase, &w);
    step(&mut p, &w, 60);
    assert!(p.chase);
    assert_eq!(p.state, State::Idle);
    assert_eq!(p.pos, Vec2::new(450., 400.));
    assert_eq!(p.facing, 1.);
    w.cursor.x = 990.;
    step(&mut p, &w, 35);
    assert_eq!(p.state, State::Fall);
    assert!(p.pos.y > 400. && p.vel.y > 0. && p.vel.x > 0.);
    assert!(p.surface.is_none());
}

#[test]
fn hand_anchor_and_gaze_follow_scale_even_during_a_hold() {
    let mut w = world();
    let mut p = Pet::new(9, Skin::Claude, Vec2::new(400., 700.));
    p.state = State::Idle;
    p.display_scale = 3.;
    p.activity_intensity = 0;
    w.cursor = Vec2::new(450., 580.);
    step(&mut p, &w, 30);
    assert!(p.gaze.x > 0.95 && p.gaze.y.abs() < 0.01);
    w.cursor = Vec2::new(400., 490.);
    p.command(Command::Chase, &w);
    step(&mut p, &w, 1);
    assert_eq!(p.state, State::Hold);
    for scale in [3., 1., 0.75, 2.] {
        p.display_scale = scale;
        step(&mut p, &w, 1);
        assert_eq!(p.pos.y - w.cursor.y, 70. * scale);
    }
}

#[test]
fn cursor_chase_jumps_toward_cursor_above_and_returns_to_chasing_after_landing() {
    let mut w = world();
    w.cursor = Vec2::new(700.0, 400.0);
    let mut p = Pet::new(203, Skin::Claude, Vec2::new(300.0, 700.0));
    p.chase = true;
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Jump);
    assert!(p.vel.y < 0.0);
    let start_y = p.pos.y;
    p.update(1.0 / 60.0, &w);
    assert!(
        p.pos.y < start_y,
        "launched chase hop should follow normal airborne physics"
    );
}

#[test]
fn cursor_chase_catches_cursor_at_jump_apex_and_hangs_from_hand_anchor() {
    let mut w = world();
    w.cursor = Vec2::new(350.0, 400.0);
    let mut p = Pet::new(206, Skin::Claude, Vec2::new(300.0, 700.0));
    p.chase = true;
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Jump);
    for _ in 0..80 {
        p.update(1.0 / 60.0, &w);
        if p.state == State::Hold {
            break;
        }
    }
    assert_eq!(
        p.state,
        State::Hold,
        "the airborne chase should grab the cursor near the apex"
    );
    // The paw connects immediately; the body settles from its entry
    // position rather than snapping onto the cursor's axis.
    for _ in 0..16 {
        p.update(1.0 / 60.0, &w);
        assert_eq!(p.state, State::Hold);
    }
    assert!((p.pos.x - w.cursor.x).abs() < 1.0);
    assert!((p.pos.y - (w.cursor.y + 70.0)).abs() < 1.0);
}

#[test]
fn autonomous_pet_eventually_leaps_to_a_visible_reachable_window_top() {
    let mut w = world();
    w.windows
        .push(window(207, Rect::new(100.0, 400.0, 800.0, 180.0)));
    let mut p = Pet::new(207, Skin::Claude, Vec2::new(500.0, 700.0));
    p.state = State::Idle;
    for _ in 0..12_000 {
        p.update(1.0 / 60.0, &w);
        // A side grip owns the same surface before the pet reaches its top.
        if p.surface == Some(0) && (p.pos.y - 400.0).abs() < 1.0 {
            break;
        }
    }
    assert_eq!(
        p.surface,
        Some(0),
        "pet should autonomously reach the supported window top"
    );
    assert!((p.pos.y - 400.0).abs() < 1.0);
}

#[test]
fn autonomous_window_hops_skip_occluded_and_offscreen_tops() {
    let mut w = world();
    w.windows
        .push(window(208, Rect::new(100.0, 400.0, 800.0, 180.0)));
    // This top is above the work area and covers the lower candidate's landing point.
    w.windows
        .push(window(209, Rect::new(100.0, -100.0, 800.0, 600.0)));
    let mut p = Pet::new(208, Skin::Claude, Vec2::new(500.0, 700.0));
    p.state = State::Idle;
    for _ in 0..12_000 {
        p.update(1.0 / 60.0, &w);
        if p.target_id() == Some(208) || p.target_id() == Some(209) {
            break;
        }
    }
    assert_ne!(
        p.target_id(),
        Some(208),
        "occluded window top must not be selected"
    );
    assert_ne!(
        p.target_id(),
        Some(209),
        "offscreen window top must not be selected"
    );
}

#[test]
fn explicit_sit_and_sleep_do_not_autonomously_window_hop() {
    let mut w = world();
    w.windows
        .push(window(210, Rect::new(100.0, 400.0, 800.0, 180.0)));
    let mut p = Pet::new(210, Skin::Claude, Vec2::new(500.0, 700.0));
    p.command(Command::Sit, &w);
    step(&mut p, &w, 600);
    assert_eq!(p.state, State::Sit);
    assert_eq!(p.target_id(), None);
    p.command(Command::Sleep, &w);
    step(&mut p, &w, 600);
    assert_eq!(p.state, State::Sleep);
    assert_eq!(p.target_id(), None);
}

#[test]
fn dance_and_wave_commands_are_timed_and_mood_changes_are_bounded() {
    let w = world();
    let mut p = Pet::new(204, Skin::Claude, Vec2::new(300.0, 700.0));
    p.command(Command::Dance, &w);
    assert_eq!(p.state, State::Dance);
    step(&mut p, &w, 190);
    assert_eq!(p.state, State::Idle);
    p.command(Command::Wave, &w);
    assert_eq!(p.state, State::Wave);
    step(&mut p, &w, 130);
    assert_eq!(p.state, State::Idle);

    let before = p.satisfaction;
    p.release(Vec2::new(50.0, 20.0));
    assert_eq!(
        p.satisfaction, before,
        "slow repositioning should not lower mood"
    );
    p.release(Vec2::new(1800.0, 0.0));
    assert!(p.satisfaction < before);
    assert!(p.satisfaction >= 0.0 && p.satisfaction <= 100.0);
    let after_throw = p.satisfaction;
    p.pet();
    assert!(p.satisfaction > after_throw);
    let petted = p.satisfaction;
    p.update(1.0 / 60.0, &w);
    assert!(
        p.satisfaction >= petted,
        "passive recovery must not erase the petting bonus"
    );
    assert!(p.satisfaction <= 100.0);
}

#[test]
fn mood_recovers_slowly_after_a_rough_throw() {
    let w = world();
    let mut p = Pet::new(205, Skin::Claude, Vec2::new(300.0, 700.0));
    p.release(Vec2::new(1800.0, 0.0));
    let thrown = p.satisfaction;
    step(&mut p, &w, 300);
    assert!(p.satisfaction > thrown);
    assert!(p.satisfaction <= 75.0);
}

#[test]
fn repeated_rough_throws_make_pet_unhappy_and_petting_calms_it_faster() {
    let w = world();
    let mut p = Pet::new(220, Skin::Claude, Vec2::new(300.0, 500.0));
    for _ in 0..6 {
        p.drag_to(Vec2::new(300.0, 500.0));
        p.release(Vec2::new(1800.0, 0.0));
    }
    assert!(p.satisfaction < 30.0);
    let upset = p.satisfaction;
    step(&mut p, &w, 120);
    assert!(p.satisfaction > upset && p.satisfaction < 30.0);
    let after_wait = p.satisfaction;
    for _ in 0..3 {
        p.pet();
    }
    assert!(p.satisfaction >= 30.0);
    assert!(p.satisfaction - after_wait > 30.0);
}

#[test]
fn grounded_pet_bounces_on_raised_taskbar_and_settles_on_new_floor() {
    let mut w = world();
    let mut p = Pet::new(101, Skin::Claude, Vec2::new(200.0, 700.0));
    p.state = State::Idle;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.update(1.0 / 60.0, &w);

    w.work_areas[0].h = 660.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Jump);
    assert!(p.pos.y < 660.0 && p.vel.y < 0.0);
    step(&mut p, &w, 120);
    assert_eq!(p.state, State::Idle);
    assert!((p.pos.y - 660.0).abs() < 0.1);

    w.work_areas[0].h = 700.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Fall);
    assert!(p.pos.y > 660.0 && p.pos.y < 700.0);
    step(&mut p, &w, 120);
    assert_eq!(p.state, State::Idle);
    assert!((p.pos.y - 700.0).abs() < 0.1);
}

#[test]
fn sleeping_pet_tracks_taskbar_work_area_changes() {
    let mut w = world();
    let mut p = Pet::new(106, Skin::Claude, Vec2::new(200.0, 700.0));
    p.command(Command::Sleep, &w);
    p.update(1.0 / 60.0, &w);

    w.work_areas[0].h = 660.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Sleep);
    assert!((p.pos.y - 660.0).abs() < 0.1);

    w.work_areas[0].h = 700.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Sleep);
    assert!((p.pos.y - 700.0).abs() < 0.1);
}

#[test]
fn short_drop_compresses_less_than_full_jump_and_both_keep_ground_contact() {
    use claude_mascot::render::{Renderer, FEET_Y};
    let w = world();
    let mut render = Renderer::new().unwrap();
    for scale in [0.75, 1.0, 3.0] {
        for facing in [-1., 1.] {
            let mut fallen = Pet::new(1, Skin::Claude, Vec2::new(500., 693.));
            fallen.display_scale = scale;
            fallen.facing = facing;
            fallen.state = State::Fall;
            let mut jumper = fallen.clone();
            jumper.pos.y = 700.;
            jumper.state = State::Idle;
            jumper.jump();
            for pet in [&mut fallen, &mut jumper] {
                for _ in 0..400 {
                    if pet.state == State::Land {
                        break;
                    }
                    pet.update(1. / 240., &w);
                }
                assert_eq!((pet.pos.y, pet.vel.y, pet.state), (700., 0., State::Land));
            }
            let bounds = |r: &mut Renderer, p: &Pet| {
                let f = r.frame_scaled(p, false, scale);
                let row = |i| i / f.width;
                let top = row(f.pixels.iter().position(|px| *px != 0).unwrap());
                let bottom = row(f.pixels.iter().rposition(|px| *px != 0).unwrap());
                assert!((bottom as f64 - (FEET_Y * scale - 1.)).abs() <= 1.);
                bottom - top
            };
            // The landing sinks over a few pictures: compare the lowest ones.
            let mut lowest = |p: &mut Pet| {
                let mut low = bounds(&mut render, p);
                for _ in 0..30 {
                    p.update(1. / 240., &w);
                    low = low.min(bounds(&mut render, p));
                }
                low
            };
            let slight = lowest(&mut fallen);
            let full = lowest(&mut jumper);
            assert!(slight >= full + (6. * scale).round() as usize,
                "a tiny drop has the same crushed silhouette as a jump: {scale}/{facing}: {slight}, {full}");
        }
    }
}

#[test]
fn landing_keeps_horizontal_inertia_and_ground_friction_slows_it() {
    let w = world();
    let mut p = Pet::new(102, Skin::Claude, Vec2::new(200.0, 700.0));
    p.state = State::Land;
    p.vel.x = 300.0;
    let start_x = p.pos.x;
    p.update(0.05, &w);
    assert!(
        p.pos.x > start_x + 10.0,
        "landing should carry horizontal momentum"
    );
    let speed_after_first_step = p.vel.x.abs();
    for _ in 0..8 {
        p.update(0.05, &w);
    }
    assert!(p.vel.x.abs() < speed_after_first_step);
    assert!(
        p.vel.x.abs() > 0.0,
        "friction should slow the slide progressively"
    );
}

#[test]
fn releasing_dragged_pet_below_screen_recovers_to_desktop_floor() {
    let w = world();
    let mut p = Pet::new(103, Skin::Claude, Vec2::new(300.0, 300.0));
    p.drag_to(Vec2::new(300.0, 1000.0));
    p.release(Vec2::default());

    step(&mut p, &w, 120);
    assert!((p.pos.y - 700.0).abs() < 0.1);
    assert_ne!(p.state, State::Fall);
    assert!(p.pos.x >= 24.0 && p.pos.x <= 976.0);
}

#[test]
fn offscreen_release_uses_remaining_negative_origin_monitor() {
    let mut w = world();
    let mut p = Pet::new(104, Skin::Claude, Vec2::new(300.0, 300.0));
    p.drag_to(Vec2::new(5000.0, 9000.0));
    // The monitor under the drag position is removed before release/update.
    w.work_areas = vec![Rect::new(-1920.0, -100.0, 1920.0, 1080.0)];
    p.release(Vec2::default());

    step(&mut p, &w, 120);
    assert!((p.pos.y - 980.0).abs() < 0.1);
    assert!(p.pos.x >= -1896.0 && p.pos.x <= -24.0);
    assert_ne!(p.state, State::Fall);
}

#[test]
fn dragged_release_above_monitor_starts_a_normal_visible_fall() {
    let w = world();
    let mut p = Pet::new(105, Skin::Claude, Vec2::new(300.0, 300.0));
    p.drag_to(Vec2::new(300.0, -1000.0));
    p.release(Vec2::default());
    p.update(1.0 / 60.0, &w);
    assert!(p.pos.y >= 0.0 && p.pos.y < 10.0);
    assert_eq!(p.state, State::Fall);
}

#[test]
fn falling_pet_lands_on_topmost_unoccluded_window() {
    let mut w = world();
    w.windows
        .push(window(10, Rect::new(100.0, 300.0, 500.0, 200.0)));
    w.windows
        .push(window(11, Rect::new(150.0, 200.0, 300.0, 80.0)));
    let mut p = Pet::new(2, Skin::Claude, Vec2::new(250.0, 50.0));
    for _ in 0..120 {
        p.update(1.0 / 60.0, &w);
        if p.surface.is_some() {
            break;
        }
    }
    assert_eq!(p.surface, Some(1));
    assert!((p.pos.y - 200.0).abs() < 0.1);
}

#[test]
fn occluded_lower_platform_is_not_selected() {
    let mut w = world();
    w.windows
        .push(window(10, Rect::new(100.0, 250.0, 500.0, 200.0)));
    // Upper window covers only the crossing point on the lower window's top.
    w.windows
        .push(window(11, Rect::new(200.0, 240.0, 100.0, 140.0)));
    let mut p = Pet::new(3, Skin::Claude, Vec2::new(240.0, 40.0));
    for _ in 0..120 {
        p.update(1.0 / 60.0, &w);
        if p.surface.is_some() {
            break;
        }
    }
    assert_eq!(p.surface, Some(1));
    assert!((p.pos.y - 240.0).abs() < 0.1);
}

#[test]
fn missing_surface_recovers_to_fall_and_lands() {
    let mut w = world();
    w.windows
        .push(window(10, Rect::new(100.0, 300.0, 500.0, 200.0)));
    let mut p = Pet::new(4, Skin::Claude, Vec2::new(200.0, 300.0));
    p.surface = Some(0);
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w);
    w.windows.clear();
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.surface, None);
    assert_eq!(p.state, State::Fall);
    step(&mut p, &w, 120);
    assert!((p.pos.y - 700.0).abs() < 0.1);
}

#[test]
fn moving_window_carries_pet_and_large_shake_throws_it() {
    let mut w = world();
    w.windows
        .push(window(10, Rect::new(100.0, 300.0, 500.0, 200.0)));
    let mut p = Pet::new(5, Skin::Claude, Vec2::new(200.0, 300.0));
    p.surface = Some(0);
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w); // establish the prior window position
    w.windows[0].rect.x += 10.0;
    w.windows[0].rect.y += 5.0;
    p.update(1.0 / 60.0, &w);
    assert!((p.pos.x - 210.0).abs() < 0.01 && (p.pos.y - 305.0).abs() < 0.01);
    w.windows[0].rect.x += 80.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.surface, None);
    assert_eq!(p.state, State::Thrown);
}

#[test]
fn manual_rest_resumes_after_a_window_shake_and_landing() {
    for (command, resting) in [(Command::Sit, State::Sit), (Command::Sleep, State::Sleep)] {
        let mut w = world();
        w.windows
            .push(window(10, Rect::new(100.0, 600.0, 500.0, 100.0)));
        let mut p = Pet::new(5, Skin::Claude, Vec2::new(200.0, 600.0));
        p.surface = Some(0);
        p.state = State::Idle;
        p.update(1.0 / 60.0, &w);
        p.command(command, &w);
        assert_eq!(p.state, resting);
        w.windows[0].rect.x += 80.0;
        p.update(1.0 / 60.0, &w);
        assert_eq!(p.state, State::Thrown);
        assert_eq!(p.surface, None);
        w.windows.clear();
        step(&mut p, &w, 300);
        assert_eq!(p.state, resting);
    }
}

#[test]
fn surface_stays_with_window_when_enumeration_order_changes() {
    let mut w = world();
    w.windows
        .push(window(10, Rect::new(100.0, 300.0, 500.0, 200.0)));
    w.windows
        .push(window(11, Rect::new(700.0, 250.0, 200.0, 150.0)));
    let mut p = Pet::new(51, Skin::Claude, Vec2::new(200.0, 300.0));
    p.surface = Some(0);
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w); // caches native window ID 10
    w.windows.swap(0, 1);
    w.windows[1].rect.x += 15.0;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.surface, Some(1));
    assert!((p.pos.x - 215.0).abs() < 0.01);
    assert!((p.pos.y - 300.0).abs() < 0.01);
}

#[test]
fn dt_is_bounded_and_invalid_world_values_recover() {
    let w = world();
    let mut p = Pet::new(6, Skin::Claude, Vec2::new(100.0, 100.0));
    p.update(10_000.0, &w);
    assert!(
        p.pos.y < 200.0,
        "a long frame must not tunnel or apply 10 seconds of gravity"
    );
    p.pos = Vec2::new(f64::NAN, 0.0);
    p.update(0.016, &w);
    assert!(p.pos.x.is_finite() && p.pos.y.is_finite());
    assert_eq!(p.surface, None);
}

#[test]
fn idle_sleep_starts_at_sixty_seconds_and_wakes_on_input() {
    let mut w = world();
    let mut p = Pet::new(7, Skin::Claude, Vec2::new(100.0, 700.0));
    p.state = State::Idle;
    w.idle_seconds = 60.0;
    p.update(0.016, &w);
    assert_eq!(p.state, State::Sleep);
    w.idle_seconds = 0.0;
    p.update(0.016, &w);
    assert_eq!(p.state, State::Idle);
}

#[test]
fn inactivity_lets_a_requested_scene_land_and_finish_before_sleep() {
    let mut w = world();
    w.idle_seconds = 90.0;
    let mut p = Pet::new(7, Skin::Claude, Vec2::new(250., 500.));
    let id = claude_mascot::activities::CATALOG[0].id;
    p.command(Command::Activity(id), &w);
    step(&mut p, &w, 90);
    assert_eq!(p.state, State::Activity);
    assert_eq!(p.activity, Some(id));
    step(&mut p, &w, (id.duration() * 60.0).ceil() as usize);
    assert_eq!(p.state, State::Sleep);
    assert_eq!(p.activity, None);
    w.idle_seconds = 0.0;
    p.update(0.01, &w);
    assert_eq!(p.state, State::Idle);
}

#[test]
fn manual_sleep_lasts_until_the_user_has_been_away_and_is_back() {
    // The idle time as it comes from the system: it grows with every look.
    for (away, sleeps) in [(3.0, true), (30.0, true), (90.0, false)] {
        let mut w = world();
        let mut p = Pet::new(70, Skin::Claude, Vec2::new(100.0, 700.0));
        p.command(Command::Sleep, &w);
        while w.idle_seconds < away {
            w.idle_seconds += 0.05;
            p.update(0.05, &w);
            assert_eq!(p.state, State::Sleep, "after {}", w.idle_seconds);
        }
        w.idle_seconds = 0.0;
        p.update(0.05, &w);
        assert_eq!(p.state == State::Sleep, sleeps, "away for {away} s");
    }
}

#[test]
fn a_seated_pet_gets_up_to_chase_the_mouse() {
    let mut w = world();
    let mut p = Pet::new(71, Skin::Claude, Vec2::new(200.0, 700.0));
    p.command(Command::Sit, &w);
    assert_eq!(p.state, State::Sit);
    p.command(Command::Chase, &w);
    for i in 0..40 {
        w.cursor = Vec2::new(800.0 + f64::from(i % 10), 680.0);
        p.update(0.05, &w);
    }
    assert_ne!(p.state, State::Sit);
    assert!(p.pos.x > 220.0, "{}", p.pos.x);
}

#[test]
fn fullscreen_is_a_host_visibility_decision_not_an_engine_pause() {
    let mut w = world();
    let mut active = window(12, Rect::new(0.0, 0.0, 1000.0, 700.0));
    active.active = true;
    active.fullscreen = true;
    w.windows.push(active);
    let mut p = Pet::new(71, Skin::Claude, Vec2::new(200.0, 100.0));
    let before = p.pos.y;
    p.update(0.05, &w);
    assert!(p.pos.y > before);
}

#[test]
fn cursor_chase_clings_then_mouse_shake_knocks_pet_off() {
    let mut w = world();
    w.cursor = Vec2::new(500.0, 230.0);
    let mut p = Pet::new(8, Skin::Claude, Vec2::new(490.0, 300.0));
    p.chase = true;
    p.state = State::Idle;
    p.update(0.016, &w);
    assert_eq!(p.state, State::Hold);
    for i in 0..12 {
        w.cursor.x = if i % 2 == 0 { 400.0 } else { 500.0 };
        w.cursor.y = 230.0;
        p.update(0.1, &w);
        if p.state != State::Hold {
            break;
        }
    }
    assert_ne!(p.state, State::Hold);
    assert_eq!(p.state, State::Thrown);
}

#[test]
fn turning_off_chase_while_holding_drops_without_teleporting_to_floor() {
    let mut w = world();
    w.cursor = Vec2::new(500.0, 230.0);
    let mut p = Pet::new(212, Skin::Claude, Vec2::new(490.0, 300.0));
    p.chase = true;
    p.state = State::Idle;
    p.update(1.0 / 60.0, &w);
    assert_eq!(p.state, State::Hold);
    let held_y = p.pos.y;

    p.chase = false;
    p.update(1.0 / 240.0, &w);
    assert_eq!(p.state, State::Fall);
    assert!(
        (p.pos.y - held_y).abs() < 1.0,
        "drop should begin at the held position"
    );
}

#[test]
fn confirmed_video_can_trigger_peek_and_stops_when_session_ends() {
    let mut w = world();
    w.windows
        .push(window(99, Rect::new(100.0, 400.0, 500.0, 200.0)));
    w.video_window = Some(99);
    let mut p = Pet::new(9, Skin::Claude, Vec2::new(50.0, 700.0));
    // Deterministic seed eventually hits the intentionally rare idle peek draw.
    for _ in 0..10000 {
        p.update(0.05, &w);
        if p.state == State::Peek {
            break;
        }
    }
    assert_eq!(p.state, State::Peek);
    assert!((p.pos.y - 400.0).abs() < 1.0);
    assert!(
        (76.0..=100.0).contains(&p.pos.x) || (600.0..=624.0).contains(&p.pos.x),
        "peek should finish at a supported edge beside the confirmed media window"
    );
    w.video_window = None;
    p.update(0.016, &w);
    assert_ne!(p.state, State::Peek);
}

#[test]
fn commands_drag_release_pet_and_jump_are_simulation_only() {
    let w = world();
    let mut p = Pet::new(12, Skin::Claude, Vec2::new(100.0, 700.0));
    p.command(Command::Sit, &w);
    assert_eq!(p.state, State::Sit);
    p.pet();
    assert!(p.hearts > 0.0);
    p.jump();
    assert_eq!(p.state, State::Jump);
    p.drag_to(Vec2::new(200.0, 200.0));
    assert!(p.dragging);
    assert_eq!(p.pos, Vec2::new(200.0, 200.0));
    p.release(Vec2::new(400.0, -200.0));
    assert!(!p.dragging);
    assert_eq!(p.state, State::Thrown);
    assert_eq!(p.vel.x, 400.0);
}

#[test]
fn quick_jump_launches_from_run_dance_wave_sleep_and_hold() {
    for state in [
        State::Run,
        State::Dance,
        State::Wave,
        State::Sleep,
        State::Hold,
    ] {
        let mut p = Pet::new(220 + state as u64, Skin::Claude, Vec2::new(300.0, 700.0));
        p.state = state;
        p.chase = state == State::Hold;
        p.jump();
        assert_eq!(
            p.state,
            State::Jump,
            "quick jump should launch from {state:?}"
        );
        assert!(p.vel.y < 0.0);
    }
}

#[test]
fn unsupported_sleep_command_falls_to_floor_before_sleeping() {
    let w = world();
    let mut p = Pet::new(120, Skin::Claude, Vec2::new(100.0, 200.0));
    p.command(Command::Sleep, &w);
    assert_eq!(p.state, State::Fall);
    step(&mut p, &w, 120);
    assert_eq!(p.state, State::Sleep);
    assert!((p.pos.y - 700.0).abs() < 0.1);
}

// Give the original midair grip fixtures a floor for the approach. Restore
// the deeper work area after attachment so loss-of-grip tests still have a fall.
fn approach_manual_climb(p: &mut Pet, w: &mut World) {
    let area = w.work_areas[0];
    w.work_areas[0].h = p.pos.y - area.y;
    p.state = State::Idle;
    let rect = w.windows[0].rect;
    let start = p.pos;
    let direction = if start.x < rect.x + rect.w / 2. {
        -1.
    } else {
        1.
    };
    let edge = if direction < 0. { rect.x } else { rect.right() };
    let grip = edge + direction * 24. * p.display_scale;
    p.command(Command::Climb, w);
    assert_eq!(p.pos, start);
    let mut pose_x = start.x;
    for tick in 1..=4 * 240 {
        p.update(1. / 240., w);
        if tick == 1 {
            assert!((p.pos.x - grip).abs() < (start.x - grip).abs());
        }
        assert!((p.pos.x - pose_x).abs() < 35.);
        if tick % 20 == 0 {
            pose_x = p.pos.x;
        }
        if p.state == State::Climb {
            break;
        }
    }
    assert_eq!(p.state, State::Climb);
    assert!((p.pos.x - grip).abs() < 0.1);
    w.work_areas[0] = area;
}

#[test]
fn manual_climb_crosses_the_floor_in_both_directions_and_grips_immediately_at_the_edge() {
    let mut w = world();
    w.windows
        .push(window(41, Rect::new(350., 300., 300., 410.)));
    for (start, grip) in [(90., 326.), (910., 674.)] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(start, 700.));
        approach_manual_climb(&mut p, &mut w);
        assert_eq!(p.pos.x, grip);
        let mut ready = Pet::new(1, Skin::Claude, Vec2::new(grip, 700.));
        ready.state = State::Idle;
        ready.command(Command::Climb, &w);
        assert_eq!(ready.state, State::Climb);
        assert_eq!(ready.pos.x, grip);
    }
}

#[test]
fn manual_climb_on_the_window_preserves_support_without_a_jump() {
    let mut w = world();
    w.windows
        .push(window(41, Rect::new(600., 300., 340., 410.)));
    let mut p = Pet::new(3, Skin::Claude, Vec2::new(688.7, 300.));
    p.state = State::Walk;
    p.surface = Some(0);
    let mut pose_x = p.pos.x;
    p.command(Command::Climb, &w);
    assert_eq!(p.pos.x, pose_x);
    for tick in 1..=240 {
        p.update(1. / 240., &w);
        assert!((p.pos.x - pose_x).abs() < 35.);
        assert_eq!(p.surface, Some(0));
        assert_eq!(p.pos.y, 300.);
        assert!((600.0..=940.0).contains(&p.pos.x));
        assert_ne!(p.state, State::Climb);
        if tick % 20 == 0 {
            pose_x = p.pos.x;
        }
    }
}

#[test]
fn climb_uses_selected_edge_and_ledge_pose_finishes() {
    let mut w = world();
    w.windows
        .push(window(121, Rect::new(100.0, 300.0, 500.0, 200.0)));
    let mut p = Pet::new(121, Skin::Claude, Vec2::new(200.0, 450.0));
    approach_manual_climb(&mut p, &mut w);
    assert_eq!(p.state, State::Climb);
    assert!(
        p.facing < 0.0,
        "the nearer left edge determines climb direction"
    );
    for _ in 0..240 {
        p.update(1.0 / 60.0, &w);
        if p.state == State::Ledge {
            break;
        }
    }
    assert_eq!(p.state, State::Ledge);
    assert!((p.pos.x - 76.0).abs() < 0.1);
    step(&mut p, &w, 40);
    assert_eq!(p.state, State::Idle);
}

#[test]
fn legacy_tagilla_skin_deserializes_as_claude() {
    let skin: Skin = serde_json::from_str("\"Tagilla\"").unwrap();
    assert_eq!(skin, Skin::Claude);
}

#[test]
fn laptop_open_typing_and_close_cancel_on_drag_jump_or_lost_support() {
    for phase in [0.5, 3.0, 9.5] {
        let mut w = world();
        w.windows
            .push(window(501, Rect::new(100.0, 300.0, 600.0, 300.0)));
        let mut pet = Pet::new(501, Skin::Claude, Vec2::new(300.0, 100.0));
        step(&mut pet, &w, 60);
        assert_eq!(pet.surface, Some(0));
        pet.command(Command::Laptop, &w);
        pet.state_time = phase;

        let mut dragged = pet.clone();
        dragged.drag_to(Vec2::new(400.0, 200.0));
        assert_ne!(dragged.state, State::Laptop);
        assert!(dragged.dragging);

        let mut jumping = pet.clone();
        jumping.jump();
        assert_eq!(jumping.state, State::Jump);

        w.windows.clear();
        pet.update(1.0 / 60.0, &w);
        assert_eq!(pet.state, State::Fall);
    }
}

#[test]
fn laptop_pose_runs_for_ten_seconds_and_manual_sleep_overrides_it() {
    let w = world();
    let mut p = Pet::new(301, Skin::Claude, Vec2::new(300.0, 700.0));
    p.command(Command::Laptop, &w);
    assert_eq!(p.state, State::Laptop);
    step(&mut p, &w, 599);
    assert_eq!(p.state, State::Laptop);
    let mut timed = Pet::new(304, Skin::Claude, Vec2::new(350.0, 700.0));
    timed.command(Command::Laptop, &w);
    step(&mut timed, &w, 599);
    assert_eq!(timed.state, State::Laptop);
    timed.update(1.0 / 60.0, &w);
    assert_eq!(timed.state, State::Idle);
    p.command(Command::Sleep, &w);
    assert_eq!(p.state, State::Sleep);
    step(&mut p, &w, 5);
    assert_eq!(p.state, State::Sleep);
}

#[test]
fn grounded_short_poses_finish_and_jump_cancels_them() {
    let w = world();
    let mut p = Pet::new(302, Skin::Claude, Vec2::new(300.0, 700.0));
    p.command(Command::Stretch, &w);
    assert_eq!(p.state, State::Stretch);
    step(&mut p, &w, 151);
    assert_eq!(p.state, State::Idle);

    p.command(Command::LookAround, &w);
    assert_eq!(p.state, State::LookAround);
    p.jump();
    assert_eq!(p.state, State::Jump);
    step(&mut p, &w, 240);
    assert_ne!(p.state, State::LookAround);
}

#[test]
fn airborne_pose_waits_for_landing_and_drag_cancels_pending_pose() {
    let w = world();
    let mut p = Pet::new(303, Skin::Claude, Vec2::new(300.0, 150.0));
    p.command(Command::Stretch, &w);
    for _ in 0..120 {
        p.update(1.0 / 60.0, &w);
        if p.state == State::Stretch {
            break;
        }
    }
    assert_eq!(p.state, State::Stretch);

    let mut pending = Pet::new(305, Skin::Claude, Vec2::new(300.0, 150.0));
    pending.command(Command::Laptop, &w);
    pending.drag_to(Vec2::new(400.0, 250.0));
    pending.release(Vec2::default());
    step(&mut pending, &w, 180);
    assert_ne!(pending.state, State::Laptop);
}

#[test]
fn replaying_a_gesture_restarts_its_full_timeline() {
    let w = world();
    for (command, state, duration) in [
        (Command::Wave, State::Wave, 2.0),
        (Command::Dance, State::Dance, 3.0),
    ] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(200.0, 700.0));
        p.command(command, &w);
        step(&mut p, &w, 90);
        assert_eq!(p.state, state);
        p.command(command, &w);
        assert_eq!(p.state_time, 0.0, "{state:?} must restart on replay");
        step(&mut p, &w, (duration * 60.0) as usize - 2);
        assert_eq!(p.state, state, "{state:?} stopped early");
        step(&mut p, &w, 4);
        assert_ne!(p.state, state, "{state:?} never ended");
    }
}

#[test]
fn scaled_climb_keeps_first_grip_and_drops_deleted_window() {
    for scale in [0.75, 1.5, 2.0, 3.0] {
        for start in [300.0, 700.0] {
            let mut w = world();
            w.windows
                .push(window(41, Rect::new(200., 300., 600., 320.)));
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(start, 500.));
            p.display_scale = scale;
            approach_manual_climb(&mut p, &mut w);
            assert_eq!(p.state, State::Climb);
            let grip = p.pos.x;
            p.update(1. / 60., &w);
            assert!(
                (grip - p.pos.x).abs() < 0.1,
                "first grip moved from {grip} to {} at {scale}",
                p.pos.x
            );
            w.windows.clear();
            p.update(1. / 60., &w);
            assert_eq!(p.state, State::Fall);
            assert!(p.surface.is_none());
            p.drag_to(Vec2::new(410., 350.));
            assert!(p.dragging);
            assert_eq!(p.state, State::Thrown);
        }
    }
}

#[test]
fn corner_grip_releases_before_teleport_or_occlusion() {
    for change in ["slide", "resize", "cover", "fullscreen", "replace"] {
        let mut w = world();
        w.windows
            .push(window(41, Rect::new(200., 300., 550., 320.)));
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(700., 340.));
        approach_manual_climb(&mut p, &mut w);
        step(&mut p, &w, 1);
        assert_eq!(p.state, State::Climb);
        let x = p.pos.x;
        match change {
            "slide" => w.windows[0].rect.x -= 210.,
            "resize" => w.windows[0].rect.w -= 210.,
            "cover" => w.windows.push(window(42, Rect::new(710., 270., 120., 80.))),
            "fullscreen" => w.windows[0].fullscreen = true,
            "replace" => w.windows[0].id = 42,
            _ => unreachable!(),
        }
        step(&mut p, &w, 1);
        assert_eq!(p.state, State::Fall, "{change}");
        assert!(p.surface.is_none());
        assert!(
            (p.pos.x - x).abs() < 1.,
            "remote support carried the pet: {change}"
        );
    }
}

#[test]
fn a_paw_holds_the_visible_rim_and_then_the_pet_stands_on_it() {
    use claude_mascot::render::{Renderer, FEET_X, FEET_Y};
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1., 1.5, 3.] {
        for side in [-1., 1.] {
            let mut w = world();
            w.windows
                .push(window(41, Rect::new(200., 300., 550., 320.)));
            let mut p = Pet::new(
                1,
                Skin::Claude,
                Vec2::new(475. + 200. * side, 300. + 90. * scale),
            );
            let settings = claude_mascot::settings::Settings {
                quiet_mode: side < 0.,
                ..Default::default()
            };
            settings.apply_behavior(&mut p);
            p.display_scale = scale;
            p.squash = 1.;
            approach_manual_climb(&mut p, &mut w);
            let mut check = |p: &Pet, w: &World, stands: bool| {
                let edge = if side < 0. {
                    w.windows[0].rect.x
                } else {
                    w.windows[0].rect.right()
                };
                let frame = renderer.frame_scaled(p, false, scale);
                let solid = |inwards: f64, up: f64| {
                    let x = FEET_X * scale + edge - p.pos.x - side * inwards * scale;
                    let y = FEET_Y * scale + 300. - p.pos.y - up * scale;
                    frame.pixels[y.round() as usize * frame.width + x.round() as usize] >> 24 != 0
                };
                let place = format!("scale {scale}, side {side}, {:?}", p.pos);
                if stands {
                    assert!(solid(24., 30.) && !solid(-20., -20.), "{place}");
                } else {
                    assert!(solid(5., 0.), "no grip: {place}");
                }
            };
            while (p.pos.y - 300.) / scale > 76. {
                step(&mut p, &w, 1);
                assert_eq!(p.state, State::Climb);
            }
            // Both hands are on the rim: a moving window and a moving right
            // edge on resize take them along.
            step(&mut p, &w, 5);
            for _ in 0..3 {
                w.windows[0].rect.x += 3.;
                w.windows[0].rect.w += 2.;
                step(&mut p, &w, 1);
                assert_eq!(p.state, State::Climb);
                check(&p, &w, false);
            }
            // Some do chin-ups first.
            for _ in 0..300 {
                step(&mut p, &w, 1);
                if p.state == State::Idle && p.state_time > 0.5 {
                    break;
                }
            }
            assert_eq!((p.state, p.pos.y), (State::Idle, 300.));
            check(&p, &w, true);
            p.drag_to(Vec2::new(420., 440.));
            assert!(p.dragging);
            assert_eq!(p.state, State::Thrown);
        }
    }
}
#[test]
fn corner_grip_manual_climb_shifts_weight_onto_the_window() {
    let mut w = world();
    w.windows
        .push(window(41, Rect::new(200., 300., 550., 320.)));
    for (start, edge, sign) in [(300., 200., 1.), (700., 750., -1.)] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::new(start, 305.));
        approach_manual_climb(&mut p, &mut w);
        step(&mut p, &w, 6);
        assert_eq!(p.state, State::Ledge);
        let first = p.pos.x;
        step(&mut p, &w, 12);
        assert!((p.pos.x - first) * sign > 0.);
        assert!((p.pos.x - edge) * sign < 24.);
        step(&mut p, &w, 25);
        assert_eq!(p.state, State::Idle);
        assert!((p.pos.x - edge) * sign >= 24.);
        assert_eq!(p.pos.y, 300.);
    }
}

#[test]
fn every_way_over_a_corner_is_an_eased_arc_on_both_sides() {
    for start in [260., 700.] {
        for way in 0..4 {
            let mut w = world();
            w.windows
                .push(window(41, Rect::new(200., 300., 550., 320.)));
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(start, 385.));
            p.show_variant(Some(way));
            approach_manual_climb(&mut p, &mut w);
            let mut rise = Vec::new();
            let mut travel = Vec::new();
            for _ in 0..420 {
                let before = p.pos;
                p.update(1. / 120., &w);
                match p.state {
                    State::Climb if p.pos.y < 375. => rise.push(before.y - p.pos.y),
                    State::Ledge => travel.push((p.pos.x - before.x).abs()),
                    State::Idle => break,
                    _ => {}
                }
            }
            assert_eq!(p.state, State::Idle);
            assert_eq!(p.pos.y, 300.);
            // Off the wall and up without a jerk, straight into the way in.
            assert!(rise[0] < 2., "{way}: snapped up by {}", rise[0]);
            let fast = rise.iter().copied().fold(0., f64::max);
            assert!((1.0..12.).contains(&fast), "{way}: {fast}");
            let fast = travel.iter().copied().fold(0., f64::max);
            assert!((0.8..4.).contains(&fast), "{way}: {fast}");
            assert!(travel[..2].iter().all(|v| *v < fast / 2.), "{way}");
            assert!(travel.last().unwrap() < &0.01, "{way}: no rest on top");
            assert!((travel.iter().sum::<f64>() - 48.).abs() < 0.02);
        }
    }
}

#[test]
fn corner_loss_during_the_weight_transfer_becomes_a_fall_immediately() {
    let mut w = world();
    w.windows
        .push(window(41, Rect::new(200., 300., 550., 320.)));
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(700., 310.));
    approach_manual_climb(&mut p, &mut w);
    for _ in 0..150 {
        p.update(1. / 120., &w);
        if p.state == State::Ledge && p.state_time > 0.125 {
            break;
        }
    }
    assert_eq!(p.state, State::Ledge);
    let before = p.pos;
    w.windows.clear();
    p.update(1. / 120., &w);
    assert_eq!(p.state, State::Fall);
    assert!(p.surface.is_none());
    assert_eq!(p.pos.x, before.x);
    p.update(1. / 120., &w);
    assert!(p.pos.y > before.y);
}

#[test]
fn cursor_hold_connects_without_a_root_jump_and_only_eases_the_capture_offset() {
    for scale in [0.75, 1., 3.] {
        for side in [-1., 1.] {
            let mut still = world();
            still.cursor = Vec2::new(500., 230.);
            let height = claude_mascot::engine::CURSOR_HOLD_DY * scale;
            let units = scale.min(1.0);
            let start = Vec2::new(500. + side * 20. * units, 230. + height + 6. * units);
            let mut p = Pet::new(1, Skin::Claude, start);
            p.display_scale = scale;
            p.facing = side;
            p.state = State::Jump;
            p.chase = true;
            p.vel = Vec2::new(42., -240.);
            p.update(1. / 240., &still);
            assert_eq!(p.state, State::Hold);
            assert_eq!(p.pos, start, "the body must not snap on the contact tick");

            let mut leash = p.clone();
            let mut move_cursor = still.clone();
            let delta = Vec2::new(10., 8.);
            move_cursor.cursor.x += delta.x;
            move_cursor.cursor.y += delta.y;
            let mut last = p.pos;
            for _ in 0..35 {
                p.update(1. / 120., &still);
                leash.update(1. / 120., &move_cursor);
                assert_eq!(leash.state, State::Hold);
                assert!(((leash.pos.x - p.pos.x) - delta.x).abs() < 0.001);
                assert!(((leash.pos.y - p.pos.y) - delta.y).abs() < 0.001);
                assert!((p.pos.x - last.x).abs().max((p.pos.y - last.y).abs()) < 2.);
                assert!((p.pos.x - still.cursor.x).abs() <= (last.x - still.cursor.x).abs());
                last = p.pos;
            }
            assert_eq!(p.pos, Vec2::new(still.cursor.x, still.cursor.y + height));

            // A user drag, even during the first instant of Hold, is not
            // constrained by the cursor-grip settle or by fake momentum.
            leash.drag_to(Vec2::new(720., 380.));
            assert!(leash.dragging);
            assert_eq!(leash.pos, Vec2::new(720., 380.));
        }
    }
}

#[test]
fn cursor_hold_pixels_follow_the_real_hotspot_during_the_offset_settle() {
    use claude_mascot::render::{Renderer, FEET_X, FEET_Y};
    let mut renderer = Renderer::new().unwrap();
    for scale in [0.75, 1., 3.] {
        for side in [-1., 1.] {
            let mut w = world();
            w.cursor = Vec2::new(500., 230.);
            let height = claude_mascot::engine::CURSOR_HOLD_DY * scale;
            let mut p = Pet::new(
                1,
                Skin::Claude,
                Vec2::new(
                    w.cursor.x + 11. * scale.min(1.0) * side,
                    w.cursor.y + height + 6. * scale.min(1.0),
                ),
            );
            p.display_scale = scale;
            p.facing = side;
            p.chase = true;
            p.state = State::Jump;
            for i in 0..22 {
                w.cursor.x -= 0.8;
                w.cursor.y -= 0.6;
                p.update(1. / 120., &w);
                assert_eq!(p.state, State::Hold);
                if i % 3 != 0 {
                    continue;
                }
                let f = renderer.frame_scaled(&p, false, scale);
                let x = FEET_X * scale + w.cursor.x - p.pos.x;
                let y = (FEET_Y * scale + w.cursor.y - p.pos.y + 4. * scale).round() as usize;
                let at = |offset: f64| {
                    f.pixels[y * f.width + (x + offset * scale).round() as usize] >> 24
                };
                for side in [-1., 1.] {
                    assert!(
                        (7..=15).any(|n| at(n as f64 * side) != 0),
                        "missing palm by hotspot: {scale} {i} {side}"
                    );
                }
                assert_eq!(at(0.), 0, "painted over the pointer hotspot");
            }
        }
    }
}

#[test]
fn cursor_hold_waits_for_a_reachable_pose_without_canceling_the_jump() {
    for target in [Vec2::new(14., 110.), Vec2::new(20., 130.)] {
        let mut w = world();
        w.cursor = target;
        let height = claude_mascot::engine::CURSOR_HOLD_DY;
        // Both of these positions qualify for the legacy 40px radial test:
        // directly above and steeply diagonal at the side of the desktop.
        let horizontal = if target.x < 15. { 0. } else { 22. };
        let pos = Vec2::new(target.x + horizontal, target.y + height + 31.);
        let mut p = Pet::new(9, Skin::Claude, pos);
        p.state = State::Jump;
        p.chase = true;
        p.vel = Vec2::new(-30., -300.);
        p.update(1. / 240., &w);
        assert_eq!(p.state, State::Jump);
        assert!(p.pos.y < pos.y);
        assert!(p.vel.y < -270., "the reach check must leave velocity alone");
        for _ in 0..60 {
            let prior = p.pos;
            p.update(1. / 240., &w);
            if p.state == State::Hold {
                assert_eq!(p.pos, prior, "feasible reach must start in place");
                break;
            }
        }
        assert_eq!(
            p.state,
            State::Hold,
            "the ongoing jump should bring paws within reach"
        );
    }
}

#[test]
fn cursor_hold_raises_and_retracts_paws_without_one_frame_pose_swaps() {
    use claude_mascot::render::{Renderer, FEET_Y};
    let mut w = world();
    w.cursor = Vec2::new(350., 400.);
    let mut p = Pet::new(206, Skin::Claude, Vec2::new(300., 700.));
    p.state = State::Idle;
    p.auto_reactions = false;
    p.auto_activities = false;
    p.command(Command::Chase, &w);
    let mut r = Renderer::new().unwrap();

    // At this deterministic 50Hz sampling of the 250Hz simulator,
    // inspect the sprite's top edge in world coordinates; the hands
    // lead the contour once the pointer is reached.
    let mut crown = |p: &Pet| {
        let f = r.frame_scaled(p, false, 1.);
        let row = f.pixels.iter().position(|v| v >> 24 > 0).unwrap() / f.width;
        row as f64 - FEET_Y + p.pos.y
    };
    let mut previous = crown(&p);
    let mut caught = false;
    for i in 0..90 {
        if i == 73 {
            p.command(Command::Chase, &w);
        }
        let before = p.state;
        for _ in 0..5 {
            p.update(0.004, &w);
        }
        let y = crown(&p);
        if before == State::Jump && p.state == State::Hold {
            caught = true;
            assert!(
                (y - previous).abs() <= 13.0,
                "hands snapped into place: {previous} -> {y}"
            );
        }
        if i == 73 {
            assert_eq!(p.state, State::Fall);
            assert!(
                (y - previous).abs() <= 9.0,
                "hands snapped down on release: {previous} -> {y}"
            );
        }
        previous = y;
    }
    assert!(caught);
}

#[test]
fn body_drag_does_not_use_a_cursor_grip_pose() {
    use claude_mascot::render::{Renderer, FEET_Y};
    let mut renderer = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(500., 330.));
    p.drag_to(p.pos);
    let top = |pixels: &[u32], width| pixels.iter().position(|v| v >> 24 > 0).unwrap() / width;
    let frame = renderer.frame_scaled(&p, false, 1.);
    assert!(
        top(&frame.pixels, frame.width) as f64 >= FEET_Y - 61.,
        "the user grabs the body, so both paws must stay down rather than grasp overhead"
    );
    let mut w = world();
    w.cursor = Vec2::new(500., 260.);
    let mut hold = Pet::new(1, Skin::Claude, Vec2::new(500., 330.));
    hold.chase = true;
    hold.state = State::Jump;
    hold.update(0.005, &w);
    assert_eq!(hold.state, State::Hold);
    let frame = renderer.frame_scaled(&hold, false, 1.);
    assert!(top(&frame.pixels, frame.width) as f64 <= FEET_Y - 68.);
}

#[test]
fn body_drag_preserves_the_chosen_hit_and_lets_limbs_lag_on_either_side() {
    use claude_mascot::render::{Renderer, FEET_X, FEET_Y};
    let mut r = Renderer::new().unwrap();
    let w = world();
    for scale in [0.75, 1.0, 3.0] {
        for side in [-1., 1.] {
            let pos = Vec2::new(650., 360.);
            let mut p = Pet::new(1, Skin::Claude, pos);
            p.facing = side;
            p.display_scale = scale;
            let mut calm = p.clone();
            // Near the middle: a pet held by its side hangs turned even at rest.
            let hit = Vec2::new(pos.x + side * 8. * scale, pos.y - 45. * scale);
            for n in 0..16 {
                // A real pull that arrives at the place where the other hangs.
                let back = f64::from(15 - n) * 5. * side * scale;
                p.drag_from_pointer(
                    Vec2::new(pos.x - back, pos.y),
                    Vec2::new(hit.x - back, hit.y),
                    Vec2::new(600. * side * scale, 0.),
                );
                calm.drag_from_pointer(pos, hit, Vec2::default());
                p.update(1. / 120., &w);
                calm.update(1. / 120., &w);
            }
            assert!(p.dragging);
            assert_eq!(p.pos, pos, "the grab point cannot pull the root backward");
            assert_eq!(p.vel, Vec2::default(), "visual lag is not throw velocity");
            let left_or_right = |p: &Pet, r: &mut Renderer| {
                let f = r.frame_scaled(p, false, scale);
                let px = (FEET_X * scale + hit.x - pos.x).round() as usize;
                let py = (FEET_Y * scale + hit.y - pos.y).round() as usize;
                assert_ne!(
                    f.pixels[py * f.width + px] >> 24,
                    0,
                    "the clicked body pixel separates"
                );
                // All of the legs: a turned body lifts one pair over the other.
                let y = ((FEET_Y - 13.) * scale).round() as usize;
                let mut total = 0.;
                let mut n = 0;
                for yy in y..f.height {
                    for (xx, col) in f.pixels[yy * f.width..(yy + 1) * f.width]
                        .iter()
                        .enumerate()
                    {
                        if col >> 24 > 0 {
                            total += xx as f64;
                            n += 1;
                        }
                    }
                }
                assert!(n > 0);
                total / n as f64
            };
            let difference = left_or_right(&p, &mut r) - left_or_right(&calm, &mut r);
            assert!(
                difference * side < -3. * scale,
                "feet must trail the pull: {difference} at {scale}"
            );
        }
    }
}

#[test]
fn pointer_drag_appearance_never_produces_a_throw_on_cancel_or_changes_a_real_throw() {
    let w = world();
    let start = Vec2::new(590., 335.);
    let mut p = Pet::new(19, Skin::Claude, start);
    let mut reference = p.clone();
    p.drag_from_pointer(start, Vec2::new(585., 292.), Vec2::new(-1800., 900.));
    reference.drag_to(start);
    p.update(0.03, &w);
    reference.update(0.03, &w);
    let mut cancelled = p.clone();
    cancelled.release(Vec2::default());
    assert_eq!(cancelled.state, State::Fall);
    assert_eq!(cancelled.vel, Vec2::default());
    assert_eq!(cancelled.pos, start);
    let actual_release = Vec2::new(520., -220.);
    p.release_from_pointer(actual_release);
    reference.release_from_pointer(actual_release);
    for _ in 0..14 {
        assert_eq!(p.pos, reference.pos);
        assert_eq!(p.vel, reference.vel);
        assert_eq!(p.state, reference.state);
        p.update(0.01, &w);
        reference.update(0.01, &w);
    }
}

fn right_wrist_y(p: &Pet, r: &mut claude_mascot::render::Renderer) -> f64 {
    use claude_mascot::render::{FEET_X, FEET_Y};
    let f = r.frame_scaled(p, false, 1.);
    let mut y_total = 0.;
    let mut n = 0;
    for y in (FEET_Y as usize - 54)..(FEET_Y as usize - 6) {
        for x in (FEET_X as usize + 30)..(FEET_X as usize + 45) {
            if f.pixels[y * f.width + x] >> 24 > 0 {
                y_total += y as f64;
                n += 1;
            }
        }
    }
    assert!(n > 0);
    y_total / n as f64 + p.pos.y - FEET_Y
}

#[test]
fn body_drag_eases_into_a_throw_on_both_sides_of_the_fall_threshold() {
    let mut renderer = claude_mascot::render::Renderer::new().unwrap();
    let w = world();
    let start = Vec2::new(590., 335.);
    for speed in [0., 80., 81., -81., 200., -200.] {
        let v = Vec2::new(speed, 0.);
        let mut p = Pet::new(19, Skin::Claude, start);
        p.auto_reactions = false;
        let mut reference = p.clone();
        // A long carry already has a nonzero Thrown clock at pointer-up.
        for i in 0..10 {
            let x = start.x + (i as f64 - 9.) * speed * 0.02;
            p.drag_from_pointer(Vec2::new(x, start.y), Vec2::new(x - 5., 303.), v);
            reference.drag_to(Vec2::new(x, start.y));
            p.update(0.02, &w);
            reference.update(0.02, &w);
        }
        let mut wrist = right_wrist_y(&p, &mut renderer);
        p.release_from_pointer(v);
        reference.release_from_pointer(v);
        assert!(!p.dragging);
        assert_eq!(p.vel, v);
        assert_eq!(
            p.state,
            if speed.abs() > 80. {
                State::Thrown
            } else {
                State::Fall
            }
        );
        assert_eq!(right_wrist_y(&p, &mut renderer), wrist);
        for tick in 1..=6 {
            p.update(0.02, &w);
            reference.update(0.02, &w);
            assert_eq!(
                (p.pos, p.vel, p.state, p.state_time),
                (
                    reference.pos,
                    reference.vel,
                    reference.state,
                    reference.state_time
                )
            );
            let next = right_wrist_y(&p, &mut renderer);
            assert!(
                (next - wrist).abs() < 11.,
                "v={speed}, tick={tick}: {wrist} -> {next}"
            );
            wrist = next;
        }
        let pixels = renderer.frame_scaled(&p, false, 1.).pixels.clone();
        assert_eq!(pixels, renderer.frame_scaled(&reference, false, 1.).pixels);
    }
}

#[test]
fn body_drag_releases_physics_immediately_but_does_not_snap_the_draped_paws() {
    use claude_mascot::render::Renderer;
    let mut renderer = Renderer::new().unwrap();
    let w = world();
    let start = Vec2::new(590., 335.);
    let mut p = Pet::new(19, Skin::Claude, start);
    p.auto_reactions = false;
    let mut reference = p.clone();
    for _ in 0..9 {
        p.drag_from_pointer(start, Vec2::new(585., 303.), Vec2::default());
        reference.drag_to(start);
        p.update(0.02, &w);
        reference.update(0.02, &w);
    }
    let before = right_wrist_y(&p, &mut renderer);
    p.release(Vec2::default());
    reference.release(Vec2::default());
    assert!(!p.dragging);
    assert_eq!(p.state, State::Fall);
    assert_eq!(p.pos, start);
    p.update(0.02, &w);
    reference.update(0.02, &w);
    assert!(p.pos.y > start.y);
    assert_eq!(p.pos, reference.pos);
    let after = right_wrist_y(&p, &mut renderer);
    let mut regrabbed = p.clone();
    let mut fresh = reference.clone();
    let new_root = Vec2::new(660., 380.);
    let new_hit = Vec2::new(677., 340.);
    let new_sample = Vec2::new(-900., 350.);
    regrabbed.drag_from_pointer(new_root, new_hit, new_sample);
    fresh.drag_from_pointer(new_root, new_hit, new_sample);
    regrabbed.update(0.02, &w);
    fresh.update(0.02, &w);
    assert_eq!(regrabbed.pos, new_root);
    // The second grab grows out of what was shown, and forgets it soon.
    for _ in 0..10 {
        regrabbed.update(0.02, &w);
        fresh.update(0.02, &w);
    }
    let grabbed = renderer.frame_scaled(&regrabbed, false, 1.).pixels.clone();
    assert_eq!(grabbed, renderer.frame_scaled(&fresh, false, 1.).pixels);
    assert!(
        (after - before).abs() < 11.,
        "hands snapped on release: {before} -> {after}"
    );
    for _ in 0..5 {
        p.update(0.02, &w);
        reference.update(0.02, &w);
    }
    let first = renderer.frame_scaled(&p, false, 1.).pixels.clone();
    assert_eq!(first, renderer.frame_scaled(&reference, false, 1.).pixels);
}

/// A window may be pushed half off the screen. Whoever sits on it stays where
/// it can be seen, and falls when there is no window under it any more.
#[test]
fn a_window_that_leaves_the_screen_does_not_take_its_passenger_along() {
    for state in [State::Sit, State::Sleep, State::Idle] {
        for side in [-1.0, 1.0] {
            let mut w = World {
                cursor: Vec2::new(-5000.0, -5000.0),
                ..World::default()
            };
            let area = w.work_areas[0];
            w.windows = vec![WindowInfo {
                id: 5,
                rect: Rect::new(760.0, 500.0, 400.0, 300.0),
                title: String::new(),
                active: false,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            }];
            let mut p = Pet::new(1, Skin::Claude, Vec2::new(960.0 + side * 150.0, 498.0));
            p.auto_activities = false;
            p.auto_reactions = false;
            p.activity_intensity = 0;
            p.frequencies.wandering = 0;
            p.frequencies.exploration = 0;
            p.state = State::Fall;
            for _ in 0..240 {
                p.update(1.0 / 240.0, &w);
            }
            match state {
                State::Sit => p.command(Command::Sit, &w),
                State::Sleep => p.command(Command::Sleep, &w),
                _ => {}
            }
            let mut fell = false;
            for n in 0..240 * 6 {
                if n % 4 == 0 && n < 240 * 3 {
                    w.windows[0].rect.x += side * 8.0;
                }
                let from = p.pos.x;
                p.update(1.0 / 240.0, &w);
                let place = format!("{state:?} {side} {n}: {:?}", p.pos);
                assert!((area.x..=area.right()).contains(&p.pos.x), "{place}");
                assert!((p.pos.x - from).abs() < 9.0, "{place} from {from}");
                fell |= p.state == State::Fall;
            }
            assert!(fell && p.pos.y == area.bottom(), "{state:?} {side}");
        }
    }
}

fn resting_on(w: &World, at: Vec2, command: Command) -> Pet {
    let mut p = Pet::new(1, Skin::Claude, at);
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.state = State::Fall;
    for _ in 0..240 {
        p.update(1.0 / 240.0, w);
    }
    p.command(command, w);
    p.update(1.0 / 240.0, w);
    p
}

/// The list of windows is sorted by their depth. A click on another window
/// changes the places in it, and nothing under the pet.
#[test]
fn a_sitting_pet_stays_on_its_window_when_another_one_is_clicked() {
    let mut w = world();
    w.windows = vec![
        window(1, Rect::new(100.0, 500.0, 300.0, 150.0)),
        window(2, Rect::new(100.0, 200.0, 300.0, 150.0)),
    ];
    for command in [Command::Sit, Command::Sleep] {
        let mut p = resting_on(&w, Vec2::new(250.0, 198.0), command);
        let (at, state) = (p.pos, p.state);
        assert_eq!(at.y, 200.0);
        for _ in 0..4 {
            w.windows.swap(0, 1);
            for _ in 0..8 {
                p.update(1.0 / 240.0, &w);
                assert_eq!((p.pos, p.state), (at, state));
            }
        }
    }
}

/// A window can be pushed down behind the taskbar. Its passenger stays above.
#[test]
fn a_window_that_sinks_below_the_floor_leaves_its_passenger_there() {
    for command in [Command::Sit, Command::Sleep, Command::Wander] {
        let mut w = world();
        w.windows = vec![window(1, Rect::new(100.0, 640.0, 300.0, 150.0))];
        let mut p = resting_on(&w, Vec2::new(250.0, 638.0), command);
        let state = p.state;
        assert_eq!(p.pos.y, 640.0);
        for n in 0..240 {
            if n % 4 == 0 && n < 80 {
                w.windows[0].rect.y += 5.0;
            }
            let from = p.pos;
            p.update(1.0 / 240.0, &w);
            assert!(
                p.pos.y <= 700.0 && p.pos.y - from.y <= 5.01,
                "{n}: {:?}",
                p.pos
            );
            assert_eq!(p.state, state, "{n}");
        }
        assert_eq!(p.pos.y, 700.0);
    }
}

/// One edge of the window is off the screen: the pet climbs the other one.
#[test]
fn a_climb_never_leads_off_the_screen() {
    for (x, start) in [(-60.0, 40.0), (660.0, 960.0)] {
        let mut w = world();
        w.windows = vec![window(1, Rect::new(x, 200.0, 400.0, 300.0))];
        let mut p = resting_on(&w, Vec2::new(start, 698.0), Command::Climb);
        let mut climbs = false;
        for _ in 0..240 * 12 {
            p.update(1.0 / 240.0, &w);
            assert!(
                (0.0..=1000.0).contains(&p.pos.x),
                "{x}: {:?} {:?}",
                p.state,
                p.pos
            );
            climbs |= p.state == State::Climb;
        }
        assert!(climbs && p.pos.y == 200.0, "{x}: {:?} {:?}", p.state, p.pos);
    }
}

/// Somebody drags the window down on which a pet climbs. It lets go when its
/// feet come to the floor.
#[test]
fn a_climber_is_not_pulled_under_the_floor() {
    let mut w = world();
    w.windows = vec![window(1, Rect::new(300.0, 200.0, 400.0, 480.0))];
    let mut p = resting_on(&w, Vec2::new(240.0, 698.0), Command::Climb);
    while p.state != State::Climb {
        p.update(1.0 / 240.0, &w);
        assert!(p.time < 9.0);
    }
    for _ in 0..240 {
        p.update(1.0 / 240.0, &w);
    }
    assert_eq!(p.state, State::Climb);
    for n in 0..480 {
        if n % 4 == 0 && n < 240 {
            w.windows[0].rect.y += 8.0;
        }
        p.update(1.0 / 240.0, &w);
        assert!(p.pos.y <= 700.0, "{n}: {:?} {:?}", p.state, p.pos);
    }
    assert_eq!(p.pos.y, 700.0);
}

/// Two monitors side by side whose floors differ. On the way to a window on the
/// other one the pet falls or stays, it is never moved at once.
#[test]
fn climb_does_not_teleport_between_monitors_with_different_floors() {
    for (here, there) in [(1040.0, 1400.0), (1400.0, 1040.0)] {
        let mut w = world();
        w.work_areas = vec![
            Rect::new(0.0, 0.0, 1920.0, here),
            Rect::new(1920.0, 0.0, 1920.0, there),
        ];
        w.windows = vec![window(1, Rect::new(2300.0, there - 500.0, 500.0, 500.0))];
        let mut p = resting_on(&w, Vec2::new(1800.0, here - 2.0), Command::Wander);
        p.command(Command::Climb, &w);
        let mut most: f64 = 0.0;
        for _ in 0..240 * 12 {
            let from = p.pos;
            p.update(1.0 / 240.0, &w);
            most = most.max((p.pos.y - from.y).abs());
        }
        assert!(most < 12.0, "{here} {there}: {most} px in one step");
        let floor = if p.pos.x < 1920.0 { here } else { there };
        assert!(p.pos.y <= floor && p.state != State::Fall, "{:?}", p.pos);
    }
}

/// Both sides of a maximized window are off the screen: nobody climbs there.
#[test]
fn climb_leaves_a_window_alone_whose_sides_are_off_the_screen() {
    let mut w = world();
    let area = w.work_areas[0];
    w.windows = vec![window(
        1,
        Rect::new(area.x, area.y + 40.0, area.w, area.h - 40.0),
    )];
    let mut p = resting_on(
        &w,
        Vec2::new(area.x + 60.0, area.bottom() - 2.0),
        Command::Wander,
    );
    p.command(Command::Climb, &w);
    for _ in 0..240 * 4 {
        p.update(1.0 / 240.0, &w);
        assert!(p.state != State::Climb && p.pos.x >= area.x, "{:?}", p.pos);
    }
}
