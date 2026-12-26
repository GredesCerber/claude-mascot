//! On a window that is dragged, behind the edge of one, and beside a mouse that
//! lies still.
use claude_mascot::{
    activities::Answer,
    engine::{Pet, Skin, State, EDGE_AT, POINTER_AT},
    Rect, Vec2, WindowInfo, World,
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

/// Without walks of its own that could come in between.
fn pet(id: u64, at: Vec2, size: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, at);
    p.display_scale = size;
    p.state = State::Idle;
    p.satisfaction = 80.0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p
}

/// As the settings turn it on: no reactions of its own, no speech.
fn hush(p: &mut Pet) {
    let settings = claude_mascot::settings::Settings {
        quiet_mode: true,
        ..Default::default()
    };
    settings.apply_behavior(p);
}

fn idea(p: &Pet) -> Option<Answer> {
    p.watch.filter(|_| p.state == State::Watch).map(|w| w.1)
}

fn until(p: &mut Pet, w: &World, seconds: f64, what: fn(Answer) -> bool) -> Option<Answer> {
    for _ in 0..(seconds / STEP) as usize {
        p.update(STEP, w);
        if let Some(answer) = idea(p).filter(|&answer| what(answer)) {
            return Some(answer);
        }
    }
    None
}

/// On top of a window, after a second to land.
fn rider(id: u64, w: &World) -> Pet {
    let rect = w.windows[0].rect;
    let mut p = pet(id, Vec2::new(rect.x + 250.0, rect.y - 3.0), 1.0);
    p.state = State::Fall;
    for _ in 0..60 {
        p.update(STEP, w);
    }
    assert_eq!(p.pos.y, rect.y);
    p.state = State::Idle;
    p
}

fn surfs(answer: Answer) -> bool {
    matches!(answer, Answer::Surf(_))
}

#[test]
fn it_surfs_on_a_window_that_is_dragged_and_stops_with_it() {
    for (id, side) in [(1, 1.0), (2, -1.0), (3, 1.0)] {
        let mut w = world();
        w.windows = vec![window(5, Rect::new(700.0, 600.0, 500.0, 300.0))];
        let mut p = rider(id, &w);
        let mut n = 0;
        while !idea(&p).is_some_and(surfs) {
            w.windows[0].rect.x += side * 5.0;
            p.update(STEP, &w);
            n += 1;
            assert!(n < 100, "{id}: {:?}", p.state);
        }
        assert_eq!(p.facing, side);
        for _ in 0..30 {
            w.windows[0].rect.x += side * 3.0;
            let before = p.pos.x;
            p.update(STEP, &w);
            assert!((p.pos.x - before - side * 3.0).abs() < 0.01, "it rides");
        }
        // The window stands still again.
        for _ in 0..40 {
            p.update(STEP, &w);
        }
        assert_eq!(idea(&p), None);
        assert_eq!(until(&mut p, &w, 8.0, surfs), None);
    }
}

#[test]
fn a_shaken_window_makes_it_dizzy() {
    let mut w = world();
    w.windows = vec![window(5, Rect::new(700.0, 600.0, 500.0, 300.0))];
    let mut p = rider(1, &w);
    let mut seen = Vec::new();
    for n in 0..150 {
        // Five times a second to and fro.
        let side = if n / 6 % 2 == 0 { 1.0 } else { -1.0 };
        w.windows[0].rect.x += side * 15.0;
        p.update(STEP, &w);
        if idea(&p) != seen.last().copied() {
            seen.extend(idea(&p));
        }
    }
    assert!(seen.contains(&Answer::Dizzy), "{seen:?}");
}

#[test]
fn it_is_dizzy_for_a_while_after_a_long_ride_too() {
    let mut w = world();
    w.windows = vec![window(5, Rect::new(300.0, 600.0, 500.0, 300.0))];
    let mut p = rider(1, &w);
    for n in 0..360 {
        w.windows[0].rect.x += if n % 200 < 100 { 5.0 } else { -5.0 };
        p.update(STEP, &w);
    }
    assert!(idea(&p).is_some_and(surfs), "{:?}", p.state);
    let mut n = 0;
    while idea(&p) != Some(Answer::Dizzy) {
        w.windows[0].rect.x += if n / 6 % 2 == 0 { 15.0 } else { -15.0 };
        p.update(STEP, &w);
        n += 1;
        assert!(n < 200);
    }
    for _ in 0..210 {
        p.update(STEP, &w);
        assert_eq!(idea(&p), Some(Answer::Dizzy));
    }
    for _ in 0..40 {
        p.update(STEP, &w);
    }
    assert_ne!(idea(&p), Some(Answer::Dizzy));
}

#[test]
fn a_window_that_a_program_moves_is_no_ride() {
    let mut w = world();
    w.windows = vec![window(5, Rect::new(300.0, 600.0, 500.0, 300.0))];
    let mut p = rider(1, &w);
    w.windows[0].rect.x += 700.0;
    for _ in 0..120 {
        p.update(STEP, &w);
        assert!(!idea(&p).is_some_and(surfs));
    }
}

#[test]
fn a_window_that_only_moves_a_little_is_no_ride() {
    let mut w = world();
    w.windows = vec![window(5, Rect::new(700.0, 600.0, 500.0, 300.0))];
    let mut p = rider(1, &w);
    for n in 0..1200 {
        // 100 px, and a rest.
        if n % 120 < 20 {
            w.windows[0].rect.x += if n / 120 % 2 == 0 { 5.0 } else { -5.0 };
        }
        p.update(STEP, &w);
        assert!(!idea(&p).is_some_and(surfs));
        assert_ne!(idea(&p), Some(Answer::Dizzy));
    }
}

fn at_mouse(answer: Answer) -> bool {
    matches!(answer, Answer::Pointer(_))
}

#[test]
fn it_plays_with_a_mouse_that_lies_still_and_jumps_when_it_moves() {
    for (id, size) in [(1, 0.75), (2, 1.0), (3, 2.0)] {
        for from in [700.0, 1300.0] {
            let mut w = world();
            w.cursor = Vec2::new(1000.0, FLOOR - 30.0 * size);
            let mut p = pet(id, Vec2::new(from, FLOOR), size);
            let seen = until(&mut p, &w, 90.0, at_mouse);
            assert!(seen.is_some(), "{id} from {from}");
            let reach = p.pos.x + p.facing * POINTER_AT.0 * size;
            assert!((reach - w.cursor.x).abs() < 1.0, "{reach}");
            for _ in 0..60 {
                p.update(STEP, &w);
            }
            w.cursor.x += 12.0;
            p.update(STEP, &w);
            assert_eq!(idea(&p), Some(Answer::Startle));
        }
    }
}

/// One that lies high above is jumped for, from right below it.
#[test]
fn a_mouse_high_above_is_jumped_for() {
    let mut w = world();
    for (size, height) in [(1.0, 120.0), (1.0, 400.0), (2.0, 500.0)] {
        w.cursor = Vec2::new(1000.0, FLOOR - height);
        let mut p = pet(1, Vec2::new(850.0, FLOOR), size);
        let seen = until(&mut p, &w, 120.0, at_mouse);
        assert_eq!(seen, Some(Answer::Pointer(2)), "{size} {height}");
        assert!((p.pos.x - 1000.0).abs() < 2.0, "{}", p.pos.x);
        w.cursor.x += 30.0;
        p.update(STEP, &w);
        assert_eq!(idea(&p), Some(Answer::Startle));
    }
}

#[test]
fn a_mouse_out_of_reach_or_in_motion_is_left_alone() {
    let mut w = world();
    for height in [4.0, 70.0, 700.0] {
        w.cursor = Vec2::new(1000.0, FLOOR - height);
        let mut p = pet(1, Vec2::new(900.0, FLOOR), 1.0);
        assert_eq!(until(&mut p, &w, 60.0, at_mouse), None, "{height}");
    }
    let mut p = pet(1, Vec2::new(900.0, FLOOR), 1.0);
    for n in 0..3600 {
        w.cursor = Vec2::new(1000.0 + f64::from(n / 200 % 2) * 20.0, FLOOR - 30.0);
        p.update(STEP, &w);
        assert!(!idea(&p).is_some_and(at_mouse));
    }
}

fn hides(answer: Answer) -> bool {
    matches!(answer, Answer::Hide(_))
}

#[test]
fn it_hides_behind_the_edge_of_a_window_that_stands_on_the_floor() {
    for (id, size) in [(1, 0.75), (2, 1.0), (3, 2.0)] {
        for (rect, from) in [
            (Rect::new(960.0, 0.0, 960.0, FLOOR), 700.0),
            (Rect::new(0.0, 0.0, 960.0, FLOOR), 1200.0),
        ] {
            let mut w = world();
            w.windows = vec![window(5, rect)];
            let mut p = pet(id, Vec2::new(from, FLOOR), size);
            assert!(until(&mut p, &w, 120.0, hides).is_some(), "{id} {from}");
            let edge = p.pos.x + p.facing * EDGE_AT * size;
            assert!((edge - 960.0).abs() < 1.0, "{edge}");
            // The window goes away: it stands there in the open.
            for _ in 0..60 {
                p.update(STEP, &w);
            }
            w.windows.clear();
            let startled = until(&mut p, &w, 0.4, |answer| answer == Answer::Startle);
            assert!(startled.is_some());
        }
    }
}

#[test]
fn it_is_found_out_when_the_window_no_longer_hides_it() {
    let behind = Rect::new(960.0, 0.0, 960.0, FLOOR);
    for (n, change) in [
        // Shorter, higher up, or another one in front of it.
        vec![window(5, Rect::new(960.0, 0.0, 960.0, 700.0))],
        vec![window(5, Rect::new(960.0, -200.0, 960.0, FLOOR))],
        vec![
            window(5, behind),
            window(6, Rect::new(0.0, 0.0, 1920.0, FLOOR)),
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = world();
        w.windows = vec![window(5, behind)];
        let mut p = pet(1, Vec2::new(700.0, FLOOR), 1.0);
        assert!(until(&mut p, &w, 120.0, hides).is_some());
        for _ in 0..120 {
            p.update(STEP, &w);
        }
        assert!(idea(&p).is_some_and(hides));
        w.windows = change;
        let startled = until(&mut p, &w, 0.4, |answer| answer == Answer::Startle);
        assert!(startled.is_some(), "{n}");
    }
}

#[test]
fn no_edge_no_hiding() {
    let full = Rect::new(0.0, 0.0, 1920.0, FLOOR);
    let low = Rect::new(960.0, 900.0, 600.0, 140.0);
    let high = Rect::new(960.0, 200.0, 600.0, 500.0);
    for (n, windows) in [
        vec![window(5, full)],
        vec![window(5, high)],
        // Another one in front of the edge.
        vec![
            window(5, Rect::new(960.0, 0.0, 960.0, FLOOR)),
            window(6, full),
        ],
        vec![window(5, Rect::new(960.0, low.y + 100.0, 600.0, 40.0))],
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = world();
        w.windows = windows;
        let mut p = pet(1, Vec2::new(800.0, FLOOR), 1.0);
        assert_eq!(until(&mut p, &w, 90.0, hides), None, "{n}");
    }
}

#[test]
fn it_obeys_the_switches() {
    let off: [fn(&mut Pet); 3] = [
        |p| p.auto_reactions = false,
        hush,
        |p| p.activity_intensity = 0,
    ];
    for (n, off) in off.into_iter().enumerate() {
        let mut w = world();
        w.windows = vec![window(5, Rect::new(960.0, 0.0, 960.0, FLOOR))];
        w.cursor = Vec2::new(700.0, FLOOR - 30.0);
        let any = |answer| hides(answer) || at_mouse(answer);
        let mut p = pet(1, Vec2::new(800.0, FLOOR), 1.0);
        assert!(until(&mut p, &w, 120.0, any).is_some());
        off(&mut p);
        p.update(STEP, &w);
        assert_eq!(idea(&p), None, "{n}");
        assert_eq!(until(&mut p, &w, 60.0, any), None, "{n}");
    }
}
