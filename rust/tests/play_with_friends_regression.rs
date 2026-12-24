//! What friends make of a pet that the user throws, puts down or lets sleep.
use claude_mascot::{
    activities::ActivityId,
    dialogue::SpeechEvent,
    engine::{Command, State},
    social::SocialKind,
    Vec2,
};
mod desk;
use desk::{is, Desk, FLOOR, STEP};

fn friends(count: u64, scale: f64) -> Desk {
    let mut desk = Desk::new(count, scale);
    for pet in &mut desk.pets {
        pet.auto_reactions = true;
    }
    desk.run(0.3);
    desk
}

/// Throw the last one so that it would come down so far beside the first one.
fn throw_beside(desk: &mut Desk, off: f64, up: f64) {
    const GRAVITY: f64 = 2200.0;
    let who = desk.pets.len() - 1;
    desk.carry(who, Vec2::new(1000.0, 300.0));
    desk.settle(0);
    let x = desk.pets[0].pos.x + off;
    let from = Vec2::new(x + 500.0, FLOOR - 250.0);
    desk.carry(who, from);
    let head = FLOOR - 55.0 * desk.pets[0].display_scale;
    let time = (up + (up * up + 2.0 * GRAVITY * (head - from.y)).sqrt()) / GRAVITY;
    desk.pets[who].release_from_pointer(Vec2::new((x - from.x) / time, -up));
}

#[test]
fn a_thrown_pet_is_caught() {
    for scale in [1.0, 1.5] {
        for off in [-90.0, -30.0, 0.0, 40.0, 100.0] {
            let mut desk = friends(2, scale);
            throw_beside(&mut desk, off, 900.0);
            let mut caught = false;
            let mut story = Vec::new();
            for _ in 0..(3.0 / STEP) as usize {
                desk.step();
                caught |= is(&desk.pets[1], SpeechEvent::Caught);
                let now = desk.pets.iter().map(|p| p.state).collect::<Vec<_>>();
                if story.last().is_none_or(|(_, last)| *last != now) {
                    let places = desk.pets.iter().map(|p| p.pos).collect::<Vec<_>>();
                    story.push((places, now));
                }
            }
            assert!(caught, "size {scale}, {off} px beside: {story:?}");
            assert!(desk.stands_on(1, 0));
            // Not forever.
            desk.run(12.0);
            for pet in &desk.pets {
                assert!(pet.social.is_none() || pet.state != State::Social);
                assert!((pet.pos.y - FLOOR).abs() < 1.0);
            }
        }
    }
}

#[test]
fn too_far_away_nobody_tries_and_nobody_is_left_running() {
    let mut desk = friends(2, 1.0);
    throw_beside(&mut desk, 700.0, 500.0);
    for _ in 0..(3.0 / STEP) as usize {
        desk.step();
        assert!(!is(&desk.pets[0], SpeechEvent::CatchCall));
    }
    assert!((desk.pets[1].pos.y - FLOOR).abs() < 1.0);
}

#[test]
fn a_catcher_that_is_taken_away_is_free_again() {
    let mut desk = friends(2, 1.0);
    throw_beside(&mut desk, 60.0, 900.0);
    for _ in 0..(2.0 / STEP) as usize {
        desk.step();
        if is(&desk.pets[0], SpeechEvent::CatchCall) {
            break;
        }
    }
    assert!(is(&desk.pets[0], SpeechEvent::CatchCall));
    desk.carry(0, Vec2::new(200.0, 400.0));
    desk.let_go(0);
    desk.run(5.0);
    for pet in &desk.pets {
        assert!(pet.social.is_none(), "{:?}", pet.social);
        assert!((pet.pos.y - FLOOR).abs() < 1.0);
    }
}

#[test]
fn a_tower_is_a_row_of_ninepins() {
    let mut desk = friends(5, 1.0);
    for pet in &mut desk.pets {
        pet.auto_reactions = false;
    }
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    let base = desk.pets[0].pos;
    desk.carry(4, Vec2::new(base.x + 500.0, 300.0));
    desk.carry(4, Vec2::new(base.x + 500.0, base.y - 130.0));
    desk.pets[4].release_from_pointer(Vec2::new(-1500.0, -100.0));
    let mut strike = false;
    for _ in 0..(1.0 / STEP) as usize {
        desk.step();
        let says = is(&desk.pets[4], SpeechEvent::Strike);
        assert!(
            says || !is(&desk.pets[4], SpeechEvent::Knocked),
            "talked over"
        );
        strike |= says;
    }
    assert!(strike);
    assert!(desk.pets.iter().all(|pet| pet.social.is_none()));
    desk.run(5.0);
    assert!(desk.pets.iter().all(|pet| (pet.pos.y - FLOOR).abs() < 1.0));
}

#[test]
fn a_newcomer_at_a_scene_watches_or_spoils_it() {
    let scene = ActivityId::from_slug("lab-science-testing").unwrap();
    let (mut watched, mut spoiled, mut chased) = (0, 0, 0);
    let mut desk = friends(2, 1.0);
    for _ in 0..6 {
        let world = desk.world.clone();
        for pet in &mut desk.pets {
            pet.command(Command::Wander, &world);
        }
        desk.run(9.0);
        desk.pets[0].command(Command::Activity(scene), &world);
        desk.run(0.1);
        let at = desk.pets[0].pos;
        desk.carry(1, Vec2::new(at.x + 135.0, at.y - 250.0));
        desk.carry(1, Vec2::new(at.x + 135.0, at.y - 30.0));
        desk.let_go(1);
        let (mut saw, mut boo, mut tag) = (false, false, false);
        let mut story = Vec::new();
        for _ in 0..(5.0 / STEP) as usize {
            desk.step();
            saw |= desk.pets[1].state == State::Watch;
            let now = desk.pets.iter().map(|p| p.state).collect::<Vec<_>>();
            if story.last() != Some(&now) {
                story.push(now);
            }
            boo |= is(&desk.pets[0], SpeechEvent::Startled);
            tag |= desk.pets[0]
                .social
                .is_some_and(|s| s.kind == SocialKind::Tag);
        }
        assert!(!(saw && boo));
        println!("{saw} {boo} {tag} {story:?}");
        watched += usize::from(saw);
        spoiled += usize::from(boo);
        chased += usize::from(tag && boo);
    }
    assert!(watched >= 3, "{watched} watched");
    assert_eq!(spoiled, 2);
    assert!(chased >= 1, "nobody ran after the joker");
}

#[test]
fn sleepers_move_together_and_stay_two() {
    let mut desk = friends(3, 1.0);
    let world = desk.world.clone();
    for (pet, x) in desk.pets.iter_mut().zip([400.0, 560.0, 1300.0]) {
        pet.pos.x = x;
        pet.command(Command::Sleep, &world);
    }
    let mut last = [400.0, 560.0, 1300.0];
    for _ in 0..(70.0 / STEP) as usize {
        desk.step();
        for (pet, last) in desk.pets.iter().zip(&mut last) {
            assert!((pet.pos.x - *last).abs() < 0.5, "a jump");
            *last = pet.pos.x;
        }
    }
    let gap = desk.pets[1].pos.x - desk.pets[0].pos.x;
    assert!((70.0..90.0).contains(&gap), "{gap} px apart");
    assert!((desk.pets[2].pos.x - 1300.0).abs() < 1.0);
    assert!(desk.pets.iter().all(|pet| pet.state == State::Sleep));
}
