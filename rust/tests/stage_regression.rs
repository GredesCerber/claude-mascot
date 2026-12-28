//! A scene needs more floor than a body. Friends keep off it, and two scenes
//! never play into each other.
use claude_mascot::{
    activities::{ActivityId, Answer},
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Command, Pet, Skin, State},
    settings::Settings,
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};

const FLOOR: f64 = 1000.0;
const HZ: f64 = 240.0;
/// Half a body, arms included.
const HALF: f64 = 38.0;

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

impl Desk {
    fn new(pets: Vec<Pet>) -> Self {
        Self {
            pets,
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social: SocialCoordinator::new(),
        }
    }

    /// Pets side by side on the floor, each with a life of its own.
    fn company(count: usize, width: f64, seed: u64) -> Self {
        let step = width / (count as f64 + 1.0);
        Self::new(
            (0..count)
                .map(|i| {
                    let x = step * (i as f64 + 1.0);
                    let mut p = Pet::new(seed * 100 + i as u64, Skin::Claude, Vec2::new(x, FLOOR));
                    p.state = State::Idle;
                    p
                })
                .collect(),
        )
    }

    fn step(&mut self, world: &World) {
        let dt = 1.0 / HZ;
        for p in &mut self.pets {
            p.update(dt, world);
        }
        self.contacts.update(dt, &mut self.pets, world);
        self.behavior.update(dt, &mut self.pets, world);
        self.social.update(dt, &mut self.pets, world);
    }
}

/// The floor a pet takes with its scene.
fn stage(p: &Pet) -> Option<(f64, f64)> {
    let id = p.activity.filter(|_| p.state == State::Activity)?;
    let (behind, ahead) = claude_mascot::activities::reach(id);
    let s = p.display_scale;
    Some(if p.facing < 0.0 {
        (p.pos.x - ahead * s, p.pos.x + behind * s)
    } else {
        (p.pos.x - behind * s, p.pos.x + ahead * s)
    })
}
fn body(p: &Pet) -> (f64, f64) {
    let half = HALF * p.display_scale;
    (p.pos.x - half, p.pos.x + half)
}
fn depth(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.1.min(b.1) - a.0.max(b.0)
}

/// What a company did for a while.
#[derive(Debug, Default)]
struct Record {
    scenes: usize,
    playing: usize,
    /// Steps in which a body stood in a friend's scene.
    trespass: usize,
    /// The longest time in a row, in steps.
    longest: usize,
    /// Steps in which two scenes were in one place.
    double: usize,
}

fn watch(desk: &mut Desk, w: &World, seconds: f64) -> Record {
    let mut r = Record::default();
    let mut was = vec![false; desk.pets.len()];
    let mut since = vec![0; desk.pets.len()];
    for _ in 0..(seconds * HZ) as usize {
        desk.step(w);
        for (i, p) in desk.pets.iter().enumerate() {
            let Some(own) = stage(p) else {
                was[i] = false;
                since[i] = 0;
                continue;
            };
            r.scenes += usize::from(!was[i]);
            was[i] = true;
            r.playing += 1;
            let level = |q: &&Pet| q.id != p.id && (q.pos.y - p.pos.y).abs() < 3.0;
            let mut friends = desk.pets.iter().filter(level);
            let trespass = friends.any(|q| depth(own, body(q)) > 4.0);
            r.trespass += usize::from(trespass);
            since[i] = if trespass { since[i] + 1 } else { 0 };
            r.longest = r.longest.max(since[i]);
            let mut scenes = desk.pets.iter().filter(level).filter_map(stage);
            r.double += usize::from(scenes.any(|q| depth(own, q) > 4.0));
        }
    }
    r
}

/// The numbers behind the rules; they were 31 % and 11 % for eight pets.
#[test]
#[ignore = "a report, not a check"]
fn report() {
    for (count, width) in [(2, 1920.0), (4, 1920.0), (8, 1920.0), (4, 700.0)] {
        for seed in 1..=2 {
            let w = world(width);
            let r = watch(&mut Desk::company(count, width, seed), &w, 300.0);
            let share = |n: usize| 100.0 * n as f64 / r.playing.max(1) as f64;
            println!(
                "{count} pets on {width}: {} scenes, a friend in it {:.1} % (longest {:.1} s), double {:.1} %",
                r.scenes,
                share(r.trespass),
                r.longest as f64 / HZ,
                share(r.double)
            );
        }
    }
}

fn check_company(count: usize, width: f64, seed: u64, least: usize) {
    let r = watch(&mut Desk::company(count, width, seed), &world(width), 150.0);
    assert_eq!(r.double, 0, "two scenes in one place: {r:?}");
    assert!(
        r.longest as f64 <= 2.5 * HZ,
        "nobody stays in a scene: {r:?}"
    );
    assert!(r.trespass * 10 < r.playing, "{r:?}");
    assert!(r.scenes >= least, "they still play: {r:?}");
}

#[test]
fn eight_friends_keep_out_of_each_others_scenes() {
    check_company(8, 1920.0, 1, 14);
}

#[test]
fn four_friends_on_a_short_floor_still_find_room_to_play() {
    check_company(4, 700.0, 2, 6);
}

fn scene(slug: &str) -> Command {
    Command::Activity(ActivityId::from_slug(slug).unwrap())
}
fn pet(id: u64, x: f64) -> Pet {
    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, FLOOR));
    p.state = State::Idle;
    // No ideas of its own: only the rule is on trial.
    p.auto_activities = false;
    p.frequencies.social = 0;
    p.frequencies.wandering = 0;
    p
}

#[test]
fn friends_step_off_a_scene_that_was_asked_for_and_stay_off_it() {
    for (facing, scale) in [(1.0, 1.0), (-1.0, 1.0), (1.0, 0.75), (-1.0, 1.75)] {
        let w = world(1920.0);
        let mut pets = vec![pet(1, 960.0), pet(2, 870.0), pet(3, 1050.0)];
        for p in &mut pets {
            p.display_scale = scale;
        }
        pets[0].facing = facing;
        pets[1].pos.x = 960.0 - 90.0 * scale;
        pets[2].pos.x = 960.0 + 90.0 * scale;
        let mut desk = Desk::new(pets);
        desk.social.enabled = false;
        desk.step(&w);
        desk.pets[0].command(scene("fine-under-pressure"), &w);
        for step in 0..(7.0 * HZ) as usize {
            desk.step(&w);
            let own = stage(&desk.pets[0]).expect("the scene plays on");
            if step as f64 > 2.6 * scale.max(1.0) * HZ {
                for q in &desk.pets[1..] {
                    assert!(
                        depth(own, body(q)) <= 4.0,
                        "x{scale} step {step}: {:?}",
                        q.pos
                    );
                }
            }
        }
        assert!(
            desk.pets[1].pos.x < desk.pets[0].pos.x,
            "each on its own side"
        );
        assert!(desk.pets[2].pos.x > desk.pets[0].pos.x);
    }
}

#[test]
fn an_order_ends_the_scene_that_a_friend_plays_of_its_own_accord() {
    let w = world(1920.0);
    let mut pets = vec![pet(1, 900.0), pet(2, 1010.0)];
    pets[1].auto_activities = true;
    pets[1].activity_intensity = 100;
    let mut desk = Desk::new(pets);
    desk.social.enabled = false;
    let playing = |desk: &Desk| stage(&desk.pets[1]).is_some();
    for _ in 0..(200.0 * HZ) as usize {
        if playing(&desk) {
            break;
        }
        desk.step(&w);
    }
    assert!(playing(&desk), "it finds something to do in three minutes");
    // The user puts the other one right next to it and wants the barbell.
    desk.pets[0].pos.x = desk.pets[1].pos.x - 90.0;
    desk.pets[0].command(scene("lifting-heavy-barbell"), &w);
    desk.step(&w);
    desk.step(&w);
    assert!(stage(&desk.pets[0]).is_some());
    assert!(!playing(&desk));
}

#[test]
fn two_scenes_that_were_both_asked_for_both_play() {
    let w = world(1920.0);
    let mut desk = Desk::new(vec![pet(1, 900.0), pet(2, 1010.0)]);
    desk.step(&w);
    desk.pets[0].command(scene("fine-under-pressure"), &w);
    desk.pets[1].command(scene("lifting-heavy-barbell"), &w);
    for _ in 0..(5.0 * HZ) as usize {
        desk.step(&w);
        assert!(desk.pets.iter().all(|p| stage(p).is_some()));
    }
}

#[test]
fn a_friend_between_two_scenes_leaves_with_one_walk() {
    let w = world(1920.0);
    let mut desk = Desk::new(vec![pet(1, 700.0), pet(2, 860.0), pet(3, 1010.0)]);
    desk.step(&w);
    desk.pets[0].command(scene("fine-under-pressure"), &w);
    desk.pets[2].command(scene("fine-under-pressure"), &w);
    let (mut turns, mut last, mut way) = (0, desk.pets[1].pos.x, 0.0);
    for _ in 0..(6.9 * HZ) as usize {
        desk.step(&w);
        let dx = desk.pets[1].pos.x - last;
        last = desk.pets[1].pos.x;
        if dx.abs() > 1e-9 && dx.signum() != way {
            way = dx.signum();
            turns += 1;
        }
    }
    assert_eq!(turns, 1, "no running to and fro");
    for i in [0, 2] {
        let own = stage(&desk.pets[i]).unwrap();
        assert!(depth(own, body(&desk.pets[1])) <= 4.0);
    }
}

#[test]
fn a_sleeper_is_left_alone_and_a_scene_of_ones_own_goes_elsewhere() {
    let w = world(1920.0);
    let mut pets = vec![pet(1, 900.0), pet(2, 990.0)];
    pets[0].auto_activities = true;
    pets[0].activity_intensity = 100;
    let mut desk = Desk::new(pets);
    desk.social.enabled = false;
    desk.step(&w);
    desk.pets[1].command(Command::Sleep, &w);
    let there = desk.pets[1].pos.x;
    let r = watch(&mut desk, &w, 150.0);
    assert_eq!(desk.pets[1].state, State::Sleep);
    assert_eq!(desk.pets[1].pos.x, there);
    assert_eq!((r.trespass, r.double), (0, 0), "{r:?}");
    assert!(r.scenes > 0, "{r:?}");
}

/// The friend stands about next to a scene that was asked for.
fn audience(slug: &str, seed: u64, change: fn(&mut Pet)) -> Desk {
    // Not every friend cares every time: the seed decides.
    let mut pets = vec![pet(1, 900.0), pet(seed, 1040.0)];
    pets[1].auto_activities = true;
    change(&mut pets[1]);
    let mut desk = Desk::new(pets);
    desk.social.enabled = false;
    let w = world(1920.0);
    desk.step(&w);
    desk.pets[0].command(scene(slug), &w);
    desk
}

#[test]
fn a_friend_answers_the_scene_and_turns_to_it() {
    for (slug, answer) in [
        ("fine-under-pressure", Answer::Marshmallow),
        ("lifting-heavy-barbell", Answer::Cheer),
        ("in-constant-loop", Answer::Groove),
        ("angry-powerful-lightning", Answer::Applause),
        ("broken-heart-sad", Answer::Worry),
        ("baking-steaming-pie", Answer::Sniff),
        ("sleeping-soundly", Answer::Hush),
    ] {
        let w = world(1920.0);
        let seen = (2..14).any(|seed| {
            let mut desk = audience(slug, seed, |_| {});
            (0..(9.0 * HZ) as usize).any(|_| {
                desk.step(&w);
                let friend = &desk.pets[1];
                let watches = friend.state == State::Watch;
                if watches {
                    assert_eq!(friend.watch, Some((1, answer)), "{slug}");
                    assert_eq!(friend.facing, -1.0, "{slug}");
                    if let Some(own) = stage(&desk.pets[0]) {
                        assert!(depth(own, body(friend)) <= 4.0, "{slug}: beside it");
                    }
                }
                watches
            })
        });
        assert!(seen, "{slug}");
    }
}

/// The place at the fire is as far from it for every pet, the reach of the stick
/// is not. It would be too short below 57 percent; the slider begins at 75.
#[test]
fn a_friend_of_any_size_gets_to_the_fire() {
    let w = world(1920.0);
    for size in [0.75, 1.0, 2.0, 3.0] {
        let toasts = (2..14).any(|seed| {
            let mut desk = audience("fine-under-pressure", seed, |_| {});
            desk.pets[1].display_scale = size;
            desk.pets[1].pos.x = 1100.0 + 38.0 * size;
            (0..(9.0 * HZ) as usize).any(|_| {
                desk.step(&w);
                desk.pets[1].watch == Some((1, Answer::Marshmallow))
            })
        });
        assert!(toasts, "{size}");
    }
}

#[test]
fn a_quiet_or_busy_friend_does_not_answer() {
    let cases: [fn(&mut Pet); 4] = [
        |p| {
            let quiet = Settings {
                quiet_mode: true,
                ..Settings::default()
            };
            quiet.apply_behavior(p);
        },
        |p| p.auto_reactions = false,
        |p| p.activity_intensity = 0,
        |p| p.command(Command::Sleep, &world(1920.0)),
    ];
    let w = world(1920.0);
    let mut idle = audience("in-constant-loop", 2, |_| {});
    let answers = (0..(8.0 * HZ) as usize).any(|_| {
        idle.step(&w);
        idle.pets[1].state == State::Watch
    });
    assert!(answers, "this very friend would answer");
    for change in cases {
        let mut desk = audience("in-constant-loop", 2, change);
        for _ in 0..(8.0 * HZ) as usize {
            desk.step(&w);
            assert_ne!(desk.pets[1].state, State::Watch);
        }
    }
}

#[test]
fn an_answer_ends_when_the_friend_is_picked_up_or_the_fire_goes_out() {
    let w = world(1920.0);
    let watching = || {
        for seed in 2..14 {
            let mut desk = audience("fine-under-pressure", seed, |_| {});
            for _ in 0..(5.0 * HZ) as usize {
                desk.step(&w);
                if desk.pets[1].state == State::Watch {
                    return desk;
                }
            }
        }
        panic!("nobody toasts anything")
    };
    let mut desk = watching();
    let up = Vec2::new(desk.pets[1].pos.x, 700.0);
    desk.pets[1].drag_to(up);
    desk.step(&w);
    assert_ne!(desk.pets[1].state, State::Watch);
    assert_eq!(desk.pets[1].watch, None);

    let mut desk = watching();
    desk.pets[0].command(Command::Wander, &w);
    desk.step(&w);
    desk.step(&w);
    assert_eq!(desk.pets[1].state, State::Idle);
    assert_eq!(desk.pets[1].watch, None);
}

#[test]
fn a_watching_friend_joins_a_game_that_the_user_asks_for() {
    let w = world(1920.0);
    let mut desk = audience("in-constant-loop", 2, |_| {});
    desk.pets.push(pet(30, 1150.0));
    desk.social.enabled = true;
    for _ in 0..(8.0 * HZ) as usize {
        desk.step(&w);
        if desk.pets[1].state == State::Watch {
            break;
        }
    }
    assert_eq!(desk.pets[1].state, State::Watch);
    desk.social.request_for(30, Some(SocialKind::HighFive));
    let joined = (0..(2.5 * HZ) as usize).any(|_| {
        desk.step(&w);
        desk.pets[1].social.is_some()
    });
    assert!(joined, "it leaves the scene for the game");
}
