//! Deterministic, bounded coordinator for friendly interactions between pets.
use crate::{
    engine::{Pet, Skin, State},
    holidays::Holiday,
    Rect, Vec2, World,
};

#[path = "social_fireworks.rs"]
mod fireworks;
#[path = "social_hands.rs"]
mod hands;
#[path = "social_jury.rs"]
mod jury;
#[path = "social_rivals.rs"]
mod rivals;
#[path = "social_toys.rs"]
mod toys;
#[path = "social_train.rs"]
mod train;

const CAP: usize = 8;
/// Two pets are a tower.
const TOWERS: usize = CAP / 2;
const PAIRS: usize = CAP / 2;
/// Not enough friends for a tower or a train: until the next look.
const ASKS_AGAIN: f64 = 12.0;
/// So long two who were sent inwards are remembered.
const SENT_FOR: f64 = 10.0;

#[derive(Clone, Copy, Debug)]
struct Sent {
    ids: [u64; 2],
    at: f64,
    asked: bool,
}
const TICK: f64 = 0.1;
const INITIAL_DELAY: f64 = 2.0;
// A long scene can use up its entire start-based cooldown. Give both pets
// a brief break between games so they can finish the reaction and settle.
const COMPLETED_PAIR_REST: f64 = 2.0;
const MAX_DISTANCE: f64 = 600.0;
const GRAVITY: f64 = crate::engine::GRAVITY;
const PAIR_CAP: usize = CAP * (CAP - 1) / 2;
pub(crate) const REPLY_DELAY: f64 = 0.55;
/// The palms meet: `rig::social::five`.
const PALMS_MEET: f64 = 8.0 / 12.0;
/// The cloud is gone, the heart has arrived, the clown has fallen.
const COMFORTED: f64 = 2.2;
/// The box is open: `rig::social::gift`.
const UNWRAPPED: f64 = 3.0;
const GREETING_DISTANCE: f64 = 300.0;
const NEARBY_APPROACH_DISTANCE: f64 = 440.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialKind {
    Greeting,
    HighFive,
    DanceTogether,
    ShareLaptop,
    Comfort,
    Tag,
    Tower,
    Leapfrog,
    /// Friendly shove: square up, a short charge, then the partner tumbles.
    RoughPlay,
    /// A snowball fight. Of their own accord only in winter.
    Snowballs,
    /// Two or more in a row that ride along the floor.
    Train,
    /// One brings a box, the other opens it.
    Present,
}

/// Distance at which the rough-play charge stops just short of body contact.
const ROUGH_PLAY_REACH: f64 = 80.0;
/// A catch so late in a game of tag ends it.
const LAST_CATCH: f64 = 1.6;
/// Square-up pause before the rough-play charge.
const ROUGH_PLAY_SQUARE_UP: f64 = 0.8;

/// Per-frame movement owned by the social coordinator. The normal pet physics
/// still advances these motions; this is only an intent/landing contract.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SocialMotion {
    Run { target_x: f64, speed: f64 },
    Leap { target: Vec2, owner_id: u64 },
    Perch { target: Vec2, owner_id: u64 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialRole {
    Initiator,
    Partner,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SocialActivity {
    pub kind: SocialKind,
    pub role: SocialRole,
    pub partner_id: u64,
    pub elapsed: f64,
    /// Vector from this pet's feet to its partner's feet, in desktop pixels.
    pub partner_offset: Vec2,
}

pub(crate) const SIGN_OFF_DURATION: f64 = 5.0 / 12.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SignOff {
    pub role: SocialRole,
    pub started: f64,
    pub direction: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SocialStats {
    pub started: u64,
    pub completed: u64,
    pub cancelled: u64,
}

#[derive(Clone, Copy, Debug)]
struct Pair {
    a: u64,
    b: u64,
    kind: SocialKind,
    elapsed: f64,
    duration: f64,
    phase: f64,
    chaser: u64,
    /// The one of two that is comforted.
    low: u64,
    support: Rect,
    upper: u64,
    tower_anchor_dx: f64,
    leapfrog_jumps: u8,
    scales: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
struct TowerGroup {
    ids: [u64; CAP],
    len: usize,
    support: Rect,
    stack_x: f64,
    next_upper: usize,
    phase: TowerPhase,
    elapsed: f64,
    formation_time: f64,
    dismounting: usize,
    direction: f64,
    /// The floor to both sides that is free to jump down to.
    floor: (f64, f64),
    clear_wait: f64,
    active_id: u64,
    active_target: Vec2,
    active_vx: f64,
    horizontal_started: bool,
    scales: [f64; CAP],
    /// When everybody landed on the tower and jumped off, for the picture.
    landed: [f64; CAP],
    left: [f64; CAP],
    /// When the one in the air will land.
    due: [f64; CAP],
    /// The user puts it together, see `social_hands.rs`: `away` is how far a
    /// member still is from its place, `speed` how fast it falls.
    by_hand: bool,
    away: [Vec2; CAP],
    speed: [f64; CAP],
    /// When it comes down on its own.
    ends: Option<f64>,
    /// The most that have stood in it, for what they say.
    tallest: usize,
    quiet: bool,
    way: usize,
    /// How far each one stands beside the one below, since it was put there so.
    askew: [f64; CAP],
    /// It leans too far: when it falls.
    falls: Option<f64>,
    /// How long it stands.
    patience: f64,
    /// Another tower that it looks at, and how high it was when it last did.
    rival: Option<crate::rig::Rival>,
    measured: usize,
    /// The one beside it falls against it: when that hits, and to which side.
    struck: Option<(f64, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TowerPhase {
    Forming,
    Holding,
    Dismounting,
}
impl TowerGroup {
    /// Sideways speed with which level `k` jumps off a finished tower. Every
    /// one gets a landing place of its own, to both sides in turn as long as
    /// there is room, the higher ones further out.
    fn leaves(&self, k: usize) -> f64 {
        let up = |k: usize| 330.0 * self.scales[k];
        let time = |k: usize| {
            let height = self.support.y - self.height(k);
            (up(k) + (up(k) * up(k) + 2.0 * GRAVITY * height).sqrt()) / GRAVITY
        };
        // The last place taken on the left and on the right, and whose it is.
        let mut taken: [Option<(f64, usize)>; 2] = [None; 2];
        let mut side = usize::from(self.direction > 0.0);
        let mut place = 0.0;
        for level in 1..=k {
            let next = |side: usize| match taken[side] {
                Some((at, who)) => at + 39.0 * (self.scales[who] + self.scales[level]),
                // As far as it always was, so that it clears the ones below.
                None => 310.0 * time(level),
            };
            let room = |side: usize| {
                let edge = if side == 0 {
                    self.stack_x - self.floor.0
                } else {
                    self.floor.1 - self.stack_x
                };
                edge - 38.0 * self.scales[level] - next(side)
            };
            if room(side) < 0.0 && room(1 - side) > room(side) {
                side = 1 - side;
            }
            place = next(side);
            taken[side] = Some((place, level));
            if level < k {
                side = 1 - side;
            }
        }
        // Fast enough to be clear of the next head before it sinks to it.
        let speed = (place / time(k)).clamp(265.0, 600.0);
        if side == 0 {
            -speed
        } else {
            speed
        }
    }

    /// Where the feet of level `k` stand.
    fn height(&self, k: usize) -> f64 {
        let rise = |two: &[f64]| 55.0 * two[0].max(two[1]);
        self.support.y - self.scales[..=k].windows(2).map(rise).sum::<f64>()
    }

    /// Tell every member what the whole tower looks like.
    fn show(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        for k in 1..self.len {
            let Some(p) = find(refs, n, self.ids[k]).and_then(|i| refs[i].as_deref()) else {
                return;
            };
            if let Some(SocialMotion::Leap { target, .. }) = p.social_motion {
                if self.due[k].is_infinite() {
                    let fall = p.vel.y * p.vel.y + 2.0 * GRAVITY * (target.y - p.pos.y);
                    let time = (fall.max(0.0).sqrt() - p.vel.y) / GRAVITY;
                    self.due[k] = self.formation_time + time;
                }
            }
        }
        let mut stack = crate::rig::Stack {
            due: self.due,
            len: self.len,
            scales: self.scales,
            by_hand: self.by_hand,
            ends: self.ends,
            rival: self.rival,
            ..crate::rig::Stack::EMPTY
        };
        for k in 0..self.len {
            let Some(p) = find(refs, n, self.ids[k]).and_then(|i| refs[i].as_deref()) else {
                return;
            };
            stack.sides[k] = if p.facing < 0.0 { -1.0 } else { 1.0 };
            let up = k == 0
                || matches!(p.social_motion, Some(SocialMotion::Perch { .. }))
                    && !(self.by_hand && self.landed[k].is_infinite());
            if up && self.landed[k].is_infinite() {
                self.landed[k] = self.formation_time;
            } else if !up && self.landed[k].is_finite() && self.left[k].is_infinite() {
                self.left[k] = self.formation_time;
            }
        }
        (stack.landed, stack.left) = (self.landed, self.left);
        for k in 0..self.len {
            let Some(p) = find(refs, n, self.ids[k]).and_then(|i| refs[i].as_deref_mut()) else {
                return;
            };
            p.left_tower = self.left[k].is_finite();
            p.rig_stack(crate::rig::Stack { level: k, ..stack });
            if let Some(social) = &mut p.social {
                social.elapsed = self.formation_time;
            }
        }
    }
}
impl Default for Pair {
    fn default() -> Self {
        Self {
            a: 0,
            b: 0,
            kind: SocialKind::Greeting,
            elapsed: 0.0,
            duration: 0.0,
            phase: 0.0,
            chaser: 0,
            low: 0,
            support: Rect::default(),
            upper: 0,
            tower_anchor_dx: 0.0,
            leapfrog_jumps: 4,
            scales: [1.0; 2],
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Cooldown {
    id: u64,
    remaining: f64,
}
impl Default for Cooldown {
    fn default() -> Self {
        Self {
            id: 0,
            remaining: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Approach {
    a: u64,
    b: u64,
    kind: SocialKind,
    support: Rect,
    target_x: f64,
    last_seen: Vec2,
    elapsed: f64,
    scales: [f64; 2],
    manual: bool,
}

#[derive(Clone, Copy, Debug)]
struct Encounter {
    initiator: u64,
    partner: u64,
    kind: SocialKind,
    at: f64,
}

/// Fixed-size social scheduler. Pet identity is always resolved by stable id.
#[derive(Clone)]
pub struct SocialCoordinator {
    pub enabled: bool,
    /// Autonomous social frequency: 0 disables starts; 50 preserves the default.
    pub frequency: u8,
    accumulator: f64,
    age: f64,
    pairs: [Option<Pair>; 4],
    /// Several may stand at the same time.
    towers: [Option<TowerGroup>; TOWERS],
    catch: Option<toys::Catch>,
    prank: Option<toys::Prank>,
    /// Who has just been put down on the floor, and when.
    guest: Option<(u64, f64)>,
    /// How often a pet was put down next to a scene.
    visits: u64,
    /// The throw that friends watch, and how many had marks so far.
    show: Option<jury::Show>,
    train: Option<train::Train>,
    train_at: f64,
    fireworks: Option<fireworks::Show>,
    /// How many there have been.
    shows: u64,
    jury: u64,
    approach: Option<Approach>,
    tower_invitation_at: f64,
    /// What the top of another tower will say to that of this one.
    reply: Option<rivals::Reply>,
    /// Two who went away from the edge of the screen for a game, when, and
    /// whether the user waits for that.
    sent: [Option<Sent>; PAIRS],
    cooldowns: [Cooldown; CAP],
    encounters: [Option<Encounter>; PAIR_CAP],
    request: Option<(Option<u64>, Option<SocialKind>)>,
    request_age: f64,
    refusal: Option<crate::dialogue::SpeechEvent>,
    last_kind: Option<SocialKind>,
    pub stats: SocialStats,
}
impl Default for SocialCoordinator {
    fn default() -> Self {
        Self::new()
    }
}
impl SocialCoordinator {
    pub fn new() -> Self {
        Self {
            enabled: true,
            frequency: 50,
            accumulator: 0.0,
            age: 0.0,
            pairs: [None; 4],
            towers: [None; TOWERS],
            catch: None,
            prank: None,
            guest: None,
            visits: 0,
            show: None,
            train: None,
            train_at: 60.0,
            fireworks: None,
            shows: 0,
            jury: 0,
            approach: None,
            reply: None,
            sent: [None; PAIRS],
            tower_invitation_at: 20.0,
            cooldowns: [Cooldown::default(); CAP],
            encounters: [None; PAIR_CAP],
            request: None,
            request_age: 0.0,
            refusal: None,
            last_kind: None,
            stats: SocialStats::default(),
        }
    }
    /// Request an interaction on the next scheduler tick. `None` chooses by deterministic id order.
    pub fn request(&mut self, kind: Option<SocialKind>) {
        self.request = Some((None, kind));
        self.request_age = 0.0;
        self.refusal = None;
    }
    /// Request a specific interaction with a selected pet and its nearest eligible friend.
    pub fn request_for(&mut self, pet_id: u64, kind: Option<SocialKind>) {
        self.request = Some((Some(pet_id), kind));
        self.request_age = 0.0;
        self.refusal = None;
    }

    /// Whether anything is asked for or going on. While two go away from the edge
    /// of the screen for a game, it is still asked for.
    pub fn is_busy(&self) -> bool {
        self.request.is_some()
            || self.approach.is_some()
            || self.pairs.iter().any(Option::is_some)
            || self.has_tower()
            || self.train.is_some()
    }

    /// Convenience request used by the desktop menu.
    pub fn request_tag(&mut self, pet_id: Option<u64>) {
        self.request = Some((pet_id, Some(SocialKind::Tag)));
        self.request_age = 0.0;
        self.refusal = None;
    }

    /// Convenience request used by the desktop menu.
    pub fn request_tower(&mut self, pet_id: Option<u64>) {
        self.request = Some((pet_id, Some(SocialKind::Tower)));
        self.request_age = 0.0;
        self.refusal = None;
    }

    pub fn update<'a>(
        &mut self,
        dt: f64,
        pets: impl IntoIterator<Item = &'a mut Pet>,
        world: &World,
    ) {
        let mut refs: [Option<&'a mut Pet>; CAP] = std::array::from_fn(|_| None);
        let mut count = 0;
        for pet in pets.into_iter().take(CAP) {
            refs[count] = Some(pet);
            count += 1;
        }
        let step = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        self.age += step;
        if self.request.is_some() {
            self.request_age += step;
        }
        for c in &mut self.cooldowns {
            c.remaining = (c.remaining - step).max(0.0);
        }
        // Not a game of theirs, so it does not need the setting for those.
        self.advance_fireworks(&mut refs, count, world);
        if !self.enabled {
            self.cancel_all(&mut refs, count, world);
            for pet in refs.iter_mut().flatten() {
                (pet.set_down, pet.stacked, pet.awaits) = (false, false, None);
                (pet.tossed, pet.taken) = (false, false);
            }
            self.request = None;
            return;
        }
        self.accumulator += step;
        if self.request_age > 3.0
            || self.request.is_some_and(|(id, kind)| {
                id.is_some_and(|target| {
                    find(&refs, count, target).is_none_or(|i| {
                        refs[i].as_deref().is_some_and(|p| {
                            let tower_resting =
                                matches!(kind, Some(SocialKind::Tower | SocialKind::Train))
                                    && matches!(p.state, State::Sit | State::Dance | State::Wave);
                            !tower_resting
                                && matches!(
                                    p.state,
                                    State::Sit
                                        | State::Sleep
                                        | State::Climb
                                        | State::Fall
                                        | State::Jump
                                        | State::Thrown
                                        | State::Hold
                                        | State::Peek
                                        | State::Dance
                                        | State::Wave
                                        | State::Activity
                                        | State::Dizzy
                                )
                        })
                    })
                })
            })
        {
            if let Some((target, _)) = self.request.take() {
                let speaker = target.and_then(|id| find(&refs, count, id)).or_else(|| {
                    (0..count).find(|&i| refs[i].as_deref().is_some_and(|p| p.skin == Skin::Claude))
                });
                if let Some(i) = speaker {
                    let event = self.refusal.unwrap_or_else(|| {
                        let initiator = refs[i].as_deref().unwrap();
                        let has_free_friend = (0..count)
                            .any(|j| j != i && free_eligible(&refs, j, world, self, true));
                        let same_platform = (0..count).any(|j| {
                            j != i
                                && free_eligible(&refs, j, world, self, true)
                                && same_support(initiator, refs[j].as_deref().unwrap(), world)
                        });
                        if !free_eligible(&refs, i, world, self, true) {
                            crate::dialogue::SpeechEvent::SocialSelfBusy
                        } else if !has_free_friend {
                            crate::dialogue::SpeechEvent::SocialBusy
                        } else if !same_platform {
                            crate::dialogue::SpeechEvent::SocialTooFar
                        } else {
                            crate::dialogue::SpeechEvent::SocialNoRoom
                        }
                    });
                    refs[i].as_deref_mut().unwrap().speak(event, 2.5);
                }
            }
            self.refusal = None;
        }
        self.advance_approach(&mut refs, count, world, step);
        self.advance_pairs(&mut refs, count, world, step);
        self.advance_hands(&mut refs, count, world);
        self.advance_toys(&mut refs, count, world, step);
        self.advance_towers(&mut refs, count, world, step);
        self.advance_train(&mut refs, count, world);
        if step == 0.0 && self.request.is_some() {
            self.tick(&mut refs, count, world);
        }
        while self.accumulator >= TICK {
            self.accumulator -= TICK;
            self.tick(&mut refs, count, world);
        }
        // Movement, collisions and new games have all settled for this step.
        // Both renderers now use the same midpoint, even if the initiator is
        // on the right or the user has reordered their pets.
        for i in 0..count {
            let Some(scene) = refs[i].as_deref().and_then(|p| p.social) else {
                continue;
            };
            let Some(j) = find(&refs, count, scene.partner_id) else {
                continue;
            };
            let (peer, size) = {
                let p = refs[j].as_deref().unwrap();
                (p.pos, p.display_scale)
            };
            let p = refs[i].as_deref_mut().unwrap();
            p.rig_meet(size);
            p.social.as_mut().unwrap().partner_offset =
                Vec2::new(peer.x - p.pos.x, peer.y - p.pos.y);
        }
    }

    fn advance_pairs(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        for ix in 0..self.pairs.len() {
            let Some(mut pair) = self.pairs[ix] else {
                continue;
            };
            if pair.kind == SocialKind::Leapfrog {
                let ai = find(refs, n, pair.a);
                let bi = find(refs, n, pair.b);
                let valid = match (ai, bi) {
                    (Some(a), Some(b)) => {
                        let pa = refs[a].as_deref().unwrap();
                        let pb = refs[b].as_deref().unwrap();
                        pa.social.is_some_and(|s| {
                            s.kind == SocialKind::Leapfrog && s.partner_id == pair.b
                        }) && pb.social.is_some_and(|s| {
                            s.kind == SocialKind::Leapfrog && s.partner_id == pair.a
                        }) && !pa.dragging
                            && !pb.dragging
                            && !pa.chase
                            && !pb.chase
                            && [pa.display_scale, pb.display_scale] == pair.scales
                            && [(pa, pair.a), (pb, pair.b)].into_iter().all(|(p, id)| {
                                let grounded = p.socially_supported(world)
                                    && support_rect_matches(p, pair.support, world);
                                if id != pair.upper {
                                    p.state == State::Social && grounded
                                } else {
                                    match p.social_motion {
                                        Some(SocialMotion::Leap { .. }) => {
                                            matches!(
                                                p.state,
                                                State::Crouch | State::Jump | State::Fall
                                            ) && (p.state != State::Crouch || grounded)
                                        }
                                        Some(SocialMotion::Perch { .. }) => {
                                            p.state == State::Social
                                        }
                                        None => p.state == State::Social && grounded,
                                        _ => false,
                                    }
                                }
                            })
                            && support_exists(
                                pair.support,
                                world,
                                Vec2::new(pa.pos.x, pair.support.y),
                            )
                    }
                    _ => false,
                };
                if !valid {
                    self.pairs[ix] = None;
                    self.finish_pair(pair, refs, n, world, false);
                    continue;
                }
                pair.elapsed += dt;
                for i in [ai, bi].into_iter().flatten() {
                    if let Some(s) = refs[i].as_deref_mut().and_then(|p| p.social.as_mut()) {
                        s.elapsed = pair.elapsed;
                    }
                }
                let jumper_id = pair.upper;
                let croucher_id = if jumper_id == pair.a { pair.b } else { pair.a };
                let landed=find(refs,n,jumper_id).is_some_and(|i|matches!(refs[i].as_deref().unwrap().social_motion,Some(SocialMotion::Perch{owner_id,..}) if owner_id==croucher_id));
                if landed {
                    for i in [ai, bi].into_iter().flatten() {
                        refs[i].as_deref_mut().unwrap().rig_landed(pair.elapsed);
                    }
                    if let Some(i) = find(refs, n, jumper_id) {
                        let p = refs[i].as_deref_mut().unwrap();
                        p.social_motion = None;
                        p.state = State::Social;
                        p.state_time = 0.0;
                    }
                    pair.chaser = pair.chaser.saturating_add(1);
                    if pair.chaser >= pair.leapfrog_jumps as u64 {
                        self.pairs[ix] = None;
                        self.finish_pair(pair, refs, n, world, true);
                        continue;
                    }
                    pair.phase = 0.4;
                } else if pair.phase > 0.0 {
                    pair.phase = (pair.phase - dt).max(0.0);
                    if pair.phase == 0.0 {
                        let target_for = |id: u64| {
                            let other = if id == pair.a { pair.b } else { pair.a };
                            let ji = find(refs, n, id)?;
                            let ci = find(refs, n, other)?;
                            leapfrog_target(
                                refs[ji].as_deref().unwrap(),
                                refs[ci].as_deref().unwrap(),
                                pair.support,
                            )
                            .filter(|target| leapfrog_landing_clear(refs, n, id, other, *target))
                            .and_then(|target| {
                                crate::leapfrog::plan(
                                    refs[ji].as_deref().unwrap(),
                                    refs[ci].as_deref().unwrap(),
                                    target,
                                    world,
                                )
                                .map(|arc| (id, other, target, arc))
                            })
                        };
                        // At a ledge, hop back over the crouching friend instead
                        // of abandoning the game after just one or two jumps.
                        let Some((next, other_id, target, arc)) =
                            target_for(croucher_id).or_else(|| target_for(jumper_id))
                        else {
                            self.pairs[ix] = None;
                            self.finish_pair(pair, refs, n, world, false);
                            continue;
                        };
                        pair.upper = next;
                        for (id, role, other) in [
                            (
                                pair.a,
                                if pair.a == next {
                                    SocialRole::Initiator
                                } else {
                                    SocialRole::Partner
                                },
                                pair.b,
                            ),
                            (
                                pair.b,
                                if pair.b == next {
                                    SocialRole::Initiator
                                } else {
                                    SocialRole::Partner
                                },
                                pair.a,
                            ),
                        ] {
                            if let Some(i) = find(refs, n, id) {
                                if let Some(s) = refs[i].as_deref_mut().unwrap().social.as_mut() {
                                    s.role = role;
                                    s.partner_id = other;
                                    s.elapsed = pair.elapsed;
                                }
                                refs[i]
                                    .as_deref_mut()
                                    .unwrap()
                                    .say_social(SocialKind::Leapfrog, role);
                            }
                        }
                        if let Some(i) = find(refs, n, next) {
                            let jumper = refs[i].as_deref_mut().unwrap();
                            jumper.prepare_leapfrog(target, other_id, arc);
                        }
                        show_leap(refs, n, [next, other_id], target, arc, pair.elapsed);
                    }
                }
                if pair.elapsed >= pair.duration {
                    self.pairs[ix] = None;
                    self.finish_pair(pair, refs, n, world, true);
                } else {
                    self.pairs[ix] = Some(pair);
                }
                continue;
            }
            if pair.kind == SocialKind::RoughPlay {
                self.advance_rough_play(ix, pair, refs, n, world, dt);
                continue;
            }
            let ai = find(refs, n, pair.a);
            let bi = find(refs, n, pair.b);
            if matches!(pair.kind, SocialKind::Tag | SocialKind::Tower) {
                let valid = match (ai, bi) {
                    (Some(a), Some(b)) => {
                        let pa = refs[a].as_deref().unwrap();
                        let pb = refs[b].as_deref().unwrap();
                        let common = active_marker(pa, pair, pair.a, pair.b)
                            && active_marker(pb, pair, pair.b, pair.a)
                            && !pa.dragging
                            && !pb.dragging
                            && !pa.chase
                            && !pb.chase;
                        common
                            && if pair.kind == SocialKind::Tower {
                                pa.socially_supported(world)
                                    && support_rect_matches(pa, pair.support, world)
                                    && matches!(pb.state, State::Jump | State::Social | State::Fall)
                            } else {
                                pa.socially_supported(world)
                                    && pb.socially_supported(world)
                                    && pa.surface_id == pb.surface_id
                                    && same_support(pa, pb, world)
                                    && support_rect_matches(pa, pair.support, world)
                                    && support_rect_matches(pb, pair.support, world)
                            }
                    }
                    _ => false,
                };
                let landed = if pair.kind == SocialKind::Tower {
                    find(refs, n, pair.upper).is_some_and(|i| {
                        refs[i].as_deref().is_some_and(|p| {
                            matches!(p.social_motion, Some(crate::social::SocialMotion::Perch { owner_id, .. }) if owner_id == if pair.upper == pair.a { pair.b } else { pair.a })
                        })
                    })
                } else {
                    false
                };
                if !valid {
                    self.pairs[ix] = None;
                    self.finish_pair(pair, refs, n, world, false);
                    continue;
                }
                pair.elapsed += dt;
                pair.phase = if pair.kind == SocialKind::Tower {
                    if landed {
                        pair.phase + dt
                    } else {
                        0.0
                    }
                } else {
                    (pair.phase - dt).max(0.0)
                };
                if pair.kind == SocialKind::Tag {
                    let pa = refs[ai.unwrap()].as_deref().unwrap();
                    let pb = refs[bi.unwrap()].as_deref().unwrap();
                    // Catch before physical body contacts keep the actors apart.
                    let catch_distance =
                        84.0 * pa.display_scale.max(pb.display_scale).clamp(0.5, 3.0);
                    // The last catch is the end of the game, not of a chase
                    // that has only just begun.
                    let last = pair.elapsed > pair.duration - LAST_CATCH;
                    let caught = (pa.pos.x - pb.pos.x).abs() <= catch_distance && pair.phase <= 0.0;
                    if caught && last {
                        self.pairs[ix] = None;
                        self.finish_pair(pair, refs, n, world, true);
                        continue;
                    }
                    if caught {
                        pair.chaser = if pair.chaser == pair.a {
                            pair.b
                        } else {
                            pair.a
                        };
                        pair.phase = 0.7;
                        for id in [pair.a, pair.b] {
                            if let Some(i) = find(refs, n, id) {
                                let pet = refs[i].as_deref_mut().unwrap();
                                pet.hush();
                                if id != pair.chaser {
                                    // Seen at once, see `render::speech_visible`.
                                    let partner =
                                        pet.social.is_some_and(|s| s.role == SocialRole::Partner);
                                    pet.speak(
                                        crate::dialogue::SpeechEvent::TagCaught,
                                        if partner { 1.0 } else { 2.2 },
                                    );
                                }
                            }
                        }
                    }
                    self.set_tag_motion(pair, refs, n);
                } else if landed {
                    self.set_perch_anchor(pair, refs, n);
                }
                let finished = if pair.kind == SocialKind::Tag {
                    pair.elapsed >= pair.duration
                } else {
                    pair.phase >= 2.5
                };
                for id in [pair.a, pair.b] {
                    if let Some(i) = find(refs, n, id) {
                        if let Some(s) = refs[i].as_deref_mut().and_then(|p| p.social.as_mut()) {
                            s.elapsed = pair.elapsed;
                        }
                    }
                }
                if finished {
                    self.pairs[ix] = None;
                    self.finish_pair(pair, refs, n, world, true);
                } else {
                    self.pairs[ix] = Some(pair);
                }
                continue;
            }
            let valid = match (ai, bi) {
                (Some(a), Some(b)) => {
                    let pa = refs[a].as_deref().unwrap();
                    let pb = refs[b].as_deref().unwrap();
                    active_marker(pa, pair, pair.a, pair.b)
                        && active_marker(pb, pair, pair.b, pair.a)
                        && !pa.dragging
                        && !pb.dragging
                        && !pa.chase
                        && !pb.chase
                        && active_state(pa, pair, dt)
                        && active_state(pb, pair, dt)
                        && pa.socially_supported(world)
                        && pb.socially_supported(world)
                        && same_support(pa, pb, world)
                        && (pa.pos.y - pb.pos.y).abs() <= 20.0
                        && (pa.pos.x - pb.pos.x).hypot(pa.pos.y - pb.pos.y)
                            <= social_distance_range(
                                pair.kind,
                                pa.display_scale.max(pb.display_scale).clamp(0.5, 3.0),
                            )
                            .1 * 1.1
                }
                _ => false,
            };
            if !valid {
                self.pairs[ix] = None;
                self.finish_pair(pair, refs, n, world, false);
                continue;
            }
            let reply_at = match pair.kind {
                SocialKind::HighFive => PALMS_MEET,
                SocialKind::Comfort => COMFORTED,
                SocialKind::Present => UNWRAPPED,
                _ => REPLY_DELAY,
            };
            let reply_now = pair.elapsed < reply_at && pair.elapsed + dt >= reply_at;
            pair.elapsed += dt;
            for (idx, id) in [(ai.unwrap(), pair.a), (bi.unwrap(), pair.b)] {
                if let Some(pet) = refs[idx].as_deref_mut() {
                    if let Some(s) = pet.social.as_mut() {
                        if s.partner_id == if id == pair.a { pair.b } else { pair.a } {
                            s.elapsed = pair.elapsed;
                        }
                    }
                }
            }
            if reply_now && has_delayed_reply(pair.kind) {
                let (mut answers, mut first) = (bi.unwrap(), ai.unwrap());
                if pair.kind == SocialKind::Comfort && pair.low == pair.a {
                    (answers, first) = (first, answers);
                }
                let pet = refs[answers].as_deref_mut().unwrap();
                pet.say_social(pair.kind, SocialRole::Partner);
                if pet.bubble.is_some() && in_turn(pair.kind) {
                    refs[first].as_deref_mut().unwrap().hush();
                }
            }
            if pair.elapsed >= pair.duration {
                self.pairs[ix] = None;
                self.finish_pair(pair, refs, n, world, true)
            } else {
                self.pairs[ix] = Some(pair)
            }
        }
    }

    /// Rough play: both square up, the initiator charges and stops just short
    /// of body contact, then the partner receives a friendly tumble. Any loss
    /// of ownership (drag, command, chase, lost support) cancels without a shove.
    fn advance_rough_play(
        &mut self,
        ix: usize,
        mut pair: Pair,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        let (Some(ai), Some(bi)) = (find(refs, n, pair.a), find(refs, n, pair.b)) else {
            self.pairs[ix] = None;
            self.finish_pair(pair, refs, n, world, false);
            return;
        };
        let valid = {
            let pa = refs[ai].as_deref().unwrap();
            let pb = refs[bi].as_deref().unwrap();
            active_marker(pa, pair, pair.a, pair.b)
                && active_marker(pb, pair, pair.b, pair.a)
                && !pa.dragging
                && !pb.dragging
                && !pa.chase
                && !pb.chase
                && matches!(pa.state, State::Social | State::Run)
                && pb.state == State::Social
                && pa.socially_supported(world)
                && pb.socially_supported(world)
                && same_support(pa, pb, world)
        };
        if !valid {
            self.pairs[ix] = None;
            self.finish_pair(pair, refs, n, world, false);
            return;
        }
        pair.elapsed += dt;
        for i in [ai, bi] {
            if let Some(s) = refs[i].as_deref_mut().and_then(|p| p.social.as_mut()) {
                s.elapsed = pair.elapsed;
            }
        }
        let (ax, bx, scale) = {
            let pa = refs[ai].as_deref().unwrap();
            let pb = refs[bi].as_deref().unwrap();
            (
                pa.pos.x,
                pb.pos.x,
                pa.display_scale.max(pb.display_scale).clamp(0.5, 3.0),
            )
        };
        let direction = if bx >= ax { 1.0 } else { -1.0 };
        if pair.chaser == 0 {
            pair.phase = (pair.phase - dt).max(0.0);
            if pair.phase <= 0.0 {
                pair.chaser = 1;
                let p = refs[ai].as_deref_mut().unwrap();
                p.facing = direction;
                p.social_motion = Some(SocialMotion::Run {
                    target_x: bx - direction * ROUGH_PLAY_REACH * scale,
                    speed: 230.0,
                });
            }
        } else if (bx - ax).abs() <= (ROUGH_PLAY_REACH + 8.0) * scale {
            self.pairs[ix] = None;
            self.finish_pair(pair, refs, n, world, true);
            if let Some(p) = refs[ai].as_deref_mut() {
                p.vel = Vec2::default();
                p.squash = p.squash.max(0.4);
                p.rig_after(crate::rig::After::Pushed);
            }
            if let Some(p) = refs[bi].as_deref_mut() {
                p.rig_after(crate::rig::After::Rolled);
                p.play_knock(direction);
            }
            return;
        }
        if pair.elapsed >= pair.duration {
            self.pairs[ix] = None;
            self.finish_pair(pair, refs, n, world, true);
        } else {
            self.pairs[ix] = Some(pair);
        }
    }

    fn start_tower(
        &mut self,
        target: Option<u64>,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        manual: bool,
    ) -> bool {
        // A friend who waits for the one in the air may become a tower itself.
        if self.catch.is_some() {
            return false;
        }
        // On their own they build one at a time; the user may want more.
        let Some(slot) = self.free_tower().filter(|_| manual || !self.has_tower()) else {
            return false;
        };
        let base_i = target
            .and_then(|id| {
                find(refs, n, id).filter(|&i| tower_eligible(refs, i, world, self, manual))
            })
            .or_else(|| {
                target
                    .is_none()
                    .then(|| {
                        (0..n)
                            .filter(|&i| tower_eligible(refs, i, world, self, manual))
                            .filter(|&i| {
                                let base = pet_at(refs, i);
                                (0..n).any(|j| {
                                    j != i
                                        && tower_eligible(refs, j, world, self, manual)
                                        && same_support(base, pet_at(refs, j), world)
                                })
                            })
                            .min_by_key(|&i| refs[i].as_deref().unwrap().id)
                    })
                    .flatten()
            });
        let Some(mut base_i) = base_i else {
            return false;
        };
        let base = refs[base_i].as_deref().unwrap();
        let base_id = base.id;
        let support = support_rect(base, world);
        let mut candidates: Vec<(u64, usize)> = (0..n)
            .filter_map(|i| {
                let p = refs[i].as_deref()?;
                (tower_eligible(refs, i, world, self, manual) && same_support(base, p, world))
                    .then_some((p.id, i))
            })
            .collect();
        candidates.sort_by_key(|x| x.0);
        let mut chosen = [0u64; CAP];
        let mut len = 0;
        chosen[len] = base_id;
        len += 1;
        for (id, _) in candidates {
            if id != base_id && len < CAP {
                chosen[len] = id;
                len += 1;
            }
        }
        if len < 2 {
            return false;
        }
        if !manual && pet_at(refs, base_i).has_zones(world) {
            let base = pet_at(refs, base_i);
            let crosses = chosen[..len].iter().any(|&id| {
                find(refs, n, id)
                    .is_some_and(|i| play_crosses_typing(base, pet_at(refs, i), None, world))
            });
            // The tower itself stands high above its base.
            let height = 55.0 * len as f64 * base.display_scale.clamp(0.5, 3.0);
            // In the end they jump off it to both sides.
            let size = base.display_scale.clamp(0.5, 3.0);
            let wide = (140.0 + 65.0 * len as f64) * size;
            let lands = [-wide, wide]
                .into_iter()
                .any(|way| base.sweeps_typing(world, Vec2::new(base.pos.x + way, base.pos.y), 0.0));
            if crosses || lands || base.sweeps_typing(world, base.pos, height) {
                return false;
            }
        }
        // Not right beside a tower that stands already, if there is a choice.
        let crowded = |id: u64| {
            find(refs, n, id).is_some_and(|i| {
                let p = pet_at(refs, i);
                let room = 150.0 * p.display_scale.clamp(0.5, 3.0);
                self.towers.iter().flatten().any(|g| {
                    (g.support.y - p.pos.y).abs() <= 3.0 && (g.stack_x - p.pos.x).abs() < room
                })
            })
        };
        if len == 2 && crowded(chosen[0]) && !crowded(chosen[1]) {
            chosen.swap(0, 1);
            base_i = find(refs, n, chosen[0]).unwrap_or(base_i);
        }
        if len > 2 {
            let mid = support.x + support.w * 0.5;
            let slot = (0..len)
                .min_by(|&a, &b| {
                    let ax = find(refs, n, chosen[a])
                        .map(|i| refs[i].as_deref().unwrap().pos.x)
                        .unwrap_or(mid);
                    let bx = find(refs, n, chosen[b])
                        .map(|i| refs[i].as_deref().unwrap().pos.x)
                        .unwrap_or(mid);
                    crowded(chosen[a])
                        .cmp(&crowded(chosen[b]))
                        .then_with(|| (ax - mid).abs().total_cmp(&(bx - mid).abs()))
                        .then_with(|| chosen[a].cmp(&chosen[b]))
                })
                .unwrap_or(0);
            chosen.swap(0, slot);
            base_i = find(refs, n, chosen[0]).unwrap_or(base_i);
            let center = refs[base_i].as_deref().unwrap().pos.x;
            chosen[1..len].sort_by(|a, b| {
                let ax = find(refs, n, *a)
                    .map(|i| refs[i].as_deref().unwrap().pos.x)
                    .unwrap_or(center);
                let bx = find(refs, n, *b)
                    .map(|i| refs[i].as_deref().unwrap().pos.x)
                    .unwrap_or(center);
                (ax - center)
                    .abs()
                    .total_cmp(&(bx - center).abs())
                    .then_with(|| a.cmp(b))
            });
        }
        if !manual && len > 2 {
            // Vary autonomous tower size instead of requiring every free pet.
            let seed = (self.age * 10.0) as u64 ^ self.stats.started.wrapping_mul(37);
            len = 2 + (seed % (len - 1) as u64) as usize;
        }
        let base_pos = refs[base_i].as_deref().unwrap().pos;
        // Tower height is checked for the complete requested group before any reservation.
        let scales: Vec<f64> = chosen[..len]
            .iter()
            .filter_map(|id| {
                find(refs, n, *id)
                    .map(|i| refs[i].as_deref().unwrap().display_scale.clamp(0.5, 3.0))
            })
            .collect();
        let height: f64 = (1..len)
            .map(|j| 55.0 * scales[j - 1].max(scales[j]))
            .sum::<f64>()
            + 55.0 * scales[len - 1]
            + 8.0;
        let area = world.area_at(Vec2::new(base_pos.x, support.y));
        let max_scale = scales.iter().copied().fold(1.0_f64, f64::max);
        let dismount_room =
            (base_pos.x - support.x - 35.0).max(support.right() - 35.0 - base_pos.x);
        if support.w < 180.0
            || support.y - area.y < height + 100.0
            || dismount_room < 80.0 * max_scale + 35.0
        {
            if manual {
                self.refusal = Some(if support.y - area.y < height + 100.0 {
                    crate::dialogue::SpeechEvent::TowerLowCeiling
                } else {
                    crate::dialogue::SpeechEvent::TowerNoRoom
                });
            }
            return false;
        }
        let stack_x = base_pos.x;
        let direction = if stack_x - support.x >= support.right() - stack_x {
            -1.0
        } else {
            1.0
        };
        let mut group = TowerGroup {
            ids: chosen,
            len,
            support,
            stack_x,
            next_upper: 1,
            phase: TowerPhase::Forming,
            elapsed: 0.0,
            formation_time: 0.0,
            dismounting: len,
            direction,
            floor: (support.x, support.right()),
            clear_wait: 0.0,
            active_id: 0,
            active_target: Vec2::default(),
            active_vx: 0.0,
            horizontal_started: false,
            scales: std::array::from_fn(|k| scales.get(k).copied().unwrap_or(1.0)),
            landed: [f64::INFINITY; CAP],
            left: [f64::INFINITY; CAP],
            due: [f64::INFINITY; CAP],
            by_hand: false,
            away: [Vec2::default(); CAP],
            speed: [0.0; CAP],
            ends: None,
            tallest: len,
            quiet: false,
            way: 0,
            askew: [0.0; CAP],
            falls: None,
            patience: hands::PATIENCE,
            rival: None,
            measured: 0,
            struck: None,
        };
        if !tower_path_fits(refs, n, &group) {
            if manual {
                self.refusal = Some(crate::dialogue::SpeechEvent::TowerNoRoom);
            }
            return false;
        }
        for pos in 0..len {
            let id = chosen[pos];
            let Some(i) = find(refs, n, id) else { continue };
            let p = refs[i].as_deref_mut().unwrap();
            p.cancel_manual_climb();
            p.social = Some(SocialActivity {
                kind: SocialKind::Tower,
                role: if pos == 0 {
                    SocialRole::Initiator
                } else {
                    SocialRole::Partner
                },
                partner_id: chosen[if pos == 0 { 1 } else { pos - 1 }],
                elapsed: 0.0,
                partner_offset: Vec2::default(),
            });
            p.state = State::Social;
            p.state_time = 0.0;
            p.state_duration = 8.0;
            p.vel = Vec2::default();
            // The one at the top speaks when it is there.
            p.hush();
        }
        if let Some(i) = find(refs, n, chosen[1]) {
            let target_y = tower_target_y(refs, n, &group, 1);
            let target = Vec2::new(stack_x, target_y);
            group.active_vx =
                set_tower_leap(refs[i].as_deref_mut().unwrap(), target, chosen[0]).unwrap_or(0.0);
            group.active_id = chosen[1];
            group.active_target = target;
            group.next_upper = 2;
        }
        let ways: Vec<_> = chosen[1..len]
            .iter()
            .map(|id| {
                find(refs, n, *id)
                    .and_then(|i| refs[i].as_deref())
                    .and_then(|p| p.rig_last_way(SocialKind::Tower))
            })
            .collect();
        let way = refs[base_i]
            .as_deref()
            .unwrap()
            .rig_choose(SocialKind::Tower, &ways, 0.0);
        group.way = way;
        for &id in &chosen[..len] {
            if let Some(p) = find(refs, n, id).and_then(|i| refs[i].as_deref_mut()) {
                p.rig_play(SocialKind::Tower, way, false);
                if id != chosen[0] {
                    p.facing = if p.pos.x < stack_x { 1.0 } else { -1.0 };
                }
            }
        }
        group.show(refs, n);
        self.towers[slot] = Some(group);
        let intensity = chosen[..len]
            .iter()
            .filter_map(|id| {
                find(refs, n, *id).map(|i| refs[i].as_deref().unwrap().activity_intensity as f64)
            })
            .sum::<f64>()
            / len as f64;
        for id in chosen[..len].iter().copied() {
            cooldown(
                &mut self.cooldowns,
                id,
                (12.0 + (id % 19) as f64) * (1.5 - intensity.min(100.0) / 100.0),
            );
        }
        self.last_kind = Some(SocialKind::Tower);
        self.stats.started += 1;
        true
    }

    fn advance_towers(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        for ix in 0..self.towers.len() {
            if let Some(g) = self.towers[ix].take() {
                self.towers[ix] = self.advance_tower(g, refs, n, world, dt);
            }
        }
        self.compare_towers(refs, n);
    }

    /// One step of this tower. None when it is over.
    fn advance_tower(
        &mut self,
        mut g: TowerGroup,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) -> Option<TowerGroup> {
        g.formation_time += dt;
        if let Some((_, side)) = g.struck.filter(|hit| g.formation_time >= hit.0) {
            self.pushes_next(&g, side);
            self.falls_over(g, side, refs, n, world);
            return None;
        }
        if g.by_hand && g.phase == TowerPhase::Holding {
            return self.advance_by_hand(g, refs, n, world, dt);
        }
        let valid = (0..g.len).all(|k| {
            find(refs, n, g.ids[k]).is_some_and(|i| {
                let p = refs[i].as_deref().unwrap();
                !p.dragging
                    && !p.chase
                    && p.display_scale.clamp(0.5, 3.0) == g.scales[k]
                    && (k != 0
                        || (p.state == State::Social
                            && p.socially_supported(world)
                            && support_rect_matches(p, g.support, world)))
                    && active_marker(
                        p,
                        Pair {
                            a: g.ids[0],
                            b: g.ids[1],
                            kind: SocialKind::Tower,
                            ..Pair::default()
                        },
                        p.id,
                        if k == 0 { g.ids[1] } else { g.ids[k - 1] },
                    )
            })
        }) && support_exists(g.support, world, Vec2::new(g.stack_x, g.support.y));
        if !valid || g.formation_time > 20.0 && !g.by_hand {
            self.finish_tower(g, refs, n, world, false);
            return None;
        }
        if g.active_id != 0 && !g.horizontal_started {
            if let Some(i) = find(refs, n, g.active_id) {
                let p = refs[i].as_deref_mut().unwrap();
                if p.pos.y <= g.active_target.y {
                    p.vel.x = g.active_vx;
                    g.horizontal_started = true;
                }
            }
        }
        match g.phase {
            TowerPhase::Forming => {
                let landed=(1..g.next_upper).all(|k| find(refs,n,g.ids[k]).is_some_and(|i| matches!(refs[i].as_deref().unwrap().social_motion,Some(SocialMotion::Perch{owner_id,..}) if owner_id==g.ids[k-1])));
                if g.active_id != 0
                    && find(refs, n, g.active_id).is_some_and(|i| {
                        matches!(
                            refs[i].as_deref().unwrap().social_motion,
                            Some(SocialMotion::Perch { .. })
                        )
                    })
                {
                    g.active_id = 0;
                    g.horizontal_started = false;
                }
                if landed && g.next_upper < g.len {
                    let k = g.next_upper;
                    if let Some(i) = find(refs, n, g.ids[k]) {
                        let target = Vec2::new(
                            g.stack_x,
                            g.support.y
                                - (0..k)
                                    .map(|j| {
                                        let lower = find(refs, n, g.ids[j])
                                            .map(|ii| {
                                                refs[ii]
                                                    .as_deref()
                                                    .unwrap()
                                                    .display_scale
                                                    .clamp(0.5, 3.0)
                                            })
                                            .unwrap_or(1.0);
                                        let upper = find(refs, n, g.ids[j + 1])
                                            .map(|ii| {
                                                refs[ii]
                                                    .as_deref()
                                                    .unwrap()
                                                    .display_scale
                                                    .clamp(0.5, 3.0)
                                            })
                                            .unwrap_or(1.0);
                                        55.0 * lower.max(upper)
                                    })
                                    .sum::<f64>(),
                        );
                        let p = refs[i].as_deref_mut().unwrap();
                        g.active_vx = set_tower_leap(p, target, g.ids[k - 1]).unwrap_or(0.0);
                        g.active_id = g.ids[k];
                        g.active_target = target;
                        g.horizontal_started = false;
                        g.next_upper += 1;
                    }
                }
                if g.next_upper == g.len
                    && (1..g.len).all(|k| {
                        find(refs, n, g.ids[k]).is_some_and(|i| {
                            matches!(
                                refs[i].as_deref().unwrap().social_motion,
                                Some(SocialMotion::Perch { .. })
                            )
                        })
                    })
                {
                    g.phase = TowerPhase::Holding;
                    g.elapsed = 0.0;
                    if let Some(i) = find(refs, n, g.ids[g.len - 1]) {
                        let top = refs[i].as_deref_mut().unwrap();
                        top.speak(crate::dialogue::SpeechEvent::TowerTop, 2.0);
                    }
                }
            }
            TowerPhase::Holding => {
                g.elapsed += dt;
                if g.elapsed >= 2.5 {
                    self.clear_floor(&mut g);
                    g.phase = TowerPhase::Dismounting;
                    g.dismounting = g.len - 1;
                    self.launch_tower_top(g, refs, n);
                    g.dismounting -= 1;
                }
            }
            TowerPhase::Dismounting => {
                g.clear_wait += dt;
                if g.dismounting > 0 {
                    let just_launched = g.ids[g.dismounting + 1];
                    // The next one may be the larger one of the two.
                    let clear = 80.0 * g.scales[g.dismounting + 1].max(g.scales[g.dismounting]);
                    if find(refs, n, just_launched).is_some_and(|i| {
                        (refs[i].as_deref().unwrap().pos.x - g.stack_x).abs() >= clear
                    }) {
                        g.clear_wait = 0.0;
                        self.launch_tower_top(g, refs, n);
                        g.dismounting -= 1;
                    } else if g.clear_wait > 2.5 {
                        self.finish_tower(g, refs, n, world, false);
                        return None;
                    }
                } else if g.dismounting == 0 {
                    self.finish_tower(g, refs, n, world, true);
                    return None;
                }
            }
        }
        if g.phase == TowerPhase::Forming {
            for k in 1..g.next_upper.min(g.len) {
                let owner_id = g.ids[k - 1];
                let Some(owner_i) = find(refs, n, owner_id) else {
                    continue;
                };
                let owner_pos = refs[owner_i].as_deref().unwrap().pos;
                let owner_scale = refs[owner_i]
                    .as_deref()
                    .unwrap()
                    .display_scale
                    .clamp(0.5, 3.0);
                let Some(top_i) = find(refs, n, g.ids[k]) else {
                    continue;
                };
                if !matches!(
                    refs[top_i].as_deref().unwrap().social_motion,
                    Some(SocialMotion::Perch { .. })
                ) {
                    continue;
                }
                let scale = refs[top_i]
                    .as_deref()
                    .unwrap()
                    .display_scale
                    .clamp(0.5, 3.0);
                refs[top_i].as_deref_mut().unwrap().social_motion = Some(SocialMotion::Perch {
                    target: Vec2::new(owner_pos.x, owner_pos.y - 55.0 * scale.max(owner_scale)),
                    owner_id,
                });
            }
        }
        g.show(refs, n);
        Some(g)
    }

    fn launch_tower_top(&self, g: TowerGroup, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        if g.dismounting == 0 {
            return;
        }
        let id = g.ids[g.dismounting];
        if let Some(i) = find(refs, n, id) {
            let p = refs[i].as_deref_mut().unwrap();
            let scale = p.display_scale.clamp(0.5, 3.0);
            p.social_motion = None;
            p.from_tower = true;
            p.vel = Vec2::new(g.leaves(g.dismounting), -330.0 * scale);
            p.state = State::Jump;
            p.state_time = 0.0;
        }
    }

    fn finish_tower(
        &mut self,
        g: TowerGroup,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        completed: bool,
    ) {
        let area = world.area_at(Vec2::new(g.stack_x, g.support.y - 1.0));
        let mut side = g.direction;
        for k in 0..g.len {
            if let Some(i) = find(refs, n, g.ids[k]) {
                let p = refs[i].as_deref_mut().unwrap();
                let perched = matches!(p.social_motion, Some(SocialMotion::Perch { .. }));
                let expected_partner = if k == 0 { g.ids[1] } else { g.ids[k - 1] };
                let owned = p.social.is_some_and(|s| {
                    s.kind == SocialKind::Tower && s.partner_id == expected_partner
                });
                if owned {
                    p.social_motion = None;
                    p.social = None;
                    if p.state == State::Social {
                        p.set_social_end(world);
                        if p.state == State::Fall && perched && !p.dragging {
                            p.from_tower = true;
                            p.rig_after(crate::rig::After::Falls);
                            // It topples to both sides in turn, never into a wall.
                            let room = 130.0 * p.display_scale.clamp(0.5, 3.0);
                            let free = |side: f64| {
                                let x = p.pos.x + side * room;
                                x >= area.x && x <= area.right()
                            };
                            if !free(side) && free(-side) {
                                side = -side;
                            }
                            p.topple(side, k);
                            if p.state == State::Thrown {
                                p.rig_after(crate::rig::After::Rolled);
                            }
                            side = -side;
                        } else if k == 0 {
                            p.rig_after(crate::rig::After::Relief);
                        }
                    }
                }
            }
        }
        if completed {
            self.stats.completed += 1;
        } else {
            self.stats.cancelled += 1;
        }
    }

    fn set_tag_motion(&self, pair: Pair, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        let Some(ai) = find(refs, n, pair.a) else {
            return;
        };
        let Some(bi) = find(refs, n, pair.b) else {
            return;
        };
        let (a, b) = (
            refs[ai].as_deref().unwrap().pos.x,
            refs[bi].as_deref().unwrap().pos.x,
        );
        let bounds = (pair.support.x + 25.0, pair.support.right() - 25.0);
        for (id, other_x) in [(pair.a, b), (pair.b, a)] {
            let Some(i) = find(refs, n, id) else { continue };
            let pet = refs[i].as_deref_mut().unwrap();
            let chasing = id == pair.chaser;
            let pausing = chasing && pair.phase > 0.0;
            let target_x = if pausing {
                pet.pos.x
            } else if chasing {
                other_x
            } else if pet.pos.x < other_x {
                bounds.0
            } else {
                bounds.1
            };
            pet.social_motion = Some(crate::social::SocialMotion::Run {
                target_x,
                speed: if pausing {
                    0.0
                } else if chasing {
                    155.0
                } else {
                    190.0
                },
            });
            pet.facing = if target_x < pet.pos.x { -1.0 } else { 1.0 };
            if pausing || !chasing && pet.state == State::Social {
                // Caught, or with its back to the wall: it looks at the other.
                pet.facing = if other_x < pet.pos.x { -1.0 } else { 1.0 };
            }
            pet.rig_tag(crate::rig::Tag {
                chasing,
                pause: if chasing { pair.phase } else { 0.0 },
            });
        }
    }

    fn set_perch_anchor(&self, pair: Pair, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        let owner_id = if pair.upper == pair.a { pair.b } else { pair.a };
        let Some(owner_i) = find(refs, n, owner_id) else {
            return;
        };
        let Some(upper_i) = find(refs, n, pair.upper) else {
            return;
        };
        let owner = refs[owner_i].as_deref().unwrap();
        let scale = refs[upper_i]
            .as_deref()
            .unwrap()
            .display_scale
            .clamp(0.5, 2.5);
        let target = Vec2::new(
            owner.pos.x + pair.tower_anchor_dx,
            owner.pos.y - 55.0 * scale,
        );
        refs[upper_i].as_deref_mut().unwrap().social_motion =
            Some(crate::social::SocialMotion::Perch { target, owner_id });
    }

    fn tick(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        if let Some((target, Some(SocialKind::Tower))) = self.request {
            if self.start_tower(target, refs, n, world, true) {
                self.request = None;
            }
            return;
        }
        if let Some((target, Some(SocialKind::Train))) = self.request {
            if self.start_train(target, refs, n, world, true) {
                self.request = None;
            }
            return;
        }
        if self.request.is_none() && (self.frequency == 0 || self.age < INITIAL_DELAY) {
            return;
        }
        if self.request.is_none() && self.fireworks.is_some() {
            // Nobody begins a game when there is something to see.
            return;
        }
        // A group invitation must not depend on the generic pair gate finding
        // two walkers first. Resting friends can join without being paired off.
        if self.request.is_none() && self.age >= self.tower_invitation_at {
            self.tower_invitation_at = self.age
                + (35.0 + (self.stats.started.wrapping_mul(17) % 46) as f64)
                    * self.frequency_factor();
            let available = (0..n)
                .filter(|&i| tower_eligible(refs, i, world, self, false))
                .count();
            if available >= 3 && self.start_tower(None, refs, n, world, false) {
                return;
            }
            // Not now: they ask again soon.
            self.tower_invitation_at = self.tower_invitation_at.min(self.age + ASKS_AGAIN);
        }
        if self.request.is_none() && self.age >= self.train_at {
            self.train_at = self.age
                + (80.0 + (self.stats.started.wrapping_mul(29) % 61) as f64)
                    * self.frequency_factor();
            if self.start_train(None, refs, n, world, false) {
                return;
            }
            self.train_at = self.train_at.min(self.age + ASKS_AGAIN);
        }
        let mut ids = [(u64::MAX, 0usize); CAP];
        for i in 0..n {
            if let Some(p) = refs[i].as_deref() {
                ids[i] = (p.id, i);
            }
        }
        ids[..n].sort_by_key(|x| x.0);
        if let Some((target, kind)) = self.request {
            if self.try_request(target, kind, &ids[..n], refs, world) {
                self.request = None;
            }
        } else {
            self.start_autonomous_pair(&ids[..n], refs, world);
        }
    }

    fn try_request(
        &mut self,
        target: Option<u64>,
        requested_kind: Option<SocialKind>,
        ids: &[(u64, usize)],
        refs: &mut [Option<&mut Pet>; CAP],
        world: &World,
    ) -> bool {
        let n = ids.len();
        // Two are on their way to where it can be seen.
        let waits = self.sent.iter().flatten().any(|sent| {
            sent.asked
                && self.age - sent.at < SENT_FOR
                && sent
                    .ids
                    .iter()
                    .all(|&id| find(refs, n, id).is_some_and(|i| pet_at(refs, i).aside.is_some()))
        });
        if waits {
            return false;
        }
        if let Some(target) = target {
            if let Some(i) =
                find(refs, n, target).filter(|&i| free_eligible(refs, i, world, self, true))
            {
                let a = refs[i].as_deref().unwrap();
                let mut nearby = [(0.0, 0, 0); CAP];
                let mut count = 0;
                for &(id, j) in ids {
                    let b = refs[j].as_deref().unwrap();
                    if id != target
                        && near_on_support(a, b, world)
                        && free_eligible(refs, j, world, self, true)
                    {
                        nearby[count] = (pair_distance(a, b), id, j);
                        count += 1;
                    }
                }
                nearby[..count]
                    .sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                for &(distance, _, j) in &nearby[..count] {
                    let a = refs[i].as_deref().unwrap();
                    let b = refs[j].as_deref().unwrap();
                    let kind = requested_kind.unwrap_or_else(|| {
                        if distance > MAX_DISTANCE {
                            SocialKind::Greeting
                        } else {
                            choose(a, b, self.age, self.last_kind, distance)
                        }
                    });
                    let max = invitation_max_distance(kind, pair_scale(a, b));
                    let started = distance <= max && self.start(i, j, kind, refs, world);
                    if !started && pet_at(refs, i).aside.is_some() {
                        // It has just set off with this one.
                        return false;
                    }
                    if started
                        || ((distance > max || kind == SocialKind::Leapfrog)
                            && self.begin_approach(i, j, kind, refs, world, true))
                    {
                        return true;
                    }
                }
            }
            return false;
        }
        for &(a_id, i) in ids {
            if !free_eligible(refs, i, world, self, true) {
                continue;
            }
            for &(b_id, j) in ids {
                if a_id == b_id || !free_eligible(refs, j, world, self, true) {
                    continue;
                }
                let a = refs[i].as_deref().unwrap();
                let b = refs[j].as_deref().unwrap();
                let distance = pair_distance(a, b);
                let scale = pair_scale(a, b);
                if !near_on_support(a, b, world)
                    || !distance_allowed(requested_kind, distance / scale)
                {
                    continue;
                }
                let kind = requested_kind
                    .unwrap_or_else(|| choose(a, b, self.age, self.last_kind, distance));
                if distance <= invitation_max_distance(kind, scale)
                    && self.start(i, j, kind, refs, world)
                {
                    return true;
                }
            }
        }
        false
    }

    fn start_autonomous_pair(
        &mut self,
        ids: &[(u64, usize)],
        refs: &mut [Option<&mut Pet>; CAP],
        world: &World,
    ) {
        let mut candidates = [(0.0, 0, 0); PAIR_CAP];
        let mut count = 0;
        let mut eligible_slots = [false; CAP];
        for (rank, &(_, i)) in ids.iter().enumerate() {
            eligible_slots[rank] = free_eligible(refs, i, world, self, false);
        }
        for (x, &(a_id, i)) in ids.iter().enumerate() {
            if !eligible_slots[x] {
                continue;
            }
            for (y, &(b_id, j)) in ids.iter().enumerate().skip(x + 1) {
                if a_id == b_id || !eligible_slots[y] {
                    continue;
                }
                let a = refs[i].as_deref().unwrap();
                let b = refs[j].as_deref().unwrap();
                let distance = pair_distance(a, b) / pair_scale(a, b);
                if !near_on_support(a, b, world) || distance > NEARBY_APPROACH_DISTANCE {
                    continue;
                }
                // A recent partner loses up to 280 px of priority. Neighbours
                // can still meet again when the other friends are too far away.
                let recent = self.last_encounter(a_id, b_id).map_or(0.0, |meeting| {
                    (1.0 - (self.age - meeting.at) / 90.0).max(0.0) * 280.0
                });
                candidates[count] = (distance + recent, x, y);
                count += 1;
            }
        }
        candidates[..count].sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| (a.1, a.2).cmp(&(b.1, b.2)))
        });
        for &(_, x, y) in &candidates[..count] {
            let (a_id, mut i) = ids[x];
            let (b_id, mut j) = ids[y];
            let last = self.last_encounter(a_id, b_id);
            if last.map_or((a_id ^ b_id ^ self.stats.started) & 1 == 0, |m| {
                m.initiator == a_id
            }) {
                std::mem::swap(&mut i, &mut j);
            }
            let a = refs[i].as_deref().unwrap();
            let b = refs[j].as_deref().unwrap();
            let distance = pair_distance(a, b);
            let scale = pair_scale(a, b);
            if distance > GREETING_DISTANCE * scale {
                continue;
            }
            if last.is_some_and(|m| self.age - m.at < 35.0)
                && a.satisfaction >= 35.0
                && b.satisfaction >= 35.0
                && self.fresh_partner_is_recovering([a, b], refs, world)
            {
                continue;
            }
            let previous = last.map(|m| m.kind);
            let preferred = choose(a, b, self.age, previous, distance);
            // They stand too far apart for what they would like: one goes over.
            let wish = wish(a, b, self.age);
            let goes = Some(wish) != previous
                && matches!(
                    wish,
                    SocialKind::HighFive
                        | SocialKind::ShareLaptop
                        | SocialKind::Present
                        | SocialKind::Snowballs
                        | SocialKind::RoughPlay
                )
                && distance > invitation_max_distance(wish, scale)
                && [a, b]
                    .into_iter()
                    .all(|p| matches!(p.state, State::Idle | State::Happy))
                && !self.has_tower();
            if goes
                && (self.begin_approach(i, j, wish, refs, world, false)
                    || self.begin_approach(j, i, wish, refs, world, false))
            {
                return;
            }
            let alternatives = [
                SocialKind::Greeting,
                SocialKind::HighFive,
                SocialKind::DanceTogether,
                SocialKind::ShareLaptop,
                SocialKind::Tag,
            ];
            let offset = ((a_id ^ b_id).wrapping_add(self.stats.started)
                % alternatives.len() as u64) as usize;
            let kinds = std::iter::once(preferred)
                .chain(
                    alternatives
                        .into_iter()
                        .cycle()
                        .skip(offset)
                        .take(alternatives.len())
                        .filter(|&kind| kind != preferred && Some(kind) != previous),
                )
                .chain(previous.filter(|&kind| alternatives.contains(&kind) && kind != preferred));
            for kind in kinds {
                if play_crosses_typing(pet_at(refs, i), pet_at(refs, j), Some(kind), world) {
                    continue;
                }
                if distance <= invitation_max_distance(kind, scale)
                    && self.start(i, j, kind, refs, world)
                {
                    return;
                }
            }
        }
        // A short walk makes an invitation readable when no nearby activity
        // can start. Let walking friends keep their routes in this case.
        if self.approach.is_none() && !self.has_tower() {
            for &(_, x, y) in &candidates[..count] {
                let (a_id, i) = ids[x];
                let (b_id, j) = ids[y];
                let a = refs[i].as_deref().unwrap();
                let b = refs[j].as_deref().unwrap();
                let distance = pair_distance(a, b) / pair_scale(a, b);
                let recently_invited = self
                    .last_encounter(a_id, b_id)
                    .is_some_and(|m| self.age - m.at < 25.0);
                if distance > GREETING_DISTANCE
                    && !recently_invited
                    && [a, b]
                        .into_iter()
                        .all(|p| matches!(p.state, State::Idle | State::Happy))
                {
                    // Whatever they would like, if that is something for two on
                    // the spot; else a greeting.
                    let last = self.last_encounter(a_id, b_id).map(|m| m.kind);
                    let kind = match wish(a, b, self.age) {
                        kind @ (SocialKind::Comfort
                        | SocialKind::HighFive
                        | SocialKind::DanceTogether
                        | SocialKind::ShareLaptop
                        | SocialKind::Present
                        | SocialKind::Snowballs)
                            if Some(kind) != last =>
                        {
                            kind
                        }
                        _ => SocialKind::Greeting,
                    };
                    if self.begin_approach(i, j, kind, refs, world, false)
                        || self.begin_approach(j, i, kind, refs, world, false)
                    {
                        return;
                    }
                }
            }
        }
    }

    fn fresh_partner_is_recovering(
        &self,
        pair: [&Pet; 2],
        refs: &[Option<&mut Pet>; CAP],
        world: &World,
    ) -> bool {
        // Give an almost-ready neighbour a chance before immediately playing
        // with the same partner again.
        refs.iter().enumerate().any(|(i, slot)| {
            let Some(p) = slot.as_deref() else {
                return false;
            };
            pair.iter().all(|a| a.id != p.id)
                && self
                    .cooldowns
                    .iter()
                    .any(|c| c.id == p.id && c.remaining > 0.0 && c.remaining <= 3.0)
                && willing_to_socialize(p)
                && free_eligible(refs, i, world, self, true)
                && pair.iter().any(|a| {
                    near_on_support(a, p, world)
                        && (104.0..=GREETING_DISTANCE)
                            .contains(&(pair_distance(a, p) / pair_scale(a, p)))
                        && self
                            .last_encounter(a.id, p.id)
                            .is_none_or(|m| self.age - m.at >= 60.0)
                })
        })
    }

    fn last_encounter(&self, a: u64, b: u64) -> Option<Encounter> {
        self.encounters
            .iter()
            .flatten()
            .copied()
            .find(|m| (m.initiator == a && m.partner == b) || (m.initiator == b && m.partner == a))
    }

    fn remember_encounter(&mut self, a: u64, b: u64, kind: SocialKind) {
        let slot = self.encounters.iter_mut().find(|entry| {
            entry.is_some_and(|m| {
                (m.initiator == a && m.partner == b) || (m.initiator == b && m.partner == a)
            })
        });
        let entry = Some(Encounter {
            initiator: a,
            partner: b,
            kind,
            at: self.age,
        });
        if let Some(slot) = slot {
            *slot = entry;
        } else if let Some(slot) = self.encounters.iter_mut().min_by(|a, b| {
            a.map_or(f64::NEG_INFINITY, |m| m.at)
                .total_cmp(&b.map_or(f64::NEG_INFINITY, |m| m.at))
        }) {
            *slot = entry;
        }
    }
    fn begin_approach(
        &mut self,
        i: usize,
        j: usize,
        kind: SocialKind,
        refs: &mut [Option<&mut Pet>; CAP],
        world: &World,
        manual: bool,
    ) -> bool {
        if self.approach.is_some() {
            return false;
        }
        let a = refs[i].as_deref().unwrap();
        let b = refs[j].as_deref().unwrap();
        if !manual && play_crosses_typing(a, b, Some(kind), world) {
            return false;
        }
        let scale = a.display_scale.max(b.display_scale).clamp(0.5, 3.0);
        let (min, mut max) = social_distance_range(kind, scale);
        if kind == SocialKind::HighFive {
            max = max.min(96.0 * scale);
        }
        if !max.is_finite() || max < min + 4.0 {
            return false;
        }
        let separation = if kind == SocialKind::Leapfrog {
            min + (max - min) * 0.4
        } else {
            (min + max) * 0.5
        };
        let target_x = b.pos.x + (a.pos.x - b.pos.x).signum() * separation;
        let support = support_rect(a, world);
        if kind == SocialKind::Leapfrog {
            let mut projected = a.clone();
            projected.pos.x = target_x;
            if (a.pos.x - target_x).abs() <= 9.0 || !can_start_kind(kind, &projected, b, world) {
                return false;
            }
        }
        let approach = Approach {
            a: a.id,
            b: b.id,
            kind,
            support,
            target_x,
            last_seen: b.eye_position(),
            elapsed: 0.0,
            scales: [a.display_scale, b.display_scale],
            manual,
        };
        let direction = (b.pos.x - a.pos.x).signum();
        if (a.pos.x - target_x).abs() > 1500.0
            || target_x < support.x + 40.0 * scale
            || target_x > support.right() - 40.0 * scale
            || !approach_path_clear(refs, CAP, approach, a.pos.x)
        {
            return false;
        }
        for (index, role, partner, facing) in [
            (i, SocialRole::Initiator, approach.b, direction),
            (j, SocialRole::Partner, approach.a, -direction),
        ] {
            let pet = refs[index].as_deref_mut().unwrap();
            pet.cancel_manual_climb();
            pet.social = Some(SocialActivity {
                kind: SocialKind::Greeting,
                role,
                partner_id: partner,
                elapsed: 0.0,
                partner_offset: Vec2::default(),
            });
            pet.vel = Vec2::default();
            pet.facing = facing;
            pet.rig_coming();
            pet.state = State::Social;
            pet.state_time = 0.0;
        }
        refs[i].as_deref_mut().unwrap().social_motion = Some(SocialMotion::Run {
            target_x,
            speed: 150.0,
        });
        refs[i]
            .as_deref_mut()
            .unwrap()
            .speak(crate::dialogue::SpeechEvent::SocialInvite, 2.0);
        self.approach = Some(approach);
        if !manual {
            self.remember_encounter(approach.a, approach.b, kind);
        }
        true
    }
    fn clear_approach(
        &mut self,
        a: Approach,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        for (id, other) in [(a.a, a.b), (a.b, a.a)] {
            if let Some(i) = find(refs, n, id) {
                let p = refs[i].as_deref_mut().unwrap();
                if p.social
                    .is_some_and(|s| s.partner_id == other && s.kind == SocialKind::Greeting)
                {
                    p.social = None;
                    p.social_motion = None;
                    if matches!(p.state, State::Social | State::Run) {
                        p.set_social_end(world);
                    }
                }
            }
        }
    }
    fn advance_approach(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        let Some(mut a) = self.approach else { return };
        let reply_now = a.elapsed < REPLY_DELAY && a.elapsed + dt >= REPLY_DELAY;
        a.elapsed += dt;
        let initiator = find(refs, n, a.a);
        let partner = find(refs, n, a.b);
        let positions = initiator.zip(partner);
        // An automatic invite is local. Do not keep walking to a stale
        // destination when the friend has gone elsewhere. Manual requests
        // deliberately allow longer approaches and retain their own feedback.
        let lost_friend = !a.manual
            && positions.is_none_or(|(i, j)| {
                let p = refs[i].as_deref().unwrap();
                let q = refs[j].as_deref().unwrap();
                !near_on_support(p, q, world)
                    || play_crosses_typing(p, q, Some(a.kind), world)
                    || pair_distance(p, q) > NEARBY_APPROACH_DISTANCE * pair_scale(p, q)
            });
        let valid = positions.is_some_and(|(i, j)| {
            let p = refs[i].as_deref().unwrap();
            let q = refs[j].as_deref().unwrap();
            p.social
                .is_some_and(|s| s.kind == SocialKind::Greeting && s.partner_id == a.b)
                && q.social
                    .is_some_and(|s| s.kind == SocialKind::Greeting && s.partner_id == a.a)
                && [p.display_scale, q.display_scale] == a.scales
                && matches!(p.social_motion, Some(SocialMotion::Run { .. }))
                && matches!(p.state, State::Social | State::Run)
                && q.state == State::Social
                && !p.dragging
                && !q.dragging
                && !p.chase
                && !q.chase
                && p.socially_supported(world)
                && q.socially_supported(world)
                && support_rect_matches(p, a.support, world)
                && support_rect_matches(q, a.support, world)
        });
        let blocked = positions.is_some_and(|(i, _)| {
            !approach_path_clear(refs, n, a, refs[i].as_deref().unwrap().pos.x)
        });
        if !valid
            || lost_friend
            || a.elapsed > 12.0
            || blocked
            || self.request.is_some()
            || (!a.manual && self.frequency == 0)
        {
            let glance = initiator.filter(|&i| {
                let pet = refs[i].as_deref().unwrap();
                lost_friend
                    && self.request.is_none()
                    && self.frequency > 0
                    && pet.social.is_some_and(|scene| {
                        scene.partner_id == a.b
                            && scene.kind == SocialKind::Greeting
                            && scene.role == SocialRole::Initiator
                    })
                    && matches!(pet.state, State::Social | State::Run)
                    && pet.socially_supported(world)
                    && support_rect_matches(pet, a.support, world)
                    && willing_to_socialize(pet)
            });
            self.approach = None;
            self.clear_approach(a, refs, n, world);
            if let Some(i) = glance {
                let pet = refs[i].as_deref_mut().unwrap();
                if available_on_support(pet, world) && pet.state == State::Idle {
                    pet.state = State::LookAround;
                    pet.state_duration = 0.65;
                    pet.attention_time = pet.state_duration;
                    pet.attention_target = Some(a.last_seen);
                    if pet.bubble.as_deref().is_some_and(|text| {
                        crate::dialogue::SpeechEvent::SocialInvite
                            .lines()
                            .contains(&text)
                    }) {
                        pet.bubble = None;
                        pet.bubble_time = 0.0;
                    }
                    cooldown(&mut self.cooldowns, a.a, 3.0);
                }
            }
            if a.manual && valid && (a.elapsed > 12.0 || blocked) && self.request.is_none() {
                if let Some(i) = find(refs, n, a.a) {
                    refs[i]
                        .as_deref_mut()
                        .unwrap()
                        .speak(crate::dialogue::SpeechEvent::SocialNoRoom, 2.5);
                }
            }
            return;
        }
        let (i, j) = positions.unwrap();
        if (refs[i].as_deref().unwrap().pos.x - a.target_x).abs() <= 9.0 {
            self.approach = None;
            self.clear_approach(a, refs, n, world);
            self.request = a.manual.then_some((Some(a.a), Some(a.kind)));
            self.request_age = 0.0;
            let started = self.start(i, j, a.kind, refs, world);
            if !started && pet_at(refs, i).aside.is_some() {
                // Together away from the edge of the screen, and then they play.
                return;
            }
            self.request = None;
            if !started && a.manual {
                refs[i]
                    .as_deref_mut()
                    .unwrap()
                    .speak(crate::dialogue::SpeechEvent::SocialNoRoom, 2.5);
            }
        } else {
            for index in [i, j] {
                if let Some(social) = refs[index].as_deref_mut().and_then(|p| p.social.as_mut()) {
                    social.elapsed = a.elapsed;
                }
            }
            if reply_now {
                refs[j]
                    .as_deref_mut()
                    .unwrap()
                    .say_social(SocialKind::Greeting, SocialRole::Partner);
            }
            a.last_seen = refs[j].as_deref().unwrap().eye_position();
            self.approach = Some(a);
        }
    }

    fn frequency_factor(&self) -> f64 {
        50.0 / f64::from(if self.frequency == 0 {
            50
        } else {
            self.frequency.min(100)
        })
    }

    /// Too near to the edge of the screen for this game: the two go inwards
    /// first. True while they do, and then nothing else begins with them.
    fn goes_into_sight(
        &mut self,
        i: usize,
        j: usize,
        kind: SocialKind,
        refs: &mut [Option<&mut Pet>; CAP],
        world: &World,
    ) -> bool {
        let (a, b) = (pet_at(refs, i), pet_at(refs, j));
        let ids = [a.id, b.id];
        let age = self.age;
        for slot in &mut self.sent {
            slot.take_if(|sent| age - sent.at > SENT_FOR);
        }
        for sent in self.sent.iter().flatten() {
            let on_the_way = |p: &Pet| sent.ids.contains(&p.id) && p.aside.is_some();
            if on_the_way(a) || on_the_way(b) {
                return true;
            }
            // Once: if something came in the way they play where they are.
            if ids.iter().all(|id| sent.ids.contains(id)) {
                return false;
            }
        }
        let Some(slot) = self.sent.iter().position(Option::is_none) else {
            return false;
        };
        let Some(way) = a.way_into_sight(b, game_room(kind), world) else {
            return false;
        };
        let asked = self.request.is_some();
        for i in [i, j] {
            refs[i].as_deref_mut().unwrap().goes_along(way, asked);
        }
        self.sent[slot] = Some(Sent {
            ids,
            at: self.age,
            asked,
        });
        // The user's wish waits for them.
        self.request_age = 0.0;
        true
    }

    fn start(
        &mut self,
        i: usize,
        j: usize,
        kind: SocialKind,
        refs: &mut [Option<&mut Pet>; CAP],
        world: &World,
    ) -> bool {
        if !can_start_kind(
            kind,
            refs[i].as_deref().unwrap(),
            refs[j].as_deref().unwrap(),
            world,
        ) {
            return false;
        }
        if kind == SocialKind::Tower {
            let id = refs[i].as_deref().unwrap().id;
            return self.start_tower(Some(id), refs, CAP, world, false);
        }
        if self.goes_into_sight(i, j, kind, refs, world) {
            return false;
        }
        if kind == SocialKind::Leapfrog {
            let a = refs[i].as_deref().unwrap();
            let b = refs[j].as_deref().unwrap();
            let clear = leapfrog_target(a, b, support_rect(a, world))
                .is_some_and(|target| leapfrog_landing_clear(refs, CAP, a.id, b.id, target));
            if !clear {
                return false;
            }
        }
        let slot = self.pairs.iter().position(Option::is_none);
        let Some(slot) = slot else { return false };
        let a_id = refs[i].as_deref().unwrap().id;
        let b_id = refs[j].as_deref().unwrap().id;
        let leapfrog_jumps = 2 + ((a_id ^ b_id ^ self.age as u64) % 9) as u8;
        let duration = if kind == SocialKind::Leapfrog {
            leapfrog_jumps as f64 * 1.8 + 3.0
        } else {
            duration(kind)
        };
        let ax = refs[i].as_deref().unwrap().pos.x;
        let bx = refs[j].as_deref().unwrap().pos.x;
        let initial_tag_separation = if kind == SocialKind::Tag && (ax - bx).abs() < 64.0 {
            0.7
        } else {
            0.0
        };
        let way = {
            let partner = refs[j].as_deref().unwrap().rig_last_way(kind);
            let sizes = [i, j].map(|i| refs[i].as_deref().unwrap().display_scale);
            let far = (ax - bx).abs() / (sizes[0] + sizes[1]).max(0.1);
            refs[i]
                .as_deref()
                .unwrap()
                .rig_choose(kind, &[partner], far)
        };
        let mood = |i: usize| refs[i].as_deref().unwrap().satisfaction;
        let low = if mood(i) < mood(j) { i } else { j };
        for (idx, role, partner, other_x) in [
            (i, SocialRole::Initiator, b_id, bx),
            (j, SocialRole::Partner, a_id, ax),
        ] {
            let p = refs[idx].as_deref_mut().unwrap();
            p.cancel_manual_climb();
            p.social = Some(SocialActivity {
                kind,
                role,
                partner_id: partner,
                elapsed: 0.0,
                partner_offset: Vec2::default(),
            });
            p.vel = Vec2::default();
            p.facing = if p.pos.x < other_x { 1.0 } else { -1.0 };
            p.rig_play(kind, way, idx == low);
            p.set_social_state(kind, role, duration, world);
            if in_turn(kind) {
                // What they said on the way to each other.
                p.hush();
            }
            if kind == SocialKind::Tower && role == SocialRole::Initiator {
                p.bubble = None;
                p.bubble_time = 0.0;
            } else if kind == SocialKind::Comfort {
                // Whoever comforts begins, whichever of the two has come over.
                if idx != low {
                    p.say_social(kind, SocialRole::Initiator);
                }
            } else if role == SocialRole::Initiator || !has_delayed_reply(kind) {
                p.say_social(kind, role);
            }
        }
        self.pairs[slot] = Some(Pair {
            a: a_id,
            b: b_id,
            kind,
            elapsed: 0.0,
            duration,
            phase: if kind == SocialKind::RoughPlay {
                ROUGH_PLAY_SQUARE_UP
            } else {
                initial_tag_separation
            },
            chaser: if matches!(kind, SocialKind::Leapfrog | SocialKind::RoughPlay) {
                0
            } else {
                a_id
            },
            low: if low == i { a_id } else { b_id },
            support: support_rect(refs[i].as_deref().unwrap(), world),
            upper: if kind == SocialKind::Tower {
                b_id
            } else if kind == SocialKind::Leapfrog {
                a_id
            } else {
                0
            },
            tower_anchor_dx: 0.0,
            leapfrog_jumps,
            scales: [
                refs[i].as_deref().unwrap().display_scale,
                refs[j].as_deref().unwrap().display_scale,
            ],
        });
        let pair = self.pairs[slot].unwrap();
        if kind == SocialKind::Tag {
            self.set_tag_motion(pair, refs, CAP);
        } else if kind == SocialKind::Tower {
            let lower_id = a_id;
            let upper_id = b_id;
            let lower_pos = refs[i].as_deref().unwrap().pos;
            if let Some(upper_i) = find(refs, CAP, upper_id) {
                let upper = refs[upper_i].as_deref_mut().unwrap();
                let scale = upper.display_scale.clamp(0.5, 2.5);
                upper.social_motion = Some(crate::social::SocialMotion::Leap {
                    target: Vec2::new(lower_pos.x, lower_pos.y - 55.0 * scale),
                    owner_id: lower_id,
                });
            }
        } else if kind == SocialKind::Leapfrog {
            let jumper = refs[i].as_deref().unwrap();
            let croucher = refs[j].as_deref().unwrap();
            if let Some((target, arc)) =
                leapfrog_target(jumper, croucher, pair.support).and_then(|target| {
                    crate::leapfrog::plan(jumper, croucher, target, world).map(|arc| (target, arc))
                })
            {
                if let Some(jumper_i) = find(refs, CAP, a_id) {
                    refs[jumper_i]
                        .as_deref_mut()
                        .unwrap()
                        .prepare_leapfrog(target, b_id, arc);
                }
                show_leap(refs, CAP, [a_id, b_id], target, arc, 0.0);
            }
        }
        let intensity = (refs[i].as_deref().unwrap().activity_intensity as f64
            + refs[j].as_deref().unwrap().activity_intensity as f64)
            * 0.5;
        // Release both friends together. With separate ID-based timers, the
        // first one to recover can keep claiming the only other free friend.
        let cooldown_time = (12.0 + (a_id % 19 + b_id % 19) as f64 * 0.5)
            * (1.5 - intensity.min(100.0) / 100.0)
            * self.frequency_factor();
        cooldown(&mut self.cooldowns, a_id, cooldown_time);
        cooldown(&mut self.cooldowns, b_id, cooldown_time);
        self.remember_encounter(a_id, b_id, kind);
        self.last_kind = Some(kind);
        self.stats.started += 1;
        true
    }
    fn finish_pair(
        &mut self,
        p: Pair,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        completed: bool,
    ) {
        for id in [p.a, p.b] {
            if let Some(i) = find(refs, n, id) {
                if let Some(pet) = refs[i].as_deref_mut() {
                    let was_perched = matches!(
                        pet.social_motion,
                        Some(crate::social::SocialMotion::Perch { .. })
                    );
                    let owns_marker = pet.social.is_some_and(|s| {
                        s.kind == p.kind && s.partner_id == if id == p.a { p.b } else { p.a }
                    });
                    if owns_marker
                        && matches!(
                            p.kind,
                            SocialKind::Tag
                                | SocialKind::Tower
                                | SocialKind::Leapfrog
                                | SocialKind::RoughPlay
                        )
                    {
                        pet.social_motion = None;
                        pet.cancel_leapfrog();
                        if p.kind == SocialKind::Leapfrog
                            && pet.state == State::Crouch
                            && !pet.dragging
                        {
                            pet.set_social_end(world);
                        }
                        if p.kind == SocialKind::Tower && id == p.upper {
                            if completed && was_perched {
                                let room_left = pet.pos.x - (p.support.x + 25.0);
                                let room_right = p.support.right() - 25.0 - pet.pos.x;
                                let direction = if room_right >= room_left { 1.0 } else { -1.0 };
                                let scale = pet.display_scale.clamp(0.5, 2.5);
                                pet.vel = Vec2::new(direction * 230.0, -330.0 * scale);
                                pet.state = State::Jump;
                                pet.state_time = 0.0;
                            } else {
                                pet.vel.x = pet.vel.x.clamp(-45.0, 45.0);
                                pet.vel.y = pet.vel.y.max(0.0);
                            }
                        }
                    }
                    if pet
                        .social
                        .is_some_and(|s| s.partner_id == if id == p.a { p.b } else { p.a })
                    {
                        pet.social = None;
                        pet.sign_off = None;
                        if pet.state == State::Social
                            || (matches!(p.kind, SocialKind::Tag | SocialKind::RoughPlay)
                                && pet.state == State::Run)
                            || (p.kind == SocialKind::ShareLaptop
                                && id == p.a
                                && pet.state == State::Laptop)
                        {
                            pet.set_social_end(world);
                        }
                        // Complete the pair first. These five render ticks do not
                        // extend the game, own the actors or affect their mood.
                        if completed
                            && owns_marker
                            && pet.state == State::Idle
                            && matches!(
                                p.kind,
                                SocialKind::HighFive
                                    | SocialKind::DanceTogether
                                    | SocialKind::ShareLaptop
                            )
                        {
                            pet.sign_off = Some(SignOff {
                                role: if id == p.a {
                                    SocialRole::Initiator
                                } else {
                                    SocialRole::Partner
                                },
                                started: pet.time,
                                direction: pet.facing,
                            });
                        }
                    }
                }
            }
        }
        if completed && matches!(p.kind, SocialKind::Tag | SocialKind::Leapfrog) {
            for id in [p.a, p.b] {
                if let Some(i) = find(refs, n, id) {
                    let pet = refs[i].as_deref_mut().unwrap();
                    pet.rig_after(if p.kind == SocialKind::Leapfrog && id == p.upper {
                        crate::rig::After::Leapt
                    } else {
                        crate::rig::After::Laugh
                    });
                }
            }
            if let Some(i) = find(refs, n, p.a) {
                let pet = refs[i].as_deref_mut().unwrap();
                if pet.bubble.is_none() && pet.socially_supported(world) {
                    pet.speak(crate::dialogue::SpeechEvent::PlayLaugh, 2.0);
                }
            }
        }
        if completed {
            let pets = [p.a, p.b].map(|id| find(refs, n, id));
            if let [Some(a), Some(b)] = pets {
                let other = refs[b].as_deref().unwrap().rig_last_sign();
                let way = refs[a].as_deref().unwrap().rig_choose_sign(other);
                for i in [a, b] {
                    let pet = refs[i].as_deref_mut().unwrap();
                    if pet.sign_off.is_some() {
                        pet.rig_sign(way);
                    }
                }
            }
            for id in [p.a, p.b] {
                if let Some(i) = find(refs, n, id) {
                    if let Some(pet) = refs[i].as_deref_mut() {
                        match p.kind {
                            SocialKind::Comfort => {
                                pet.satisfaction = (pet.satisfaction
                                    + if pet.satisfaction < 35.0 { 8.0 } else { 4.0 })
                                .min(100.0)
                            }
                            SocialKind::DanceTogether
                            | SocialKind::RoughPlay
                            | SocialKind::Snowballs
                            | SocialKind::Present => {
                                pet.satisfaction = (pet.satisfaction + 2.0).min(100.0)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if completed {
            for id in [p.a, p.b] {
                let remaining = self
                    .cooldowns
                    .iter()
                    .find(|c| c.id == id)
                    .map_or(0.0, |c| c.remaining);
                if remaining < COMPLETED_PAIR_REST {
                    cooldown(&mut self.cooldowns, id, COMPLETED_PAIR_REST);
                }
            }
            self.stats.completed += 1;
        } else {
            self.stats.cancelled += 1;
        }
    }
    fn cancel_all(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        self.free_catcher(refs, n, world);
        (self.prank, self.guest) = (None, None);
        self.show = None;
        if let Some(train) = self.train.take() {
            self.finish_train(train, refs, n, world, false);
        }
        if let Some(a) = self.approach.take() {
            self.clear_approach(a, refs, n, world);
        }
        for i in 0..self.pairs.len() {
            if let Some(p) = self.pairs[i].take() {
                self.finish_pair(p, refs, n, world, false);
            }
        }
        for ix in 0..self.towers.len() {
            if let Some(g) = self.towers[ix].take() {
                self.finish_tower(g, refs, n, world, false);
            }
        }
    }

    fn has_tower(&self) -> bool {
        self.towers.iter().any(Option::is_some)
    }

    /// Where one more tower can be kept.
    fn free_tower(&self) -> Option<usize> {
        self.towers.iter().position(Option::is_none)
    }

    fn in_tower(&self, id: u64) -> bool {
        self.towers
            .iter()
            .flatten()
            .any(|g| g.ids[..g.len].contains(&id))
    }
}
fn pet_at<'a>(refs: &'a [Option<&mut Pet>; CAP], i: usize) -> &'a Pet {
    refs[i].as_deref().unwrap()
}
fn find(refs: &[Option<&mut Pet>; CAP], n: usize, id: u64) -> Option<usize> {
    (0..n).find(|&i| refs[i].as_deref().is_some_and(|p| p.id == id))
}
fn approach_path_clear(refs: &[Option<&mut Pet>; CAP], n: usize, a: Approach, from: f64) -> bool {
    let Some(actor) = find(refs, n, a.a).and_then(|i| refs[i].as_deref()) else {
        return false;
    };
    let lo = from.min(a.target_x);
    let hi = from.max(a.target_x);
    (0..n).filter_map(|i| refs[i].as_deref()).all(|p| {
        p.id == a.a
            || p.id == a.b
            || (p.pos.y - actor.pos.y).abs() > 90.0 * p.display_scale.max(actor.display_scale)
            || p.pos.x < lo - 42.0 * (p.display_scale + actor.display_scale)
            || p.pos.x > hi + 42.0 * (p.display_scale + actor.display_scale)
    })
}
/// For the picture: who jumps, since when, and for how long. Both look at each
/// other when it starts.
fn show_leap(
    refs: &mut [Option<&mut Pet>; CAP],
    n: usize,
    [jumper, croucher]: [u64; 2],
    target: Vec2,
    arc: crate::leapfrog::Arc,
    at: f64,
) {
    let Some(rise) = find(refs, n, jumper)
        .and_then(|i| refs[i].as_deref())
        .map(|p| target.y - p.pos.y)
    else {
        return;
    };
    let root = (arc.launch * arc.launch + 2.0 * GRAVITY * rise)
        .max(0.0)
        .sqrt();
    let flight = (arc.launch + root) / GRAVITY;
    for (id, side) in [(jumper, 1.0), (croucher, -1.0)] {
        if let Some(p) = find(refs, n, id).and_then(|i| refs[i].as_deref_mut()) {
            p.facing = side * arc.vx.signum();
            p.rig_jump(crate::rig::Jump {
                mine: id == jumper,
                at,
                flight,
                over: arc.over,
                landed: None,
            });
        }
    }
}
fn active_marker(p: &Pet, pair: Pair, id: u64, other: u64) -> bool {
    p.social.is_some_and(|s| {
        s.partner_id == other
            && s.kind == pair.kind
            && s.role
                == if id == pair.a {
                    SocialRole::Initiator
                } else {
                    SocialRole::Partner
                }
    })
}
fn active_state(p: &Pet, pair: Pair, dt: f64) -> bool {
    matches!(p.state, State::Social | State::Laptop)
        || (p.state == State::Idle && pair.elapsed + dt >= pair.duration)
}
fn cooldown(c: &mut [Cooldown; CAP], id: u64, seconds: f64) {
    let i = c
        .iter()
        .position(|x| x.id == id)
        .or_else(|| c.iter().position(|x| x.remaining <= 0.0))
        .unwrap_or(0);
    c[i] = Cooldown {
        id,
        remaining: seconds,
    };
}
fn cooling(c: &[Cooldown; CAP], id: u64) -> bool {
    c.iter().any(|x| x.id == id && x.remaining > 0.0)
}
/// The two speak one after the other and are never cut off by
/// `render::speech_visible`.
pub(crate) fn in_turn(kind: SocialKind) -> bool {
    matches!(
        kind,
        SocialKind::HighFive | SocialKind::Comfort | SocialKind::Present
    )
}

fn has_delayed_reply(kind: SocialKind) -> bool {
    matches!(
        kind,
        SocialKind::Greeting
            | SocialKind::HighFive
            | SocialKind::DanceTogether
            | SocialKind::ShareLaptop
            | SocialKind::Comfort
            | SocialKind::Snowballs
            | SocialKind::Present
    )
}

fn available_on_support(p: &Pet, world: &World) -> bool {
    p.skin == Skin::Claude
        && !p.dragging
        && !p.chase
        && !p.auto_pursuit
        && !p.forced_sleep
        && p.pending_ground.is_none()
        && p.social.is_none()
        && p.social_motion.is_none()
        && p.activity.is_none()
        // Games count with the sizes at their start.
        && p.fit() == 1.0
        && p.socially_supported(world)
}

fn tower_eligible(
    refs: &[Option<&mut Pet>; CAP],
    i: usize,
    w: &World,
    s: &SocialCoordinator,
    manual: bool,
) -> bool {
    let p = refs[i].as_deref().unwrap();
    // The generic pair gate only admits Idle/Walk/Happy. That accidentally
    // excludes most friends when they are resting or looking around.
    available_on_support(p, w)
        && (manual || willing_to_socialize(p) && !p.keeping_clear(w))
        && matches!(
            p.state,
            State::Idle
                | State::Walk
                | State::Run
                | State::Happy
                | State::Sit
                | State::LookAround
                | State::Wave
                | State::Stretch
                | State::Dance
                | State::Watch
        )
        && (manual || p.state != State::Watch)
        && !s
            .pairs
            .iter()
            .flatten()
            .any(|pair| pair.a == p.id || pair.b == p.id)
        && !s.in_tower(p.id)
        && (manual || !cooling(&s.cooldowns, p.id))
}

fn free_eligible(
    refs: &[Option<&mut Pet>; CAP],
    i: usize,
    w: &World,
    s: &SocialCoordinator,
    manual: bool,
) -> bool {
    let p = refs[i].as_deref().unwrap();
    available_on_support(p, w)
        && (matches!(p.state, State::Idle | State::Walk | State::Happy)
            // An answer to a scene can be left for a game that was asked for.
            || manual && p.state == State::Watch)
        && (manual || willing_to_socialize(p) && !p.keeping_clear(w))
        && !s.pairs.iter().flatten().any(|x| x.a == p.id || x.b == p.id)
        && !s.in_tower(p.id)
        && (manual || !cooling(&s.cooldowns, p.id))
}
/// Whether a game of these two would reach into the typing zone. A game of the
/// pets' own does not start there; one the user asks for does.
fn play_crosses_typing(a: &Pet, b: &Pet, kind: Option<SocialKind>, world: &World) -> bool {
    if kind == Some(SocialKind::Tag) && [a, b].iter().any(|p| p.stages != [None; 2]) {
        // They would run right through a friend's scene.
        return true;
    }
    let reach = match kind {
        Some(SocialKind::Tag) | None => 240.0,
        Some(SocialKind::Leapfrog | SocialKind::RoughPlay) => 200.0,
        _ => 0.0,
    } * pair_scale(a, b);
    a.sweeps_typing(world, b.pos, 0.0)
        || [(a, b), (b, a)].into_iter().any(|(p, q)| {
            let way = if p.pos.x < q.pos.x { -1.0 } else { 1.0 };
            p.sweeps_typing(world, Vec2::new(p.pos.x + way * reach, p.pos.y), 0.0)
        })
}
fn willing_to_socialize(p: &Pet) -> bool {
    p.activity_intensity > 0 && p.behavior_manual_lock <= 0.0 && !p.has_exploration_route()
}

/// What these two would like to play, however far apart they are.
fn wish(a: &Pet, b: &Pet, age: f64) -> SocialKind {
    // Rough play is a rare, separately hashed choice so the established mix of
    // calmer interactions keeps its usual frequencies.
    let playful = active_play_willing(a) && active_play_willing(b);
    let rough_play = playful
        && (a.id.wrapping_mul(0x9E37) ^ b.id.wrapping_mul(0x85EB))
            .wrapping_add(age as u64 / 4)
            .is_multiple_of(13);
    let winter = [a, b].iter().all(|p| p.holiday == Some(Holiday::NewYear));
    let snow = playful
        && winter
        && (a.id.wrapping_mul(0xC2B3) ^ b.id.wrapping_mul(0x27D5))
            .wrapping_add(age as u64 / 4)
            .is_multiple_of(4);
    // Around New Year more often.
    let rarely = if winter { 6 } else { 9 };
    let present = playful
        && (a.id.wrapping_mul(0x6A09) ^ b.id.wrapping_mul(0xE667))
            .wrapping_add(age as u64 / 4)
            .is_multiple_of(rarely);
    if a.satisfaction < 35.0 || b.satisfaction < 35.0 {
        SocialKind::Comfort
    } else if rough_play {
        SocialKind::RoughPlay
    } else if snow {
        SocialKind::Snowballs
    } else if present {
        SocialKind::Present
    } else {
        match ((a.id ^ b.id).wrapping_add(age as u64)) % 23 {
            0 => SocialKind::Tag,
            1 if a.satisfaction >= 65.0 && b.satisfaction >= 65.0 => SocialKind::Tower,
            2 => SocialKind::Greeting,
            3..=7 => SocialKind::HighFive,
            8..=12 => SocialKind::DanceTogether,
            13..=17 => SocialKind::ShareLaptop,
            18 if playful => SocialKind::Leapfrog,
            19 => SocialKind::Comfort,
            _ => SocialKind::Tag,
        }
    }
}

fn choose(a: &Pet, b: &Pet, age: f64, previous: Option<SocialKind>, distance: f64) -> SocialKind {
    let preferred = wish(a, b, age);
    let scale = a.display_scale.max(b.display_scale).clamp(0.5, 3.0);
    let fits = |kind: SocialKind| {
        let (min, max) = social_distance_range(kind, scale);
        distance >= min && distance <= max
    };
    if Some(preferred) != previous && fits(preferred) {
        return preferred;
    }
    // Comfort is for those who need it: that comes last.
    const OTHERS: [SocialKind; 5] = [
        SocialKind::DanceTogether,
        SocialKind::Greeting,
        SocialKind::ShareLaptop,
        SocialKind::HighFive,
        SocialKind::Tag,
    ];
    let first = (a.id ^ b.id).wrapping_add(age as u64 / 7) as usize % OTHERS.len();
    OTHERS
        .into_iter()
        .cycle()
        .skip(first)
        .take(OTHERS.len())
        .chain([SocialKind::Tower, SocialKind::Comfort])
        .find(|kind| Some(*kind) != previous && fits(*kind))
        .unwrap_or(preferred)
}

fn social_distance_range(kind: SocialKind, scale: f64) -> (f64, f64) {
    match kind {
        SocialKind::Greeting | SocialKind::Comfort | SocialKind::DanceTogether => {
            (104.0 * scale, GREETING_DISTANCE * scale)
        }
        SocialKind::HighFive => (74.0 * scale, 110.0 * scale),
        SocialKind::ShareLaptop => (100.0 * scale, 160.0 * scale),
        SocialKind::Tag => (64.0 * scale, 240.0 * scale),
        SocialKind::Tower | SocialKind::Train => (60.0 * scale, f64::INFINITY),
        SocialKind::Leapfrog => (60.0 * scale, 260.0 * scale),
        SocialKind::RoughPlay => (100.0 * scale, 240.0 * scale),
        SocialKind::Snowballs => (68.0 * scale, 220.0 * scale),
        // Two bodies and the box between them; both windows reach the middle.
        SocialKind::Present => (96.0 * scale, 170.0 * scale),
    }
}

/// Energetic automatic games need two content Claudes with random activities on.
fn active_play_willing(p: &Pet) -> bool {
    p.auto_activities
        && p.activity_intensity >= 25
        && p.satisfaction >= 55.0
        && p.behavior_manual_lock <= 0.0
}
pub(crate) fn duration(k: SocialKind) -> f64 {
    match k {
        SocialKind::Greeting => 4.0,
        SocialKind::HighFive => 2.0,
        SocialKind::DanceTogether => 4.0,
        SocialKind::ShareLaptop => 10.0,
        SocialKind::Comfort => 4.0,
        SocialKind::Tag => 7.5,
        SocialKind::Tower => 8.0,
        SocialKind::Leapfrog => 10.0,
        SocialKind::RoughPlay => 3.5,
        SocialKind::Snowballs => 6.0,
        SocialKind::Train => 14.0,
        SocialKind::Present => 7.0,
    }
}
fn same_support(a: &Pet, b: &Pet, w: &World) -> bool {
    match (a.surface_id, b.surface_id) {
        (Some(x), Some(y)) => x == y,
        (None, None) => {
            let aa = w.area_at(a.pos);
            let bb = w.area_at(b.pos);
            aa == bb
        }
        _ => false,
    }
}

fn near_on_support(a: &Pet, b: &Pet, world: &World) -> bool {
    (a.pos.y - b.pos.y).abs() <= 20.0 && same_support(a, b, world)
}

fn pair_distance(a: &Pet, b: &Pet) -> f64 {
    (a.pos.x - b.pos.x).hypot(a.pos.y - b.pos.y)
}

fn pair_scale(a: &Pet, b: &Pet) -> f64 {
    a.display_scale.max(b.display_scale).clamp(0.5, 3.0)
}

fn invitation_max_distance(kind: SocialKind, scale: f64) -> f64 {
    if kind == SocialKind::HighFive {
        96.0 * scale
    } else {
        social_distance_range(kind, scale).1
    }
}

fn distance_allowed(kind: Option<SocialKind>, distance: f64) -> bool {
    match kind {
        Some(SocialKind::Tag) => distance <= 480.0,
        Some(SocialKind::Tower) => distance <= MAX_DISTANCE,
        Some(SocialKind::HighFive) => distance <= 220.0,
        Some(SocialKind::ShareLaptop) => distance <= 320.0,
        Some(SocialKind::Leapfrog) => distance <= 520.0,
        Some(SocialKind::RoughPlay) => distance <= 260.0,
        _ => distance <= MAX_DISTANCE,
    }
}

/// How far a game reaches beyond the bodies of the two, at 100 %, measured on
/// the pictures.
fn game_room(kind: SocialKind) -> f64 {
    match kind {
        SocialKind::HighFive | SocialKind::DanceTogether => 70.0,
        SocialKind::Comfort | SocialKind::Snowballs => 88.0,
        // They run about and stay on the screen by themselves.
        SocialKind::Tag | SocialKind::Leapfrog | SocialKind::Tower | SocialKind::Train => 0.0,
        _ => 48.0,
    }
}

fn can_start_kind(kind: SocialKind, a: &Pet, b: &Pet, w: &World) -> bool {
    if !same_support(a, b, w) {
        return false;
    }
    let support = support_rect(a, w);
    let scale = pair_scale(a, b);
    let d = pair_distance(a, b);
    let range = social_distance_range(kind, scale);
    if d < range.0 || d > range.1 {
        return false;
    }
    match kind {
        SocialKind::Tag => {
            support.w >= 320.0
                && a.pos.x >= support.x + 25.0
                && a.pos.x <= support.right() - 25.0
                && b.pos.x >= support.x + 25.0
                && b.pos.x <= support.right() - 25.0
        }
        SocialKind::Tower => {
            let work_area = w.area_at(Vec2::new(a.pos.x, support.y));
            let scale = a.display_scale.max(b.display_scale).clamp(0.5, 3.0);
            let headroom = support.y - work_area.y;
            let dismount_room =
                (a.pos.x - (support.x + 25.0)).max(support.right() - 25.0 - a.pos.x);
            support.w >= 180.0
                && headroom >= 110.0 * scale + 53.0
                && dismount_room >= 75.0 * scale
                && a.pos.x >= support.x + 35.0
                && a.pos.x <= support.right() - 35.0
                && b.pos.x >= support.x + 35.0
                && b.pos.x <= support.right() - 35.0
        }
        SocialKind::Leapfrog => {
            support.y - w.area_at(a.pos).y
                >= 180.0 * a.display_scale.max(b.display_scale).clamp(0.5, 3.0)
                && support.w >= 320.0
                && d >= 38.0 * (a.display_scale + b.display_scale) + 4.0 * scale
                && leapfrog_target(a, b, support)
                    .and_then(|target| crate::leapfrog::plan(a, b, target, w))
                    .is_some()
        }
        SocialKind::RoughPlay => {
            // The partner rolls away from the initiator; keep that landing on
            // the same support and inside the work area, and never shove an
            // upset Claude.
            let direction = if b.pos.x >= a.pos.x { 1.0 } else { -1.0 };
            let room = if direction > 0.0 {
                support.right() - b.pos.x
            } else {
                b.pos.x - support.x
            };
            let area = w.area_at(b.pos);
            let area_room = if direction > 0.0 {
                area.right() - b.pos.x
            } else {
                b.pos.x - area.x
            };
            support.w >= 320.0
                && room >= 180.0 * scale
                && area_room >= 180.0 * scale
                && a.pos.x >= support.x + 25.0
                && a.pos.x <= support.right() - 25.0
                && a.satisfaction >= 40.0
                && b.satisfaction >= 40.0
        }
        _ => true,
    }
}

fn support_rect(p: &Pet, w: &World) -> Rect {
    if let Some(id) = p.surface_id {
        if let Some(window) = w.windows.iter().find(|x| x.id == id && x.rect.is_valid()) {
            return window.rect;
        }
    }
    let area = w.area_at(p.pos);
    Rect::new(area.x, area.bottom() - 1.0, area.w, 1.0)
}

fn support_rect_matches(p: &Pet, expected: Rect, w: &World) -> bool {
    let actual = support_rect(p, w);
    (actual.x - expected.x).abs() <= 1.0
        && (actual.y - expected.y).abs() <= 1.0
        && (actual.w - expected.w).abs() <= 1.0
        && (actual.h - expected.h).abs() <= 1.0
}

fn support_exists(expected: Rect, world: &World, at: Vec2) -> bool {
    let same = |actual: Rect| {
        (actual.x - expected.x).abs() <= 1.0
            && (actual.y - expected.y).abs() <= 1.0
            && (actual.w - expected.w).abs() <= 1.0
    };
    if world
        .windows
        .iter()
        .any(|win| win.rect.is_valid() && same(win.rect))
    {
        return true;
    }
    let area = world.area_at(at);
    same(Rect::new(area.x, area.bottom() - 1.0, area.w, 1.0))
}

// Other pets are not part of the two-body arc planner. Reserve enough room at
// the landing to avoid launching directly into an uninvolved friend.
fn leapfrog_landing_clear(
    refs: &[Option<&mut Pet>; CAP],
    n: usize,
    jumper_id: u64,
    croucher_id: u64,
    target: Vec2,
) -> bool {
    let Some(jumper) = find(refs, n, jumper_id).and_then(|i| refs[i].as_deref()) else {
        return false;
    };
    (0..n).filter_map(|i| refs[i].as_deref()).all(|pet| {
        pet.id == jumper_id
            || pet.id == croucher_id
            || (pet.pos.y - target.y).abs() > 90.0 * pet.display_scale.max(jumper.display_scale)
            || (pet.pos.x - target.x).abs()
                >= 42.0 * (pet.display_scale + jumper.display_scale) + 12.0
    })
}

fn leapfrog_target(jumper: &Pet, croucher: &Pet, support: Rect) -> Option<Vec2> {
    let scale = jumper
        .display_scale
        .max(croucher.display_scale)
        .clamp(0.5, 3.0);
    let direction = if jumper.pos.x < croucher.pos.x {
        1.0
    } else {
        -1.0
    };
    let x = croucher.pos.x + direction * 160.0 * scale;
    let margin = 35.0 * scale;
    if x < support.x + margin
        || x > support.right() - margin
        || (x - jumper.pos.x).abs() < 60.0 * scale
    {
        return None;
    }
    Some(Vec2::new(
        x,
        support.y + if support.h <= 1.0 { 1.0 } else { 0.0 },
    ))
}

fn tower_target_y(refs: &[Option<&mut Pet>; CAP], n: usize, g: &TowerGroup, k: usize) -> f64 {
    let rise = (0..k)
        .map(|j| {
            let a = find(refs, n, g.ids[j])
                .map(|i| refs[i].as_deref().unwrap().display_scale.clamp(0.5, 3.0))
                .unwrap_or(1.0);
            let b = find(refs, n, g.ids[j + 1])
                .map(|i| refs[i].as_deref().unwrap().display_scale.clamp(0.5, 3.0))
                .unwrap_or(1.0);
            55.0 * a.max(b)
        })
        .sum::<f64>();
    g.support.y - rise
}

fn tower_path_fits(refs: &[Option<&mut Pet>; CAP], n: usize, g: &TowerGroup) -> bool {
    for k in 1..g.len {
        let Some(i) = find(refs, n, g.ids[k]) else {
            return false;
        };
        let p = refs[i].as_deref().unwrap();
        let target = Vec2::new(g.stack_x, tower_target_y(refs, n, g, k));
        if tower_launch(p, target).is_none() {
            return false;
        }
    }
    true
}

fn tower_launch(pet: &Pet, target: Vec2) -> Option<(f64, f64)> {
    let scale = pet.display_scale.clamp(0.5, 3.0);
    let rise = (pet.pos.y - target.y + 65.0 * scale + 100.0 * scale).clamp(80.0, 900.0);
    let vy = (2.0 * GRAVITY * rise).sqrt().min(2050.0);
    let dy = target.y - pet.pos.y;
    let disc = vy * vy + 2.0 * GRAVITY * dy;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let t_up = (vy - root) / GRAVITY;
    let t_down = (vy + root) / GRAVITY;
    let flight = t_down - t_up;
    if flight <= 0.0 || !flight.is_finite() {
        return None;
    }
    let vx = (target.x - pet.pos.x) / flight;
    (vx.is_finite() && vx.abs() <= 600.0).then_some((vx, vy))
}

fn set_tower_leap(pet: &mut Pet, target: Vec2, owner_id: u64) -> Option<f64> {
    let (vx, launch) = tower_launch(pet, target)?;
    pet.social_motion = Some(SocialMotion::Leap { target, owner_id });
    pet.vel = Vec2::new(0.0, -launch);
    pet.state = State::Jump;
    pet.state_time = 0.0;
    Some(vx)
}
impl Pet {
    fn set_social_state(&mut self, k: SocialKind, role: SocialRole, d: f64, _w: &World) {
        self.state = if k == SocialKind::ShareLaptop && role == SocialRole::Initiator {
            State::Laptop
        } else {
            State::Social
        };
        self.state_time = 0.0;
        self.state_duration = d;
    }
    fn say_social(&mut self, kind: SocialKind, role: SocialRole) {
        use crate::dialogue::SpeechEvent as E;
        let initiator = role == SocialRole::Initiator;
        let event = match kind {
            SocialKind::Greeting => {
                if initiator {
                    E::Greeting
                } else {
                    E::GreetingReply
                }
            }
            SocialKind::HighFive => {
                if initiator {
                    E::HighFive
                } else {
                    E::HighFiveReply
                }
            }
            SocialKind::DanceTogether => E::DanceTogether,
            SocialKind::ShareLaptop => {
                if initiator {
                    E::ShareLaptop
                } else {
                    E::WatchLaptop
                }
            }
            SocialKind::Comfort => {
                if initiator {
                    E::Comfort
                } else {
                    E::ComfortReply
                }
            }
            SocialKind::Tag => {
                if initiator {
                    E::TagChaser
                } else {
                    E::TagRunner
                }
            }
            SocialKind::Tower => E::TowerTop,
            SocialKind::Train => E::Train,
            SocialKind::Leapfrog => {
                if initiator {
                    E::LeapfrogJump
                } else {
                    E::LeapfrogWait
                }
            }
            SocialKind::RoughPlay => {
                if initiator {
                    E::RoughPlay
                } else {
                    E::RoughPlayReply
                }
            }
            SocialKind::Snowballs => {
                if initiator {
                    E::Snowballs
                } else {
                    E::SnowballsReply
                }
            }
            SocialKind::Present => {
                if initiator {
                    E::Present
                } else {
                    E::PresentReply
                }
            }
        };
        self.speak(event, 2.0);
    }
    fn set_social_end(&mut self, w: &World) {
        self.state = if self.socially_supported(w) {
            State::Idle
        } else {
            State::Fall
        };
        self.state_time = 0.0;
        self.state_duration = 0.0;
    }
}

#[cfg(test)]
mod tower_selection_tests {
    use super::*;
    #[test]
    fn group_invitation_does_not_need_two_idle_walkers() {
        let world = World::default();
        let mut pets: Vec<_> = (0..5)
            .map(|i| {
                let mut p = Pet::new(
                    i + 1,
                    Skin::Claude,
                    Vec2::new(700.0 + i as f64 * 82.0, 1040.0),
                );
                p.state = if i == 0 { State::Idle } else { State::Sit };
                p
            })
            .collect();
        let mut refs: [Option<&mut Pet>; CAP] = std::array::from_fn(|_| None);
        for (slot, pet) in refs.iter_mut().zip(pets.iter_mut()) {
            *slot = Some(pet);
        }
        let mut coordinator = SocialCoordinator::new();
        coordinator.age = 20.2;
        coordinator.tick(&mut refs, 5, &world);
        assert!(coordinator.has_tower());
        assert!(coordinator.tower_invitation_at > coordinator.age);
    }
    #[test]
    fn untargeted_tower_skips_an_isolated_pet() {
        let world = World {
            work_areas: vec![
                Rect::new(0.0, 0.0, 1200.0, 1000.0),
                Rect::new(1200.0, 0.0, 1200.0, 1000.0),
            ],
            ..World::default()
        };
        let mut pets = [(1, 600.0), (2, 1700.0), (3, 1782.0)].map(|(id, x)| {
            let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, 1000.0));
            p.state = State::Idle;
            p.display_scale = 1.0;
            p
        });
        assert!(!same_support(&pets[0], &pets[1], &world));
        assert!(same_support(&pets[1], &pets[2], &world));
        let mut coordinator = SocialCoordinator::new();
        coordinator.request_tower(Some(1));
        coordinator.update(0.0, &mut pets, &world);
        assert!(!coordinator.has_tower());
        coordinator.request_tower(None);
        coordinator.update(0.0, &mut pets, &world);
        assert!(!coordinator.in_tower(1));
        assert!(coordinator.in_tower(2) && coordinator.in_tower(3));
        assert!(coordinator.request.is_none());
    }
    #[test]
    fn autonomous_towers_can_choose_two_three_four_and_five_relaxed_friends() {
        let world = World::default();
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..12 {
            let mut pets: Vec<_> = (0..5)
                .map(|i| {
                    let mut p = Pet::new(
                        i + 1,
                        Skin::Claude,
                        Vec2::new(700.0 + i as f64 * 82.0, 1040.0),
                    );
                    p.state = [
                        State::Idle,
                        State::Sit,
                        State::LookAround,
                        State::Stretch,
                        State::Run,
                    ][i as usize];
                    p
                })
                .collect();
            let mut refs: [Option<&mut Pet>; CAP] = std::array::from_fn(|_| None);
            for (slot, pet) in refs.iter_mut().zip(pets.iter_mut()) {
                *slot = Some(pet);
            }
            let mut coordinator = SocialCoordinator::new();
            coordinator.age = seed as f64 / 10.0;
            assert!(coordinator.start_tower(Some(1), &mut refs, 5, &world, false));
            seen.insert(coordinator.towers[0].unwrap().len);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![2, 3, 4, 5]);
    }
}

#[cfg(test)]
mod full_life_pair_tests {
    use super::*;
    use crate::{
        behavior::{BehaviorCoordinator, BehaviorSettings},
        contacts::ContactCoordinator,
        engine::Command,
        settings::{Frequencies, Settings},
    };

    struct Day {
        world: World,
        pets: [Pet; 2],
        social: SocialCoordinator,
        contacts: ContactCoordinator,
        behavior: BehaviorCoordinator,
    }

    impl Day {
        fn new() -> Self {
            let mut day = Self {
                world: World::default(),
                pets: [(1, 300.0), (2, 440.0)].map(|(id, x)| {
                    let mut p = Pet::new(id, Skin::Claude, Vec2::new(x, 1040.0));
                    p.state = State::Idle;
                    p
                }),
                social: SocialCoordinator::new(),
                contacts: ContactCoordinator::new(),
                behavior: BehaviorCoordinator::new(BehaviorSettings::default()),
            };
            day.apply(&Settings {
                activity_intensity: 100,
                frequencies: Frequencies {
                    social: 100,
                    ..Frequencies::uniform(0)
                },
                auto_activities: false,
                auto_reactions: false,
                ..Settings::default()
            });
            day
        }

        fn apply(&mut self, settings: &Settings) {
            for p in &mut self.pets {
                settings.apply_behavior(p);
            }
            self.social.frequency = settings.effective_frequencies().social;
        }

        fn request(&mut self, kind: SocialKind) {
            self.social.request_for(1, Some(kind));
            self.social.update(0.0, &mut self.pets, &self.world);
        }

        fn frame(&mut self) {
            let dt = 1.0 / crate::timing::SIMULATION_HZ as f64;
            for pet in &mut self.pets {
                pet.update(dt, &self.world);
            }
            self.contacts.update(dt, &mut self.pets, &self.world);
            self.behavior.update(dt, &mut self.pets, &self.world);
            self.social.update(dt, &mut self.pets, &self.world);
        }
    }

    #[test]
    fn disabled_social_time_does_not_advance_the_scheduler() {
        let mut d = Day::new();
        d.social.update(0.05, &mut d.pets, &d.world);
        d.social.enabled = false;
        for _ in 0..100 {
            d.social.update(0.05, &mut d.pets, &d.world);
        }
        assert_eq!(d.social.accumulator, 0.05);
        d.social.enabled = true;
        d.social.update(0.05, &mut d.pets, &d.world);
        assert_eq!(d.social.accumulator, 0.0);
    }

    #[test]
    fn full_life_pair_can_sign_off_rest_and_meet_again_at_fastest_settings() {
        let mut d = Day::new();
        d.request(SocialKind::DanceTogether);
        assert_eq!(d.social.stats.started, 1);
        let end_limit = ((duration(SocialKind::DanceTogether) + 0.5)
            * crate::timing::SIMULATION_HZ as f64) as usize;
        for _ in 0..end_limit {
            d.frame();
            if d.social.stats.completed > 0 {
                break;
            }
        }
        assert_eq!(d.social.stats.completed, 1);
        assert_eq!(d.social.stats.cancelled, 0);
        assert!(d.pets.iter().all(|p| p.sign_off.is_some()));
        for _ in 0..(crate::timing::SIMULATION_HZ * 7 / 4) {
            d.frame();
            assert_eq!(d.social.stats.started, 1, "new invitation during rest");
            assert!(d.pets.iter().all(|p| p.social.is_none()));
        }
        assert!(d.pets.iter().all(|p| p.sign_off.is_none()));
        for _ in 0..crate::timing::SIMULATION_HZ {
            d.frame();
            if d.social.stats.started > 1 {
                break;
            }
        }
        assert_eq!(d.social.stats.started, 2, "both friends are eligible again");
    }

    #[test]
    fn full_life_quiet_keeps_commands_and_ends_an_interrupted_game_cleanly() {
        let mut d = Day::new();
        d.request(SocialKind::DanceTogether);
        d.apply(&Settings {
            quiet_mode: true,
            activity_intensity: 100,
            frequencies: Frequencies::uniform(100),
            ..Settings::default()
        });
        d.frame();
        assert!(d.pets.iter().all(|p| p.social.is_some()));
        d.pets[0].command(Command::Sleep, &d.world);
        d.frame();
        assert_eq!(d.pets[0].state, State::Sleep);
        assert_eq!(d.social.stats.cancelled, 1);
        assert!(d
            .pets
            .iter()
            .all(|p| p.social.is_none() && p.social_motion.is_none() && p.sign_off.is_none()));

        d.pets[0].command(Command::Wander, &d.world);
        let idle_positions = d.pets.each_ref().map(|p| p.pos);
        for _ in 0..(crate::timing::SIMULATION_HZ * 30) {
            d.frame();
            assert_eq!(d.social.stats.started, 1);
            assert!(d.pets.iter().all(|p| p.state == State::Idle
                && p.social.is_none()
                && p.social_motion.is_none()));
        }
        assert_eq!(d.pets.each_ref().map(|p| p.pos), idle_positions);

        // Quiet is not pause: a requested game finishes, an immediate second
        // request can override the automatic rest, and a manual Wave wins.
        d.request(SocialKind::DanceTogether);
        assert_eq!(d.social.stats.started, 2);
        for _ in 0..(crate::timing::SIMULATION_HZ * 5) {
            d.frame();
            if d.social.stats.completed > 0 {
                break;
            }
        }
        assert_eq!(d.social.stats.completed, 1);
        assert!(d.pets.iter().all(|p| p.sign_off.is_some()));
        d.request(SocialKind::Greeting);
        assert_eq!(d.social.stats.started, 3);
        d.pets[1].command(Command::Wave, &d.world);
        d.frame();
        assert_eq!(d.pets[1].state, State::Wave);
        assert_eq!(d.social.stats.cancelled, 2);
        assert!(d
            .pets
            .iter()
            .all(|p| p.sign_off.is_none() && p.social.is_none()));
    }
}
