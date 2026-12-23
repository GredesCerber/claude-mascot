//! Ballistic leapfrog arcs: just high enough for the soles to touch the back of
//! the friend, which makes itself broad and low.
use crate::{
    engine::{Pet, GRAVITY},
    Vec2, World,
};
#[derive(Clone, Copy, Debug)]
pub(crate) struct Arc {
    pub launch: f64,
    pub vx: f64,
    pub start_y: f64,
    /// Seconds from the launch until the jumper is right above the friend.
    pub over: f64,
}
/// Up to this height the jump goes straight up.
const START: f64 = 24.0;
/// Height of the bent back.
const BACK: f64 = 50.0;
/// The lowest jump that is worth it.
const LOWEST: f64 = 74.0;

/// The pair does not collide with each other while it plays, so the arc itself
/// has to pass over the back, with the feet of the jumper on both sides of it.
pub(crate) fn plan(jumper: &Pet, partner: &Pet, target: Vec2, world: &World) -> Option<Arc> {
    let own = jumper.display_scale.clamp(0.5, 3.0);
    let other = partner.display_scale.clamp(0.5, 3.0);
    let scale = own.max(other);
    let start = START * own;
    let area = world.area_at(jumper.pos);
    let maximum =
        (jumper.pos.y - area.y - 55.0 * own - 8.0).min(2050.0_f64.powi(2) / (2.0 * GRAVITY));
    let far = (partner.pos.x - jumper.pos.x).abs();
    let edge = 30.0 * other + 22.0 * own;
    let mut rise = LOWEST * scale;
    for _ in 0..48 {
        if rise > maximum || !rise.is_finite() {
            return None;
        }
        let launch = (2.0 * GRAVITY * rise).sqrt();
        let begin = (launch - (launch * launch - 2.0 * GRAVITY * start).max(0.0).sqrt()) / GRAVITY;
        let finish = (launch
            + (launch * launch + 2.0 * GRAVITY * (target.y - jumper.pos.y))
                .max(0.0)
                .sqrt())
            / GRAVITY;
        let vx = (target.x - jumper.pos.x) / (finish - begin);
        let at = |x: f64| begin + x.max(0.0) / vx.abs();
        let height = |t: f64| launch * t - GRAVITY * t * t / 2.0;
        let clear = [at(far - edge), at(far + edge)]
            .into_iter()
            .all(|t| height(t) >= BACK * other);
        if vx.is_finite() && vx.abs() <= 640.0 && clear {
            return Some(Arc {
                launch,
                vx,
                start_y: jumper.pos.y - start,
                over: at(far),
            });
        }
        rise *= 1.06;
    }
    None
}
