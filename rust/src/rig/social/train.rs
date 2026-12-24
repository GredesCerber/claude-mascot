//! The train. The engine lines them up and drives; the one in front pulls the
//! whistle and steams, the others hold on to whoever is before them.
use super::super::paint::Puff;
use super::*;
use crate::rig::keys::part;
use std::f64::consts::TAU;

use Mood::{Dot, Happy, Squeeze};

/// Standing in line.
pub(super) const DUET: Duet = Duet {
    kind: SocialKind::Train,
    pose,
    ..Duet::BARE
};

/// Seconds between two puffs of steam, and how long one is seen.
const BEAT: f64 = 0.36;
const SEEN: f64 = 0.85;

fn pose(cue: &Cue) -> Pose {
    let tracks = Tracks {
        end: 1e6,
        ..Tracks::REST
    };
    let mut act = Act::at(cue.t.max(1e-6), &tracks);
    act.breath = 0.0;
    let ready = rise(cue.t, 0.05, 0.3);
    let beat = (TAU * cue.t / BEAT / 2.0).sin();
    act.sq -= 0.03 * ready * beat.max(0.0);
    act.look.x += 5.0 * ready;
    if cue.lead {
        // Toot, toot.
        let pull = 0.5 + 0.5 * (TAU * cue.t / 0.6).sin();
        act.up[1] += ready * (17.0 + 7.0 * pull);
        act.mood = [if cue.t > 0.3 { Squeeze } else { Dot }; 2];
        act.pose()
    } else {
        act.mood = [if cue.t > 0.3 { Happy } else { Dot }; 2];
        let mut pose = act.pose();
        rough::push(cue.gap.min(90.0), cue.peer, ready, &mut pose);
        pose
    }
}

/// On the way: over the run of the engine.
pub(super) fn overlay(cue: &Cue, pose: &mut Pose) {
    pose.lean *= 0.5;
    if cue.lead {
        // The rod of an engine goes round.
        let turn = TAU * cue.t / BEAT / 2.0;
        pose.hands[1].x = 3.0 * turn.cos();
        pose.hands[1].y = 9.0 + 7.0 * turn.sin();
        pose.look.x = 5.0;
    } else {
        // Out to the friend as soon as it is near.
        let near = 1.0 - rise(cue.gap, 84.0, 124.0);
        rough::push(cue.gap, cue.peer, near, pose);
    }
    pose.eyes_both(|eye| eye.happy = f64::from(!cue.lead));
}

/// Whether this pet steams: it is in front, and they are on their way.
pub(super) fn steams(p: &Pet) -> bool {
    p.state == State::Run
        && !p.dragging
        && p.social
            .is_some_and(|s| s.kind == SocialKind::Train && s.role == SocialRole::Initiator)
}

/// Out of the top of the head, and left behind.
pub(super) fn steam(stage: &mut Stage<'_, '_>, clock: f64, since: f64) {
    let head = stage.head();
    let newest = (clock / BEAT).floor();
    for k in 0..3 {
        let born = (newest - f64::from(k)) * BEAT;
        let u = part(clock, born, born + SEEN);
        if u >= 1.0 || clock - born > since {
            continue;
        }
        let puff = Puff {
            r: 9.0,
            n: 5,
            rise: 6.0,
            colors: [0xDDE3EC, 0xC3CBD8, 0xF2F5FA],
            seed: (newest as usize).wrapping_sub(k as usize),
        };
        stage
            .brush
            .puff(head.x - 78.0 * u, head.y - 20.0 - 26.0 * u, u, &puff);
    }
}
