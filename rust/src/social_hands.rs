//! Towers that the user builds: a pet put on a friend's head stays there.
//!
//! The same group as a tower of the pets' own (`TowerGroup::by_hand`), but its
//! members are led to their places instead of leaping, so nobody misses. One
//! can be taken out from between the others, which come down a storey then.
//! Only without its base a tower falls.
use super::*;
use crate::dialogue::SpeechEvent;

/// A pet that is let go this fast has been thrown, not put down.
const PUT_SIDEWAYS: f64 = 250.0;
const PUT_UP: f64 = 200.0;
/// How far beside a head and above it still counts as on it, at 100%.
const ASIDE: f64 = 40.0;
const ABOVE: f64 = 110.0;
/// Feet at the height of a friend's middle: put onto it, not next to it.
const MIDDLE: f64 = 27.5;
const STOREY: f64 = 55.0;
/// Nobody has touched the tower for so long: the pets get tired.
pub(super) const PATIENCE: f64 = 45.0;
/// Of several towers one comes down after the other.
const TURN: f64 = 6.0;
/// From the last words to the first jump down.
const FAREWELL: f64 = 1.6;
/// How soon a pet that was put on askew stands straight, and how soon one that
/// was let go too low is up.
const STRAIGHTEN: f64 = 0.06;
const CLIMB: f64 = 0.05;
/// Put on so far beside the middle it still finds its balance; beyond that it
/// stays a bit to the side, but not farther than this. All at 100%.
const STRAIGHT: f64 = 14.0;
const CROOKED: f64 = 15.0;
/// The weight on a head may be so far beside its middle.
const BALANCE: f64 = 20.0;
/// A tower that leans too far takes so long to fall: time to save it.
const TEETERS: f64 = 1.3;
/// A newcomer is greeted within this time or not at all.
const WELCOME: f64 = 2.0;
/// Friends that a pet is put down next to greet it.
const BESIDE: f64 = 130.0;

impl Pet {
    /// Whether this release puts the pet somewhere instead of throwing it.
    pub(crate) fn puts_down(velocity: Vec2) -> bool {
        velocity.x.abs() < PUT_SIDEWAYS && velocity.y > -PUT_UP && velocity.y < 900.0
    }

    /// Everything it did is over: it has somebody on its head, or is there.
    pub(super) fn join_tower(&mut self, role: SocialRole, partner_id: u64) {
        self.cancel_manual_climb();
        self.hush();
        self.forced_sleep = false;
        self.activity = None;
        self.pending_activity = None;
        self.pending_ground = None;
        self.watch = None;
        self.attention_target = None;
        self.attention_time = 0.0;
        self.social = Some(SocialActivity {
            kind: SocialKind::Tower,
            role,
            partner_id,
            elapsed: 0.0,
            partner_offset: Vec2::default(),
        });
        self.stand_in_tower(role == SocialRole::Partner);
        self.vel = Vec2::default();
    }

    /// Can it be the base of a tower now? The user's hand wins over a scene.
    pub(super) fn can_carry(&self, world: &World) -> bool {
        self.skin == Skin::Claude
            && !self.dragging
            && !self.chase
            && self.social.is_none()
            && self.social_motion.is_none()
            && self.fit() == 1.0
            && self.socially_supported(world)
            && matches!(
                self.state,
                State::Idle
                    | State::Walk
                    | State::Run
                    | State::Happy
                    | State::Sit
                    | State::Sleep
                    | State::LookAround
                    | State::Wave
                    | State::Stretch
                    | State::Dance
                    | State::Laptop
                    | State::Watch
                    | State::Activity
                    | State::Land
            )
    }
}

fn size(p: &Pet) -> f64 {
    p.display_scale.clamp(0.5, 3.0)
}

/// Whether the feet of `pet` are over the head of a friend who stands at `at`.
fn over_head(pet: &Pet, at: Vec2, scale: f64, above: f64) -> bool {
    let head = at.y - STOREY * scale;
    (pet.pos.x - at.x).abs() <= ASIDE * scale.max(size(pet))
        && pet.pos.y >= head - above * scale.max(size(pet))
        && pet.pos.y <= at.y - MIDDLE * scale
}

impl SocialCoordinator {
    /// The one on whose head this pet would come to stand, and whether it is
    /// at the top of the tower already.
    pub(super) fn head_below(
        &self,
        refs: &[Option<&mut Pet>; CAP],
        n: usize,
        i: usize,
        above: f64,
        world: &World,
    ) -> Option<(usize, bool)> {
        let pet = pet_at(refs, i);
        let nearest = |a: &usize, b: &usize| {
            let far = |j: usize| (pet_at(refs, j).pos.x - pet.pos.x).abs();
            far(*a).total_cmp(&far(*b)).then_with(|| a.cmp(b))
        };
        let top = self
            .towers
            .iter()
            .flatten()
            .filter(|g| g.open() && g.len < CAP)
            .filter_map(|g| {
                let top = find(refs, n, g.ids[g.len - 1])?;
                let at = pet_at(refs, top).pos;
                (top != i && over_head(pet, at, g.scales[g.len - 1], above)).then_some(top)
            })
            .min_by(nearest);
        if let Some(top) = top {
            return Some((top, true));
        }
        self.free_tower()?;
        (0..n)
            .filter(|&j| j != i)
            .filter(|&j| {
                let friend = pet_at(refs, j);
                friend.can_carry(world) && over_head(pet, friend.pos, size(friend), above)
            })
            .min_by(nearest)
            .map(|j| (j, false))
    }

    /// Pets in the user's hand and pets just let go. Runs at every step.
    pub(super) fn advance_hands(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        for p in refs[..n].iter_mut().flatten() {
            p.stacked = false;
            p.awaits = None;
            // Until it is on its feet again: it may roll on over the floor.
            p.from_tower &= !p.dragging
                && !p.tossed
                && matches!(
                    p.state,
                    State::Jump | State::Fall | State::Thrown | State::Land | State::Dizzy
                );
        }
        let stacks = self
            .towers
            .map(|g| g.map(|g| (g.stack_x, 150.0 * g.scales[0])));
        for p in refs[..n].iter_mut().flatten() {
            let near = stacks
                .iter()
                .flatten()
                .any(|(x, far)| (p.pos.x - x).abs() < *far);
            p.taken &= p.dragging && near;
        }
        for i in 0..n {
            let pet = pet_at(refs, i);
            let (id, at) = (pet.id, pet.pos);
            if pet.skin != Skin::Claude {
                continue;
            }
            if pet.dragging {
                // Whoever is below stands still and looks up, so that the user
                // does not miss.
                if let Some((j, _)) = self.head_below(refs, n, i, 2.0 * ABOVE, world) {
                    let below = pet_at(refs, j);
                    let head = Vec2::new(below.pos.x, below.pos.y - STOREY * size(below));
                    refs[j].as_deref_mut().unwrap().await_friend(id, at);
                    refs[i].as_deref_mut().unwrap().stretches_to(head);
                }
            } else if pet.set_down && !pet.is_airborne() && !pet.socially_supported(world) {
                // On something that is no place for games: a button, an icon.
                refs[i].as_deref_mut().unwrap().set_down = false;
            } else if pet.set_down {
                if pet.social.is_some() || pet.socially_supported(world) {
                    refs[i].as_deref_mut().unwrap().set_down = false;
                    if !self.visit_scene(refs, n, i, world) {
                        self.guest = Some((id, self.age));
                    }
                } else if let Some((j, more)) = self.head_below(refs, n, i, ABOVE, world) {
                    refs[i].as_deref_mut().unwrap().set_down = false;
                    if !more {
                        self.free_catcher(refs, n, world);
                    }
                    self.put_on(refs, n, i, j, more, world);
                }
            }
        }
        self.receive_guest(refs, n, world);
    }

    /// A friend may need a moment before it can greet the newcomer.
    fn receive_guest(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize, world: &World) {
        let Some((id, since)) = self.guest else {
            return;
        };
        let waits = self.age - since < WELCOME;
        let here = find(refs, n, id).filter(|&i| {
            let p = pet_at(refs, i);
            !p.dragging && p.social.is_none()
        });
        let Some(i) = here.filter(|_| waits) else {
            self.guest = None;
            return;
        };
        if self.welcome(refs, n, i, world) {
            self.guest = None;
        }
    }

    /// Pet `i` onto the head of `j`.
    pub(super) fn put_on(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        i: usize,
        j: usize,
        more: bool,
        world: &World,
    ) {
        let (new, below) = (pet_at(refs, i), pet_at(refs, j));
        let (id, scale, pos) = (new.id, size(new), new.pos);
        let beside = (pos.x - below.pos.x) / scale;
        let its_own = |g: &Option<TowerGroup>| g.is_some_and(|g| g.ids[g.len - 1] == below.id);
        let known = self.towers.iter().position(its_own).filter(|_| more);
        let Some(slot) = known.or_else(|| self.free_tower()) else {
            return;
        };
        let mut g = self.towers[slot].unwrap_or_else(|| TowerGroup::on(below, world));
        let k = g.len;
        g.ids[k] = id;
        g.scales[k] = scale;
        g.len += 1;
        let area = world.area_at(Vec2::new(g.stack_x, g.support.y));
        if g.height(k) - STOREY * scale - 8.0 < area.y {
            refs[j]
                .as_deref_mut()
                .unwrap()
                .speak(SpeechEvent::TowerLowCeiling, 2.5);
            return;
        }
        let crooked = (0.6 * (beside.abs() - STRAIGHT)).clamp(0.0, CROOKED);
        g.askew[k] = crooked * scale * beside.signum();
        let place = g.place(k);
        g.away[k] = Vec2::new(pos.x - place.x, pos.y - place.y);
        g.speed[k] = 0.0;
        g.by_hand = true;
        g.phase = TowerPhase::Holding;
        g.next_upper = g.len;
        g.patience = PATIENCE + TURN * slot as f64;
        g.active_id = 0;
        g.tallest = g.tallest.max(k);
        g.wait(k);
        if !more {
            let base = refs[j].as_deref_mut().unwrap();
            let asleep = base.state == State::Sleep;
            base.join_tower(SocialRole::Initiator, id);
            g.quiet = asleep;
            let way = pet_at(refs, j).rig_choose(SocialKind::Tower, &[], 0.0);
            refs[j]
                .as_deref_mut()
                .unwrap()
                .rig_play(SocialKind::Tower, way, false);
            g.way = way;
            self.stats.started += 1;
            self.last_kind = Some(SocialKind::Tower);
        }
        let pet = refs[i].as_deref_mut().unwrap();
        pet.join_tower(SocialRole::Partner, g.ids[k - 1]);
        pet.rig_play(SocialKind::Tower, g.way, false);
        if g.quiet {
            pet.speak(SpeechEvent::SatOn, 2.4);
        }
        pet.social_motion = Some(SocialMotion::Perch {
            target: pos,
            owner_id: g.ids[k - 1],
        });
        g.link(refs, n);
        self.towers[slot] = Some(g);
        // The user is at it: the other towers wait for what comes next.
        for other in self.towers.iter_mut().flatten() {
            if other.by_hand && other.open() {
                other.elapsed = 0.0;
            }
        }
    }

    /// One step of a tower by hand, until it comes down on its own.
    pub(super) fn advance_by_hand(
        &mut self,
        mut g: TowerGroup,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        dt: f64,
    ) -> Option<TowerGroup> {
        let belongs = |refs: &[Option<&mut Pet>; CAP], k: usize| {
            find(refs, n, g.ids[k]).is_some_and(|i| {
                let p = pet_at(refs, i);
                let member = p.social.is_some_and(|s| {
                    s.kind == SocialKind::Tower && (s.role == SocialRole::Initiator) == (k == 0)
                });
                let there = if k == 0 {
                    p.socially_supported(world) && support_rect_matches(p, g.support, world)
                } else {
                    matches!(p.social_motion, Some(SocialMotion::Perch { .. }))
                };
                member && there && p.state == State::Social && !p.dragging && !p.chase
            })
        };
        if !belongs(refs, 0) {
            self.finish_tower(g, refs, n, world, false);
            return None;
        }
        let gone: [bool; CAP] = std::array::from_fn(|k| k > 0 && k < g.len && !belongs(refs, k));
        for k in (1..g.len).rev().filter(|&k| gone[k]) {
            if let Some(i) = find(refs, n, g.ids[k]) {
                let p = refs[i].as_deref_mut().unwrap();
                p.taken = p.dragging;
                p.leave_tower(g.direction);
            }
            g.take_out(k);
        }
        if g.len == 1 {
            if let Some(i) = find(refs, n, g.ids[0]) {
                let base = refs[i].as_deref_mut().unwrap();
                base.social = None;
                base.social_motion = None;
                base.set_social_end(world);
                base.rig_after(crate::rig::After::Relief);
            }
            self.stats.completed += 1;
            return None;
        }
        for k in 0..g.len {
            if let Some(i) = find(refs, n, g.ids[k]) {
                // The size is one setting for all and may change meanwhile.
                g.scales[k] = size(pet_at(refs, i));
                refs[i].as_deref_mut().unwrap().stacked = true;
            }
        }
        let top = g.len - 1;
        let area = world.area_at(Vec2::new(g.stack_x, g.support.y));
        if g.height(top) - STOREY * g.scales[top] - 8.0 < area.y {
            g.link(refs, n);
            self.finish_tower(g, refs, n, world, false);
            return None;
        }
        let mut landed = false;
        for k in 1..g.len {
            landed |= g.settle(k, dt);
            let place = g.place(k);
            let sway = g.sway(k);
            let Some(i) = find(refs, n, g.ids[k]) else {
                continue;
            };
            let p = refs[i].as_deref_mut().unwrap();
            let target = Vec2::new(place.x + g.away[k].x + sway, place.y + g.away[k].y);
            p.pos = target;
            p.social_motion = Some(SocialMotion::Perch {
                target,
                owner_id: g.ids[k - 1],
            });
        }
        g.link(refs, n);
        g.elapsed += dt;
        if landed && g.settled() && g.lean().abs() <= BALANCE {
            self.comment(&mut g, refs, n);
        }
        if g.settled() {
            let lean = g.lean();
            if lean.abs() <= BALANCE {
                g.falls = None;
            } else if g.falls.is_none() {
                g.falls = Some(g.formation_time + TEETERS);
                g.direction = lean.signum();
                if let Some(i) = find(refs, n, g.ids[g.len - 1]) {
                    let top = refs[i].as_deref_mut().unwrap();
                    top.hush();
                    top.speak(SpeechEvent::TowerFalls, 2.0);
                }
            }
        }
        if g.falls.is_some_and(|at| g.formation_time >= at) {
            self.finish_tower(g, refs, n, world, false);
            return None;
        }
        if g.settled() && g.elapsed >= g.patience && g.ends.is_none() && g.falls.is_none() {
            g.ends = Some(g.formation_time + FAREWELL);
            if let Some(i) = find(refs, n, g.ids[g.len - 1]) {
                refs[i]
                    .as_deref_mut()
                    .unwrap()
                    .speak(SpeechEvent::TowerTired, 2.2);
            }
        }
        if g.ends.is_some_and(|at| g.formation_time >= at) {
            self.clear_floor(&mut g);
            g.phase = TowerPhase::Dismounting;
            g.dismounting = g.len - 1;
            self.launch_tower_top(g, refs, n);
            g.dismounting -= 1;
        }
        g.show(refs, n);
        Some(g)
    }

    /// Before they jump down: the floor up to the next towers there, and the
    /// side with more of it first.
    pub(super) fn clear_floor(&self, g: &mut TowerGroup) {
        let (mut left, mut right) = (g.support.x, g.support.right());
        for other in self.towers.iter().flatten() {
            if (other.support.y - g.support.y).abs() > 3.0 {
                continue;
            }
            let wide = 38.0
                * other.scales[..other.len]
                    .iter()
                    .copied()
                    .fold(0.5, f64::max);
            if other.stack_x > g.stack_x {
                right = right.min(other.stack_x - wide);
            } else {
                left = left.max(other.stack_x + wide);
            }
        }
        g.floor = (left, right);
        g.direction = if g.stack_x - left >= right - g.stack_x {
            -1.0
        } else {
            1.0
        };
    }

    /// What they say when one more stands. The one on top does: the words of
    /// the others would be behind whoever stands on their head.
    fn comment(&self, g: &mut TowerGroup, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        let all = n >= 3 && g.len == n;
        let grew = g.len > g.tallest;
        g.tallest = g.tallest.max(g.len);
        if all && grew {
            for &id in &g.ids[..g.len] {
                if let Some(i) = find(refs, n, id) {
                    refs[i].as_deref_mut().unwrap().hearts = 1.5;
                }
            }
        }
        let event = if std::mem::take(&mut g.quiet) || !grew {
            return;
        } else if all {
            SpeechEvent::TowerAll
        } else if g.len >= 3 {
            SpeechEvent::TowerHigh
        } else {
            SpeechEvent::TowerTop
        };
        for (k, &id) in g.ids[..g.len].iter().enumerate() {
            if let Some(i) = find(refs, n, id) {
                let p = refs[i].as_deref_mut().unwrap();
                p.hush();
                if k + 1 == g.len {
                    p.speak(event, 2.0);
                }
            }
        }
    }

    /// Put down on the floor next to a friend who has nothing to do.
    fn welcome(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        i: usize,
        world: &World,
    ) -> bool {
        let pet = pet_at(refs, i);
        if pet.aside.is_some() {
            // The two go away from the edge of the screen first.
            return false;
        }
        let calm = matches!(pet.state, State::Idle | State::Land | State::Walk);
        if self.frequency == 0 || !pet.auto_reactions || !calm || !available_on_support(pet, world)
        {
            return false;
        }
        let near = (0..n)
            .filter(|&j| j != i && tower_eligible(refs, j, world, self, false))
            .filter(|&j| near_on_support(pet, pet_at(refs, j), world))
            .map(|j| (pair_distance(pet, pet_at(refs, j)), j))
            .filter(|&(far, j)| far <= BESIDE * pair_scale(pet, pet_at(refs, j)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let Some((_, j)) = near else {
            return false;
        };
        // It has only just touched the floor: over with the landing.
        let before = [i, j].map(|i| pet_at(refs, i).state);
        for i in [i, j] {
            refs[i].as_deref_mut().unwrap().state = State::Idle;
        }
        let started = [SocialKind::HighFive, SocialKind::Greeting]
            .into_iter()
            .any(|kind| self.start(i, j, kind, refs, world));
        if !started && pet_at(refs, i).aside.is_some() {
            // They wait for the greeting until they are there.
            self.guest = Some((pet_at(refs, i).id, self.age + WELCOME));
        } else if !started {
            for (i, state) in [i, j].into_iter().zip(before) {
                refs[i].as_deref_mut().unwrap().state = state;
            }
        }
        started
    }
}

impl TowerGroup {
    /// The beginning of a tower on this pet.
    fn on(base: &Pet, world: &World) -> Self {
        let support = support_rect(base, world);
        let stack_x = base.pos.x;
        let mut g = Self {
            ids: [0; CAP],
            len: 1,
            support,
            stack_x,
            next_upper: 1,
            phase: TowerPhase::Holding,
            elapsed: 0.0,
            formation_time: 0.0,
            dismounting: 1,
            direction: if stack_x - support.x >= support.right() - stack_x {
                -1.0
            } else {
                1.0
            },
            floor: (support.x, support.right()),
            clear_wait: 0.0,
            active_id: 0,
            active_target: Vec2::default(),
            active_vx: 0.0,
            horizontal_started: false,
            scales: [1.0; CAP],
            landed: [f64::INFINITY; CAP],
            left: [f64::INFINITY; CAP],
            due: [f64::INFINITY; CAP],
            by_hand: true,
            away: [Vec2::default(); CAP],
            speed: [0.0; CAP],
            ends: None,
            tallest: 1,
            quiet: false,
            way: 0,
            askew: [0.0; CAP],
            falls: None,
            patience: PATIENCE,
            rival: None,
            measured: 0,
            struck: None,
        };
        g.ids[0] = base.id;
        g.scales[0] = size(base);
        g
    }

    /// Whether a pet can be put on top: also on a tower that the pets have
    /// built themselves, as long as it stands.
    pub(super) fn open(&self) -> bool {
        self.phase == TowerPhase::Holding && self.ends.is_none()
    }

    /// Where the feet of level `k` belong.
    pub(super) fn place(&self, k: usize) -> Vec2 {
        let beside: f64 = self.askew[1..=k].iter().sum();
        Vec2::new(self.stack_x + beside, self.height(k))
    }

    /// How far the weight on the worst head is beside its middle, at 100%.
    fn lean(&self) -> f64 {
        let mut worst = 0.0_f64;
        for k in 0..self.len - 1 {
            let (mut weight, mut turn) = (0.0, 0.0);
            for above in k + 1..self.len {
                let mass = self.scales[above] * self.scales[above];
                weight += mass;
                turn += mass * (self.place(above).x - self.place(k).x);
            }
            let lean = turn / weight / self.scales[k];
            if lean.abs() > worst.abs() {
                worst = lean;
            }
        }
        worst
    }

    /// It rocks before it falls, the higher the more.
    fn sway(&self, k: usize) -> f64 {
        let Some(at) = self.falls else { return 0.0 };
        let since = TEETERS - (at - self.formation_time);
        let far = 2.5 * k as f64 * self.scales[k] * (since / TEETERS).clamp(0.0, 1.0);
        far * (since * 11.0).sin()
    }

    /// Level `k` is on its way to its place.
    fn wait(&mut self, k: usize) {
        let above = (-self.away[k].y).max(0.0);
        self.landed[k] = f64::INFINITY;
        self.left[k] = f64::INFINITY;
        self.due[k] = self.formation_time + (2.0 * above / GRAVITY).sqrt();
        self.elapsed = 0.0;
    }

    /// Everybody above `k` comes down to where the one below was.
    fn take_out(&mut self, k: usize) {
        let was: [Vec2; CAP] = std::array::from_fn(|i| {
            if i < self.len {
                let (place, away) = (self.place(i), self.away[i]);
                Vec2::new(place.x + away.x, place.y + away.y)
            } else {
                Vec2::default()
            }
        });
        for list in [
            &mut self.landed,
            &mut self.left,
            &mut self.due,
            &mut self.scales,
            &mut self.askew,
        ] {
            list[k..].rotate_left(1);
        }
        self.speed[k..].rotate_left(1);
        self.ids[k..].rotate_left(1);
        self.len -= 1;
        self.next_upper = self.len;
        for i in k..self.len {
            let from = was[i + 1];
            let place = self.place(i);
            self.away[i] = Vec2::new(from.x - place.x, from.y - place.y);
            self.wait(i);
        }
        self.elapsed = 0.0;
        self.falls = None;
        self.ends = None;
        self.patience = PATIENCE;
        self.tallest = self.len.max(1);
    }

    /// Lead level `k` to its place. True when it has just arrived.
    fn settle(&mut self, k: usize, dt: f64) -> bool {
        let away = &mut self.away[k];
        away.x *= (-dt / STRAIGHTEN).exp();
        if away.x.abs() < 0.2 {
            away.x = 0.0;
        }
        if self.landed[k].is_finite() {
            // The sizes may have changed under it.
            away.y = 0.0;
            return false;
        }
        if away.y > 0.0 {
            away.y *= (-dt / CLIMB).exp();
            if away.y < 0.5 {
                away.y = 0.0;
            }
        } else {
            self.speed[k] += GRAVITY * dt;
            away.y = (away.y + self.speed[k] * dt).min(0.0);
        }
        if away.y == 0.0 {
            self.speed[k] = 0.0;
            self.landed[k] = self.formation_time;
        }
        away.y == 0.0
    }

    pub(super) fn settled(&self) -> bool {
        self.landed[1..self.len].iter().all(|at| at.is_finite())
    }

    /// Everybody knows who is below.
    fn link(&self, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        for k in 0..self.len {
            let partner = self.ids[if k == 0 { 1 } else { k - 1 }];
            if let Some(i) = find(refs, n, self.ids[k]) {
                if let Some(s) = refs[i].as_deref_mut().unwrap().social.as_mut() {
                    s.partner_id = partner;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enlarged_hand_tower_comes_down_before_it_crosses_the_ceiling() {
        let world = World {
            work_areas: vec![Rect::new(0.0, 0.0, 1200.0, 201.0)],
            ..World::default()
        };
        let mut pets = [(1, 201.0), (2, 145.0), (3, 90.0)].map(|(id, y)| {
            let mut p = Pet::new(id, Skin::Claude, Vec2::new(600.0, y));
            p.state = State::Idle;
            p.display_scale = 1.0;
            p
        });
        let mut refs: [Option<&mut Pet>; CAP] = std::array::from_fn(|_| None);
        for (slot, pet) in refs.iter_mut().zip(&mut pets) {
            *slot = Some(pet);
        }
        let mut s = SocialCoordinator::new();
        s.put_on(&mut refs, 3, 1, 0, false, &world);
        s.put_on(&mut refs, 3, 2, 1, true, &world);
        s.update(0.01, &mut pets, &world);
        assert!(s.towers[0].unwrap().settled());
        assert_eq!(pets[2].pos.y, 90.0);
        for p in &mut pets {
            p.display_scale = 2.0;
        }
        s.update(0.01, &mut pets, &world);
        assert!(!s.has_tower());
        assert!(pets[2].pos.y >= 0.0);
        assert!(pets
            .iter()
            .all(|p| p.social.is_none() && p.social_motion.is_none()));
    }
}
