//! What is left of a game when it is over: the short sign to each other, a
//! laugh, a sigh, a fall. Laid over a pet that is free again.
use super::*;
use crate::social::SIGN_OFF_DURATION;
use std::f64::consts::PI;

/// How a game ended for a pet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum After {
    /// Out of breath and happy.
    Laugh,
    /// It pushed the other one.
    Pushed,
    /// It was pushed: once it is on its feet again and can see.
    Rolled,
    /// The weight of a tower is gone.
    Relief,
    /// The tower came apart under it.
    Falls,
}

/// The palm that ends a pair scene, and the nod that answers it.
pub(in crate::rig) fn sign(p: &Pet, pose: &mut Pose) {
    let Some(cue) = p.sign_off.filter(|_| p.social.is_none()) else {
        return;
    };
    let t = p.time - cue.started;
    if !(0.0..SIGN_OFF_DURATION).contains(&t) {
        return;
    }
    let way = variant(p, Action::Nod) % WAYS;
    let ahead = cue.direction * facing(p) >= 0.0;
    let look = if ahead { 1.0 } else { -1.0 };
    if cue.role == SocialRole::Partner {
        let u = (t - 2.0 / 12.0) / (SIGN_OFF_DURATION - 2.0 / 12.0);
        if u < 0.0 {
            pose.look.x += 5.0 * look * rise(t, 0.0, 0.08);
            return;
        }
        pose.look.x += 5.0 * look * (1.0 - rise(u, 0.7, 1.0));
        let nod = match way {
            // Once and deep; twice; with the whole body.
            1 => (2.0 * PI * u).sin().abs(),
            _ => (PI * u).sin(),
        };
        pose.sq -= 0.11 * nod;
        pose.y -= 1.5 * nod;
        if way == 2 {
            pose.lean += 0.13 * nod * look;
        }
        pose.eyes_both(|eye| eye.happy = 1.0);
        return;
    }
    let front = usize::from(ahead);
    let up = (PI * t / SIGN_OFF_DURATION).sin();
    // Quickly there, held for a moment, slowly down again.
    let quick = hold(t, 0.0, SIGN_OFF_DURATION, 0.12);
    pose.look.x += 3.0 * look * up;
    match way {
        0 => {
            pose.hands[front].y += 24.0 * up;
            pose.hands[front].x += 2.0 * up;
        }
        1 => {
            // Hand to the brow.
            pose.hands[front].y += 13.0 * quick;
            pose.over[front] += 9.0 * quick;
            pose.sq += 0.05 * quick;
        }
        _ => {
            // You! With a wink.
            pose.hands[front].x += 6.0 * quick;
            pose.hands[front].y += 7.0 * quick;
            pose.lean += 0.05 * quick * look;
            pose.eyes[front].happy = f64::from(quick > 0.5);
        }
    }
}

/// Seconds that it goes on, and the state it needs.
fn lasts(after: After) -> (f64, State) {
    match after {
        After::Laugh => (1.3, State::Idle),
        After::Pushed => (2.5, State::Idle),
        After::Rolled => (1.3, State::Idle),
        After::Relief => (1.5, State::Idle),
        After::Falls => (3.0, State::Fall),
    }
}

/// Over a free pet, if a game has just ended for it.
pub(super) fn overlay(p: &Pet, pose: &mut Pose) {
    let Some((after, at)) = p.rig.play.after else {
        return;
    };
    let (length, state) = lasts(after);
    let t = match after {
        // Its clock starts when it has got up.
        After::Rolled => p.state_time,
        _ => p.time - at,
    };
    if p.state != state || !(0.0..length).contains(&t) {
        return;
    }
    match after {
        After::Laugh => giggle(pose, t, 0.1, 1.2),
        After::Pushed => rough::done(t, variant(p, Action::Shove) % WAYS, pose),
        After::Rolled => {
            let up = hold(t, 0.05, 0.4, 0.1);
            for hand in &mut pose.hands {
                hand.y += 20.0 * up;
            }
            giggle(pose, t, 0.2, 1.2);
        }
        After::Relief => {
            // Shoulders up, up, and down with a long breath.
            let breath = sample(
                t,
                &[
                    (0.05, 0.0, Both),
                    (0.35, 1.0, Both),
                    (0.5, 1.0, Both),
                    (0.8, -1.0, Both),
                    (1.45, 0.0, Both),
                ],
            );
            pose.sq += 0.085 * breath;
            pose.y -= 2.5 * (-breath).max(0.0);
            for hand in &mut pose.hands {
                hand.y += 7.0 * breath;
            }
            pose.open *= 1.0 - 0.9 * hold(t, 0.5, 1.1, 0.12);
        }
        After::Falls => {
            // Grabs at the air.
            let k = rise(t, 0.0, 0.12);
            for (side, hand) in pose.hands.iter_mut().enumerate() {
                let w = (t * 29.0 + PI * side as f64 + p.id as f64).sin();
                hand.y += (17.0 + 10.0 * w - hand.y) * k;
                hand.x += 3.0 * k;
            }
            for (i, foot) in pose.feet.iter_mut().enumerate() {
                let w = (t * 25.0 + 1.6 * i as f64 + p.id as f64).sin();
                foot.x += 5.0 * k * w;
                foot.y += 3.0 * k * w;
            }
            pose.lean += 0.12 * k * (t * 9.0 + 2.0 * p.id as f64).sin();
            pose.open += 0.35 * k;
        }
    }
}

fn giggle(pose: &mut Pose, t: f64, from: f64, to: f64) {
    let k = hold(t, from, to, 0.12);
    let w = (t * 34.0).sin();
    pose.sq += 0.05 * k * w;
    pose.y += 1.2 * k * w;
    pose.lean -= 0.05 * k;
    pose.look.x += 4.0 * k;
    if k > 0.4 {
        pose.eyes_both(|eye| eye.happy = 1.0);
    }
}

impl Play {
    /// A pet that was free again long enough forgets the game.
    pub(super) fn forget(&mut self, p: &Pet) {
        if let Some((after, at)) = self.after {
            let (length, state) = lasts(after);
            let past = match after {
                After::Rolled => p.state == state && p.state_time > length || p.time - at > 9.0,
                _ => p.time - at > length,
            };
            if past || p.social.is_some() || p.dragging {
                self.after = None;
            }
        }
    }
}
