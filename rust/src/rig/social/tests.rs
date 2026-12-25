//! Rules every game keeps, checked for all ways, both roles and both sides.
use super::*;
use crate::contacts::ContactCoordinator;
use crate::engine::{Command, Skin};
use crate::render::{Canvas, Renderer, HEIGHT, WIDTH};
use crate::rig::draw::RIM;
use crate::rig::{facing, pose as shown, TOES};
use crate::social::{duration, SocialCoordinator};
use crate::{Rect, World};

const FLOOR: f64 = 1040.0;
const STEP: f64 = 1.0 / 240.0;
const TIMED: [SocialKind; 7] = [
    SocialKind::Greeting,
    SocialKind::HighFive,
    SocialKind::DanceTogether,
    SocialKind::ShareLaptop,
    SocialKind::Comfort,
    SocialKind::Snowballs,
    SocialKind::Present,
];

/// Usual distance of a kind, in sprites of the larger one.
fn usual(kind: SocialKind) -> f64 {
    match kind {
        SocialKind::HighFive => 90.0,
        SocialKind::ShareLaptop => 130.0,
        _ => 150.0,
    }
}

/// Two pets in the middle of a game, without a coordinator. `side` is where
/// the first one looks; `gap` is on the desktop.
fn pair(kind: SocialKind, way: usize, gap: f64, scales: [f64; 2], side: f64) -> [Pet; 2] {
    [0, 1].map(|i| {
        let to = if i == 0 { side } else { -side };
        let x = 900.0 - to * gap / 2.0;
        let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(x, FLOOR));
        p.state = if i == 0 && kind == SocialKind::ShareLaptop {
            State::Laptop
        } else {
            State::Social
        };
        p.display_scale = scales[i];
        p.facing = to;
        p.show_variant(Some(way));
        p.rig_meet(scales[1 - i]);
        p.social = Some(SocialActivity {
            kind,
            role: [SocialRole::Initiator, SocialRole::Partner][i],
            partner_id: 2 - i as u64,
            elapsed: 0.0,
            partner_offset: Vec2::new(to * gap, 0.0),
        });
        p
    })
}

fn at(p: &mut Pet, t: f64) {
    p.social.as_mut().unwrap().elapsed = t;
    // The state runs as well, as it does in the app.
    p.state_time = t;
}

fn moments(kind: SocialKind, rate: usize) -> impl Iterator<Item = f64> {
    let end = duration(kind);
    (0..=(end * rate as f64) as usize).map(move |n| n as f64 / rate as f64)
}

/// On the desktop: the outer edge of the front hand and its middle height.
fn palm(p: &Pet) -> Vec2 {
    let pose = shown(p);
    let (x, y, w) = hand(&Body::of(&pose), &pose, 1);
    let k = p.display_scale;
    Vec2::new(
        p.pos.x + facing(p) * (f64::from(x + w) - FEET_X) * k,
        p.pos.y + (f64::from(y + 5) - FEET_Y) * k,
    )
}

/// All faults of a test at once, not only the first.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn check(&mut self, fine: bool, what: impl FnOnce() -> String) {
        if !fine {
            self.0.push(what());
        }
    }
}

impl Drop for Faults {
    fn drop(&mut self) {
        if !std::thread::panicking() && !self.0.is_empty() {
            let shown: Vec<_> = self.0.iter().step_by(1 + self.0.len() / 40).collect();
            panic!("{} faults: {shown:#?}", self.0.len());
        }
    }
}

#[test]
fn games_begin_and_end_as_the_standing_pet() {
    for kind in TIMED {
        for way in 0..WAYS {
            for mut p in pair(kind, way, usual(kind), [1.0; 2], 1.0) {
                for t in [0.0, duration(kind)] {
                    at(&mut p, t);
                    assert_eq!(shown(&p), Pose::NEUTRAL, "{kind:?} {way} at {t}");
                    let turn = turn(&p).unwrap();
                    assert_eq!(turn.angle, 0.0, "{kind:?} {way} at {t}");
                }
            }
        }
    }
}

#[test]
fn games_are_mirror_images_and_stay_on_the_canvas() {
    // Signs read the same both ways: notes and the tick on its field.
    let signs = |v: u32| {
        [0x7B6BD6, 0x2FA39A, 0xE0719A, 0xFFFFFF, 0x4DB56A].contains(&(v & 0xFF_FFFF))
            || v >> 24 != 255
    };
    let mut renderer = Renderer::new().unwrap();
    for kind in TIMED {
        for way in 0..WAYS {
            for role in [0, 1] {
                let gap = usual(kind);
                let [mut right, mut left] =
                    [1.0, -1.0].map(|side| pair(kind, way, gap, [1.0; 2], side)[role].clone());
                for t in moments(kind, 30) {
                    at(&mut right, t);
                    at(&mut left, t);
                    let turned = turn(&right).unwrap().angle != 0.0;
                    let a = renderer.frame(&right, false).pixels.clone();
                    let b = renderer.frame(&left, false).pixels.clone();
                    for (i, &v) in a.iter().enumerate() {
                        let (x, y) = (i % WIDTH, i / WIDTH);
                        let what = || format!("{kind:?} {way} {role} at {t:.3}: {x},{y}");
                        let edge = x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1;
                        assert!(!edge || v == 0, "border: {}", what());
                        let under = y > FEET_Y as usize;
                        assert!(!under || v == 0, "under the floor: {}", what());
                        let other = b[y * WIDTH + WIDTH - 1 - x];
                        if !turned && !signs(v) && !signs(other) && v >> 24 != 0 && other >> 24 != 0
                        {
                            assert_eq!(v, other, "mirror: {}", what());
                        }
                    }
                    let pose = shown(&right);
                    let body = Body::of(&pose);
                    let (x0, ..) = hand(&body, &pose, 0);
                    let (x1, _, w) = hand(&body, &pose, 1);
                    let rim = 2;
                    assert!(
                        x0 >= rim && x1 + w <= WIDTH as i32 - rim && body.top >= RIM,
                        "{kind:?} {way} {role} at {t:.3} leaves its window"
                    );
                }
            }
        }
    }
}

/// Between two pictures nothing on a pet travels further than a quick gesture
/// does, and what stands on the ground does not slide.
#[test]
fn games_never_jump() {
    let mut faults = Faults::default();
    for kind in TIMED {
        for way in 0..WAYS {
            for (role, mut p) in pair(kind, way, usual(kind), [1.0; 2], 1.0)
                .into_iter()
                .enumerate()
            {
                let mut last = Pose::NEUTRAL;
                for t in moments(kind, 60) {
                    at(&mut p, t);
                    let now = shown(&p);
                    let (a, b) = (Body::of(&last), Body::of(&now));
                    let mut far = |a: i32, b: i32, limit: i32, what: &str| {
                        let off = (a - b).abs();
                        faults.check(off <= limit, || {
                            format!("{kind:?} {way} {role} at {t:.3}: {what} {off}")
                        });
                    };
                    far(a.top, b.top, 14, "head");
                    far(a.center, b.center, 9, "body");
                    for side in [0, 1] {
                        let (ha, hb) = (hand(&a, &last, side), hand(&b, &now, side));
                        far(ha.1, hb.1, 25, "hand");
                    }
                    for (a, b) in last.feet.iter().zip(&now.feet) {
                        let off = (a.x - b.x).abs();
                        let grounded = a.y < 0.3 && b.y < 0.3;
                        faults.check(!grounded || off < 2.2, || {
                            format!("{kind:?} {way} {role} at {t:.3}: a foot slides {off:.2}")
                        });
                    }
                    last = now;
                }
            }
        }
    }
}

#[test]
fn palms_meet_edge_to_edge_at_every_size_and_only_then() {
    let sizes: [[f64; 2]; 10] = [
        [0.75, 0.75],
        [1.0, 1.0],
        [2.0, 2.0],
        [3.0, 3.0],
        [0.75, 1.0],
        [1.5, 1.0],
        [1.0, 2.0],
        [3.0, 2.0],
        [3.0, 1.0],
        [0.75, 3.0],
    ];
    let mut faults = Faults::default();
    for scales in sizes {
        let large = scales[0].max(scales[1]);
        for gap in [76.0, 84.0, 94.0, 104.0] {
            for side in [1.0, -1.0] {
                for (way, (from, to)) in five::TOUCH.into_iter().enumerate() {
                    let mut pets = pair(SocialKind::HighFive, way, gap * large, scales, side);
                    let mut apart = |t: f64| {
                        let [a, b] = &mut pets;
                        at(a, t);
                        at(b, t);
                        let (a, b) = (palm(a), palm(b));
                        ((b.x - a.x) * side, (a.y - b.y).abs())
                    };
                    let who = format!("{scales:?} {gap} {side} {way}");
                    for t in [from, (from + to) / 2.0, to] {
                        let (x, y) = apart(t);
                        let near = 1.01 * large + 0.01;
                        faults.check(x.abs() <= near && y <= near, || {
                            format!("{who} at {t:.3}: {x:.2} aside, {y:.2} up")
                        });
                    }
                    let early = apart(from - 0.06).0;
                    faults.check(early >= 2.0 * large - 0.01, || {
                        format!("{who}: too early {early:.2}")
                    });
                    // Very close friends touch even with their arms at rest.
                    let late = apart(to + 0.35).0;
                    faults.check(gap < 94.0 || late > 2.0 * large, || {
                        format!("{who}: too long {late:.2}")
                    });
                }
            }
        }
    }
}

#[test]
fn the_one_who_began_moves_first() {
    // Height of the front hand when it first leaves its place.
    let first = |kind, way, role: usize| {
        let mut p = pair(kind, way, usual(kind), [1.0; 2], 1.0)[role].clone();
        moments(kind, 120)
            .find(|&t| {
                at(&mut p, t);
                let pose = shown(&p);
                pose.hands.iter().any(|hand| hand.y.abs() > 4.0)
            })
            .unwrap()
    };
    for kind in [
        SocialKind::Greeting,
        SocialKind::HighFive,
        SocialKind::DanceTogether,
    ] {
        for way in 0..WAYS {
            let (lead, answer) = (first(kind, way, 0), first(kind, way, 1));
            assert!(lead + 0.05 < answer, "{kind:?} {way}: {lead} {answer}");
        }
    }
}

#[test]
fn one_laptop_stands_in_the_middle_and_belongs_to_one() {
    let mut renderer = Renderer::new().unwrap();
    for way in 0..WAYS {
        for gap in [104.0, 130.0, 160.0] {
            for side in [1.0, -1.0] {
                let mut pets = pair(SocialKind::ShareLaptop, way, gap, [1.0; 2], side);
                let mut case = |i: usize, t: f64| {
                    at(&mut pets[i], t);
                    let frame = renderer.frame(&pets[i], false);
                    let lit = frame.pixels.iter().enumerate();
                    let xs: Vec<_> = lit
                        // The bottom rail: no hand ever covers it.
                        .filter(|(_, &v)| v == 0xFF5D6A80)
                        .map(|(i, _)| (i % WIDTH) as f64)
                        .collect();
                    let low = xs.iter().copied().fold(f64::MAX, f64::min);
                    let high = xs.iter().copied().fold(f64::MIN, f64::max);
                    (xs.len(), (low + high + 1.0) / 2.0 - FEET_X)
                };
                let (seen, middle) = case(0, 1.8);
                assert!(seen > 50, "{way} {gap}: no laptop");
                assert!(
                    (middle * side - gap / 2.0).abs() <= 2.0,
                    "{way} {gap}: {middle}"
                );
                assert_eq!(case(1, 1.8).0, 0, "{way} {gap}: two laptops");
                assert_eq!(case(0, 9.9).0, 0, "{way} {gap}: left behind");
            }
        }
    }
}

#[derive(Clone)]
struct Company {
    world: World,
    pets: Vec<Pet>,
    social: SocialCoordinator,
    contacts: ContactCoordinator,
}

impl Company {
    fn new(places: &[(f64, f64)]) -> Self {
        let world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 2400.0, 3000.0)],
            cursor: Vec2::new(-5000.0, -5000.0),
            ..World::default()
        };
        let pets = places.iter().enumerate().map(|(i, &(x, scale))| {
            let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(x, 3000.0));
            p.state = State::Idle;
            p.display_scale = scale;
            p.auto_activities = false;
            p.auto_reactions = false;
            p.activity_intensity = 0;
            p.frequencies.wandering = 0;
            p.frequencies.exploration = 0;
            p
        });
        let mut social = SocialCoordinator::new();
        social.frequency = 0;
        Self {
            pets: pets.collect(),
            world,
            social,
            contacts: ContactCoordinator::new(),
        }
    }

    fn ask(&mut self, kind: SocialKind) {
        self.social.request_for(1, Some(kind));
        self.social.update(0.0, self.pets.iter_mut(), &self.world);
    }

    fn step(&mut self, dt: f64) {
        for p in &mut self.pets {
            p.update(dt, &self.world);
        }
        self.contacts.update(dt, self.pets.iter_mut(), &self.world);
        self.social.update(dt, self.pets.iter_mut(), &self.world);
    }
}

const ALL: [SocialKind; 11] = [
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

fn places(kind: SocialKind) -> [(f64, f64); 2] {
    let gap = match kind {
        SocialKind::Tower => 82.0,
        _ => usual(kind),
    };
    [(1100.0, 1.0), (1100.0 + gap, 1.0)]
}

#[test]
fn friends_play_the_same_way_and_never_the_last_one_again() {
    for kind in ALL {
        let mut day = Company::new(&places(kind));
        let start: Vec<_> = day.pets.iter().map(|p| p.pos).collect();
        let (mut last, mut seen) = (None, [false; WAYS]);
        for round in 0..12 {
            day.ask(kind);
            assert!(day.pets.iter().all(|p| p.social.is_some()), "{kind:?}");
            let ways = [0, 1].map(|i| variant(&day.pets[i], action(kind)));
            assert_eq!(ways[0], ways[1], "{kind:?} {round}");
            assert_ne!(Some(ways[0]), last, "{kind:?} {round}: again");
            last = Some(ways[0]);
            seen[ways[0]] = true;
            day.step(STEP);
            for (p, at) in day.pets.iter_mut().zip(&start) {
                p.command(Command::Wander, &day.world);
                (p.pos, p.vel, p.state) = (*at, Vec2::default(), State::Idle);
            }
            day.step(STEP);
        }
        assert_eq!(seen, [true; WAYS], "{kind:?}");
    }
}

#[test]
fn a_game_does_not_depend_on_the_frame_rate() {
    for kind in TIMED {
        for way in 0..WAYS {
            let mut runs = Vec::new();
            for fps in [30, 60, 240] {
                let mut day = Company::new(&places(kind));
                for p in &mut day.pets {
                    p.show_variant(Some(way));
                }
                day.ask(kind);
                let mut seen = Vec::new();
                for n in 1..=fps * 2 {
                    day.step(1.0 / f64::from(fps));
                    if n % (fps / 6) == 0 {
                        seen.extend(day.pets.iter().map(shown));
                    }
                }
                runs.push(seen);
            }
            for run in &runs[1..] {
                for (n, (a, b)) in run.iter().zip(&runs[0]).enumerate() {
                    let far = |a: f64, b: f64| assert!((a - b).abs() < 1.5, "{kind:?} {way} {n}");
                    far(a.x, b.x);
                    far(a.y, b.y);
                    far(a.sq * 40.0, b.sq * 40.0);
                    for side in [0, 1] {
                        far(a.hands[side].y, b.hands[side].y);
                    }
                }
            }
        }
    }
}

/// Dragged off, called away, given up: at any moment the one who is left goes
/// back to standing, in small steps, and nothing of the game stays.
#[test]
fn a_game_can_break_off_at_any_moment() {
    let mut renderer = Renderer::new().unwrap();
    let mut faults = Faults::default();
    for kind in ALL {
        for way in 0..WAYS {
            let end = match kind {
                SocialKind::Tower => 4.6,
                SocialKind::Leapfrog => 2.6,
                _ => duration(kind) - 0.1,
            };
            let mut at_ = 0.13;
            while at_ < end {
                let mut day = Company::new(&places(kind));
                for p in &mut day.pets {
                    p.show_variant(Some(way));
                }
                day.ask(kind);
                for _ in 0..(at_ / STEP) as usize {
                    day.step(STEP);
                }
                let what = format!("{kind:?} {way} at {at_:.2}");
                let calm = [State::Social, State::Laptop];
                let stood: Vec<_> = day
                    .pets
                    .iter()
                    .map(|p| calm.contains(&p.state) && p.pos.y > 2999.0)
                    .collect();
                if day.pets[0].social.is_some() {
                    day.pets[0].command(Command::Wander, &day.world);
                }
                let mut last: Vec<_> = day.pets.iter().map(|p| (shown(p), facing(p))).collect();
                for n in 0..240 {
                    day.step(STEP);
                    for (i, p) in day.pets.iter().enumerate() {
                        let now = shown(p);
                        if stood[i] && n < 100 && p.state == State::Idle && last[i].1 == facing(p) {
                            let (a, b) = (Body::of(&last[i].0), Body::of(&now));
                            let off = ((a.top - b.top).abs(), (a.center - b.center).abs());
                            faults.check(off.0 <= 6 && off.1 <= 5, || {
                                format!("{what}: {i} jumps by {off:?}, step {n}")
                            });
                        }
                        last[i] = (now, facing(p));
                    }
                }
                for p in &day.pets {
                    assert!(p.social.is_none(), "{what}");
                }
                // No prop is left: at most four colors and their shades.
                let p = &mut day.pets[0];
                p.hearts = 0.0;
                if p.state == State::Idle && p.pos.y > 2999.0 {
                    let mut bare = Canvas::new(WIDTH, HEIGHT);
                    crate::rig::draw(&mut bare, p, Vec2::default());
                    let full = renderer.frame(p, false);
                    faults.check(bare.pixels == full.pixels, || {
                        format!("{what}: something is left")
                    });
                }
                at_ += 0.43;
            }
        }
    }
}

/// Every pet draws itself and only knows the others by numbers: the head that
/// one paints has to be where the next one puts its soles.
#[test]
fn soles_stand_on_the_head_below_in_towers_of_two_to_eight() {
    let sizes: [&[f64]; 10] = [
        &[1.0; 2],
        &[0.75; 3],
        &[1.0; 4],
        &[2.0; 5],
        &[1.0; 6],
        &[1.0; 7],
        &[1.0; 8],
        &[3.0; 3],
        &[1.0, 1.25, 1.0, 0.75],
        &[1.5, 1.0, 1.25],
    ];
    let mut faults = Faults::default();
    for (n, scales) in sizes.into_iter().enumerate() {
        for way in [n % WAYS, (n + 1) % WAYS] {
            let large = scales.iter().copied().fold(0.0, f64::max);
            let half = scales.len() as f64 / 2.0;
            let places: Vec<_> = scales
                .iter()
                .enumerate()
                .map(|(i, &scale)| (1200.0 + (i as f64 - half) * 84.0 * large, scale))
                .collect();
            let mut day = Company::new(&places);
            for p in &mut day.pets {
                p.show_variant(Some(way));
            }
            day.ask(SocialKind::Tower);
            let (mut checked, mut formed) = (0, 0);
            for tick in 0..120 * 24 {
                day.step(2.0 * STEP);
                if tick % 5 != 0 {
                    continue;
                }
                let mut stack: Vec<_> = day
                    .pets
                    .iter()
                    .filter_map(|p| Some((cue(p)?.stack?, p)))
                    .filter(|(s, p)| s.landed[s.level] <= cue(p).unwrap().t)
                    .collect();
                stack.sort_by_key(|(s, _)| s.level);
                formed = formed.max(stack.len());
                for two in stack.windows(2) {
                    let ((_, low), (s, p)) = (&two[0], &two[1]);
                    let t = cue(p).unwrap().t;
                    // Landing is a hand-off from the flight.
                    if t - s.landed[s.level] < 0.25 || t - s.landed[s.level - 1] < 0.25 {
                        continue;
                    }
                    let body = Body::of(&shown(low));
                    let slide = f64::from(body.slide(body.top));
                    let mut touch = 0;
                    for (toe, foot) in TOES.into_iter().zip(shown(p).feet) {
                        let x = p.pos.x + (toe + 2.5 + foot.x) * p.display_scale * facing(p);
                        let sole = p.pos.y - foot.y * p.display_scale;
                        let column =
                            FEET_X + (x - low.pos.x) * facing(low) / low.display_scale - slide;
                        let top = body.top + body.tilt(column.floor() as i32);
                        let head = low.pos.y + (f64::from(top) - FEET_Y) * low.display_scale;
                        let off = sole - head;
                        // A foot may be lifted, never sunk into the head.
                        faults.check(off <= 1.5 * large, || {
                            let k = s.level;
                            format!("{scales:?} {way} at {t:.2}, {k}: {off:.1} too deep")
                        });
                        touch += usize::from(off.abs() <= 1.5 * large);
                    }
                    let peak = s.level + 1 == s.len;
                    faults.check(touch >= 2 || peak, || {
                        format!("{scales:?} {way} at {t:.2}: {} floats", s.level)
                    });
                    checked += 1;
                }
            }
            assert_eq!(formed, scales.len(), "{scales:?} {way}");
            assert!(checked > 40, "{scales:?} {way}: {checked}");
            assert_eq!(day.social.stats.cancelled, 0);
        }
    }
}

#[test]
fn a_catch_is_a_hand_on_the_back() {
    for scale in [0.75, 1.0, 2.0] {
        for way in 0..WAYS {
            let mut day = Company::new(&[(1000.0, scale), (1000.0 + 160.0 * scale, scale)]);
            day.world.work_areas = vec![Rect::new(700.0, 0.0, 900.0, 3000.0)];
            for p in &mut day.pets {
                p.show_variant(Some(way));
            }
            day.ask(SocialKind::Tag);
            let mut caught = 0;
            let mut before: Option<f64> = None;
            for _ in 0..240 * 7 {
                let tag = |p: &Pet| p.rig.play.tag.filter(|_| p.social.is_some());
                let was = day
                    .pets
                    .iter()
                    .position(|p| tag(p).is_some_and(|t| t.chasing));
                if let Some(i) = was {
                    let (a, b) = (&day.pets[i], &day.pets[1 - i]);
                    let side = b.pos.x - 30.0 * scale * facing(a);
                    before = Some((side - palm(a).x) * facing(a) / scale);
                }
                day.step(STEP);
                let now = day
                    .pets
                    .iter()
                    .position(|p| tag(p).is_some_and(|t| t.chasing));
                if let (Some(a), Some(b)) = (was, now) {
                    if a != b {
                        caught += 1;
                        let off = before.unwrap();
                        assert!(off.abs() <= 9.0, "{scale} {way}: {off:.1} px from the back");
                    }
                }
            }
            assert!(caught > 0, "{scale} {way}: nobody was caught");
        }
    }
}

/// What flies over the gap is painted by both; at every moment one of the two
/// has all of it.
#[test]
fn nothing_that_is_thrown_over_breaks_between_two_windows() {
    let mut renderer = Renderer::new().unwrap();
    let mut faults = Faults::default();
    for (kind, way, ink, whole, times) in [
        (
            SocialKind::Comfort,
            comfort::HEART,
            0xFFE5405E,
            200,
            (1.26, 1.86),
        ),
        (
            SocialKind::DanceTogether,
            dance::WAVE,
            0xFFF2BC4B,
            60,
            (0.935, 1.1),
        ),
        (
            SocialKind::DanceTogether,
            dance::WAVE,
            0xFFF2BC4B,
            60,
            (2.385, 2.545),
        ),
        (SocialKind::Snowballs, 0, 0xFFEEF5FF, 40, (1.22, 1.58)),
        (SocialKind::Snowballs, 0, 0xFFEEF5FF, 40, (2.77, 3.13)),
        (SocialKind::Snowballs, 1, 0xFFEEF5FF, 40, (3.02, 3.38)),
    ] {
        for scales in [[1.0, 1.0], [0.75, 1.5], [2.0, 1.0]] {
            for far in [54.0, 80.0, HALFWAY] {
                let gap = far * (scales[0] + scales[1]);
                let mut pets = pair(kind, way, gap, scales, 1.0);
                for n in 0..=12 {
                    let t = times.0 + (times.1 - times.0) * f64::from(n) / 12.0;
                    let most = pets
                        .iter_mut()
                        .map(|p| {
                            at(p, t);
                            let frame = renderer.frame(p, false);
                            frame.pixels.iter().filter(|&&v| v == ink).count()
                        })
                        .max();
                    faults.check(most.unwrap() >= whole, || {
                        format!("{kind:?} {scales:?} {far} at {t:.2}: {most:?} pixels")
                    });
                }
            }
        }
    }
}

/// On its way over the floor the box is in one window or in the other, and it
/// slides on where the other one left it.
#[test]
fn a_present_is_handed_over_from_window_to_window() {
    let mut renderer = Renderer::new().unwrap();
    let mut faults = Faults::default();
    for scale in [0.75, 1.0, 2.0] {
        for gap in [96.0, 118.0, 140.0, 170.0] {
            for side in [1.0, -1.0] {
                let gap = gap * scale;
                let mut pets = pair(SocialKind::Present, 0, gap, [scale; 2], side);
                let (mut last, mut owners) = (None, Vec::new());
                for n in 0..=100 {
                    let t = 0.7 + f64::from(n) / 60.0;
                    let mut seen = Vec::new();
                    for (i, p) in pets.iter_mut().enumerate() {
                        at(p, t);
                        let feet = p.pos.x;
                        let frame = renderer.frame(p, false);
                        let shade = frame.pixels.iter().enumerate();
                        let xs: Vec<_> = shade
                            .filter(|(_, &v)| v == 0xFF2B_7344)
                            .map(|(i, _)| (i % WIDTH) as f64)
                            .collect();
                        if !xs.is_empty() {
                            let low = xs.iter().copied().fold(f64::MAX, f64::min);
                            let high = xs.iter().copied().fold(f64::MIN, f64::max);
                            faults.check(high - low > 36.0, || {
                                format!("{scale} {gap} {side} at {t:.2}: cut off")
                            });
                            let middle = (low + high + 1.0) / 2.0 - FEET_X;
                            seen.push((i, feet + middle * scale));
                        }
                    }
                    faults.check(seen.len() == 1, || {
                        format!("{scale} {gap} {side} at {t:.2}: {} boxes", seen.len())
                    });
                    let Some(&(owner, x)) = seen.first() else {
                        continue;
                    };
                    if owners.last() != Some(&owner) {
                        owners.push(owner);
                    }
                    if let Some(last) = last {
                        let way: f64 = x - last;
                        faults.check(way.abs() <= 5.0 * scale, || {
                            format!("{scale} {gap} {side} at {t:.2}: jumps by {way:.1}")
                        });
                    }
                    last = Some(x);
                }
                assert_eq!(owners, [0, 1], "{scale} {gap} {side}");
            }
        }
    }
}

#[test]
fn nothing_is_thrown_over_a_gap_that_is_too_wide() {
    for (kind, thrown) in [
        (SocialKind::Comfort, comfort::HEART),
        (SocialKind::DanceTogether, dance::WAVE),
    ] {
        for (gap, possible) in [(200.0, true), (296.0, false)] {
            let mut day = Company::new(&[(900.0, 1.0), (900.0 + gap, 1.0)]);
            let mut seen = [false; WAYS];
            let mut last = None;
            for _ in 0..14 {
                day.ask(kind);
                let way = variant(&day.pets[0], action(kind));
                assert_ne!(Some(way), last);
                last = Some(way);
                seen[way] = true;
                for p in &mut day.pets {
                    p.command(Command::Wander, &day.world);
                }
                day.step(STEP);
            }
            assert_eq!(seen[thrown], possible, "{kind:?} at {gap}");
            assert_eq!(
                seen.iter().filter(|seen| **seen).count(),
                2 + usize::from(possible)
            );
        }
    }
}

/// Every game that turns a pet over, broken off at any phase of that by
/// whatever can happen: the picture comes upright, in steps.
#[test]
fn a_turn_in_a_game_that_breaks_off_comes_upright() {
    use crate::engine::Knock;
    use crate::rig::tests::trunk;
    use std::f64::consts::{PI, TAU};
    let angle_of = |p: &Pet| crate::rig::turn(p).angle;
    let apart = |a: f64, b: f64| ((a - b + PI).rem_euclid(TAU) - PI).abs();
    let mut renderer = Renderer::new().unwrap();
    let mut faults = Faults::default();
    // Kind, way, from when on, and how many turned moments there have to be.
    for (kind, way, begin, least) in [
        (SocialKind::Greeting, 1, 2.2, 3),
        (SocialKind::DanceTogether, 2, 1.5, 4),
        (SocialKind::Comfort, 2, 2.0, 3),
        (SocialKind::Leapfrog, 1, 0.0, 3),
        (SocialKind::Leapfrog, 2, 0.0, 4),
    ] {
        for flip in [false, true] {
            let mut day = Company::new(&places(kind));
            if flip {
                let (a, b) = (day.pets[0].pos, day.pets[1].pos);
                (day.pets[0].pos, day.pets[1].pos) = (b, a);
            }
            for p in &mut day.pets {
                p.show_variant(Some(way));
            }
            day.ask(kind);
            let mut starts = Vec::new();
            for n in 0..240 * 6 {
                day.step(STEP);
                let t = n as f64 * STEP;
                // Other phases for the other side.
                if n % 71 == 35 * usize::from(flip) && t > begin {
                    if let Some(i) = day.pets.iter().position(|p| angle_of(p) != 0.0) {
                        starts.push((t, i, day.clone()));
                    }
                }
            }
            assert!(starts.len() >= least, "{kind:?} {way}: {}", starts.len());
            for (t, i, day) in &starts {
                for reason in [
                    "sit",
                    "wander",
                    "dance",
                    "jump",
                    "drag",
                    "contact",
                    "knock",
                    "partner called",
                    "partner dragged",
                ] {
                    let i = *i;
                    let mut now = day.clone();
                    let world = now.world.clone();
                    let p = &mut now.pets[i];
                    let mut angle = angle_of(p);
                    let mut at = trunk(&mut renderer, p);
                    let what = format!("{kind:?} {way} {flip} at {t:.2}, {reason}");
                    match reason {
                        "sit" => p.command(Command::Sit, &world),
                        "wander" => p.command(Command::Wander, &world),
                        "dance" => p.command(Command::Dance, &world),
                        "jump" => p.jump(),
                        "drag" => {
                            let hand = Vec2::new(p.pos.x, p.pos.y - 40.0);
                            p.drag_from_pointer(p.pos, hand, Vec2::default());
                        }
                        "contact" => p.contact_impact(Vec2::new(300.0, -100.0), true, None),
                        "knock" => assert!(p.knock_back(Knock {
                            direction: 1.0,
                            strength: 500.0,
                        })),
                        "partner called" => now.pets[1 - i].command(Command::Sit, &world),
                        _ => {
                            let (one, two) = (now.pets[i].pos, now.pets[1 - i].pos);
                            let aside = 4.0 * (two.x - one.x).signum();
                            now.pets[1 - i].drag_to(Vec2::new(two.x + aside, two.y));
                        }
                    }
                    for picture in 0..if reason == "knock" { 14 } else { 30 } {
                        let from = now.pets[i].pos;
                        for _ in 0..if picture == 0 { 0 } else { 4 } {
                            now.step(STEP);
                        }
                        let p = &now.pets[i];
                        let next = angle_of(p);
                        let jump = apart(next, angle);
                        faults.check(jump < PI / 3.0, || {
                            format!(
                                "{what}, picture {picture}: turns by {:.0}",
                                jump.to_degrees()
                            )
                        });
                        angle = next;
                        // Upright again after 0.2 s: painting is the slow part.
                        if picture > 14 {
                            continue;
                        }
                        let to = trunk(&mut renderer, p);
                        let (x, y) = (to.x - at.x, to.y - at.y);
                        let own = (x - p.pos.x + from.x).hypot(y - p.pos.y + from.y);
                        let far = x.hypot(y).min(own);
                        // A push-off goes from a crouch to a stretch in 0.04 s,
                        // and a body that rolls is flattened by the ground.
                        let limit = match reason {
                            "jump" => 25.0,
                            "knock" => 16.0,
                            _ => 14.0,
                        };
                        faults.check(far < limit, || {
                            format!("{what}, picture {picture}: moves by {far:.0}")
                        });
                        at = to;
                    }
                    faults.check(angle == 0.0 || reason == "knock", || {
                        format!("{what}: stays turned")
                    });
                }
            }
        }
    }
}

/// The pet that was pushed laughs about it when it is on its feet again, and
/// not at every stop on its way.
#[test]
fn a_pet_that_was_pushed_laughs_about_it_once() {
    let day = Company::new(&[(1000.0, 1.0), (1400.0, 1.0)]);
    let mut p = day.pets[0].clone();
    let mut plain = p.clone();
    p.rig_after(After::Rolled);
    let mut laughs = Vec::new();
    for n in 0..240 * 8 {
        // Up again after a second, then short walks with short stops.
        let t = n % 240;
        let state = match n {
            0..=239 => State::Dizzy,
            _ if t < 170 => State::Idle,
            _ => State::Walk,
        };
        for p in [&mut p, &mut plain] {
            if p.state != state {
                p.set_state_for_test(state);
            }
            p.state_duration = 100.0;
            p.update(STEP, &day.world);
        }
        let second = n / 240;
        if p.state == State::Idle && shown(&p) != shown(&plain) && laughs.last() != Some(&second) {
            laughs.push(second);
        }
    }
    assert_eq!(laughs, [1], "laughs in these seconds");
}

/// What the picture remembers decides nothing: a tower goes up and comes down
/// on the same ways if all of that is lost after every step.
#[test]
fn towers_do_not_depend_on_the_memory_of_the_picture() {
    let run = |sizes: &[f64], break_at: Option<usize>, forget: bool| {
        // Hardly wider than all of them: they meet on their way down.
        let wide = 78.0 * sizes.iter().sum::<f64>() + 60.0;
        let mut right = 1000.0 + 26.0;
        let places = sizes.iter().map(|size| {
            right += 80.0 * size;
            (right - 40.0 * size, *size)
        });
        let mut day = Company::new(&places.collect::<Vec<_>>());
        day.world.work_areas = vec![Rect::new(1000.0, 0.0, wide, 3000.0)];
        day.ask(SocialKind::Tower);
        let mut way = Vec::new();
        for n in 0..240 * 16 {
            day.step(STEP);
            if break_at == Some(n) {
                day.pets[1].command(Command::Wander, &day.world);
            }
            for p in &mut day.pets {
                if forget {
                    p.rig = crate::rig::Memory::default();
                }
                way.push((p.pos.x, p.pos.y, p.state));
            }
        }
        (way, day.social.stats.completed)
    };
    for sizes in [
        &[1.0; 2][..],
        &[1.0; 4],
        &[1.0, 1.5, 0.75, 1.0, 1.0],
        &[1.0; 8],
    ] {
        for break_at in [None, Some(700)] {
            let (one, two) = (run(sizes, break_at, false), run(sizes, break_at, true));
            assert_eq!(one.1, two.1);
            let differs = one.0.iter().zip(&two.0).position(|(a, b)| a != b);
            let at = differs.map(|n| (n / sizes.len()) as f64 * STEP);
            assert_eq!(at, None, "{sizes:?} {break_at:?}: other ways from there on");
        }
    }
}
