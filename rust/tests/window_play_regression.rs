//! What pets do with windows of the user's: often, but only where there is a
//! window, and never while the user or a friend wants something else.
use claude_mascot::{
    activities::Answer,
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    Rect, Vec2, WindowInfo, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

fn window(id: usize, rect: Rect, files: bool) -> WindowInfo {
    WindowInfo {
        id,
        rect,
        title: format!("window {id}"),
        active: false,
        fullscreen: false,
        is_file_manager: files,
        is_desktop_icon: false,
    }
}

fn world(windows: Vec<WindowInfo>) -> World {
    World {
        windows,
        work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    }
}

fn pet(id: u64, x: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, FLOOR));
    p.state = State::Idle;
    p.satisfaction = 80.0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p
}

const PAGE: Rect = Rect {
    x: 400.0,
    y: 200.0,
    w: 1000.0,
    h: 840.0,
};

fn idea(p: &Pet) -> Option<Answer> {
    p.watch.filter(|_| p.state == State::Watch).map(|w| w.1)
}

/// What it did in ten minutes, one after the other, kept at its place.
fn ten_minutes(p: &mut Pet, w: &World) -> Vec<Answer> {
    let home = p.pos;
    let mut seen = Vec::new();
    let mut last = None;
    for _ in 0..(600.0 / STEP) as usize {
        p.update(STEP, w);
        if p.state == State::Idle {
            p.pos = home;
        }
        let now = idea(p);
        if now != last {
            seen.extend(now);
        }
        last = now;
    }
    seen
}

#[test]
fn a_pet_before_a_window_plays_with_it_often_and_never_twice_the_same() {
    let w = world(vec![window(1, PAGE, false)]);
    for id in 1..=4 {
        let seen = ten_minutes(&mut pet(id, 900.0), &w);
        // Every 20 to 60 seconds, between everything else it does.
        assert!((10..=30).contains(&seen.len()), "{id}: {seen:?}");
        let kind = |a: &Answer| std::mem::discriminant(a);
        for two in seen.windows(2) {
            assert_ne!(kind(&two[0]), kind(&two[1]), "{id}: {seen:?}");
        }
        assert!(
            !seen
                .iter()
                .any(|a| matches!(a, Answer::Leaf | Answer::Dive)),
            "no folder there: {seen:?}"
        );
    }
}

#[test]
fn folders_are_searched_and_the_top_of_a_window_is_a_place_too() {
    let w = world(vec![window(1, PAGE, true)]);
    let seen = ten_minutes(&mut pet(2, 900.0), &w);
    assert!(!seen.is_empty());
    assert!(
        seen.iter()
            .all(|a| matches!(a, Answer::Leaf | Answer::Dive)),
        "{seen:?}"
    );

    let w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(3, 900.0);
    p.pos.y = PAGE.y - 40.0;
    p.state = State::Fall;
    while p.state != State::Idle {
        p.update(STEP, &w);
        assert!(p.time < 5.0);
    }
    assert_eq!(p.pos.y, PAGE.y);
    let seen = ten_minutes(&mut p, &w);
    assert!(!seen.is_empty());
    // Nothing that needs the pane behind it.
    assert!(
        !seen
            .iter()
            .any(|a| matches!(a, Answer::Read(_) | Answer::Polish)),
        "{seen:?}"
    );
}

#[test]
fn nothing_of_that_without_a_window_or_when_it_is_turned_off() {
    let far = Rect::new(1500.0, 200.0, 300.0, 300.0);
    let narrow = Rect::new(860.0, 200.0, 90.0, 840.0);
    for (what, rect) in [("far", far), ("narrow", narrow)] {
        let w = world(vec![window(1, rect, false)]);
        let seen = ten_minutes(&mut pet(1, 900.0), &w);
        assert!(seen.is_empty(), "{what}: {seen:?}");
    }
    let w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(1, 900.0);
    p.auto_reactions = false;
    assert!(ten_minutes(&mut p, &w).is_empty());
    let mut p = pet(1, 900.0);
    p.activity_intensity = 0;
    assert!(ten_minutes(&mut p, &w).is_empty());
    // The user has told it to sit.
    let mut p = pet(1, 900.0);
    p.command(Command::Sit, &w);
    for _ in 0..(8.0 / STEP) as usize {
        p.update(STEP, &w);
        assert_eq!(idea(&p), None);
    }
}

#[test]
fn a_window_in_front_counts_and_not_the_one_behind_it() {
    // The folder is covered by a page.
    let w = world(vec![window(1, PAGE, true), window(2, PAGE, false)]);
    let seen = ten_minutes(&mut pet(1, 900.0), &w);
    assert!(!seen.is_empty());
    assert!(
        !seen
            .iter()
            .any(|a| matches!(a, Answer::Leaf | Answer::Dive)),
        "{seen:?}"
    );
}

#[test]
fn a_folder_that_is_opened_is_looked_into_at_once() {
    // Right behind the pet, and a few steps away.
    for x in [900.0, 220.0] {
        let mut w = world(vec![]);
        let mut p = pet(1, x);
        for _ in 0..60 {
            p.update(STEP, &w);
        }
        assert_eq!(p.state, State::Idle);
        let mut folder = window(1, PAGE, true);
        folder.active = true;
        w.windows.push(folder);
        let mut found = None;
        for n in 0..(12.0 / STEP) as usize {
            p.update(STEP, &w);
            if matches!(idea(&p), Some(Answer::Leaf | Answer::Dive)) {
                found.get_or_insert(n as f64 * STEP);
            }
        }
        let limit = if x > PAGE.x { 0.5 } else { 7.0 };
        assert!(found.is_some_and(|t| t < limit), "{x}: {found:?}");
        assert!(p.pos.x > PAGE.x, "it is there");
    }
}

#[test]
fn a_window_that_is_closed_meanwhile_is_missed() {
    let mut w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(1, 900.0);
    p.play_with_window(&w);
    let begun = idea(&p).expect("it is right before one");
    assert_ne!(begun, Answer::Startle);
    for _ in 0..60 {
        p.update(STEP, &w);
    }
    assert_eq!(idea(&p), Some(begun));
    w.windows.clear();
    p.update(STEP, &w);
    assert_eq!(idea(&p), Some(Answer::Startle));
    for _ in 0..200 {
        p.update(STEP, &w);
    }
    assert_eq!(idea(&p), None, "and that is over soon");
}

#[test]
fn asked_for_it_the_pet_goes_to_a_window_or_climbs_one() {
    let w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(1, 300.0);
    p.play_with_window(&w);
    let mut seen = false;
    for _ in 0..(20.0 / STEP) as usize {
        p.update(STEP, &w);
        seen |= idea(&p).is_some();
    }
    assert!(seen, "{:?} at {:?}", p.state, p.pos);

    // This one hangs over the floor: nobody can stand before it.
    let high = Rect::new(600.0, 500.0, 600.0, 300.0);
    let w = world(vec![window(1, high, false)]);
    let mut p = pet(1, 700.0);
    p.play_with_window(&w);
    // Not even one that has other ideas of its own switched off.
    p.auto_activities = false;
    p.auto_reactions = false;
    let (mut climbed, mut played) = (false, None);
    for _ in 0..(40.0 / STEP) as usize {
        p.update(STEP, &w);
        climbed |= p.state == State::Climb;
        played = played.or(idea(&p));
    }
    assert!(climbed);
    assert!(played.is_some(), "{:?} at {:?}", p.state, p.pos);
}

#[test]
fn a_large_pet_gets_there_in_time() {
    let w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(1, 60.0);
    p.display_scale = 2.0;
    p.pos.x = 1900.0;
    p.play_with_window(&w);
    let mut seen = false;
    for _ in 0..(30.0 / STEP) as usize {
        p.update(STEP, &w);
        seen |= idea(&p).is_some();
    }
    assert!(seen, "{:?} at {:?}", p.state, p.pos);
}

#[test]
fn an_order_on_the_way_is_the_end_of_it() {
    let w = world(vec![window(1, PAGE, false)]);
    let mut p = pet(1, 250.0);
    p.auto_reactions = false;
    p.auto_activities = false;
    p.play_with_window(&w);
    for _ in 0..60 {
        p.update(STEP, &w);
    }
    assert_eq!(p.state, State::Walk);
    p.command(Command::Sit, &w);
    p.update(STEP, &w);
    // Later it stands right there, and has forgotten about it.
    p.command(Command::Wander, &w);
    p.pos.x = 900.0;
    for _ in 0..(12.0 / STEP) as usize {
        p.update(STEP, &w);
        assert_eq!(idea(&p), None);
    }
}

#[test]
fn a_window_that_is_dragged_away_or_covered_is_let_go() {
    for covered in [false, true] {
        let mut w = world(vec![window(1, PAGE, false)]);
        let mut p = pet(1, 900.0);
        p.auto_reactions = false;
        p.auto_activities = false;
        p.play_with_window(&w);
        for _ in 0..30 {
            p.update(STEP, &w);
        }
        assert!(idea(&p).is_some());
        if covered {
            w.windows.push(window(2, PAGE, false));
        } else {
            w.windows[0].rect.x += 1100.0;
        }
        for _ in 0..3 {
            p.update(STEP, &w);
        }
        assert_eq!(idea(&p), None, "covered: {covered}");
    }
}

#[test]
fn friends_do_not_all_run_to_one_place() {
    let mut most = 0;
    for seed in 0..12 {
        let mut w = world(vec![]);
        let mut pets: Vec<_> = (0..4)
            .map(|i| pet(seed * 10 + i + 1, 40.0 + 80.0 * i as f64))
            .collect();
        let mut contacts = ContactCoordinator::new();
        let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
        let mut at = Vec::new();
        for n in 0..(16.0 / STEP) as usize {
            if n == 60 {
                let mut folder = window(1, PAGE, true);
                folder.active = true;
                w.windows.push(folder);
            }
            for p in &mut pets {
                p.update(STEP, &w);
            }
            contacts.update(STEP, pets.iter_mut(), &w);
            behavior.update(STEP, pets.iter_mut(), &w);
            let busy: Vec<_> = pets.iter().filter(|p| idea(p).is_some()).collect();
            if busy.len() > at.len() {
                at = busy.iter().map(|p| p.pos.x).collect();
            }
        }
        most = most.max(at.len());
        at.sort_by(f64::total_cmp);
        for two in at.windows(2) {
            assert!(two[1] - two[0] > 60.0, "{seed}: {at:?}");
        }
    }
    assert!(most >= 1, "nobody went there");
}

#[test]
fn a_pet_types_along_when_the_user_types_for_a_while() {
    let zone = Rect::new(1300.0, 300.0, 500.0, 60.0);
    let mut joined = 0;
    for id in 1..=6 {
        let mut w = world(vec![]);
        let mut p = pet(id, 300.0);
        let is_line = |p: &Pet| {
            let text = p.bubble.as_deref();
            text.is_some_and(|text| SpeechEvent::TypeAlong.lines().contains(&text))
        };
        // A word now and then is nothing.
        for n in 0..(60.0 / STEP) as usize {
            w.typing = (n % 600 < 240).then_some(zone);
            p.update(STEP, &w);
            assert!(!is_line(&p), "{id}: so soon");
        }
        w.typing = Some(zone);
        let mut seen = false;
        for _ in 0..(90.0 / STEP) as usize {
            p.update(STEP, &w);
            seen |= is_line(&p) && p.state == State::Laptop;
        }
        joined += usize::from(seen);
    }
    assert!(joined >= 5, "{joined} of 6");
}

#[test]
fn any_window_that_goes_away_behind_an_idle_pet_is_missed() {
    let other = Rect::new(100.0, 100.0, 200.0, 200.0);
    for (closed, missed) in [(1, true), (2, false)] {
        let mut w = world(vec![window(1, PAGE, false), window(2, other, false)]);
        let mut p = pet(1, 900.0);
        for _ in 0..90 {
            p.update(STEP, &w);
        }
        assert_eq!(p.state, State::Idle);
        w.windows.retain(|w| w.id != closed);
        let mut startled = false;
        for _ in 0..60 {
            p.update(STEP, &w);
            startled |= idea(&p) == Some(Answer::Startle);
        }
        assert_eq!(startled, missed, "{closed}");
    }
}
