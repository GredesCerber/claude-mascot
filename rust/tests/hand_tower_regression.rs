//! Towers that the user builds with the mouse.
use claude_mascot::{
    activities::ActivityId,
    dialogue::SpeechEvent,
    engine::{Command, Pet, State},
    social::SocialKind,
    Vec2,
};
mod desk;
use desk::{is, Desk, FLOOR, STEP};

#[test]
fn a_pet_put_on_a_friend_stays_there() {
    for scale in [0.75, 1.0, 1.5, 2.0] {
        let mut desk = Desk::new(2, scale);
        desk.run(0.5);
        desk.put(1, 0);
        assert!(desk.stands_on(1, 0), "size {scale}");
        desk.run(20.0);
        assert!(desk.stands_on(1, 0), "size {scale}: not for long");
    }
}

#[test]
fn let_go_a_little_beside_above_or_below_the_head_is_on_it_too() {
    for (x, y) in [
        (-30.0, 0.0),
        (30.0, -20.0),
        (0.0, -90.0),
        (-10.0, 25.0),
        (12.0, 10.0),
    ] {
        let mut desk = Desk::new(2, 1.5);
        desk.run(0.5);
        desk.settle(0);
        let head = desk.pets[0].pos;
        desk.carry(1, Vec2::new(head.x, head.y - 300.0));
        desk.settle(0);
        let head = desk.pets[0].pos;
        let to = Vec2::new(head.x + x * 1.5, head.y + (y - 55.0) * 1.5);
        desk.carry(1, to);
        desk.let_go(1);
        let mut last = desk.pets[1].pos;
        let mut stood = desk.pets[0].pos.x;
        for _ in 0..240 {
            desk.step();
            let at = desk.pets[1].pos;
            assert!(
                (at.x - last.x).abs() < 6.0 && (at.y - last.y).abs() < 9.0,
                "a jump"
            );
            last = at;
            let x = desk.pets[0].pos.x;
            let state = desk.pets[0].state;
            let far = (x - stood).abs();
            assert!(far < 0.8, "{state:?} shoved by {far} from {x}, {to:?}");
            stood = x;
        }
        // Put on askew it stands a little askew.
        let beside = (desk.pets[1].pos.x - desk.pets[0].pos.x) / 1.5;
        assert!(beside * x >= 0.0 && beside.abs() <= 15.0, "{x}: {beside}");
        desk.pets[1].pos.x = desk.pets[0].pos.x;
        assert!(desk.stands_on(1, 0), "let go at {x}, {y}");
    }
}

#[test]
fn beside_a_friend_or_thrown_is_not_on_it() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let head = desk.pets[0].pos;
    desk.carry(1, Vec2::new(head.x + 110.0, head.y - 90.0));
    desk.let_go(1);
    desk.run(1.5);
    assert!(desk.pets.iter().all(|pet| pet.social.is_none()));
    assert!((desk.pets[1].pos.y - FLOOR).abs() < 1.0);

    desk.carry(1, Vec2::new(head.x - 200.0, head.y - 200.0));
    desk.pets[1].release_from_pointer(Vec2::new(900.0, -300.0));
    desk.run(3.0);
    assert!(desk.pets.iter().all(|pet| pet.social.is_none()));
    assert!(desk.pets.iter().all(|pet| (pet.pos.y - FLOOR).abs() < 1.0));
}

#[test]
fn a_tower_of_all_pets_is_built_one_by_one() {
    let mut desk = Desk::new(6, 1.0);
    desk.run(0.5);
    let mut said = Vec::new();
    for upper in 1..6 {
        desk.put(upper, upper - 1);
        for k in 1..=upper {
            assert!(desk.stands_on(k, k - 1), "{k} of {upper}");
        }
        said.push(
            desk.pets
                .iter()
                .filter_map(|p| p.bubble.clone())
                .collect::<Vec<_>>(),
        );
    }
    let has = |lines: &Vec<String>, event: SpeechEvent| {
        lines
            .iter()
            .any(|line| event.lines().contains(&line.as_str()))
    };
    assert!(has(&said[0], SpeechEvent::TowerTop), "{said:?}");
    assert!(has(&said[2], SpeechEvent::TowerHigh), "{said:?}");
    assert!(has(&said[4], SpeechEvent::TowerAll), "{said:?}");
    assert!(desk.pets.iter().all(|pet| pet.hearts > 0.0), "a feast");
}

/// The user's words: two towers and more at once cannot be built.
#[test]
fn several_towers_stand_at_the_same_time() {
    let mut desk = Desk::new(8, 1.0);
    desk.run(0.5);
    for base in [0, 2, 4, 6] {
        desk.put(base + 1, base);
        // The ones before wait while the user builds on.
        desk.run(20.0);
        for lower in (0..=base).step_by(2) {
            assert!(desk.stands_on(lower + 1, lower), "{lower} after {base}");
        }
    }
    // One goes from the top of a tower to that of another one.
    desk.put(7, 1);
    assert!(desk.stands_on(7, 1) && desk.stands_on(1, 0));
    assert!(desk.stands_on(3, 2) && desk.stands_on(5, 4));
    assert!(desk.pets[6].social.is_none());
    // One without its base falls, and the others do not care.
    let base = desk.pets[4].pos;
    desk.carry(4, Vec2::new(base.x, 300.0));
    desk.run(0.2);
    assert!(desk.pets[5].social.is_none());
    assert!(desk.stands_on(7, 1) && desk.stands_on(1, 0) && desk.stands_on(3, 2));
    desk.let_go(4);
    // In the end all of them are down again.
    desk.run(60.0);
    for pet in &desk.pets {
        assert!((pet.pos.y - FLOOR).abs() < 1.0, "{:?}", pet.state);
        assert!(pet.social.is_none());
    }
}

/// Two towers in sight of each other compare: the higher one says so, and the
/// lower one answers.
#[test]
fn towers_side_by_side_compare_their_height() {
    let said = |desk: &mut Desk, seconds: f64| {
        let mut said: Vec<(usize, SpeechEvent)> = Vec::new();
        for _ in 0..(seconds / STEP) as usize {
            desk.step();
            for (i, pet) in desk.pets.iter().enumerate() {
                for event in [
                    SpeechEvent::TowerWins,
                    SpeechEvent::TowerLoses,
                    SpeechEvent::TowerEven,
                ] {
                    if is(pet, event) && !said.contains(&(i, event)) {
                        said.push((i, event));
                    }
                }
            }
        }
        said
    };
    let mut desk = Desk::new(5, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    assert_eq!(said(&mut desk, 12.0), [], "nobody else is there");
    desk.put(3, 2);
    let even = SpeechEvent::TowerEven;
    let mut both = said(&mut desk, 12.0);
    both.sort_by_key(|who| who.0);
    assert_eq!(both, [(1, even), (3, even)]);
    desk.put(4, 3);
    assert_eq!(
        said(&mut desk, 12.0),
        [(4, SpeechEvent::TowerWins), (1, SpeechEvent::TowerLoses)]
    );
    // And that was it.
    assert_eq!(said(&mut desk, 12.0), []);
}

/// A throw into the first of a row takes the next ones along, but not one that
/// is far away or on the other side.
#[test]
fn towers_in_a_row_fall_like_dominoes() {
    let mut desk = Desk::new(8, 1.0);
    for (pet, x) in desk
        .pets
        .iter_mut()
        .zip([900.0, 1040.0, 1180.0, 1800.0, 200.0, 280.0, 360.0, 440.0])
    {
        pet.pos.x = x;
        pet.frequencies.wandering = 0;
        pet.frequencies.exploration = 0;
    }
    desk.run(0.5);
    for (upper, lower) in [(4, 0), (5, 1), (6, 2)] {
        desk.put(upper, lower);
    }
    let x = desk.pets[0].pos.x;
    desk.carry(7, Vec2::new(x - 480.0, FLOOR - 130.0));
    desk.pets[7].release_from_pointer(Vec2::new(1500.0, -100.0));
    let mut fell = [None; 3];
    let mut called = false;
    for n in 0..(3.0 / STEP) as usize {
        desk.step();
        called |= is(&desk.pets[7], SpeechEvent::Domino);
        for (k, fell) in fell.iter_mut().enumerate() {
            if fell.is_none() && desk.pets[4 + k].social.is_none() {
                *fell = Some(n);
            }
        }
    }
    let all: Vec<_> = desk.pets.iter().map(|p| (p.state, p.pos)).collect();
    assert!(called, "{fell:?} {x} {all:?}");
    let [Some(a), Some(b), Some(c)] = fell else {
        panic!("{fell:?}");
    };
    assert!(a < b && b < c, "{fell:?}");
    desk.run(6.0);
    for pet in &desk.pets {
        assert!((pet.pos.y - FLOOR).abs() < 1.0, "{:?}", pet.state);
    }
}

/// Side by side: one comes down, by itself or because it lost its base, and the
/// next one stands on.
#[test]
fn a_tower_that_ends_leaves_its_neighbour_alone() {
    for falls in [false, true] {
        for (place, near) in [(960.0, 110.0), (960.0, 160.0), (1500.0, 130.0)] {
            let mut desk = Desk::new(6, 1.0);
            for (i, pet) in desk.pets.iter_mut().enumerate() {
                pet.pos.x = match i {
                    0 => place,
                    3 => place + near,
                    _ => 200.0 + 100.0 * i as f64,
                };
            }
            desk.run(0.5);
            for (upper, lower) in [(1, 0), (2, 1), (4, 3), (5, 4)] {
                desk.put(upper, lower);
            }
            let beside = |desk: &Desk| desk.stands_on(4, 3) && desk.stands_on(5, 4);
            assert!(desk.stands_on(2, 1) && desk.stands_on(1, 0) && beside(&desk));
            if falls {
                let base = desk.pets[0].pos;
                desk.carry(0, Vec2::new(base.x - 60.0, base.y - 20.0));
                desk.let_go(0);
                for n in 0..(3.0 / STEP) as usize {
                    desk.step();
                    let all: Vec<_> = desk.pets.iter().map(|p| (p.state, p.pos)).collect();
                    assert!(beside(&desk), "{place} {near} {n}: taken along {all:?}");
                }
            } else {
                // The first one gets tired a little earlier.
                let mut down = false;
                for _ in 0..(60.0 / STEP) as usize {
                    desk.step();
                    assert!(beside(&desk), "{place} {near}: it was taken along");
                    down = desk.pets[..3].iter().all(|p| p.social.is_none());
                    if down {
                        break;
                    }
                }
                assert!(down);
            }
            // Somebody may still leap into it on the way over a friend: then it
            // waits anew. In the end all are down.
            let mut down = [false; 6];
            for _ in 0..(130.0 / STEP) as usize {
                desk.step();
                for (pet, down) in desk.pets.iter().zip(&mut down) {
                    *down = (pet.pos.y - FLOOR).abs() < 1.0 && pet.social.is_none();
                }
                if down == [true; 6] {
                    break;
                }
            }
            assert_eq!(down, [true; 6], "{falls} {place} {near}");
        }
    }
}

/// Also when the pets build it: the user asks for one while another stands.
#[test]
fn a_tower_can_be_asked_for_beside_another_one() {
    let mut desk = Desk::new(5, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.social.request_tower(Some(3));
    let mut both = false;
    for _ in 0..(12.0 / STEP) as usize {
        desk.step();
        let up = (2..5).filter(|&i| desk.pets[i].pos.y < FLOOR - 50.0);
        both |= up.count() == 2 && desk.stands_on(1, 0);
    }
    assert!(both, "no second tower");
    assert!(desk.stands_on(1, 0));
}

#[test]
fn taking_one_out_of_the_middle_lowers_the_rest() {
    let mut desk = Desk::new(5, 1.0);
    desk.run(0.5);
    for upper in 1..5 {
        desk.put(upper, upper - 1);
    }
    desk.carry(2, Vec2::new(1500.0, 500.0));
    desk.run(0.5);
    let places: Vec<_> = desk.pets.iter().map(|p| (p.state, p.pos)).collect();
    assert!(
        desk.stands_on(1, 0) && desk.stands_on(3, 1) && desk.stands_on(4, 3),
        "{places:?}"
    );
    assert!(desk.pets[2].dragging && desk.pets[2].social.is_none());
    desk.let_go(2);
    desk.run(2.0);
    assert!((desk.pets[2].pos.y - FLOOR).abs() < 1.0);
    // And on top again.
    desk.put(2, 4);
    assert!(desk.stands_on(2, 4) && desk.stands_on(1, 0));
}

#[test]
fn without_its_base_a_tower_falls() {
    let mut desk = Desk::new(4, 1.0);
    desk.run(0.5);
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    desk.carry(0, Vec2::new(1500.0, 500.0));
    desk.run(4.0);
    for pet in &desk.pets[1..] {
        assert!(pet.social.is_none());
        assert!((pet.pos.y - FLOOR).abs() < 1.0, "{:?} in the air", pet.pos);
    }
}

#[test]
fn a_tower_of_two_ends_when_one_is_taken() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.carry(1, Vec2::new(1200.0, 500.0));
    assert!(desk.pets[0].social.is_none());
    assert_ne!(desk.pets[0].state, State::Social);
}

#[test]
fn a_click_pets_a_member_and_leaves_the_tower_alone() {
    let mut desk = Desk::new(3, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.put(2, 1);
    for who in 0..3 {
        desk.pets[who].pet();
        assert!(desk.pets[who].hearts > 0.0);
        desk.run(1.0);
        assert!(desk.stands_on(1, 0) && desk.stands_on(2, 1), "after {who}");
    }
}

#[test]
fn a_member_that_gets_a_command_leaves_and_the_rest_stays() {
    let mut desk = Desk::new(4, 1.0);
    desk.run(0.5);
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    let world = desk.world.clone();
    desk.pets[1].command(Command::Sit, &world);
    desk.run(3.0);
    assert!(desk.stands_on(2, 0) && desk.stands_on(3, 2));
    assert!((desk.pets[1].pos.y - FLOOR).abs() < 1.0);
    assert!(desk.pets[1].social.is_none());
}

#[test]
fn a_sleeper_and_a_player_can_carry_too() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let world = desk.world.clone();
    desk.pets[0].command(Command::Sleep, &world);
    desk.run(2.0);
    assert_eq!(desk.pets[0].state, State::Sleep);
    desk.put(1, 0);
    assert!(desk.stands_on(1, 0));
    let line = desk.pets[1].bubble.clone().unwrap();
    assert!(
        SpeechEvent::SatOn.lines().contains(&line.as_str()),
        "{line}"
    );

    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let scene = ActivityId::from_slug("lab-science-testing").unwrap();
    desk.pets[0].command(Command::Activity(scene), &world);
    desk.run(0.5);
    assert_eq!(desk.pets[0].state, State::Activity);
    desk.put(1, 0);
    assert!(desk.stands_on(1, 0));
    assert!(desk.pets[0].activity.is_none());
}

#[test]
fn a_walker_waits_for_the_friend_over_its_head() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    desk.pets[0].state = State::Walk;
    desk.pets[0].facing = 1.0;
    desk.pets[0].state_time = 0.0;
    let at = desk.pets[0].pos;
    for _ in 0..240 {
        let over = desk.pets[0].pos;
        desk.pets[1].drag_to(Vec2::new(over.x, over.y - 120.0));
        desk.step();
    }
    let walked = (desk.pets[0].pos.x - at.x).abs();
    assert!(walked < 25.0, "it has walked {walked} px away");
}

#[test]
fn a_tower_gets_tired_and_comes_down_by_itself() {
    let mut desk = Desk::new(3, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.put(2, 1);
    desk.run(40.0);
    assert!(desk.stands_on(1, 0) && desk.stands_on(2, 1));
    let mut tired = false;
    for _ in 0..(20.0 / STEP) as usize {
        desk.step();
        tired |= is(&desk.pets[2], SpeechEvent::TowerTired);
    }
    assert!(tired);
    for pet in &desk.pets {
        assert!(pet.social.is_none());
        assert!((pet.pos.y - FLOOR).abs() < 1.0);
    }
}

#[test]
fn too_low_a_ceiling_is_said_and_nobody_hangs_in_it() {
    let mut desk = Desk::new(4, 2.0);
    desk.world.work_areas[0].y = FLOOR - 360.0;
    desk.world.work_areas[0].h = 360.0;
    desk.run(0.5);
    let mut said = false;
    for upper in 1..4 {
        desk.put(upper, upper - 1);
        for _ in 0..480 {
            desk.step();
            said |= desk
                .pets
                .iter()
                .any(|pet| is(pet, SpeechEvent::TowerLowCeiling));
        }
    }
    let places: Vec<_> = desk.pets.iter().map(|p| (p.state, p.pos)).collect();
    assert!(said, "{places:?}");
    for pet in &desk.pets {
        assert!(pet.pos.y >= FLOOR - 360.0);
        let stands = pet.social.is_some() || (pet.pos.y - FLOOR).abs() < 1.0;
        assert!(stands, "{:?} {:?}", pet.state, pet.pos);
    }
}

/// Anybody is taken, put, thrown, clicked and sent somewhere at any time.
#[test]
fn whatever_the_user_does_nobody_is_left_in_the_air() {
    for seed in 1..=6u64 {
        let mut luck = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut dice = |sides: usize| {
            luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((luck >> 33) as usize) % sides
        };
        let count = 2 + dice(7);
        let mut desk = Desk::new(count as u64, 1.0);
        for pet in &mut desk.pets {
            pet.display_scale = [0.75, 1.0, 1.5][dice(3)];
            pet.auto_reactions = true;
        }
        desk.social.frequency = 50;
        let (mut tallest, world) = (0, desk.world.clone());
        for _ in 0..60 {
            let (a, b) = (dice(count), dice(count));
            match dice(10) {
                0 => {
                    desk.carry(a, Vec2::new(200.0 + dice(1500) as f64, 300.0));
                    let v = Vec2::new(dice(3000) as f64 - 1500.0, -(dice(900) as f64));
                    desk.pets[a].release_from_pointer(v);
                }
                1 => desk.pets[a].pet(),
                2 => desk.pets[a].command([Command::Sit, Command::Wander][dice(2)], &world),
                3 => desk.pets[a].jump(),
                _ if a != b => desk.put(a, b),
                _ => {}
            }
            desk.run(0.1 * dice(12) as f64);
            let up = |pet: &&Pet| pet.pos.y < FLOOR - 30.0 && pet.state == State::Social;
            tallest = tallest.max(desk.pets.iter().filter(up).count());
        }
        assert!(tallest >= 1, "{seed}: no tower at all");
        // The pets may build one of their own by now.
        desk.social.frequency = 0;
        desk.run(70.0);
        // One may just leap over a friend: each of them is down at some time.
        let mut down = vec![false; count];
        for _ in 0..(5.0 / STEP) as usize {
            desk.step();
            for (pet, down) in desk.pets.iter().zip(&mut down) {
                *down |= (pet.pos.y - FLOOR).abs() < 1.0 && pet.social.is_none();
            }
        }
        let where_to: Vec<_> = desk.pets.iter().map(|p| (p.state, p.pos)).collect();
        assert!(down.iter().all(|down| *down), "{seed}: {where_to:?}");
    }
}

#[test]
fn put_down_next_to_a_friend_it_is_greeted() {
    let mut desk = Desk::new(2, 1.0);
    for pet in &mut desk.pets {
        pet.auto_reactions = true;
    }
    desk.social.frequency = 50;
    desk.run(0.3);
    let high = |desk: &Desk| Vec2::new(desk.pets[0].pos.x + 100.0, FLOOR - 200.0);
    desk.carry(1, high(&desk));
    // Not while it is in the air itself.
    for _ in 0..2000 {
        if desk.pets[0].state == State::Idle && desk.pets[0].social.is_none() {
            break;
        }
        let at = high(&desk);
        desk.pets[1].drag_to(at);
        desk.step();
    }
    let friend = desk.pets[0].pos;
    desk.carry(1, Vec2::new(friend.x + 100.0, friend.y - 30.0));
    desk.let_go(1);
    let mut met = false;
    let mut story = Vec::new();
    for _ in 0..360 {
        desk.step();
        let now = desk
            .pets
            .iter()
            .map(|p| (p.state, p.pos.x.round()))
            .collect::<Vec<_>>();
        if story.last() != Some(&now) {
            story.push(now);
        }
        met |= desk.pets[1]
            .social
            .is_some_and(|s| matches!(s.kind, SocialKind::HighFive | SocialKind::Greeting));
    }
    assert!(met, "{:?}", &story[..story.len().min(12)]);
}

#[test]
fn a_tower_put_together_carelessly_falls_unless_it_is_saved() {
    for saved in [false, true] {
        let mut desk = Desk::new(4, 1.0);
        desk.run(0.5);
        let mut warned = false;
        for upper in 1..4 {
            let below = desk.pets[upper - 1].pos;
            desk.carry(upper, Vec2::new(below.x, below.y - 250.0));
            // Each one far to the right on the head of the one below.
            desk.carry(upper, Vec2::new(below.x + 38.0, below.y - 75.0));
            desk.let_go(upper);
            for _ in 0..120 {
                desk.step();
                warned |= desk.pets.iter().any(|pet| is(pet, SpeechEvent::TowerFalls));
            }
            if warned {
                if saved {
                    desk.carry(upper, Vec2::new(1500.0, 400.0));
                }
                break;
            }
        }
        assert!(warned, "it leans and nobody minds");
        desk.run(3.0);
        let up = desk.pets.iter().any(|pet| pet.social.is_some());
        assert_eq!(up, saved);
    }
}
