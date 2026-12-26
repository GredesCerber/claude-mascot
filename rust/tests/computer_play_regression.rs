//! What pets make of the computer: music, the full hour, the battery, and the
//! user who comes back.
use claude_mascot::{
    activities::Answer,
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    Battery, Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

fn world() -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    }
}

/// Without ideas of its own that could come in between.
fn pet(id: u64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(900.0, FLOOR));
    p.state = State::Idle;
    p.satisfaction = 80.0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.frequencies.speech = 100;
    p
}

fn idea(p: &Pet) -> Option<Answer> {
    p.watch.filter(|_| p.state == State::Watch).map(|w| w.1)
}

fn about_it(a: &Answer) -> bool {
    matches!(
        a,
        Answer::Listen(_) | Answer::Cuckoo(_) | Answer::Drained | Answer::Charged | Answer::Welcome
    )
}

/// What it begins in this time, and what it says.
fn run(p: &mut Pet, w: &World, seconds: f64) -> (Vec<Answer>, Vec<String>) {
    let (mut seen, mut said) = (Vec::new(), Vec::new());
    let (mut last, mut since) = (idea(p), p.state_time);
    for _ in 0..(seconds / STEP) as usize {
        p.update(STEP, w);
        let now = idea(p);
        // The same again begins with a new clock.
        if now.is_some() && (now != last || p.state_time < since) {
            seen.extend(now);
        }
        (last, since) = (now, p.state_time);
        if let Some(text) = &p.bubble {
            if said.last() != Some(text) {
                said.push(text.clone());
            }
        }
    }
    seen.retain(about_it);
    (seen, said)
}

/// As the settings turn it on: no reactions of its own, no speech.
fn hush(p: &mut Pet) {
    let settings = claude_mascot::settings::Settings {
        quiet_mode: true,
        ..Default::default()
    };
    settings.apply_behavior(p);
}

fn says(said: &[String], event: SpeechEvent) -> bool {
    said.iter()
        .any(|text| event.lines().contains(&text.as_str()))
}

#[test]
fn it_dances_while_music_plays_and_stops_with_it() {
    for id in 1..=4 {
        let mut w = world();
        let mut p = pet(id);
        assert!(run(&mut p, &w, 60.0).0.is_empty(), "no music yet");
        w.computer.music = true;
        let (seen, said) = run(&mut p, &w, 240.0);
        // In every way, again and again, but not all the time.
        assert!((5..=26).contains(&seen.len()), "{id}: {seen:?}");
        for way in 0..3 {
            assert!(seen.contains(&Answer::Listen(way)), "{id}: {seen:?}");
        }
        assert!(says(&said, SpeechEvent::Music), "{id}: {said:?}");
        // Off in the middle of a dance.
        let mut n = 0;
        while !matches!(idea(&p), Some(Answer::Listen(_))) || p.state_time < 1.0 {
            p.update(STEP, &w);
            n += 1;
            assert!(n < 60 * 200);
        }
        w.computer.music = false;
        for _ in 0..2 {
            p.update(STEP, &w);
        }
        assert_eq!(idea(&p), None, "{id}");
        assert!(run(&mut p, &w, 60.0).0.is_empty());
    }
}

#[test]
fn it_calls_the_hour_once() {
    for hour in [1, 7, 12] {
        let mut w = world();
        let mut p = pet(1);
        run(&mut p, &w, 3.0);
        w.computer.hour = Some(hour);
        let (seen, said) = run(&mut p, &w, 20.0);
        assert_eq!(seen, [Answer::Cuckoo(hour)]);
        assert!(says(&said, SpeechEvent::FullHour), "{said:?}");
        w.computer.hour = None;
        assert!(run(&mut p, &w, 30.0).0.is_empty());
        w.computer.hour = Some(hour % 12 + 1);
        assert_eq!(run(&mut p, &w, 20.0).0, [Answer::Cuckoo(hour % 12 + 1)]);
    }
}

#[test]
fn an_empty_battery_makes_it_tired_and_the_charger_wakes_it() {
    let mut w = world();
    let mut p = pet(1);
    let battery = |percent, charging| Some(Battery { percent, charging });
    w.computer.battery = battery(60, false);
    assert!(run(&mut p, &w, 60.0).0.is_empty());
    w.computer.battery = battery(12, false);
    let (seen, said) = run(&mut p, &w, 200.0);
    assert_eq!(seen, [Answer::Drained], "once in a while");
    assert!(says(&said, SpeechEvent::BatteryLow), "{said:?}");
    w.computer.battery = battery(12, true);
    let (seen, said) = run(&mut p, &w, 60.0);
    assert_eq!(seen, [Answer::Charged]);
    assert!(says(&said, SpeechEvent::BatteryFed), "{said:?}");
    // Nobody knows for a moment: that is no charger.
    w.computer.battery = None;
    run(&mut p, &w, 5.0);
    w.computer.battery = battery(13, true);
    assert!(run(&mut p, &w, 30.0).0.is_empty());
    // A program that starts with the charger in has nothing to tell.
    let mut p = pet(2);
    assert!(run(&mut p, &w, 30.0).0.is_empty());
}

#[test]
fn whoever_comes_back_is_welcome() {
    for (away, welcome) in [(40.0, false), (400.0, true)] {
        let mut w = world();
        let mut p = pet(1);
        for n in 0..(away / STEP) as usize {
            w.idle_seconds = n as f64 * STEP;
            p.update(STEP, &w);
        }
        w.idle_seconds = 0.0;
        let (seen, said) = run(&mut p, &w, 15.0);
        assert_eq!(!seen.is_empty(), welcome, "{away}: {seen:?}");
        assert_eq!(says(&said, SpeechEvent::WelcomeBack), welcome, "{said:?}");
    }
}

#[test]
fn whoever_only_listens_keeps_it_awake_and_is_not_away() {
    let mut w = world();
    w.computer.music = true;
    let mut p = pet(1);
    let mut dances = 0;
    let mut before = None;
    for n in 0..(600.0 / STEP) as usize {
        w.idle_seconds = n as f64 * STEP;
        p.update(STEP, &w);
        assert_ne!(p.state, State::Sleep, "at {}", w.idle_seconds);
        dances += usize::from(idea(&p).is_some() && before.is_none());
        before = idea(&p);
    }
    assert!(dances > 5, "{dances}");
    w.idle_seconds = 0.0;
    let (seen, _) = run(&mut p, &w, 15.0);
    assert!(!seen.contains(&Answer::Welcome), "{seen:?}");
    // But not for the whole night.
    w.idle_seconds = 1000.0;
    run(&mut p, &w, 30.0);
    assert_eq!(p.state, State::Sleep);
}

#[test]
fn a_video_in_a_browser_is_no_music_but_somebody_watches_it() {
    let mut w = world();
    w.computer.playing = true;
    let mut p = pet(1);
    for n in 0..(400.0 / STEP) as usize {
        w.idle_seconds = n as f64 * STEP;
        p.update(STEP, &w);
        assert!(!idea(&p).is_some_and(|a| about_it(&a)), "at {n}");
        assert_ne!(p.state, State::Sleep, "at {n}");
    }
    w.idle_seconds = 0.0;
    let (seen, _) = run(&mut p, &w, 15.0);
    assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn a_charger_that_is_out_again_is_nothing_to_be_glad_about() {
    let battery = |charging| {
        Some(Battery {
            percent: 60,
            charging,
        })
    };
    let mut w = world();
    let mut p = pet(1);
    w.computer.battery = battery(false);
    run(&mut p, &w, 1.0);
    // In and out while it is busy.
    p.command(Command::Sit, &w);
    w.computer.battery = battery(true);
    run(&mut p, &w, 1.0);
    w.computer.battery = battery(false);
    run(&mut p, &w, 1.0);
    p.command(Command::Wander, &w);
    assert!(run(&mut p, &w, 20.0).0.is_empty());
    // A loose plug: once.
    let mut seen = Vec::new();
    for n in 0..8 {
        w.computer.battery = battery(n % 2 == 0);
        seen.extend(run(&mut p, &w, 9.0).0);
    }
    assert_eq!(seen, [Answer::Charged]);
}

#[test]
fn reactions_off_ends_it_at_once() {
    let off: [fn(&mut Pet); 3] = [
        |p| p.auto_reactions = false,
        hush,
        |p| p.activity_intensity = 0,
    ];
    for (n, off) in off.into_iter().enumerate() {
        let mut w = world();
        w.computer.hour = Some(12);
        let mut p = pet(1);
        while idea(&p).is_none() {
            p.update(STEP, &w);
            assert!(p.time < 30.0);
        }
        off(&mut p);
        p.update(STEP, &w);
        assert_eq!(idea(&p), None, "{n}");
        assert!(run(&mut p, &w, 20.0).0.is_empty(), "{n}");
    }
}

#[test]
fn it_obeys_the_switches_and_the_user() {
    let mut w = world();
    w.computer.music = true;
    w.computer.hour = Some(3);
    let mut p = pet(1);
    p.auto_reactions = false;
    assert!(run(&mut p, &w, 60.0).0.is_empty());
    let mut p = pet(1);
    p.activity_intensity = 0;
    assert!(run(&mut p, &w, 60.0).0.is_empty());
    let mut p = pet(1);
    hush(&mut p);
    assert!(run(&mut p, &w, 60.0).0.is_empty());
    // Called away from the music.
    let mut p = pet(1);
    w.computer.hour = None;
    let mut n = 0;
    while idea(&p).is_none() {
        p.update(STEP, &w);
        n += 1;
        assert!(n < 60 * 60);
    }
    p.command(Command::Sit, &w);
    for _ in 0..300 {
        p.update(STEP, &w);
        assert_eq!(p.state, State::Sit);
    }
}
