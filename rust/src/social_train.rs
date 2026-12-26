//! A train of three or more: they line up behind the first one, hold on to
//! each other and ride along the floor. At the end they all turn round, and
//! the last one leads. Whoever is taken out by the user leaves no gap.
use super::*;

/// Desktop pixels a second at 100%.
const PACE: f64 = 112.0;
/// From the feet of one to those of the next, for two of the same size.
const GAP: f64 = 70.0;
/// So long they ride, and so long they may take to line up.
const RIDE: f64 = 13.0;
const LINE_UP: f64 = 6.0;
/// The whistle, before the wheels turn.
const WHISTLE: f64 = 0.7;
/// Two turns in less than this: there is no room to ride in.
const SHORTEST: f64 = 1.2;
/// It does not leave for less than this, at 100%.
const SHORTEST_WAY: f64 = 170.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Train {
    /// From the one that leads to the last one.
    ids: [u64; CAP],
    len: usize,
    direction: f64,
    /// Since when they stand in line. None: they are still coming.
    ready: Option<f64>,
    begun: f64,
    turned: f64,
    /// The user has asked for it.
    manual: bool,
}

fn size(p: &Pet) -> f64 {
    p.display_scale.clamp(0.5, 3.0)
}

fn apart(a: &Pet, b: &Pet) -> f64 {
    GAP * (size(a) + size(b)) / 2.0
}

fn rides(p: &Pet, world: &World) -> bool {
    p.social.is_some_and(|s| s.kind == SocialKind::Train)
        && !p.dragging
        && !p.chase
        && matches!(p.state, State::Run | State::Social)
        && p.socially_supported(world)
}

/// How far the one in front can go that way: to the end of its floor, to a
/// scene of a friend, or to somebody who does not ride along. Unless the user
/// has asked for the train, also to the place where he or she types.
fn end_of_the_line(
    refs: &[Option<&mut Pet>; CAP],
    n: usize,
    lead: &Pet,
    direction: f64,
    manual: bool,
    world: &World,
) -> f64 {
    let support = support_rect(lead, world);
    let half = 40.0 * size(lead);
    let mut free = if direction > 0.0 {
        support.right() - half - lead.pos.x
    } else {
        lead.pos.x - support.x - half
    };
    let typing = world
        .typing
        .filter(|zone| !manual && lead.sweeps_typing(world, Vec2::new(zone.x, lead.pos.y), 0.0));
    for stage in lead.stages.iter().flatten().chain(&typing) {
        let near = if direction > 0.0 {
            stage.x - lead.pos.x
        } else {
            lead.pos.x - stage.right()
        };
        if near > -half {
            free = free.min(near - half);
        }
    }
    for p in refs[..n].iter().flatten() {
        let away = (p.pos.x - lead.pos.x) * direction;
        let member = p.social.is_some_and(|s| s.kind == SocialKind::Train);
        if p.id != lead.id && !member && away > 0.0 && near_on_support(p, lead, world) {
            free = free.min(away - half - 44.0 * size(p));
        }
    }
    lead.pos.x + direction * free.max(0.0)
}

impl SocialCoordinator {
    pub(super) fn start_train(
        &mut self,
        target: Option<u64>,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        manual: bool,
    ) -> bool {
        if self.train.is_some() {
            return false;
        }
        let ready = |i: usize| {
            tower_eligible(refs, i, world, self, manual)
                && (manual || active_play_willing(pet_at(refs, i)))
        };
        let first = match target {
            Some(id) => find(refs, n, id).filter(|&i| ready(i)),
            None => (0..n)
                .filter(|&i| ready(i))
                .min_by_key(|&i| pet_at(refs, i).id),
        };
        let Some(first) = first else { return false };
        let mut line: Vec<_> = (0..n)
            .filter(|&i| i == first || ready(i))
            .filter(|&i| i == first || near_on_support(pet_at(refs, first), pet_at(refs, i), world))
            .map(|i| (pet_at(refs, i).pos.x, pet_at(refs, i).id, i))
            .collect();
        if line.len() < if manual { 2 } else { 3 } {
            return false;
        }
        line.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Nobody has to pass a friend: the outermost one leads, on the side
        // with more room.
        let support = support_rect(pet_at(refs, first), world);
        let room = [(0, -1.0), (line.len() - 1, 1.0)].map(|(k, side)| {
            let lead = pet_at(refs, line[k].2);
            (end_of_the_line(refs, n, lead, side, manual, world) - lead.pos.x).abs()
        });
        let direction = if room[1] >= room[0] { 1.0 } else { -1.0 };
        if direction > 0.0 {
            line.reverse();
        }
        let lead = pet_at(refs, line[0].2);
        if room[0].max(room[1]) < SHORTEST_WAY * size(lead) {
            if manual {
                self.refusal = Some(crate::dialogue::SpeechEvent::SocialNoRoom);
            }
            return false;
        }
        if !manual {
            let typing = [support.x, support.right()]
                .into_iter()
                .any(|x| lead.sweeps_typing(world, Vec2::new(x, lead.pos.y), 0.0));
            let willing = line.iter().all(|&(_, _, i)| {
                let p = pet_at(refs, i);
                active_play_willing(p) && p.stages == [None; 2]
            });
            if typing || !willing {
                return false;
            }
        }
        let mut train = Train {
            ids: [0; CAP],
            len: line.len(),
            direction,
            ready: None,
            begun: self.age,
            turned: self.age,
            manual,
        };
        for (id, &(_, one, _)) in train.ids.iter_mut().zip(&line) {
            *id = one;
        }
        for &(_, id, i) in &line {
            let p = refs[i].as_deref_mut().unwrap();
            p.cancel_manual_climb();
            p.hush();
            p.social_motion = None;
            p.vel = Vec2::default();
            p.social = Some(SocialActivity {
                kind: SocialKind::Train,
                role: SocialRole::Partner,
                partner_id: id,
                elapsed: 0.0,
                partner_offset: Vec2::default(),
            });
            p.set_social_state(SocialKind::Train, SocialRole::Partner, RIDE, world);
            p.rig_play(SocialKind::Train, 0, false);
            cooldown(&mut self.cooldowns, id, 30.0);
        }
        self.train = Some(train);
        self.last_kind = Some(SocialKind::Train);
        self.stats.started += 1;
        true
    }

    pub(super) fn advance_train(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        let Some(mut train) = self.train else { return };
        // Whoever is gone leaves no gap.
        let before = train;
        train.len = 0;
        for &id in &before.ids[..before.len] {
            let there = find(refs, n, id).is_some_and(|i| rides(pet_at(refs, i), world));
            if there {
                train.ids[train.len] = id;
                train.len += 1;
            }
        }
        for &id in &before.ids[..before.len] {
            if !train.ids[..train.len].contains(&id) {
                self.leave_train(id, refs, n, world);
            }
        }
        let places: Vec<_> = train.ids[..train.len]
            .iter()
            .filter_map(|&id| find(refs, n, id))
            .collect();
        let together = places
            .windows(2)
            .all(|two| near_on_support(pet_at(refs, two[0]), pet_at(refs, two[1]), world));
        let late = train.ready.is_none() && self.age - train.begun > LINE_UP;
        let done = train.ready.is_some_and(|at| self.age - at > RIDE + WHISTLE);
        if train.len < 2 || !together || late || done {
            self.finish_train(before, refs, n, world, done);
            return;
        }
        let lead = pet_at(refs, places[0]);
        let mut end = end_of_the_line(refs, n, lead, train.direction, train.manual, world);
        let rolling = train.ready.is_some_and(|at| self.age - at > WHISTLE);
        let mut places = places;
        if rolling && (end - lead.pos.x) * train.direction < 14.0 {
            if self.age - train.turned < SHORTEST {
                self.finish_train(before, refs, n, world, true);
                return;
            }
            // Everybody turns round, and the last one is the first.
            train.turned = self.age;
            train.direction = -train.direction;
            train.ids[..train.len].reverse();
            places.reverse();
            let lead = pet_at(refs, places[0]);
            end = end_of_the_line(refs, n, lead, train.direction, train.manual, world);
        }
        let mut lined_up = true;
        for (k, &i) in places.iter().enumerate() {
            let p = pet_at(refs, i);
            let (x, pace) = (p.pos.x, PACE * size(pet_at(refs, places[0])).sqrt());
            let motion = if k == 0 {
                rolling.then_some(SocialMotion::Run {
                    target_x: end,
                    speed: pace,
                })
            } else {
                let ahead = pet_at(refs, places[k - 1]);
                let want = ahead.pos.x - train.direction * apart(ahead, p);
                let lag = (want - x) * train.direction;
                lined_up &= lag.abs() <= 9.0;
                if rolling {
                    // Always forward; the gap says how fast.
                    Some(SocialMotion::Run {
                        target_x: x + 200.0 * train.direction,
                        speed: (pace + 4.0 * lag).clamp(0.0, 250.0),
                    })
                } else {
                    (lag.abs() > 8.0).then_some(SocialMotion::Run {
                        target_x: want,
                        speed: 170.0,
                    })
                }
            };
            let elapsed = self.age - train.begun;
            let partner = train.ids[if k == 0 { 1 } else { k - 1 }];
            let p = refs[i].as_deref_mut().unwrap();
            p.social_motion = motion;
            if motion.is_none() {
                if p.state == State::Run {
                    p.state = State::Social;
                    p.state_time = 0.0;
                    p.vel = Vec2::default();
                }
                p.facing = train.direction;
            } else if rolling {
                p.facing = train.direction;
            }
            if let Some(s) = &mut p.social {
                s.role = if k == 0 {
                    SocialRole::Initiator
                } else {
                    SocialRole::Partner
                };
                s.partner_id = partner;
                s.elapsed = elapsed;
            }
        }
        if train.ready.is_none() && lined_up {
            train.ready = Some(self.age);
            // The first turn may come at once.
            train.turned = self.age - SHORTEST;
            refs[places[0]]
                .as_deref_mut()
                .unwrap()
                .speak(crate::dialogue::SpeechEvent::Train, 2.4);
        }
        self.train = Some(train);
    }

    fn leave_train(
        &self,
        id: u64,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) -> bool {
        let Some(p) = find(refs, n, id)
            .and_then(|i| refs[i].as_deref_mut())
            .filter(|p| p.social.is_some_and(|s| s.kind == SocialKind::Train))
        else {
            return false;
        };
        p.social = None;
        p.social_motion = None;
        if matches!(p.state, State::Social | State::Run) {
            p.vel = Vec2::default();
            p.set_social_end(world);
        }
        true
    }

    pub(super) fn finish_train(
        &mut self,
        train: Train,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
        completed: bool,
    ) {
        self.train = None;
        for &id in &train.ids[..train.len] {
            if !self.leave_train(id, refs, n, world) || !completed {
                continue;
            }
            let p = find(refs, n, id)
                .and_then(|i| refs[i].as_deref_mut())
                .unwrap();
            p.satisfaction = (p.satisfaction + 2.0).min(100.0);
            if p.state == State::Idle {
                p.rig_after(crate::rig::After::Laugh);
            }
        }
        if completed {
            self.stats.completed += 1;
        } else {
            self.stats.cancelled += 1;
        }
    }
}
