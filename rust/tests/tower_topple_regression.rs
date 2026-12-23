//! A tower that breaks topples: nobody hangs in the air or lives on a head.
use claude_mascot::{
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialMotion},
    Rect, Vec2, WindowInfo, World,
};

const STEP: f64 = 1.0 / 120.0;
const FLOOR: f64 = 1040.0;
/// Everybody stands again after so many seconds.
const LIMIT: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Break {
    BaseCalled,
    BaseDragged,
    MiddleCalled,
    MiddleDragged,
    WindowClosed,
    WindowMoved,
}

struct Scene {
    world: World,
    pets: Vec<Pet>,
    social: SocialCoordinator,
    contacts: ContactCoordinator,
}

fn window(rect: Rect) -> WindowInfo {
    WindowInfo {
        id: 7,
        rect,
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }
}

impl Scene {
    /// Pets side by side around `x`, on a window if there is one.
    fn new(sizes: &[f64], x: f64, on: Option<Rect>) -> Self {
        let mut world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        };
        world.windows.extend(on.map(window));
        let ground = on.map_or(FLOOR, |rect| rect.y);
        let mut at = x;
        let pets = sizes.iter().enumerate().map(|(i, &size)| {
            let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(at, ground));
            at += 39.0 * (size + sizes.get(i + 1).copied().unwrap_or(1.0));
            p.state = State::Idle;
            p.display_scale = size;
            p.auto_activities = false;
            p.auto_reactions = false;
            p.activity_intensity = 0;
            p.frequencies.wandering = 0;
            p.frequencies.exploration = 0;
            p
        });
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        let mut scene = Self {
            pets: pets.collect(),
            world,
            social,
            contacts: ContactCoordinator::new(),
        };
        if on.is_some() {
            // Let them find the window under their feet.
            for p in &mut scene.pets {
                p.state = State::Fall;
                p.pos.y -= 2.0;
            }
            for _ in 0..240 {
                scene.step();
            }
        }
        scene
    }

    fn step(&mut self) {
        for p in &mut self.pets {
            p.update(STEP, &self.world);
        }
        self.contacts
            .update(STEP, self.pets.iter_mut(), &self.world);
        self.social.update(STEP, self.pets.iter_mut(), &self.world);
    }

    fn perched(&self) -> usize {
        let up = |p: &&Pet| matches!(p.social_motion, Some(SocialMotion::Perch { .. }));
        self.pets.iter().filter(up).count()
    }

    /// The tower from the ground up, once it stands.
    fn build(&mut self, what: &str) -> Vec<usize> {
        self.social.request_tower(Some(1));
        self.social.update(0.0, self.pets.iter_mut(), &self.world);
        assert_eq!(self.social.stats.started, 1, "{what}: no tower");
        for _ in 0..(20.0 / STEP) as usize {
            self.step();
            if self.perched() + 1 == self.pets.len() {
                break;
            }
        }
        assert_eq!(self.perched() + 1, self.pets.len(), "{what}: not finished");
        for _ in 0..60 {
            self.step();
        }
        let mut order: Vec<_> = (0..self.pets.len()).collect();
        order.sort_by(|&a, &b| self.pets[b].pos.y.total_cmp(&self.pets[a].pos.y));
        order
    }

    fn stands(&self, p: &Pet) -> bool {
        let air = matches!(
            p.state,
            State::Fall | State::Jump | State::Thrown | State::Dizzy | State::Land
        );
        let on_floor = (p.pos.y - FLOOR).abs() <= 1.5;
        let on_window = self.world.windows.iter().any(|w| {
            (p.pos.y - w.rect.y).abs() <= 1.5
                && p.pos.x >= w.rect.x - 40.0
                && p.pos.x <= w.rect.right() + 40.0
        });
        !air && !p.dragging && (on_floor || on_window)
    }

    /// Breaks the tower and waits. Returns the seconds until all stand.
    fn run(&mut self, how: Break, what: &str) -> f64 {
        let order = self.build(what);
        let middle = order[order.len() / 2];
        let hand = match how {
            Break::BaseDragged => Some(order[0]),
            Break::MiddleDragged => Some(middle),
            _ => None,
        };
        match how {
            Break::BaseCalled => self.pets[order[0]].command(Command::Wander, &self.world),
            Break::MiddleCalled => self.pets[middle].command(Command::Wander, &self.world),
            Break::WindowClosed => self.world.windows.clear(),
            Break::WindowMoved => self.world.windows[0].rect.x += 24.0,
            _ => {}
        }
        let from = hand.map(|i| self.pets[i].pos);
        let mut since = None;
        let area = self.world.work_areas[0];
        let right = self.pets[order[0]].pos.x < area.x + area.w / 2.0;
        let away = if right { 1.0 } else { -1.0 };
        let pull = (area.w / 2.0 - 40.0).min(260.0);
        for n in 0..((LIMIT + 1.0) / STEP) as usize {
            let t = n as f64 * STEP;
            if let (Some(i), Some(from)) = (hand, from) {
                if t < 0.8 {
                    let u = (t / 0.3).min(1.0);
                    let feet = Vec2::new(from.x + away * pull * u, from.y - 30.0 * u);
                    let grip = Vec2::new(feet.x, feet.y - 40.0);
                    self.pets[i].drag_from_pointer(feet, grip, Vec2::default());
                } else if self.pets[i].dragging {
                    self.pets[i].release_from_pointer(Vec2::default());
                }
            }
            self.step();
            if n == 0 {
                assert_eq!(self.perched(), 0, "{what}: still a tower");
            }
            if self.pets.iter().all(|p| self.stands(p)) {
                since = since.or(Some(t));
            } else {
                since = None;
            }
        }
        let places: Vec<_> = self
            .pets
            .iter()
            .map(|p| (p.id, p.state, p.pos.x.round(), p.pos.y.round()))
            .collect();
        let Some(since) = since else {
            panic!("{what}: not everybody stands: {places:?}");
        };
        assert!(since <= LIMIT, "{what}: only after {since:.2} s");
        for (i, a) in self.pets.iter().enumerate() {
            for b in &self.pets[i + 1..] {
                let wide = 38.0 * (a.display_scale + b.display_scale);
                let apart = (a.pos.x - b.pos.x).abs() >= wide - 1.5;
                let above = (a.pos.y - b.pos.y).abs() >= 50.0;
                assert!(apart || above, "{what}: {} in {}: {places:?}", a.id, b.id);
            }
        }
        since
    }
}

const ON_THE_FLOOR: [Break; 4] = [
    Break::BaseCalled,
    Break::BaseDragged,
    Break::MiddleCalled,
    Break::MiddleDragged,
];

#[test]
fn a_broken_tower_of_two_to_eight_stands_on_the_floor_again() {
    for n in 2..=8 {
        for how in ON_THE_FLOOR {
            let sizes = vec![1.0; n];
            Scene::new(&sizes, 600.0, None).run(how, &format!("{n} pets, {how:?}"));
        }
    }
}

#[test]
fn pets_of_all_sizes_come_down_too() {
    let sizes: [&[f64]; 5] = [
        &[1.0, 1.5, 0.75, 1.0],
        &[0.75; 6],
        &[1.5; 4],
        &[2.0, 1.0, 1.0],
        &[0.75, 1.0, 1.5],
    ];
    for sizes in sizes {
        for how in ON_THE_FLOOR {
            Scene::new(sizes, 600.0, None).run(how, &format!("{sizes:?}, {how:?}"));
        }
    }
}

#[test]
fn a_wall_beside_the_tower_does_not_hold_anybody_up() {
    // The lowest of two stands right at the wall.
    for x in [38.0, 1882.0 - 78.0] {
        for how in ON_THE_FLOOR {
            let mut scene = Scene::new(&[1.0; 2], x, None);
            if x > 960.0 {
                (scene.pets[0].pos.x, scene.pets[1].pos.x) = (1882.0, 1804.0);
            }
            scene.run(how, &format!("two at {x}, {how:?}"));
        }
    }
    // Between two walls there is hardly room for all of them side by side.
    for n in [3, 5, 6] {
        for how in ON_THE_FLOOR {
            let mut scene = Scene::new(&vec![1.0; n], 300.0 + 38.0 + 40.0, None);
            let wide = 78.0 * n as f64 + 80.0;
            scene.world.work_areas = vec![Rect::new(300.0, 0.0, wide, FLOOR)];
            scene.run(how, &format!("{n} between walls {wide} apart, {how:?}"));
        }
    }
}

#[test]
fn a_tower_on_a_window_comes_down_wherever_the_window_goes() {
    for n in [2, 3, 5] {
        // Hardly wider than the pets that built it.
        for spare in [30.0, 400.0] {
            for how in [
                Break::BaseCalled,
                Break::BaseDragged,
                Break::MiddleDragged,
                Break::WindowClosed,
                Break::WindowMoved,
            ] {
                let sizes = vec![1.0; n];
                let wide = (78.0 * n as f64 + spare).max(290.0);
                let rect = Rect::new(700.0, 700.0, wide, 250.0);
                Scene::new(&sizes, 740.0, Some(rect)).run(how, &format!("{n} on {wide}, {how:?}"));
            }
        }
    }
}

#[test]
fn toppling_is_the_same_every_time_and_goes_to_both_sides() {
    let run = || {
        let mut scene = Scene::new(&[1.0; 5], 600.0, None);
        scene.run(Break::BaseCalled, "five");
        scene.pets.iter().map(|p| p.pos.x).collect::<Vec<_>>()
    };
    let places = run();
    assert_eq!(places, run());
    // The one in the middle was the lowest.
    let left = places.iter().filter(|x| **x < places[2]).count();
    assert!((1..=3).contains(&left), "{places:?}");
}

#[test]
fn a_pet_that_drops_onto_a_head_slides_off_it() {
    for dx in [-20.0, 0.0, 20.0] {
        let mut scene = Scene::new(&[1.0; 2], 600.0, None);
        scene.pets[1].state = State::Fall;
        scene.pets[1].pos = Vec2::new(600.0 + dx, 800.0);
        for _ in 0..(3.0 / STEP) as usize {
            let before = scene.pets[1].pos;
            scene.step();
            let way = (scene.pets[1].pos.x - before.x).abs();
            assert!(way < 12.0, "{dx}: jumps {way:.1} px aside");
        }
        assert!(
            scene.stands(&scene.pets[1]),
            "{dx}: {:?}",
            scene.pets[1].state
        );
    }
}

/// After a good tower eight pets come down on a wide and on a narrow place.
/// Nobody stays in the air or inside a friend, and nobody is put elsewhere.
#[test]
fn eight_dismount_softly_on_wide_and_narrow_ground() {
    for (n, wide) in [(8, 1920.0), (8, 78.0 * 8.0 + 60.0), (5, 78.0 * 5.0 + 60.0)] {
        let sizes = vec![1.0; n];
        let mut scene = Scene::new(&sizes, 660.0, None);
        scene.world.work_areas = vec![Rect::new(960.0 - wide / 2.0, 0.0, wide, FLOOR)];
        let left = scene.world.work_areas[0].x;
        for (i, p) in scene.pets.iter_mut().enumerate() {
            p.pos.x = left + (wide - 78.0 * n as f64) / 2.0 + 39.0 + 78.0 * i as f64;
        }
        let what = format!("{n} on {wide}");
        scene.build(&what);
        let (mut done, mut calm) = (None, 0);
        for tick in 0..(16.0 / STEP) as usize {
            let before: Vec<_> = scene.pets.iter().map(|p| p.pos).collect();
            let speed: Vec<_> = scene.pets.iter().map(|p| p.vel.x.abs()).collect();
            scene.step();
            let t = tick as f64 * STEP;
            for ((p, old), v) in scene.pets.iter().zip(&before).zip(&speed) {
                // What the body does by itself, and five pixels per step.
                let own = v.max(p.vel.x.abs()) * STEP;
                let way = (p.pos.x - old.x).abs();
                assert!(
                    way <= own + 5.0,
                    "{what} at {t:.2}: {} put aside by {way:.1}",
                    p.id
                );
            }
            if scene.social.stats.completed > 0 {
                done = done.or(Some(t));
            }
            calm = if scene.pets.iter().all(|p| scene.stands(p)) {
                calm + 1
            } else {
                0
            };
            if done.is_some_and(|at| t > at + 5.0) {
                assert!(calm > 0, "{what}: somebody is still in the air");
                break;
            }
        }
        assert!(done.is_some(), "{what}: never finished");
        for (i, a) in scene.pets.iter().enumerate() {
            for b in &scene.pets[i + 1..] {
                let gap = (a.pos.x - b.pos.x).abs();
                assert!(gap >= 74.5, "{what}: {} in {} by {gap:.1}", a.id, b.id);
            }
        }
    }
}

/// Somebody rests on a window, right at its edge, and a friend drops on its
/// head. The friend has to make way: nobody is shoved out of its bed, and
/// nobody off its window.
#[test]
fn a_pet_that_drops_onto_a_resting_one_makes_way_itself() {
    let rect = Rect::new(700.0, 700.0, 500.0, 250.0);
    let mut faults = Vec::new();
    for state in [State::Sleep, State::Sit, State::Idle] {
        for (low, high) in [(1.0, 1.0), (0.75, 2.0), (2.0, 0.75)] {
            // Half over the edge, just on the window, and in the middle.
            for place in [-20.0 * low, 0.0, 38.0 * low, 250.0] {
                for side in [1.0, -1.0] {
                    for dx in [-24.0, -1.0, 1.0, 24.0] {
                        let x = if side > 0.0 {
                            rect.x + place
                        } else {
                            rect.right() - place
                        };
                        let mut scene = Scene::new(&[low, high], x, None);
                        scene.world.windows.push(window(rect));
                        for p in &mut scene.pets {
                            p.state = State::Fall;
                            p.pos.y = rect.y - 2.0;
                        }
                        scene.pets[1].pos = Vec2::new(300.0, FLOOR);
                        for _ in 0..240 {
                            scene.step();
                        }
                        let world = scene.world.clone();
                        match state {
                            State::Sleep => scene.pets[0].command(Command::Sleep, &world),
                            State::Sit => scene.pets[0].command(Command::Sit, &world),
                            _ => {}
                        }
                        scene.step();
                        assert_eq!(scene.pets[0].state, state);
                        let bed = scene.pets[0].pos;
                        assert!((bed.y - rect.y).abs() < 0.01 && (bed.x - x).abs() < 0.01);
                        scene.pets[1].state = State::Fall;
                        scene.pets[1].vel = Vec2::default();
                        scene.pets[1].pos = Vec2::new(x + dx, 500.0);
                        let what = format!("{state:?} {low} {high}, {place} from {side}, {dx}");
                        let mut off = 0.0_f64;
                        for _ in 0..(4.0 / STEP) as usize {
                            scene.step();
                            let p = &scene.pets[0];
                            off = off.max((p.pos.x - bed.x).abs());
                            if p.pos.y != bed.y {
                                faults.push(format!("{what}: off the window"));
                                break;
                            }
                        }
                        if off > 1.0 && state != State::Idle {
                            faults.push(format!("{what}: shoved by {off:.0}"));
                        }
                        if !scene.stands(&scene.pets[1]) {
                            faults.push(format!("{what}: the other one does not stand"));
                        }
                    }
                }
            }
        }
    }
    let n = faults.len();
    let few: Vec<_> = faults.iter().step_by(1 + n / 40).collect();
    assert!(faults.is_empty(), "{n} faults: {few:#?}");
}

/// Between two walls with no room on either side of the bed there is no other
/// way: the sleeper moves over.
#[test]
fn a_sleeper_moves_over_if_there_is_no_other_way() {
    for dx in [-20.0, 0.0, 20.0] {
        let mut scene = Scene::new(&[1.0; 2], 80.0, None);
        scene.world.work_areas = vec![Rect::new(0.0, 0.0, 160.0, FLOOR)];
        let world = scene.world.clone();
        scene.pets[0].command(Command::Sleep, &world);
        scene.pets[1].state = State::Fall;
        scene.pets[1].pos = Vec2::new(80.0 + dx, 880.0);
        for _ in 0..(4.0 / STEP) as usize {
            scene.step();
        }
        let [low, high] = &scene.pets[..] else {
            unreachable!()
        };
        assert_eq!(low.state, State::Sleep);
        assert!(scene.stands(high), "{dx}: {:?}", high.state);
        let gap = (low.pos.x - high.pos.x).abs();
        assert!(gap >= 74.5, "{dx}: {gap:.1} apart");
    }
}

/// A pet that drops into the gap between a friend and another one at the wall
/// is not held up there, pushed from one to the other for ever.
#[test]
fn nobody_stays_wedged_between_two_heads() {
    for gap in [80.0, 100.0, 124.0, 140.0] {
        for sizes in [[1.0, 1.25, 1.0], [1.0, 1.0, 1.5], [1.5, 1.0, 0.75]] {
            for dx in [0.2, 0.5, 0.8] {
                let mut scene = Scene::new(&sizes, 600.0, None);
                let wall = 1920.0 - 24.0 * sizes[1];
                scene.pets[1].pos.x = wall;
                scene.pets[0].pos.x = wall - gap;
                scene.pets[2].pos = Vec2::new(wall - gap * (1.0 - dx), 800.0);
                scene.pets[2].state = State::Fall;
                for _ in 0..(5.0 / STEP) as usize {
                    scene.step();
                }
                for p in &scene.pets {
                    let at = (p.id, p.state, p.pos.x.round(), p.pos.y.round());
                    assert!(scene.stands(p), "{gap} {sizes:?} {dx}: {at:?}");
                }
            }
        }
    }
}
