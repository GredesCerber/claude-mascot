//! Keyframe tracks: the one way to write a curve over time.

/// How a key is reached.
#[derive(Clone, Copy, Debug)]
pub(super) enum Ease {
    /// Accelerates into the key.
    In,
    /// Arrives early and slows down.
    Out,
    Both,
    /// Goes past the key and comes back.
    Over,
}

impl Ease {
    fn at(self, t: f64) -> f64 {
        match self {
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
