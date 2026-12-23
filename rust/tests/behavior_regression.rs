use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorReason, BehaviorSettings},
    engine::{Pet, Skin, State},
    Rect, Vec2, WindowInfo, World,
};

fn pet(id: u64, x: f64, y: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, y));
    p.state = State::Idle;
    p
}

#[test]
fn crowded_pets_are_smoothly_spaced_and_ids_survive_reordering() {
    let world = World::default();
    let mut a = pet(1, 500.0, 1040.0);
    let mut b = pet(2, 510.0, 1040.0);
    let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..300 {
        a.update(0.05, &world);
        b.update(0.05, &world);
        c.update(0.05, [&mut b, &mut a], &world);
    }
    assert!((a.pos.x - b.pos.x).abs() >= 100.0);
    assert!(c.events().all(|e| e.pet_id == 1 || e.pet_id == 2));
}

#[test]
fn settled_neighbors_resume_their_own_plans_on_an_empty_desktop() {
    let world = World::default();
    let mut pets = [pet(1, 500., 1040.), pet(2, 510., 1040.)];
    for p in &mut pets {
        p.auto_activities = false;
        p.auto_reactions = false;
        p.activity_intensity = 0;
    }
    let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..120 {
        for p in &mut pets {
            p.update(0.05, &world);
        }
        c.update(0.05, &mut pets, &world);
    }
    assert!((pets[0].pos.x - pets[1].pos.x).abs() > 125.);
    assert!(pets.iter().all(|p| p.state == State::Idle));
    assert!(!c.events().any(|e| e.reason == BehaviorReason::Crowded));
    let mut resumed = [false; 2];
    for _ in 0..1200 {
        for (i, p) in pets.iter_mut().enumerate() {
            p.activity_intensity = 70;
            p.update(0.05, &world);
            resumed[i] |= matches!(p.state, State::Walk | State::Run | State::Jump | State::Sit);
        }
        c.update(0.05, &mut pets, &world);
    }
    assert_eq!(resumed, [true, true]);
}

#[test]
fn neighbors_exchange_staggered_glances_without_interrupting_idle() {
    let world = World::default();
    let mut pets = [
        pet(1, 500., 1040.),
        pet(2, 680., 1040.),
        pet(3, 925., 1040.),
    ];
    let mut first = [None; 3];
    let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
    for frame in 0..45 {
        for p in &mut pets {
            p.activity_intensity = 0;
            p.update(0.05, &world);
        }
        c.update(0.05, pets.iter_mut().rev(), &world);
        for (i, p) in pets.iter().enumerate() {
            assert_eq!(p.state, State::Idle);
            if let Some(point) = p.attention_target {
                assert_eq!(point, Vec2::new([680., 500., 680.][i], 1000.));
                first[i].get_or_insert(frame);
            }
        }
    }
    assert!(first.iter().all(Option::is_some));
    assert_ne!(first[0], first[1]);
    assert_ne!(first[1], first[2]);
    assert!(pets.iter().all(|p| p.attention_target.is_none()));
}

#[test]
fn manual_and_different_level_pets_are_untouched() {
    let world = World::default();
    let mut a = pet(1, 500.0, 1040.0);
    let mut baseline = pet(1, 500.0, 1040.0);
    let mut b = pet(2, 505.0, 700.0);
    b.state = State::Sleep;
    let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..20 {
        a.update(0.05, &world);
        baseline.update(0.05, &world);
        c.update(0.05, [&mut a, &mut b], &world);
    }
    assert_eq!(a.pos.x, baseline.pos.x);
    assert_eq!(b.state, State::Sleep);
    assert!(!c.events().any(|e| e.reason == BehaviorReason::Crowded));
}

#[test]
fn scale_changes_edge_gap_and_context_tracks_world_snapshot() {
    let world = World::default();
    let mut a = pet(1, 500.0, 1040.0);
    let mut b = pet(2, 520.0, 1040.0);
    a.display_scale = 2.0;
    let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..200 {
        a.update(0.05, &world);
        b.update(0.05, &world);
        c.update(0.05, [&mut a, &mut b], &world);
    }
    assert!((a.pos.x - b.pos.x).abs() >= 160.0);
}

#[test]
fn eight_pet_simulation_stays_finite_for_ten_minutes() {
    let world = World::default();
    let mut pets: Vec<Pet> = (0..8)
        .map(|i| pet(i + 1, 300.0 + i as f64 * 15.0, 1040.0))
        .collect();
    let mut coordinator = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..12_000 {
        for p in &mut pets {
            p.update(0.05, &world);
        }
        coordinator.update(0.05, pets.iter_mut(), &world);
    }
    assert!(pets.iter().all(|p| p.pos.x.is_finite()
        && p.pos.y.is_finite()
        && p.vel.x.is_finite()
        && p.vel.y.is_finite()));
}

#[test]
fn active_explorer_causes_a_nonmoving_lookaround() {
    let mut world = World::default();
    world.windows.push(WindowInfo {
        id: 7,
        rect: Rect::new(500.0, 600.0, 200.0, 300.0),
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: true,
        is_desktop_icon: false,
    });
    let mut p = pet(1, 500.0, 1040.0);
    let mut coordinator = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..8 {
        p.update(0.05, &world);
        coordinator.update(0.05, [&mut p], &world);
        if p.state == State::LookAround {
            break;
        }
    }
    assert_eq!(p.state, State::LookAround);
    assert!(coordinator
        .events()
        .any(|e| e.reason == BehaviorReason::ExplorerNearby));
}

#[test]
fn uncoordinated_walk_is_not_stopped() {
    let world = World::default();
    let mut p = pet(11, 600.0, 1040.0);
    let mut baseline = pet(11, 600.0, 1040.0);
    p.state = State::Walk;
    baseline.state = State::Walk;
    p.facing = 1.0;
    baseline.facing = 1.0;
    let mut coordinator = BehaviorCoordinator::new(BehaviorSettings::default());
    for _ in 0..30 {
        p.update(0.05, &world);
        baseline.update(0.05, &world);
        coordinator.update(0.05, [&mut p], &world);
    }
    assert!((p.pos.x - baseline.pos.x).abs() < 1.0);
}

#[test]
fn walking_toward_friend_hops_over_and_lands_on_far_side() {
    let world = World::default();
    let mut walker = pet(1, 400.0, 1040.0);
    walker.state = State::Walk;
    walker.facing = 1.0;
    let friend = pet(2, 505.0, 1040.0);
    let mut friend = friend;
    let mut coordinator = BehaviorCoordinator::new(BehaviorSettings::default());
    coordinator.update(0.05, [&mut walker, &mut friend], &world);
    assert_eq!(walker.state, State::Jump);
    assert!(walker.vel.y < 0.0 && walker.vel.x > 0.0);
    let friend_x = friend.pos.x;
    let friend_head = friend.pos.y - 55.0;
    let mut crossed_above = false;
    for _ in 0..60 {
        walker.update(1.0 / 60.0, &world);
        friend.update(1.0 / 60.0, &world);
        if walker.pos.x > friend_x - 35.0
            && walker.pos.x < friend_x + 35.0
            && walker.pos.y < friend_head
        {
            crossed_above = true;
        }
        coordinator.update(1.0 / 60.0, [&mut walker, &mut friend], &world);
    }
    assert!(crossed_above);
    assert!(walker.pos.x > friend_x + 35.0);
    assert!(walker.pos.x.is_finite() && walker.pos.y.is_finite() && walker.vel.y.is_finite());
}

fn ledge_walkers(width: f64) -> (World, [Pet; 2], BehaviorCoordinator) {
    let mut w = World::default();
    w.windows.push(WindowInfo {
        id: 8,
        rect: Rect::new(300., 600., width, 300.),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    let mut walkers = [pet(7, 400., 600.), pet(12, 520., 600.)];
    for (p, dir) in walkers.iter_mut().zip([1., -1.]) {
        p.surface = Some(0);
        p.auto_activities = false;
        p.auto_reactions = false;
        p.update(0., &w);
        p.state = State::Walk;
        p.facing = dir;
    }
    (
        w,
        walkers,
        BehaviorCoordinator::new(BehaviorSettings::default()),
    )
}

#[test]
fn courtesy_on_ledge_uses_id_then_resumes_walk_without_a_second_jump() {
    use claude_mascot::{behavior::BehaviorIntent, contacts::ContactCoordinator};
    for reversed in [true, false] {
        let (w, mut pets, mut b) = ledge_walkers(650.);
        let mut contacts = ContactCoordinator::new();
        if reversed {
            pets.reverse();
        }
        b.update(0.01, pets.iter_mut(), &w);
        pets.sort_by_key(|p| p.id);
        assert_eq!(pets[0].state, State::Jump);
        assert_eq!(
            b.last_intent(12),
            Some((BehaviorReason::CrossingPath, BehaviorIntent::Hold))
        );
        assert!(pets[1].attention_target.unwrap().y < 500.);
        for step in 1..=55 {
            for p in &mut pets {
                p.update(0.01, &w);
            }
            contacts.update(0.01, pets.iter_mut(), &w);
            b.update(0.01, pets.iter_mut(), &w);
            if step <= 32 {
                assert_eq!(pets[1].pos.x, 520.);
            }
            assert_eq!(pets[1].pos.y, 600.);
        }
        assert!(pets[1].pos.x < 515.);
        assert!(pets[1].attention_target.is_none());
        assert_eq!(contacts.strong_impacts, 0);
    }
}

#[test]
fn courtesy_needs_safe_launch_and_never_restores_a_cancelled_walk() {
    use claude_mascot::engine::Command;
    let (w, mut pets, mut b) = ledge_walkers(285.);
    b.update(0.05, pets.iter_mut(), &w);
    assert!(pets
        .iter()
        .all(|p| p.attention_target.is_none() && p.state != State::Jump));
    let (w, mut pets, mut b) = ledge_walkers(650.);
    b.update(0.05, pets.iter_mut(), &w);
    pets[1].command(Command::Sit, &w);
    for _ in 0..14 {
        pets[1].update(0.05, &w);
        b.update(0.05, [&mut pets[1]], &w);
    }
    assert_eq!(pets[1].state, State::Sit);
    assert_eq!(pets[1].pos.x, 520.);
}

/// In the middle between two friends there is no better place. A pet there
/// must not start a step to either side again and again.
#[test]
fn a_pet_between_two_friends_does_not_fidget() {
    let world = World::default();
    for off in [0.0, 1.0, 4.0, 8.0, 15.0] {
        let mut pets = [
            pet(1, 860.0, 1040.0),
            pet(2, 960.0 + off, 1040.0),
            pet(3, 1060.0, 1040.0),
        ];
        for p in &mut pets {
            p.auto_activities = false;
            p.auto_reactions = false;
            p.activity_intensity = 0;
        }
        // The outer ones are busy and do not give way.
        for i in [0, 2] {
            pets[i].command(claude_mascot::engine::Command::Sit, &world);
        }
        let mut c = BehaviorCoordinator::new(BehaviorSettings::default());
        let mut changes = 0;
        for _ in 0..240 * 6 {
            let state = pets[1].state;
            for p in &mut pets {
                p.update(1.0 / 240.0, &world);
            }
            c.update(1.0 / 240.0, pets.iter_mut(), &world);
            changes += usize::from(pets[1].state != state);
        }
        assert!(changes <= 4, "{off}: {changes} changes of state");
    }
}
