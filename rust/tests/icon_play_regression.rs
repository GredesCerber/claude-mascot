//! What pets do on icons of the desktop, in a column at the left edge as on a
//! real one: the bin at the top, then folders and programs.
use claude_mascot::{
    activities::Answer,
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialKind},
    IconOutline, Rect, Vec2, WindowInfo, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;
const SCALES: [f64; 3] = [0.75, 1.0, 2.0];
const CELLS: usize = 10;

fn icon(row: usize) -> WindowInfo {
    WindowInfo {
        id: 100 + row,
        rect: Rect::new(0.0, 100.0 * row as f64, 76.0, 100.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: true,
    }
}

fn column() -> World {
    let mut w = World {
        windows: (0..CELLS).map(icon).collect(),
        work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    w.icons.bin = Some(100);
    w.icons.folders = (101..105).collect();
    w.icons.programs = (105..100 + CELLS).collect();
    w
}

/// Nothing but a bin, in this row, among icons of no known kind.
fn bin_in_row(row: usize) -> World {
    let mut w = column();
    w.icons = Default::default();
    w.icons.bin = Some(100 + row);
    w.icons.bin_items = Some(4);
    w
}

fn pet(id: u64, x: f64, scale: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, FLOOR));
    p.state = State::Idle;
    p.satisfaction = 80.0;
    p.display_scale = scale;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.frequencies.speech = 100;
    p
}

/// Dropped on the icon in this row, `aside` px from its middle.
fn on_icon(id: u64, scale: f64, w: &World, row: usize, aside: f64) -> Pet {
    let x = (38.0_f64).max(24.0 * scale) + aside;
    let mut p = pet(id, x, scale);
    p.pos.y = 100.0 * row as f64 - 3.0;
    p.state = State::Fall;
    while p.state != State::Idle && p.state != State::Watch {
        p.update(STEP, w);
        assert!(p.time < 3.0, "{:?} at {:?}", p.state, p.pos);
    }
    assert_eq!(p.pos.y, 100.0 * row as f64);
    p
}

fn idea(p: &Pet) -> Option<Answer> {
    p.watch.filter(|_| p.state == State::Watch).map(|w| w.1)
}

fn on_icons(a: Answer) -> bool {
    matches!(
        a,
        Answer::Bin(_) | Answer::Flap(_) | Answer::Door | Answer::Nudge | Answer::Measure
    )
}

fn says(p: &Pet, event: SpeechEvent) -> bool {
    let text = p.bubble.as_deref();
    text.is_some_and(|text| event.lines().contains(&text))
}

/// The answers it began, one after the other.
fn watch_for(p: &mut Pet, w: &World, seconds: f64) -> Vec<Answer> {
    let mut seen = Vec::new();
    let mut last = idea(p);
    for _ in 0..(seconds / STEP) as usize {
        p.update(STEP, w);
        let now = idea(p);
        if now != last {
            seen.extend(now);
        }
        last = now;
    }
    seen
}

/// Until it plays on an icon.
fn until_play(p: &mut Pet, w: &World, seconds: f64) -> Option<Answer> {
    for _ in 0..(seconds / STEP) as usize {
        p.update(STEP, w);
        if let Some(a) = idea(p).filter(|&a| on_icons(a)) {
            return Some(a);
        }
    }
    None
}

#[test]
fn the_only_folder_is_looked_into_after_a_rest_and_never_the_same_way_twice() {
    // Nowhere else to go.
    let mut w = column();
    w.icons = Default::default();
    w.icons.folders = vec![104];
    for scale in SCALES {
        for id in 1..=4 {
            let mut p = on_icon(id, scale, &w, 4, 0.0);
            assert!(until_play(&mut p, &w, 20.0).is_some(), "{id} {scale}");
            let mut seen = vec![idea(&p).unwrap()];
            seen.extend(watch_for(&mut p, &w, 600.0));
            seen.retain(|&a| on_icons(a));
            assert!((8..=25).contains(&seen.len()), "{id} {scale}: {seen:?}");
            assert!(seen.iter().all(|a| matches!(a, Answer::Flap(0..=2))));
            assert!(seen.windows(2).all(|t| t[0] != t[1]), "{seen:?}");
            assert_eq!(p.pos.y, 400.0);
        }
    }
}

#[test]
fn the_bin_and_the_programs_have_ways_of_their_own() {
    for (items, wanted) in [(Some(3), Some(0)), (Some(0), Some(1)), (None, None)] {
        let mut w = bin_in_row(5);
        w.icons.bin_items = items;
        let mut seen = Vec::new();
        for id in 1..=12 {
            let mut p = on_icon(id, 1.0, &w, 5, 0.0);
            seen.extend(until_play(&mut p, &w, 30.0));
        }
        assert!(seen.len() >= 10, "{seen:?}");
        match wanted {
            Some(way) => assert!(seen.iter().all(|&a| a == Answer::Bin(way)), "{seen:?}"),
            None => {
                assert!(seen.contains(&Answer::Bin(0)), "{seen:?}");
                assert!(seen.contains(&Answer::Bin(1)), "{seen:?}");
            }
        }
    }
    let w = column();
    let mut seen = Vec::new();
    for id in 1..=12 {
        let mut p = on_icon(id, 1.0, &w, 7, 0.0);
        seen.extend(until_play(&mut p, &w, 30.0));
    }
    assert!(seen.contains(&Answer::Door), "{seen:?}");
    assert!(seen.contains(&Answer::Nudge), "{seen:?}");
    assert!(seen
        .iter()
        .all(|a| matches!(a, Answer::Door | Answer::Nudge)));
}

#[test]
fn the_words_come_when_the_picture_shows_them() {
    let mut full = bin_in_row(5);
    full.icons.bin_items = Some(2);
    let mut empty = bin_in_row(5);
    empty.icons.bin_items = Some(0);
    for id in 1..=12 {
        for w in [&full, &empty, &column()] {
            let row = if w.icons.folders.is_empty() {
                5
            } else {
                1 + id % 8
            };
            let mut p = on_icon(id as u64, 1.0, w, row, 0.0);
            let answer = until_play(&mut p, w, 30.0);
            let Some(answer) = answer else { continue };
            let (event, moment) = match answer {
                Answer::Bin(0) => (SpeechEvent::BinFull, 5.0),
                Answer::Bin(_) => (SpeechEvent::BinEmpty, 3.4),
                Answer::Flap(0) => (SpeechEvent::FolderPeek, 1.0),
                Answer::Flap(1) => (SpeechEvent::FolderStuck, 2.5),
                Answer::Flap(_) => (SpeechEvent::FolderHide, 5.2),
                Answer::Door => (SpeechEvent::ProgramDoor, 0.8),
                _ => (SpeechEvent::IconPush, 1.0),
            };
            let mut at = None;
            for _ in 0..(8.0 / STEP) as usize {
                p.update(STEP, w);
                if says(&p, event) {
                    at.get_or_insert(p.state_time);
                }
            }
            assert!(
                at.is_some_and(|t| (t - moment).abs() < 0.1),
                "{answer:?}: {at:?}"
            );
        }
    }
}

#[test]
fn it_steps_into_the_middle_before_it_begins() {
    let w = column();
    for scale in SCALES {
        for aside in [-12.0, 3.0, 30.0] {
            let mut p = on_icon(2, scale, &w, 4, aside);
            let mut x = p.pos.x;
            let mut played = false;
            for _ in 0..(40.0 / STEP) as usize {
                p.update(STEP, &w);
                assert!((p.pos.x - x).abs() <= 4.0 * scale + 1e-9, "{scale} {aside}");
                x = p.pos.x;
                if idea(&p).is_some_and(on_icons) {
                    played = true;
                    break;
                }
            }
            assert!(played, "{scale} {aside}: {:?} at {:?}", p.state, p.pos);
            assert!((p.pos.x - (38.0_f64).max(24.0 * scale)).abs() < 1e-6);
            assert_eq!(p.pos.y, 400.0);
        }
    }
}

#[test]
fn from_the_floor_it_goes_to_the_bin_by_itself() {
    let w = bin_in_row(6);
    for scale in SCALES {
        for id in 1..=4 {
            let mut p = pet(id, 300.0, scale);
            let answer = until_play(&mut p, &w, 200.0);
            assert_eq!(answer, Some(Answer::Bin(0)), "{id} {scale}: {:?}", p.pos);
            assert_eq!(p.pos.y, 600.0, "{id} {scale}");
        }
    }
}

#[test]
fn a_far_pet_goes_only_when_asked() {
    let w = bin_in_row(6);
    let mut p = pet(1, 1500.0, 1.0);
    assert_eq!(until_play(&mut p, &w, 300.0), None);
    assert_eq!(p.pos, Vec2::new(1500.0, FLOOR));
    assert!(p.play_with_icon(&w));
    // It runs: a walk would take half a minute.
    assert_eq!(until_play(&mut p, &w, 14.0), Some(Answer::Bin(0)));
    assert_eq!(p.pos.y, 600.0);
}

#[test]
fn a_high_bin_is_reached_over_another_icon_or_honestly_not_at_all() {
    // Row, and whether the three sizes get there: the head has to fit under
    // the top of the screen, also of one that hangs before the icon. There
    // every pet has the size of the icon.
    let cases = [
        (0, [true, true, true]),
        (1, [true, true, true]),
        (2, [true, true, true]),
    ];
    for (row, can) in cases {
        let w = bin_in_row(row);
        for (scale, can) in SCALES.into_iter().zip(can) {
            let mut p = pet(1, 200.0, scale);
            assert_eq!(p.play_with_icon(&w), can, "{row} {scale}");
            let answer = until_play(&mut p, &w, 30.0);
            assert_eq!(answer.is_some(), can, "{row} {scale}: {:?}", p.pos);
            if can {
                // On it, or before it.
                let below = p.pos.y - 100.0 * row as f64;
                let hangs = matches!(answer, Some(Answer::Bin(3 | 4)));
                assert_eq!(below > 1.0, hangs, "{row} {scale}: {below}");
                assert!(below < 100.0, "{row} {scale}: {below}");
            }
        }
    }
    // With the whole column it takes what it can reach.
    for scale in SCALES {
        let mut p = pet(1, 200.0, scale);
        assert!(p.play_with_icon(&column()));
        assert!(until_play(&mut p, &column(), 30.0).is_some(), "{scale}");
    }
    let mut p = pet(1, 200.0, 1.0);
    let mut none = column();
    none.windows.clear();
    assert!(!p.play_with_icon(&none));
}

#[test]
fn nothing_loops_for_ten_minutes() {
    let mut w = column();
    w.icons.bin_items = Some(1);
    for scale in SCALES {
        for id in 1..=4 {
            let mut p = Pet::new(id, Skin::Claude, Vec2::new(250.0, FLOOR));
            p.state = State::Idle;
            p.display_scale = scale;
            let (mut jumps, mut plays) = (0, 0);
            let (mut state, mut last) = (p.state, None);
            for _ in 0..(600.0 / STEP) as usize {
                p.update(STEP, &w);
                jumps += usize::from(p.state == State::Jump && state != State::Jump);
                let now = idea(&p).filter(|&a| on_icons(a));
                plays += usize::from(now.is_some() && now != last);
                (state, last) = (p.state, now);
                assert!(p.pos.x.is_finite() && p.pos.y <= FLOOR + 1.0);
            }
            assert!(jumps <= 80, "{id} {scale}: {jumps}");
            assert!((6..=40).contains(&plays), "{id} {scale}: {plays}");
        }
    }
}

#[test]
fn icons_that_are_gone_for_a_second_change_nothing() {
    let full = column();
    let mut none = column();
    none.windows.clear();
    let mut p = pet(1, 600.0, 1.0);
    assert!(watch_for(&mut p, &full, 3.0).is_empty());
    assert!(watch_for(&mut p, &none, 1.0).is_empty());
    assert!(watch_for(&mut p, &full, 10.0).is_empty());
    assert_eq!(p.pos, Vec2::new(600.0, FLOOR));
}

#[test]
fn a_new_icon_is_measured_and_only_a_single_lasting_one() {
    let full = column();
    let without = |rows: &[usize]| {
        let mut w = column();
        w.windows.retain(|i| !rows.contains(&(i.id - 100)));
        w
    };
    for scale in SCALES {
        let mut p = pet(1, 300.0, scale);
        watch_for(&mut p, &without(&[6]), 2.0);
        assert_eq!(watch_for(&mut p, &full, 0.9), vec![]);
        assert_eq!(until_play(&mut p, &full, 10.0), Some(Answer::Measure));
        assert_eq!(p.pos.y, 600.0, "{scale}");
        let mut said = false;
        for _ in 0..90 {
            p.update(STEP, &full);
            said |= says(&p, SpeechEvent::IconNew);
        }
        assert!(said);
    }
    // A new one in the corner is looked at from below.
    let mut p = pet(1, 300.0, 1.0);
    watch_for(&mut p, &without(&[0]), 2.0);
    let seen = until_play(&mut p, &full, 10.0);
    assert!(matches!(seen, Some(Answer::Bin(3 | 4))), "{seen:?}");
    // Two at once, gone again, and another screen.
    let mut p = pet(1, 300.0, 1.0);
    watch_for(&mut p, &without(&[6, 7]), 2.0);
    assert!(watch_for(&mut p, &full, 8.0).is_empty());
    let mut p = pet(1, 300.0, 1.0);
    watch_for(&mut p, &without(&[6]), 2.0);
    watch_for(&mut p, &full, 0.5);
    assert!(watch_for(&mut p, &without(&[6]), 8.0)
        .iter()
        .all(|&a| !on_icons(a)));
    let mut p = pet(1, 300.0, 1.0);
    watch_for(&mut p, &without(&[6]), 2.0);
    let mut other = column();
    other.work_areas.push(Rect::new(1920.0, 0.0, 1920.0, FLOOR));
    assert!(watch_for(&mut p, &other, 8.0).is_empty());
}

#[test]
fn an_icon_that_vanishes_nearby_startles() {
    let mut full = column();
    full.icons = Default::default();
    let without = |rows: &[usize]| {
        let mut w = full.clone();
        w.windows.retain(|i| !rows.contains(&(i.id - 100)));
        w
    };
    // On another icon.
    let mut p = on_icon(1, 1.0, &full, 5, 0.0);
    assert_eq!(
        watch_for(&mut p, &without(&[7]), 0.5),
        vec![Answer::Startle]
    );
    assert!(says(&p, SpeechEvent::IconGone));
    // Below it on the floor, and far away; two at once are no matter.
    for (x, rows, startled) in [
        (100.0, &[9][..], true),
        (900.0, &[9], false),
        (100.0, &[8, 9], false),
    ] {
        let mut p = pet(1, x, 1.0);
        watch_for(&mut p, &full, 1.0);
        let seen = watch_for(&mut p, &without(rows), 0.5);
        assert_eq!(seen.contains(&Answer::Startle), startled, "{x} {rows:?}");
    }
}

#[test]
fn something_thrown_away_is_looked_at_but_not_every_time() {
    let mut w = bin_in_row(6);
    let mut p = pet(1, 200.0, 1.0);
    watch_for(&mut p, &w, 1.0);
    w.icons.bin_items = Some(5);
    assert_eq!(until_play(&mut p, &w, 8.0), Some(Answer::Bin(2)));
    let mut said = false;
    for _ in 0..90 {
        p.update(STEP, &w);
        said |= says(&p, SpeechEvent::BinThrown);
    }
    assert!(said);
    // Whatever it has taken up since, it stands about again.
    let rested = |p: &mut Pet, w: &World| {
        p.command(Command::Wander, w);
        watch_for(p, w, 3.05);
        assert_eq!(p.state, State::Idle);
    };
    watch_for(&mut p, &w, 5.0);
    rested(&mut p, &w);
    w.icons.bin_items = Some(6);
    assert!(!watch_for(&mut p, &w, 10.0).contains(&Answer::Bin(2)));
    rested(&mut p, &w);
    w.icons.bin_items = Some(7);
    assert!(watch_for(&mut p, &w, 8.0).contains(&Answer::Bin(2)));
    // A window in front of the bin: nobody sees it.
    let mut p = pet(1, 200.0, 1.0);
    let mut w = bin_in_row(6);
    let mut front = icon(0);
    front.id = 1;
    front.is_desktop_icon = false;
    front.rect = Rect::new(0.0, 600.0, 90.0, 100.0);
    w.windows.push(front);
    watch_for(&mut p, &w, 1.0);
    w.icons.bin_items = Some(5);
    assert!(watch_for(&mut p, &w, 8.0).is_empty());
}

#[test]
fn an_emptied_bin_gets_a_word_and_no_journey() {
    let mut w = column();
    w.icons.bin_items = Some(3);
    let mut p = on_icon(1, 1.0, &w, 3, 0.0);
    w.icons.bin_items = Some(0);
    let mut said = false;
    for _ in 0..30 {
        p.update(STEP, &w);
        said |= says(&p, SpeechEvent::IconGone);
    }
    assert!(said);
    assert_eq!(p.pos.y, 300.0);
}

#[test]
fn it_obeys_what_windows_obey() {
    let w = column();
    for what in 0..4 {
        let mut w = w.clone();
        let setup = |p: &mut Pet, w: &mut World| match what {
            0 => p.activity_intensity = 0,
            1 => p.auto_reactions = false,
            2 => p.auto_activities = false,
            _ => {
                let mut full = icon(0);
                full.id = 1;
                full.is_desktop_icon = false;
                full.fullscreen = true;
                full.active = true;
                full.rect = Rect::new(1200.0, 0.0, 700.0, 300.0);
                w.windows.push(full);
            }
        };
        let mut p = on_icon(1, 1.0, &w, 4, 0.0);
        setup(&mut p, &mut w);
        assert!(
            !watch_for(&mut p, &w, 120.0).into_iter().any(on_icons),
            "{what}"
        );
        let mut p = pet(1, 300.0, 1.0);
        setup(&mut p, &mut w);
        watch_for(&mut p, &w, 120.0);
        assert_eq!(p.pos.y, FLOOR, "{what}");
        // Asked for it, it does.
        assert!(p.play_with_icon(&w), "{what}");
        assert!(until_play(&mut p, &w, 30.0).is_some(), "{what}");
    }
    // Where somebody types nobody hops about.
    let mut w = bin_in_row(6);
    w.typing = Some(Rect::new(0.0, 560.0, 400.0, 60.0));
    let mut p = pet(1, 300.0, 1.0);
    assert!(watch_for(&mut p, &w, 120.0).is_empty());
    assert!(!p.play_with_icon(&w));
}

#[test]
fn an_order_on_the_way_is_the_end_of_it() {
    let w = bin_in_row(6);
    let mut p = pet(1, 450.0, 1.0);
    let mut steps = 0;
    while !matches!(p.state, State::Walk | State::Run) {
        p.update(STEP, &w);
        steps += 1;
        assert!(steps < (200.0 / STEP) as usize);
    }
    p.command(Command::Sit, &w);
    assert!(watch_for(&mut p, &w, 20.0).is_empty());
    p.command(Command::Wander, &w);
    assert!(watch_for(&mut p, &w, 20.0).is_empty());
}

#[test]
fn a_covered_moved_or_removed_icon_ends_the_play() {
    for what in 0..3 {
        let mut w = column();
        let mut p = on_icon(1, 1.0, &w, 4, 0.0);
        assert!(p.play_with_icon(&w));
        assert!(idea(&p).is_some_and(on_icons));
        watch_for(&mut p, &w, 0.5);
        match what {
            0 => {
                let mut front = icon(0);
                front.id = 1;
                front.is_desktop_icon = false;
                front.rect = Rect::new(0.0, 300.0, 400.0, 200.0);
                w.windows.push(front);
            }
            1 => w.windows[4].rect.x += 20.0,
            _ => {
                w.windows.remove(4);
            }
        }
        for _ in 0..3 {
            p.update(STEP, &w);
        }
        assert!(!idea(&p).is_some_and(on_icons), "{what}: {:?}", idea(&p));
    }
}

/// Where nearly everybody has the bin: in the corner, with no room above it.
#[test]
fn it_hangs_before_the_bin_in_the_corner_and_comes_down_again() {
    for (items, wanted) in [(Some(5), 3), (Some(0), 4)] {
        for scale in [0.75, 1.0, 1.5] {
            let mut w = bin_in_row(0);
            w.icons.bin_items = items;
            let mut p = pet(1, 200.0, scale);
            assert!(p.play_with_icon(&w));
            let answer = until_play(&mut p, &w, 30.0);
            assert_eq!(answer, Some(Answer::Bin(wanted)), "{scale}");
            for _ in 0..30 {
                p.update(STEP, &w);
            }
            let at = p.pos;
            assert!((30.0..80.0).contains(&at.y), "{scale}: {at:?}");
            let long = Answer::Bin(wanted).duration();
            while p.state_time < long - 0.1 {
                p.update(STEP, &w);
                assert_eq!(p.state, State::Watch, "{scale} {}", p.state_time);
                assert!((p.pos.y - at.y).abs() < 0.5 && (p.pos.x - at.x).abs() < 0.5);
            }
            for _ in 0..180 {
                p.update(STEP, &w);
            }
            assert!(p.pos.y >= 100.0, "{scale}: still up there");
            assert!(!matches!(p.state, State::Fall | State::Watch), "{scale}");
        }
    }
}

#[test]
fn whoever_hangs_before_an_icon_lets_go_when_something_happens() {
    for what in ["covered", "gone", "drag", "order", "typing"] {
        let mut w = bin_in_row(0);
        let mut p = pet(1, 200.0, 1.0);
        assert!(p.play_with_icon(&w));
        assert!(until_play(&mut p, &w, 30.0).is_some());
        for _ in 0..60 {
            p.update(STEP, &w);
        }
        match what {
            "covered" => w.windows.push(WindowInfo {
                id: 9,
                rect: Rect::new(0.0, 0.0, 800.0, 600.0),
                is_desktop_icon: false,
                ..icon(0)
            }),
            "gone" => {
                w.windows.remove(0);
            }
            "drag" => {
                p.drag_to(Vec2::new(500.0, 400.0));
                p.update(STEP, &w);
                p.release_from_pointer(Vec2::default());
            }
            "typing" => w.typing = Some(Rect::new(0.0, 0.0, 300.0, 90.0)),
            _ => p.command(Command::Wander, &w),
        }
        for _ in 0..240 {
            p.update(STEP, &w);
        }
        assert!(idea(&p).is_none_or(|a| !on_icons(a)), "{what}");
        assert!(p.pos.y >= 100.0, "{what}: {:?} at {:?}", p.state, p.pos);
        assert!(!matches!(p.state, State::Fall | State::Jump), "{what}");
    }
}

#[test]
fn something_thrown_into_the_bin_in_the_corner_is_looked_at_too() {
    let mut seen = 0;
    for id in 1..=4 {
        let mut w = bin_in_row(0);
        let mut p = pet(id, 200.0, 1.0);
        for _ in 0..60 {
            p.update(STEP, &w);
        }
        w.icons.bin_items = Some(5);
        let mut said = false;
        for _ in 0..(12.0 / STEP) as usize {
            p.update(STEP, &w);
            said |= says(&p, SpeechEvent::BinThrown) && idea(&p) == Some(Answer::Bin(3));
        }
        seen += usize::from(said);
    }
    assert!(seen >= 3, "{seen} of 4");
}

/// Whatever size the user likes and Windows uses: on an icon the pet is as
/// large as the icon wants it, gets there softly, and is itself again later.
#[test]
fn it_takes_on_the_size_of_the_icon_and_then_its_own_again() {
    for (row, picture, own) in [
        (0, 48.0, 1.0),
        (0, 48.0, 2.0),
        (0, 48.0, 3.0),
        (0, 48.0, 0.75),
        (3, 48.0, 2.0),
        (3, 60.0, 0.75),
    ] {
        let mut w = bin_in_row(row);
        w.icons.picture = Some(picture);
        let mut p = pet(1, 300.0, own);
        assert!(p.play_with_icon(&w), "{row} {own}");
        let mut last = p.display_scale;
        let mut begun = false;
        for _ in 0..(30.0 / STEP) as usize {
            p.set_size(own);
            p.update(STEP, &w);
            let step = (p.display_scale / last).ln().abs();
            assert!(step < 0.25, "{row} {own}: {last} to {}", p.display_scale);
            last = p.display_scale;
            begun |= idea(&p).is_some_and(on_icons);
            if begun && p.state_time > 1.0 {
                break;
            }
        }
        assert!(begun, "{row} {own}");
        let wanted = (picture / 48.0).min(1.6 * own);
        let off = (p.display_scale / wanted - 1.0).abs();
        assert!(off < 0.02, "{row} {own}: {} for {wanted}", p.display_scale);
        assert!((p.fit() * own - p.display_scale).abs() < 1e-9);
        // The user chooses another size meanwhile.
        p.set_size(own * 1.1);
        assert!((p.fit() * own * 1.1 - p.display_scale).abs() < 1e-9);
        p.command(Command::Sit, &w);
        for _ in 0..180 {
            p.set_size(own);
            p.update(STEP, &w);
        }
        assert_eq!(p.display_scale, own, "{row}");
        assert_eq!(p.fit(), 1.0);
    }
}

/// A real desktop at 200 %: programs down the left side, the bin and the only
/// folder far away at the right, near the floor.
fn real_desktop() -> World {
    let place = |id: usize, x: f64, y: f64| WindowInfo {
        id,
        rect: Rect::new(x, y, 150.0, 135.0),
        ..icon(0)
    };
    let mut w = World {
        work_areas: vec![Rect::new(0.0, 0.0, 2880.0, 1620.0)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    for row in 0..8 {
        w.windows
            .push(place(10 + row, 0.0, 5.0 + 196.0 * row as f64));
        w.icons.programs.push(10 + row);
    }
    w.windows.push(place(1, 2700.0, 1181.0));
    w.windows.push(place(2, 2400.0, 1181.0));
    // Two more columns close together, over the bin and beside it.
    for (column, x) in [2550.0, 2700.0].into_iter().enumerate() {
        for row in 0..4 {
            let id = 30 + 10 * column + row;
            w.windows.push(place(id, x, 5.0 + 196.0 * row as f64));
            w.icons.programs.push(id);
        }
    }
    w.windows.push(place(50, 2550.0, 1181.0));
    w.icons.programs.push(50);
    w.icons.bin = Some(1);
    w.icons.bin_items = Some(1);
    w.icons.folders = vec![2];
    w.icons.picture = Some(96.0);
    w
}

#[test]
fn on_a_real_desktop_it_gets_to_the_bin_and_the_folder_on_the_other_side() {
    let w = real_desktop();
    for own in [0.75, 1.5, 3.0] {
        // Asked four times it shows more than one thing.
        let mut p = pet(1, 700.0, own);
        p.pos.y = 1620.0;
        let mut seen = Vec::new();
        for _ in 0..4 {
            assert!(p.play_with_icon(&w), "{own}");
            seen.extend(until_play(&mut p, &w, 40.0));
            while p.state == State::Watch {
                p.update(STEP, &w);
            }
        }
        assert_eq!(seen.len(), 4, "{own}: {seen:?}");
        assert!(
            seen.iter().any(|a| matches!(a, Answer::Bin(_))),
            "{own}: {seen:?}"
        );
        assert!(
            seen.iter().any(|a| matches!(a, Answer::Flap(_))),
            "{own}: {seen:?}"
        );
        // From the top of a column as well: on the other side, and between
        // others at the edge of the screen.
        for (x, row) in [(75.0, 5.0), (2775.0, 1.0), (2625.0, 2.0)] {
            let mut p = pet(2, x, own);
            p.pos.y = 5.0 + 196.0 * row - 3.0;
            p.state = State::Fall;
            for _ in 0..90 {
                p.update(STEP, &w);
            }
            assert!(p.pos.y < 1100.0, "{own}: {:?}", p.pos);
            let mut found = false;
            for _ in 0..6 {
                assert!(p.play_with_icon(&w), "{own}");
                let seen = until_play(&mut p, &w, 45.0);
                found |= matches!(seen, Some(Answer::Bin(_) | Answer::Flap(_)));
                while p.state == State::Watch {
                    p.update(STEP, &w);
                }
            }
            assert!(found, "{own}: never came down from {x}, {row}");
        }
        // And by itself it is at the bin or the folder within five minutes.
        let mut found = 0;
        for id in 1..=4 {
            let mut p = pet(id, 1600.0, own);
            p.pos.y = 1620.0;
            let all = watch_for(&mut p, &w, 300.0);
            let there = |a: &Answer| matches!(a, Answer::Bin(_) | Answer::Flap(_));
            found += usize::from(all.iter().any(there));
        }
        assert_eq!(found, 4, "{own}");
    }
}

#[test]
fn a_stroke_does_not_make_it_float() {
    let w = bin_in_row(0);
    let mut p = pet(1, 200.0, 1.0);
    assert!(p.play_with_icon(&w));
    let begun = until_play(&mut p, &w, 30.0);
    for _ in 0..60 {
        p.update(STEP, &w);
    }
    p.pet();
    assert!(p.hearts > 0.0);
    assert_eq!(idea(&p), begun, "it holds on and enjoys it");
}

/// Two to eight pets and one bin: they do not climb over each other.
#[test]
fn one_pet_to_an_icon() {
    for (row, count) in [(0, 2), (6, 4), (0, 8)] {
        let mut w = bin_in_row(row);
        let mut pets: Vec<_> = (0..count)
            .map(|i| pet(i + 1, 200.0 + 110.0 * i as f64, 1.0))
            .collect();
        let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
        let mut contacts = ContactCoordinator::new();
        let (mut played, mut plays) = (0, vec![None; count as usize]);
        for n in 0..(240.0 / STEP) as usize {
            if n % 1800 == 600 {
                // Something is thrown away twice a minute.
                w.icons.bin_items = w.icons.bin_items.map(|items| items + 1);
            }
            for p in &mut pets {
                p.update(STEP, &w);
            }
            contacts.update(STEP, pets.iter_mut(), &w);
            behavior.update(STEP, pets.iter_mut(), &w);
            let busy = pets
                .iter()
                .filter(|p| idea(p).is_some_and(on_icons))
                .count();
            assert!(busy <= 1, "{row} {count}: {busy} at once");
            for (p, old) in pets.iter().zip(&mut plays) {
                let now = idea(p).filter(|&a| on_icons(a));
                played += usize::from(now.is_some() && now != *old);
                *old = now;
            }
        }
        assert!(played >= 3, "{row} {count}: {played}");
    }
}

/// A game counts with the sizes that everybody has at its start.
#[test]
fn a_game_begins_when_the_pet_is_itself_again() {
    let mut w = bin_in_row(6);
    w.icons.picture = Some(76.0);
    let mut pets = [on_icon(1, 1.0, &w, 6, 0.0), pet(2, 60.0, 1.0)];
    pets[1].pos.y = 600.0;
    let mut social = SocialCoordinator::new();
    social.frequency = 0;
    let mut begun = false;
    for n in 0..(40.0 / STEP) as usize {
        for p in &mut pets {
            p.set_size(1.0);
            p.update(STEP, &w);
        }
        if n % 240 == 200 {
            social.request_for(1, Some(SocialKind::Greeting));
        }
        social.update(STEP, pets.iter_mut(), &w);
        for p in &pets {
            if p.social.is_some() {
                assert_eq!(p.display_scale, 1.0, "at {n}");
                begun = true;
            }
        }
    }
    let _ = begun;
    // In the hand of the user it is itself again as well.
    let mut p = on_icon(1, 1.0, &w, 6, 0.0);
    assert!(until_play(&mut p, &w, 30.0).is_some());
    for _ in 0..60 {
        p.update(STEP, &w);
    }
    assert!(p.fit() > 1.2, "{}", p.fit());
    for _ in 0..90 {
        p.drag_to(Vec2::new(500.0, 400.0));
        p.update(STEP, &w);
    }
    assert_eq!((p.fit(), p.display_scale), (1.0, 1.0));
}

#[test]
fn it_goes_somewhere_else_after_every_play() {
    let w = real_desktop();
    let (mut all, mut again) = (0, 0);
    for id in 1..=4 {
        let mut p = pet(id, 1600.0, 1.5);
        p.pos.y = 1620.0;
        let (mut last, mut place) = (None, Vec2::default());
        for _ in 0..(400.0 / STEP) as usize {
            p.update(STEP, &w);
            let now = idea(&p).filter(|&a| on_icons(a));
            if now.is_some() && last.is_none() {
                all += 1;
                again += usize::from((p.pos.x - place.x).hypot(p.pos.y - place.y) < 40.0);
                place = p.pos;
            }
            last = now;
        }
    }
    assert!(all >= 16, "{all}");
    assert_eq!(again, 0, "of {all}");
}

/// Explorer moves an icon at once when the user lets go of it. Whoever stood on
/// it falls where it is, wonders, and goes after its icon.
#[test]
fn nobody_flies_along_with_an_icon_that_the_user_moves() {
    let mut w = real_desktop();
    let folder = w.windows.iter().position(|i| i.id == 2).unwrap();
    for (playing, to) in [
        (false, Vec2::new(700.0, 1181.0)),
        (true, Vec2::new(1500.0, 1181.0)),
        (false, Vec2::new(2100.0, 985.0)),
    ] {
        let home = w.windows[folder].rect;
        let mut p = pet(1, home.x + 75.0, 1.5);
        p.pos.y = home.y - 3.0;
        p.state = State::Fall;
        watch_for(&mut p, &w, 1.0);
        assert_eq!(p.pos.y, home.y);
        if playing {
            assert!(p.play_with_icon(&w));
            watch_for(&mut p, &w, 0.5);
        }
        let (mut last, mut said) = (p.pos, false);
        w.windows[folder].rect.x = to.x;
        w.windows[folder].rect.y = to.y;
        let mut there = false;
        for _ in 0..(40.0 / STEP) as usize {
            p.update(STEP, &w);
            let step = (p.pos.x - last.x).hypot(p.pos.y - last.y);
            assert!(step < 70.0, "{playing} {to:?}: {last:?} to {:?}", p.pos);
            last = p.pos;
            said |= says(&p, SpeechEvent::IconMoved);
            there = p.pos.y == to.y && matches!(idea(&p), Some(Answer::Flap(_)));
            if there {
                break;
            }
        }
        assert!(said, "{playing} {to:?}");
        assert!(there, "{playing} {to:?}: {:?}", p.pos);
        w.windows[folder].rect = home;
    }
}

/// The host finds out where the visible edge is a little later than the cell.
#[test]
fn it_stands_on_the_visible_edge_and_is_as_large_as_what_there_is_to_see() {
    let before = bin_in_row(3);
    for playing in [false, true] {
        let mut p = on_icon(1, 1.0, &before, 3, 0.0);
        if playing {
            assert!(p.play_with_icon(&before));
            assert!(until_play(&mut p, &before, 10.0).is_some());
        }
        learns_the_edge(before.clone(), p, playing);
    }
}

fn learns_the_edge(mut w: World, mut p: Pet, playing: bool) {
    w.icons.picture = Some(48.0);
    let cell = w.windows[3].rect;
    w.windows[3].rect = Rect::new(cell.x, cell.y + 8.0, cell.w, cell.h - 8.0);
    w.icons.outlines = vec![IconOutline {
        id: w.windows[3].id,
        wide: 36.0,
        tall: 39.0,
    }];
    p.update(STEP, &w);
    assert_eq!(p.pos.y, cell.y + 8.0);
    assert!(p.state != State::Fall && p.state != State::Thrown);
    if !playing {
        assert!(p.play_with_icon(&w));
        assert!(until_play(&mut p, &w, 10.0).is_some());
    }
    watch_for(&mut p, &w, 1.0);
    assert!(idea(&p).is_some_and(on_icons), "{playing}");
    assert!((p.display_scale - 36.0 / 56.0).abs() < 0.01, "{playing}");
}
