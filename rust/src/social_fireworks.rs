//! Fireworks: one pet counts down with cards, and then everybody who has
//! nothing better to do lights something. The user can ask for them at any
//! time, and the host does so ten seconds before the New Year.
use super::*;
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;

/// So long the show waits for somebody who can count.
const PATIENCE: f64 = 3.0;
/// The user does not want to wait for ten.
const FROM: f64 = 3.0;
/// They light theirs one after the other.
const NEXT: f64 = 0.45;
/// Whoever was busy may join for so long.
const LATE: f64 = 12.0;
/// If nobody has sparklers, the wish comes after the last rocket.
const WISH: f64 = 4.4;
const WAYS: u8 = 3;
const SPARKLERS: u8 = 1;

#[derive(Clone, Copy, Debug)]
pub(super) struct Show {
    /// Who was asked; it counts and comes first.
    leader: Option<u64>,
    begun: f64,
    /// When it goes off.
    zero: f64,
    counts: Option<u64>,
    new_year: bool,
    wished: bool,
    lit: [u64; CAP],
    len: usize,
    /// When the last one was lit.
    last: f64,
}

/// Whether this one can stop for it now.
fn ready(p: &Pet, leader: Option<u64>, world: &World) -> bool {
    if leader == Some(p.id) {
        // It was asked for this, whatever it had been told before.
        return available_on_support(p, world)
            && matches!(p.state, State::Idle | State::Walk | State::LookAround);
    }
    jury::free(p, world)
}

fn counting(p: &Pet) -> bool {
    p.state == State::Watch && matches!(p.watch, Some((_, Answer::Count(_))))
}

impl SocialCoordinator {
    /// The pets are out of sight: nobody sees it, and later it would be late.
    pub fn cancel_fireworks(&mut self) {
        self.fireworks = None;
    }

    /// Fireworks, please. The pet with this id shall count down from three.
    pub fn request_fireworks(&mut self, leader: u64) {
        self.light(Some(leader), FROM);
    }

    /// So many seconds are left of the year, ten at most. The host says so as
    /// long as they last.
    pub fn new_year(&mut self, left: f64) {
        match &mut self.fireworks {
            Some(show) if show.new_year => {
                // The simulation may have stood still for a moment.
                if (show.zero - self.age - left).abs() > 0.5 {
                    show.zero = self.age + left;
                }
            }
            _ => self.light(None, left),
        }
    }

    fn light(&mut self, leader: Option<u64>, left: f64) {
        let new_year = leader.is_none();
        // The New Year does not wait, and nothing else takes its place. Nor does
        // anybody begin to count while a friend does.
        let busy = |show: Show| show.new_year || show.counts.is_some() && self.age < show.zero;
        if !new_year && self.fireworks.is_some_and(busy) {
            return;
        }
        self.fireworks = Some(Show {
            leader,
            begun: self.age,
            // Whoever was asked may still be on its way down.
            zero: match leader {
                Some(_) => f64::INFINITY,
                None => self.age + left,
            },
            counts: None,
            new_year,
            wished: false,
            lit: [0; CAP],
            len: 0,
            last: f64::NEG_INFINITY,
        });
    }

    pub(super) fn advance_fireworks(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        // Cards for a show that is no more.
        let counts = self.fireworks.and_then(|show| show.counts);
        for p in refs[..n].iter_mut().flatten() {
            if counting(p) && counts != Some(p.id) {
                p.end_watch();
            }
        }
        let Some(mut show) = self.fireworks else {
            return;
        };
        let now = self.age;
        if now < show.zero {
            self.count_down(&mut show, refs, n, world);
            let gave_up = show.leader.is_some() && now - show.begun > PATIENCE;
            if show.counts.is_none() && gave_up {
                if let Some(i) = show.leader.and_then(|id| find(refs, n, id)) {
                    refs[i]
                        .as_deref_mut()
                        .unwrap()
                        .speak(SpeechEvent::SocialSelfBusy, 2.5);
                }
                self.fireworks = None;
                return;
            }
            self.fireworks = Some(show);
            return;
        }
        let since = now - show.zero;
        if since > LATE {
            self.fireworks = None;
            self.shows += 1;
            return;
        }
        let first = show.leader.or(show.counts);
        if now - show.last >= NEXT && show.len < CAP {
            let next = (0..n)
                .map(|i| pet_at(refs, i))
                .filter(|p| !show.lit[..show.len].contains(&p.id))
                .filter(|p| {
                    // The last card may still be up for a moment.
                    counting(p) || !self.plays(p.id) && ready(p, show.leader, world)
                })
                .min_by_key(|p| (first != Some(p.id), p.id))
                .map(|p| p.id);
            if let Some(i) = next.and_then(|id| find(refs, n, id)) {
                let way = ((self.shows + show.len as u64) % u64::from(WAYS)) as u8;
                let p = refs[i].as_deref_mut().unwrap();
                if counting(p) {
                    p.end_watch();
                }
                p.answer_by_itself(Answer::Firework(way));
                if way == SPARKLERS && !show.wished {
                    show.wished = true;
                    wish(p, show.new_year);
                }
                show.lit[show.len] = p.id;
                show.len += 1;
                show.last = now;
            }
        }
        if !show.wished && since >= WISH && show.len > 0 {
            show.wished = true;
            if let Some(i) = find(refs, n, show.lit[0]) {
                wish(refs[i].as_deref_mut().unwrap(), show.new_year);
            }
        }
        // The host may still count the last tenths of the old year.
        let over = !show.new_year || since > 1.0;
        if show.len >= n && show.wished && over {
            // The next time everybody has something else.
            self.fireworks = None;
            self.shows += 1;
            return;
        }
        self.fireworks = Some(show);
    }

    /// Somebody holds up the cards until it goes off. If the user takes that
    /// one away, a friend goes on at the right figure.
    fn count_down(
        &mut self,
        show: &mut Show,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        let counter = show.counts.and_then(|id| find(refs, n, id));
        if counter.is_some_and(|i| counting(pet_at(refs, i))) {
            return;
        }
        let waits = show.leader.is_some() && show.counts.is_none();
        let left = show.zero - self.age;
        let figure = left.round();
        if !waits && ((left - figure).abs() > 0.06 || figure < 1.0) {
            return;
        }
        let free = |p: &&Pet| !self.plays(p.id) && ready(p, show.leader, world);
        let next = (0..n)
            .map(|i| pet_at(refs, i))
            .filter(|p| !waits || show.leader == Some(p.id))
            .filter(free)
            .min_by_key(|p| p.id)
            .map(|p| p.id);
        let Some(i) = next.and_then(|id| find(refs, n, id)) else {
            return;
        };
        let figure = if waits {
            // It begins when the one who was asked is there.
            show.zero = self.age + FROM;
            FROM as u8
        } else {
            figure as u8
        };
        let p = refs[i].as_deref_mut().unwrap();
        p.hush();
        p.answer_by_itself(Answer::Count(figure));
        show.counts = Some(p.id);
    }
}

fn wish(p: &mut Pet, new_year: bool) {
    let event = if new_year {
        SpeechEvent::NewYear
    } else {
        SpeechEvent::Fireworks
    };
    p.speak(event, 2.8);
}
