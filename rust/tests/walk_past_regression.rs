//! Pets that walk get past each other. Nobody is shoved along by a friend.
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};
use std::collections::BTreeMap;

const FLOOR: f64 = 1000.0;
const HZ: f64 = 240.0;

fn world(width: f64) -> World {
    World {
        work_areas: vec![Rect::new(0.0, 0.0, width, FLOOR)],
        cursor: Vec2::new(5.0, 5.0),
        ..World::default()
    }
}

struct Desk {
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
}

/// How far standing pets were moved by the bodies of others, by who and whom.
#[derive(Default)]
struct Shoves {
    px: f64,
    steps: usize,
    kinds: BTreeMap<String, f64>,
}

impl Desk {
    fn company(count: usize, width: f64, seed: u64) -> Self {
        let step = width / (count as f64 + 1.0);
        Self {
            pets: (0..count)
                .map(|i| {
                    let x = step * (i as f64 + 1.0);
                    let mut p = Pet::new(seed * 100 + i as u64, Skin::Claude, Vec2::new(x, FLOOR));
                    p.state = State::Idle;
                    p
                })
                .collect(),
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social: SocialCoordinator::new(),
        }
    }

    fn step(&mut self, world: &World, shoves: &mut Shoves) {
        let dt = 1.0 / HZ;
        for p in &mut self.pets {
            p.update(dt, world);
        }
        let before: Vec<_> = self.pets.iter().map(|p| (p.pos, label(p))).collect();
        self.contacts.update(dt, &mut self.pets, world);
        for (i, p) in self.pets.iter().enumerate() {
            let (was, me) = &before[i];
            let moved = (p.pos.x - was.x).abs();
            if moved < 0.001 || was.y < FLOOR - 1.0 {
                continue;
            }
            let near = (0..before.len())
                .filter(|&j| j != i)
                .min_by(|&a, &b| {
                    let d = |j: usize| (before[j].0.x - was.x).hypot(before[j].0.y - was.y);
                    d(a).total_cmp(&d(b))
                })
                .unwrap();
            shoves.px += moved;
            shoves.steps += 1;
            *shoves
                .kinds
                .entry(format!("{me} by {}", before[near].1))
                .or_default() += moved;
        }
        self.behavior.update(dt, &mut self.pets, world);
        self.social.update(dt, &mut self.pets, world);
    }
}

fn label(p: &Pet) -> String {
    match p.social {
        Some(s) => format!("{:?}/{:?}", p.state, s.kind),
        None => format!("{:?}", p.state),
    }
}

/// Two pets, the first of which runs at the second.
fn run_at(friend: State, scale: f64, width: f64) -> (Desk, Shoves, bool) {
    let w = world(width);
    let mut desk = Desk::company(2, width, 7);
    for p in &mut desk.pets {
        p.display_scale = scale;
        p.auto_activities = false;
        p.auto_reactions = false;
    }
    let from = 60.0 * scale;
    desk.pets[0].pos.x = from;
    desk.pets[0].facing = 1.0;
    desk.pets[0].state = State::Run;
    desk.pets[1].pos.x = from + 260.0 * scale;
    desk.pets[1].state = friend;
    let mut shoves = Shoves::default();
    let mut leapt = false;
    for _ in 0..(2.5 * HZ) as usize {
        // A run of no set length may end by itself on the way.
        let gap = desk.pets[1].pos.x - desk.pets[0].pos.x;
        if !leapt && desk.pets[0].state == State::Idle && gap > 150.0 * scale {
            desk.pets[0].state = State::Run;
            desk.pets[0].facing = 1.0;
        }
        // The friend has no plans of its own until then.
        if !leapt {
            desk.pets[1].state = friend;
            desk.pets[1].pos = Vec2::new(from + 260.0 * scale, FLOOR);
        }
        desk.step(&w, &mut shoves);
        leapt |= desk.pets[0].state == State::Jump;
    }
    (desk, shoves, leapt)
}

#[test]
fn a_runner_leaps_over_a_friend() {
    for friend in [State::Idle, State::Sit, State::Sleep] {
        for scale in [0.75, 1.0, 1.5] {
            let (desk, shoves, leapt) = run_at(friend, scale, 1920.0);
            assert!(leapt, "{friend:?} {scale}");
            assert!(
                desk.pets[0].pos.x > desk.pets[1].pos.x,
                "{friend:?} {scale}"
            );
            assert!(shoves.px < 1.0, "{friend:?} {scale}: {} px", shoves.px);
        }
    }
}

#[test]
fn a_runner_without_a_landing_place_stops() {
    // The friend stands right at the wall.
    let (desk, shoves, leapt) = run_at(State::Sit, 1.0, 370.0);
    assert!(!leapt);
    assert!(desk.pets[0].pos.x < desk.pets[1].pos.x - 76.0);
    assert!(shoves.px < 1.0, "{} px", shoves.px);
}

#[test]
fn a_runner_right_beside_a_friend_does_not_leap_into_it() {
    for scale in [0.75, 1.0, 1.5, 3.0] {
        for gap in [2.0, 8.0, 13.0] {
            let w = world(3000.0);
            let mut desk = Desk::company(2, 3000.0, 7);
            for p in &mut desk.pets {
                p.display_scale = scale;
                p.auto_activities = false;
            }
            desk.pets[0].pos.x = 1000.0;
            desk.pets[0].facing = 1.0;
            desk.pets[0].state = State::Run;
            desk.pets[1].pos.x = 1000.0 + (80.0 + gap) * scale;
            desk.pets[1].state = State::Sit;
            let mut shoves = Shoves::default();
            for _ in 0..(HZ as usize) {
                desk.step(&w, &mut shoves);
                assert!(
                    desk.pets.iter().all(|p| p.state != State::Thrown),
                    "scale {scale}, gap {gap}"
                );
            }
        }
    }
}

#[test]
fn a_sleeper_is_not_flung_aside() {
    let w = world(1920.0);
    let mut desk = Desk::company(2, 1920.0, 7);
    for (p, x) in desk.pets.iter_mut().zip([800.0, 820.0]) {
        p.pos.x = x;
        p.auto_activities = false;
    }
    desk.pets[1].command(Command::Sleep, &w);
    let mut shoves = Shoves::default();
    for _ in 0..HZ as usize {
        let was = desk.pets[1].pos.x;
        desk.step(&w, &mut shoves);
        assert_eq!(desk.pets[1].state, State::Sleep);
        assert!((desk.pets[1].pos.x - was) * HZ < 100.0);
    }
    assert!(desk.pets[1].pos.x - desk.pets[0].pos.x > 74.0);
}

/// As after a game of tag that has ended right on top of somebody.
#[test]
fn friends_on_top_of_each_other_part_without_a_jerk() {
    let w = world(1920.0);
    for state in [State::Idle, State::Walk] {
        let mut desk = Desk::company(2, 1920.0, 7);
        for (p, x) in desk.pets.iter_mut().zip([800.0, 820.0]) {
            p.pos.x = x;
            p.state = state;
            p.auto_activities = false;
        }
        for _ in 0..HZ as usize {
            let mut one = Shoves::default();
            desk.step(&w, &mut one);
            // Both together, in px a second.
            assert!(one.px * HZ < 200.0, "{state:?}: {:.0}", one.px * HZ);
        }
        assert!((desk.pets[1].pos.x - desk.pets[0].pos.x).abs() > 74.0);
    }
}

/// Between two friends, or a friend and the edge of the screen, some walked
/// against the one in front for six seconds.
#[test]
fn nobody_walks_on_the_spot() {
    for (width, seed) in [(1920.0, 8), (1280.0, 3)] {
        let w = world(width);
        let mut desk = Desk::company(8, width, seed);
        let mut since = [(0.0, 0usize); 8];
        for step in 0..(120.0 * HZ) as usize {
            desk.step(&w, &mut Shoves::default());
            for (p, (x, from)) in desk.pets.iter().zip(&mut since) {
                let walks = p.state == State::Walk && p.social.is_none();
                // At the end of a step aside it is slow, but gets on.
                if !walks || (p.pos.x - *x).abs() > 2.0 {
                    (*x, *from) = (p.pos.x, step);
                }
                let on_the_spot = (step - *from) as f64 / HZ;
                assert!(on_the_spot < 1.0, "company {seed}, pet {}", p.id);
            }
        }
    }
}

#[test]
fn a_pet_between_two_friends_stops() {
    let w = world(1920.0);
    for facing in [-1.0, 1.0] {
        let mut desk = Desk::company(3, 1920.0, 7);
        for (p, x) in desk.pets.iter_mut().zip([903.0, 980.0, 1057.0]) {
            p.pos.x = x;
            p.state = State::Sit;
            p.auto_activities = false;
        }
        desk.pets[1].state = State::Walk;
        desk.pets[1].facing = facing;
        let mut shoves = Shoves::default();
        for _ in 0..(0.5 * HZ) as usize {
            desk.step(&w, &mut shoves);
        }
        assert_eq!(desk.pets[1].state, State::Idle, "{facing}");
        assert!(shoves.px < 5.0, "{:.0} px", shoves.px);
    }
}

/// The next monitor is no wall.
#[test]
fn a_step_aside_leads_over_to_the_next_monitor() {
    let mut w = world(1920.0);
    w.work_areas.push(Rect::new(1920.0, 0.0, 1920.0, FLOOR));
    let mut desk = Desk::company(2, 1920.0, 7);
    for (p, x) in desk.pets.iter_mut().zip([1839.5, 1919.5]) {
        p.pos.x = x;
        p.auto_activities = false;
    }
    desk.pets[0].state = State::Sit;
    for _ in 0..(2.0 * HZ) as usize {
        desk.step(&w, &mut Shoves::default());
    }
    assert!(desk.pets[1].pos.x > 1930.0, "{}", desk.pets[1].pos.x);
}

/// Head to head they ran on the spot, for a second or two.
#[test]
fn two_games_of_tag_run_past_each_other() {
    let mut met = 0;
    for (width, seed) in [(1920.0, 23), (1920.0, 26), (1280.0, 20)] {
        let w = world(width);
        let mut desk = Desk::company(8, width, seed);
        for _ in 0..(120.0 * HZ) as usize {
            let dt = 1.0 / HZ;
            for p in &mut desk.pets {
                p.update(dt, &w);
            }
            let tag = |p: &Pet| p.social.filter(|s| s.kind == SocialKind::Tag);
            let before: Vec<_> = desk.pets.iter().map(|p| p.pos).collect();
            // Those who play tag, but touch nobody of their own game.
            let runs: Vec<bool> = desk
                .pets
                .iter()
                .map(|p| {
                    let near = |id| {
                        desk.pets
                            .iter()
                            .any(|q| q.id == id && (q.pos.x - p.pos.x).abs() < 90.0)
                    };
                    tag(p).is_some_and(|game| !near(game.partner_id))
                })
                .collect();
            desk.contacts.update(dt, &mut desk.pets, &w);
            for (i, p) in desk.pets.iter().enumerate().filter(|(i, _)| runs[*i]) {
                met += usize::from(before.iter().enumerate().any(|(j, at)| {
                    j != i && runs[j] && (at.x - before[i].x).abs() < 70.0 && at.y == before[i].y
                }));
                let shoved = (p.pos.x - before[i].x).abs();
                assert!(shoved < 0.001, "company {seed}: {shoved:.2} px");
            }
            desk.behavior.update(dt, &mut desk.pets, &w);
            desk.social.update(dt, &mut desk.pets, &w);
        }
    }
    assert!(met > 0, "no two games have met");
}

#[test]
fn a_runner_lets_a_friend_come_down() {
    let w = world(1920.0);
    let mut desk = Desk::company(2, 1920.0, 7);
    let at = |x, y| Vec2::new(x, y);
    desk.pets[0].pos = at(300.0, FLOOR);
    desk.pets[0].facing = 1.0;
    desk.pets[0].state = State::Run;
    desk.pets[1].pos = at(440.0, FLOOR - 120.0);
    desk.pets[1].state = State::Fall;
    let mut shoves = Shoves::default();
    for _ in 0..(HZ as usize) {
        desk.step(&w, &mut shoves);
        assert_ne!(desk.pets[0].state, State::Thrown);
    }
    assert!(shoves.px < 1.0, "{} px", shoves.px);
}

/// Eight on one floor. It was 368 px a minute, and 11 % of the time. A few
/// companies are far above the rest, so this is the middle one of many.
#[test]
fn a_crowd_hardly_shoves() {
    for (width, most) in [(1920.0, 80.0), (1280.0, 140.0)] {
        let parts: Vec<_> = (0..4)
            .map(|part| {
                std::thread::spawn(move || {
                    let w = world(width);
                    let minute = |seed| {
                        let mut all = Shoves::default();
                        let mut desk = Desk::company(8, width, seed);
                        for _ in 0..(120.0 * HZ) as usize {
                            desk.step(&w, &mut all);
                        }
                        all.px / 2.0
                    };
                    (0..8).map(|n| minute(1 + part + 4 * n)).collect::<Vec<_>>()
                })
            })
            .collect();
        let mut px: Vec<f64> = parts.into_iter().flat_map(|p| p.join().unwrap()).collect();
        px.sort_by(f64::total_cmp);
        let middle = px[px.len() / 2];
        println!("{width}: {middle:.0} px a minute");
        assert!(middle < most, "{middle:.0} px a minute on {width}");
    }
}

/// The numbers behind the rules.
#[test]
#[ignore = "a report, not a check"]
fn report() {
    let runs: Vec<_> = [(3, 1920.0), (5, 1920.0), (8, 1920.0), (8, 1280.0)]
        .into_iter()
        .map(|(count, width)| {
            std::thread::spawn(move || {
                let mut all = Shoves::default();
                for seed in 1..=3 {
                    let w = world(width);
                    let mut desk = Desk::company(count, width, seed);
                    for _ in 0..(300.0 * HZ) as usize {
                        desk.step(&w, &mut all);
                    }
                }
                (count, width, all)
            })
        })
        .collect();
    for run in runs {
        let (count, width, s) = run.join().unwrap();
        println!(
            "{count} on {width}: shoved {:.0} px a minute, {:.1} % of the time",
            s.px / 15.0,
            100.0 * s.steps as f64 / (900.0 * HZ)
        );
        let mut kinds: Vec<_> = s.kinds.into_iter().collect();
        kinds.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (kind, px) in kinds.into_iter().take(14) {
            println!("    {:6.0} px  {kind}", px);
        }
    }
}
