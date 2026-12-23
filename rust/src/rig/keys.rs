//! Keyframe tracks: the one way to write a curve over time.

/// How a key is reached.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // Scenes are ported one by one; the last one uses the last ease.
pub(super) enum Ease {
    /// Evenly.
    Lin,
    /// Not at all until the key itself.
    Step,
    /// Accelerates into the key.
    In,
    /// Arrives early and slows down.
    Out,
    Both,
    /// Goes past the key and comes back.
    Over,
    /// `In` and `Out`, sharper.
    In3,
    Out3,
    /// Swings around the key until it settles.
    Ring,
    /// Falls onto the key and bounces off it twice.
    Bounce,
}

impl Ease {
    pub fn at(self, t: f64) -> f64 {
        match self {
            Self::Lin => t,
            Self::Step => f64::from(t >= 1.0),
            Self::In3 => t * t * t,
            Self::Out3 => 1.0 - (1.0 - t).powi(3),
            Self::Ring => 1.0 - (1.0 - t) * (-3.2 * t).exp() * (11.0 * t).cos(),
            Self::Bounce => {
                let hop = |middle: f64, half: f64, height: f64| {
                    let v = (t - middle) / half;
                    1.0 - height * (1.0 - v * v)
                };
                if t < 0.5 {
                    4.0 * t * t
                } else if t < 0.8 {
                    hop(0.65, 0.15, 0.16)
                } else {
                    hop(0.9, 0.1, 0.04)
                }
            }
            Self::In => t * t,
            Self::Out => 1.0 - (1.0 - t) * (1.0 - t),
            Self::Both => t * t * (3.0 - 2.0 * t),
            Self::Over => {
                let u = t - 1.0;
                1.0 + 2.7 * u * u * u + 1.7 * u * u
            }
        }
    }
}

/// Time, value and how the value is reached.
pub(super) type Key = (f64, f64, Ease);

/// The track at `t`; it holds its first and last value outside of the keys.
pub(super) fn sample(t: f64, keys: &[Key]) -> f64 {
    let mut last = keys[0];
    for &next in keys {
        if t < next.0 {
            let u = ((t - last.0) / (next.0 - last.0)).clamp(0.0, 1.0);
            return last.1 + (next.1 - last.1) * next.2.at(u);
        }
        last = next;
    }
    last.1
}

/// How far `t` is on the way from `a` to `b`, 0 to 1.
pub(super) fn part(t: f64, a: f64, b: f64) -> f64 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// One arc 0-1-0 between `a` and `b`: a hop, a throw.
pub(super) fn bump(t: f64, a: f64, b: f64) -> f64 {
    let u = part(t, a, b);
    4.0 * u * (1.0 - u)
}
