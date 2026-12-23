//! Pets live their life for a long time while windows come and go and somebody
//! plays with them. Whatever happens, some things must never be seen.
//!
//! The short run is a test like any other. The long one:
//! `cargo test --release --lib ten_minutes -- --ignored --nocapture`, with
//! `SOAK_MINUTES`, `SOAK_SEEDS` and `SOAK_FIRST` if it has to be another one.
use super::*;
use crate::behavior::{BehaviorCoordinator, BehaviorSettings};
use crate::contacts::ContactCoordinator;
use crate::engine::{Command, Skin, GRAVITY};
use crate::render::{Renderer, WIDTH};
use crate::social::SocialCoordinator;
use crate::{Rect, WindowInfo, World};
use std::collections::BTreeMap;

const STEP: f64 = 1.0 / 240.0;
/// Steps of the simulation between two pictures.
const PER_PICTURE: usize = 4;
const AREA: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 1920.0,
    h: 1040.0,
};
/// A color that no prop has, so that the body can be told from them.
const INK: u32 = 0x3FA7D7;

struct Dice(u64);

impl Dice {
    /// 0 to 1.
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.roll()
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f64) as usize).min(n - 1)
    }

    /// Whether something that happens every `seconds` happens in this picture.
    fn every(&mut self, seconds: f64) -> bool {
        self.roll() < PER_PICTURE as f64 * STEP / seconds
    }
}

/// Somebody has a pet in the hand: which, until when, from where to where.
struct Hand {
    pet: usize,
    from: Vec2,
    to: Vec2,
    at: f64,
    long: f64,
    throw: Vec2,
}

/// A window on its way.
struct Move {
    id: usize,
    speed: Vec2,
    until: f64,
}

struct Desktop {
    dice: Dice,
    world: World,
    pets: Vec<Pet>,
    contacts: ContactCoordinator,
    behavior: BehaviorCoordinator,
    social: SocialCoordinator,
    hand: Option<Hand>,
    moves: Vec<Move>,
    pointer: Vec2,
    next_window: usize,
    now: f64,
    /// The last thing that somebody did, for the report.
    event: String,
}

impl Desktop {
    fn new(seed: u64, count: usize) -> Self {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let sizes = [1.0, 1.0, 0.75, 1.0, 1.5, 1.0, 2.0, 1.25];
        let pets = (0..count)
            .map(|i| {
                let x = 120.0 + 220.0 * i as f64;
                let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(x, 50.0));
                p.display_scale = sizes[(i + seed as usize) % sizes.len()];
                p.body_color = INK;
                p.rng = seed.wrapping_mul(7919).wrapping_add(i as u64 * 104_729) | 1;
                p
            })
            .collect();
        let mut desktop = Self {
            world: World {
                work_areas: vec![AREA],
                cursor: Vec2::new(-5000.0, -5000.0),
                ..World::default()
            },
            pets,
            contacts: ContactCoordinator::new(),
            behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            social: SocialCoordinator::new(),
            hand: None,
            moves: Vec::new(),
            pointer: Vec2::new(dice.between(100.0, 1800.0), 500.0),
            next_window: 1,
            now: 0.0,
            event: String::from("start"),
            dice,
        };
        desktop.open();
        desktop.open();
        desktop
    }

    fn open(&mut self) {
        let d = &mut self.dice;
        let (w, h) = (d.between(260.0, 1100.0), d.between(160.0, 600.0));
        let x = d.between(-60.0, AREA.w - w + 60.0);
        let y = d.between(150.0, AREA.h - h.min(500.0));
        self.world.windows.push(WindowInfo {
            id: self.next_window,
            rect: Rect::new(x, y, w, h),
            title: format!("window {}", self.next_window),
            active: false,
            fullscreen: false,
            is_file_manager: self.next_window.is_multiple_of(4),
            is_desktop_icon: false,
        });
        self.event = format!("window {} opens", self.next_window);
        self.next_window += 1;
    }

    fn windows(&mut self) {
        let count = self.world.windows.len();
        if count < 5 && self.dice.every(14.0) {
            self.open();
        }
        if count > 1 && self.dice.every(18.0) {
            let window = self.world.windows.remove(self.dice.below(count));
            self.event = format!("window {} closes", window.id);
        }
        let count = self.world.windows.len();
        if count > 0 && self.dice.every(11.0) {
            let d = &mut self.dice;
            let id = self.world.windows[d.below(count)].id;
            // Pushed gently, pulled, or thrown across the screen.
            let fast = [60.0, 300.0, 1500.0][d.below(3)];
            let speed = Vec2::new(d.between(-fast, fast), d.between(-fast, fast) * 0.6);
            let until = self.now + d.between(0.2, 1.6);
            self.moves.push(Move { id, speed, until });
            self.event = format!("window {id} moves at {:.0}, {:.0}", speed.x, speed.y);
        }
        let now = self.now;
        self.moves.retain(|m| m.until > now);
        for m in &self.moves {
            if let Some(w) = self.world.windows.iter_mut().find(|w| w.id == m.id) {
                let dt = PER_PICTURE as f64 * STEP;
                // Whole pixels, as Windows does it.
                w.rect.x = (w.rect.x + m.speed.x * dt)
                    .round()
                    .clamp(-200.0, AREA.w - w.rect.w + 200.0);
                w.rect.y = (w.rect.y + m.speed.y * dt).round().clamp(120.0, 1070.0);
            }
        }
        if count > 1 && self.dice.every(25.0) {
            let window = self.world.windows.remove(self.dice.below(count));
            self.event = format!("window {} comes to the front", window.id);
            self.world.windows.push(window);
        }
    }

    fn person(&mut self) {
        let d = &mut self.dice;
        if d.every(1.5) {
            self.pointer = Vec2::new(d.between(0.0, AREA.w), d.between(100.0, AREA.h));
        }
        if self.world.cursor.x < -1000.0 {
            self.world.cursor = self.pointer;
        }
        let c = &mut self.world.cursor;
        c.x += (self.pointer.x - c.x) * 0.06;
        c.y += (self.pointer.y - c.y) * 0.06;
        // Away for a while, now and then.
        self.world.idle_seconds = if (self.now % 200.0) > 150.0 {
            self.now % 200.0 - 80.0
        } else {
            0.0
        };
        let i = d.below(self.pets.len());
        if d.every(6.0) {
            let command = match d.below(14) {
                0 | 1 => Command::Wander,
                2 => Command::Sit,
                3 => Command::Sleep,
                4 | 5 => Command::Climb,
                6 => Command::Chase,
                7 => Command::Dance,
                8 => Command::Wave,
                9 => Command::Laptop,
                10 => Command::Stretch,
                11 => Command::LookAround,
                _ => {
                    let catalog = crate::activities::CATALOG;
                    Command::Activity(catalog[d.below(catalog.len())].id)
                }
            };
            self.pets[i].command(command, &self.world);
            self.event = format!("{} is told {command:?}", self.pets[i].id);
        }
        if d.every(20.0) {
            self.pets[i].jump();
            self.event = format!("{} is told to jump", self.pets[i].id);
        }
        if d.every(30.0) {
            self.pets[i].pet();
            self.event = format!("{} is petted", self.pets[i].id);
        }
        if self.pets.len() > 1 && d.every(12.0) {
            let kinds = [
                SocialKind::Greeting,
                SocialKind::HighFive,
                SocialKind::DanceTogether,
                SocialKind::ShareLaptop,
                SocialKind::Comfort,
                SocialKind::Tag,
                SocialKind::Leapfrog,
                SocialKind::RoughPlay,
                SocialKind::Tower,
                SocialKind::Tower,
            ];
            let kind = kinds[d.below(kinds.len())];
            self.social.request_for(self.pets[i].id, Some(kind));
            self.event = format!("{} is asked for {kind:?}", self.pets[i].id);
        }
        if self.hand.is_none() && d.every(7.0) {
            let from = self.pets[i].pos;
            let far = [80.0, 500.0, 1500.0][d.below(3)];
            let to = Vec2::new(
                (from.x + d.between(-far, far)).clamp(5.0, AREA.w - 5.0),
                (from.y - d.between(-50.0, far * 0.7)).clamp(60.0, AREA.h - 2.0),
            );
            let hard = [0.0, 500.0, 2500.0][d.below(3)];
            self.hand = Some(Hand {
                pet: i,
                from,
                to,
                at: self.now,
                long: d.between(0.15, 1.6),
                throw: Vec2::new(d.between(-hard, hard), d.between(-hard, hard * 0.4)),
            });
            self.event = format!("{} is taken", self.pets[i].id);
        }
        if let Some(hand) = &self.hand {
            let u = (self.now - hand.at) / hand.long;
            let p = &mut self.pets[hand.pet];
            if u < 1.0 {
                let w = corner_ease(u);
                let at = Vec2::new(
                    hand.from.x + (hand.to.x - hand.from.x) * w,
                    hand.from.y + (hand.to.y - hand.from.y) * w,
                );
                let grip = Vec2::new(at.x, at.y - 40.0 * p.display_scale);
                self.world.cursor = grip;
                p.drag_from_pointer(at, grip, Vec2::default());
            } else {
                p.release_from_pointer(hand.throw);
                self.event = format!("{} is let go at {:.0?}", p.id, hand.throw);
                self.hand = None;
            }
        }
    }

    /// Everything up to the next picture, in the order of the application.
    fn next(&mut self) {
        self.windows();
        self.person();
        for _ in 0..PER_PICTURE {
            for p in &mut self.pets {
                p.update(STEP, &self.world);
            }
            self.contacts
                .update(STEP, self.pets.iter_mut(), &self.world);
            self.behavior
                .update(STEP, self.pets.iter_mut(), &self.world);
            self.social.update(STEP, self.pets.iter_mut(), &self.world);
            self.now += STEP;
        }
    }
}

/// What the last picture of a pet showed.
#[derive(Clone, Copy)]
struct Seen {
    pos: Vec2,
    vel: Vec2,
    body: Vec2,
    angle: f64,
    state: State,
    held: bool,
    owned: bool,
    /// Since when it is in the air, in this state, on this spot.
    air: Option<f64>,
    state_since: f64,
    still: (Vec2, f64),
    floats: Option<f64>,
    hangs: Option<f64>,
    scene: Option<usize>,
    /// Place of the body in the pose.
    at: Vec2,
}

/// Seed, number of pets, id, second.
type Who = (u64, usize, u64, u64);

/// One kind of fault: how often, and how large, whose and what.
type Kind = (usize, Vec<(f64, Who, String)>);

/// All faults of a run by kind: how many, and the worst ones.
#[derive(Default)]
struct Report {
    faults: BTreeMap<&'static str, Kind>,
    /// Whom the checks look at.
    who: Who,
    /// The longest time in every state.
    longest: BTreeMap<String, f64>,
    /// The furthest moves of the drawn body and turns between two pictures.
    moves: Vec<f64>,
    turns: Vec<f64>,
    air: f64,
    pictures: usize,
}

impl Report {
    fn fault(&mut self, kind: &'static str, size: f64, what: impl FnOnce() -> String) {
        let (count, worst) = self.faults.entry(kind).or_default();
        *count += 1;
        if worst.len() < 20 || size > worst.last().unwrap().0 {
            // Of one and the same fault only the worst picture.
            match worst.iter_mut().find(|(_, who, _)| *who == self.who) {
                Some(known) if known.0 >= size => return,
                Some(known) => *known = (size, self.who, what()),
                None => worst.push((size, self.who, what())),
            }
            worst.sort_by(|a, b| b.0.total_cmp(&a.0));
            worst.truncate(20);
        }
    }

    fn print(&mut self) {
        println!(
            "{} pictures, longest flight {:.2} s",
            self.pictures, self.air
        );
        println!("longest in a state: {:.1?}", self.longest);
        for (name, all) in [("moves", &mut self.moves), ("turns", &mut self.turns)] {
            all.sort_by(f64::total_cmp);
            let at = |share: f64| all[((all.len() - 1) as f64 * share) as usize];
            println!(
                "{name}: 99% {:.2}, 99.9% {:.2}, 99.99% {:.2}, most {:.2}",
                at(0.99),
                at(0.999),
                at(0.9999),
                at(1.0)
            );
        }
        for (kind, (count, worst)) in &self.faults {
            println!("== {kind}: {count}");
            for (size, _, what) in worst {
                println!("   {size:.2}: {what}");
            }
        }
    }
}

/// Middle of the painted body in the world, without the props.
fn middle(renderer: &mut Renderer, p: &Pet) -> Option<Vec2> {
    let canvas = renderer.frame(p, false);
    let (mut across, mut down) = ([0_u32; 512], [0_u32; 512]);
    let mut count = 0;
    for (i, &v) in canvas.pixels.iter().enumerate() {
        if v == 0xFF00_0000 | INK {
            across[i % WIDTH] += 1;
            down[i / WIDTH] += 1;
            count += 1;
        }
    }
    // Hidden behind something: no body to follow.
    if count < 600 {
        return None;
    }
    let half = |bins: &[u32]| {
        let mut sum = 0;
        bins.iter().position(|n| {
            sum += n;
            2 * sum >= count
        })
    };
    let k = scale(p);
    Some(Vec2::new(
        p.pos.x + (half(&across)? as f64 - crate::render::FEET_X) * k,
        p.pos.y + (half(&down)? as f64 - crate::render::FEET_Y) * k,
    ))
}

/// Between two pictures the drawn body moves with the pet, and by itself no
/// further than this. The quickest thing it does is a push-off: out of a deep
/// crouch, hip 10 px down and the body pressed to 0.84, to a stretch of 1.17
/// within 0.04 s, for a leap over a friend out of a deeper one still. That lifts
/// the middle by up to 21 px, most of it in one picture.
const MOVE: f64 = 22.0;
/// A pet spins by at most 14 rad/s; the quickest turn of a scene takes 0.2 s
/// for a half circle. With the steps of 7.5 degrees that is 45 in a picture.
const TURN: f64 = 45.5;

fn longest_flight() -> f64 {
    // Straight up from the ground with the highest speed there is, and down.
    2.0 * 2050.0 / GRAVITY + 0.2
}

fn soak(seed: u64, count: usize, minutes: f64, report: &mut Report) {
    let mut desktop = Desktop::new(seed, count);
    let mut renderer = Renderer::new().unwrap();
    let mut seen: Vec<Option<Seen>> = vec![None; count];
    let flight = longest_flight();
    // Seed, number of pets, id, from when to when: every picture of that one.
    let trace = std::env::var("SOAK_TRACE").ok().map(|line| {
        let v: Vec<f64> = line.split(',').map(|v| v.parse().unwrap()).collect();
        (v[0] as u64, v[1] as usize, v[2] as u64, v[3], v[4])
    });
    for _ in 0..(minutes * 3600.0) as usize {
        desktop.next();
        let now = desktop.now;
        for i in 0..count {
            let p = &desktop.pets[i];
            report.pictures += 1;
            let pose = pose(p);
            let turn = turn(p);
            let last = seen[i];
            report.who = (seed, count, p.id, now as u64);
            let place = |what: String| {
                format!(
                    "{what} | seed {seed} of {count}, {now:.2} s, pet {} x{} {:?}<-{:?} {:.2} s at \
                     {:.0},{:.0} v {:.0},{:.0} {:?} scene {:?} pose {:.0},{:.0} hidden {:.1} | {}",
                    p.id,
                    p.display_scale,
                    p.state,
                    last.map(|l| l.state),
                    p.state_time,
                    p.pos.x,
                    p.pos.y,
                    p.vel.x,
                    p.vel.y,
                    p.social.map(|s| (s.kind, s.elapsed)),
                    last.and_then(|l| l.scene).or(p.activity.map(|id| id.index())),
                    pose.x,
                    pose.y,
                    pose.hidden,
                    desktop.event
                )
            };
            let sum = std::cell::Cell::new(turn.angle);
            pose.zip(pose, |a, _| {
                sum.set(sum.get() + a);
                a
            });
            let fine = [p.pos.x, p.pos.y, p.vel.x, p.vel.y, p.tilt, sum.get()]
                .iter()
                .all(|v| v.is_finite());
            if !fine {
                report.fault("not a number", 1.0, || place(String::new()));
                continue;
            }
            // Outside.
            let out = (AREA.x - p.pos.x)
                .max(p.pos.x - AREA.right())
                .max(AREA.y - p.pos.y)
                .max(p.pos.y - AREA.bottom());
            // Whoever holds on to the pointer hangs from it, over the edge too.
            let out = if p.state == State::Hold || p.dragging {
                out - 70.0 * p.display_scale
            } else {
                out
            };
            if out > 0.5 {
                report.fault("outside", out, || place(String::new()));
            }
            let flies = matches!(p.state, State::Fall | State::Thrown | State::Jump) && !p.dragging;
            // Every bounce and every push of a friend begins a new flight.
            let pull = GRAVITY * PER_PICTURE as f64 * STEP;
            let pushed = last.is_some_and(|l| (p.vel.y - l.vel.y - pull).abs() > 100.0);
            let since = last.and_then(|l| l.air).filter(|_| !pushed);
            let air = flies.then(|| since.unwrap_or(now));
            if let Some(since) = air {
                report.air = report.air.max(now - since);
                if now - since > flight {
                    report.fault("too long in the air", now - since, || place(String::new()));
                }
            }
            if p.state == State::Social && p.social.is_none() {
                report.fault("plays with nobody", p.state_time, || place(String::new()));
            }
            // Support and soles.
            let half = 24.0 * p.display_scale;
            let perched = p.social_motion.is_some();
            let ground = [AREA.bottom()]
                .into_iter()
                .chain(desktop.world.windows.iter().filter_map(|w| {
                    let over = p.pos.x + half >= w.rect.x && p.pos.x - half <= w.rect.right();
                    over.then_some(w.rect.y)
                }))
                .map(|y| (p.pos.y - y).abs())
                .fold(f64::MAX, f64::min);
            let on_feet = !p.dragging && !perched && (stands(p.state) || p.state == State::Land);
            // A window that jumps is a picture ahead of whoever stands on it.
            let hangs =
                (on_feet && ground > 1.5).then(|| last.and_then(|l| l.hangs).unwrap_or(now));
            if hangs.is_some_and(|since| now - since > 0.03) {
                report.fault("stands on nothing", ground, || place(String::new()));
            }
            if trace.is_some_and(|(s, n, id, from, to)| {
                (s, n, id) == (seed, count, p.id) && (from..to).contains(&now)
            }) {
                println!("{}", place(format!("{:?}", p.behavior_velocity)));
            }
            let mut floats = None;
            if on_feet && turn.angle == 0.0 && finish::current(p).is_none() {
                let low = pose.feet.iter().map(|foot| foot.y).fold(f64::MAX, f64::min);
                if low < -1.0 && !rest::rests(p.state) && p.rig.leaving.is_none() {
                    report.fault("soles in the ground", -low, || place(String::new()));
                }
                if low > 1.0 {
                    let since = last.and_then(|l| l.floats).unwrap_or(now);
                    floats = Some(since);
                    if now - since > 0.7 {
                        report.fault("soles over the ground", now - since, || {
                            place(format!("{low:.1} px"))
                        });
                    }
                }
            }
            // The drawn body.
            let body = middle(&mut renderer, p).filter(|_| pose.hidden < 0.5);
            if let (Some(last), Some(body)) = (last, body) {
                let own = Vec2::new(p.pos.x - last.pos.x, p.pos.y - last.pos.y);
                let all = Vec2::new(body.x - last.body.x, body.y - last.body.y);
                let far = all.x.hypot(all.y).min((all.x - own.x).hypot(all.y - own.y)) / scale(p);
                // Scenes of the old drawing begin without a hand-off.
                // A costume or a cloud covers a part of the body: then the pose tells.
                let far = if last.scene.is_some() {
                    far.min((pose.x - last.at.x).hypot(pose.y - last.at.y))
                } else {
                    far
                };
                let known = last.body.x.is_finite() && last.owned && owns(p);
                if known {
                    report.moves.push(far);
                }
                // What a scene does inside of itself is a matter of its own tests.
                // A body that was thrown back up came down first, and one that
                // hangs from a pointer swings as far as its spring goes.
                let fell = if pushed { last.vel.y.max(0.0) } else { 0.0 };
                let most = match p.state {
                    State::Hold => 27.0,
                    _ => MOVE + fell * PER_PICTURE as f64 * STEP / scale(p),
                };
                let scene =
                    p.state == last.state && (p.state == State::Activity || calm::tells(p.state));
                if known && !scene && far > most && !(p.dragging && last.held) {
                    report.fault("body jumps", far, || {
                        place(format!(
                            "{:.0},{:.0} own {:.0},{:.0}",
                            all.x, all.y, own.x, own.y
                        ))
                    });
                }
                // The pet itself.
                let speed = last.vel.x.hypot(last.vel.y).max(p.vel.x.hypot(p.vel.y));
                let way = own.x.hypot(own.y);
                // A somersault over a rim is the way of the window, not a speed.
                let speed = if p.state == State::Climb {
                    1200.0
                } else {
                    speed
                };
                // Two friends may push at once, with 600 px/s each.
                let limit = 1.3 * speed.max(400.0) * PER_PICTURE as f64 * STEP + 20.0;
                let carried = desktop.moves.iter().any(|m| Some(m.id) == p.surface_id);
                let hangs = p.state == State::Hold || last.state == State::Hold;
                // Somebody in the hand of a person is pressed into the others.
                let hangs = hangs || desktop.hand.is_some();
                if way > limit && !hangs && !p.dragging && !last.held && !carried {
                    report.fault("pet is moved", way, || {
                        place(format!("{:.0},{:.0} at {speed:.0}", own.x, own.y))
                    });
                }
                let angle = (turn.angle - last.angle).to_degrees();
                let angle = ((angle + 180.0).rem_euclid(360.0) - 180.0).abs();
                report.turns.push(angle);
                if angle > TURN {
                    report.fault("body turns at once", angle, || place(String::new()));
                }
            }
            let same = last.is_some_and(|l| l.state == p.state);
            let state_since = last.filter(|_| same).map_or(now, |l| l.state_since);
            let entry = report.longest.entry(format!("{:?}", p.state)).or_default();
            *entry = entry.max(now - state_since);
            let still = last
                .filter(|l| same && l.still.0 == p.pos)
                .map_or((p.pos, now), |l| l.still);
            let rests = matches!(
                p.state,
                State::Sit | State::Sleep | State::Hold | State::Chase | State::Activity
            );
            if !rests && now - still.1 > 45.0 {
                report.fault("stuck", now - still.1, || place(String::new()));
            }
            seen[i] = Some(Seen {
                pos: p.pos,
                vel: p.vel,
                body: body.unwrap_or(Vec2::new(f64::NAN, f64::NAN)),
                angle: turn.angle,
                state: p.state,
                held: p.dragging,
                owned: owns(p),
                air,
                state_since,
                still,
                floats,
                hangs,
                scene: p.activity.map(|id| id.index()),
                at: Vec2::new(pose.x, pose.y),
            });
        }
    }
}

/// Minutes of a run for one, three and eight pets.
fn runs(seeds: std::ops::Range<u64>, minutes: [f64; 3]) {
    let mut report = Report::default();
    for (count, minutes) in [1, 3, 8].into_iter().zip(minutes) {
        for seed in seeds.clone() {
            soak(seed, count, minutes, &mut report);
        }
    }
    report.print();
    assert!(report.faults.is_empty());
}

#[test]
fn a_busy_desktop_shows_nothing_impossible() {
    runs(1..2, [0.15, 0.15, 0.1]);
}

#[test]
#[ignore = "takes minutes; run it optimized"]
fn ten_minutes_on_a_busy_desktop_show_nothing_impossible() {
    let set = |name: &str| std::env::var(name).ok()?.parse::<f64>().ok();
    let first = set("SOAK_FIRST").unwrap_or(1.0) as u64;
    let seeds = set("SOAK_SEEDS").unwrap_or(4.0) as u64;
    runs(
        first..first + seeds,
        [set("SOAK_MINUTES").unwrap_or(10.0); 3],
    );
}
