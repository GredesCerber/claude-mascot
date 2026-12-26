//! The living tower. Its members know the whole stack: who stands where, since
//! when, how large. Every one works out the poses of all below it, from the
//! ground up, and puts its soles on the head that this gives. So a knee that
//! gives way at the bottom moves the whole tower, in eight windows at once.
//!
//! Three ways to celebrate at the top: a wave of raised arms, a wobble that
//! nearly ends it, and a sneeze.
use super::super::paint::{life, Puff};
use super::*;
use crate::rig::TOES;
use crate::social::SocialMotion;
use std::f64::consts::PI;

/// The soles need so long to come down onto the head: no head gives way before.
const TOUCH: f64 = 0.04;

const CAP: usize = 8;
const OLA: usize = 0;
const WOBBLE: usize = 1;

pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Tower,
    pose: |cue| pose(cue, &stack(cue)),
    front,
    ..Duet::BARE
};

/// Rows of the canvas under the feet that a pet may use to stand lower than
/// the engine puts it.
const BELOW: f64 = 22.0;
/// A tower that stands for long celebrates again after so many seconds.
pub(crate) const AGAIN: f64 = 9.0;
/// So long two towers show each other whose is higher.
pub(crate) const SHOW: f64 = 3.4;
/// Height of a pet, as the engine stacks them.
const STOREY: f64 = 55.0;
/// How far the head moves with the shear of the body.
const SHEAR: f64 = 17.5;

/// Another tower in sight: since when on the clock of this one, on which side,
/// and whether this one is higher (1), as high (0) or lower (-1).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rival {
    pub at: f64,
    pub side: f64,
    pub wins: f64,
}

/// The whole tower, as the coordinator sees it. Times are on its clock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stack {
    pub level: usize,
    pub len: usize,
    pub scales: [f64; CAP],
    /// Which way everybody looks, 1 is to the right.
    pub sides: [f64; CAP],
    pub landed: [f64; CAP],
    pub left: [f64; CAP],
    /// When whoever is in the air is going to land.
    pub due: [f64; CAP],
    /// Built by the user: it stands for long, and until `ends`.
    pub by_hand: bool,
    pub ends: Option<f64>,
    pub rival: Option<Rival>,
}

impl Stack {
    pub const EMPTY: Self = Self {
        level: 0,
        len: 0,
        scales: [1.0; CAP],
        sides: [1.0; CAP],
        landed: [f64::INFINITY; CAP],
        left: [f64::INFINITY; CAP],
        due: [f64::INFINITY; CAP],
        by_hand: false,
        ends: None,
        rival: None,
    };

    /// When the last one stood on top.
    fn formed(&self) -> f64 {
        let landed = self.landed[1..self.len.max(2)].iter();
        landed.fold(0.0, |last, at| at.max(last))
    }

    /// How much of the weight of `k` is on the tower.
    fn there(&self, k: usize, t: f64) -> f64 {
        let since = |at: f64, long: f64| rise((t - at).max(-1.0), 0.0, long);
        since(self.landed[k] + TOUCH, 0.07) * (1.0 - since(self.left[k], 0.05))
    }

    /// How far `k` gives way under a heavy load, how much it stretches for a
    /// larger pet on its head, how far its arms have to reach beyond that, and
    /// what room is left for a jolt; all in its own pixels.
    ///
    /// All pets above follow a head that comes down, and the smallest of them
    /// has the least room in its picture for that.
    fn carry(&self, k: usize) -> (f64, f64, f64, f64) {
        let scales = &self.scales[..self.len];
        let room = BELOW * scales.iter().copied().fold(3.0, f64::min);
        let (mut left, mut own) = (room, (0.0, 0.0));
        for (i, two) in scales.windows(2).enumerate() {
            let gap = STOREY * (two[1] - two[0]).max(0.0);
            let stretch = (gap / two[0]).min(15.0);
            let rest = gap - stretch * two[0];
            let down = rest.min(0.8 * left);
            left -= down;
            if i == k {
                own = (stretch, (rest - down) / two[0]);
            }
        }
        let each = left / (self.len as f64 - 1.0).max(1.0) / self.scales[k];
        let share = (0.77 * each).min(6.5);
        (share, own.0, own.1, (each - 0.8 * share).clamp(0.0, 7.0))
    }

    /// Weight on the head of `k`, in pets of its own size.
    fn load(&self, k: usize, t: f64) -> f64 {
        (k + 1..self.len)
            .map(|above| self.there(above, t) * (self.scales[above] / self.scales[k]).powi(2))
            .sum()
    }
}

/// A pet that is only shown stands in a tower of two.
fn stack(cue: &Cue) -> Stack {
    cue.stack.unwrap_or(Stack {
        level: usize::from(!cue.lead),
        len: 2,
        landed: [0.0; CAP],
        due: [0.0; CAP],
        ..Stack::EMPTY
    })
}

/// How it feels to be hit from above: down, up past it, still.
fn shock(t: f64) -> f64 {
    sample(
        t,
        &[
            (0.0, 0.0, Both),
            (0.06, 1.0, Out),
            (0.20, -0.45, Both),
            (0.33, 0.18, Both),
            (0.45, 0.0, Both),
        ],
    )
}

/// What `k` does on its spot, as if its support were the ground.
fn act(cue: &Cue, s: &Stack, k: usize) -> Pose {
    let t = cue.t;
    let load = s.load(k, t);
    let top = load < 0.5;
    let (share, stretch, arms, _) = s.carry(k);
    let mut act = Act::at(
        t.max(1e-6),
        &Tracks {
            end: 1e6,
            ..Tracks::REST
        },
    );
    act.breath = 0.0;
    let phase = k as f64 * 0.9;
    act.sq += 0.012 * (t * 3.1 + phase).sin();
    let mut press = share * (1.0 - (-load / 1.2).exp());
    // Whoever lands sends a shock down through everybody below.
    for above in k + 1..s.len {
        let far = (above - k - 1) as f64;
        let late = t - s.landed[above] - TOUCH - 0.035 * far;
        if (0.0..0.5).contains(&late) {
            press += 0.75 * share * 0.72_f64.powf(far) * shock(late);
        }
        // And whoever leaves takes a weight off everybody's mind.
        let gone = t - s.left[above] - 0.03 * far;
        if (0.0..0.5).contains(&gone) {
            press -= 0.45 * share * 0.7_f64.powf(far) * (PI * gone / 0.5).sin();
        }
    }
    act.sq -= press / 110.0;
    act.crouch += 0.45 * press;
    // A larger pet stands higher than this one reaches: stretched, and then
    // with its arms.
    // It gets ready for that before the weight is there.
    let there = if k + 1 < s.len {
        let due = s.due[k + 1].min(s.landed[k + 1]);
        rise((t - due).max(-1.0), -0.42, -0.12)
            * (1.0 - rise((t - s.left[k + 1]).max(-1.0), 0.0, 0.12))
    } else {
        0.0
    };
    act.sq += there * stretch / 40.0;

    // Arms: the ones below hold on to the feet on their head.
    let bears = rise(load, 0.1, 0.9);
    for side in [0, 1] {
        act.up[side] += 16.0 * bears + arms * there;
        act.out[side] -= 1.0 * bears;
    }
    // Eyes: up to whoever comes, otherwise into the distance.
    let next = (1..s.len).find(|&i| t < s.landed[i]);
    let news = (1..s.len).any(|i| (TOUCH..0.35).contains(&(t - s.landed[i])));
    let formed = s.formed();
    let mut mood = Dot;
    if next.is_some_and(|i| i > k) {
        act.look.y -= 3.6;
        act.look.x += 1.5 * (t * 1.7 + phase).sin();
        if k == 0 && load < 0.1 {
            // Ready: knees bent, arms out.
            let k = hold(t, 0.05, 1e5, 0.25);
            act.crouch += 4.0 * k;
            act.spread += 5.0 * k;
            act.up[0] += 9.0 * k;
            act.up[1] += 9.0 * k;
        }
    }
    if load > 0.1 && news {
        mood = Squeeze;
    } else if load > 2.6 {
        // Heavy. It shows.
        act.shake += 0.7 * (t * 57.0 + phase).sin() * (load / 7.0).min(1.0);
        if (t * 0.8 + phase).sin() > 0.2 {
            mood = Squeeze;
        }
    }
    let own = t - s.landed[k];
    if k > 0 && (0.0..0.6).contains(&own) {
        act.sq -= 0.16 * shock(own - 0.03);
        act.look.y += 3.5 * (1.0 - rise(own, 0.3, 0.6));
        for side in [0, 1] {
            // Balance found with both arms.
            let w = (own * 24.0 + PI * side as f64).sin();
            act.up[side] += (1.0 - rise(own, 0.2, 0.6)) * (10.0 + 6.0 * w);
        }
    }
    let h = t - formed;
    // Down before the jump off: the top one after the show, the next ones as
    // soon as there is nobody on their head.
    if k > 0 {
        let load = if k + 1 == s.len {
            if s.by_hand {
                s.ends.map_or(0.0, |at| rise(t - at, -0.14, -0.02))
            } else {
                rise(h, 2.36, 2.48)
            }
        } else {
            rise((t - s.left[k + 1]).max(-1.0), 0.07, 0.2)
        };
        act.crouch += 5.0 * load;
        act.sq -= 0.15 * load;
        act.spread += 3.0 * load;
        for side in [0, 1] {
            act.up[side] -= (act.up[side] + 6.0) * load;
        }
    }
    // Each time in another way.
    let (h, way) = if s.by_hand && h > 0.0 {
        (h % AGAIN, (cue.way + (h / AGAIN) as usize) % 3)
    } else {
        (h, cue.way)
    };
    // What began while they looked at the other tower is left out.
    let began = t - h;
    let seen = s
        .rival
        .is_some_and(|r| (r.at - 0.1..r.at + SHOW).contains(&began));
    let shows = h > 0.0 && s.ends.is_none() && !seen;
    if shows {
        celebrate(&mut act, way, s, k, h, top, &mut mood);
    }
    if let Some(rival) = s.rival.filter(|r| (0.0..SHOW).contains(&(t - r.at))) {
        compare(&mut act, rival, s, k, t - rival.at, &mut mood);
    }
    act.mood = [mood; 2];
    let mut pose = act.pose();
    if shows && way > WOBBLE && k + 1 == s.len {
        pose.cheeks = hold(h, 1.6, 2.45, 0.2);
    }
    pose
}

use Mood::{Dot, Flat, Happy, Squeeze};

/// The show of a finished tower, `h` seconds after the last landing. It ends
/// after 2.4 s, when the first one jumps off.
fn celebrate(act: &mut Act, way: usize, s: &Stack, k: usize, h: f64, top: bool, mood: &mut Mood) {
    let (level, n) = (k as f64, s.len as f64);
    let peak = k + 1 == s.len;
    match way {
        OLA => {
            // From the ground up, down again, and everybody.
            let step = (0.55 / n).min(0.16);
            let up = 0.35 + step * level;
            let down = 0.95 + step * (n - level);
            let wave = hold(h, up, up + 0.34, 0.12)
                .max(hold(h, down, down + 0.3, 0.12))
                .max(hold(h, 1.72, 2.4, 0.12));
            for side in [0, 1] {
                act.up[side] += (HIGH + 1.0 - act.up[side]) * wave;
                act.out[side] += (4.0 - act.out[side]) * wave;
            }
            act.sq += 0.05 * wave;
            if wave > 0.4 || h > 1.6 && h < 2.4 {
                *mood = Happy;
            }
            if peak {
                hop(act, h, 1.78, 2.02, 12.0);
            }
        }
        WOBBLE => {
            let fear = hold(h, 0.2, 1.6, 0.25);
            act.open += 0.35 * fear;
            if fear > 0.3 {
                *mood = Dot;
            }
            for side in [0, 1] {
                // Paddling, the higher the wilder.
                let w = (h * 21.0 + PI * side as f64 + level).sin();
                let wild = if top { 1.0 } else { 0.35 };
                act.up[side] += fear * wild * (9.0 + 9.0 * w);
                act.out[side] += fear * 3.0 * wild;
            }
            act.look.x += 5.0 * fear * (h * 7.0 - 0.35 * level).sin();
            // All breathe out.
            let relief = hold(h, 1.72, 2.4, 0.2);
            act.sq -= 0.045 * relief * (s.carry(k).3 / 2.7).min(1.0);
            if relief > 0.3 {
                *mood = Happy;
            }
        }
        _ => {
            let sneeze = 0.98;
            if peak {
                // Ah... aah... aaah...
                let breath = sample(
                    h,
                    &[
                        (0.2, 0.0, Both),
                        (0.34, 0.45, Out),
                        (0.44, 0.3, Both),
                        (0.6, 0.75, Out),
                        (0.7, 0.6, Both),
                        (0.9, 1.0, Out),
                        (sneeze, -1.0, Ease::In),
                        (1.2, -0.4, Both),
                        (1.4, 0.0, Both),
                    ],
                );
                act.sq += 0.13 * breath;
                act.lean -= if breath > 0.0 { 0.15 } else { 0.26 } * breath;
                for side in [0, 1] {
                    act.up[side] += 9.0 * breath.max(0.0);
                }
                act.look.y -= 3.0 * breath.max(0.0);
                if (0.3..1.2).contains(&h) {
                    *mood = Squeeze;
                }
                // Was that me?
                let sorry = hold(h, 1.72, 2.36, 0.12);
                act.over[1] += 20.0 * sorry;
                under_the_eyes(act, 1);
                act.look.y += 3.5 * sorry;
                act.look.x += 4.0 * sorry * (h * 6.0).sin();
            } else {
                // The jolt runs down, and everybody jumps with it.
                let late = h - sneeze - 0.045 * (n - 2.0 - level);
                let jolt = s.carry(k).3 / 7.0;
                act.sq -= 0.07 * jolt * shock(late);
                act.crouch += 3.0 * jolt * shock(late).max(0.0);
                if (0.0..0.4).contains(&late) {
                    *mood = Squeeze;
                } else if h > 1.7 && h < 2.35 {
                    *mood = Flat;
                } else if h > 1.1 && h < 1.7 {
                    act.open += 0.35;
                }
                let blame = hold(h, 1.75, 2.35, 0.12);
                act.look.y -= 4.0 * blame;
                // Shaking their heads, one after the other.
                act.look.x += 4.5 * blame * (h * 13.0 - 1.1 * level).sin();
                if (0.1..sneeze).contains(&h) {
                    act.look.y -= 3.0 * rise(h, 0.1, 0.3);
                    act.open += 0.2;
                }
            }
        }
    }
}

/// All look at the other tower and the top one waves to it. Then the higher one
/// is proud and the lower one is not amused.
fn compare(act: &mut Act, rival: Rival, s: &Stack, k: usize, h: f64, mood: &mut Mood) {
    let ahead = rival.side * s.sides[k];
    act.look.x += 5.0 * ahead * hold(h, 0.0, SHOW, 0.25);
    let peak = k + 1 == s.len;
    if peak {
        wave(act, h, usize::from(ahead > 0.0), (0.25, 1.5), 1.1, HIGH);
        act.lean += 0.06 * ahead * hold(h, 0.1, 1.5, 0.2);
    }
    let after = hold(h, 1.6, SHOW, 0.18);
    if rival.wins < 0.0 {
        act.look.y += 3.0 * after;
        act.sq -= 0.05 * after * (s.carry(k).3 / 2.7).min(1.0);
        if after > 0.4 {
            *mood = Flat;
        }
    } else {
        if after > 0.4 {
            *mood = Happy;
        }
        if peak {
            for side in [0, 1] {
                act.up[side] += (HIGH - act.up[side]) * after;
                act.out[side] += (4.0 - act.out[side]) * after;
            }
            hop(act, h, 1.8, 2.04, 11.0);
            if rival.wins > 0.0 {
                hop(act, h, 2.3, 2.54, 11.0);
            }
        }
    }
}

/// How far the feet of `k` are off the axis of the tower, in desktop pixels.
/// A sway starts at the bottom and arrives at the top later and larger.
fn aside(cue: &Cue, s: &Stack, k: usize) -> f64 {
    let t = cue.t;
    let level = k as f64;
    // Nobody stands quite still on somebody's head.
    let calm = 0.55 * level * (t * 2.3 - 0.5 * level).sin();
    let mut x = calm * (4.0 / s.len as f64).min(1.0);
    for landed in &s.landed[1..s.len] {
        // Every landing comes from one side.
        let late = t - landed - 0.05 * level;
        if (0.0..1.2).contains(&late) {
            let ring = (-3.6 * late).exp() * (late * 11.0).sin();
            x += 1.3 * level.min(4.0) * ring;
        }
    }
    let h = t - s.formed();
    if cue.way > WOBBLE && h > 1.0 {
        // The recoil: for a moment it looks bad.
        let far = if s.len == 2 {
            8.0
        } else {
            (6.0 * level).min(20.0)
        };
        let size = sample(
            h,
            &[
                (1.0, 0.0, Both),
                (1.12, 1.0, Out),
                (1.3, 0.9, Both),
                (1.78, 0.0, Both),
            ],
        );
        let back = -s.sides[s.len - 1];
        x += back
            * size
            * far
            * (level / (s.len as f64 - 1.0).max(1.0))
            * ((h - 1.0) * 9.0 - 0.25 * level).sin();
    }
    if cue.way == WOBBLE && h > 0.0 {
        let far = 22.0 * (level / (s.len as f64 - 1.0).max(1.0)).powf(1.2);
        let size = sample(
            h,
            &[
                (0.15, 0.0, Both),
                (0.7, 0.45, Both),
                (1.25, 1.0, Both),
                (1.75, 0.0, Both),
            ],
        );
        let far = if s.len == 2 { 9.0 } else { far };
        x += size * far.min(9.0 * level) * (h * 8.2 - 0.32 * level).sin();
    }
    x
}

/// The pose of the cue's own pet: every one below it first.
fn pose(cue: &Cue, s: &Stack) -> Pose {
    if s.level > 0 && s.landed[s.level] > cue.t {
        return waiting(cue, s);
    }
    // The body below, its size and side, and where the engine has its feet.
    let mut below: Option<(Body, f64, f64)> = None;
    let mut engine = 0.0;
    let mut pose = Pose::NEUTRAL;
    for k in 0..=s.level.min(s.len - 1) {
        let (scale, side) = (s.scales[k], s.sides[k]);
        pose = act(cue, s, k);
        // It bends over to where the head has to be: half with the knees, half
        // with the shoulders.
        let bend = (aside(cue, s, k + 1) - aside(cue, s, k)) * side / scale;
        pose.x += 0.5 * bend;
        pose.skew += (0.5 * bend / SHEAR).clamp(-0.4, 0.4);
        if let Some((body, low, other)) = &below {
            let feet = engine;
            engine += STOREY * scale.max(*low);
            let slide = body.slide(body.top);
            // In desktop pixels from the axis, and from the ground.
            let centre = (f64::from(body.center + slide) - CX) * low * other;
            let head = |x: f64| {
                let column = CX + x * other / low - f64::from(slide);
                let top = body.top + body.tilt(column.floor() as i32);
                let high = feet + (GROUND - f64::from(top)) * low;
                ((high - engine) / scale).max(-BELOW)
            };
            let aside = centre * side / scale;
            for (toe, foot) in TOES.into_iter().zip(&mut pose.feet) {
                let x = centre + (toe + 2.5 + foot.x) * scale * side;
                foot.x += aside;
                foot.y += head(x);
            }
            pose.x += aside;
            pose.y += head(centre);
        }
        below = Some((Body::of(&pose), scale, side));
    }
    pose
}

/// Coming down on a head: it is lower than where the engine lands the pet, by
/// all that gave way below. The picture goes there on the way.
pub(super) fn overlay(p: &Pet, cue: &Cue, shown: &mut Pose) {
    let (Some(s), Some(SocialMotion::Leap { target, .. })) = (cue.stack, p.social_motion) else {
        return;
    };
    if p.vel.y <= 0.0 || s.level == 0 {
        return;
    }
    let left = (target.y - p.pos.y) / scale(p);
    let near = 1.0 - rise(left, 0.0, 60.0);
    let mut there = s;
    there.landed[s.level] = cue.t - 10.0;
    let lands = pose(cue, &there);
    // Standing it would have its soles here.
    let low = lands.feet.iter().fold(0.0_f64, |low, foot| low.min(foot.y));
    shown.y += low * near;
    for foot in &mut shown.feet {
        foot.y += low * near;
    }
}

/// Not its turn yet: follows the building from the ground.
fn waiting(cue: &Cue, s: &Stack) -> Pose {
    let t = cue.t;
    let tracks = Tracks {
        end: 1e6,
        ..Tracks::REST
    };
    let mut act = Act::at(t.max(1e-6), &tracks);
    act.breath = 0.0;
    act.sq += 0.012 * (t * 3.3 + s.level as f64).sin();
    let built = (1..s.len).filter(|&i| s.landed[i] <= t).count() as f64;
    act.look.x += 7.0 * rise(t, 0.05, 0.2);
    act.look.y -= (1.0 + 1.3 * built).min(4.0) * rise(t, 0.1, 0.4);
    // The next one warms up.
    if s.level as f64 == built + 1.0 {
        let last = s.landed[1..s.level].iter().fold(0.0_f64, |a, b| a.max(*b));
        // It goes when the one before it stands.
        let set = if s.level > 1 {
            rise((t - s.due[s.level - 1]).max(-1.0), -0.2, -0.05)
        } else {
            0.0
        };
        act.crouch += 6.0 * set;
        act.sq -= 0.17 * set;
        act.spread += 3.0 * set;
        let k = hold(t, last, last + 9.0, 0.2) * (1.0 - set);
        for side in [0, 1] {
            act.up[side] -= 8.0 * set;
        }
        act.crouch += 3.0 * k * (t * 9.0).sin().abs();
        act.up[0] += 5.0 * k * (t * 9.0).sin();
        act.up[1] -= 5.0 * k * (t * 9.0).sin();
    }
    for i in 1..s.level {
        let late = t - s.landed[i] - 0.08 - 0.05 * (s.level - i) as f64;
        if (0.0..0.6).contains(&late) {
            // One more!
            hop(&mut act, late, 0.05, 0.25, 7.0);
            let k = hold(late, 0.0, 0.55, 0.12);
            act.up[0] += 18.0 * k;
            act.up[1] += 18.0 * k;
            act.mood = [Happy; 2];
        }
    }
    act.pose()
}

fn front(stage: &mut Stage<'_, '_>, cue: &Cue) {
    let s = stack(cue);
    let (t, k) = (cue.t, s.level);
    if k > 0 && s.landed[k] > t {
        return;
    }
    let load = s.load(k, t);
    let head = Vec2::new(
        f64::from(stage.body.center + stage.body.slide(stage.body.top)),
        f64::from(stage.body.top),
    );
    let h = t - s.formed();
    let fear = cue.way == WOBBLE && (0.4..1.7).contains(&h);
    if load > 1.6 || fear {
        // Sweat flies off to both sides.
        let period = if fear { 0.5 } else { 1.1 };
        let shift = 0.37 * k as f64;
        let u = ((t + shift) % period) / 0.42;
        if u < 1.0 {
            let side = if ((t + shift) / period) as i64 % 2 == 0 {
                -1.0
            } else {
                1.0
            };
            let x = head.x + side * (33.0 + 11.0 * u) - 2.0;
            let y = head.y + 6.0 - 26.0 * u * (1.0 - u) + 12.0 * u * u;
            stage.brush.drop(x, y);
        }
    }
    if k + 1 != s.len || h < 0.0 {
        return;
    }
    match cue.way {
        OLA => five::spark(stage, head.x, head.y - 26.0, (h - 1.86) / 0.5, 8, 30.0),
        WOBBLE => {}
        _ => {
            let puff = Puff {
                r: 11.0,
                n: 6,
                rise: 4.0,
                colors: [0xD9E6EE, 0xBFD2DE, 0xEDF4F8],
                seed: 3,
            };
            for i in 0..2 {
                let u = (h - 1.0 - 0.05 * f64::from(i)) / 0.5;
                let far = 46.0 + 26.0 * u.clamp(0.0, 1.0) + 8.0 * f64::from(i);
                stage.brush.puff(head.x + far, head.y + 22.0, u, &puff);
            }
            if let Some(u) = life(h, 1.0, 0.45) {
                for i in 0..5 {
                    let a = 0.35 * (f64::from(i) - 2.0);
                    let r = 36.0 + 44.0 * u;
                    stage.brush.drop(
                        head.x + r * a.cos(),
                        head.y + 20.0 + r * a.sin() + 14.0 * u * u,
                    );
                }
            }
        }
    }
}
