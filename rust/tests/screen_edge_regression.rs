//! Let go of beside the edge of a window, and scenes near the edge of the
//! screen.
use claude_mascot::{
    activities::{self, CATALOG},
    engine::{Command, Pet, Skin, State},
    Rect, Vec2, WindowInfo, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

fn world(windows: &[Rect]) -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        windows: windows
            .iter()
            .enumerate()
            .map(|(id, &rect)| WindowInfo {
                id: id + 1,
                rect,
                title: String::new(),
                active: false,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            })
            .collect(),
        ..World::default()
    }
}

fn pet(at: Vec2, size: f64) -> Pet {
    let mut p = Pet::new(1, Skin::Claude, at);
    p.display_scale = size;
    p.state = State::Idle;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p
}

fn let_go(at: Vec2, size: f64, speed: Vec2, w: &World) -> Pet {
    let mut p = pet(Vec2::new(at.x, at.y - 40.0), size);
    p.update(STEP, w);
    for i in 1..=10 {
        p.drag_to(Vec2::new(at.x, at.y - 40.0 + 4.0 * f64::from(i)));
        p.update(STEP, w);
    }
    p.release_from_pointer(speed);
    p
}

fn run(p: &mut Pet, w: &World, seconds: f64) {
    for _ in 0..(seconds / STEP) as usize {
        p.update(STEP, w);
    }
}

/// As the settings turn it on.
fn hush(p: &mut Pet) {
    let settings = claude_mascot::settings::Settings {
        quiet_mode: true,
        ..Default::default()
    };
    settings.apply_behavior(p);
}

const WINDOW: Rect = Rect::new(600.0, 300.0, 700.0, 500.0);

#[test]
fn let_go_beside_an_edge_it_takes_hold_hangs_and_climbs_up() {
    let w = world(&[WINDOW]);
    for size in [0.75, 1.0, 2.0] {
        let half = 24.0 * size;
        for (x, hung) in [
            (WINDOW.x - half - 20.0 * size, WINDOW.x - half),
            (WINDOW.x - 10.0 * size, WINDOW.x - half),
            (WINDOW.right() + half + 20.0 * size, WINDOW.right() + half),
        ] {
            let mut p = let_go(Vec2::new(x, 600.0), size, Vec2::default(), &w);
            let mut last = p.pos;
            for _ in 0..24 {
                p.update(STEP, &w);
                let step = (p.pos.x - last.x).hypot(p.pos.y - last.y);
                assert!(step < 12.0 * size, "{size} {x}: a jump of {step}");
                last = p.pos;
            }
            assert_eq!(p.state, State::Climb, "{size} {x}");
            assert!((p.pos.x - hung).abs() < 0.01, "{size} {x}: {}", p.pos.x);
            // It hangs there for a moment, and then up it goes.
            let y = p.pos.y;
            run(&mut p, &w, 0.5);
            assert_eq!((p.state, p.pos.y), (State::Climb, y));
            run(&mut p, &w, 14.0);
            assert_eq!(p.pos.y, WINDOW.y, "{size} {x}: {:?}", p.state);
        }
    }
}

#[test]
fn let_go_a_little_below_the_top_or_the_bottom_it_gets_up_too() {
    let w = world(&[WINDOW]);
    for y in [WINDOW.y + 20.0, WINDOW.y + 100.0, WINDOW.bottom() + 50.0] {
        let mut p = let_go(Vec2::new(900.0, y), 1.0, Vec2::default(), &w);
        run(&mut p, &w, 0.5);
        assert_eq!(p.state, State::Climb, "{y}");
        assert!((p.pos.x - 900.0).abs() < 0.01);
        run(&mut p, &w, 14.0);
        assert_eq!(p.pos.y, WINDOW.y, "{y}: {:?}", p.state);
    }
}

#[test]
fn it_only_falls_where_there_is_no_edge_for_it() {
    let falls = |at: Vec2, speed: Vec2, w: &World, set: fn(&mut Pet)| {
        let mut p = let_go(at, 1.0, speed, w);
        set(&mut p);
        for _ in 0..90 {
            p.update(STEP, w);
            assert_ne!(p.state, State::Climb, "{at:?}");
        }
        assert_eq!(p.pos.y, FLOOR, "{at:?}");
    };
    let still = Vec2::default();
    let beside = Vec2::new(WINDOW.x - 30.0, 600.0);
    let one = world(&[WINDOW]);
    let nothing: fn(&mut Pet) = |_| {};
    // The middle of the window, far beside it, a throw.
    falls(Vec2::new(900.0, 560.0), still, &one, nothing);
    falls(Vec2::new(WINDOW.x - 120.0, 600.0), still, &one, nothing);
    falls(beside, Vec2::new(-900.0, -300.0), &one, nothing);
    falls(beside, still, &one, |p| p.auto_reactions = false);
    falls(beside, still, &one, hush);
    // Another window lies over the edge.
    let over = world(&[WINDOW, Rect::new(500.0, 400.0, 200.0, 400.0)]);
    falls(Vec2::new(WINDOW.x - 10.0, 600.0), still, &over, nothing);
    // It would be drawn into the line where the user types.
    let mut typing = world(&[WINDOW]);
    typing.typing = Some(Rect::new(WINDOW.x - 22.0, 560.0, 300.0, 40.0));
    falls(
        Vec2::new(WINDOW.x - 24.0 - 42.0, 600.0),
        still,
        &typing,
        |p| p.facing = 1.0,
    );
    // A window as large as the screen has no edge to be seen.
    let large = world(&[Rect::new(-8.0, -8.0, 1936.0, FLOOR + 16.0)]);
    falls(Vec2::new(30.0, 600.0), still, &large, nothing);
}

/// A little above a place to stand on, beside the edge of another window.
#[test]
fn it_lands_on_what_is_right_below() {
    let low = Rect::new(300.0, 610.0, 280.0, 200.0);
    let w = world(&[WINDOW, low]);
    let mut p = let_go(Vec2::new(565.0, 600.0), 1.0, Vec2::default(), &w);
    for _ in 0..60 {
        p.update(STEP, &w);
        assert_ne!(p.state, State::Climb);
    }
    assert_eq!(p.pos.y, low.y);
}

/// Half of the screen: an edge in the middle, and no room above.
#[test]
fn without_room_above_it_hangs_and_lets_go() {
    let w = world(&[Rect::new(0.0, 0.0, 960.0, FLOOR)]);
    let mut p = let_go(Vec2::new(990.0, 500.0), 1.0, Vec2::default(), &w);
    run(&mut p, &w, 2.0);
    assert_eq!(p.state, State::Climb);
    assert!((p.pos.y - 500.0).abs() < 8.0, "{}", p.pos.y);
    run(&mut p, &w, 3.0);
    assert_eq!(p.pos.y, FLOOR);
    assert_ne!(p.state, State::Climb);
}

#[test]
fn it_hangs_on_when_the_window_moves_and_falls_when_it_closes() {
    let mut w = world(&[WINDOW]);
    let mut p = let_go(Vec2::new(WINDOW.x - 30.0, 600.0), 1.0, Vec2::default(), &w);
    run(&mut p, &w, 0.4);
    let x = p.pos.x;
    for _ in 0..20 {
        w.windows[0].rect.x += 5.0;
        p.update(STEP, &w);
    }
    assert_eq!(p.state, State::Climb);
    assert!((p.pos.x - x - 100.0).abs() < 0.01);
    w.windows.clear();
    run(&mut p, &w, 2.0);
    assert_eq!(p.pos.y, FLOOR);
}

/// How far a scene goes beyond the screen, played as it is now.
fn unseen(p: &Pet, w: &World) -> f64 {
    let Some(id) = p.activity.filter(|_| p.state == State::Activity) else {
        return 0.0;
    };
    let (behind, ahead) = activities::reach(id);
    let (left, right) = if p.facing < 0.0 {
        (ahead, behind)
    } else {
        (behind, ahead)
    };
    let area = w.work_areas[0];
    let s = p.display_scale;
    (area.x - (p.pos.x - left * s)).max(p.pos.x + right * s - area.right())
}

#[test]
fn ideas_and_orders_are_played_where_all_can_be_seen() {
    let w = world(&[]);
    for size in [1.0, 2.0] {
        for spec in &CATALOG {
            for x in [40.0 * size, 1920.0 - 40.0 * size] {
                let mut p = pet(Vec2::new(x, FLOOR), size);
                p.update(STEP, &w);
                p.command(Command::Activity(spec.id), &w);
                let mut played = false;
                for _ in 0..(3.0 / STEP) as usize {
                    p.update(STEP, &w);
                    if p.state == State::Activity {
                        played = true;
                        assert_eq!(p.activity, Some(spec.id.shown()), "{}", spec.slug);
                        assert!(unseen(&p, &w) <= 6.0, "{} at {x}", spec.slug);
                        break;
                    }
                }
                assert!(played, "{} at {x}: {:?}", spec.slug, p.state);
            }
        }
    }
}

/// The way inwards is cut off: then it plays where it stands.
#[test]
fn an_order_is_not_lost_on_the_way() {
    let mut w = world(&[]);
    let wide = CATALOG.iter().find(|spec| {
        let (behind, ahead) = activities::reach(spec.id);
        behind > 100.0 && ahead > 100.0
    });
    let id = wide.unwrap().id;
    let mut p = pet(Vec2::new(40.0, FLOOR), 2.0);
    p.update(STEP, &w);
    p.command(Command::Activity(id), &w);
    run(&mut p, &w, 0.2);
    assert_eq!(p.state, State::Run);
    w.typing = Some(Rect::new(240.0, FLOOR - 60.0, 200.0, 30.0));
    run(&mut p, &w, 0.2);
    assert_eq!((p.state, p.activity), (State::Activity, Some(id)));
}

#[test]
fn a_pet_at_the_edge_goes_inwards_for_its_ideas() {
    let w = world(&[]);
    let mut scenes = 0;
    for id in 1..=12 {
        let mut p = Pet::new(id, Skin::Claude, Vec2::new(40.0, FLOOR));
        p.state = State::Idle;
        p.activity_intensity = 100;
        p.frequencies.wandering = 0;
        p.frequencies.exploration = 0;
        let mut was = false;
        for _ in 0..(120.0 / STEP) as usize {
            p.update(STEP, &w);
            let plays = p.state == State::Activity;
            if plays && !was {
                scenes += 1;
                assert!(
                    unseen(&p, &w) <= 6.0,
                    "{id}: {:?} at {}",
                    p.activity,
                    p.pos.x
                );
                // Back to the edge for the next one.
                p.pos.x = if scenes % 2 == 0 { 40.0 } else { 1880.0 };
                p.state = State::Idle;
            }
            was = p.state == State::Activity;
        }
    }
    assert!(scenes > 24, "only {scenes} scenes");
}
