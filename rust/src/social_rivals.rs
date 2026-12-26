//! Towers that stand side by side: whose is higher? And one that is knocked over
//! by a throw falls against the next one.
use super::*;
use crate::dialogue::SpeechEvent;
use crate::rig::{Rival, AGAIN, SHOW};

/// They see each other from so far, at 100 %.
const SEES: f64 = 1_100.0;
/// The one that has lost answers so much later.
const ANSWERS: f64 = 1.5;
/// A tower reaches so far beyond its height when it falls.
const FALLS_BEYOND: f64 = 110.0;
/// How soon the next one is hit, and how fast the fall goes on along the floor.
const HITS: f64 = 0.12;
const SPREADS: f64 = 800.0;

/// A line of one of them that is still to come.
pub(super) type Reply = (u64, SpeechEvent, f64);

impl TowerGroup {
    /// Everybody has stood for a while, and nobody shows off just now.
    fn at_leisure(&self) -> bool {
        let since =
            self.formation_time - self.landed[1..self.len].iter().fold(0.0, |a, b| b.max(a));
        self.by_hand
            && self.open()
            && self.falls.is_none()
            && self.settled()
            && self.struck.is_none()
            && since % AGAIN > 2.6
            && self
                .rival
                .is_none_or(|r| self.formation_time - r.at > SHOW + 0.2)
    }

    fn same_floor(&self, other: &Self) -> bool {
        (self.support.y - other.support.y).abs() <= 3.0
    }
}

impl SocialCoordinator {
    /// After every step: a tower that has grown measures itself with the next.
    pub(super) fn compare_towers(&mut self, refs: &mut [Option<&mut Pet>; CAP], n: usize) {
        if let Some((id, event, at)) = self.reply.filter(|reply| self.age >= reply.2) {
            self.reply = None;
            // Not if it has jumped off, and not long after.
            if self.in_tower(id) && self.age - at < 1.0 {
                if let Some(i) = find(refs, n, id) {
                    refs[i].as_deref_mut().unwrap().speak(event, 2.0);
                }
            }
        }
        for ix in 0..self.towers.len() {
            let Some(mine) = self.towers[ix].filter(|g| g.at_leisure() && g.measured != g.len)
            else {
                continue;
            };
            let far = |g: &TowerGroup| (g.stack_x - mine.stack_x).abs();
            let next = (0..self.towers.len())
                .filter(|&jx| jx != ix)
                .filter_map(|jx| Some((jx, self.towers[jx].filter(|g| g.at_leisure())?)))
                .filter(|(_, g)| g.same_floor(&mine) && far(g) <= SEES * mine.scales[0])
                .min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
            let Some((jx, other)) = next else { continue };
            let wins = mine.len.cmp(&other.len) as i32 as f64;
            let side = (other.stack_x - mine.stack_x).signum();
            for (ix, side, wins) in [(ix, side, wins), (jx, -side, -wins)] {
                let g = self.towers[ix].as_mut().unwrap();
                g.measured = g.len;
                g.rival = Some(Rival {
                    at: g.formation_time,
                    side,
                    wins,
                });
            }
            let tops = [mine, other].map(|g| g.ids[g.len - 1]);
            let (first, second) = if wins < 0.0 {
                (tops[1], tops[0])
            } else {
                (tops[0], tops[1])
            };
            let (says, answers) = if wins == 0.0 {
                (SpeechEvent::TowerEven, SpeechEvent::TowerEven)
            } else {
                (SpeechEvent::TowerWins, SpeechEvent::TowerLoses)
            };
            if let Some(i) = find(refs, n, first) {
                refs[i].as_deref_mut().unwrap().speak(says, 1.4);
            }
            self.reply = Some((second, answers, self.age + ANSWERS));
            return;
        }
    }

    /// This tower falls to the side it was hit from: whoever stands there gets
    /// it next. True if there is such a one.
    pub(super) fn pushes_next(&mut self, g: &TowerGroup, side: f64) -> bool {
        let height = g.support.y - g.height(g.len - 1);
        let reach = height + FALLS_BEYOND * g.scales[g.len - 1];
        let mut any = false;
        for next in self.towers.iter_mut().flatten() {
            let ahead = (next.stack_x - g.stack_x) * side;
            if next.same_floor(g) && ahead > 0.0 && ahead <= reach && next.struck.is_none() {
                next.struck = Some((next.formation_time + HITS + ahead / SPREADS, side));
                any = true;
            }
        }
        any
    }

    /// All of them to one side.
    pub(super) fn falls_over(
        &mut self,
        mut g: TowerGroup,
        side: f64,
        refs: &mut [Option<&mut Pet>; CAP],
        n: usize,
        world: &World,
    ) {
        g.direction = side;
        self.finish_tower(g, refs, n, world, false);
        for &id in &g.ids[1..g.len] {
            if let Some(i) = find(refs, n, id) {
                let p = refs[i].as_deref_mut().unwrap();
                if p.is_airborne() {
                    p.vel.x = p.vel.x.abs() * side;
                }
            }
        }
    }
}
