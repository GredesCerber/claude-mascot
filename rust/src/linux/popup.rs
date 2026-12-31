//! The menu of a pet, painted by the program itself: there is no menu that all
//! Linux desktops share. Questions with "yes" and "no" are such a menu, too.
//!
//! While a menu is open the mouse and the keyboard belong to it. The pets go on.
use super::platform::{chosen, NativeHost};
use super::x11::{wayland, x, X};
use crate::letters::{width, Letters};
use crate::menu::Item;
use crate::render::{draw_text, Canvas};
use crate::{Rect, Vec2};
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

const BACK: u32 = 0xFF26_2830;
const RIM: u32 = 0xFF4A_4E5A;
const INK: u32 = 0xFFF2_F3F5;
const QUIET: u32 = 0xFF9A_A0AC;
const LIT: u32 = 0xFFD9_7757;

/// On the way to a submenu the mouse crosses other lines.
const PATIENCE: Duration = Duration::from_millis(160);
/// On Wayland a click into another program does not get here, nor that the mouse
/// has gone there. A menu that hears nothing for so long closes by itself.
const FORGOTTEN: Duration = Duration::from_secs(12);

/// The keys, by the numbers that all Linux keyboards share.
mod key {
    pub const ESCAPE: u8 = 9;
    pub const ENTER: u8 = 36;
    pub const UP: u8 = 111;
    pub const LEFT: u8 = 113;
    pub const RIGHT: u8 = 114;
    pub const DOWN: u8 = 116;
}

struct Level {
    window: Window,
    pen: Gcontext,
    place: Rect,
    items: Vec<Item>,
    /// Top and height of every line.
    rows: Vec<(f64, f64)>,
    lit: Option<usize>,
}

struct Menu {
    x: Rc<X>,
    /// The pet it belongs to; none for a question.
    owner: Option<Window>,
    levels: Vec<Level>,
    letters: Letters,
    size: f64,
    /// A submenu that opens soon: which level and line.
    soon: Option<(usize, usize, Instant)>,
    /// The press that opened it is still to be let go.
    fresh: bool,
    /// When the mouse or a key was last heard of.
    touched: Instant,
}

thread_local! {
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
    static ANSWER: RefCell<Option<u16>> = const { RefCell::new(None) };
}

pub(super) fn is_open() -> bool {
    MENU.with_borrow(Option::is_some)
}

pub(super) fn open(owner: Window, items: Vec<Item>, at: Vec2) {
    begin(Some(owner), items, Some(at));
}

/// The pet of this menu has gone.
pub(super) fn owner_left(owner: Window) {
    let mine = MENU.with_borrow(|menu| menu.as_ref().is_some_and(|m| m.owner == Some(owner)));
    if mine {
        close();
    }
}

const YES: u16 = 1;
const NO: u16 = 2;

/// Say something in the middle of the screen, or ask.
pub(super) fn ask(message: &str, question: bool) -> bool {
    use crate::language::text;
    let mut items: Vec<_> = message
        .lines()
        .flat_map(|line| folded(line, 60))
        .map(Item::Remark)
        .collect();
    items.insert(
        0,
        Item::Header {
            title: "Claude Mascot".into(),
            note: String::new(),
        },
    );
    items.push(Item::Separator);
    let answers: &[_] = if question {
        &[(YES, text("Yes", "Да")), (NO, text("No", "Нет"))]
    } else {
        &[(YES, text("OK", "Понятно"))]
    };
    items.extend(answers.iter().map(|&(id, label)| Item::Command {
        id,
        label: label.into(),
        on: false,
        enabled: true,
    }));
    ANSWER.set(None);
    // The loop stands still meanwhile, and nobody would hear the button go up.
    super::platform::let_go();
    begin(None, items, None);
    while is_open() {
        NativeHost::wait(50);
        if !NativeHost::pump() {
            return false;
        }
    }
    question && ANSWER.take() == Some(YES)
}

/// Lines of at most so many letters, broken between words.
fn folded(line: &str, most: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in line.split(' ') {
        let last = out.last_mut().expect("there is always one line");
        if !last.is_empty() && last.chars().count() + 1 + word.chars().count() > most {
            out.push(word.into());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    out
}

fn begin(owner: Option<Window>, items: Vec<Item>, at: Option<Vec2>) {
    close();
    let Ok(x) = x() else { return };
    let mut menu = Menu {
        size: x.letter_scale(),
        x,
        owner,
        levels: Vec::new(),
        letters: Letters::default(),
        soon: None,
        fresh: owner.is_some(),
        touched: Instant::now(),
    };
    // A question can stand there for long: it takes the mouse and the keys from
    // nobody. Its buttons are clicked like those of any window.
    let shown = menu.add(items, at, None).is_ok() && (owner.is_none() || menu.grab());
    if !shown {
        menu.clear();
        if owner.is_none() {
            // Perhaps nobody reads it any more: `eprintln!` would panic then.
            let _ = writeln!(std::io::stderr(), "Could not show a message");
        }
        return;
    }
    MENU.set(Some(menu));
}

fn close() {
    if let Some(mut menu) = MENU.take() {
        menu.clear();
    }
}

/// Submenus open and forgotten menus close without an event.
pub(super) fn tick() {
    let over = MENU.with_borrow_mut(|menu| {
        let Some(menu) = menu else { return false };
        if let Some((level, row, at)) = menu.soon {
            if at.elapsed() >= PATIENCE {
                menu.soon = None;
                menu.enter(level, row);
            }
        }
        menu.owner.is_some() && wayland() && menu.touched.elapsed() >= FORGOTTEN
    });
    if over {
        close();
    }
}

/// What an event leads to.
enum Then {
    Nothing,
    Close,
    Choose(u16),
}

/// True if this event belongs to an open menu.
pub(super) fn handle(event: &Event) -> bool {
    let answer = MENU.with_borrow_mut(|menu| {
        let menu = menu.as_mut()?;
        if matches!(event, Event::KeyPress(_) | Event::MotionNotify(_)) {
            menu.touched = Instant::now();
        }
        let point = |x: i16, y: i16| Vec2::new(x.into(), y.into());
        Some(match event {
            Event::Expose(expose) => {
                let level = menu.levels.iter().position(|l| l.window == expose.window)?;
                menu.paint(level);
                Then::Nothing
            }
            Event::MotionNotify(motion) => {
                menu.hover(point(motion.root_x, motion.root_y));
                Then::Nothing
            }
            // The wheel is a button, too, and chooses nothing.
            Event::ButtonPress(wheel) | Event::ButtonRelease(wheel) if wheel.detail > 3 => {
                Then::Nothing
            }
            Event::ButtonPress(press) => {
                menu.fresh = false;
                match menu.under(point(press.root_x, press.root_y)) {
                    // A question waits for its answer.
                    None if menu.owner.is_some() => Then::Close,
                    _ => Then::Nothing,
                }
            }
            Event::ButtonRelease(release) => {
                let first = std::mem::take(&mut menu.fresh);
                match menu.under(point(release.root_x, release.root_y)) {
                    Some((level, Some(row))) if !first => match menu.press(level, row) {
                        Some(id) => Then::Choose(id),
                        None => Then::Nothing,
                    },
                    _ => Then::Nothing,
                }
            }
            Event::KeyPress(press) => match press.detail {
                key::ESCAPE => Then::Close,
                key::UP => {
                    menu.step(-1);
                    Then::Nothing
                }
                key::DOWN => {
                    menu.step(1);
                    Then::Nothing
                }
                key::LEFT if menu.levels.len() > 1 => {
                    menu.shorten(menu.levels.len() - 1);
                    Then::Nothing
                }
                key::RIGHT | key::ENTER => {
                    let level = menu.levels.len() - 1;
                    let lit = menu.levels[level].lit;
                    let submenu = lit.is_some_and(|row| {
                        matches!(menu.levels[level].items[row], Item::Submenu { .. })
                    });
                    match lit.filter(|_| submenu || press.detail == key::ENTER) {
                        None => Then::Nothing,
                        Some(row) => match menu.press(level, row) {
                            Some(id) => Then::Choose(id),
                            None => {
                                menu.step(1);
                                Then::Nothing
                            }
                        },
                    }
                }
                _ => Then::Nothing,
            },
            Event::KeyRelease(_) => Then::Nothing,
            _ => return None,
        })
    });
    match answer {
        None => return false,
        Some(Then::Nothing) => {}
        Some(Then::Close) => close(),
        Some(Then::Choose(id)) => {
            let owner = MENU.with_borrow(|menu| menu.as_ref().and_then(|menu| menu.owner));
            close();
            match owner {
                Some(owner) => chosen(owner, id),
                None => ANSWER.set(Some(id)),
            }
        }
    }
    true
}

fn can_be_chosen(item: &Item) -> bool {
    matches!(
        item,
        Item::Command { enabled: true, .. } | Item::Submenu { .. }
    )
}

impl Menu {
    /// To the next line that can be chosen.
    fn step(&mut self, way: isize) {
        let level = self.levels.len() - 1;
        let shown = &self.levels[level];
        let count = shown.items.len() as isize;
        let start = shown
            .lit
            .map_or(if way > 0 { -1 } else { count }, |row| row as isize);
        let next = (1..=count)
            .map(|n| (start + way * n).rem_euclid(count) as usize)
            .find(|&row| can_be_chosen(&shown.items[row]));
        self.light(level, next);
    }

    fn letter(&self) -> f32 {
        (14.0 * self.size) as f32
    }

    fn height(&self, item: &Item) -> f64 {
        self.size
            * match item {
                Item::Separator => 9.0,
                Item::Header { .. } => 32.0,
                Item::Remark(_) => 22.0,
                _ => 28.0,
            }
    }

    fn wide(&mut self, text: &str) -> f64 {
        let size = self.letter();
        self.letters
            .of(text, size)
            .map_or(8.0 * text.chars().count() as f64, |letters| {
                width(letters, text)
            })
    }

    /// One more menu: at a point, in the middle, or beside a line of the last one.
    fn add(
        &mut self,
        items: Vec<Item>,
        at: Option<Vec2>,
        beside: Option<Rect>,
    ) -> Result<(), String> {
        let pad = 5.0 * self.size;
        let mut rows = Vec::with_capacity(items.len());
        let (mut y, mut wide) = (pad, 150.0 * self.size);
        for item in &items {
            let height = self.height(item);
            rows.push((y, height));
            y += height;
            let text = match item {
                Item::Command { label, .. } | Item::Submenu { label, .. } => self.wide(label),
                Item::Header { title, note } => {
                    self.wide(title) + self.wide(note) + 16.0 * self.size
                }
                Item::Remark(text) => self.wide(text),
                Item::Separator => 0.0,
            };
            wide = wide.max(text + 58.0 * self.size);
        }
        let (width, height) = (wide.ceil(), (y + pad).ceil());
        let near = at
            .or(beside.map(|line| Vec2::new(line.x, line.y)))
            .or_else(super::platform::cursor_position)
            .unwrap_or_default();
        let screen = self.monitor(near);
        let place = placed(screen, (width, height), at, beside, pad);
        let events = EventMask::EXPOSURE
            | EventMask::BUTTON_PRESS
            | EventMask::BUTTON_RELEASE
            | EventMask::POINTER_MOTION;
        let (window, pen) =
            self.x
                .window("Claude Mascot", (place.w as u16, place.h as u16), events)?;
        self.levels.push(Level {
            window,
            pen,
            place,
            items,
            rows,
            lit: None,
        });
        let spot = ConfigureWindowAux::new()
            .x(place.x as i32)
            .y(place.y as i32)
            .stack_mode(StackMode::ABOVE);
        let shown = self
            .x
            .conn
            .configure_window(window, &spot)
            .and_then(|_| self.x.conn.map_window(window));
        shown.map_err(|error| error.to_string())?;
        self.paint(self.levels.len() - 1);
        Ok(())
    }

    fn monitor(&self, at: Vec2) -> Rect {
        let all = Rect::new(0.0, 0.0, self.x.size.0.into(), self.x.size.1.into());
        self.x
            .conn
            .randr_get_monitors(self.x.root, true)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .and_then(|reply| {
                reply
                    .monitors
                    .iter()
                    .map(|m| Rect::new(m.x.into(), m.y.into(), m.width.into(), m.height.into()))
                    .find(|m| m.contains(at))
            })
            .unwrap_or(all)
    }

    /// All clicks and keys come here until it is closed.
    fn grab(&self) -> bool {
        let Some(first) = self.levels.first() else {
            return false;
        };
        let conn = &self.x.conn;
        let mouse = conn
            .grab_pointer(
                false,
                first.window,
                EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                x11rb::NONE,
                x11rb::CURRENT_TIME,
            )
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|reply| reply.status == GrabStatus::SUCCESS);
        // Without the keyboard it still works with the mouse.
        let _ = conn
            .grab_keyboard(
                false,
                first.window,
                x11rb::CURRENT_TIME,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            )
            .map(|cookie| cookie.reply());
        mouse
    }

    fn clear(&mut self) {
        self.shorten(0);
        let _ = self.x.conn.ungrab_pointer(x11rb::CURRENT_TIME);
        let _ = self.x.conn.ungrab_keyboard(x11rb::CURRENT_TIME);
        let _ = self.x.conn.flush();
    }

    fn shorten(&mut self, count: usize) {
        for level in self.levels.drain(count.min(self.levels.len())..) {
            let _ = self.x.conn.free_gc(level.pen);
            let _ = self.x.conn.destroy_window(level.window);
        }
    }

    /// The menu under the mouse, and its line. The last one is on top.
    fn under(&self, at: Vec2) -> Option<(usize, Option<usize>)> {
        let (n, level) = self
            .levels
            .iter()
            .enumerate()
            .rev()
            .find(|(_, level)| level.place.contains(at))?;
        let y = at.y - level.place.y;
        let row = level
            .rows
            .iter()
            .position(|(top, height)| (*top..top + height).contains(&y))
            .filter(|&row| can_be_chosen(&level.items[row]));
        Some((n, row))
    }

    fn hover(&mut self, at: Vec2) {
        let Some((level, row)) = self.under(at) else {
            return;
        };
        if self.soon.is_some_and(|(waiting, ..)| waiting < level) {
            // It has reached the submenu: the lines on the way do not count.
            self.soon = None;
        }
        if self.levels[level].lit != row {
            self.levels[level].lit = row;
            self.paint(level);
            self.soon = Some((level, row.unwrap_or(usize::MAX), Instant::now()));
        }
    }

    /// Light a line by the keyboard.
    fn light(&mut self, level: usize, row: Option<usize>) {
        self.soon = None;
        self.levels[level].lit = row;
        self.paint(level);
    }

    /// The mouse rests on this line: other submenus go, its own one comes.
    fn enter(&mut self, level: usize, row: usize) {
        if level >= self.levels.len() {
            return;
        }
        self.shorten(level + 1);
        let shown = &self.levels[level];
        let Some(Item::Submenu { items, .. }) = shown.items.get(row) else {
            return;
        };
        let (top, height) = shown.rows[row];
        let place = shown.place;
        let line = Rect::new(place.x, place.y + top, place.w, height);
        let items = items.clone();
        let _ = self.add(items, None, Some(line));
    }

    /// A click or Enter. The number of a command, if it is one.
    fn press(&mut self, level: usize, row: usize) -> Option<u16> {
        self.soon = None;
        match self.levels[level].items[row] {
            Item::Command {
                id, enabled: true, ..
            } => Some(id),
            Item::Submenu { .. } => {
                self.levels[level].lit = Some(row);
                self.enter(level, row);
                None
            }
            _ => None,
        }
    }

    fn paint(&mut self, level: usize) {
        let (s, size) = (self.size, self.letter());
        let shown = &self.levels[level];
        let (width_, height) = (shown.place.w, shown.place.h);
        let mut canvas = Canvas::new(width_ as usize, height as usize);
        canvas.rect(0.0, 0.0, width_, height, RIM);
        canvas.rect(1.0, 1.0, width_ - 2.0, height - 2.0, BACK);
        let letters = &mut self.letters;
        for (n, (item, &(top, tall))) in shown.items.iter().zip(&shown.rows).enumerate() {
            let lit = shown.lit == Some(n);
            if lit {
                canvas.rect(4.0 * s, top, width_ - 8.0 * s, tall, LIT);
            }
            // The letters stand on a line a little below the middle.
            let line = top + tall / 2.0 + 5.0 * s;
            let mut say = |text: &str, x: f64, color: u32| {
                draw_text(&mut canvas, letters, text, (x, line), size, color);
            };
            match item {
                Item::Separator => {
                    let y = (top + tall / 2.0).floor();
                    canvas.rect(10.0 * s, y, width_ - 20.0 * s, 1.0, RIM);
                }
                Item::Header { title, note } => {
                    say(title, 14.0 * s, INK);
                    let wide = letters
                        .of(note, size)
                        .map_or(0.0, |letters| width(letters, note));
                    draw_text(
                        &mut canvas,
                        letters,
                        note,
                        (width_ - 14.0 * s - wide, line),
                        size,
                        QUIET,
                    );
                }
                Item::Remark(text) => say(text, 14.0 * s, QUIET),
                Item::Command {
                    label, on, enabled, ..
                } => {
                    say(label, 28.0 * s, if *enabled { INK } else { QUIET });
                    if *on {
                        let dot = 6.0 * s;
                        canvas.rect(13.0 * s, top + (tall - dot) / 2.0, dot, dot, INK);
                    }
                }
                Item::Submenu { label, .. } => {
                    say(label, 28.0 * s, INK);
                    // A small arrow: it gets lower to the right.
                    for k in 0..4 {
                        let k = f64::from(k);
                        canvas.rect(
                            width_ - (18.0 - k) * s,
                            top + tall / 2.0 - (4.0 - k) * s,
                            s.max(1.0),
                            2.0 * (4.0 - k) * s,
                            if lit { INK } else { QUIET },
                        );
                    }
                }
            }
        }
        let (w, h) = (canvas.width, canvas.height);
        let _ = self
            .x
            .paint((shown.window, shown.pen), &canvas.pixels, w, (0, 0, w, h));
    }
}

/// Inside the monitor: at the mouse, beside a line, or in the middle.
fn placed(
    screen: Rect,
    (width, height): (f64, f64),
    at: Option<Vec2>,
    beside: Option<Rect>,
    pad: f64,
) -> Rect {
    let (x, y) = match (at, beside) {
        (Some(at), _) => {
            // Up from the mouse if there is no room below it.
            let up = at.y + height > screen.bottom() && at.y - height >= screen.y;
            (at.x, if up { at.y - height } else { at.y })
        }
        (None, Some(line)) => {
            let right = line.right() - 2.0;
            let fits = right + width <= screen.right();
            let x = if fits { right } else { line.x - width + 2.0 };
            (x, line.y - pad)
        }
        (None, None) => (
            screen.x + (screen.w - width) / 2.0,
            screen.y + (screen.h - height) / 2.0,
        ),
    };
    let inside = |v: f64, from: f64, to: f64| v.min(to).max(from).round();
    Rect::new(
        inside(x, screen.x, screen.right() - width),
        inside(y, screen.y, screen.bottom() - height),
        width,
        height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 1920.0,
        y: 0.0,
        w: 1280.0,
        h: 800.0,
    };

    #[test]
    #[ignore = "needs an X screen, see rust.yml"]
    fn a_key_restarts_the_menu_timeout() {
        let item = Item::Command {
            id: YES,
            label: "Yes".into(),
            on: false,
            enabled: true,
        };
        begin(None, vec![item], None);
        let old = Instant::now() - FORGOTTEN;
        MENU.with_borrow_mut(|menu| menu.as_mut().unwrap().touched = old);
        let down = Event::KeyPress(KeyPressEvent {
            detail: key::DOWN,
            ..Default::default()
        });
        assert!(handle(&down));
        let touched = MENU.with_borrow(|menu| menu.as_ref().unwrap().touched);
        close();
        assert!(touched > old);
    }

    #[test]
    fn a_menu_is_always_inside_its_monitor() {
        let size = (200.0, 300.0);
        for x in [1920.0, 2500.0, 3199.0] {
            for y in [0.0, 400.0, 799.0] {
                let at = Vec2::new(x, y);
                let place = placed(SCREEN, size, Some(at), None, 5.0);
                assert!(place.x >= SCREEN.x && place.right() <= SCREEN.right());
                assert!(place.y >= SCREEN.y && place.bottom() <= SCREEN.bottom());
                let line = Rect::new(x.min(3000.0), y.min(770.0), 200.0, 28.0);
                let place = placed(SCREEN, size, None, Some(line), 5.0);
                assert!(place.x >= SCREEN.x && place.right() <= SCREEN.right());
                assert!(place.y >= SCREEN.y && place.bottom() <= SCREEN.bottom());
            }
        }
        // Over the pets on the floor it goes up.
        let place = placed(SCREEN, size, Some(Vec2::new(2000.0, 790.0)), None, 5.0);
        assert_eq!(place.bottom(), 790.0);
    }

    #[test]
    fn long_lines_are_broken_between_words() {
        assert_eq!(folded("one two three", 7), ["one two", "three"]);
        assert_eq!(folded("", 7), [""]);
        assert_eq!(folded("incomprehensible", 7), ["incomprehensible"]);
    }
}
