//! Friends who have nothing to do give marks for a throw of the user's: the
//! higher, the farther and the longer, the better.
use super::*;
use crate::activities::Answer;

/// Shorter hops are no sport.
const LEAST: f64 = 0.55;
/// Nobody sees farther than this.
const SIGHT: f64 = 900.0;
/// The cards go up one after the other.
const FIRST: f64 = 0.3;
const NEXT: f64 = 0.22;
const JUDGES: usize = 3;

/// A flight that began in the hand of the user, or the marks for it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Show {
    thrown: u64,
    from: Vec2,
    top: f64,
    since: f64,
    marks: Option<Marks>,
}

#[derive(Clone, Copy, Debug)]
struct Marks {
    /// Who shows what, in this order.
    cards: [Option<(u64, u8)>; JUDGES],
    shown: usize,
    at: f64,
}

/// 3 to 10 for a flight, in pixels of a pet at 100% and seconds.
fn mark(far: f64, high: f64, time: f64) -> f64 {
    let part = |v: f64, most: f64| (v / most).clamp(0.0, 1.0);
    3.0 + 3.0 * part(far, 900.0) + 2.0 * part(high, 700.0) + 2.0 * part(time - LEAST, 1.0)
}

pub(super) fn free(p: &Pet, world: &World) -> bool {
    available_on_support(p, world)
        && matches!(
            p.state,
            State::Idle | State::Walk | State::LookAround | State::Happy | State::Sit
        )
        && p.auto_reactions
        && !p.quiet_mode
        && p.aside.is_none()
        && !p.has_exploration_route()
        // What the user has told it to do comes first.
        && !p.has_orders()
        && p.behavior_manual_lock <= 0.0
        && !p.climbs_on_request()
}

impl SocialCoordinator {
    pub(super) fn advance_jury(
        &mut self,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        // The next throw does not wait until all have seen the last marks.
        if self.show.is_none_or(|show| show.marks.is_some()) {
            let thrown = refs[..n].iter().flatten().find_map(|p| {
                let (from, at) = p.thrown_from.filter(|_| p.tossed)?;
                Some(Show {
                    thrown: p.id,
                    from,
                    top: from.y.min(p.pos.y),
                    since: self.age - (p.time - at),
                    marks: None,
                })
            });
            self.show = thrown.or(self.show);
        }
        let Some(mut show) = self.show else { return };
        // Taken in hand again, or a friend has caught it.
        let Some(p) = find(refs, n, show.thrown)
            .map(|i| pet_at(refs, i))
            .filter(|p| !p.dragging && p.social.is_none())
        else {
            self.show = None;
            return;
        };
        let at = p.pos;
        if let Some(marks) = &mut show.marks {
            if self.age < marks.at + NEXT * marks.shown as f64 {
                return;
            }
            let card = marks.cards.get(marks.shown).copied().flatten();
            marks.shown += 1;
            self.show = card.map(|_| show);
            let Some((id, mark)) = card else { return };
            let busy = self.plays(id);
            if let Some(i) = find(refs, n, id).filter(|_| !busy) {
                let judge = refs[i].as_deref_mut().unwrap();
                if free(judge, world) {
                    judge.begin_watch(show.thrown, at, Some(Answer::Mark(mark)));
                }
            }
            return;
        }
        if p.is_airborne() {
            show.top = show.top.min(at.y);
            self.show = Some(show);
            return;
        }
        let time = self.age - show.since;
        if time < LEAST {
            self.show = None;
            return;
        }
        let size = p.display_scale.clamp(0.5, 3.0);
        let mark = mark(
            (at.x - show.from.x).abs() / size,
            (at.y - show.top) / size,
            time,
        );
        let mut judges: Vec<_> = (0..n)
            .map(|i| pet_at(refs, i))
            .filter(|q| q.id != show.thrown && !self.plays(q.id) && free(q, world))
            .map(|q| ((q.pos.x - at.x).hypot(q.pos.y - at.y), q.id))
            .filter(|(far, _)| *far <= SIGHT * size)
            .collect();
        judges.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut cards = [None; JUDGES];
        for (card, (_, id)) in cards.iter_mut().zip(judges) {
            // They never quite agree.
            let taste = [0.0, 1.0, -1.0, 0.0][(id.wrapping_add(self.jury) % 4) as usize];
            *card = Some((id, (mark + taste).round().clamp(3.0, 10.0) as u8));
        }
        self.jury += 1;
        show.marks = Some(Marks {
            cards,
            shown: 0,
            at: self.age + FIRST,
        });
        self.show = Some(show);
    }

    /// Whether this one is in a game, or on its way to one.
    pub(super) fn plays(&self, id: u64) -> bool {
        self.pairs
            .iter()
            .flatten()
            .any(|pair| pair.a == id || pair.b == id)
            || self
                .tower
                .is_some_and(|group| group.ids[..group.len].contains(&id))
            || self.approach.is_some_and(|a| a.a == id || a.b == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_throws_get_better_marks() {
        let short = mark(120.0, 150.0, 0.6);
        let good = mark(500.0, 400.0, 1.1);
        let best = mark(1500.0, 900.0, 2.0);
        assert!((3.0..5.0).contains(&short), "{short}");
        assert!((6.0..8.0).contains(&good), "{good}");
        assert_eq!(best, 10.0);
    }
}
