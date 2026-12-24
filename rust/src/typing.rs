//! Where the user is typing, so that the pets can keep clear of it.
//!
//! Only geometry is read: the rectangle of the text caret, of the focused
//! control and of the monitor. No text, window title, name or key code is ever
//! read, and no hook is installed. The worker looks only while there was input
//! in the last seconds.
//!
//! The tracker is pure and gets its time from the caller.

use crate::Rect;
use std::time::Duration;

/// Input older than this is no longer typing.
pub const FRESH_INPUT: Duration = Duration::from_secs(2);
/// Typing has to go on this long, so that a click does not chase pets away.
const APPEAR: Duration = Duration::from_millis(300);
/// A longer pause between two changes starts the count again.
const PAUSE: Duration = Duration::from_millis(1500);
/// The zone stays this long after the last change.
const HOLD: Duration = Duration::from_secs(4);
/// A caret taller than this is something else.
const TALLEST_CARET: f64 = 200.0;
/// Room to each side of the caret at 96 DPI.
const SIDE: f64 = 250.0;
/// How far in from the sides the caret may move before the zone follows.
const DRIFT_MARGIN: f64 = 150.0;
/// Rows of text kept clear above and below the caret.
const LINES: f64 = 2.0;
/// Margin around a small field at 96 DPI.
const FIELD_MARGIN: f64 = 8.0;

/// One look at the caret, in physical desktop pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub caret: Rect,
    /// The control that has the focus.
    pub field: Option<Rect>,
    /// Which window or control that is, to tell one target from another.
    pub target: usize,
    /// The work area of the caret's monitor.
    pub area: Rect,
    /// Its DPI divided by 96.
    pub scale: f64,
}

fn finite(r: Rect) -> bool {
    r.x.is_finite() && r.y.is_finite() && r.w.is_finite() && r.h.is_finite()
}

fn contains(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}

fn inflate(r: Rect, x: f64, y: f64) -> Rect {
    Rect::new(r.x - x, r.y - y, r.w + 2.0 * x, r.h + 2.0 * y)
}

fn clip(r: Rect, to: Rect) -> Option<Rect> {
    let (x, y) = (r.x.max(to.x), r.y.max(to.y));
    let clipped = Rect::new(x, y, r.right().min(to.right()) - x, {
        r.bottom().min(to.bottom()) - y
    });
    clipped.is_valid().then_some(clipped)
}

/// A caret the zone can be built on. Its width may well be zero.
fn usable(s: &Sample) -> bool {
    finite(s.caret)
        && s.caret.w >= 0.0
        && s.caret.h > 0.0
        && s.caret.h <= TALLEST_CARET
        && s.area.is_valid()
        && s.caret.x < s.area.right()
        && s.caret.x + s.caret.w >= s.area.x
        && s.caret.y < s.area.bottom()
        && s.caret.bottom() > s.area.y
}

/// The field, if it is only a line or two high.
fn small_field(s: &Sample) -> Option<Rect> {
    s.field.filter(|f| {
        f.is_valid() && f.h < 3.0 * s.caret.h && f.h >= 0.5 * s.caret.h && f.w >= s.caret.w
    })
}

#[derive(Clone, Copy, Debug)]
struct Zone {
    rect: Rect,
    /// While the caret stays in here, the zone stays where it is.
    inner: Rect,
    field: Option<Rect>,
    target: usize,
}

fn zone_for(s: &Sample) -> Option<Zone> {
    let scale = if s.scale.is_finite() {
        s.scale.clamp(0.5, 5.0)
    } else {
        1.0
    };
    let field = small_field(s);
    let (rect, inner) = match field {
        Some(f) => {
            let rect = inflate(f, FIELD_MARGIN * scale, FIELD_MARGIN * scale);
            (rect, rect)
        }
        None => {
            let rect = inflate(s.caret, SIDE * scale, LINES * s.caret.h);
            let inner = inflate(rect, -DRIFT_MARGIN * scale, -s.caret.h);
            (rect, inner)
        }
    };
    Some(Zone {
        rect: clip(rect, s.area)?,
        // At the edge of the screen the caret may go right up to it.
        inner,
        field,
        target: s.target,
    })
}

#[derive(Clone, Copy, Debug)]
struct Seen {
    target: usize,
    /// Relative to the field, so that moving the window is not typing.
    caret: Rect,
}

/// Turns looks at the caret into the zone to keep clear.
#[derive(Clone, Debug, Default)]
pub struct TypingTracker {
    seen: Option<Seen>,
    /// First and latest change of the current run of typing.
    run: Option<(Duration, Duration)>,
    zone: Option<Zone>,
    until: Duration,
}

impl TypingTracker {
    /// `now` is any steady clock. `sample` is `None` when there is no caret or
    /// no recent input.
    pub fn observe(&mut self, now: Duration, sample: Option<Sample>) {
        if now >= self.until {
            self.zone = None;
        }
        let Some(sample) = sample.filter(usable) else {
            self.seen = None;
            return;
        };
        let origin = sample.field.filter(|f| finite(*f)).unwrap_or_default();
        let seen = Seen {
            target: sample.target,
            caret: Rect::new(
                sample.caret.x - origin.x,
                sample.caret.y - origin.y,
                sample.caret.w,
                sample.caret.h,
            ),
        };
        let previous = self.seen.replace(seen);
        // A caret that just showed up, or one in another place, is no typing.
        let Some(previous) = previous.filter(|p| p.target == seen.target) else {
            if previous.is_some() {
                self.run = None;
            }
            return;
        };
        // Letters move the caret sideways. Scrolling only lifts or lowers it.
        if previous.caret.x != seen.caret.x {
            let first = self
                .run
                .filter(|&(_, last)| now.saturating_sub(last) <= PAUSE)
                .map_or(now, |(first, _)| first);
            self.run = Some((first, now));
        }
        let Some((first, last)) = self.run else {
            return;
        };
        if last != now || now.saturating_sub(first) < APPEAR {
            return;
        }
        self.until = now + HOLD;
        let keep = self.zone.is_some_and(|zone| {
            zone.target == sample.target
                && zone.field == small_field(&sample)
                && contains(zone.inner, sample.caret)
        });
        if !keep {
            self.zone = zone_for(&sample);
        }
    }

    pub fn zone(&self, now: Duration) -> Option<Rect> {
        self.zone.filter(|_| now < self.until).map(|z| z.rect)
    }

    /// When the current zone runs out.
    pub fn until(&self) -> Duration {
        self.until
    }
}

#[cfg(windows)]
pub use worker::TypingMonitor;

/// Where the user types is not known on Linux yet.
#[cfg(target_os = "linux")]
pub struct TypingMonitor;

#[cfg(target_os = "linux")]
impl TypingMonitor {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    pub fn set_enabled(&self, _enabled: bool) {}

    pub fn zone(&self) -> Option<crate::Rect> {
        None
    }
}

#[cfg(windows)]
mod worker {
    use super::{Sample, TypingTracker, FRESH_INPUT};
    use crate::Rect;
    use std::{
        ffi::c_void,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc, Mutex,
        },
        thread,
        time::{Duration, Instant},
    };

    const LOOK_EVERY: Duration = Duration::from_millis(125);
    const SLEEP: Duration = Duration::from_millis(250);

    type Cache = Mutex<Option<(Rect, Instant)>>;

    /// Worker-backed: a hung program may block a look at its caret, and that
    /// must not stop the frame loop.
    pub struct TypingMonitor {
        enabled: Arc<AtomicBool>,
        stop: Arc<AtomicBool>,
        cache: Arc<Cache>,
    }

    impl Default for TypingMonitor {
        fn default() -> Self {
            Self::new()
        }
    }

    impl TypingMonitor {
        pub fn new() -> Self {
            let enabled = Arc::new(AtomicBool::new(false));
            let stop = Arc::new(AtomicBool::new(false));
            let cache = Arc::new(Cache::default());
            let (e, s, c) = (enabled.clone(), stop.clone(), cache.clone());
            let _ = thread::Builder::new()
                .name("claude-typing".into())
                .spawn(move || run(e, s, c));
            Self {
                enabled,
                stop,
                cache,
            }
        }

        pub fn set_enabled(&self, enabled: bool) {
            self.enabled.store(enabled, Ordering::Release);
        }

        /// The zone to keep clear right now.
        pub fn zone(&self) -> Option<Rect> {
            if !self.enabled.load(Ordering::Acquire) {
                return None;
            }
            let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            cache
                .filter(|&(_, until)| Instant::now() < until)
                .map(|(zone, _)| zone)
        }
    }

    impl Drop for TypingMonitor {
        fn drop(&mut self) {
            // No join: a call into a hung program has no safe way to be
            // cancelled. The detached worker ends when it returns.
            self.stop.store(true, Ordering::Release);
        }
    }

    fn run(enabled: Arc<AtomicBool>, stop: Arc<AtomicBool>, cache: Arc<Cache>) {
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
        // SAFETY: first COM call of this thread, paired with CoUninitialize
        // below on the same thread.
        if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
            return;
        }
        let start = Instant::now();
        let mut tracker = TypingTracker::default();
        while !stop.load(Ordering::Acquire) {
            let on = enabled.load(Ordering::Acquire);
            let recent = on && input_age() < FRESH_INPUT;
            if on {
                let sample = if recent { look() } else { None };
                let now = start.elapsed();
                tracker.observe(now, sample);
                let zone = tracker
                    .zone(now)
                    .map(|zone| (zone, start + tracker.until()));
                *cache.lock().unwrap_or_else(|e| e.into_inner()) = zone;
            } else {
                tracker = TypingTracker::default();
                *cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
            thread::sleep(if recent { LOOK_EVERY } else { SLEEP });
        }
        // SAFETY: balances the successful CoInitializeEx above; every
        // interface taken in `look` has been released by now.
        unsafe { CoUninitialize() };
    }

    fn input_age() -> Duration {
        use windows_sys::Win32::{
            System::SystemInformation::GetTickCount,
            UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        };
        let mut last = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `last` is a live structure with its size set.
        if unsafe { GetLastInputInfo(&mut last) } == 0 {
            return Duration::MAX;
        }
        // SAFETY: takes no arguments.
        let now = unsafe { GetTickCount() };
        Duration::from_millis(u64::from(now.wrapping_sub(last.dwTime)))
    }

    fn rect(r: windows_sys::Win32::Foundation::RECT) -> Rect {
        Rect::new(
            f64::from(r.left),
            f64::from(r.top),
            f64::from(r.right) - f64::from(r.left),
            f64::from(r.bottom) - f64::from(r.top),
        )
    }

    fn look() -> Option<Sample> {
        use windows_sys::Win32::{
            System::Threading::GetCurrentProcessId,
            UI::WindowsAndMessaging::{
                GetForegroundWindow, GetGUIThreadInfo, GetWindowRect, GetWindowThreadProcessId,
                GUITHREADINFO,
            },
        };
        // SAFETY: plain queries. Every pointer refers to a live local of the
        // expected type, and a window that has gone only makes a call fail.
        unsafe {
            let foreground = GetForegroundWindow();
            if foreground.is_null() {
                return None;
            }
            let mut process = 0;
            let thread = GetWindowThreadProcessId(foreground, &mut process);
            if thread == 0 || process == GetCurrentProcessId() {
                return None;
            }
            let mut info: GUITHREADINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            if GetGUIThreadInfo(thread, &mut info) == 0 {
                return None;
            }
            let focus = if info.hwndFocus.is_null() {
                foreground
            } else {
                info.hwndFocus
            };
            let caret = win32_caret(&info).or_else(|| accessible_caret(focus))?;
            let mut bounds = std::mem::zeroed();
            let field = (GetWindowRect(focus, &mut bounds) != 0).then(|| rect(bounds));
            let (area, scale) = monitor(caret)?;
            Some(Sample {
                caret,
                field,
                target: focus as usize,
                area,
                scale,
            })
        }
    }

    /// The caret of the classic Win32 API.
    ///
    /// # Safety
    /// `info` must come from a successful `GetGUIThreadInfo`.
    unsafe fn win32_caret(
        info: &windows_sys::Win32::UI::WindowsAndMessaging::GUITHREADINFO,
    ) -> Option<Rect> {
        use windows_sys::Win32::{Foundation::POINT, Graphics::Gdi::ClientToScreen};
        let c = info.rcCaret;
        if info.hwndCaret.is_null() || c.bottom <= c.top {
            return None;
        }
        let mut top = POINT {
            x: c.left,
            y: c.top,
        };
        let mut bottom = POINT {
            x: c.right,
            y: c.bottom,
        };
        // SAFETY: both points are live; a dead window only makes this fail.
        if unsafe {
            ClientToScreen(info.hwndCaret, &mut top) == 0
                || ClientToScreen(info.hwndCaret, &mut bottom) == 0
        } {
            return None;
        }
        Some(Rect::new(
            f64::from(top.x.min(bottom.x)),
            f64::from(top.y),
            f64::from((bottom.x - top.x).abs()),
            f64::from(bottom.y - top.y),
        ))
    }

    /// Programs that draw their own caret report it as an accessible object.
    fn accessible_caret(focus: windows_sys::Win32::Foundation::HWND) -> Option<Rect> {
        use windows::core::{Interface, VARIANT};
        use windows::Win32::{
            Foundation::HWND,
            UI::Accessibility::{AccessibleObjectFromWindow, IAccessible},
        };
        const OBJID_CARET: u32 = 0xFFFF_FFF8;
        const CHILDID_SELF: i32 = 0;
        let mut object: *mut c_void = std::ptr::null_mut();
        // SAFETY: the interface id matches the type the pointer is turned into
        // below, and `from_raw` takes over the one reference returned.
        let caret = unsafe {
            AccessibleObjectFromWindow(HWND(focus), OBJID_CARET, &IAccessible::IID, &mut object)
                .ok()?;
            if object.is_null() {
                return None;
            }
            IAccessible::from_raw(object)
        };
        let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
        // SAFETY: four live out values and a VARIANT naming the object itself.
        unsafe {
            caret
                .accLocation(&mut x, &mut y, &mut w, &mut h, &VARIANT::from(CHILDID_SELF))
                .ok()?;
        }
        (h > 0).then(|| Rect::new(x.into(), y.into(), w.max(0).into(), h.into()))
    }

    /// Work area and DPI scale of the monitor the caret is on, if it is on one.
    fn monitor(caret: Rect) -> Option<(Rect, f64)> {
        use windows_sys::Win32::{
            Foundation::RECT,
            Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONULL},
            UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
        };
        let caret = RECT {
            left: caret.x as i32,
            top: caret.y as i32,
            right: (caret.right() as i32).max(caret.x as i32 + 1),
            bottom: caret.bottom() as i32,
        };
        // SAFETY: every pointer refers to a live local of the expected type.
        unsafe {
            let monitor = MonitorFromRect(&caret, MONITOR_DEFAULTTONULL);
            if monitor.is_null() {
                return None;
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return None;
            }
            let (mut dpi_x, mut dpi_y) = (96, 96);
            if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) != 0 {
                dpi_x = 96;
            }
            Some((rect(info.rcWork), f64::from(dpi_x) / 96.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };

    fn at(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    fn sample(x: f64, y: f64) -> Sample {
        Sample {
            caret: Rect::new(x, y, 1.0, 20.0),
            field: Some(Rect::new(100.0, 100.0, 1400.0, 800.0)),
            target: 7,
            area: AREA,
            scale: 1.0,
        }
    }

    /// Typing from `from` ms on, a letter every 125 ms.
    fn type_from(t: &mut TypingTracker, from: u64, letters: u64, x: f64, y: f64) -> u64 {
        for i in 0..letters {
            t.observe(at(from + i * 125), Some(sample(x + i as f64 * 8.0, y)));
        }
        from + (letters - 1) * 125
    }

    #[test]
    fn a_click_does_not_make_a_zone() {
        let mut t = TypingTracker::default();
        t.observe(at(0), Some(sample(500.0, 400.0)));
        t.observe(at(125), Some(sample(700.0, 500.0)));
        for i in 2..30 {
            t.observe(at(i * 125), Some(sample(700.0, 500.0)));
        }
        assert_eq!(t.zone(at(3600)), None);
    }

    #[test]
    fn scrolling_does_not_make_a_zone() {
        let mut t = TypingTracker::default();
        for i in 0..20 {
            t.observe(at(i * 125), Some(sample(500.0, 900.0 - i as f64 * 40.0)));
        }
        assert_eq!(t.zone(at(2500)), None);
    }

    #[test]
    fn typing_for_300_ms_makes_the_zone_around_the_line() {
        let mut t = TypingTracker::default();
        let end = type_from(&mut t, 0, 3, 500.0, 400.0);
        assert_eq!(t.zone(at(end)), None);
        let end = type_from(&mut t, 0, 5, 500.0, 400.0);
        let zone = t.zone(at(end)).expect("typing");
        assert_eq!(zone.y, 360.0);
        assert_eq!(zone.h, 100.0);
        assert_eq!(zone.w, 501.0);
        assert!(contains(zone, Rect::new(532.0, 400.0, 1.0, 20.0)));
    }

    #[test]
    fn the_zone_holds_four_seconds_after_the_last_letter() {
        let mut t = TypingTracker::default();
        let end = type_from(&mut t, 0, 8, 500.0, 400.0);
        t.observe(at(end + 2000), None);
        assert!(t.zone(at(end + 3999)).is_some());
        assert!(t.zone(at(end + 4000)).is_none());
    }

    #[test]
    fn the_zone_does_not_crawl_but_follows_a_caret_that_leaves_it() {
        let mut t = TypingTracker::default();
        let end = type_from(&mut t, 0, 5, 500.0, 400.0);
        let first = t.zone(at(end)).unwrap();
        // A few more letters and a new line.
        let end = type_from(&mut t, end + 125, 5, 540.0, 400.0);
        assert_eq!(t.zone(at(end)), Some(first));
        let end = type_from(&mut t, end + 125, 3, 500.0, 420.0);
        assert_eq!(t.zone(at(end)), Some(first));
        // Far to the right and far down.
        let end = type_from(&mut t, end + 125, 3, 900.0, 700.0);
        let moved = t.zone(at(end)).unwrap();
        assert!(moved.x > first.x && moved.y > first.y);
    }

    #[test]
    fn a_small_field_is_kept_whole() {
        let mut t = TypingTracker::default();
        let field = Rect::new(300.0, 400.0, 900.0, 32.0);
        for i in 0..6 {
            let mut s = sample(320.0 + i as f64 * 8.0, 406.0);
            s.field = Some(field);
            s.scale = 1.5;
            t.observe(at(i * 125), Some(s));
        }
        assert_eq!(t.zone(at(700)), Some(Rect::new(288.0, 388.0, 924.0, 56.0)));
    }

    #[test]
    fn another_target_and_a_moved_window_are_not_typing() {
        let mut t = TypingTracker::default();
        for i in 0..20 {
            let mut s = sample(500.0 + i as f64 * 8.0, 400.0);
            s.target = i as usize % 2;
            t.observe(at(i * 125), Some(s));
        }
        assert_eq!(t.zone(at(2500)), None);
        for i in 20..40 {
            let shift = i as f64 * 10.0;
            let mut s = sample(500.0 + shift, 400.0);
            s.field = Some(Rect::new(100.0 + shift, 100.0, 1400.0, 800.0));
            t.observe(at(i * 125), Some(s));
        }
        assert_eq!(t.zone(at(5000)), None);
    }

    #[test]
    fn carets_that_cannot_be_right_count_as_none() {
        for (caret, scale) in [
            (Rect::new(500.0, 400.0, 1.0, 0.0), 1.0),
            (Rect::new(500.0, 400.0, 1.0, 201.0), 1.0),
            (Rect::new(-5000.0, 400.0, 1.0, 20.0), 1.0),
            (Rect::new(f64::NAN, 400.0, 1.0, 20.0), 1.0),
        ] {
            let mut t = TypingTracker::default();
            for i in 0..10 {
                let mut s = sample(0.0, 0.0);
                s.caret = caret;
                s.caret.x += i as f64;
                s.scale = scale;
                t.observe(at(i * 125), Some(s));
            }
            assert_eq!(t.zone(at(1200)), None, "{caret:?}");
        }
    }

    #[test]
    fn the_zone_is_clipped_to_the_work_area() {
        let mut t = TypingTracker::default();
        let end = type_from(&mut t, 0, 6, 4.0, 1015.0);
        let zone = t.zone(at(end)).unwrap();
        assert!(contains(AREA, zone), "{zone:?}");
    }
}
