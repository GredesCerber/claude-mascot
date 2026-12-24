//! What friends make of a pet that the user throws, puts down or lets sleep.
use claude_mascot::{
    activities::ActivityId,
    dialogue::SpeechEvent,
    engine::{Command, State},
    social::SocialKind,
    Rect, UiSurface, Vec2, WindowInfo,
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
fn friends_give_marks_for_a_throw() {
    let shows = |desk: &Desk| {
        let judges = desk.pets.iter().filter(|p| p.state == State::Watch);
        judges.count()
    };
    let throw = |speed: Vec2| {
        let mut desk = friends(4, 1.0);
        desk.carry(3, Vec2::new(700.0, 760.0));
        desk.settle(0);
        desk.pets[3].release_from_pointer(speed);
        desk
    };
    let mut desk = throw(Vec2::new(240.0, -1000.0));
    let mut most = 0;
    let mut story = Vec::new();
    for _ in 0..(3.0 / STEP) as usize {
        desk.step();
        assert!(
            !matches!(desk.pets[3].state, State::Thrown | State::Fall) || shows(&desk) == 0,
            "before it is down"
        );
        most = most.max(shows(&desk));
        let now: Vec<_> = desk.pets.iter().map(|p| p.state).collect();
        if story.last().is_none_or(|(_, last)| *last != now) {
            let places: Vec<_> = desk.pets.iter().map(|p| p.pos.x.round()).collect();
            story.push((places, now));
        }
    }
    assert_eq!(most, 3, "{story:?}");
    // Nobody keeps the card.
    desk.run(4.0);
    assert_eq!(shows(&desk), 0);
    // A little hop is no sport, and a pet that is taken away has no marks.
    let mut desk = throw(Vec2::new(300.0, 0.0));
    for _ in 0..(3.0 / STEP) as usize {
        desk.step();
        assert_eq!(shows(&desk), 0);
    }
    let mut desk = throw(Vec2::new(240.0, -1000.0));
    desk.run(0.4);
    desk.carry(3, Vec2::new(1200.0, 300.0));
    for _ in 0..(1.0 / STEP) as usize {
        desk.pets[3].drag_to(Vec2::new(1200.0, 300.0));
        desk.step();
        assert_eq!(shows(&desk), 0);
    }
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

/// A pet in the air and a friend that runs to catch it.
fn throw_and_wait(desk: &mut Desk) {
    throw_beside(desk, 80.0, 900.0);
    for _ in 0..(2.0 / STEP) as usize {
        desk.step();
        if desk.pets[0].state == State::Run {
            return;
        }
    }
    panic!("nobody runs");
}

/// Everybody on the floor, busy with nothing that somebody else has to end.
fn assert_free(desk: &mut Desk, what: &str) {
    desk.social.frequency = 0;
    desk.run(14.0);
    for pet in &desk.pets {
        let idle = pet.social.is_none() && !matches!(pet.state, State::Social | State::Run);
        assert!(idle, "{what}: {:?} {:?}", pet.state, pet.social);
        assert!((pet.pos.y - FLOOR).abs() < 1.0, "{what}: {:?}", pet.pos);
    }
}

#[test]
fn a_catch_that_is_broken_off_leaves_nobody_behind() {
    let mut desk = friends(2, 1.0);
    throw_and_wait(&mut desk);
    desk.pets[0].pet();
    assert_ne!(desk.pets[0].state, State::Run, "clicked");
    assert_free(&mut desk, "clicked");

    let mut desk = friends(2, 1.0);
    throw_and_wait(&mut desk);
    desk.social.enabled = false;
    desk.step();
    assert!(desk.pets[0].social.is_none(), "switched off");
    assert_free(&mut desk, "switched off");

    let mut desk = friends(2, 1.0);
    throw_and_wait(&mut desk);
    let thrown = desk.pets.pop();
    desk.step();
    assert!(thrown.is_some() && desk.pets[0].social.is_none());
    assert_free(&mut desk, "removed");

    // A tower asked for in the meantime.
    let mut desk = friends(5, 1.0);
    throw_and_wait(&mut desk);
    desk.social.request_tower(Some(2));
    desk.run(1.0);
    assert_free(&mut desk, "tower");
}

#[test]
fn no_catch_where_nobody_can_stand_on_a_head() {
    let mut desk = friends(2, 1.0);
    desk.world.windows = vec![WindowInfo {
        id: 7,
        rect: Rect::new(100.0, 100.0, 900.0, 500.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }];
    desk.carry(0, Vec2::new(500.0, 60.0));
    desk.pets[0].release(Vec2::default());
    desk.run(2.0);
    assert!((desk.pets[0].pos.y - 100.0).abs() < 1.0);
    desk.settle(0);
    let at = desk.pets[0].pos;
    desk.carry(1, Vec2::new(at.x + 260.0, 80.0));
    desk.pets[1].release_from_pointer(Vec2::new(-500.0, -400.0));
    desk.run(6.0);
    for pet in &desk.pets {
        assert!(pet.social.is_none(), "{:?} {:?}", pet.state, pet.social);
        assert_ne!(pet.state, State::Social);
    }
}

#[test]
fn a_pet_thrown_onto_a_button_is_not_caught_from_there() {
    let mut desk = friends(2, 1.0);
    desk.world.windows = vec![WindowInfo {
        id: 7,
        rect: Rect::new(700.0, 300.0, 900.0, 600.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }];
    desk.world.ui_surfaces = vec![UiSurface {
        owner: 7,
        id: 1,
        rect: Rect::new(900.0, 700.0, 300.0, 40.0),
    }];
    // The friend is right below.
    desk.carry(0, Vec2::new(1050.0, FLOOR - 20.0));
    desk.pets[0].release(Vec2::default());
    desk.settle(0);
    desk.carry(1, Vec2::new(1050.0, 640.0));
    desk.settle(0);
    desk.pets[1].release_from_pointer(Vec2::new(0.0, -300.0));
    let mut stood = 0;
    for _ in 0..(6.0 / STEP) as usize {
        desk.step();
        if (desk.pets[1].pos.y - 700.0).abs() < 1.0 {
            stood += 1;
            assert!(desk.pets[0].social.is_none(), "after {stood} steps");
        }
    }
    assert!(stood > 60, "{stood}: {:?}", desk.pets[1].pos);
}

#[test]
fn one_pulled_out_and_thrown_away_is_no_strike() {
    let mut desk = friends(4, 1.0);
    for pet in &mut desk.pets {
        pet.auto_reactions = false;
    }
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    let at = desk.pets[2].pos;
    desk.carry(2, Vec2::new(at.x + 60.0, at.y));
    desk.pets[2].release_from_pointer(Vec2::new(900.0, -200.0));
    desk.run(1.0);
    assert!(desk.stands_on(1, 0) && desk.stands_on(3, 1));
}
