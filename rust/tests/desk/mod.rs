//! A desktop with pets and a hand that moves them, as in the program.
#![allow(dead_code)]
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    dialogue::SpeechEvent,
    engine::{Pet, Skin, State},
    social::SocialCoordinator,
    Rect, Vec2, World,
};

pub const STEP: f64 = 1.0 / 240.0;
pub const FLOOR: f64 = 1000.0;

pub struct Desk {
    pub world: World,
    pub pets: Vec<Pet>,
    pub contacts: ContactCoordinator,
    pub behavior: BehaviorCoordinator,
    pub social: SocialCoordinator,
}

impl Desk {
    /// Pets in a row, as in the program.
    pub fn new(count: u64, scale: f64) -> Self {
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

    pub fn step(&mut self) {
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

    pub fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / STEP) as usize {
            self.step();
        }
    }

    /// Carry a pet to a place in a third of a second and hold it there.
    pub fn carry(&mut self, who: usize, to: Vec2) {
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

    /// Until this one stands there and does nothing.
    pub fn settle(&mut self, who: usize) {
        for _ in 0..4000 {
            let pet = &self.pets[who];
            if pet.state == State::Idle && pet.social.is_none() {
                return;
            }
            self.hold();
        }
        panic!("{:?} for so long", self.pets[who].state);
    }

    /// A step in which the hand keeps still.
    fn hold(&mut self) {
        for pet in &mut self.pets {
            if pet.dragging {
                pet.drag_to(pet.pos);
            }
        }
        self.step();
    }

    pub fn let_go(&mut self, who: usize) {
        self.pets[who].release_from_pointer(Vec2::default());
    }

    /// From above, so that nobody is shoved on the way.
    pub fn put(&mut self, who: usize, on: usize) {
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

    pub fn stands_on(&self, upper: usize, lower: usize) -> bool {
        let (a, b) = (&self.pets[upper], &self.pets[lower]);
        let storey = 55.0 * a.display_scale.max(b.display_scale);
        a.state == State::Social
            && (a.pos.x - b.pos.x).abs() < 1.0
            && (b.pos.y - a.pos.y - storey).abs() < 2.0
    }
}

/// Whether it says one of these lines.
pub fn is(pet: &Pet, event: SpeechEvent) -> bool {
    pet.bubble
        .as_deref()
        .is_some_and(|line| event.lines().contains(&line))
}
