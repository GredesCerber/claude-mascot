//! What the program needs from a Linux desktop, under the same names as in the
//! Windows `platform.rs`: windows of the pets, the mouse, and what is around.
use super::popup;
use super::preferences;
use super::x11::{said, wayland, x, X};
use crate::menu::{pet_items, MenuState};
use crate::render::Area;
use crate::{Rect, Vec2, WindowInfo, World};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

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

/// Always return to the frame loop, even if the mouse is faster.
const MOST_EVENTS: usize = 512;
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
/// The part of a window that takes clicks follows the pet this often.
const RESHAPE: Duration = Duration::from_millis(50);
/// A pet that something has covered comes back on top, but does not fight.
const RAISE: Duration = Duration::from_secs(2);
/// Fainter pixels than this let clicks through.
const FAINT: u32 = 32;

/// What has happened to one window since somebody asked.
#[derive(Default)]
struct Inbox {
    events: VecDeque<InputEvent>,
    menu: MenuState,
    /// Its picture is gone, or a part of it.
    exposed: bool,
    covered: bool,
    /// Where it is, while it is shown.
    place: Option<Rect>,
}

#[derive(Default)]
struct Desk {
    windows: HashMap<Window, Inbox>,
    /// The last press: where, when and on which window.
    pressed: Option<(Window, Instant, Vec2)>,
}

thread_local! {
    static DESK: RefCell<Desk> = RefCell::default();
}

fn inbox<T>(window: Window, with: impl FnOnce(&mut Inbox) -> T) -> Option<T> {
    DESK.with_borrow_mut(|desk| desk.windows.get_mut(&window).map(with))
}

pub fn initialize() -> Result<(), String> {
    x().map(drop)
}

/// The window of one pet.
pub struct NativeHost {
    x: Rc<X>,
    window: Window,
    pen: Gcontext,
    size: (usize, usize),
    at: Option<(i32, i32)>,
    visible: bool,
    /// Not all of the picture is in the window.
    stale: bool,
    /// The part that takes clicks belongs to an older picture.
    reshape: bool,
    /// What is not painted has been cut off, for want of a compositor.
    cut_off: bool,
    shaped: Option<Instant>,
    raised: Instant,
}

impl NativeHost {
    pub fn new(title: &str, width: i32, height: i32) -> Result<Self, String> {
        let x = x()?;
        let size = (width.max(1) as usize, height.max(1) as usize);
        let events = EventMask::BUTTON_PRESS
            | EventMask::BUTTON_RELEASE
            | EventMask::BUTTON_MOTION
            | EventMask::EXPOSURE
            | EventMask::VISIBILITY_CHANGE;
        let (window, pen) = x.window(title, (size.0 as u16, size.1 as u16), events)?;
        DESK.with_borrow_mut(|desk| desk.windows.insert(window, Inbox::default()));
        Ok(Self {
            x,
            window,
            pen,
            size,
            at: None,
            visible: false,
            stale: true,
            reshape: true,
            cut_off: false,
            shaped: None,
            raised: Instant::now(),
        })
    }

    /// Moving a window is cheap here: it needs no border and no second one.
    pub fn with_room(self) -> Result<Self, String> {
        Ok(self)
    }

    /// For screenshots; every tool can see these windows anyway.
    pub fn expose_for_inspection(&self) -> Result<(), String> {
        Ok(())
    }

    /// There is no color dialog of the system that every desktop has.
    pub fn choose_body_color(&self, _initial: u32) -> Option<u32> {
        None
    }

    pub fn take_events(&self) -> Vec<InputEvent> {
        inbox(self.window, |inbox| inbox.events.drain(..).collect()).unwrap_or_default()
    }

    pub fn set_menu_state(&self, menu: MenuState) {
        inbox(self.window, |inbox| inbox.menu = menu);
    }

    pub fn set_visible(&mut self, visible: bool) {
        if visible == self.visible {
            return;
        }
        self.visible = visible;
        self.stale = true;
        // An empty window goes up when its first picture is there.
        if !visible {
            let _ = self.x.conn.unmap_window(self.window);
            inbox(self.window, |inbox| inbox.place = None);
        }
        self.at = None;
    }

    pub fn set_size(&mut self, width: i32, height: i32) -> Result<(), String> {
        self.size = (width.max(1) as usize, height.max(1) as usize);
        self.stale = true;
        let size = ConfigureWindowAux::new()
            .width(self.size.0 as u32)
            .height(self.size.1 as u32);
        self.x
            .conn
            .configure_window(self.window, &size)
            .map(drop)
            .map_err(said("Could not resize a window"))
    }

    /// Show a premultiplied picture at `(x, y)` of the desktop. It differs from
    /// the one before in `changed` only, or not at all. Tells whether there was
    /// anything to do.
    pub fn present_changed(
        &mut self,
        pixels: &[u32],
        changed: Option<Area>,
        x: i32,
        y: i32,
    ) -> Result<bool, String> {
        let (width, height) = self.size;
        if pixels.len() != width * height {
            return Err("The picture has another size than its window".into());
        }
        let (exposed, covered) = inbox(self.window, |inbox| {
            inbox.place = Some(Rect::new(x.into(), y.into(), width as f64, height as f64));
            (std::mem::take(&mut inbox.exposed), inbox.covered)
        })
        .unwrap_or_default();
        self.stale |= exposed;
        if self.x.composited() == self.cut_off {
            self.cut_or_mend(pixels)?;
        }
        let failed = said("Could not show a pet");
        let appears = self.at.is_none();
        let mut done = false;
        if self.at != Some((x, y)) {
            let place = ConfigureWindowAux::new().x(x).y(y);
            self.x
                .conn
                .configure_window(self.window, &place)
                .map_err(&failed)?;
            self.at = Some((x, y));
            done = true;
        }
        if self.visible && appears {
            self.cut(pixels)?;
            self.x.conn.map_window(self.window).map_err(&failed)?;
            self.raise()?;
        }
        let area = if self.stale {
            Some((0, 0, width, height))
        } else {
            changed.map(|area| {
                (
                    area.left,
                    area.top,
                    area.right.min(width),
                    area.bottom.min(height),
                )
            })
        };
        if let Some(area) = area {
            if self.cut_off {
                self.cut(pixels)?;
            }
            self.x.paint((self.window, self.pen), pixels, width, area)?;
            self.stale = false;
            self.reshape = true;
            done = true;
        }
        if self.reshape && self.shaped.is_none_or(|at| at.elapsed() >= RESHAPE) {
            self.cut(pixels)?;
        }
        if covered && self.raised.elapsed() >= RAISE && !popup::is_open() {
            // Friends may stand in front of each other.
            if self.is_alone() {
                self.raise()?;
            }
            inbox(self.window, |inbox| inbox.covered = false);
        }
        Ok(done)
    }

    /// No other pet is where this one is.
    fn is_alone(&self) -> bool {
        DESK.with_borrow(|desk| {
            let Some(own) = desk.windows.get(&self.window).and_then(|w| w.place) else {
                return true;
            };
            !desk.windows.iter().any(|(window, other)| {
                *window != self.window
                    && other.place.is_some_and(|p| {
                        p.x < own.right()
                            && own.x < p.right()
                            && p.y < own.bottom()
                            && own.y < p.bottom()
                    })
            })
        })
    }

    /// A compositor has come or gone.
    fn cut_or_mend(&mut self, pixels: &[u32]) -> Result<(), String> {
        self.cut_off = !self.x.composited();
        self.stale = true;
        if self.cut_off {
            return self.cut(pixels);
        }
        self.x
            .conn
            .shape_mask(SO::SET, SK::BOUNDING, self.window, 0, 0, x11rb::NONE)
            .map(drop)
            .map_err(said("Could not show a pet"))
    }

    fn raise(&mut self) -> Result<(), String> {
        self.raised = Instant::now();
        let top = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
        self.x
            .conn
            .configure_window(self.window, &top)
            .map(drop)
            .map_err(said("Could not show a pet"))
    }

    /// Clicks beside the pet belong to whatever is behind it.
    fn cut(&mut self, pixels: &[u32]) -> Result<(), String> {
        self.reshape = false;
        self.shaped = Some(Instant::now());
        let rows = outline(pixels, self.size.0);
        let mut kinds = vec![SK::INPUT];
        if self.cut_off {
            kinds.push(SK::BOUNDING);
        }
        for kind in kinds {
            self.x
                .conn
                .shape_rectangles(
                    SO::SET,
                    kind,
                    ClipOrdering::UNSORTED,
                    self.window,
                    0,
                    0,
                    &rows,
                )
                .map_err(said("Could not cut out a pet"))?;
        }
        Ok(())
    }

    /// False if the desktop has gone.
    pub fn pump() -> bool {
        let Ok(x) = x() else { return false };
        for _ in 0..MOST_EVENTS {
            match x.conn.poll_for_event() {
                Ok(Some(event)) => {
                    if !popup::handle(&event) && !preferences::handle(&event) {
                        receive(&event);
                    }
                }
                Ok(None) => break,
                Err(_) => return false,
            }
        }
        popup::tick();
        x.conn.flush().is_ok()
    }

    pub fn wait(milliseconds: u32) {
        Self::wait_precise(Duration::from_millis(milliseconds.into()));
    }

    /// Until then, or until something happens.
    pub fn wait_precise(duration: Duration) {
        use std::os::fd::AsRawFd;
        let Ok(x) = x() else {
            return std::thread::sleep(duration);
        };
        let _ = x.conn.flush();
        if duration.is_zero() {
            return;
        }
        let mut wait = libc::pollfd {
            fd: x.conn.stream().as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let time = libc::timespec {
            tv_sec: duration.as_secs() as _,
            tv_nsec: duration.subsec_nanos() as _,
        };
        // SAFETY: one descriptor of a connection that lives as long as `x`, and
        // a time that outlives the call. No signal mask.
        unsafe {
            libc::ppoll(&mut wait, 1, &time, std::ptr::null());
        }
    }
}

impl Drop for NativeHost {
    fn drop(&mut self) {
        DESK.with_borrow_mut(|desk| desk.windows.remove(&self.window));
        popup::owner_left(self.window);
        let _ = self.x.conn.free_gc(self.pen);
        let _ = self.x.conn.destroy_window(self.window);
        let _ = self.x.conn.flush();
    }
}

fn receive(event: &Event) {
    match event {
        Event::ButtonPress(press) => {
            let at = Vec2::new(press.root_x.into(), press.root_y.into());
            if press.detail == 3 {
                let menu = inbox(press.event, |inbox| {
                    inbox.events.push_back(InputEvent::PointerCancel);
                    inbox.menu.clone()
                });
                if let Some(menu) = menu {
                    popup::open(press.event, pet_items(&menu), at);
                }
            } else if press.detail == 1 {
                let now = Instant::now();
                let twice = DESK.with_borrow_mut(|desk| {
                    let twice = desk.pressed.is_some_and(|(window, then, was)| {
                        window == press.event
                            && now.duration_since(then) < DOUBLE_CLICK
                            && (was.x - at.x).hypot(was.y - at.y) <= 5.0
                    });
                    desk.pressed = (!twice).then_some((press.event, now, at));
                    twice
                });
                inbox(press.event, |inbox| {
                    inbox.events.push_back(if twice {
                        InputEvent::DoubleClick
                    } else {
                        InputEvent::PointerDown(at)
                    });
                });
            }
        }
        Event::ButtonRelease(release) if release.detail == 1 => {
            let at = Vec2::new(release.root_x.into(), release.root_y.into());
            inbox(release.event, |inbox| {
                inbox.events.push_back(InputEvent::PointerUp(at));
            });
        }
        Event::MotionNotify(motion) => {
            let at = Vec2::new(motion.root_x.into(), motion.root_y.into());
            inbox(motion.event, |inbox| {
                inbox.events.push_back(InputEvent::PointerMove(at));
            });
        }
        Event::Expose(expose) => {
            inbox(expose.window, |inbox| inbox.exposed = true);
        }
        Event::VisibilityNotify(seen) => {
            inbox(seen.window, |inbox| {
                inbox.covered = seen.state != Visibility::UNOBSCURED;
            });
        }
        _ => {}
    }
}

/// Nobody carries a pet any more.
pub(super) fn let_go() {
    DESK.with_borrow_mut(|desk| {
        for inbox in desk.windows.values_mut() {
            inbox.events.push_back(InputEvent::PointerCancel);
        }
    });
}

/// Somebody has chosen from the menu of this window.
pub(super) fn chosen(owner: Window, command: u16) {
    let pet = inbox(owner, |inbox| {
        inbox.events.push_back(InputEvent::Command(command));
    });
    if pet.is_none() {
        preferences::chosen(command);
    }
}

/// What is painted, as rectangles: rows with the same ends are one.
fn outline(pixels: &[u32], width: usize) -> Vec<Rectangle> {
    let mut out: Vec<Rectangle> = Vec::new();
    for (y, row) in pixels.chunks_exact(width).enumerate() {
        let seen = |pixel: &u32| pixel >> 24 >= FAINT;
        let Some(left) = row.iter().position(seen) else {
            continue;
        };
        let right = row.iter().rposition(seen).unwrap_or(left) + 1;
        let (x, wide) = (left as i16, (right - left) as u16);
        match out.last_mut() {
            Some(last)
                if last.x == x
                    && last.width == wide
                    && i32::from(last.y) + i32::from(last.height) == y as i32 =>
            {
                last.height += 1;
            }
            _ => out.push(Rectangle {
                x,
                y: y as i16,
                width: wide,
                height: 1,
            }),
        }
    }
    out
}

pub fn cursor_position() -> Option<Vec2> {
    let x = x().ok()?;
    let pointer = x.conn.query_pointer(x.root).ok()?.reply().ok()?;
    Some(Vec2::new(pointer.root_x.into(), pointer.root_y.into()))
}

pub fn snapshot() -> World {
    let mut world = World::default();
    let Ok(x) = x() else { return world };
    x.look_for_compositor();
    world.work_areas = work_areas(&x);
    if let Some(cursor) = cursor_position() {
        world.cursor = cursor;
    }
    world.windows_sampled_at = Some(Instant::now());
    world.windows = windows(&x);
    if wayland() {
        // Most programs are not to be seen from here, so a pet would sit on
        // one that is behind another. Only a game in front of all counts.
        world.windows.retain(|w| w.active && w.fullscreen);
    } else if let Some(idle) = x
        .conn
        .screensaver_query_info(x.root)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
    {
        world.idle_seconds = f64::from(idle.ms_since_user_input) / 1000.0;
    }
    world
}

/// Every monitor without panels.
pub(super) fn work_areas(x: &X) -> Vec<Rect> {
    let monitors = x
        .conn
        .randr_get_monitors(x.root, true)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .map(|reply| {
            reply
                .monitors
                .iter()
                .map(|m| Rect::new(m.x.into(), m.y.into(), m.width.into(), m.height.into()))
                .filter(|rect| rect.is_valid())
                .collect::<Vec<_>>()
        })
        .filter(|monitors| !monitors.is_empty())
        .unwrap_or_else(|| vec![Rect::new(0.0, 0.0, x.size.0.into(), x.size.1.into())]);
    let desktop = x
        .numbers(x.root, x.atoms._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL)
        .first()
        .map_or(0, |&n| n as usize);
    let areas = x.numbers(x.root, x.atoms._NET_WORKAREA, AtomEnum::CARDINAL);
    let (areas, _) = areas.as_chunks::<4>();
    let free = areas
        .get(desktop)
        .or(areas.first())
        .map(|&[x, y, w, h]| Rect::new(x.into(), y.into(), w.into(), h.into()));
    monitors
        .into_iter()
        .map(|monitor| without_panels(monitor, free))
        .collect()
}

/// There is one free area for all monitors together. A monitor that would lose
/// more than a panel to it keeps its own size.
fn without_panels(monitor: Rect, free: Option<Rect>) -> Rect {
    let Some(free) = free.filter(|free| free.is_valid()) else {
        return monitor;
    };
    let (left, top) = (monitor.x.max(free.x), monitor.y.max(free.y));
    let area = Rect::new(
        left,
        top,
        monitor.right().min(free.right()) - left,
        monitor.bottom().min(free.bottom()) - top,
    );
    if area.w >= 0.6 * monitor.w && area.h >= 0.6 * monitor.h {
        area
    } else {
        monitor
    }
}

/// Windows of other programs on this desktop, from the lowest to the highest.
fn windows(x: &X) -> Vec<WindowInfo> {
    let atoms = &x.atoms;
    let list = x.numbers(x.root, atoms._NET_CLIENT_LIST_STACKING, AtomEnum::WINDOW);
    let active = x
        .numbers(x.root, atoms._NET_ACTIVE_WINDOW, AtomEnum::WINDOW)
        .first()
        .copied();
    let desktop = x
        .numbers(x.root, atoms._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL)
        .first()
        .copied();
    // All questions first, then all answers: one wait instead of a hundred.
    let ask = |window: Window, name: Atom, kind: AtomEnum, most: u32| {
        x.conn.get_property(false, window, name, kind, 0, most).ok()
    };
    let asked: Vec<_> = list
        .into_iter()
        .map(|window| {
            (
                window,
                x.conn.get_geometry(window).ok(),
                x.conn.translate_coordinates(window, x.root, 0, 0).ok(),
                [
                    ask(window, atoms._NET_WM_STATE, AtomEnum::ATOM, 32),
                    ask(window, atoms._NET_WM_WINDOW_TYPE, AtomEnum::ATOM, 8),
                    ask(window, atoms._NET_WM_DESKTOP, AtomEnum::CARDINAL, 1),
                    ask(window, atoms._NET_FRAME_EXTENTS, AtomEnum::CARDINAL, 4),
                    ask(window, atoms._GTK_FRAME_EXTENTS, AtomEnum::CARDINAL, 4),
                ],
                ask(window, atoms._NET_WM_NAME, AtomEnum::ANY, 64),
                ask(window, AtomEnum::WM_CLASS.into(), AtomEnum::STRING, 32),
            )
        })
        .collect();
    asked
        .into_iter()
        .filter_map(|(window, geometry, place, facts, title, class)| {
            // Every answer is read, even if the first one already says no.
            let geometry = geometry.and_then(|cookie| cookie.reply().ok());
            let place = place.and_then(|cookie| cookie.reply().ok());
            let [state, kind, on, frame, shadow] = facts.map(|cookie| {
                cookie
                    .and_then(|cookie| cookie.reply().ok())
                    .and_then(|reply| reply.value32().map(Iterator::collect::<Vec<u32>>))
                    .unwrap_or_default()
            });
            let title = title
                .and_then(|cookie| cookie.reply().ok())
                .map_or_else(String::new, |reply| {
                    String::from_utf8_lossy(&reply.value).into_owned()
                });
            let files = class
                .and_then(|cookie| cookie.reply().ok())
                .is_some_and(|reply| shows_files(&reply.value));
            let (geometry, place) = (geometry?, place?);
            let elsewhere = match (on.first(), desktop) {
                (Some(&on), Some(now)) => on != u32::MAX && on != now,
                _ => false,
            };
            if elsewhere
                || state.contains(&atoms._NET_WM_STATE_HIDDEN)
                || kind.contains(&atoms._NET_WM_WINDOW_TYPE_DESKTOP)
                || kind.contains(&atoms._NET_WM_WINDOW_TYPE_DOCK)
            {
                return None;
            }
            let inner = Rect::new(
                place.dst_x.into(),
                place.dst_y.into(),
                geometry.width.into(),
                geometry.height.into(),
            );
            Some(WindowInfo {
                id: window as usize,
                rect: seen(inner, &frame, &shadow),
                title,
                active: active == Some(window),
                fullscreen: state.contains(&atoms._NET_WM_STATE_FULLSCREEN),
                is_file_manager: files,
                is_desktop_icon: false,
            })
        })
        .filter(|w| w.rect.is_valid())
        .collect()
}

/// Whether this is the class of a file manager: its name and its kind, each
/// with a zero at the end.
fn shows_files(class: &[u8]) -> bool {
    const KNOWN: [&str; 8] = [
        "nautilus",
        "dolphin",
        "thunar",
        "nemo",
        "caja",
        "pcmanfm",
        "krusader",
        "doublecmd",
    ];
    String::from_utf8_lossy(class)
        .to_lowercase()
        .split('\0')
        .any(|name| {
            // "org.gnome.Nautilus", "pcmanfm-qt".
            let name = name.rsplit('.').next().unwrap_or(name);
            KNOWN
                .iter()
                .any(|known| name.split('-').next() == Some(known))
        })
}

/// What the user takes for the window: with the frame that the desktop puts
/// around it, without the shadow that the program paints itself.
fn seen(inner: Rect, frame: &[u32], shadow: &[u32]) -> Rect {
    let sides = |sides: &[u32]| match *sides {
        [left, right, top, bottom] => [left, right, top, bottom].map(f64::from),
        _ => [0.0; 4],
    };
    let ([fl, fr, ft, fb], [sl, sr, st, sb]) = (sides(frame), sides(shadow));
    Rect::new(
        inner.x - fl + sl,
        inner.y - ft + st,
        inner.w + fl + fr - sl - sr,
        inner.h + ft + fb - st - sb,
    )
}

/// Seconds since the local midnight, for a moment in seconds since 1970.
pub fn local_seconds(unix: u64) -> u64 {
    local_time(unix).map_or(unix % (24 * 60 * 60), |time| {
        time.tm_hour as u64 * 3600 + time.tm_min as u64 * 60 + (time.tm_sec as u64).min(59)
    })
}

/// The battery of the computer. A slow one may take its time to answer, so a
/// thread of its own reads it every few seconds.
pub fn battery() -> Option<crate::Battery> {
    use std::sync::{Mutex, Once};
    static START: Once = Once::new();
    static LAST: Mutex<Option<crate::Battery>> = Mutex::new(None);
    START.call_once(|| {
        let read = || loop {
            let battery = battery_of(&supplies(std::path::Path::new("/sys/class/power_supply")));
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = battery;
            std::thread::sleep(std::time::Duration::from_secs(5));
        };
        // Without the thread there is no battery, and that is all.
        let _ = std::thread::Builder::new()
            .name("battery".into())
            .spawn(read);
    });
    *LAST.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the kernel says of one power supply. An empty text: it says nothing.
#[derive(Default)]
struct Supply {
    kind: String,
    scope: String,
    capacity: String,
    status: String,
    online: String,
}

fn supplies(root: &std::path::Path) -> Vec<Supply> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| {
            let read = |name: &str| {
                std::fs::read_to_string(entry.path().join(name))
                    .map_or_else(|_| String::new(), |text| text.trim().to_string())
            };
            let scope = read("scope");
            if scope == "Device" {
                // A mouse that sleeps would have to wake up for the rest.
                return Supply {
                    scope,
                    ..Supply::default()
                };
            }
            Supply {
                kind: read("type"),
                scope,
                capacity: read("capacity"),
                status: read("status"),
                online: read("online"),
            }
        })
        .collect()
}

/// The batteries of the computer together. A mouse or a headset has a battery
/// of its own, marked as that of a device: it does not count.
fn battery_of(supplies: &[Supply]) -> Option<crate::Battery> {
    let own = || supplies.iter().filter(|s| s.scope != "Device");
    let batteries: Vec<(u32, &str)> = own()
        .filter(|s| s.kind == "Battery")
        .filter_map(|s| {
            let percent = s.capacity.parse::<u32>().ok()?;
            Some((percent.min(100), s.status.as_str()))
        })
        .collect();
    let count = u32::try_from(batteries.len()).ok()?;
    let percent = batteries
        .iter()
        .map(|b| b.0)
        .sum::<u32>()
        .checked_div(count)?;
    let charging = batteries.iter().any(|b| b.1 == "Charging")
        || own().any(|s| (s.kind == "Mains" || s.kind == "USB") && s.online == "1");
    Some(crate::Battery {
        percent: u8::try_from(percent).ok()?,
        charging,
    })
}

/// Month and day at such a moment, for the user. 0 and 0 if nobody knows.
pub fn local_date(unix: u64) -> (u16, u16) {
    local_time(unix).map_or((0, 0), |time| (time.tm_mon as u16 + 1, time.tm_mday as u16))
}

fn local_time(unix: u64) -> Option<libc::tm> {
    let time = libc::time_t::try_from(unix).ok()?;
    // SAFETY: plain data in and out, both outlive the call.
    unsafe {
        let mut local: libc::tm = std::mem::zeroed();
        (!libc::localtime_r(&time, &mut local).is_null()).then_some(local)
    }
}

/// Tell the user something, or ask. True for "yes".
pub fn message(_title: &str, text: &str, question: bool) -> bool {
    if x().is_err() {
        // Perhaps nobody reads it any more: `eprintln!` would panic then.
        let _ = writeln!(std::io::stderr(), "{text}");
        return false;
    }
    popup::ask(text, question)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn supply(kind: &str, capacity: &str, status: &str, online: &str) -> Supply {
        Supply {
            kind: kind.into(),
            capacity: capacity.into(),
            status: status.into(),
            online: online.into(),
            ..Supply::default()
        }
    }

    #[test]
    fn the_battery_and_its_charger_are_read() {
        let battery = |supplies: &[Supply]| battery_of(supplies).map(|b| (b.percent, b.charging));
        let cell = || supply("Battery", "40", "Discharging", "");
        assert_eq!(battery(&[cell()]), Some((40, false)));
        for charger in ["Mains", "USB"] {
            assert_eq!(
                battery(&[cell(), supply(charger, "", "", "1")]),
                Some((40, true))
            );
            assert_eq!(
                battery(&[cell(), supply(charger, "", "", "0")]),
                Some((40, false))
            );
        }
        assert_eq!(
            battery(&[cell(), supply("Battery", "60", "Charging", "")]),
            Some((50, true))
        );
        let mut mouse = supply("Battery", "90", "Discharging", "");
        mouse.scope = "Device".into();
        assert_eq!(battery(&[mouse, supply("Mains", "", "", "1")]), None);
        assert_eq!(battery(&[supply("Battery", "", "Unknown", "")]), None);
        assert_eq!(battery(&[]), None);
    }

    #[test]
    fn file_managers_are_known_by_their_class() {
        for class in [
            "org.gnome.Nautilus\0org.gnome.Nautilus\0",
            "pcmanfm-qt\0pcmanfm-qt\0",
            "Thunar\0Thunar\0",
        ] {
            assert!(shows_files(class.as_bytes()), "{class}");
        }
        for class in [
            "firefox\0firefox\0",
            "code\0Code\0",
            "",
            "org.kde.kate\0kate\0",
        ] {
            assert!(!shows_files(class.as_bytes()), "{class}");
        }
    }

    #[test]
    fn clicks_belong_to_what_is_painted() {
        let (ink, faint) = (0xFF00_0000, 0x0500_0000);
        #[rustfmt::skip]
        let picture = [
            0, 0, 0, 0,
            0, ink, ink, 0,
            faint, ink, ink, 0,
            0, 0, 0, 0,
            ink, 0, ink, 0,
        ];
        let rows: Vec<_> = outline(&picture, 4)
            .iter()
            .map(|r| (r.x, r.y, r.width, r.height))
            .collect();
        assert_eq!(rows, [(1, 1, 2, 2), (0, 4, 3, 1)]);
        assert!(outline(&[0; 16], 4).is_empty());
    }

    #[test]
    fn a_panel_is_no_floor_but_another_monitor_is_not_lost() {
        let left = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        let right = Rect::new(1920.0, 0.0, 1280.0, 1024.0);
        let free = Some(Rect::new(0.0, 32.0, 3200.0, 1000.0));
        assert_eq!(
            without_panels(left, free),
            Rect::new(0.0, 32.0, 1920.0, 1000.0)
        );
        // Some desktops speak of the first monitor only.
        let first = Some(Rect::new(0.0, 32.0, 1920.0, 1000.0));
        assert_eq!(without_panels(right, first), right);
        assert_eq!(without_panels(left, None), left);
    }

    #[test]
    fn a_window_is_what_the_user_sees_of_it() {
        let inner = Rect::new(100.0, 100.0, 400.0, 300.0);
        assert_eq!(
            seen(inner, &[1, 1, 30, 1], &[]),
            Rect::new(99.0, 70.0, 402.0, 331.0)
        );
        assert_eq!(
            seen(inner, &[], &[20, 20, 10, 30]),
            Rect::new(120.0, 110.0, 360.0, 260.0)
        );
    }

    #[test]
    fn there_are_24_hours_and_12_months() {
        for unix in [0, 1_800_000_000, 1_798_000_000] {
            assert!(local_seconds(unix) < 24 * 60 * 60);
            let (month, day) = local_date(unix);
            assert!((1..=12).contains(&month) && (1..=31).contains(&day));
        }
    }
}
