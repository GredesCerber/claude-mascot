//! A game that loses the ground under it ends, and nobody is left in its state.
use claude_mascot::{
    contacts::ContactCoordinator,
    engine::{Pet, Skin, State},
    social::{SocialCoordinator, SocialKind, SocialMotion},
    Rect, Vec2, WindowInfo, World,
};

const STEP: f64 = 1.0 / 240.0;
const FLOOR: f64 = 1040.0;

#[derive(Clone)]
struct Scene {
    world: World,
    pets: Vec<Pet>,
    social: SocialCoordinator,
    contacts: ContactCoordinator,
}

impl Scene {
    /// Pets on a wide window, about to play.
    fn new(kind: SocialKind) -> Self {
        let rect = Rect::new(500.0, 600.0, 900.0, 300.0);
        let world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
            cursor: Vec2::new(-5000.0, -5000.0),
            windows: vec![WindowInfo {
                id: 7,
                rect,
                title: String::new(),
                active: true,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            }],
            ..World::default()
        };
        let gap = match kind {
            SocialKind::Tower => 82.0,
            SocialKind::HighFive => 90.0,
            _ => 150.0,
        };
        let pets = (0..2).map(|i| {
            let at = Vec2::new(870.0 + gap * i as f64, rect.y - 2.0);
            let mut p = Pet::new(i + 1, Skin::Claude, at);
            p.state = State::Fall;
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
        for _ in 0..240 {
            scene.step();
        }
        scene.social.request_for(1, Some(kind));
        scene.step();
        assert_eq!(scene.social.stats.started, 1, "{kind:?}");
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

    fn ground(&self) -> [f64; 2] {
        let window = self.world.windows.first();
        [FLOOR, window.map_or(FLOOR, |w| w.rect.y)]
    }
}

const KINDS: [SocialKind; 11] = [
    SocialKind::Greeting,
    SocialKind::HighFive,
    SocialKind::DanceTogether,
    SocialKind::ShareLaptop,
    SocialKind::Comfort,
    SocialKind::Tag,
    SocialKind::Tower,
    SocialKind::Leapfrog,
    SocialKind::RoughPlay,
    SocialKind::Snowballs,
    SocialKind::Present,
];

/// Watches for a while. `moves` is the way of the window per picture.
fn watch(mut scene: Scene, moves: Vec2, what: &str, faults: &mut Vec<String>) {
    for n in 0..300 {
        let drift = n < 40 && n % 4 == 0;
        if let Some(w) = scene.world.windows.first_mut().filter(|_| drift) {
            w.rect.x += moves.x;
            w.rect.y += moves.y;
        }
        let before: Vec<_> = scene.pets.iter().map(|p| p.pos).collect();
        scene.step();
        for (p, old) in scene.pets.iter().zip(before) {
            let t = n as f64 * STEP;
            if p.state == State::Social && p.social.is_none() {
                faults.push(format!("{what} at {t:.2}: {} plays with nobody", p.id));
                return;
            }
            let way = (p.pos.x - old.x).hypot(p.pos.y - old.y);
            let own = p.vel.x.hypot(p.vel.y).max(280.0) * STEP;
            if way > own + moves.x.hypot(moves.y) + 6.0 {
                faults.push(format!("{what} at {t:.2}: {} is put {way:.0} px on", p.id));
                return;
            }
            let flies = matches!(p.state, State::Fall | State::Jump | State::Thrown);
            let perched = p.social_motion.is_some();
            let off = scene.ground().map(|y| (p.pos.y - y).abs());
            // The window may be one picture ahead of whoever stands on it.
            if !flies && !perched && off[0].min(off[1]) > moves.y.abs() + 1.0 {
                let state = p.state;
                faults.push(format!("{what} at {t:.2}: {} hangs in {state:?}", p.id));
                return;
            }
        }
    }
}

#[test]
fn a_game_ends_cleanly_when_its_window_moves_or_closes() {
    let mut faults = Vec::new();
    for kind in KINDS {
        let mut scene = Scene::new(kind);
        for n in 0..240 * 5 {
            if n % 100 == 0 {
                for moves in [(0.0, 8.0), (0.0, -8.0), (12.0, 0.0), (70.0, 40.0)] {
                    let what = format!("{kind:?} after {:.2} s, {moves:?}", n as f64 * STEP);
                    let moves = Vec2::new(moves.0, moves.1);
                    watch(scene.clone(), moves, &what, &mut faults);
                }
                let mut closed = scene.clone();
                closed.world.windows.clear();
                let what = format!("{kind:?} after {:.2} s, closed", n as f64 * STEP);
                watch(closed, Vec2::default(), &what, &mut faults);
            }
            scene.step();
        }
    }
    let n = faults.len();
    let few: Vec<_> = faults.iter().step_by(1 + n / 40).collect();
    assert!(faults.is_empty(), "{n} faults: {few:#?}");
}

/// A hand on the head of somebody who stands on a head: it comes down first.
#[test]
fn a_petted_pet_on_a_tower_does_not_hang_in_the_air() {
    let mut scene = Scene::new(SocialKind::Tower);
    let up = |p: &Pet| matches!(p.social_motion, Some(SocialMotion::Perch { .. }));
    for _ in 0..240 * 4 {
        scene.step();
        if scene.pets.iter().any(up) {
            break;
        }
    }
    let top = scene.pets.iter().position(up).expect("a tower");
    scene.pets[top].pet();
    let mut faults = Vec::new();
    watch(scene.clone(), Vec2::default(), "petted", &mut faults);
    assert!(faults.is_empty(), "{faults:?}");
    let mut happy = false;
    for _ in 0..480 {
        scene.step();
        happy |= scene.pets[top].state == State::Happy;
    }
    assert!(happy, "it never showed that it liked that");
}
