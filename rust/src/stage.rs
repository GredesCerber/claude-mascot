//! Room for scenes.
//!
//! A scene is wider than the pet that plays it: a fire burns well over a
//! hundred pixels to both sides. So a scene is a stage on its support. A pet
//! starts one of its own only where it fits, friends who have nothing to do
//! step off it, and nobody walks onto it. Runs inside the behavior
//! coordinator, after every step of the pets.
use crate::activities::{self, ActivityId, Answer};
use crate::engine::{Pet, State};
use crate::social::SocialKind;
use crate::{Rect, Vec2, World};

const CAP: usize = 8;
/// Half a body, arms included.
const HALF: f64 = 38.0;
/// Free floor between a stage and a friend who has stepped off it.
const CLEARANCE: f64 = 8.0;
/// Free floor between two friends who stand next to it.
const GAP: f64 = 14.0;
/// Nobody walks farther than this to make room for a scene that may wait.
const FARTHEST: f64 = 200.0;
/// A scene is watched from this far beyond its edge.
const EARSHOT: f64 = 170.0;
/// As near as a stick reaches into the fire.
const AT_THE_FIRE: f64 = CLEARANCE + 6.0;
/// Overlap that nobody sees.
const TOUCH: f64 = 4.0;
/// To get off a scene that is running they go twice as far, not more.
const ESCAPE: f64 = 2.0 * FARTHEST;
/// How far a game of two reaches beyond the bodies, and one with a run-up. A
/// game of tag may go anywhere on its support.
const GAME_ROOM: f64 = 60.0;
const WILD_ROOM: f64 = 240.0;
/// A way out across the scene counts as so much longer.
const ACROSS: f64 = 400.0;

type Span = (f64, f64);

fn overlap(a: Span, b: Span) -> f64 {
    a.1.min(b.1) - a.0.max(b.0)
}

/// The floor that this scene takes, played here and facing this way.
fn stage_of(p: &Pet, id: ActivityId, facing: f64) -> Span {
    let s = p.display_scale.clamp(0.5, 3.0);
    let (behind, ahead) = activities::reach(id);
    if facing < 0.0 {
        (p.pos.x - ahead * s, p.pos.x + behind * s)
    } else {
        (p.pos.x - behind * s, p.pos.x + ahead * s)
    }
}

/// What the plan has to know of a pet.
#[derive(Clone, Copy)]
struct Fact {
    /// The support it stands on.
    key: (Option<usize>, u64, i64),
    /// Where it is, or where it is walking to make room.
    x: f64,
    half: f64,
    /// The floor of its own that nobody else may use.
    keeps: Option<Span>,
    /// Plays a scene, and whether the user asked for it.
    scene: Option<bool>,
    /// Has nothing better to do.
    free: bool,
    /// Can be asked to go, though it is resting or busy with little things.
    movable: bool,
    /// Where the support lets it stand.
    span: Span,
}

impl Fact {
    fn new(p: &Pet, world: &World) -> Option<Self> {
        let key = p.behavior_support_key(world)?;
        let half = HALF * p.display_scale.clamp(0.5, 3.0);
        let scene = p
            .activity
            .filter(|_| p.state == State::Activity)
            .map(|id| stage_of(p, id, p.facing));
        let game = p.social.map(|s| {
            let other = p.pos.x + s.partner_offset.x;
            let room = match s.kind {
                SocialKind::Tag | SocialKind::Train => f64::INFINITY,
                SocialKind::Leapfrog | SocialKind::RoughPlay => WILD_ROOM,
                _ => GAME_ROOM,
            };
            let room = half + room * p.display_scale.clamp(0.5, 3.0);
            (p.pos.x.min(other) - room, p.pos.x.max(other) + room)
        });
        Some(Self {
            key,
            x: p.aside.unwrap_or(p.pos.x),
            half,
            keeps: scene.or(game),
            scene: scene.map(|_| p.plays_on_request()),
            free: p.has_time_to_move(world),
            movable: p.may_step_aside(world),
            span: p.surface_span(world),
        })
    }

    fn shares_support(&self, other: &Self) -> bool {
        self.key.0 == other.key.0
            && self.key.1 == other.key.1
            && (self.key.2 - other.key.2).abs() <= 6
    }

    fn body(&self) -> Span {
        (self.x - self.half, self.x + self.half)
    }
}

type Facts = [Option<Fact>; CAP];

/// The nearest place for this pet that is on no stage and in nobody's way.
fn free_spot(facts: &Facts, who: usize, typing: Option<Rect>, feet: f64) -> Option<f64> {
    let me = facts[who]?;
    let mut blocked = [(0.0, 0.0); CAP + 1];
    let mut n = 0;
    for (i, other) in facts.iter().enumerate() {
        let Some(other) = other.filter(|o| i != who && o.shares_support(&me)) else {
            continue;
        };
        let (span, room) = match other.keeps {
            Some(span) => (span, CLEARANCE),
            None => (other.body(), GAP),
        };
        blocked[n] = (span.0 - me.half - room, span.1 + me.half + room);
        n += 1;
    }
    if let Some(zone) = typing.filter(|z| feet > z.y && feet - 55.0 * me.half / HALF < z.bottom()) {
        blocked[n] = (
            zone.x - me.half - CLEARANCE,
            zone.right() + me.half + CLEARANCE,
        );
        n += 1;
    }
    let blocked = &blocked[..n];
    let fits = |x: f64| {
        x >= me.span.0
            && x <= me.span.1
            && !blocked.iter().any(|b| x > b.0 + 1e-6 && x < b.1 - 1e-6)
    };
    blocked
        .iter()
        .flat_map(|b| [b.0, b.1])
        .filter(|&x| fits(x))
        .map(|x| {
            let across = facts.iter().enumerate().any(|(i, other)| {
                i != who
                    && other.is_some_and(|o| {
                        o.scene.is_some() && o.shares_support(&me) && (o.x - x) * (o.x - me.x) < 0.0
                    })
            });
            ((x - me.x).abs() + if across { ACROSS } else { 0.0 }, x)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, x)| x)
}

/// Who has to go where, so that `owner` can use `stage`. None if somebody is in
/// the way who cannot go, or finds no place.
fn plan(
    facts: &Facts,
    owner: usize,
    stage: Span,
    world: &World,
    feet: f64,
) -> Option<[Option<f64>; CAP]> {
    let mut facts = *facts;
    let me = facts[owner].as_mut()?;
    me.keeps = Some(stage);
    let me = *me;
    let mut goals = [None; CAP];
    let mut on_it = [(0.0, 0usize); CAP];
    let mut n = 0;
    for (i, fact) in facts.iter_mut().enumerate() {
        let Some(other) = fact.filter(|o| i != owner && o.shares_support(&me)) else {
            continue;
        };
        if overlap(stage, other.keeps.unwrap_or(other.body())) <= TOUCH {
            continue;
        }
        if other.keeps.is_some() || !other.free {
            return None;
        }
        on_it[n] = ((other.x - me.x).abs(), i);
        n += 1;
        // Nobody walks across the scene to get out of it.
        if let Some(friend) = fact.as_mut() {
            if friend.x < me.x {
                friend.span.1 = friend.span.1.min(me.x);
            } else {
                friend.span.0 = friend.span.0.max(me.x);
            }
        }
    }
    // The outer ones first: the inner ones then go on past them.
    on_it[..n].sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, i) in &on_it[..n] {
        let x = free_spot(&facts, i, world.typing, feet)?;
        let friend = facts[i].as_mut()?;
        if (x - friend.x).abs() > FARTHEST * friend.half / HALF {
            return None;
        }
        friend.x = x;
        goals[i] = Some(x);
    }
    Some(goals)
}

/// Let scenes begin where they fit, end where two collide, and keep the others
/// off them.
pub(crate) fn direct(slots: &mut [Option<&mut Pet>], world: &World) {
    let mut facts: Facts = [None; CAP];
    for (fact, slot) in facts.iter_mut().zip(slots.iter()) {
        *fact = slot.as_deref().and_then(|p| Fact::new(p, world));
    }
    for i in 0..slots.len().min(CAP) {
        let friends = std::array::from_fn(|j| {
            let friend = facts[j].filter(|_| j != i)?;
            let near = facts[i].is_some_and(|me| friend.shares_support(&me));
            near.then_some((friend.x, friend.half))
        });
        if let Some(p) = slots[i].as_deref_mut() {
            p.company = friends.iter().any(Option::is_some);
            p.friends = friends;
        }
    }
    end_collisions(&mut facts, slots);
    begin_scenes(&mut facts, slots, world);
    clear_stages(&mut facts, slots, world);
    share_icons(slots);
    seat_audience(&mut facts, slots, world);
    for (i, slot) in slots.iter_mut().enumerate().take(CAP) {
        let Some(p) = slot.as_deref_mut() else {
            continue;
        };
        p.stages = [None; 2];
        let Some(me) = facts[i] else { continue };
        let tall = 90.0 * p.display_scale.clamp(0.5, 3.0);
        for (j, other) in facts.iter().enumerate() {
            let Some(stage) = other
                .filter(|o| j != i && o.scene.is_some() && o.shares_support(&me))
                .and_then(|o| o.keeps)
            else {
                continue;
            };
            // The nearest one on each side is all that a walk can meet.
            let side = usize::from((stage.0 + stage.1) * 0.5 > p.pos.x);
            let away = |r: Rect| (r.x + r.w * 0.5 - p.pos.x).abs();
            // Whoever only touches it is not on it.
            let (left, right) = (stage.0 + TOUCH, stage.1 - TOUCH);
            let rect = Rect::new(left, p.pos.y - tall, right - left, tall + 1.0);
            if p.stages[side].is_none_or(|old| away(rect) < away(old)) {
                p.stages[side] = Some(rect);
            }
        }
    }
}

/// Two scenes in one place: the one that nobody asked for ends, or that of the
/// pet with the higher id. Two that the user ordered both play.
fn end_collisions(facts: &mut Facts, slots: &mut [Option<&mut Pet>]) {
    for i in 0..CAP {
        for j in i + 1..CAP {
            let (Some(a), Some(b)) = (facts[i], facts[j]) else {
                continue;
            };
            let (Some(a_ordered), Some(b_ordered)) = (a.scene, b.scene) else {
                continue;
            };
            let (Some(one), Some(two)) = (a.keeps, b.keeps) else {
                continue;
            };
            if !a.shares_support(&b) || overlap(one, two) <= TOUCH || a_ordered && b_ordered {
                continue;
            }
            let loser = if b_ordered { i } else { j };
            if let Some(p) = slots[loser].as_deref_mut() {
                p.end_scene_early();
            }
            if let Some(fact) = facts[loser].as_mut() {
                fact.keeps = None;
                fact.scene = None;
                fact.free = true;
                fact.movable = true;
            }
        }
    }
}

fn begin_scenes(facts: &mut Facts, slots: &mut [Option<&mut Pet>], world: &World) {
    for i in 0..slots.len().min(CAP) {
        let Some(p) = slots[i].as_deref_mut() else {
            continue;
        };
        let Some(wish) = p.wish.take() else { continue };
        let Some(me) = facts[i].filter(|_| p.state == State::Idle && p.aside.is_none()) else {
            continue;
        };
        let feet = p.pos.y;
        let mut found = None;
        for id in p.scenes_like(wish) {
            // Either way round is as good.
            for facing in [p.facing, -p.facing] {
                if !p.in_sight(id, facing, world) {
                    continue;
                }
                let stage = stage_of(p, id, facing);
                if let Some(goals) = plan(facts, i, stage, world, feet) {
                    found = Some((id, facing, stage, goals));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let Some((id, facing, stage, goals)) = found else {
            p.no_room_for_scene();
            continue;
        };
        p.facing = facing;
        p.play_wish(id);
        facts[i] = Some(Fact {
            keeps: Some(stage),
            scene: Some(false),
            free: false,
            movable: false,
            ..me
        });
        for (j, slot) in slots.iter_mut().enumerate().take(CAP) {
            if let (Some(x), Some(friend)) = (goals[j], slot.as_deref_mut()) {
                friend.walk_aside(x);
                if let Some(fact) = facts[j].as_mut() {
                    fact.x = x;
                }
            }
        }
    }
}

/// One pet to an icon. Of two on their way to the same one the lower id goes on.
fn share_icons(slots: &mut [Option<&mut Pet>]) {
    let claims: [Option<(u64, usize, bool)>; CAP] = std::array::from_fn(|i| {
        let p = slots.get(i)?.as_deref()?;
        let icon = p.icon_claim()?;
        Some((p.id, icon, p.state == State::Watch))
    });
    for p in slots.iter_mut().take(CAP).flatten() {
        let mine = p.icon_claim();
        let plays = mine.is_some() && p.state == State::Watch;
        let taken = claims.map(|claim| {
            let (id, icon, busy) = claim.filter(|claim| claim.0 != p.id)?;
            let first = busy || !plays && (mine != Some(icon) || id < p.id);
            first.then_some(icon)
        });
        p.set_taken_icons(taken);
    }
}

/// Friends who got onto a stage in another way: the scene was ordered, or they
/// have just landed there.
fn clear_stages(facts: &mut Facts, slots: &mut [Option<&mut Pet>], world: &World) {
    for i in 0..slots.len().min(CAP) {
        let Some(me) = facts[i].filter(|me| me.movable && me.keeps.is_none()) else {
            continue;
        };
        let on_stage = |o: &Fact| {
            o.scene.is_some()
                && o.shares_support(&me)
                && o.keeps.is_some_and(|s| overlap(s, me.body()) > TOUCH)
        };
        if !facts.iter().flatten().any(on_stage) {
            continue;
        }
        let Some(p) = slots[i].as_deref_mut() else {
            continue;
        };
        let near = |x: &f64| (x - me.x).abs() <= ESCAPE * me.half / HALF;
        match free_spot(facts, i, world.typing, p.pos.y).filter(near) {
            Some(x) => {
                p.walk_aside(x);
                if let Some(fact) = facts[i].as_mut() {
                    fact.x = x;
                }
            }
            None => p.no_way_aside(),
        }
    }
}

/// Friends who stand about near a scene answer it, two at most.
fn seat_audience(facts: &mut Facts, slots: &mut [Option<&mut Pet>], world: &World) {
    let count = slots.len().min(CAP);
    for i in 0..count {
        let Some(actor) = slots[i].as_deref() else {
            continue;
        };
        let (id, feet) = (actor.id, actor.pos);
        let playing = actor.activity.filter(|_| actor.state == State::Activity);
        let clock = actor.state_time;
        let eyes = actor.eye_position();
        let mut watchers = 0;
        let mut newest = f64::INFINITY;
        for slot in slots.iter_mut().take(count).flatten() {
            let Some((_, answer)) = slot
                .watch
                .filter(|w| w.0 == id && slot.state == State::Watch)
            else {
                continue;
            };
            if answer == Answer::Marshmallow && playing.is_none() {
                slot.end_watch();
                continue;
            }
            watchers += 1;
            newest = newest.min(slot.state_time);
        }
        let (Some(scene), Some(me)) = (playing, facts[i]) else {
            continue;
        };
        let Some(stage) = me.keeps else { continue };
        let answer = Answer::to(scene);
        let long = answer.map_or(0.0, Answer::duration);
        let first = Answer::cue(scene);
        let last = (scene.duration() - long).max(first + 0.9);
        // One after the other, and not before there is something to see.
        if watchers >= 2 || newest < 0.5 || !(first..last).contains(&clock) {
            continue;
        }
        let gap = |o: &Fact| (stage.0 - o.body().1).max(o.body().0 - stage.1);
        let nearest = (0..count)
            .filter(|&j| j != i)
            .filter_map(|j| facts[j].map(|o| (j, o)))
            .filter(|(_, o)| o.free && o.shares_support(&me) && gap(o) < EARSHOT * o.half / HALF)
            .min_by(|a, b| gap(&a.1).total_cmp(&gap(&b.1)));
        let Some((j, friend)) = nearest else { continue };
        let Some(p) = slots[j].as_deref_mut() else {
            continue;
        };
        if answer == Some(Answer::Marshmallow) && gap(&friend) > AT_THE_FIRE * friend.half / HALF {
            // Nearer to the fire first; the next pass finds it there.
            let edge = if friend.x < me.x { stage.0 } else { stage.1 };
            let side = (friend.x - me.x).signum();
            let x = edge + side * (friend.half + CLEARANCE);
            let alone = !facts.iter().enumerate().any(|(k, o)| {
                k != j
                    && k != i
                    && o.is_some_and(|o| {
                        o.shares_support(&me)
                            && overlap(
                                o.keeps.unwrap_or(o.body()),
                                (x - friend.half, x + friend.half),
                            ) > 0.0
                    })
            });
            // Nor through the place where the user types.
            let clear = !p.sweeps_typing(world, Vec2::new(x, feet.y), 0.0);
            if alone && clear && p.watch_cooldown <= 0.0 && p.cares_to_watch(world) {
                p.watch_cooldown = 0.0;
                p.walk_aside(x);
                facts[j] = Some(Fact { x, ..friend });
            }
            continue;
        }
        if p.cares_to_watch(world) {
            p.begin_watch(id, Vec2::new(feet.x, eyes.y), answer);
            facts[j] = Some(Fact {
                free: false,
                ..friend
            });
        }
    }
}
