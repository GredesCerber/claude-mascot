//! Native Windows host. Coordinates are physical virtual-desktop pixels and the
//! pixel surface passed to `present` is premultiplied BGRA (ARGB `u32` values).
use crate::menu::{self, MenuState};
use crate::render::Area;
use crate::{Rect, Vec2, WindowInfo, World};
use std::ffi::c_void;
use std::mem::{size_of, size_of_val, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex, OnceLock,
};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    CreateMutexW, CreateWaitableTimerExW, GetCurrentProcessId, SetWaitableTimer, INFINITE,
    SYNCHRONIZATION_SYNCHRONIZE, TIMER_MODIFY_STATE,
};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS_NAME: &[u16] = &[
    99, 108, 97, 117, 100, 101, 45, 109, 97, 115, 99, 111, 116, 45, 110, 97, 116, 105, 118, 101, 0,
];
const APPLICATION_ICON: &[u8] = include_bytes!("../assets/claude-icon.ico");
// Always return to the frame loop even if mouse input keeps arriving faster
// than it can be dispatched. The next iteration resumes draining the queue.
const MAX_MESSAGES_PER_PUMP: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum InputEvent {
    PointerDown(Vec2),
    PointerMove(Vec2),
    PointerUp(Vec2),
    PointerCancel,
    DoubleClick,
    Command(u16),
    Quit,
}

/// Own this guard for the lifetime of the process. `Ok(None)` means another copy is running.
pub struct InstanceGuard(HANDLE);
impl InstanceGuard {
    pub fn acquire(name: &str) -> Result<Option<Self>, String> {
        let name = wide(name);
        let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        if handle.is_null() {
            return Err(last_error("CreateMutexW"));
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                CloseHandle(handle);
            }
            Ok(None)
        } else {
            Ok(Some(Self(handle)))
        }
    }
}
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                CloseHandle(self.0);
            }
        }
    }
}

/// Establish per-monitor physical-pixel coordinates before creating any windows.
pub fn initialize() -> Result<(), String> {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            let e = GetLastError();
            // ERROR_ACCESS_DENIED usually means the executable manifest already
            // selected awareness. Accept it only when it selected the exact
            // context this host requires for physical-pixel coordinates.
            let already_per_monitor_v2 = e == ERROR_ACCESS_DENIED
                && AreDpiAwarenessContextsEqual(
                    GetThreadDpiAwarenessContext(),
                    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
                ) != 0;
            if !already_per_monitor_v2 {
                return Err(format!("SetProcessDpiAwarenessContext failed ({e})"));
            }
        }
    }
    ensure_class()
}

struct HostState {
    events: Mutex<Vec<InputEvent>>,
    menu_state: Mutex<MenuState>,
    dragging: AtomicBool,
    visible: AtomicBool,
    hwnd: HWND,
    /// Of a second window: the first one, which takes its clicks.
    first: HWND,
}
static CLASS: OnceLock<Result<(), String>> = OnceLock::new();

pub struct NativeHost {
    state: Box<HostState>,
    dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    dib: *mut c_void,
    dib_size: (i32, i32),
    /// The empty border on each side, see `with_room`.
    room: i32,
    /// Where the canvas is in the window now, and its part that is not empty.
    inset: (i32, i32),
    drawn: Option<Area>,
    /// The second window of a pet that walks, see `Relay`.
    spare: Option<Box<NativeHost>>,
    relay: Relay,
    /// Windows has refused a second one: the first one does without.
    single: bool,
}

/// How two windows of a pet take turns.
///
/// To move a window costs Windows about twenty times as much as to paint a pet,
/// and it does not show a new place and a new picture at the same moment. So
/// only an empty window moves far: near the edge of its border the pet is
/// painted in a second window as well, which has gone ahead; then the first one
/// is emptied and follows. Each step stays until it is on the screen for sure.
#[derive(Clone, Copy, Debug, Default)]
struct Relay {
    step: Step,
    since: Option<std::time::Instant>,
    /// How long each step of this turn lasts.
    hold: std::time::Duration,
    /// Where the pet was a moment ago, and its speed since, in pixels a second.
    seen: Option<(std::time::Instant, (i32, i32))>,
    speed: (f64, f64),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    /// Only the first window is in use.
    #[default]
    Rest,
    /// The second one is on its way, empty.
    Ahead,
    /// Both show the same.
    Takeover,
    /// Only the second one shows the pet.
    Alone,
    /// The first one is on its way, empty.
    Behind,
    /// Both again.
    Return,
}
/// Two pictures of a monitor with 60 Hz; a slower one takes longer.
const HOLD: std::time::Duration = std::time::Duration::from_millis(34);

fn two_pictures() -> std::time::Duration {
    // SAFETY: a plain structure that says how large it is.
    let rate = unsafe {
        let mut info: DWM_TIMING_INFO = zeroed();
        info.cbSize = size_of::<DWM_TIMING_INFO>() as u32;
        // No window means the whole desktop.
        (DwmGetCompositionTimingInfo(null_mut(), &mut info) == 0).then_some(info.rateRefresh)
    };
    rate.filter(|rate| rate.uiNumerator > 0 && rate.uiDenominator > 0)
        .map(|rate| 2.0 * f64::from(rate.uiDenominator) / f64::from(rate.uiNumerator))
        .map_or(HOLD, |time| {
            std::time::Duration::from_secs_f64(time.clamp(0.0, 0.2)).max(HOLD)
        })
}
/// Steps in which the pet must not leave its border.
const STEPS: f64 = 5.0;
/// Slower ones stand, faster ones take their window along.
const WALKS: std::ops::RangeInclusive<f64> = 20.0..=350.0;
/// The border behind a pet in a window that has gone ahead.
const BEHIND: i32 = 16;
/// The mouse is this near to a pet: a click must find it, and an empty window
/// lets the click through.
const NEAR: i32 = 40;
/// A second window that nobody needs for so long is given back.
const SPARE: std::time::Duration = std::time::Duration::from_secs(10);

impl Relay {
    fn look(&mut self, now: std::time::Instant, at: (i32, i32)) {
        let Some((then, from)) = self.seen else {
            self.seen = Some((now, at));
            return;
        };
        let time = now.saturating_duration_since(then).as_secs_f64();
        if time >= 0.05 {
            // Nobody has looked for a while: it did not move all that time.
            let known = if time < 0.4 { 1.0 / time } else { 0.0 };
            self.speed = (
                f64::from(at.0 - from.0) * known,
                f64::from(at.1 - from.1) * known,
            );
            self.seen = Some((now, at));
        }
    }

    /// Whether the pet walks out of its border before two windows could have
    /// changed places.
    fn wanted(&self, inset: (i32, i32), room: i32, hold: std::time::Duration) -> bool {
        let fast = self.speed.0.abs().max(self.speed.1.abs());
        WALKS.contains(&fast)
            && [(self.speed.0, inset.0), (self.speed.1, inset.1)]
                .iter()
                .any(|&(speed, inset)| {
                    let left = if speed > 0.0 { 2 * room - inset } else { inset };
                    let way = speed.abs() * hold.as_secs_f64() * STEPS;
                    speed.abs() >= *WALKS.start() && f64::from(left) <= way.max(12.0) + 4.0
                })
    }

    /// Where a window goes for a pet at `at`: most of the border ahead of it.
    fn ahead(&self, at: (i32, i32), room: i32) -> (i32, i32) {
        let place = |at: i32, speed: f64| {
            if speed >= *WALKS.start() {
                at - BEHIND
            } else if speed <= -*WALKS.start() {
                at - (2 * room - BEHIND)
            } else {
                at - room
            }
        };
        (place(at.0, self.speed.0), place(at.1, self.speed.1))
    }
}
/// Of the border, in pixels: a pet walks a second or so without its window.
const ROOM: i32 = 64;

/// Along one axis: where the window goes for a canvas at `at`, and where the
/// canvas is in it then. The window goes no farther than it must.
///
/// Windows does not show a new place and a new picture of a window at the same
/// moment. If the window went to the middle at once, with the canvas moved back
/// inside it, one frame would show the pet a whole border away. This way each
/// of the two is on the way from the old place to the new one.
fn follow(at: i32, window: i32, room: i32) -> (i32, i32) {
    let inset = (at - window).clamp(0, 2 * room);
    (at - inset, inset)
}

impl NativeHost {
    pub fn choose_body_color(&self, initial: u32) -> Option<u32> {
        use windows_sys::Win32::UI::Controls::Dialogs::*;
        let convert = |rgb: u32| ((rgb & 255) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 255);
        let mut custom = [0xFFFFFFu32; 16];
        for (slot, (_, _, rgb)) in custom.iter_mut().zip(crate::palette::PRESETS.iter()) {
            *slot = convert(*rgb);
        }
        let mut dialog = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.state.hwnd,
            rgbResult: convert(initial),
            lpCustColors: custom.as_mut_ptr(),
            Flags: CC_FULLOPEN | CC_RGBINIT | CC_ANYCOLOR,
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: owner is a live native window; custom colors and dialog
        // storage remain valid until this synchronous OS dialog returns.
        (unsafe { ChooseColorW(&mut dialog) } != 0).then(|| convert(dialog.rgbResult))
    }
    pub fn new(title: &str, width: i32, height: i32) -> Result<Self, String> {
        ensure_class()?;
        if width <= 0 || height <= 0 {
            return Err("window dimensions must be positive".into());
        }
        let mut state = Box::new(HostState {
            events: Mutex::new(Vec::new()),
            menu_state: Mutex::new(MenuState::default()),
            dragging: AtomicBool::new(false),
            visible: AtomicBool::new(false),
            hwnd: null_mut(),
            first: null_mut(),
        });
        let hinst = unsafe { GetModuleHandleW(null()) };
        if hinst.is_null() {
            return Err(last_error("GetModuleHandleW"));
        }
        let title = wide(title);
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS_NAME.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                width,
                height,
                null_mut(),
                null_mut(),
                hinst,
                (&mut *state as *mut HostState).cast(),
            )
        };
        if hwnd.is_null() {
            return Err(last_error("CreateWindowExW"));
        }
        state.hwnd = hwnd;
        Ok(Self {
            state,
            dc: null_mut(),
            bitmap: null_mut(),
            old_bitmap: null_mut(),
            dib: null_mut(),
            dib_size: (0, 0),
            room: 0,
            inset: (0, 0),
            drawn: None,
            spare: None,
            relay: Relay::default(),
            single: false,
        })
    }

    pub fn hwnd(&self) -> HWND {
        self.state.hwnd
    }

    /// The second window, while there is one, see `Relay`. For tests.
    #[doc(hidden)]
    pub fn second_hwnd(&self) -> Option<HWND> {
        self.spare.as_ref().map(|spare| spare.hwnd())
    }

    /// Make this host visible to UI inspection tools without activating it.
    /// The default host remains a tool window; callers must opt in explicitly.
    pub fn expose_for_inspection(&self) -> Result<(), String> {
        unsafe {
            let mut style = GetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE);
            style &= !(WS_EX_TOOLWINDOW as isize);
            style |= WS_EX_APPWINDOW as isize;
            SetLastError(0);
            let previous = SetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE, style);
            let error = GetLastError();
            if previous == 0 && error != 0 {
                return Err(format!("SetWindowLongPtrW(GWL_EXSTYLE) failed ({error})"));
            }
            if SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            ) == 0
            {
                return Err(last_error("SetWindowPos(SWP_FRAMECHANGED)"));
            }
        }
        Ok(())
    }

    /// Make this overlay ignore pointer input while remaining visible and topmost.
    /// Intended for cosmetic overlays that must never block the foreign window.
    pub fn set_input_transparent(&self) -> Result<(), String> {
        unsafe {
            let mut style = GetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE);
            style |= (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
            SetLastError(0);
            let previous = SetWindowLongPtrW(self.state.hwnd, GWL_EXSTYLE, style);
            let error = GetLastError();
            if previous == 0 && error != 0 {
                return Err(format!("SetWindowLongPtrW(GWL_EXSTYLE) failed ({error})"));
            }
            if SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            ) == 0
            {
                return Err(last_error("SetWindowPos(SWP_FRAMECHANGED)"));
            }
        }
        Ok(())
    }

    pub fn take_events(&self) -> Vec<InputEvent> {
        self.state
            .events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect()
    }
    pub fn set_visible(&mut self, visible: bool) {
        if !change_visibility(&self.state.visible, visible) {
            return;
        }
        if !visible {
            self.stop_relay();
        }
        unsafe {
            ShowWindow(
                self.state.hwnd,
                if visible { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
    }
    /// For a canvas of this size.
    pub fn set_size(&mut self, width: i32, height: i32) -> Result<(), String> {
        if width <= 0 || height <= 0 {
            return Err("window dimensions must be positive".into());
        }
        // Whatever Windows makes of the picture it has: the next one is whole.
        self.dib_size = (0, 0);
        self.stop_relay();
        if unsafe {
            SetWindowPos(
                self.state.hwnd,
                null_mut(),
                0,
                0,
                width + 2 * self.room,
                height + 2 * self.room,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        } == 0
        {
            Err(last_error("SetWindowPos"))
        } else {
            Ok(())
        }
    }
    pub fn set_menu_state(&self, menu_state: MenuState) {
        *self
            .state
            .menu_state
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = menu_state;
    }

    /// Give the window an empty border. To move a window costs Windows ten times
    /// as much as to paint a pet, so with a border the pet walks inside the
    /// window, and the window follows every now and then. Nobody can see or
    /// click the border.
    pub fn with_room(mut self) -> Result<Self, String> {
        let [_, size] = self.place()?;
        self.room = ROOM;
        self.set_size(size.0, size.1)?;
        Ok(self)
    }

    /// Where the window is, and how large.
    fn place(&self) -> Result<[(i32, i32); 2], String> {
        // SAFETY: the window is ours and the rectangle outlives the call.
        unsafe {
            let mut rect: RECT = zeroed();
            if GetWindowRect(self.state.hwnd, &mut rect) == 0 {
                return Err(last_error("GetWindowRect"));
            }
            let size = (rect.right - rect.left, rect.bottom - rect.top);
            Ok([(rect.left, rect.top), size])
        }
    }

    /// Present one premultiplied BGRA canvas at physical desktop coordinate `(x,y)`.
    pub fn present(&mut self, pixels: &[u32], x: i32, y: i32) -> Result<(), String> {
        let everything = Area {
            left: 0,
            top: 0,
            right: usize::MAX,
            bottom: usize::MAX,
        };
        self.present_changed(pixels, Some(everything), x, y)
            .map(drop)
    }

    /// The same for a canvas that differs from the one before in `changed` only,
    /// or not at all. Tells whether there was anything to do.
    pub fn present_changed(
        &mut self,
        pixels: &[u32],
        changed: Option<Area>,
        x: i32,
        y: i32,
    ) -> Result<bool, String> {
        if self.room == 0 {
            return self.paint(pixels, changed, x, y);
        }
        let now = std::time::Instant::now();
        self.relay.look(now, (x, y));
        if self.advance_relay(now, (x, y), pixels).is_err() {
            // It only saves time; the pet goes on with one window.
            self.stop_relay();
            self.single = true;
        }
        let mut done = false;
        if !matches!(self.relay.step, Step::Alone | Step::Behind) {
            done |= self.paint(pixels, changed, x, y)?;
        }
        if !matches!(self.relay.step, Step::Rest | Step::Ahead) {
            if let Some(Err(_)) = self
                .spare
                .as_mut()
                .map(|spare| spare.paint(pixels, changed, x, y))
            {
                self.stop_relay();
                self.single = true;
                return self.paint(pixels, changed, x, y);
            }
            done = true;
        }
        Ok(done)
    }

    fn advance_relay(
        &mut self,
        now: std::time::Instant,
        at: (i32, i32),
        pixels: &[u32],
    ) -> Result<(), String> {
        let since = self.relay.since.map(|at| now.saturating_duration_since(at));
        if self.relay.step == Step::Rest {
            // Before its first picture, or with a new size, there is no border.
            let ready = self.drawn.is_some()
                && !self.single
                && !self.state.dragging.load(Ordering::Relaxed)
                // The second window has just been emptied. It must be so on the
                // screen, too, before it goes anywhere.
                && since.is_none_or(|since| since >= self.relay.hold)
                && self.relay.wanted(self.inset, self.room, self.relay.hold.max(HOLD))
                && !self.mouse_is_near(at)
                && self.dib_size == self.place()?[1]
                // Painted twice, that would be darker for a moment.
                && pixels.iter().all(|pixel| matches!(pixel >> 24, 0 | 255));
            if ready {
                self.relay.hold = two_pictures();
                let to = self.relay.ahead(at, self.room);
                let first = self.state.hwnd;
                self.spare()?.go(to, Some(first))?;
            } else {
                if self.spare.is_some() && since.is_none_or(|since| since >= SPARE) {
                    self.spare = None;
                }
                return Ok(());
            }
        } else if since.is_some_and(|since| since < self.relay.hold) {
            return Ok(());
        } else {
            // It has turned round meanwhile: the empty window goes once more.
            let to = self.relay.ahead(at, self.room);
            let empty = match self.relay.step {
                Step::Ahead => self.spare.as_deref_mut(),
                Step::Behind => Some(&mut *self),
                _ => None,
            };
            if let Some(empty) = empty {
                if !empty.reaches(at)? {
                    empty.go(to, None)?;
                    self.relay.since = Some(now);
                    return Ok(());
                }
            }
        }
        self.relay.since = Some(now);
        self.relay.step = match self.relay.step {
            Step::Rest => Step::Ahead,
            Step::Ahead => Step::Takeover,
            Step::Takeover => {
                self.blank()?;
                Step::Alone
            }
            Step::Alone => {
                self.go(self.relay.ahead(at, self.room), None)?;
                Step::Behind
            }
            Step::Behind => Step::Return,
            Step::Return => {
                if let Some(spare) = &mut self.spare {
                    spare.blank()?;
                }
                Step::Rest
            }
        };
        Ok(())
    }

    fn mouse_is_near(&self, (x, y): (i32, i32)) -> bool {
        let (width, height) = (
            self.dib_size.0 - 2 * self.room,
            self.dib_size.1 - 2 * self.room,
        );
        cursor_position().is_some_and(|mouse| {
            let (left, top) = (f64::from(x - NEAR), f64::from(y - NEAR));
            let (right, bottom) = (f64::from(x + width + NEAR), f64::from(y + height + NEAR));
            (left..right).contains(&mouse.x) && (top..bottom).contains(&mouse.y)
        })
    }

    /// The first window is the only one again; its next picture is whole.
    fn stop_relay(&mut self) {
        self.spare = None;
        self.relay = Relay::default();
        self.dib_size = (0, 0);
    }

    fn spare(&mut self) -> Result<&mut Self, String> {
        if self.spare.is_none() {
            let size = self.place()?[1];
            let mut spare = Self::new("", size.0, size.1)?;
            spare.room = self.room;
            // The menu, clicks and drags belong to the first window.
            spare.state.first = self.state.hwnd;
            spare.resize_dib(size.0, size.1)?;
            spare.update(None, None, true)?;
            spare.set_visible(true);
            self.spare = Some(Box::new(spare));
        }
        self.spare.as_deref_mut().ok_or("no second window".into())
    }

    /// Show nothing, wherever the window is.
    fn blank(&mut self) -> Result<(), String> {
        let Some(area) = self.drawn.take().map(|area| area.shifted(self.inset)) else {
            return Ok(());
        };
        self.write(area, None);
        self.update(Some(area), None, false)
    }

    /// Whether a canvas there fits into the window as it stands.
    fn reaches(&self, at: (i32, i32)) -> Result<bool, String> {
        let [window, _] = self.place()?;
        let fits = |at: i32| (0..=2 * self.room).contains(&at);
        Ok(fits(at.0 - window.0) && fits(at.1 - window.1))
    }

    /// Move the empty window, behind this other one if it is given.
    fn go(&mut self, to: (i32, i32), behind: Option<HWND>) -> Result<(), String> {
        let order = if behind.is_some() { 0 } else { SWP_NOZORDER };
        // SAFETY: both windows are ours; only place and order change.
        let moved = unsafe {
            SetWindowPos(
                self.state.hwnd,
                behind.unwrap_or(null_mut()),
                to.0,
                to.1,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | order,
            )
        };
        if moved == 0 {
            Err(last_error("SetWindowPos"))
        } else {
            Ok(())
        }
    }

    /// Paint into this window, which goes along if it has to.
    fn paint(
        &mut self,
        pixels: &[u32],
        changed: Option<Area>,
        x: i32,
        y: i32,
    ) -> Result<bool, String> {
        let [window, size] = self.place()?;
        let (width, height) = (size.0 - 2 * self.room, size.1 - 2 * self.room);
        if width <= 0 || height <= 0 || pixels.len() < width as usize * height as usize {
            return Err("pixel buffer is smaller than the host window".into());
        }
        let width = width as usize;
        let pixels = &pixels[..width * height as usize];
        let fresh = self.dib_size != size;
        if fresh {
            self.resize_dib(size.0, size.1)?;
            self.drawn = None;
        }
        // A window without a picture yet begins with the canvas in the middle.
        let start = if fresh {
            (x - self.room, y - self.room)
        } else {
            window
        };
        let (left, right) = follow(x, start.0, self.room);
        let (top, down) = follow(y, start.1, self.room);
        let (target, inset) = ((left, top), (right, down));
        let shifted = fresh || inset != self.inset || self.drawn.is_none();
        let changed = changed
            .map(|area| Area {
                right: area.right.min(width),
                bottom: area.bottom.min(height as usize),
                ..area
            })
            .filter(|area| area.left < area.right && area.top < area.bottom);
        let dirty = if shifted {
            let old = self.drawn.map(|area| area.shifted(self.inset));
            if let Some(area) = old {
                self.write(area, None);
            }
            self.inset = inset;
            self.drawn = Area::used(pixels, width);
            let new = self.drawn.map(|area| area.shifted(inset));
            if let (Some(area), Some(at)) = (self.drawn, new) {
                self.write(at, Some((pixels, width, area)));
            }
            match (old, new) {
                (Some(old), Some(new)) => Some(old.and(new)),
                (old, new) => old.or(new),
            }
        } else if let Some(area) = changed {
            let at = area.shifted(inset);
            self.write(at, Some((pixels, width, area)));
            self.drawn = Some(self.drawn.map_or(area, |drawn| drawn.and(area)));
            Some(at)
        } else {
            None
        };
        let moves = target != window;
        if dirty.is_none() && !moves && !fresh {
            return Ok(false);
        }
        let dst = POINT {
            x: target.0,
            y: target.1,
        };
        let dst: *const POINT = &dst;
        if dirty.is_none() && !fresh {
            // Without a picture Windows moves the one it has.
            // SAFETY: only the position is given.
            let moved = unsafe {
                let (window, no_size, no_blend) = (self.state.hwnd, null(), null());
                UpdateLayeredWindow(
                    window,
                    null_mut(),
                    dst,
                    no_size,
                    null_mut(),
                    null(),
                    0,
                    no_blend,
                    0,
                )
            };
            return if moved == 0 {
                Err(last_error("UpdateLayeredWindow"))
            } else {
                Ok(true)
            };
        }
        self.update(dirty, moves.then_some(target), fresh)?;
        Ok(true)
    }

    /// Hand the bitmap to Windows: this part of it, or all if it is `whole`.
    fn update(
        &mut self,
        dirty: Option<Area>,
        to: Option<(i32, i32)>,
        whole: bool,
    ) -> Result<(), String> {
        let size = self.dib_size;
        let to = to.map(|(x, y)| POINT { x, y });
        let dst: *const POINT = to.as_ref().map_or(null(), |to| to);
        let src = POINT { x: 0, y: 0 };
        let sz = SIZE {
            cx: size.0,
            cy: size.1,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let part = dirty.map_or(unsafe { zeroed::<RECT>() }, |area| RECT {
            left: area.left as i32,
            top: area.top as i32,
            right: area.right as i32,
            bottom: area.bottom as i32,
        });
        let update = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            hdcDst: null_mut(),
            pptDst: dst,
            // Without the size a change that comes with a move is lost.
            psize: &sz,
            hdcSrc: self.dc,
            pptSrc: &src,
            crKey: 0,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: if whole { null() } else { &part },
        };
        // SAFETY: everything it points to lives until the call returns.
        if unsafe { UpdateLayeredWindowIndirect(self.state.hwnd, &update) } == 0 {
            return Err(last_error("UpdateLayeredWindowIndirect"));
        }
        Ok(())
    }

    /// Fill `to` of the bitmap with a part of a canvas of the given width, or
    /// with nothing.
    fn write(&mut self, to: Area, from: Option<(&[u32], usize, Area)>) {
        let (width, height) = (self.dib_size.0 as usize, self.dib_size.1 as usize);
        assert!(to.right <= width && to.bottom <= height && !self.dib.is_null());
        for row in 0..to.bottom - to.top {
            // SAFETY: resize_dib made a writable top-down bitmap of this size, 32
            // bits a pixel; `to` is within it, and GDI is not drawing on it.
            let line = unsafe {
                let start = self.dib.cast::<u32>().add((to.top + row) * width + to.left);
                std::slice::from_raw_parts_mut(start, to.right - to.left)
            };
            match from {
                Some((pixels, width, area)) => {
                    let start = (area.top + row) * width + area.left;
                    line.copy_from_slice(&pixels[start..start + line.len()]);
                }
                None => line.fill(0),
            }
        }
    }

    fn resize_dib(&mut self, width: i32, height: i32) -> Result<(), String> {
        unsafe {
            if !self.dc.is_null() {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.dc, self.old_bitmap);
                    self.old_bitmap = null_mut();
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                    self.bitmap = null_mut();
                }
                DeleteDC(self.dc);
                self.dc = null_mut();
                self.dib = null_mut();
                self.dib_size = (0, 0);
            }
            let screen = GetDC(null_mut());
            if screen.is_null() {
                return Err(last_error("GetDC"));
            }
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            if dc.is_null() {
                return Err(last_error("CreateCompatibleDC"));
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                DeleteDC(dc);
                return Err(last_error("CreateDIBSection"));
            }
            let old = SelectObject(dc, bitmap);
            if old.is_null() || old as isize == GDI_ERROR as isize {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return Err(last_error("SelectObject"));
            }
            self.dc = dc;
            self.bitmap = bitmap;
            self.old_bitmap = old;
            self.dib = bits;
            self.dib_size = (width, height);
        }
        Ok(())
    }

    pub fn pump() -> bool {
        unsafe {
            let mut msg: MSG = zeroed();
            let mut running = true;
            for _ in 0..MAX_MESSAGES_PER_PUMP {
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                    break;
                }
                if msg.message == WM_QUIT {
                    running = false;
                    break;
                }
                if crate::preferences::preprocess_message(&msg) {
                    continue;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            running
        }
    }

    pub fn wait(milliseconds: u32) {
        unsafe {
            MsgWaitForMultipleObjects(0, null(), 0, milliseconds, QS_ALLINPUT);
        }
    }

    /// Wait for a frame deadline while still waking for native input. Uses a
    /// per-call high-resolution waitable timer when Windows supports it.
    pub fn wait_precise(duration: std::time::Duration) {
        let ticks = duration.as_nanos().saturating_add(99) / 100;
        if ticks == 0 {
            return;
        }
        unsafe {
            // CREATE_WAITABLE_TIMER_HIGH_RESOLUTION is available on newer
            // Windows builds; older builds reject the flag and use the legacy wait.
            let timer = CreateWaitableTimerExW(
                null(),
                null(),
                0x2,
                TIMER_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
            );
            if timer.is_null() {
                Self::wait(wait_millis_ceil(duration));
                return;
            }
            struct TimerGuard(HANDLE);
            impl Drop for TimerGuard {
                fn drop(&mut self) {
                    unsafe {
                        CloseHandle(self.0);
                    }
                }
            }
            let _guard = TimerGuard(timer);
            let due = -(ticks.min(i64::MAX as u128) as i64);
            if SetWaitableTimer(timer, &due, 0, None, null(), 0) == 0 {
                Self::wait(wait_millis_ceil(duration));
                return;
            }
            MsgWaitForMultipleObjects(1, &timer, 0, INFINITE, QS_ALLINPUT);
        }
    }
}

fn change_visibility(current: &AtomicBool, visible: bool) -> bool {
    current.swap(visible, Ordering::Relaxed) != visible
}

fn enqueue_pointer_end(
    captured: &AtomicBool,
    events: &Mutex<Vec<InputEvent>>,
    event: impl FnOnce() -> InputEvent,
) {
    if captured.swap(false, Ordering::Relaxed) {
        events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(event());
    }
}

fn enqueue_pointer_move(events: &mut Vec<InputEvent>, point: Vec2) {
    if let Some(InputEvent::PointerMove(last)) = events.last_mut() {
        *last = point;
    } else {
        events.push(InputEvent::PointerMove(point));
    }
}

impl Drop for NativeHost {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_null() {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.dc, self.old_bitmap);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.dc);
            }
            if !self.state.hwnd.is_null() && IsWindow(self.state.hwnd) != 0 {
                DestroyWindow(self.state.hwnd);
            }
        }
    }
}

fn wait_millis_ceil(duration: std::time::Duration) -> u32 {
    duration
        .as_millis()
        .saturating_add(u128::from(
            !duration.subsec_nanos().is_multiple_of(1_000_000),
        ))
        .min(u32::MAX as u128) as u32
}

/// Returns an owned icon; the caller must destroy it after its window closes.
pub(crate) unsafe fn application_icon(size: i32) -> HICON {
    icon_from_ico(APPLICATION_ICON, size)
}

unsafe fn icon_from_ico(ico: &[u8], requested: i32) -> HICON {
    // ICO directory entries point at RT_ICON-compatible payloads. The checked-in
    // icon includes PNG-compressed frames, supported by Windows Vista and newer.
    if ico.len() < 6 || ico[0..4] != [0, 0, 1, 0] {
        return null_mut();
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let directory_end = match 6usize.checked_add(count.saturating_mul(16)) {
        Some(end) if end <= ico.len() => end,
        _ => return null_mut(),
    };
    let mut selected: Option<(usize, usize, usize)> = None;
    for entry in ico[6..directory_end].as_chunks::<16>().0 {
        let width = if entry[0] == 0 {
            256
        } else {
            entry[0] as usize
        };
        let height = if entry[1] == 0 {
            256
        } else {
            entry[1] as usize
        };
        let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        if width >= 32
            && height >= 32
            && offset >= directory_end
            && offset.checked_add(size).is_some_and(|end| end <= ico.len())
            && selected.is_none_or(|(_, _, best): (usize, usize, usize)| width * height > best)
        {
            selected = Some((offset, size, width * height));
        }
    }
    let Some((offset, size, _)) = selected else {
        return null_mut();
    };
    CreateIconFromResourceEx(
        ico[offset..offset + size].as_ptr(),
        size as u32,
        1,
        0x0003_0000,
        requested,
        requested,
        LR_DEFAULTCOLOR,
    )
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam as *const CREATESTRUCTW;
        // SAFETY: Windows sends WM_NCCREATE synchronously from CreateWindowExW with
        // its CREATESTRUCTW pointer in LPARAM; lpCreateParams is our still-live Box.
        if !cs.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        }
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HostState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    // SAFETY: NativeHost keeps HostState in a Box at a stable address until after
    // DestroyWindow returns in Drop. The callback only mutates its Mutex event queue.
    let state = &*ptr;
    if let Some(result) = crate::native_menu::message(msg, wparam, lparam) {
        return result;
    }
    if !state.first.is_null()
        && matches!(
            msg,
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_CONTEXTMENU
        )
    {
        return SendMessageW(state.first, msg, wparam, lparam);
    }
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => {
            state.dragging.store(true, Ordering::Relaxed);
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::PointerDown(cursor_point()));
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE if GetCapture() == hwnd => {
            enqueue_pointer_move(
                &mut state.events.lock().unwrap_or_else(|e| e.into_inner()),
                cursor_point(),
            );
            0
        }
        WM_LBUTTONUP => {
            enqueue_pointer_end(&state.dragging, &state.events, || {
                InputEvent::PointerUp(cursor_point())
            });
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            0
        }
        WM_CANCELMODE | WM_CAPTURECHANGED => {
            // The pointer is no longer ours. Its current desktop location
            // is not a release coordinate and must not throw or pet Claude.
            enqueue_pointer_end(&state.dragging, &state.events, || InputEvent::PointerCancel);
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            // Closes an open menu as well.
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDBLCLK => {
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::DoubleClick);
            0
        }
        WM_CONTEXTMENU => {
            // Copied: the frame loop does not run while the menu is open, but
            // nothing should have to rely on that.
            let menu = state
                .menu_state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let items = menu::pet_items(&menu);
            if let Some(command) = crate::native_menu::track(hwnd, &items, Some(menu.body_color)) {
                state
                    .events
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(InputEvent::Command(command));
            }
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xffff) as u16;
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::Command(id));
            0
        }
        WM_CLOSE => {
            state
                .events
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(InputEvent::Quit);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Tell the user something, or ask. True for "yes".
pub fn message(title: &str, text: &str, question: bool) -> bool {
    let style = if question {
        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2
    } else {
        MB_OK | MB_ICONINFORMATION
    };
    message_box(title, text, style) == IDYES
}

/// The program cannot go on.
pub fn error(title: &str, text: &str) {
    message_box(title, text, MB_OK | MB_ICONERROR);
}

fn message_box(title: &str, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let (title, text) = (wide(title), wide(text));
    // SAFETY: both nul-terminated buffers live for this synchronous call.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), style) }
}

/// Seconds since the local midnight at a moment given in seconds since the Unix
/// epoch, with the clock changes of the user's time zone.
pub fn local_seconds(unix: u64) -> u64 {
    local_time(unix).map_or(unix % (24 * 60 * 60), |local| {
        u64::from(local.wHour) * 3600 + u64::from(local.wMinute) * 60 + u64::from(local.wSecond)
    })
}

/// The battery of the computer, asked at most every few seconds.
pub fn battery() -> Option<crate::Battery> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    thread_local! {
        static LAST: std::cell::Cell<Option<(std::time::Instant, Option<crate::Battery>)>> =
            const { std::cell::Cell::new(None) };
    }
    if let Some((at, battery)) = LAST.get() {
        if at.elapsed() < std::time::Duration::from_secs(5) {
            return battery;
        }
    }
    // SAFETY: plain data, filled by the call.
    let battery = unsafe {
        let mut status: SYSTEM_POWER_STATUS = zeroed();
        if GetSystemPowerStatus(&mut status) == 0 {
            None
        } else {
            battery_of(
                status.ACLineStatus,
                status.BatteryFlag,
                status.BatteryLifePercent,
            )
        }
    };
    LAST.set(Some((std::time::Instant::now(), battery)));
    battery
}

/// What the three numbers of Windows say. 255 is "unknown", the flag 128 is
/// "there is no battery".
fn battery_of(line: u8, flag: u8, percent: u8) -> Option<crate::Battery> {
    if line == 255 || flag == 255 || flag & 128 != 0 || percent > 100 {
        return None;
    }
    Some(crate::Battery {
        percent,
        charging: line == 1,
    })
}

/// Month and day at such a moment, for the user. 0 and 0 if nobody knows.
pub fn local_date(unix: u64) -> (u16, u16) {
    local_time(unix).map_or((0, 0), |local| (local.wMonth, local.wDay))
}

fn local_time(unix: u64) -> Option<windows_sys::Win32::Foundation::SYSTEMTIME> {
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    /// 1970 in the 100 ns steps since 1601 that Windows counts.
    const UNIX_EPOCH: u64 = 116_444_736_000_000_000;
    let ticks = unix.saturating_mul(10_000_000).saturating_add(UNIX_EPOCH);
    let time = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    // SAFETY: plain data in and out; no zone means the user's own.
    unsafe {
        let (mut utc, mut local) = (zeroed(), zeroed());
        if FileTimeToSystemTime(&time, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local) == 0
        {
            return None;
        }
        Some(local)
    }
}

pub fn snapshot() -> World {
    unsafe {
        let mut world = World::default();
        world.windows.clear();
        world.work_areas.clear();
        world.work_areas = monitors().iter().map(|m| m.work).collect();
        if world.work_areas.is_empty() {
            world.work_areas.push(Rect::new(0.0, 0.0, 1920.0, 1040.0));
        }
        if let Some(cursor) = cursor_position() {
            world.cursor = cursor;
        }
        let mut last: LASTINPUTINFO = zeroed();
        last.cbSize = size_of::<LASTINPUTINFO>() as u32;
        if GetLastInputInfo(&mut last) != 0 {
            world.idle_seconds = (GetTickCount().wrapping_sub(last.dwTime) as f64) / 1000.0;
        }
        let mut list: Vec<WindowInfo> = Vec::new();
        world.windows_sampled_at = Some(std::time::Instant::now());
        EnumWindows(
            Some(enum_window),
            (&mut list as *mut Vec<WindowInfo>) as LPARAM,
        );
        list.reverse();
        world.windows = list;
        world.video_window = None;
        world
    }
}

// Auto-hide taskbars do not reliably change rcWork. Their visible geometry
// is the physical floor while they slide into view; never change shell settings.
fn clip_bottom_taskbar(mut work: Rect, full: Rect, bar: Rect) -> Rect {
    let visible_height = bar.bottom().min(full.bottom()) - bar.y.max(full.y);
    let overlap = bar.right().min(full.right()) - bar.x.max(full.x);
    if bar.is_valid()
        && visible_height > 4.0
        && overlap >= full.w * 0.5
        && bar.y >= full.bottom() - full.h * 0.3
        && bar.y > work.y + 100.0
        && bar.y < work.bottom()
    {
        work.h = bar.y - work.y;
    }
    work
}
unsafe fn visible_taskbars() -> Vec<Rect> {
    let mut bars = Vec::with_capacity(4);
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = wide(class);
        let mut previous = null_mut();
        for _ in 0..16 {
            let hwnd = FindWindowExW(null_mut(), previous, class.as_ptr(), null());
            if hwnd.is_null() || hwnd == previous {
                break;
            }
            previous = hwnd;
            let mut rect: RECT = zeroed();
            if IsWindowVisible(hwnd) != 0 && GetWindowRect(hwnd, &mut rect) != 0 {
                bars.push(Rect::new(
                    rect.left as f64,
                    rect.top as f64,
                    (rect.right - rect.left) as f64,
                    (rect.bottom - rect.top) as f64,
                ));
            }
        }
    }
    bars
}

/// Connected monitors in enumeration order, with work areas as the app uses them.
pub fn monitors() -> Vec<crate::displays::Monitor> {
    let mut found: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only receives `found`, which outlives the call.
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(enum_monitor),
            (&mut found as *mut Vec<Monitor>) as LPARAM,
        );
    }
    let taskbars = unsafe { visible_taskbars() };
    let rect = |r: RECT| {
        Rect::new(
            r.left as f64,
            r.top as f64,
            (r.right - r.left) as f64,
            (r.bottom - r.top) as f64,
        )
    };
    found
        .iter()
        .map(|m| {
            let full = rect(m.full);
            let (mut dpi_x, mut dpi_y) = (0, 0);
            // SAFETY: the handle comes from the enumeration above; both outputs are live.
            if unsafe { GetDpiForMonitor(m.handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
                != S_OK
            {
                dpi_x = 0;
            }
            crate::displays::Monitor {
                full,
                work: taskbars.iter().fold(rect(m.work), |work, &bar| {
                    clip_bottom_taskbar(work, full, bar)
                }),
                primary: m.primary,
                dpi: dpi_x,
            }
        })
        .collect()
}

/// Where a window really is, for `--desktop-probe`.
pub struct PlacedWindow {
    /// Bounds from the desktop compositor in physical pixels. Unlike
    /// `GetWindowRect`, these are not adjusted for the caller's DPI awareness.
    pub frame: Rect,
    /// Full rectangle of the monitor Windows assigns the window to.
    pub monitor: Rect,
    pub dpi: u32,
}

/// Where `host` really is on the desktop.
pub fn placed_window(host: &NativeHost) -> Result<PlacedWindow, String> {
    let hwnd = host.hwnd();
    let rect = |r: RECT| {
        Rect::new(
            r.left as f64,
            r.top as f64,
            (r.right - r.left) as f64,
            (r.bottom - r.top) as f64,
        )
    };
    // SAFETY: the window is alive while `host` is borrowed; the output
    // structures are live and their sizes are passed.
    unsafe {
        let mut frame: RECT = zeroed();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut frame as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        ) != S_OK
        {
            return Err("DwmGetWindowAttribute failed".into());
        }
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return Err("GetMonitorInfoW failed".into());
        }
        Ok(PlacedWindow {
            frame: rect(frame),
            monitor: rect(info.rcMonitor),
            dpi: GetDpiForWindow(hwnd),
        })
    }
}

/// DPI awareness of the calling thread, as a stable report string.
pub fn dpi_awareness() -> &'static str {
    // SAFETY: both calls only inspect awareness context handles.
    unsafe {
        let current = GetThreadDpiAwarenessContext();
        [
            (DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, "per-monitor-v2"),
            (DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, "per-monitor"),
            (DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, "system"),
            (DPI_AWARENESS_CONTEXT_UNAWARE, "unaware"),
        ]
        .into_iter()
        .find(|&(context, _)| AreDpiAwarenessContextsEqual(current, context) != 0)
        .map_or("unknown", |(_, name)| name)
    }
}

/// Windows `major.minor`, build and update revision from the registry.
pub fn windows_version() -> (String, u32, u32) {
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let number = |name: &str| {
        let name = wide(name);
        let mut value = 0u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: the output buffer is a u32 and `size` states its length.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut value as *mut u32).cast(),
                &mut size,
            )
        };
        if status == 0 {
            value
        } else {
            0
        }
    };
    let build = {
        let name = wide("CurrentBuildNumber");
        let mut text = [0u16; 16];
        let mut size = size_of_val(&text) as u32;
        // SAFETY: the output buffer and its byte length match.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                text.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let length = text.iter().position(|&c| c == 0).unwrap_or(0);
        if status == 0 {
            String::from_utf16_lossy(&text[..length])
                .parse()
                .unwrap_or(0)
        } else {
            0
        }
    };
    let version = format!(
        "{}.{}",
        number("CurrentMajorVersionNumber"),
        number("CurrentMinorVersionNumber")
    );
    (version, build, number("UBR"))
}

struct Monitor {
    handle: HMONITOR,
    work: RECT,
    full: RECT,
    primary: bool,
}
unsafe extern "system" fn enum_monitor(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    // SAFETY: EnumDisplayMonitors invokes this callback synchronously with the
    // address of the caller-owned Vec<Monitor> supplied as dwData.
    if GetMonitorInfoW(h, &mut info) != 0 {
        (*(data as *mut Vec<Monitor>)).push(Monitor {
            handle: h,
            primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
            work: info.rcWork,
            full: info.rcMonitor,
        });
    }
    1
}
unsafe extern "system" fn enum_window(hwnd: HWND, data: LPARAM) -> BOOL {
    // SAFETY: EnumWindows invokes this callback synchronously with the address of
    // the caller-owned Vec<WindowInfo> supplied as lParam.
    let vec = &mut *(data as *mut Vec<WindowInfo>);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == GetCurrentProcessId() {
        return 1;
    }
    // Dialogs belong to another window and are windows all the same. What has no
    // title bar is a menu, a tip or a shadow.
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    if !GetWindow(hwnd, GW_OWNER).is_null() && style & WS_CAPTION != WS_CAPTION {
        return 1;
    }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex & WS_EX_TOOLWINDOW != 0 {
        return 1;
    }
    let mut class_buf = [0u16; 128];
    let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    let class = String::from_utf16_lossy(&class_buf[..class_len.max(0) as usize]);
    let is_file_manager = matches!(class.as_str(), "CabinetWClass" | "ExploreWClass");
    if matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return 1;
    }
    let mut cloaked = 0u32;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        &mut cloaked as *mut _ as *mut c_void,
        size_of::<u32>() as u32,
    ) == S_OK
        && cloaked != 0
    {
        return 1;
    }
    let mut rect: RECT = zeroed();
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        &mut rect as *mut _ as *mut c_void,
        size_of::<RECT>() as u32,
    ) != S_OK
        && GetWindowRect(hwnd, &mut rect) == 0
    {
        return 1;
    }
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return 1;
    }
    let len = GetWindowTextLengthW(hwnd);
    let mut title_buf = vec![0u16; (len.max(0) as usize) + 1];
    GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
    let title = String::from_utf16_lossy(
        &title_buf[..title_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(title_buf.len())],
    );
    let active = GetForegroundWindow() == hwnd;
    let mut fullscreen = false;
    if active && unsafe { IsZoomed(hwnd) } == 0 {
        let mut mons = Vec::<Monitor>::new();
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(enum_monitor),
            (&mut mons as *mut Vec<Monitor>) as LPARAM,
        );
        // A maximized window may cover the monitor when taskbar auto-hide is
        // enabled. Treat only borderless popup windows as fullscreen candidates.
        let borderless =
            style & (WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) == 0;
        fullscreen = borderless
            && mons.iter().any(|m| {
                (rect.left - m.full.left).abs() <= 2
                    && (rect.top - m.full.top).abs() <= 2
                    && (rect.right - m.full.right).abs() <= 2
                    && (rect.bottom - m.full.bottom).abs() <= 2
            });
    }
    vec.push(WindowInfo {
        id: hwnd as usize,
        rect: Rect::new(
            rect.left as f64,
            rect.top as f64,
            (rect.right - rect.left) as f64,
            (rect.bottom - rect.top) as f64,
        ),
        title,
        active,
        fullscreen,
        is_file_manager,
        is_desktop_icon: false,
    });
    1
}

fn ensure_class() -> Result<(), String> {
    CLASS
        .get_or_init(|| unsafe {
            let hinst = GetModuleHandleW(null());
            if hinst.is_null() {
                return Err(last_error("GetModuleHandleW"));
            }
            let wc = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: CLASS_NAME.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                let e = GetLastError();
                if e != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(format!("RegisterClassW failed ({e})"));
                }
            }
            Ok(())
        })
        .clone()
}
/// Current pointer position in physical desktop pixels. This is one cheap
/// call, unlike `snapshot`, so the frame loop reads it on every pass: a pet
/// hanging from the cursor must follow it at the render rate, not at the
/// window-enumeration rate.
pub fn cursor_position() -> Option<Vec2> {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        (GetCursorPos(&mut p) != 0).then(|| Vec2::new(p.x as f64, p.y as f64))
    }
}
fn cursor_point() -> Vec2 {
    cursor_position().unwrap_or_default()
}
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
pub(crate) fn last_error(api: &str) -> String {
    format!("{api} failed ({})", unsafe { GetLastError() })
}

#[cfg(test)]
mod tests {
    use super::{
        change_visibility, enqueue_pointer_move, follow, wait_millis_ceil, InputEvent, ROOM,
    };
    use crate::Vec2;
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    #[test]
    fn a_click_on_the_second_window_reaches_the_first() {
        use super::*;
        let mut host = NativeHost::new("Mascot click test", 32, 32)
            .and_then(NativeHost::with_room)
            .unwrap();
        let spare = host.spare().unwrap().hwnd();
        // SAFETY: both windows belong to this thread and are alive.
        unsafe {
            let style = GetWindowLongPtrW(spare, GWL_EXSTYLE);
            assert_eq!(style & WS_EX_TRANSPARENT as isize, 0, "clicks fall through");
            SendMessageW(spare, WM_LBUTTONDOWN, 0, 0);
            assert_eq!(GetCapture(), host.hwnd());
            SendMessageW(host.hwnd(), WM_LBUTTONUP, 0, 0);
        }
        let events = host.take_events();
        assert!(matches!(
            events.as_slice(),
            [InputEvent::PointerDown(_), InputEvent::PointerUp(_)]
        ));
    }

    /// A frame may show the new place of a window with the old picture, or the
    /// other way round: also then the pet is between where it was and where it is.
    #[test]
    fn half_a_step_of_a_window_never_shows_a_pet_elsewhere() {
        let (mut at, mut window, mut inset) = (500, 500 - ROOM, ROOM);
        let mut luck = 5u64;
        for n in 0..20_000 {
            luck = luck.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let dice = (luck >> 33) as i32;
            // Steps, flights and jumps to somewhere else, to both sides.
            let far = [2, 30, 400][n / 50 % 3];
            let next = at + dice % (2 * far + 1) - far + [1, -1][n / 700 % 2];
            let (new_window, new_inset) = follow(next, window, ROOM);
            assert_eq!(new_window + new_inset, next);
            assert!((0..=2 * ROOM).contains(&new_inset));
            for shown in [new_window + inset, window + new_inset] {
                let between = at.min(next)..=at.max(next);
                assert!(between.contains(&shown), "{at} -> {next}: {shown}");
            }
            (at, window, inset) = (next, new_window, new_inset);
        }
    }

    #[test]
    fn captured_pointer_move_flood_is_coalesced_without_crossing_event_barriers() {
        let mut events = vec![InputEvent::PointerDown(Vec2::new(1.0, 2.0))];
        for n in 0..100_000 {
            enqueue_pointer_move(&mut events, Vec2::new(n as f64, 2.0));
        }
        assert_eq!(events.len(), 2, "a move flood should occupy one queue slot");
        assert_eq!(
            events[1],
            InputEvent::PointerMove(Vec2::new(99_999.0, 2.0)),
            "the latest cursor point must be retained"
        );

        events.push(InputEvent::PointerUp(Vec2::new(100_000.0, 2.0)));
        enqueue_pointer_move(&mut events, Vec2::new(100_001.0, 2.0));
        assert_eq!(events.len(), 4, "up events must remain ordering barriers");
        assert_eq!(events[2], InputEvent::PointerUp(Vec2::new(100_000.0, 2.0)));
        assert_eq!(
            events[3],
            InputEvent::PointerMove(Vec2::new(100_001.0, 2.0))
        );
    }

    #[test]
    fn capture_loss_is_not_a_release_and_duplicate_end_is_ignored() {
        use super::enqueue_pointer_end;
        let captured = AtomicBool::new(true);
        let events = std::sync::Mutex::new(vec![InputEvent::PointerDown(Vec2::default())]);
        enqueue_pointer_end(&captured, &events, || InputEvent::PointerCancel);
        enqueue_pointer_end(&captured, &events, || {
            panic!("a stale UP must not be sampled")
        });
        assert_eq!(
            events.into_inner().unwrap(),
            [
                InputEvent::PointerDown(Vec2::default()),
                InputEvent::PointerCancel
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn pump_returns_after_budget_with_thread_queue_messages_remaining() {
        use super::*;
        use std::sync::mpsc;
        use std::thread;

        let (thread_id_tx, thread_id_rx) = mpsc::channel();
        let (run_tx, run_rx) = mpsc::channel();
        let worker = thread::spawn(move || unsafe {
            let mut message: MSG = zeroed();
            // Force creation of this test thread's private message queue before
            // the parent thread posts any messages to it.
            PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE);
            thread_id_tx
                .send(windows_sys::Win32::System::Threading::GetCurrentThreadId())
                .unwrap();
            run_rx.recv().unwrap();

            let running = NativeHost::pump();
            let has_remaining = PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE) != 0;
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {}
            (running, has_remaining)
        });

        let thread_id = thread_id_rx.recv().unwrap();
        for _ in 0..512 {
            assert_ne!(
                unsafe { PostThreadMessageW(thread_id, WM_NULL, 0, 0) },
                0,
                "posting a message to the test thread should succeed"
            );
        }
        run_tx.send(()).unwrap();
        let (running, has_remaining) = worker.join().unwrap();
        assert!(running);
        assert!(
            has_remaining,
            "one pump call must leave queued messages for the next frame"
        );
    }

    #[test]
    fn visibility_calls_are_needed_only_when_state_changes() {
        let visible = AtomicBool::new(false);
        assert!(!change_visibility(&visible, false));
        assert!(change_visibility(&visible, true));
        assert!(!change_visibility(&visible, true));
        assert!(change_visibility(&visible, false));
    }

    #[test]
    fn wait_fallback_rounds_positive_submillisecond_remainders_up() {
        assert_eq!(wait_millis_ceil(Duration::from_nanos(1)), 1);
        assert_eq!(wait_millis_ceil(Duration::from_millis(1)), 1);
        assert_eq!(wait_millis_ceil(Duration::from_micros(1_001)), 2);
        assert_eq!(wait_millis_ceil(Duration::MAX), u32::MAX);
    }
}

#[cfg(test)]
mod taskbar_floor_tests {
    use super::*;
    #[test]
    fn visible_bottom_taskbar_clips_only_its_monitor_and_ignores_hidden_sliver() {
        let monitor = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 1078.0, 1920.0, 48.0)),
            monitor
        );
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 1032.0, 1920.0, 48.0)).bottom(),
            1032.0
        );
        let other = Rect::new(-1920.0, 0.0, 1920.0, 1080.0);
        assert_eq!(
            clip_bottom_taskbar(other, other, Rect::new(0.0, 1032.0, 1920.0, 48.0)),
            other
        );
        assert_eq!(
            clip_bottom_taskbar(monitor, monitor, Rect::new(0.0, 0.0, 48.0, 1080.0)),
            monitor
        );
    }
}
