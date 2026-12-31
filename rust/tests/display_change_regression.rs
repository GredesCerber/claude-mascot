//! A monitor is unplugged or gets another size: pets that keep still are on the
//! floor that is left, and go on with what they do.
use claude_mascot::{
    engine::{Command, Pet, Skin, State},
    social::SocialKind,
    Rect, Vec2, WindowInfo,
};
mod desk;
use desk::{Desk, STEP};

const MAIN: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 1920.0,
    h: 1040.0,
};

/// Work areas before and after, and where a pet stands before.
fn changes() -> [(&'static str, Vec<Rect>, Rect, Vec2); 7] {
    let beside = |x: f64, y: f64| vec![MAIN, Rect::new(x, y, 1920.0, 1040.0)];
    let one = |w: f64, h: f64| Rect::new(0.0, 0.0, w, h);
    let at = Vec2::new;
    [
        ("right", beside(1920.0, 0.0), MAIN, at(3000.0, 1040.0)),
        ("left", beside(-1920.0, 0.0), MAIN, at(-900.0, 1040.0)),
        ("lower", beside(1920.0, 300.0), MAIN, at(3000.0, 1340.0)),
        ("higher", beside(1920.0, -400.0), MAIN, at(3000.0, 640.0)),
        (
            "smaller",
            vec![one(2560.0, 1400.0)],
            MAIN,
            at(2300.0, 1400.0),
        ),
        (
            "bigger",
            vec![MAIN],
            one(2560.0, 1400.0),
            at(1000.0, 1040.0),
        ),
        // Only the height, and only a little: that floor lifts or drops a pet.
        (
            "taller",
            vec![MAIN],
            one(1920.0, 1160.0),
            at(1000.0, 1040.0),
        ),
    ]
}

fn desk(areas: &[Rect], at: Vec2, count: u64) -> Desk {
    let mut desk = Desk::new(count, 1.0);
    desk.world.work_areas = areas.to_vec();
    for (i, pet) in desk.pets.iter_mut().enumerate() {
        pet.pos = Vec2::new(at.x + 150.0 * i as f64, at.y);
        pet.activity_intensity = 0;
    }
    desk.run(0.3);
    desk
}

fn command(desk: &mut Desk, who: usize, command: Command) {
    desk.pets[who].command(command, &desk.world);
    desk.run(0.5);
}

fn on_floor(pet: &Pet, area: Rect) -> bool {
    pet.pos.y == area.bottom() && (area.x + 24.0..=area.right() - 24.0).contains(&pet.pos.x)
}

#[test]
fn a_pet_told_to_sit_sits_on_the_floor_that_is_left() {
    for (name, before, after, at) in changes() {
        let mut desk = desk(&before, at, 2);
        command(&mut desk, 0, Command::Sit);
        command(&mut desk, 1, Command::Sit);
        desk.world.work_areas = vec![after];
        desk.run(3.0);
        for pet in &desk.pets {
            assert_eq!(pet.state, State::Sit, "{name}: {:?}", pet.pos);
            assert!(on_floor(pet, after), "{name}: {:?}", pet.pos);
        }
        // And there it stays.
        desk.run(3.0);
        let place = [desk.pets[0].pos, desk.pets[1].pos];
        desk.run(3.0);
        assert_eq!(place, [desk.pets[0].pos, desk.pets[1].pos], "{name}");
    }
}

#[test]
fn a_sitting_pet_is_lifted_by_a_small_rise_and_sits_again() {
    let mut desk = desk(&[MAIN], Vec2::new(1000.0, 1040.0), 1);
    command(&mut desk, 0, Command::Sit);
    desk.world.work_areas[0].h = 1000.0;
    desk.step();
    assert_eq!(desk.pets[0].state, State::Jump);
    desk.run(3.0);
    assert_eq!(desk.pets[0].state, State::Sit);
    assert_eq!(desk.pets[0].pos, Vec2::new(1000.0, 1000.0));
}

#[test]
fn a_scene_goes_on_where_it_can_be_seen() {
    for (name, before, after, at) in changes() {
        if name == "higher" || name == "bigger" || name == "taller" {
            // Nothing under its feet: it falls.
            continue;
        }
        for scene in [
            Command::Dance,
            Command::Wave,
            Command::Laptop,
            Command::Stretch,
            Command::LookAround,
        ] {
            let mut desk = desk(&before, at, 1);
            command(&mut desk, 0, scene);
            let state = desk.pets[0].state;
            desk.world.work_areas = vec![after];
            desk.step();
            let pet = &desk.pets[0];
            assert!(on_floor(pet, after), "{name}, {scene:?}: {:?}", pet.pos);
            assert_eq!(pet.state, state, "{name}");
        }
        let mut desk = desk(&before, at, 1);
        desk.pets[0].pet();
        desk.step();
        desk.world.work_areas = vec![after];
        desk.step();
        let pet = &desk.pets[0];
        assert_eq!(pet.state, State::Happy, "{name}");
        assert!(on_floor(pet, after), "{name}, happy: {:?}", pet.pos);
    }
}

#[test]
fn a_game_ends_with_its_monitor() {
    for (name, before, after, at) in changes() {
        let mut desk = desk(&before, at, 2);
        desk.social.request_for(1, Some(SocialKind::DanceTogether));
        desk.run(1.0);
        assert!(desk.pets.iter().all(|pet| pet.state == State::Social));
        desk.world.work_areas = vec![after];
        desk.run(0.1);
        for pet in &desk.pets {
            let seen = (after.x..=after.right()).contains(&pet.pos.x);
            assert!(seen, "{name}: {:?} at {:?}", pet.state, pet.pos);
        }
        desk.run(1.0);
        assert!(desk.pets.iter().all(|pet| pet.pos.y == after.bottom()));
    }
}

/// Two told to sit: one on a window of the second monitor, one on its floor.
fn on_a_window() -> Desk {
    let areas = [MAIN, Rect::new(1920.0, 0.0, 1920.0, 1040.0)];
    let mut desk = desk(&areas, Vec2::new(2600.0, 1040.0), 2);
    desk.world.windows = vec![WindowInfo {
        id: 5,
        rect: Rect::new(2300.0, 600.0, 900.0, 300.0),
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }];
    desk.pets[0].pos.y = 590.0;
    desk.pets[0].state = State::Fall;
    desk.run(1.5);
    command(&mut desk, 0, Command::Sit);
    command(&mut desk, 1, Command::Sit);
    let [a, b] = &desk.pets[..] else { panic!() };
    assert_eq!((a.pos, a.surface), (Vec2::new(2600.0, 600.0), Some(0)));
    assert_eq!((b.pos, b.surface), (Vec2::new(2750.0, 1040.0), None));
    desk
}

#[test]
fn nobody_who_sits_moves_while_nothing_changes() {
    let mut desk = on_a_window();
    let places = [desk.pets[0].pos, desk.pets[1].pos];
    for _ in 0..(20.0 / STEP) as usize {
        desk.step();
        assert_eq!(places, [desk.pets[0].pos, desk.pets[1].pos]);
        assert!(desk.pets.iter().all(|pet| pet.state == State::Sit));
    }
}

#[test]
fn a_seat_on_a_window_that_closes_is_taken_on_the_floor() {
    for unplugged in [false, true] {
        let mut desk = on_a_window();
        desk.pets.truncate(1);
        desk.world.windows.clear();
        if unplugged {
            desk.world.work_areas.truncate(1);
        }
        desk.run(4.0);
        let area = *desk.world.work_areas.last().unwrap();
        let pet = &desk.pets[0];
        assert_eq!(pet.state, State::Sit, "{unplugged}");
        assert!(on_floor(pet, area), "{unplugged}: {:?}", pet.pos);
        assert!(unplugged || pet.pos.x == 2600.0);
    }
}

#[test]
fn a_seat_on_a_window_that_shrinks_is_taken_on_the_floor() {
    for (order, state) in [(Command::Sit, State::Sit), (Command::Sleep, State::Sleep)] {
        let mut desk = on_a_window();
        desk.pets.truncate(1);
        command(&mut desk, 0, order);
        assert_eq!(desk.pets[0].surface, Some(0));
        // Still under its feet, then not any more.
        desk.world.windows[0].rect.w = 500.0;
        desk.run(1.0);
        let pet = &desk.pets[0];
        assert_eq!((pet.state, pet.pos), (state, Vec2::new(2600.0, 600.0)));
        desk.world.windows[0].rect.w = 200.0;
        desk.run(4.0);
        let pet = &desk.pets[0];
        assert_eq!((pet.state, pet.pos), (state, Vec2::new(2600.0, 1040.0)));
    }
}

#[test]
fn a_seat_on_a_window_that_leaves_the_screen_is_taken_on_the_floor() {
    let mut desk = on_a_window();
    desk.pets.truncate(1);
    // Its passenger does not leave the screen with it.
    for _ in 0..240 {
        desk.world.windows[0].rect.x += 10.0;
        desk.step();
    }
    desk.run(4.0);
    let pet = &desk.pets[0];
    assert_eq!((pet.state, pet.surface), (State::Sit, None));
    assert!(on_floor(pet, desk.world.work_areas[1]), "{:?}", pet.pos);
}

#[test]
fn a_sitting_pet_that_is_pushed_over_the_border_falls_to_the_lower_floor() {
    let areas = [MAIN, Rect::new(1920.0, 300.0, 1920.0, 1040.0)];
    let mut desk = desk(&areas, Vec2::new(1905.0, 1040.0), 1);
    command(&mut desk, 0, Command::Sit);
    // A friend that stands too close pushes it.
    let mut friend = Pet::new(2, Skin::Claude, Vec2::new(1870.0, 1040.0));
    friend.state = State::Idle;
    friend.auto_activities = false;
    desk.pets.push(friend);
    let mut before = desk.pets[0].pos.y;
    for _ in 0..(4.0 / STEP) as usize {
        desk.step();
        let now = desk.pets[0].pos.y;
        assert!(now - before < 20.0, "{before} to {now} at once");
        before = now;
    }
    let pet = &desk.pets[0];
    assert_eq!((pet.state, pet.pos.y), (State::Sit, 1340.0));
}
