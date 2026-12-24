//! Frame pacing and fixed-step timing helpers.
use crate::Vec2;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const MIN_FPS: u32 = 30;
pub const MAX_FPS: u32 = 240;
pub const DEFAULT_FPS: u32 = 60;
pub const SIMULATION_HZ: u32 = 240;
/// Pets that stand, sit or sleep are looked at this often, see [`Attention`].
pub const REST_FPS: u32 = 30;
pub const MAX_CATCH_UP: Duration = Duration::from_millis(100);
pub const DRAG_SAMPLE_WINDOW: Duration = Duration::from_millis(120);

pub fn valid_fps(fps: u32) -> bool {
    (MIN_FPS..=MAX_FPS).contains(&fps)
}

pub fn frame_interval(fps: u32) -> Duration {
    Duration::from_secs_f64(1.0 / fps.clamp(MIN_FPS, MAX_FPS) as f64)
}

/// Maintains a cadence against absolute deadlines, avoiding accumulated sleep drift.
#[derive(Clone, Debug)]
pub struct FramePacer {
    deadline: Instant,
    interval: Duration,
}

impl FramePacer {
    pub fn new(now: Instant, fps: u32) -> Self {
        let interval = frame_interval(fps);
        Self {
            deadline: now,
            interval,
        }
    }

    pub fn set_fps(&mut self, now: Instant, fps: u32) {
        self.interval = frame_interval(fps);
        self.deadline = now;
    }

    pub fn due(&self, now: Instant) -> bool {
        now >= self.deadline
    }

    pub fn time_until_due(&self, now: Instant) -> Duration {
        self.deadline.saturating_duration_since(now)
    }

    /// Call after a frame. Missed deadlines are skipped instead of triggering bursts.
    pub fn advance(&mut self, now: Instant) {
        self.deadline += self.interval;
        if self.deadline <= now {
            self.deadline = now + self.interval;
        }
    }
}

/// When to look at a pet at rest. A breath or a blink changes its picture a few
/// times a second, so a look now and then is enough. Two changes in a row are a
/// movement: it gets every frame until it is over.
#[derive(Clone, Copy, Debug, Default)]
pub struct Attention {
    looked: Option<Instant>,
    changed: bool,
    moves_until: Option<Instant>,
}

impl Attention {
    /// A little less than a frame at [`REST_FPS`]: frames are not quite even.
    const PAUSE: Duration = Duration::from_millis(30);
    const CALM: Duration = Duration::from_millis(100);

    pub fn moves(&self, now: Instant) -> bool {
        self.moves_until.is_some_and(|until| now < until)
    }

    pub fn due(&self, now: Instant) -> bool {
        self.moves(now)
            || self
                .looked
                .is_none_or(|at| now.saturating_duration_since(at) >= Self::PAUSE)
    }

    /// It is carried somewhere, by a window that is dragged for instance: every
    /// frame counts until it has stood still for a while.
    pub fn carried(&mut self, now: Instant) {
        self.moves_until = Some(now + Self::CALM);
    }

    /// Whether this look has shown another picture.
    pub fn looked(&mut self, now: Instant, changed: bool) {
        if changed && (self.changed || self.moves(now)) {
            self.moves_until = Some(now + Self::CALM);
        }
        self.changed = changed;
        self.looked = Some(now);
    }
}

/// Estimates pointer velocity over a short rolling window, avoiding spikes when
/// Windows delivers multiple pointer events with the same timestamp.
#[derive(Clone, Debug, Default)]
pub struct DragVelocity {
    samples: VecDeque<(Instant, Vec2)>,
}

impl DragVelocity {
    pub fn begin(&mut self, at: Instant, position: Vec2) {
        self.samples.clear();
        self.samples.push_back((at, position));
    }

    pub fn push(&mut self, at: Instant, position: Vec2) -> Vec2 {
        self.samples.push_back((at, position));
        while self.samples.len() > 2 && at.duration_since(self.samples[0].0) > DRAG_SAMPLE_WINDOW {
            self.samples.pop_front();
        }
        let (Some((first_at, first)), Some((last_at, last))) =
            (self.samples.front(), self.samples.back())
        else {
            return Vec2::default();
        };
        let dt = last_at.duration_since(*first_at).as_secs_f64();
        if dt <= 0.0 {
            return Vec2::default();
        }
        Vec2::new(
            ((last.x - first.x) / dt).clamp(-1800.0, 1800.0),
            ((last.y - first.y) / dt).clamp(-1800.0, 1800.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_requested_range_and_calculates_interval() {
        assert!(!valid_fps(29));
        assert!(valid_fps(30));
        assert!(valid_fps(240));
        assert!(!valid_fps(241));
        assert_eq!(frame_interval(120), Duration::from_nanos(8_333_333));
    }

    #[test]
    fn pacer_uses_deadlines_and_skips_a_late_frame() {
        let start = Instant::now();
        let mut pacer = FramePacer::new(start, 60);
        assert!(pacer.due(start));
        pacer.advance(start);
        assert!(!pacer.due(start));
        assert_eq!(pacer.time_until_due(start), frame_interval(60));
        let late = start + Duration::from_millis(100);
        assert!(pacer.due(late));
        pacer.advance(late);
        assert_eq!(pacer.time_until_due(late), frame_interval(60));
    }

    #[test]
    fn attention_follows_a_pet_that_is_carried_in_steps() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut attention = Attention::default();
        // A window reports a new place thirty times a second.
        for step in 0..20 {
            attention.carried(at(step * 33));
            attention.looked(at(step * 33), false);
            assert!(
                attention.due(at(step * 33 + 8)),
                "every frame while it goes on"
            );
        }
        let last = 19 * 33;
        assert!(attention.moves(at(last + 99)));
        attention.looked(at(last + 99), false);
        assert!(!attention.due(at(last + 107)));
        assert!(attention.due(at(last + 130)));
    }

    #[test]
    fn a_blink_is_no_movement_but_two_changes_in_a_row_are() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut attention = Attention::default();
        attention.looked(at(0), true);
        assert!(!attention.moves(at(1)) && !attention.due(at(8)) && attention.due(at(33)));
        attention.looked(at(33), false);
        attention.looked(at(66), true);
        attention.looked(at(99), true);
        assert!(attention.moves(at(100)) && attention.due(at(107)));
    }

    #[test]
    fn drag_velocity_uses_rolling_samples_and_ignores_duplicate_timestamps() {
        let t = Instant::now();
        let mut drag = DragVelocity::default();
        drag.begin(t, Vec2::new(0.0, 0.0));
        assert_eq!(drag.push(t, Vec2::new(10.0, 0.0)), Vec2::default());
        assert_eq!(
            drag.push(t + Duration::from_millis(50), Vec2::new(60.0, 0.0)),
            Vec2::new(1200.0, 0.0)
        );
        assert_eq!(
            drag.push(t + Duration::from_millis(150), Vec2::new(160.0, 0.0)),
            Vec2::new(1000.0, 0.0)
        );
    }

    #[test]
    fn stationary_release_does_not_reuse_old_throw_velocity() {
        let t = Instant::now();
        let mut drag = DragVelocity::default();
        drag.begin(t, Vec2::default());
        assert!(
            drag.push(t + Duration::from_millis(50), Vec2::new(60.0, 0.0))
                .x
                > 0.0
        );
        assert_eq!(
            drag.push(t + Duration::from_millis(250), Vec2::new(60.0, 0.0)),
            Vec2::default()
        );
    }

    #[test]
    fn release_position_contributes_to_throw_velocity() {
        let t = Instant::now();
        let mut drag = DragVelocity::default();
        drag.begin(t, Vec2::default());
        drag.push(t + Duration::from_millis(50), Vec2::new(10.0, 0.0));
        let release = drag.push(t + Duration::from_millis(100), Vec2::new(80.0, -40.0));
        assert_eq!(release, Vec2::new(800.0, -400.0));
    }
}
