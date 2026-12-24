//! What a pet says belongs to what it does at that moment.
use claude_mascot::{
    activities::{visible, ActivityId},
    activity_dialogue::{lines, moment},
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 60.0;

fn world() -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, 1440.0, 700.0)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    }
}

fn pet(id: u64, x: f64) -> Pet {
    let mut pet = Pet::new(id, Skin::Claude, Vec2::new(x, 700.0));
    pet.state = State::Idle;
    pet.auto_activities = false;
    pet.auto_reactions = false;
    pet
}

fn is(pet: &Pet, event: SpeechEvent) -> bool {
    pet.bubble
        .as_deref()
        .is_some_and(|line| event.lines().contains(&line))
}

/// Play a scene to its end; the line, and from when to when it was seen.
fn play(id: ActivityId, pet: &mut Pet, world: &World) -> Option<(usize, f64, f64)> {
    pet.command(Command::Activity(id), world);
    let mut said = None;
    let mut time = 0.0;
    let mut begun = false;
    for _ in 0..(12.0 / STEP) as usize {
        pet.update(STEP, world);
        begun |= pet.state == State::Activity;
        if !begun {
            continue;
        }
        time += STEP;
        let line = pet
            .bubble
            .as_deref()
            .and_then(|text| lines()[id.index()].iter().position(|line| *line == text));
        said = match (said, line) {
            (None, Some(line)) => Some((line, time, time)),
            (Some((first, from, _)), Some(line)) => {
                assert_eq!(first, line, "one line for a scene");
                Some((first, from, time))
            }
            (said, None) => said,
        };
    }
    said
}

#[test]
fn a_scene_says_its_line_at_the_moment_it_is_about() {
    let world = world();
    for spec in visible() {
        let mut heard = [false; 4];
        let mut pet = pet(3, 700.0);
        for _ in 0..24 {
            let (line, from, to) = play(spec.id, &mut pet, &world).expect(spec.slug);
            let (begin, end) = moment(spec.id, line).unwrap();
            assert!(
                (from - begin).abs() < 0.1 && (to - end).abs() < 0.1,
                "{} line {line}: {from:.2}..{to:.2} instead of {begin}..{end}",
                spec.slug
            );
            heard[line] = true;
            if heard == [true; 4] {
                break;
            }
        }
        assert_eq!(heard, [true; 4], "{}", spec.slug);
    }
}

#[test]
fn an_interrupted_scene_keeps_its_line_to_itself() {
    let world = world();
    let confetti = ActivityId::from_slug("pixel-confetti-stomp").unwrap();
    for id in 1..20 {
        let mut pet = pet(id, 700.0);
        pet.command(Command::Activity(confetti), &world);
        for _ in 0..30 {
            pet.update(STEP, &world);
        }
        assert_eq!(pet.state, State::Activity);
        assert!(pet.bubble.is_none(), "nothing has happened yet");
        pet.command(Command::Sit, &world);
        for _ in 0..500 {
            pet.update(STEP, &world);
            let text = pet.bubble.as_deref();
            assert!(text.is_none_or(|text| !lines()[confetti.index()].contains(&text)));
        }
    }
}

fn game(kind: SocialKind, mut look: impl FnMut(f64, &[Pet; 2])) {
    let world = world();
    let mut pets = [pet(1, 600.0), pet(2, 690.0)];
    let mut social = SocialCoordinator::new();
    social.frequency = 0;
    social.request_for(1, Some(kind));
    let mut time = None;
    for _ in 0..(14.0 / STEP) as usize {
        for pet in &mut pets {
            pet.update(STEP, &world);
        }
        social.update(STEP, pets.iter_mut(), &world);
        if social.stats.started > 0 {
            let now = time.map_or(0.0, |time: f64| time + STEP);
            time = Some(now);
            look(now, &pets);
        }
    }
    assert!(time.is_some(), "{kind:?} did not start");
}

#[test]
fn another_scene_begins_without_the_words_of_the_last_one() {
    let world = world();
    let [first, second] =
        ["pixel-confetti-stomp", "lab-science-testing"].map(|s| ActivityId::from_slug(s).unwrap());
    let mut pet = pet(5, 700.0);
    pet.command(Command::Activity(first), &world);
    while pet.bubble.is_none() {
        pet.update(STEP, &world);
        assert!(pet.state_time < 7.0);
    }
    pet.command(Command::Activity(second), &world);
    for _ in 0..30 {
        pet.update(STEP, &world);
        assert!(pet.bubble.is_none());
    }
}

#[test]
fn a_message_of_the_program_is_not_talked_over() {
    let world = world();
    let scene = ActivityId::from_slug("pixel-confetti-stomp").unwrap();
    let mut pet = pet(5, 700.0);
    pet.bubble = Some("Update".into());
    pet.bubble_time = 4.0;
    pet.command(Command::Activity(scene), &world);
    for _ in 0..230 {
        pet.update(STEP, &world);
        assert_eq!(pet.bubble.as_deref(), Some("Update"));
    }
}

#[test]
fn friends_who_come_over_for_a_high_five_speak_in_turn() {
    let world = world();
    let mut pets = [pet(1, 300.0), pet(2, 620.0)];
    let mut social = SocialCoordinator::new();
    social.frequency = 0;
    social.request_for(1, Some(SocialKind::HighFive));
    let mut together = 0;
    for _ in 0..(16.0 / STEP) as usize {
        for pet in &mut pets {
            pet.update(STEP, &world);
        }
        social.update(STEP, pets.iter_mut(), &world);
        let five = |pet: &Pet| pet.social.is_some_and(|s| s.kind == SocialKind::HighFive);
        if pets.iter().all(five) {
            together += 1;
            assert!(pets.iter().any(|pet| pet.bubble.is_none()), "both at once");
        }
    }
    assert!(together > 60, "{together}");
}

#[test]
fn the_answer_to_a_high_five_comes_with_the_clap() {
    let mut answered = None;
    game(SocialKind::HighFive, |time, pets| {
        if is(&pets[1], SpeechEvent::HighFiveReply) {
            answered.get_or_insert(time);
            assert!(!is(&pets[0], SpeechEvent::HighFive), "both at once");
        }
    });
    let answered = answered.unwrap();
    assert!((0.55..0.85).contains(&answered), "{answered}");
}

#[test]
fn whoever_was_comforted_says_thank_you_afterwards() {
    for sad in 0..2 {
        let world = world();
        let mut pets = [pet(1, 600.0), pet(2, 760.0)];
        pets[sad].satisfaction = 20.0;
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        social.request_for(1, Some(SocialKind::Comfort));
        let (mut time, mut comfort, mut thanks) = (0.0, None, None);
        for _ in 0..(8.0 / STEP) as usize {
            for pet in &mut pets {
                pet.update(STEP, &world);
            }
            social.update(STEP, pets.iter_mut(), &world);
            time += f64::from(u8::from(social.stats.started > 0)) * STEP;
            assert!(!is(&pets[sad], SpeechEvent::Comfort));
            assert!(!is(&pets[1 - sad], SpeechEvent::ComfortReply));
            if is(&pets[1 - sad], SpeechEvent::Comfort) {
                comfort.get_or_insert(time);
                assert!(thanks.is_none(), "one after the other");
            }
            if is(&pets[sad], SpeechEvent::ComfortReply) {
                thanks.get_or_insert(time);
            }
        }
        let (comfort, thanks) = (comfort.unwrap(), thanks.unwrap());
        assert!(comfort < 0.1, "{comfort}");
        assert!((2.0..2.5).contains(&thanks), "{thanks}");
    }
}

#[test]
fn only_a_caught_pet_is_told_so() {
    let mut caught = 0;
    let mut chaser: Option<usize> = None;
    game(SocialKind::Tag, |time, pets| {
        for i in 0..2 {
            if is(&pets[i], SpeechEvent::TagCaught) && chaser != Some(1 - i) {
                let apart = (pets[0].pos.x - pets[1].pos.x).abs();
                assert!(apart < 110.0, "caught from {apart} px at {time:.2} s");
                chaser = Some(1 - i);
                caught += 1;
            }
        }
    });
    assert!(caught > 0);
}
