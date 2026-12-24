//! Towers that the user builds with the mouse.
use claude_mascot::{
    activities::ActivityId,
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 240.0;
const FLOOR: f64 = 1000.0;

struct Desk {
    world: World,
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
}

impl Desk {
    /// Pets in a row, as in the program.
    fn new(count: u64, scale: f64) -> Self {
        let pets = (0..count)
            .map(|i| {
                let at = Vec2::new(300.0 + 170.0 * scale * i as f64, FLOOR);
                let mut pet = Pet::new(i + 1, Skin::Claude, at);
                pet.display_scale = scale;
                pet.state = State::Idle;
                pet.auto_activities = false;
                pet.auto_reactions = false;
                pet
            })
            .collect();
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        Self {
            world: World {
                work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
                cursor: Vec2::new(-5000.0, -5000.0),
                ..World::default()
            },
            pets,
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social,
        }
    }

    fn step(&mut self) {
        for pet in &mut self.pets {
            pet.update(STEP, &self.world);
        }
        self.contacts
            .update(STEP, self.pets.iter_mut(), &self.world);
        self.behavior
            .update(STEP, self.pets.iter_mut(), &self.world);
        self.social.update(STEP, self.pets.iter_mut(), &self.world);
        for pet in &self.pets {
            assert!(pet.pos.x.is_finite() && pet.pos.y.is_finite());
        }
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / STEP) as usize {
            self.step();
        }
    }

    /// Carry a pet to a place in a third of a second and hold it there.
    fn carry(&mut self, who: usize, to: Vec2) {
        let from = self.pets[who].pos;
        for n in 1..=80 {
            let k = f64::from(n) / 80.0;
            let at = Vec2::new(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k);
            self.pets[who].drag_to(at);
            self.step();
        }
        for _ in 0..40 {
            self.pets[who].drag_to(to);
            self.step();
        }
    }

    fn let_go(&mut self, who: usize) {
        self.pets[who].release_from_pointer(Vec2::default());
    }

    /// From above, so that nobody is shoved on the way.
    fn put(&mut self, who: usize, on: usize) {
        let scale = self.pets[on].display_scale;
        let above = |desk: &Self, up: f64| {
            let head = desk.pets[on].pos;
            Vec2::new(head.x + 6.0, head.y - (55.0 + up) * scale)
        };
        let high = above(self, 150.0);
        self.carry(who, Vec2::new(self.pets[who].pos.x, high.y));
        self.carry(who, high);
        self.carry(who, above(self, 25.0));
        self.let_go(who);
        self.run(0.6);
    }

    fn stands_on(&self, upper: usize, lower: usize) -> bool {
        let (a, b) = (&self.pets[upper], &self.pets[lower]);
        let storey = 55.0 * a.display_scale.max(b.display_scale);
        a.state == State::Social
            && (a.pos.x - b.pos.x).abs() < 1.0
            && (b.pos.y - a.pos.y - storey).abs() < 1.0
    }
}

#[test]
fn a_pet_put_on_a_friend_stays_there() {
    for scale in [0.75, 1.0, 1.5, 2.0] {
        let mut desk = Desk::new(2, scale);
        desk.run(0.5);
        desk.put(1, 0);
        assert!(desk.stands_on(1, 0), "size {scale}");
        desk.run(20.0);
        assert!(desk.stands_on(1, 0), "size {scale}: not for long");
    }
}

#[test]
fn let_go_a_little_beside_above_or_below_the_head_is_on_it_too() {
    for (x, y) in [
        (-30.0, 0.0),
        (30.0, -20.0),
        (0.0, -90.0),
        (-10.0, 25.0),
        (12.0, 10.0),
    ] {
        let mut desk = Desk::new(2, 1.5);
        desk.run(0.5);
        let head = desk.pets[0].pos;
        desk.carry(1, Vec2::new(head.x, head.y - 300.0));
        let to = Vec2::new(head.x + x * 1.5, head.y + (y - 55.0) * 1.5);
        desk.carry(1, to);
        desk.let_go(1);
        let mut last = desk.pets[1].pos;
        for _ in 0..240 {
            desk.step();
            let at = desk.pets[1].pos;
            assert!(
                (at.x - last.x).abs() < 6.0 && (at.y - last.y).abs() < 9.0,
                "a jump"
            );
            last = at;
        }
        assert!(desk.stands_on(1, 0), "let go at {x}, {y}");
        assert!(
            (desk.pets[0].pos.x - head.x).abs() < 1.0,
            "the friend was shoved"
        );
    }
}

#[test]
fn beside_a_friend_or_thrown_is_not_on_it() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let head = desk.pets[0].pos;
    desk.carry(1, Vec2::new(head.x + 110.0, head.y - 90.0));
    desk.let_go(1);
    desk.run(1.5);
    assert!(desk.pets.iter().all(|pet| pet.social.is_none()));
    assert!((desk.pets[1].pos.y - FLOOR).abs() < 1.0);

    desk.carry(1, Vec2::new(head.x - 200.0, head.y - 200.0));
    desk.pets[1].release_from_pointer(Vec2::new(900.0, -300.0));
    desk.run(3.0);
    assert!(desk.pets.iter().all(|pet| pet.social.is_none()));
    assert!(desk.pets.iter().all(|pet| (pet.pos.y - FLOOR).abs() < 1.0));
}

#[test]
fn a_tower_of_all_pets_is_built_one_by_one() {
    let mut desk = Desk::new(6, 1.0);
    desk.run(0.5);
    let mut said = Vec::new();
    for upper in 1..6 {
        desk.put(upper, upper - 1);
        for k in 1..=upper {
            assert!(desk.stands_on(k, k - 1), "{k} of {upper}");
        }
        said.push(
            desk.pets
                .iter()
                .filter_map(|p| p.bubble.clone())
                .collect::<Vec<_>>(),
        );
    }
    let has = |lines: &Vec<String>, event: SpeechEvent| {
        lines
            .iter()
            .any(|line| event.lines().contains(&line.as_str()))
    };
    assert!(has(&said[0], SpeechEvent::TowerTop), "{said:?}");
    assert!(has(&said[2], SpeechEvent::TowerHeavy), "{said:?}");
    assert!(has(&said[4], SpeechEvent::TowerAll), "{said:?}");
    assert!(desk.pets.iter().all(|pet| pet.hearts > 0.0), "a feast");
}

#[test]
fn taking_one_out_of_the_middle_lowers_the_rest() {
    let mut desk = Desk::new(5, 1.0);
    desk.run(0.5);
    for upper in 1..5 {
        desk.put(upper, upper - 1);
    }
    desk.carry(2, Vec2::new(1500.0, 500.0));
    desk.run(0.5);
    assert!(desk.stands_on(1, 0) && desk.stands_on(3, 1) && desk.stands_on(4, 3));
    assert!(desk.pets[2].dragging && desk.pets[2].social.is_none());
    desk.let_go(2);
    desk.run(2.0);
    assert!((desk.pets[2].pos.y - FLOOR).abs() < 1.0);
    // And on top again.
    desk.put(2, 4);
    assert!(desk.stands_on(2, 4) && desk.stands_on(1, 0));
}

#[test]
fn without_its_base_a_tower_falls() {
    let mut desk = Desk::new(4, 1.0);
    desk.run(0.5);
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    desk.carry(0, Vec2::new(1500.0, 500.0));
    desk.run(4.0);
    for pet in &desk.pets[1..] {
        assert!(pet.social.is_none());
        assert!((pet.pos.y - FLOOR).abs() < 1.0, "{:?} in the air", pet.pos);
    }
}

#[test]
fn a_tower_of_two_ends_when_one_is_taken() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.carry(1, Vec2::new(1200.0, 500.0));
    assert!(desk.pets[0].social.is_none());
    assert_ne!(desk.pets[0].state, State::Social);
}

#[test]
fn a_click_pets_a_member_and_leaves_the_tower_alone() {
    let mut desk = Desk::new(3, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.put(2, 1);
    for who in 0..3 {
        desk.pets[who].pet();
        assert!(desk.pets[who].hearts > 0.0);
        desk.run(1.0);
        assert!(desk.stands_on(1, 0) && desk.stands_on(2, 1), "after {who}");
    }
}

#[test]
fn a_member_that_gets_a_command_leaves_and_the_rest_stays() {
    let mut desk = Desk::new(4, 1.0);
    desk.run(0.5);
    for upper in 1..4 {
        desk.put(upper, upper - 1);
    }
    let world = desk.world.clone();
    desk.pets[1].command(Command::Sit, &world);
    desk.run(3.0);
    assert!(desk.stands_on(2, 0) && desk.stands_on(3, 2));
    assert!((desk.pets[1].pos.y - FLOOR).abs() < 1.0);
    assert!(desk.pets[1].social.is_none());
}

#[test]
fn a_sleeper_and_a_player_can_carry_too() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let world = desk.world.clone();
    desk.pets[0].command(Command::Sleep, &world);
    desk.run(2.0);
    assert_eq!(desk.pets[0].state, State::Sleep);
    desk.put(1, 0);
    assert!(desk.stands_on(1, 0));
    let line = desk.pets[0].bubble.clone().unwrap();
    assert!(
        SpeechEvent::SatOn.lines().contains(&line.as_str()),
        "{line}"
    );

    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    let scene = ActivityId::from_slug("lab-science-testing").unwrap();
    desk.pets[0].command(Command::Activity(scene), &world);
    desk.run(0.5);
    assert_eq!(desk.pets[0].state, State::Activity);
    desk.put(1, 0);
    assert!(desk.stands_on(1, 0));
    assert!(desk.pets[0].activity.is_none());
}

#[test]
fn a_walker_waits_for_the_friend_over_its_head() {
    let mut desk = Desk::new(2, 1.0);
    desk.run(0.5);
    desk.pets[0].state = State::Walk;
    desk.pets[0].facing = 1.0;
    desk.pets[0].state_time = 0.0;
    let at = desk.pets[0].pos;
    for _ in 0..240 {
        let over = desk.pets[0].pos;
        desk.pets[1].drag_to(Vec2::new(over.x, over.y - 120.0));
        desk.step();
    }
    let walked = (desk.pets[0].pos.x - at.x).abs();
    assert!(walked < 25.0, "it has walked {walked} px away");
}

#[test]
fn a_tower_gets_tired_and_comes_down_by_itself() {
    let mut desk = Desk::new(3, 1.0);
    desk.run(0.5);
    desk.put(1, 0);
    desk.put(2, 1);
    desk.run(40.0);
    assert!(desk.stands_on(1, 0) && desk.stands_on(2, 1));
    let mut tired = false;
    for _ in 0..(20.0 / STEP) as usize {
        desk.step();
        tired |= is(&desk.pets[0], SpeechEvent::TowerTired);
    }
    assert!(tired);
    for pet in &desk.pets {
        assert!(pet.social.is_none());
        assert!((pet.pos.y - FLOOR).abs() < 1.0);
    }
}

fn is(pet: &Pet, event: SpeechEvent) -> bool {
    pet.bubble
        .as_deref()
        .is_some_and(|line| event.lines().contains(&line))
}

#[test]
fn too_low_a_ceiling_is_said_and_nobody_hangs_in_it() {
    let mut desk = Desk::new(4, 2.0);
    desk.world.work_areas[0].y = FLOOR - 360.0;
    desk.world.work_areas[0].h = 360.0;
    desk.run(0.5);
    let mut said = false;
    for upper in 1..4 {
        let head = desk.pets[upper - 1].pos;
        let y = (head.y - 120.0).max(FLOOR - 230.0);
        desk.carry(upper, Vec2::new(head.x, y));
        desk.let_go(upper);
        for _ in 0..480 {
            desk.step();
            said |= desk
                .pets
                .iter()
                .any(|pet| is(pet, SpeechEvent::TowerLowCeiling));
        }
    }
    assert!(said);
    for pet in &desk.pets {
        assert!(pet.pos.y >= FLOOR - 360.0);
        let stands = pet.social.is_some() || (pet.pos.y - FLOOR).abs() < 1.0;
        assert!(stands, "{:?} {:?}", pet.state, pet.pos);
    }
}

/// Anybody is taken, put, thrown, clicked and sent somewhere at any time.
#[test]
fn whatever_the_user_does_nobody_is_left_in_the_air() {
    for seed in 1..=6u64 {
        let mut luck = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut dice = |sides: usize| {
            luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((luck >> 33) as usize) % sides
        };
        let count = 2 + dice(7);
        let mut desk = Desk::new(count as u64, 1.0);
        for pet in &mut desk.pets {
            pet.display_scale = [0.75, 1.0, 1.5][dice(3)];
            pet.auto_reactions = true;
        }
        desk.social.frequency = 50;
        let (mut tallest, world) = (0, desk.world.clone());
        for _ in 0..60 {
            let (a, b) = (dice(count), dice(count));
            match dice(10) {
                0 => {
                    desk.carry(a, Vec2::new(200.0 + dice(1500) as f64, 300.0));
                    let v = Vec2::new(dice(3000) as f64 - 1500.0, -(dice(900) as f64));
                    desk.pets[a].release_from_pointer(v);
                }
                1 => desk.pets[a].pet(),
                2 => desk.pets[a].command([Command::Sit, Command::Wander][dice(2)], &world),
                3 => desk.pets[a].jump(),
                _ if a != b => desk.put(a, b),
                _ => {}
            }
            desk.run(0.1 * dice(12) as f64);
            let up = |pet: &&Pet| pet.pos.y < FLOOR - 30.0 && pet.state == State::Social;
            tallest = tallest.max(desk.pets.iter().filter(up).count());
            let towers = |pet: &&Pet| pet.social.is_some_and(|s| s.kind == SocialKind::Tower);
            assert_ne!(
                desk.pets.iter().filter(towers).count(),
                1,
                "alone in a tower"
            );
        }
        assert!(tallest >= 1, "{seed}: no tower at all");
        // The pets may build one of their own by now.
        desk.social.frequency = 0;
        desk.run(75.0);
        for pet in &desk.pets {
            let down = (pet.pos.y - FLOOR).abs() < 1.0;
            assert!(
                down,
                "{seed}: {:?} {:?} {:?}",
                pet.state, pet.pos, pet.social
            );
        }
    }
}

#[test]
fn put_down_next_to_a_friend_it_is_greeted() {
    let mut desk = Desk::new(2, 1.0);
    for pet in &mut desk.pets {
        pet.auto_reactions = true;
    }
    desk.social.frequency = 50;
    desk.run(0.3);
    let friend = desk.pets[0].pos;
    desk.carry(1, Vec2::new(friend.x + 300.0, friend.y - 200.0));
    desk.carry(1, Vec2::new(friend.x + 100.0, friend.y - 30.0));
    desk.let_go(1);
    let mut met = false;
    for _ in 0..360 {
        desk.step();
        met |= desk.pets[1]
            .social
            .is_some_and(|s| matches!(s.kind, SocialKind::HighFive | SocialKind::Greeting));
    }
    assert!(met);
}
