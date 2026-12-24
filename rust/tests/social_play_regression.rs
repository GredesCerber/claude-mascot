use claude_mascot::{
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialKind, SocialMotion},
    Rect, Vec2, WindowInfo, World,
};

fn world() -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, 1000.0, 700.0)],
        ..World::default()
    }
}

fn pair() -> Vec<Pet> {
    let mut a = Pet::new(1, Skin::Claude, Vec2::new(300.0, 700.0));
    let mut b = Pet::new(2, Skin::Claude, Vec2::new(380.0, 700.0));
    a.state = State::Idle;
    b.state = State::Idle;
    a.auto_activities = false;
    b.auto_activities = false;
    a.auto_reactions = false;
    b.auto_reactions = false;
    vec![a, b]
}

fn step(c: &mut SocialCoordinator, pets: &mut [Pet], w: &World, frames: usize) {
    for _ in 0..frames {
        for p in pets.iter_mut() {
            p.update(1.0 / 240.0, w);
        }
        c.update(1.0 / 240.0, pets.iter_mut(), w);
    }
}

#[test]
fn scaled_tag_runner_stops_running_at_the_desktop_edge_before_the_catch() {
    let w = world();
    for scale in [2.0, 3.0] {
        for mirror in [false, true] {
            let mut pets = pair();
            for (pet, x) in pets.iter_mut().zip([100.0, 450.0]) {
                pet.display_scale = scale;
                pet.pos.x = if mirror { 1000.0 - x } else { x };
            }
            let mut c = SocialCoordinator::new();
            c.request_tag(Some(1));
            step(&mut c, &mut pets, &w, 3 * 240);
            let runner = &pets[1];
            assert_eq!(runner.social.unwrap().kind, SocialKind::Tag);
            let edge = if mirror {
                runner.pos.x
            } else {
                1000.0 - runner.pos.x
            };
            assert!((edge - 24.0 * scale).abs() <= 8.0);
            assert_eq!(
                runner.state,
                State::Social,
                "scale={scale}, mirror={mirror}"
            );
            step(&mut c, &mut pets, &w, 5 * 240);
            assert_eq!(c.stats.completed, 1);
        }
    }
}

#[test]
fn tag_runs_swaps_chaser_and_stays_on_the_shared_runway() {
    let w = world();
    let mut pets = pair();
    let mut c = SocialCoordinator::new();
    c.request_tag(Some(1));
    step(&mut c, &mut pets, &w, 2 * 240);
    assert_eq!(c.stats.started, 1);
    assert_eq!(pets[0].social.unwrap().kind, SocialKind::Tag);
    assert!(pets.iter().all(|p| p.pos.x >= 25.0 && p.pos.x <= 975.0));
    let mut speeds = [false; 2];
    for frame in 0..(8 * 240) {
        for p in pets.iter_mut() {
            p.update(1.0 / 240.0, &w);
        }
        let reorder = frame % 120 == 0;
        if reorder {
            pets.reverse();
        }
        c.update(1.0 / 240.0, pets.iter_mut(), &w);
        if reorder {
            pets.reverse();
        }
        for (i, p) in pets.iter().enumerate() {
            if let Some(SocialMotion::Run { speed, .. }) = p.social_motion {
                if speed >= 180.0 {
                    speeds[i] = true;
                }
            }
            if p.social.is_some() {
                assert!(p.pos.x >= 24.0 && p.pos.x <= 976.0);
                assert!(
                    (p.pos.y - 700.0).abs() < 3.0,
                    "tag must stay grounded id={} state={:?} x={} motion={:?}",
                    p.id,
                    p.state,
                    p.pos.x,
                    p.social_motion
                );
            }
        }
        if pets[0].social.is_some() && pets[1].social.is_some() {
            assert!(
                (pets[0].pos.x - pets[1].pos.x).abs() >= 58.0,
                "tag actors must keep visual clearance"
            );
        }
    }
    assert!(
        speeds.into_iter().all(|seen| seen),
        "both pets should take the runaway role"
    );
    assert_eq!(
        c.stats.completed,
        1,
        "stats={:?} pets={:?}",
        c.stats,
        pets.iter()
            .map(|p| (p.id, p.pos, p.state, p.social, p.social_motion))
            .collect::<Vec<_>>()
    );
    assert!(pets
        .iter()
        .all(|p| p.social.is_none() && p.social_motion.is_none()));
}

#[test]
fn leapfrog_jumps_over_partner_then_swaps_crouch_and_jump_roles() {
    let w = world();
    let mut pets = pair();
    let mut c = SocialCoordinator::new();
    c.request_for(1, Some(SocialKind::Leapfrog));
    c.update(0.0, pets.iter_mut(), &w);
    assert_eq!(pets[0].social.unwrap().kind, SocialKind::Leapfrog);
    assert!(matches!(
        pets[0].social_motion,
        Some(SocialMotion::Leap { owner_id: 2, .. })
    ));
    let mut saw_swap = false;
    for _ in 0..(12 * 240) {
        for p in &mut pets {
            p.update(1.0 / 240.0, &w);
        }
        c.update(1.0 / 240.0, pets.iter_mut(), &w);
        if pets[1]
            .social
            .is_some_and(|s| s.role == claude_mascot::social::SocialRole::Initiator)
        {
            saw_swap = true;
        }
        assert!(pets
            .iter()
            .all(|p| p.pos.x.is_finite() && p.pos.y.is_finite()));
    }
    assert!(saw_swap, "the partner should take a turn jumping");
    assert_eq!(
        c.stats.completed,
        1,
        "stats={:?} pets={:?}",
        c.stats,
        pets.iter()
            .map(|p| (p.id, p.pos, p.state, p.social, p.social_motion))
            .collect::<Vec<_>>()
    );
    assert!(pets
        .iter()
        .all(|p| p.social.is_none() && p.social_motion.is_none()));
    assert!(pets.iter().all(|p| (p.pos.y - 700.0).abs() < 3.0));
}

#[test]
fn tower_uses_a_real_jump_perch_hold_and_gravity_release() {
    let w = world();
    let mut pets = pair();
    pets[1].display_scale = 1.5;
    let original_upper = pets[1].pos;
    let mut c = SocialCoordinator::new();
    c.request_tower(Some(1));
    c.update(0.0, pets.iter_mut(), &w);
    assert_eq!(pets[1].pos, original_upper, "forming must not teleport");
    assert!(matches!(
        pets[1].social_motion,
        Some(SocialMotion::Leap { owner_id: 1, .. })
    ));
    assert!(pets[0].bubble.is_none());
    let on_top = |pet: &Pet| {
        pet.bubble.as_deref().is_some_and(|line| {
            claude_mascot::dialogue::SpeechEvent::TowerTop
                .lines()
                .contains(&line)
        })
    };
    assert!(!on_top(&pets[1]), "it is not up there yet");
    let mut spoke = false;

    let mut saw_perch = false;
    let mut saw_dismount_apex = false;
    let mut saw_clear_dismount = false;
    for frame in 0..(8 * 240) {
        for p in pets.iter_mut() {
            p.update(1.0 / 240.0, &w);
        }
        let reorder = frame % 120 == 0;
        if reorder {
            pets.reverse();
        }
        c.update(1.0 / 240.0, pets.iter_mut(), &w);
        if reorder {
            pets.reverse();
        }
        if matches!(
            pets[1].social_motion,
            Some(SocialMotion::Perch { owner_id: 1, .. })
        ) {
            saw_perch = true;
            assert!((pets[0].pos.y - pets[1].pos.y - 82.5).abs() < 2.0);
        }
        if on_top(&pets[1]) {
            assert!(saw_perch, "it says so before it is there");
            spoke = true;
        }
        if c.stats.completed > 0 && pets[1].pos.y < pets[0].pos.y - 65.0 {
            saw_dismount_apex = true;
        }
        if saw_dismount_apex && pets[1].pos.y >= pets[0].pos.y - 55.0 {
            assert!((pets[1].pos.x - pets[0].pos.x).abs() >= 82.5);
            saw_clear_dismount = true;
        }
        assert!(pets
            .iter()
            .all(|p| p.pos.x.is_finite() && p.pos.y.is_finite()));
    }
    assert!(saw_perch, "upper pet must physically land on the lower pet");
    assert!(spoke, "nothing said at the top");
    assert!(
        saw_clear_dismount,
        "upper pet must hop sideways before descending past the lower pet"
    );
    assert_eq!(c.stats.completed, 1);
    assert!(pets.iter().all(|p| p.social.is_none()));
    assert!(pets.iter().all(|p| p.pos.y >= 0.0 && p.pos.y <= 700.0));
    assert_eq!(
        pets[1].state,
        State::Idle,
        "the upper pet should fall back to support"
    );
}

#[test]
fn tag_and_tower_cancel_on_drag_jump_removal_and_command() {
    let w = world();
    for kind in [SocialKind::Tag, SocialKind::Tower] {
        for action in 0..4 {
            let mut pets = pair();
            let mut c = SocialCoordinator::new();
            c.request(Some(kind));
            c.update(0.0, pets.iter_mut(), &w);
            if action == 0 {
                pets[1].drag_to(Vec2::new(420.0, 500.0));
            } else if action == 1 {
                pets[0].jump();
            } else if action == 2 {
                pets[1].command(Command::Sit, &w);
            }
            if action == 3 {
                c.update(1.0 / 240.0, pets[..1].iter_mut(), &w);
            } else {
                c.update(1.0 / 240.0, pets.iter_mut(), &w);
            }
            let live = if action == 3 { &pets[..1] } else { &pets[..] };
            assert!(
                live.iter().all(|p| p.social.is_none()),
                "{kind:?} action {action}"
            );
            assert_eq!(c.stats.cancelled, 1);
            assert!(
                live.iter().all(|p| p.social_motion.is_none()),
                "{kind:?} action {action}"
            );
        }
    }
}

#[test]
fn tower_uses_a_real_window_ledge_and_cancels_when_it_closes() {
    let mut w = world();
    w.windows.push(WindowInfo {
        id: 44,
        rect: Rect::new(200.0, 300.0, 600.0, 320.0),
        title: "visible platform".into(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    let mut a = Pet::new(11, Skin::Claude, Vec2::new(350.0, 300.0));
    let mut b = Pet::new(12, Skin::Claude, Vec2::new(430.0, 300.0));
    for p in [&mut a, &mut b] {
        p.state = State::Idle;
        p.surface = Some(0);
        p.auto_activities = false;
        p.auto_reactions = false;
        p.update(0.0, &w);
    }
    let mut pets = vec![a, b];
    assert_eq!(pets[0].surface, Some(0));
    let mut c = SocialCoordinator::new();
    c.request_tower(Some(11));
    c.update(0.0, pets.iter_mut(), &w);
    assert_eq!(pets[0].social.unwrap().kind, SocialKind::Tower);
    assert!(matches!(
        pets[1].social_motion,
        Some(SocialMotion::Leap { .. })
    ));

    w.windows.clear();
    step(&mut c, &mut pets, &w, 8);
    assert_eq!(c.stats.cancelled, 1);
    assert!(pets
        .iter()
        .all(|p| p.social.is_none() && p.social_motion.is_none()));
}

#[test]
fn tag_respects_an_offset_window_runway_and_tower_rejects_low_ceiling() {
    let mut w = world();
    w.windows.push(WindowInfo {
        id: 9,
        rect: Rect::new(200.0, 300.0, 320.0, 320.0),
        title: "runway".into(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    let mut pets = vec![
        Pet::new(21, Skin::Claude, Vec2::new(280.0, 300.0)),
        Pet::new(22, Skin::Claude, Vec2::new(350.0, 300.0)),
    ];
    for p in &mut pets {
        p.state = State::Idle;
        p.surface = Some(0);
        p.auto_activities = false;
        p.auto_reactions = false;
        p.update(0.0, &w);
    }
    let mut c = SocialCoordinator::new();
    c.request_tag(Some(21));
    c.update(0.0, pets.iter_mut(), &w);
    let mut bounded_to_runway = true;
    for _ in 0..(8 * 240) {
        for pet in &mut pets {
            pet.update(1.0 / 240.0, &w);
        }
        c.update(1.0 / 240.0, pets.iter_mut(), &w);
        if pets.iter().any(|pet| pet.social.is_some()) {
            bounded_to_runway &= pets
                .iter()
                .all(|pet| pet.pos.x >= 225.0 && pet.pos.x <= 495.0);
        }
    }
    assert_eq!(
        c.stats.started,
        1,
        "pets={:?} stats={:?}",
        pets.iter()
            .map(|p| (p.id, p.pos, p.state))
            .collect::<Vec<_>>(),
        c.stats
    );
    assert_eq!(c.stats.completed, 1);
    assert!(bounded_to_runway);

    w.windows[0].rect.y = 200.0;
    let mut upper = Pet::new(24, Skin::Claude, Vec2::new(430.0, 200.0));
    let mut lower = Pet::new(23, Skin::Claude, Vec2::new(350.0, 200.0));
    for p in [&mut lower, &mut upper] {
        p.display_scale = 1.5;
        p.state = State::Idle;
        p.surface = Some(0);
        p.update(1.0 / 240.0, &w);
    }
    let mut elevated = [lower, upper];
    let mut tower = SocialCoordinator::new();
    tower.request_tower(Some(23));
    tower.update(0.0, elevated.iter_mut(), &w);
    assert_eq!(
        tower.stats.started, 0,
        "scaled tower needs ceiling clearance"
    );
    assert!(elevated.iter().all(|p| p.social.is_none()));
}

#[test]
fn leapfrog_completes_two_to_ten_bouncy_jumps_and_can_turn_at_a_ledge() {
    for (second_id, expected_jumps) in [(8, 2), (9, 10)] {
        for narrow in [false, true] {
            let mut w = world();
            let mut pets = pair();
            pets[1].id = second_id;
            if narrow {
                w.work_areas[0].w = 450.0;
                pets[0].pos.x = 150.0;
                pets[1].pos.x = 250.0;
            }
            let mut coordinator = SocialCoordinator::new();
            coordinator.request_for(1, Some(SocialKind::Leapfrog));
            coordinator.update(0.0, pets.iter_mut(), &w);
            let mut launches = 0;
            let mut jumping = [false; 2];
            assert!(pets[0]
                .social
                .is_some_and(|s| s.kind == SocialKind::Leapfrog));
            for _ in 0..7200 {
                for (i, p) in pets.iter_mut().enumerate() {
                    p.update(1.0 / 240.0, &w);
                    let now = p.state == State::Jump;
                    if now && !jumping[i] {
                        launches += 1;
                    }
                    jumping[i] = now;
                    assert!(p.pos.x >= 24.0 && p.pos.x <= w.work_areas[0].right() - 24.0);
                }
                if (pets[0].pos.x - pets[1].pos.x).abs() < 35.0 {
                    assert!(
                        (pets[0].pos.y - pets[1].pos.y).abs() > 40.0,
                        "jump must clear the crouching friend"
                    );
                }
                coordinator.update(1.0 / 240.0, pets.iter_mut(), &w);
                if coordinator.stats.completed > 0 {
                    break;
                }
            }
            assert_eq!(
                launches,
                expected_jumps,
                "narrow={narrow} stats={:?} pets={:?}",
                coordinator.stats,
                pets.iter()
                    .map(|p| (p.id, p.state, p.pos, p.social, p.social_motion))
                    .collect::<Vec<_>>()
            );
            assert_eq!(coordinator.stats.completed, 1);
            assert_eq!(coordinator.stats.cancelled, 0);
            assert!(pets.iter().all(|p| p.social.is_none()));
        }
    }
}

#[test]
fn failed_manual_invitation_explains_busy_friends_once() {
    let w = world();
    let mut pets = pair();
    pets[1].dragging = true;
    let mut c = SocialCoordinator::new();
    c.request_for(1, Some(SocialKind::Tag));
    for _ in 0..61 {
        c.update(0.05, pets.iter_mut(), &w);
    }
    let bubble = pets[0]
        .bubble
        .as_deref()
        .expect("failed invitation should be explained");
    assert!(claude_mascot::dialogue::SpeechEvent::SocialBusy
        .lines()
        .contains(&bubble));
    assert_eq!(c.stats.started, 0);
    pets[0].bubble = None;
    for _ in 0..61 {
        c.update(0.05, pets.iter_mut(), &w);
    }
    assert!(
        pets[0].bubble.is_none(),
        "one request must not repeat its refusal"
    );
}

#[test]
fn zero_social_frequency_preserves_manual_requests() {
    let w = world();
    let mut pets = pair();
    pets[1].pos.x = 410.0;
    let mut c = SocialCoordinator::new();
    c.frequency = 0;
    // Hold both pets in greeting range so the frequency setting is the only
    // reason they don't interact during the first thirty seconds.
    for _ in 0..600 {
        c.update(0.05, pets.iter_mut(), &w);
    }
    assert_eq!(c.stats.started, 0);
    c.request_for(1, Some(SocialKind::Greeting));
    c.update(0.0, pets.iter_mut(), &w);
    assert_eq!(c.stats.started, 1);
}

#[test]
fn busy_selected_pet_does_not_start_a_tower_without_him() {
    let w = world();
    let mut pets = pair();
    let mut third = Pet::new(3, Skin::Claude, Vec2::new(460.0, 700.0));
    third.state = State::Idle;
    pets.push(third);
    pets[0].state = State::Sleep;
    let mut c = SocialCoordinator::new();
    c.request_tower(Some(1));
    c.update(0.0, pets.iter_mut(), &w);
    assert_eq!(c.stats.started, 0);
    assert!(pets.iter().all(|p| p.social.is_none()));
}

#[test]
fn cancelled_leapfrog_releases_the_crouching_jumper() {
    let w = world();
    let mut pets = pair();
    let mut c = SocialCoordinator::new();
    c.request_for(1, Some(SocialKind::Leapfrog));
    c.update(0., pets.iter_mut(), &w);
    assert!(pets.iter().any(|p| p.state == State::Crouch));
    c.enabled = false;
    c.update(1. / 240., pets.iter_mut(), &w);
    assert!(pets
        .iter()
        .all(|p| p.social.is_none() && p.social_motion.is_none()));
    assert!(pets.iter().all(|p| p.state != State::Crouch));
}

#[test]
fn resized_leapfrog_cancels_its_old_arc_during_crouch_and_flight() {
    for airborne in [false, true] {
        for changed in 0..2 {
            for scale in [0.75, 3.0] {
                let w = world();
                let mut pets = pair();
                let mut c = SocialCoordinator::new();
                c.frequency = 0;
                c.request_for(1, Some(SocialKind::Leapfrog));
                c.update(0.0, pets.iter_mut(), &w);
                if airborne {
                    for _ in 0..240 {
                        step(&mut c, &mut pets, &w, 1);
                        if pets[0].state == State::Jump && pets[0].pos.y < 650.0 {
                            break;
                        }
                    }
                    assert_eq!(pets[0].state, State::Jump);
                }
                pets[changed].display_scale = scale;
                let positions: Vec<_> = pets.iter().map(|p| p.pos).collect();
                c.update(1.0 / 240.0, pets.iter_mut(), &w);
                assert_eq!(
                    c.stats.cancelled, 1,
                    "airborne={airborne} changed={changed} scale={scale}"
                );
                for (p, pos) in pets.iter().zip(positions) {
                    assert_eq!(p.pos, pos);
                    assert!(p.social.is_none() && p.social_motion.is_none());
                    assert_ne!(p.state, State::Crouch);
                }
                step(&mut c, &mut pets, &w, 5 * 240);
                assert!(pets
                    .iter()
                    .all(|p| (p.pos.y - 700.0).abs() < 3.0 && p.state != State::Crouch));
                assert_eq!(c.stats.completed, 0);
            }
        }
    }
}

#[test]
fn tower_and_leapfrog_cancel_when_the_stationary_friend_loses_support() {
    for kind in [SocialKind::Tower, SocialKind::Leapfrog] {
        let w = world();
        let mut pets = pair();
        let mut c = SocialCoordinator::new();
        c.request_for(1, Some(kind));
        c.update(0.0, pets.iter_mut(), &w);
        let stationary = if kind == SocialKind::Tower { 0 } else { 1 };
        // A displacement can leave the old ledge present while the friend is falling.
        pets[stationary].pos.y -= 80.0;
        pets[stationary].state = State::Fall;
        c.update(1.0 / 240.0, pets.iter_mut(), &w);
        assert_eq!(c.stats.cancelled, 1, "{kind:?}");
        assert!(pets
            .iter()
            .all(|p| p.social.is_none() && p.social_motion.is_none()));
        assert_ne!(pets[0].state, State::Crouch);
        assert_eq!(pets[stationary].state, State::Fall);
    }
}
