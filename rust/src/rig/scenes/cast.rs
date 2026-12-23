//! The acting of a scene: a table of tracks, turned into a `Pose`.
//!
//! A track left out stays at rest. Everything is written the way an animator
//! thinks (lift, crouch, stance, mood); `Act::pose` knows how the rig says it.
use crate::rig::draw::{hand, px, Body};
use crate::rig::keys::{bump, sample, Key};
use crate::rig::{Eye, Pose};
use crate::Vec2;
use std::f64::consts::{PI, TAU};

pub(super) type Track = &'static [Key];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mood {
    Dot,
    Happy,
    Squeeze,
    Angry,
    Flat,
    Sad,
}

/// Pairs are the back and the front side, as in `Pose`. Pixels at 100%.
#[derive(Clone, Copy)]
pub(super) struct Tracks {
    /// Duration of the scene.
    pub end: f64,
    /// Place of the whole pet, feet included. A quick change needs a hop.
    pub x: Track,
    pub sq: Track,
    pub lean: Track,
    /// Hips lowered without squashing the body.
    pub crouch: Track,
    /// Stance width: how far the outer feet go out.
    pub spread: Track,
    /// How much the legs fold in the air.
    pub tuck: Track,
    /// Every foot on its own, up.
    pub feet: [Track; 4],
    /// Hands: outwards, up, laid over the body, arm length factor.
    pub out: [Track; 2],
    pub up: [Track; 2],
    pub over: [Track; 2],
    pub arm: [Track; 2],
    pub look: [Track; 2],
    pub open: Track,
    pub lids: [Track; 2],
    pub mood: &'static [(f64, Mood, Mood)],
    /// Moments of a blink.
    pub blinks: &'static [f64],
    /// Up to 1 it climbs, from 1 to 2 it runs off.
    pub soot: Track,
    /// Share of the breathing: 0 is a held breath.
    pub breath: Track,
}

impl Tracks {
    pub const REST: Self = Self {
        end: 0.0,
        x: &[],
        sq: &[],
        lean: &[],
        crouch: &[],
        spread: &[],
        tuck: &[],
        feet: [&[]; 4],
        out: [&[]; 2],
        up: [&[]; 2],
        over: [&[]; 2],
        arm: [&[]; 2],
        look: [&[]; 2],
        open: &[],
        lids: [&[]; 2],
        mood: &[],
        blinks: &[],
        soot: &[],
        breath: &[],
    };
}

/// The channels at one moment. A scene may add to them before `pose`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Act {
    t: f64,
    end: f64,
    /// The track of `x`: a walk has to know where it leads.
    way: Track,
    pub x: f64,
    /// Trembling of the body over planted feet.
    pub shake: f64,
    /// Height of a hop.
    pub lift: f64,
    pub sq: f64,
    pub lean: f64,
    pub crouch: f64,
    pub spread: f64,
    pub tuck: f64,
    pub feet: [f64; 4],
    /// How much of a walk the body shows, 0 to 1.
    gait: f64,
    /// Walking feet, away from where they stand under the body.
    pub walk: [Vec2; 4],
    /// How high a walking foot goes.
    pub step: f64,
    pub out: [f64; 2],
    pub up: [f64; 2],
    pub over: [f64; 2],
    pub arm: [f64; 2],
    pub look: Vec2,
    pub open: f64,
    pub lids: [f64; 2],
    pub mood: [Mood; 2],
    pub soot: f64,
    pub breath: f64,
    pub hidden: bool,
    /// Turned away: no face.
    pub back: bool,
    /// Width of the body: 1.5 after a whole pie.
    pub fat: f64,
}

/// How far the body gets while one pair of legs swings, about.
const PACE: f64 = 8.0;
/// Swings a second at most: more cannot be seen.
const QUICK: f64 = 15.0;
/// The part of a swing between the two feet of a pair.
const TRAIL: f64 = 0.12;

impl Act {
    pub fn at(t: f64, tracks: &Tracks) -> Self {
        let get = |track: Track, rest: f64| {
            if track.is_empty() {
                rest
            } else {
                sample(t, track)
            }
        };
        let pair = |tracks: [Track; 2], rest: f64| tracks.map(|track| get(track, rest));
        let mood = tracks.mood.iter().rev().find(|(from, ..)| t >= *from);
        let blink = tracks
            .blinks
            .iter()
            .fold(0.0, |b: f64, at| b.max(1.0 - (t - at).abs() / 0.08));
        Self {
            t,
            end: tracks.end,
            way: tracks.x,
            x: get(tracks.x, 0.0),
            shake: 0.0,
            lift: 0.0,
            sq: get(tracks.sq, 1.0),
            lean: get(tracks.lean, 0.0),
            crouch: get(tracks.crouch, 0.0),
            spread: get(tracks.spread, 0.0),
            tuck: get(tracks.tuck, 0.0),
            feet: tracks.feet.map(|track| get(track, 0.0)),
            gait: 0.0,
            walk: [Vec2::default(); 4],
            step: 7.0,
            out: pair(tracks.out, 0.0),
            up: pair(tracks.up, 0.0),
            over: pair(tracks.over, 0.0),
            arm: pair(tracks.arm, 1.0),
            look: Vec2::new(get(tracks.look[0], 0.0), get(tracks.look[1], 0.0)),
            open: get(tracks.open, 1.0) * (1.0 - blink),
            lids: pair(tracks.lids, 1.0),
            mood: mood.map_or([Mood::Dot; 2], |&(_, back, front)| [back, front]),
            soot: get(tracks.soot, 0.0),
            breath: get(tracks.breath, 1.0),
            hidden: false,
            back: false,
            fat: 1.0,
        }
    }

    /// Add hops: from, to, height.
    pub fn hop(&mut self, hops: &[(f64, f64, f64)]) {
        for &(from, to, height) in hops {
            self.lift += height * bump(self.t, from, to);
        }
    }

    /// A few small steps on the way that `x` goes between two moments.
    pub fn steps(&mut self, walks: &[(f64, f64)]) {
        for &(from, to) in walks {
            let (a, b) = (sample(from, self.way), sample(to, self.way));
            self.stride((from, to), (a, b));
        }
    }

    /// The same for a way that is not in the table: when, and from where to
    /// where. The pairs of legs take turns, so one of them always stands, and
    /// the two feet of a pair go together. A foot on the floor stays where it
    /// is, and at the end all four are where they belong.
    pub fn stride(&mut self, (from, to): (f64, f64), (a, b): (f64, f64)) {
        let way = b - a;
        if self.t <= from || self.t >= to || self.lift >= 2.0 || way.abs() < 0.5 {
            return;
        }
        self.gait = ((self.t - from).min(to - self.t) / 0.07).min(1.0);
        let swings = (way.abs() / PACE).min((to - from) * QUICK).round().max(2.0) as usize;
        self.tread(a, way, swings);
    }

    /// The same for a way that has been gone up to a share of it, there or
    /// back: `x` is on it already.
    pub fn nearer(&mut self, way: f64, share: f64) {
        self.gait = (4.0 * share * (1.0 - share)).max(self.gait);
        let swings = (way.abs() / PACE).round().clamp(2.0, 6.0) as usize;
        self.tread(self.x - way * share, way, swings);
    }

    fn tread(&mut self, a: f64, way: f64, swings: usize) {
        let gone = ((self.x - a) / way).clamp(0.0, 1.0) * swings as f64;
        for i in 0..4 {
            // The pair in front goes first, and in it the foot in front.
            let ahead = |second: bool| second == (way > 0.0);
            let first = usize::from(!ahead(i / 2 == 1));
            let late = if ahead(i % 2 == 1) { 0.0 } else { TRAIL };
            let (mut place, mut raised) = (0.0, 0.0);
            for k in (first..swings).step_by(2) {
                let v = ((gone - k as f64 - late) / (1.0 - TRAIL)).clamp(0.0, 1.0);
                let lands = if k + 2 < swings {
                    (k as f64 + 1.5) / swings as f64
                } else {
                    1.0
                };
                place += (lands - place) * v * v * (3.0 - 2.0 * v);
                raised += (PI * v).sin();
            }
            self.walk[i] = Vec2::new(a + way * place - self.x, self.step * raised);
        }
    }

    /// Close a hand on something at the height `y` of the canvas.
    pub fn grip(&mut self, side: usize, y: f64, reach: f64) {
        let pose = self.pose();
        let (_, top, _) = hand(&Body::of(&pose), &pose, side);
        self.up[side] += (f64::from(top) + 5.0 - y) * reach;
    }

    /// Put the palm of a side hand on a point: height and length of the arm
    /// follow. It reaches 24 px from the body and no further.
    pub fn touch(&mut self, side: usize, at: Vec2, reach: f64) {
        if reach <= 0.0 {
            return;
        }
        let body = Body::of(&self.pose());
        let away = if side == 0 {
            f64::from(body.left) - at.x
        } else {
            at.x - f64::from(body.right())
        };
        let width = (away + 5.0).clamp(6.0, 24.0);
        let out = (width - 10.0).clamp(-4.0, 6.0);
        self.out[side] += (out - self.out[side]) * reach;
        self.arm[side] += (width / (10.0 + out) - self.arm[side]) * reach;
        self.grip(side, at.y, reach);
    }

    pub fn pose(&self) -> Pose {
        if self.t <= 0.0 || self.t >= self.end {
            return Pose::NEUTRAL;
        }
        let breaths = (self.end / 1.9).round().max(1.0);
        let sq = self.sq + 0.022 * self.breath * (TAU * breaths * self.t / self.end).sin();
        let air = (self.lift / 5.0).clamp(0.0, 1.0);
        // The legs take part of every compression.
        let give = ((sq - 1.0).min(0.0) * 21.0).max(-10.0) - self.crouch;
        let mut pose = Pose {
            // The feet hold while the weight goes over them.
            x: self.x + self.shake + self.lean * 9.0,
            y: self.lift + give.max(-12.0) * (1.0 - air) - 3.0 * air,
            sq,
            lean: self.lean * (0.94 - 0.35 * self.gait),
            look: self.look,
            open: self.open,
            over: self.over,
            arm: self.arm,
            soot: self.soot,
            slim: (1.0 - self.fat) / 0.24,
            hidden: f64::from(self.hidden),
            back: f64::from(self.back),
            hands: std::array::from_fn(|i| Vec2::new(self.out[i], self.up[i])),
            eyes: std::array::from_fn(|i| {
                let is = |mood: Mood| f64::from(self.mood[i] == mood);
                Eye {
                    open: self.lids[i],
                    happy: is(Mood::Happy),
                    squeeze: is(Mood::Squeeze),
                    angry: is(Mood::Angry),
                    flat: is(Mood::Flat),
                    sad: is(Mood::Sad),
                    ..Pose::NEUTRAL.eyes[0]
                }
            }),
            ..Pose::NEUTRAL
        };
        for (i, foot) in pose.feet.iter_mut().enumerate() {
            foot.x = self.x
                + [-1.0, -0.4, 0.4, 1.0][i] * self.spread
                + [-5.0, -2.0, 2.0, 5.0][i] * self.tuck * air
                + self.walk[i].x;
            foot.y = self.lift + [2.0, 0.0, 0.0, 2.0][i] * air + self.feet[i] + self.walk[i].y;
        }
        pose
    }
}

/// Where a hand holds things: the middle of the palm.
pub(super) fn palm(body: &Body, pose: &Pose, side: usize) -> Vec2 {
    let (x, y, width) = hand(body, pose, side);
    let laid = px(pose.over[side]) > 0;
    let x = if laid == (side == 0) {
        x + width - 5
    } else {
        x + 5
    };
    Vec2::new(f64::from(x), f64::from(y + 5))
}

/// Fixed "chance", 0 to 1.
pub(super) fn chance(i: usize, k: usize) -> f64 {
    let v = (i as f64 * 127.1 + k as f64 * 311.7).sin() * 43_758.545_3;
    v - v.floor()
}
