//! Fireworks: somebody counts down, everybody who has time lights something,
//! and nobody else is disturbed.
use claude_mascot::{
    activities::{ActivityId, Answer},
    dialogue::SpeechEvent,
    engine::{Command, Pet, Skin, State},
    social::SocialCoordinator,
    Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

struct Desk {
    world: World,
    pets: Vec<Pet>,
    social: SocialCoordinator,
    time: f64,
    /// Who lit what, and when.
    lit: Vec<(u64, u8, f64)>,
    said: Vec<(u64, String, f64)>,
}

impl Desk {
    fn new(pets: u64) -> Self {
        let world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        };
        let pets = (0..pets)
            .map(|i| {
                let at = Vec2::new(400.0 + 260.0 * i as f64, FLOOR);
                let mut p = Pet::new(i + 1, Skin::Claude, at);
                p.state = State::Idle;
                p.auto_activities = false;
                p.frequencies.wandering = 0;
                p.frequencies.exploration = 0;
                p.satisfaction = 80.0;
                p
            })
            .collect();
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        Self {
            world,
            pets,
            social,
            time: 0.0,
            lit: Vec::new(),
            said: Vec::new(),
        }
    }

    fn step(&mut self) {
        for p in &mut self.pets {
            p.update(STEP, &self.world);
        }
        self.social.update(STEP, self.pets.iter_mut(), &self.world);
        self.time += STEP;
        for p in &self.pets {
            if let Some(Answer::Firework(way)) = answer(p) {
                if !self.lit.iter().any(|(id, ..)| *id == p.id) {
                    self.lit.push((p.id, way, self.time));
                }
            }
            if let Some(text) = &p.bubble {
                let known = |(id, old, _): &(u64, String, f64)| *id == p.id && old == text;
                if !self.said.iter().any(known) {
                    self.said.push((p.id, text.clone(), self.time));
                }
            }
        }
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / STEP) as usize {
            self.step();
        }
    }

    /// Who counts, from where, and since when.
    fn counter(&self) -> Option<(u64, u8, f64)> {
        self.pets.iter().find_map(|p| match answer(p) {
            Some(Answer::Count(from)) => Some((p.id, from, p.state_time)),
            _ => None,
        })
    }
}

fn answer(p: &Pet) -> Option<Answer> {
    p.watch.filter(|_| p.state == State::Watch).map(|w| w.1)
}

#[test]
fn one_pet_is_enough_and_the_setting_for_games_does_not_matter() {
    let mut desk = Desk::new(1);
    desk.social.enabled = false;
    desk.social.request_fireworks(1);
    desk.run(0.1);
    assert_eq!(desk.counter().map(|c| (c.0, c.1)), Some((1, 3)));
    desk.run(3.5);
    assert_eq!(desk.lit.len(), 1);
    assert!((desk.lit[0].2 - 3.0).abs() < 0.1, "{:?}", desk.lit);
    desk.run(8.0);
    assert_eq!(desk.pets[0].watch, None, "it is over");
    assert!(!desk.said.is_empty(), "not a word about it");
    // The next one is another one.
    let first = desk.lit[0].1;
    desk.lit.clear();
    desk.run(12.0);
    assert!(desk.lit.is_empty(), "once is enough");
    desk.social.request_fireworks(1);
    desk.run(4.0);
    assert_ne!(desk.lit[0].1, first);
}

#[test]
fn friends_light_theirs_one_after_the_other() {
    let mut desk = Desk::new(5);
    desk.social.request_fireworks(3);
    desk.run(2.5);
    assert_eq!(desk.counter().map(|c| c.0), Some(3));
    desk.run(12.0);
    assert_eq!(desk.lit.len(), 5, "{:?}", desk.lit);
    assert_eq!(desk.lit[0].0, 3, "whoever was asked comes first");
    for two in desk.lit.windows(2) {
        assert!(two[1].2 - two[0].2 > 0.4, "{two:?}");
        assert_ne!(two[0].1, two[1].1, "neighbours in time do the same");
    }
}

#[test]
fn whoever_plays_a_scene_or_sleeps_is_left_alone() {
    let mut desk = Desk::new(3);
    let scene = ActivityId::from_slug("lab-science-testing").unwrap();
    desk.pets[1].command(Command::Activity(scene), &desk.world);
    desk.pets[2].command(Command::Sleep, &desk.world);
    desk.social.request_fireworks(1);
    desk.run(4.5);
    assert_eq!(desk.pets[1].activity, Some(scene));
    assert_eq!(desk.pets[2].state, State::Sleep);
    assert_eq!(desk.lit.iter().map(|l| l.0).collect::<Vec<_>>(), [1]);
}

#[test]
fn a_pet_that_cannot_count_says_so() {
    let mut desk = Desk::new(2);
    desk.pets[0].command(Command::Sleep, &desk.world);
    desk.social.request_fireworks(1);
    desk.run(3.5);
    let busy = |(id, text, _): &(u64, String, f64)| {
        *id == 1 && SpeechEvent::SocialSelfBusy.lines().contains(&text.as_str())
    };
    assert!(desk.said.iter().any(busy), "{:?}", desk.said);
    desk.run(12.0);
    assert!(desk.lit.is_empty(), "{:?}", desk.lit);
}

#[test]
fn only_one_counts_and_nobody_goes_on_when_the_pets_are_hidden() {
    let mut desk = Desk::new(3);
    desk.social.request_fireworks(1);
    desk.run(1.0);
    desk.social.request_fireworks(2);
    desk.run(1.0);
    let cards = |desk: &Desk| {
        let count = |p: &&Pet| matches!(answer(p), Some(Answer::Count(_)));
        desk.pets.iter().filter(count).count()
    };
    assert_eq!(cards(&desk), 1);
    assert_eq!(desk.counter().map(|c| c.0), Some(1));
    // The host hides them.
    desk.social.cancel_fireworks();
    desk.social.update(0.0, desk.pets.iter_mut(), &desk.world);
    assert_eq!(cards(&desk), 0);
    desk.run(15.0);
    assert!(desk.lit.is_empty(), "{:?}", desk.lit);
}

#[test]
fn the_new_year_comes_on_time_whoever_counts() {
    let mut desk = Desk::new(3);
    desk.social.new_year(10.0);
    desk.run(4.3);
    let (first, from, _) = desk.counter().unwrap();
    assert_eq!(from, 10);
    // Taken away in the middle of it: a friend goes on at the right figure.
    let i = desk.pets.iter().position(|p| p.id == first).unwrap();
    let at = Vec2::new(desk.pets[i].pos.x, FLOOR - 300.0);
    desk.pets[i].drag_to(at);
    // Nothing else takes its place meanwhile.
    desk.social.request_fireworks(2);
    desk.run(1.2);
    let (second, from, since) = desk.counter().unwrap();
    assert_ne!(second, first);
    assert_eq!(from, 5);
    assert!((f64::from(from) - since - (10.0 - desk.time)).abs() < 0.1);
    desk.run(6.5);
    assert!((desk.lit[0].2 - 10.0).abs() < 0.1, "{:?}", desk.lit);
    let year = |text: &str| text.contains("New Year");
    assert!(
        desk.said.iter().any(|(_, text, _)| year(text)),
        "{:?}",
        desk.said
    );
}

/// As the host does it: it says how much is left in every pass, and hides the
/// pets in between, or stands still.
#[test]
fn the_new_year_goes_on_after_a_moment_out_of_sight() {
    // Hidden from one second to another, and how long the simulation sticks.
    for (hidden, sticks) in [((3.0, 5.5), 0.0), ((0.0, 7.2), 0.0), ((20.0, 20.0), 1.6)] {
        let mut desk = Desk::new(2);
        let (mut clock, mut stuck) = (0.0, false);
        while clock < 13.0 {
            clock += STEP;
            if clock > 4.0 && !stuck {
                clock += sticks;
                stuck = true;
            }
            if (hidden.0..hidden.1).contains(&clock) {
                desk.social.cancel_fireworks();
                desk.social.update(0.0, desk.pets.iter_mut(), &desk.world);
                continue;
            }
            if clock < 10.0 {
                desk.social.new_year(10.0 - clock);
            }
            let before = desk.lit.len();
            desk.step();
            if before == 0 && !desk.lit.is_empty() {
                assert!((clock - 10.0).abs() < 0.2, "{hidden:?} {sticks}: {clock}");
            }
        }
        assert_eq!(desk.lit.len(), 2, "{hidden:?} {sticks}");
    }
}
