//! What friends make of the user's play with one of them: they catch it when
//! it is thrown, a tower is a row of ninepins, a scene can be watched or
//! spoiled, and sleepers move together.
use super::*;
use crate::dialogue::SpeechEvent;

/// A friend runs this fast to be there in time, at 100%.
const DASH: f64 = 270.0;
/// It needs a moment to see what is coming, and does not wait forever.
const REACTION: f64 = 0.1;
const FORESIGHT: f64 = 1.6;
/// Whoever comes in faster sideways is not caught but knocks others over.
const CATCHABLE: f64 = 950.0;
/// How far beside the head hands still reach.
const REACH: f64 = 52.0;
/// The two stand like that for so long.
const PROUD: f64 = 5.0;
/// Fast enough to bring a tower down.
const STRIKE: f64 = 350.0;
/// So near to a scene a newcomer has something to do with it.
const AT_THE_SCENE: f64 = 260.0;
/// It has so long to find a place from which it sees something.
const INVITED: f64 = 5.0;
/// Sleepers this far apart move together, that slowly, when they turn over.
const DRIFT_FROM: f64 = 220.0;
const DRIFT: f64 = 16.0;
const TOUCHING: f64 = 77.0;

/// Somebody is in the air, and a friend is on its way.
#[derive(Clone, Copy, Debug)]
pub(super) struct Catch {
    thrown: u64,
    catcher: u64,
    since: f64,
}

/// A prank, and the chase that follows as soon as both stand again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Prank {
    joker: u64,
    victim: u64,
    at: f64,
}

/// When and where the feet of a flying pet come to this height. Walls would
/// change that: then it is not known.
fn comes_down(p: &Pet, y: f64, world: &World) -> Option<(f64, f64)> {
    let root = p.vel.y * p.vel.y + 2.0 * GRAVITY * (y - p.pos.y);
    if root < 0.0 {
        return None;
    }
    let time = (root.sqrt() - p.vel.y) / GRAVITY;
    let x = p.pos.x + p.vel.x * time;
    let area = world.area_at(p.pos);
    let half = 38.0 * p.display_scale.clamp(0.5, 3.0);
    let free = area.x + half..=area.right() - half;
    (time.is_finite() && time >= 0.0 && free.contains(&x)).then_some((time, x))
}

/// The engine lets nobody run faster than that in a game.
fn dash(size: f64) -> f64 {
    (DASH * size).min(280.0)
}

fn head(p: &Pet) -> f64 {
    p.pos.y - 55.0 * p.display_scale.clamp(0.5, 3.0)
}

impl SocialCoordinator {
    /// For pictures and tests: as if pets had been put down next to scenes
    /// that often already.
    #[doc(hidden)]
    pub fn skip_visits(&mut self, visits: u64) {
        self.visits += visits;
    }

    pub(super) fn advance_toys(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        for p in refs[..n].iter_mut().flatten() {
            let over = p.dragging || p.social.is_some() || !p.is_airborne();
            p.tossed &= !over;
        }
        self.advance_strike(refs, n, world);
        for p in refs[..n].iter_mut().flatten() {
            // Contacts slow it down before anybody here hears of the hit.
            p.flight = p.vel;
        }
        self.advance_catch(refs, n, world);
        self.advance_prank(refs, n, world);
        self.advance_jury(refs, n, world);
        self.drift_together(refs, n, world, dt);
    }

    fn advance_strike(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        for ix in 0..self.towers.len() {
            let Some(g) = self.towers[ix] else { continue };
            if let Some(i) = self.striker(&g, refs, n) {
                self.towers[ix] = None;
                self.strike(g, i, refs, n, world);
            }
        }
    }

    /// The thrown pet that hits this tower.
    fn striker(&self, g: &TowerGroup, refs: &[Option<&mut Pet>; CAP], n: usize) -> Option<usize> {
        (0..n).find(|&i| {
            let p = pet_at(refs, i);
            p.tossed
                && p.flight.x.hypot(p.flight.y) >= STRIKE
                && p.flight.x.abs() >= 0.5 * STRIKE
                // Towards it: one that was just pulled out flies away.
                && (g.stack_x - p.pos.x) * p.flight.x > 0.0
                && g.ids[..g.len].iter().any(|&id| {
                    find(refs, n, id).is_some_and(|k| {
                        let q = pet_at(refs, k);
                        let both = p.display_scale + q.display_scale;
                        // Contacts have already moved it out again: a bit more.
                        (p.pos.x - q.pos.x).abs() < 44.0 * both
                            && (p.pos.y - q.pos.y).abs() < 26.0 * both
                    })
                })
        })
    }

    fn strike(
        &mut self,
        g: TowerGroup,
        i: usize,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        let speed = pet_at(refs, i).flight.x;
        let side = speed.signum();
        let more = self.pushes_next(&g, side);
        if more {
            self.falls_over(g, side, refs, n, world);
        } else {
            let mut g = g;
            g.direction = side;
            self.finish_tower(g, refs, n, world, false);
        }
        for &id in &g.ids[1..g.len] {
            if let Some(k) = find(refs, n, id) {
                let q = refs[k].as_deref_mut().unwrap();
                if q.is_airborne() {
                    q.vel.x += 0.3 * speed;
                }
            }
        }
        let p = refs[i].as_deref_mut().unwrap();
        p.tossed = false;
        p.vel.x *= 0.6;
        p.speak(
            if more {
                SpeechEvent::Domino
            } else {
                SpeechEvent::Strike
            },
            2.0,
        );
    }

    fn advance_catch(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        if let Some(c) = self.catch {
            if !self.follow_throw(c, refs, n, world) {
                self.catch = None;
            }
            return;
        }
        for i in 0..n {
            let p = pet_at(refs, i);
            if !p.tossed || p.skin != Skin::Claude || p.vel.x.abs() > CATCHABLE {
                continue;
            }
            // The top one of a tower only has to put up its hands.
            if p.vel.y > 0.0 {
                if let Some((j, true)) = self.head_below(refs, n, i, REACH, world) {
                    self.caught(refs, n, i, j, true, world);
                    return;
                }
            }
            // It would have come down on another one.
            if self.comes_to_a_tower(p, world) {
                continue;
            }
            let best = (0..n)
                .filter(|&j| j != i)
                .filter_map(|j| {
                    let q = pet_at(refs, j);
                    let awake = !matches!(
                        q.state,
                        State::Sleep | State::Activity | State::Laptop | State::Land
                    );
                    let free = q.auto_reactions && !q.quiet_mode && !q.has_orders();
                    if !awake || !free || !q.can_carry(world) {
                        return None;
                    }
                    let (time, x) = comes_down(p, head(q), world)?;
                    let size = q.display_scale.clamp(0.5, 3.0);
                    let way = ((x - q.pos.x).abs() - 0.5 * REACH * size).max(0.0);
                    let in_time = way <= dash(size) * (time - REACTION).max(0.0);
                    let seen = (0.05..FORESIGHT).contains(&time);
                    // Not through others who stand in between.
                    let free = (0..n).filter(|&k| k != i && k != j).all(|k| {
                        let o = pet_at(refs, k);
                        let (low, high) = (q.pos.x.min(x), q.pos.x.max(x));
                        let room = 60.0 * (o.display_scale + q.display_scale) / 2.0;
                        (o.pos.y - q.pos.y).abs() > 50.0
                            || o.pos.x < low - room
                            || o.pos.x > high + room
                    });
                    (in_time && seen && free).then_some((way, j))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            if let Some((_, j)) = best {
                let (thrown, size) = (p.id, p.display_scale);
                let q = refs[j].as_deref_mut().unwrap();
                q.join_tower(SocialRole::Initiator, thrown);
                q.rig_play(SocialKind::Tower, 0, false);
                q.rig_meet(size);
                q.speak(SpeechEvent::CatchCall, 1.4);
                self.catch = Some(Catch {
                    thrown,
                    catcher: q.id,
                    since: self.age,
                });
                return;
            }
        }
    }

    /// Whether this one flies towards the top of a tower.
    fn comes_to_a_tower(&self, p: &Pet, world: &World) -> bool {
        self.towers.iter().flatten().any(|g| {
            let top = g.place(g.len - 1);
            let size = g.scales[g.len - 1];
            comes_down(p, top.y - 55.0 * size, world)
                .is_some_and(|(_, x)| (x - top.x).abs() <= REACH * size)
        })
    }

    /// The friend keeps under the one in the air. False when it is over.
    fn follow_throw(
        &mut self,
        c: Catch,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) -> bool {
        let (i, j) = (find(refs, n, c.thrown), find(refs, n, c.catcher));
        let ready = j.is_some_and(|j| {
            let q = pet_at(refs, j);
            !q.dragging
                && q.socially_supported(world)
                && matches!(q.state, State::Social | State::Run)
                && q.social
                    .is_some_and(|s| s.kind == SocialKind::Tower && s.partner_id == c.thrown)
        });
        // Taken away itself or knocked over, a tower in its place, or no end.
        if !ready
            || self.in_tower(c.catcher)
            || self.in_tower(c.thrown)
            || self.age - c.since > 2.0 * FORESIGHT
        {
            self.free_catcher(refs, n, world);
            return false;
        }
        let j = j.unwrap();
        let flying = i.filter(|&i| pet_at(refs, i).tossed);
        if let Some(i) = flying {
            let (p, q) = (pet_at(refs, i), pet_at(refs, j));
            let size = q.display_scale.clamp(0.5, 3.0);
            let near = p.vel.y > 0.0
                && (p.pos.x - q.pos.x).abs() <= REACH * size
                && p.pos.y >= head(q) - 30.0 * size
                && p.pos.y <= q.pos.y - 27.5 * size;
            if near {
                self.caught(refs, n, i, j, false, world);
                return false;
            }
            let (at, scales) = (p.pos, [q.display_scale, p.display_scale]);
            if let Some((time, x)) = comes_down(p, head(q), world) {
                if time <= FORESIGHT {
                    let q = refs[j].as_deref_mut().unwrap();
                    q.awaits = Some(c.thrown);
                    q.social_motion = Some(SocialMotion::Run {
                        target_x: x,
                        speed: dash(size),
                    });
                    if (x - q.pos.x).abs() <= 8.0 {
                        q.facing = if at.x < q.pos.x { -1.0 } else { 1.0 };
                    }
                    let elapsed = self.age - c.since;
                    if let Some(s) = &mut q.social {
                        s.elapsed = elapsed;
                    }
                    q.rig_expect(scales, elapsed, elapsed + time);
                    return true;
                }
            }
        }
        // Past, or into a wall.
        self.free_catcher(refs, n, world);
        refs[j]
            .as_deref_mut()
            .unwrap()
            .speak(SpeechEvent::Missed, 1.8);
        false
    }

    /// Whoever was about to catch somebody does what it likes again.
    pub(super) fn free_catcher(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        let Some(c) = self.catch.take() else { return };
        let Some(q) = find(refs, n, c.catcher).and_then(|j| refs[j].as_deref_mut()) else {
            return;
        };
        let waits = q
            .social
            .is_some_and(|s| s.kind == SocialKind::Tower && s.partner_id == c.thrown);
        if waits {
            q.social = None;
            q.social_motion = None;
            if matches!(q.state, State::Social | State::Run) {
                q.vel = Vec2::default();
                q.state = State::Social;
                q.set_social_end(world);
            }
        }
    }

    fn caught(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        i: usize,
        j: usize,
        more: bool,
        world: &World,
    ) {
        let fall = pet_at(refs, i).vel.y.max(0.0);
        refs[i].as_deref_mut().unwrap().tossed = false;
        refs[j].as_deref_mut().unwrap().social_motion = refs[j]
            .as_deref()
            .and_then(|q| q.social_motion)
            .filter(|_| more);
        self.put_on(refs, n, i, j, more, world);
        let id = pet_at(refs, i).id;
        let towers = self.towers.iter_mut().flatten();
        let Some(g) = towers.into_iter().find(|g| g.ids[g.len - 1] == id) else {
            // No room above its head.
            self.free_catcher(refs, n, world);
            return;
        };
        let k = g.len - 1;
        g.speed[k] = fall;
        // Hands that have caught it also put it straight.
        g.away[k].x += std::mem::take(&mut g.askew[k]);
        g.quiet = true;
        if !more {
            g.patience = PROUD;
        }
        refs[j].as_deref_mut().unwrap().hush();
        refs[i]
            .as_deref_mut()
            .unwrap()
            .speak(SpeechEvent::Caught, 2.0);
    }

    /// Put down next to a friend who plays a scene: it watches at once, or it
    /// cannot resist. False if there is no such friend.
    pub(super) fn visit_scene(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        i: usize,
        world: &World,
    ) -> bool {
        let pet = pet_at(refs, i);
        let near = (0..n)
            .filter(|&j| j != i && pet_at(refs, j).state == State::Activity)
            .filter(|&j| near_on_support(pet, pet_at(refs, j), world))
            .map(|j| (pair_distance(pet, pet_at(refs, j)), j))
            .filter(|&(far, j)| far <= AT_THE_SCENE * pair_scale(pet, pet_at(refs, j)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let Some((far, j)) = near else { return false };
        let (joker, victim) = (pet.id, pet_at(refs, j).id);
        // Every third time, and only from where one can be heard.
        self.visits += 1;
        let boo = !pet.quiet_mode
            && far <= 150.0 * pair_scale(pet, pet_at(refs, j))
            && self.visits.is_multiple_of(3);
        if !boo {
            refs[i].as_deref_mut().unwrap().invited = INVITED;
            return true;
        }
        let x = pet_at(refs, j).pos.x;
        let p = refs[i].as_deref_mut().unwrap();
        p.facing = if x < p.pos.x { -1.0 } else { 1.0 };
        p.speak(SpeechEvent::Boo, 1.4);
        let q = refs[j].as_deref_mut().unwrap();
        q.jump();
        q.vel.x = 0.0;
        q.hush();
        q.speak(SpeechEvent::Startled, 1.6);
        self.prank = Some(Prank {
            joker,
            victim,
            at: self.age,
        });
        true
    }

    /// The victim takes its revenge: a game of tag.
    fn advance_prank(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        let Some(prank) = self.prank else { return };
        let since = self.age - prank.at;
        if since < 0.9 {
            return;
        }
        let (Some(i), Some(j)) = (find(refs, n, prank.joker), find(refs, n, prank.victim)) else {
            self.prank = None;
            return;
        };
        let free = |i: usize| free_eligible(refs, i, world, self, true);
        if free(i) && free(j) {
            self.prank = None;
            self.start(j, i, SocialKind::Tag, refs, world);
        } else if since > 3.0 {
            self.prank = None;
        }
    }

    /// Two who sleep not far from each other end up side by side: they move a
    /// little whenever they turn over.
    fn drift_together(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) {
        let asleep = |p: &Pet| {
            p.state == State::Sleep
                && p.state_time > 6.0
                && !p.dragging
                && p.social.is_none()
                && p.socially_supported(world)
        };
        for i in 0..n {
            let p = pet_at(refs, i);
            // Now and then, each at its own time.
            let turns = (p.state_time + p.id as f64 * 1.7) % 5.0 < 0.9;
            if !turns || !asleep(p) {
                continue;
            }
            let nearest = (0..n)
                .filter(|&j| j != i && near_on_support(p, pet_at(refs, j), world))
                .map(|j| (pet_at(refs, j).pos.x - p.pos.x, j))
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()).then_with(|| a.1.cmp(&b.1)));
            let Some((way, j)) = nearest else { continue };
            let q = pet_at(refs, j);
            let scale = (p.display_scale + q.display_scale) / 2.0;
            let gap = way.abs() - TOUCHING * scale;
            if asleep(q) && gap > 0.5 && way.abs() < DRIFT_FROM * scale {
                let step = (DRIFT * scale * dt).min(gap) * way.signum();
                let half = 38.0 * p.display_scale;
                refs[i]
                    .as_deref_mut()
                    .unwrap()
                    .shift_on_support(step, world, half);
            }
        }
    }
}
