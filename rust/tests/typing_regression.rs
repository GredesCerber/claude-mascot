//! Pets keep clear of the place where the user types.
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    social::SocialCoordinator,
    Rect, Vec2, WindowInfo, World,
};

const FLOOR: f64 = 700.0;
/// A line of text just above the taskbar.
const ZONE: Rect = Rect {
    x: 700.0,
    y: 620.0,
    w: 500.0,
    h: 100.0,
};

fn world(width: f64) -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, width, FLOOR)],
        cursor: Vec2::new(5.0, 5.0),
        ..World::default()
    }
}

fn typing(width: f64) -> World {
    World {
        typing: Some(ZONE),
        ..world(width)
    }
}

fn pet(id: u64, x: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, FLOOR));
    p.state = State::Idle;
    p
}

struct Desk {
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
}

impl Desk {
    fn new(pets: Vec<Pet>) -> Self {
        Self {
            pets,
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social: SocialCoordinator::new(),
        }
    }

    fn run(&mut self, world: &World, seconds: f64, hz: f64, mut see: impl FnMut(&[Pet])) {
        let dt = 1.0 / hz;
        for _ in 0..(seconds * hz).round() as usize {
            for p in &mut self.pets {
                p.update(dt, world);
            }
            self.contacts.update(dt, &mut self.pets, world);
            self.behavior.update(dt, &mut self.pets, world);
            self.social.update(dt, &mut self.pets, world);
            see(&self.pets);
        }
    }
}

/// The body as the engine measures it.
fn covers(p: &Pet, zone: Rect) -> bool {
    let (w, h) = (38.0 * p.display_scale, 55.0 * p.display_scale);
    p.pos.x - w < zone.right()
        && p.pos.x + w > zone.x
        && p.pos.y - h < zone.bottom()
        && p.pos.y > zone.y
}

#[test]
fn a_pet_in_the_zone_walks_out_to_the_nearer_side_and_stays_out() {
    let w = typing(1920.0);
    let mut desk = Desk::new(vec![pet(1, 800.0)]);
    let (mut turns, mut way, mut x) = (0, 0.0, 800.0);
    let mut out_at = None;
    let mut step = 0;
    desk.run(&w, 60.0, 240.0, |pets| {
        let p = &pets[0];
        let dx = p.pos.x - x;
        x = p.pos.x;
        assert!(dx.abs() <= 150.0 / 240.0 + 1e-9, "no teleport: {dx}");
        if out_at.is_none() {
            if dx != 0.0 && dx.signum() != way {
                turns += 1;
                way = dx.signum();
            }
            if !covers(p, ZONE) {
                out_at = Some(step);
            }
        } else {
            assert!(!covers(p, ZONE), "came back at {x}");
        }
        step += 1;
    });
    assert_eq!(turns, 1, "one committed step");
    assert!(out_at.expect("got out") < 4 * 240);
    assert!(x < ZONE.x, "the nearer side is the left one");
}

#[test]
fn sitting_sleeping_and_scenes_of_their_own_make_way() {
    for state in [State::Sit, State::Sleep, State::Laptop, State::Dance] {
        let w = typing(1920.0);
        let mut p = pet(1, 1100.0);
        p.state = state;
        let mut desk = Desk::new(vec![p]);
        desk.run(&w, 8.0, 240.0, |_| {});
        assert!(!covers(&desk.pets[0], ZONE), "{state:?}");
        assert!(desk.pets[0].pos.x > ZONE.right(), "{state:?}");
    }
}

#[test]
fn a_pet_with_no_room_on_either_side_stays() {
    let w = World {
        typing: Some(Rect::new(10.0, 620.0, 380.0, 100.0)),
        ..world(400.0)
    };
    let mut desk = Desk::new(vec![pet(1, 200.0)]);
    desk.run(&w, 30.0, 240.0, |pets| {
        assert_eq!(pets[0].pos, Vec2::new(200.0, FLOOR));
    });
}

#[test]
fn a_pet_with_no_room_on_a_window_climbs_down() {
    let mut w = world(1920.0);
    w.windows.push(WindowInfo {
        id: 4,
        rect: Rect::new(800.0, 400.0, 260.0, 200.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    w.typing = Some(Rect::new(780.0, 340.0, 300.0, 100.0));
    let mut p = Pet::new(1, Skin::Claude, Vec2::new(930.0, 400.0));
    p.state = State::Idle;
    p.surface = Some(0);
    let mut desk = Desk::new(vec![p]);
    desk.run(&w, 20.0, 240.0, |_| {});
    let p = &desk.pets[0];
    assert_eq!(p.pos.y, FLOOR, "{:?} {:?}", p.state, p.pos);
}

#[test]
fn a_zone_that_appears_on_the_way_ends_the_walk_before_it() {
    let mut w = world(1920.0);
    w.windows.push(WindowInfo {
        id: 4,
        rect: Rect::new(1300.0, 420.0, 300.0, 280.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    let mut p = pet(1, 300.0);
    p.frequencies.exploration = 100;
    p.activity_intensity = 100;
    let mut desk = Desk::new(vec![p]);
    let mut waited = 0;
    while desk.pets[0].state != State::Approach {
        desk.run(&w, 0.25, 240.0, |_| {});
        waited += 1;
        assert!(waited < 4000, "the pet sets off to climb");
    }
    // Between the pet and the window.
    let x = desk.pets[0].pos.x;
    let zone = Rect::new(x + 100.0, 620.0, 100.0, 100.0);
    assert!(zone.right() < 1270.0, "{x}");
    w.typing = Some(zone);
    desk.run(&w, 30.0, 240.0, |pets| {
        assert!(!covers(&pets[0], zone), "{:?}", pets[0].pos);
    });
}

#[test]
fn dragged_and_commanded_pets_are_left_alone() {
    let w = typing(1920.0);
    for command in [
        Command::Sit,
        Command::Sleep,
        Command::Activity(claude_mascot::activities::CATALOG[0].id),
    ] {
        let mut desk = Desk::new(vec![pet(1, 900.0)]);
        desk.pets[0].command(command, &w);
        desk.run(&w, 5.0, 240.0, |pets| assert_eq!(pets[0].pos.x, 900.0));
    }
    let mut desk = Desk::new(vec![pet(1, 900.0)]);
    desk.pets[0].drag_to(Vec2::new(900.0, 660.0));
    desk.run(&w, 5.0, 240.0, |pets| {
        assert_eq!(pets[0].pos, Vec2::new(900.0, 660.0));
    });
    // Put down there, it stays a while before it makes way.
    desk.pets[0].release(Vec2::default());
    desk.run(&w, 4.0, 240.0, |pets| assert_eq!(pets[0].pos.x, 900.0));
    desk.run(&w, 10.0, 240.0, |_| {});
    assert!(!covers(&desk.pets[0], ZONE));
}

#[test]
fn a_command_ends_a_step_aside() {
    let w = typing(1920.0);
    let mut desk = Desk::new(vec![pet(1, 900.0)]);
    desk.run(&w, 0.5, 240.0, |_| {});
    assert_eq!(desk.pets[0].state, State::Walk);
    desk.pets[0].command(Command::Sit, &w);
    let x = desk.pets[0].pos.x;
    desk.run(&w, 10.0, 240.0, |pets| assert_eq!(pets[0].pos.x, x));
}

#[test]
fn several_pets_all_get_out_and_do_not_stay_on_each_other() {
    for count in [3, 8] {
        let w = typing(1920.0);
        let pets = (0..count)
            .map(|i| pet(i as u64 + 1, 740.0 + i as f64 * 55.0))
            .collect();
        let mut desk = Desk::new(pets);
        desk.run(&w, 12.0, 240.0, |_| {});
        for p in &desk.pets {
            assert!(!covers(p, ZONE), "{count}: pet {} at {}", p.id, p.pos.x);
        }
        // Friends may pass or play, but no two stay on each other.
        let mut together = [[0u32; 8]; 8];
        desk.run(&w, 30.0, 240.0, |pets| {
            for (i, a) in pets.iter().enumerate() {
                for (j, b) in pets.iter().enumerate().skip(i + 1) {
                    let on_each_other = a.social.is_none()
                        && (a.pos.y - b.pos.y).abs() < 1.0
                        && (a.pos.x - b.pos.x).abs() < 60.0;
                    together[i][j] = if on_each_other { together[i][j] + 1 } else { 0 };
                    assert!(together[i][j] < 4 * 240, "{count}: {} and {}", a.id, b.id);
                }
            }
        });
    }
}

/// Over several seeds: nothing of their own takes a pet back into the zone.
#[test]
fn no_walk_scene_or_game_of_their_own_enters_the_zone() {
    for seed in [1, 40, 900] {
        let mut w = typing(1920.0);
        w.windows.push(WindowInfo {
            id: 4,
            rect: Rect::new(250.0, 420.0, 300.0, 280.0),
            title: String::new(),
            active: false,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: false,
        });
        let pets = [200.0, 500.0, 1400.0, 1700.0]
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                let mut p = pet(seed + i as u64, x);
                p.activity_intensity = 100;
                p
            })
            .collect();
        let mut desk = Desk::new(pets);
        // A friend may shove a pet a few pixels over the edge, or it comes down
        // from the window so near to it; it steps back.
        let inner = Rect::new(ZONE.x + 8.0, ZONE.y, ZONE.w - 16.0, ZONE.h);
        let mut moved = 0.0;
        let mut last = 200.0;
        desk.run(&w, 60.0, 240.0, |pets| {
            moved += (pets[0].pos.x - last).abs();
            last = pets[0].pos.x;
            for p in pets {
                assert!(
                    !covers(p, inner),
                    "seed {seed}: pet {} {:?} at {:?}",
                    p.id,
                    p.state,
                    p.pos
                );
            }
        });
        assert!(moved > 20.0, "seed {seed}: the pets still live");
    }
}

#[test]
fn pets_go_wherever_they_like_once_the_zone_is_gone() {
    // One company may happen to stay away for four minutes.
    let back = |seed: u64| {
        let mut desk = Desk::new(vec![pet(seed, 800.0), pet(seed + 1, 1100.0)]);
        desk.run(&typing(1920.0), 10.0, 240.0, |_| {});
        let mut back = false;
        desk.run(&world(1920.0), 240.0, 240.0, |pets| {
            back |= pets.iter().any(|p| covers(p, ZONE));
        });
        back
    };
    let came = [1, 11, 21, 31]
        .into_iter()
        .filter(|&seed| back(seed))
        .count();
    assert!(came >= 2, "{came} of 4");
}

#[test]
fn a_step_aside_takes_the_same_way_at_every_frame_rate() {
    let ends: Vec<Vec2> = [30.0, 60.0, 240.0]
        .iter()
        .map(|&hz| {
            let mut desk = Desk::new(vec![pet(1, 820.0)]);
            desk.run(&typing(1920.0), 1.0, hz, |_| {});
            let half = desk.pets[0].pos.x;
            assert!((half - 765.0).abs() < 3.0, "{hz}: {half}");
            desk.run(&typing(1920.0), 4.0, hz, |_| {});
            desk.pets[0].pos
        })
        .collect();
    assert!(ends.iter().all(|&end| end == ends[0]), "{ends:?}");
}
