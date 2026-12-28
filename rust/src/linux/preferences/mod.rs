//! The settings window on Linux. What stands on its pages and what a click
//! means is the same as on Windows (`src/preferences`); here is the window: one
//! canvas, the mouse, the keyboard and the text fields.
use super::popup;
use super::x11::{x, X};
use crate::activities::{self, CATALOG};
use crate::menu::command as cmd;
use crate::render::Canvas;
use crate::settings::Frequencies;
use crate::Vec2;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::OnceLock;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

#[path = "../../preferences/acts.rs"]
mod acts;
mod fonts;
#[path = "../../preferences/gallery.rs"]
mod gallery;
#[path = "../../preferences/ids.rs"]
mod ids;
mod keys;
#[path = "../../preferences/look.rs"]
mod look;
#[path = "../../preferences/model.rs"]
mod model;
#[path = "../../preferences/pages.rs"]
mod pages;
mod paint;
mod shelf;
#[path = "../../preferences/spec.rs"]
mod spec;

use acts::*;
use fonts::*;
use gallery::*;
use ids::*;
use keys::{named, Key, Keyboard};
use look::*;
use model::{Habit, CHARACTERS, HABITS};
pub use model::{PreferencesEvent, PreferencesState, UpdateStatus};
use pages::*;
use paint::*;
use shelf::*;
use spec::*;

/// What the pets cannot do here yet is not offered.
const HERE: Abilities = Abilities {
    icons: false,
    buttons: false,
    typing: false,
    own_color: false,
    start_with: ("Start when I sign in", "Запускать, когда я вхожу в систему"),
};

const BAR_W: i32 = 206;
/// Room at the right of a page for the sign of how far it goes.
const RAIL: i32 = 12;
/// The part of the slider that moves.
const THUMB: i32 = 12;
const SMALLEST: (i32, i32) = (760, 420);

thread_local! {
    static INBOX: RefCell<Inbox> = RefCell::default();
}

#[derive(Default)]
struct Inbox {
    window: Option<Window>,
    events: VecDeque<Event>,
    /// Chosen from the menu "Do not disturb".
    commands: Vec<u16>,
}

/// True if this event is for the settings window.
pub(super) fn handle(event: &Event) -> bool {
    let to = match event {
        Event::Expose(e) => e.window,
        Event::ConfigureNotify(e) => e.window,
        Event::ClientMessage(e) => e.window,
        Event::ButtonPress(e) | Event::ButtonRelease(e) => e.event,
        Event::KeyPress(e) => e.event,
        Event::FocusIn(e) | Event::FocusOut(e) => e.event,
        Event::MotionNotify(e) => e.event,
        Event::LeaveNotify(e) => e.event,
        Event::SelectionNotify(e) => e.requestor,
        Event::MappingNotify(_) => 0,
        _ => return false,
    };
    INBOX.with_borrow_mut(|inbox| {
        let mine = inbox.window.is_some_and(|window| to == window || to == 0);
        if mine {
            inbox.events.push_back(event.clone());
        }
        mine
    })
}

/// From the menu that this window has opened.
pub(super) fn chosen(command: u16) {
    INBOX.with_borrow_mut(|inbox| inbox.commands.push(command));
}

/// The window on the screen.
struct Frame {
    x: Rc<X>,
    window: Window,
    pen: Gcontext,
    keyboard: Keyboard,
}

impl Drop for Frame {
    fn drop(&mut self) {
        INBOX.with_borrow_mut(|inbox| *inbox = Inbox::default());
        popup::owner_left(self.window);
        let _ = self.x.conn.free_gc(self.pen);
        let _ = self.x.conn.destroy_window(self.window);
        let _ = self.x.conn.flush();
    }
}

/// The field in which the user types.
struct Typing {
    id: i32,
    text: Vec<char>,
    caret: usize,
    /// All of it is marked: the next letter takes its place.
    all: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Slider,
    /// The sign at the right, taken so far below its top.
    Rail(i32),
}

struct State {
    data: PreferencesState,
    view: View,
    events: Vec<PreferencesEvent>,
    fonts: Fonts,
    size: (i32, i32),
    bar: Vec<Spec>,
    page: Page,
    scrolls: [i32; PAGE_COUNT],
    shelf: Shelf,
    focus: Option<i32>,
    /// Rings around the focus appear with the first use of the keyboard.
    by_keys: bool,
    hover: Option<i32>,
    pressed: Option<i32>,
    drag: Option<Drag>,
    typing: Option<Typing>,
    /// Both distances while one of them is being typed.
    gaps: Option<[String; 2]>,
    mouse: (i32, i32),
    dirty: bool,
}

pub struct PreferencesWindow {
    state: State,
    frame: Option<Frame>,
}

impl PreferencesWindow {
    pub fn new() -> Result<Self, String> {
        let fonts = Fonts::new(x()?.letter_scale());
        Ok(Self {
            state: State::new(fonts),
            frame: None,
        })
    }

    pub fn show(&mut self, data: PreferencesState) {
        self.sync(data);
        if self.frame.is_none() {
            match self.open() {
                Ok(frame) => self.frame = Some(frame),
                Err(error) => {
                    super::platform::message("Claude Mascot", &error, false);
                    return;
                }
            }
        }
        if let Some(frame) = &self.frame {
            let _ = frame.x.conn.map_window(frame.window);
            frame.x.bring_forward(frame.window);
        }
    }

    fn open(&mut self) -> Result<Frame, String> {
        let x = x()?;
        let px = |v| self.state.fonts.px(v);
        let areas = super::platform::work_areas(&x);
        let area = super::platform::cursor_position()
            .and_then(|at| areas.iter().find(|area| area.contains(at)))
            .unwrap_or(&areas[0]);
        let most = (area.w as i32, area.h as i32);
        let size = (px(964).min(most.0), px(720).min((most.1 - px(60)).max(1)));
        let least = (px(SMALLEST.0).min(size.0), px(SMALLEST.1).min(size.1));
        let (window, pen) = x.managed(window_title(), size, least)?;
        let keyboard = Keyboard::read(&x.conn).unwrap_or_default();
        INBOX.with_borrow_mut(|inbox| {
            *inbox = Inbox {
                window: Some(window),
                ..Inbox::default()
            }
        });
        self.state.size = size;
        self.state.refresh();
        Ok(Frame {
            x,
            window,
            pen,
            keyboard,
        })
    }

    /// Ready to type another name for the selected pet.
    pub fn focus_name(&mut self) {
        self.state.open_page(PETS);
        self.state.set_focus(Some(ID_NAME_EDIT));
    }

    /// All words again, after the language has changed.
    pub fn retranslate(&mut self) {
        self.state.view.message.clear();
        self.state.refresh();
        if let Some(frame) = &self.frame {
            frame.x.entitle(frame.window, window_title());
        }
    }

    /// What became of a company, below its row.
    pub fn company_message(&mut self, message: &str) {
        self.state.view.message = message.into();
        self.state.refresh();
    }

    pub fn sync(&mut self, data: PreferencesState) {
        self.state.sync(data);
    }

    pub fn is_visible(&self) -> bool {
        self.frame.is_some()
    }

    /// What the user has done here since the last frame. Paints as well.
    pub fn poll(&mut self) -> Vec<PreferencesEvent> {
        let (events, commands) = INBOX.with_borrow_mut(|inbox| {
            (
                std::mem::take(&mut inbox.events),
                std::mem::take(&mut inbox.commands),
            )
        });
        for command in commands {
            let event = PreferencesEvent::RunAction(command);
            self.state.events.push(event);
        }
        for event in events {
            let Some(frame) = &mut self.frame else { break };
            if !self.state.take(frame, &event) {
                self.state.close();
                self.frame = None;
            }
        }
        if let Some(frame) = &self.frame {
            let moves = self.state.view.page == ACTIVITIES && self.state.shelf.moves();
            if std::mem::take(&mut self.state.dirty) || moves {
                let canvas = self.state.paint();
                let (w, h) = (canvas.width, canvas.height);
                let to = (frame.window, frame.pen);
                let _ = frame.x.paint(to, &canvas.pixels, w, (0, 0, w, h));
            }
        }
        std::mem::take(&mut self.state.events)
    }
}

fn window_title() -> &'static str {
    crate::language::text("Claude Mascot · Settings", "Claude Mascot · Настройки")
}

fn inside([x, y, w, h]: [i32; 4], (mx, my): (i32, i32)) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

impl State {
    fn new(fonts: Fonts) -> Self {
        let size = (fonts.px(964), fonts.px(720));
        let mut state = Self {
            data: PreferencesState::default(),
            view: View::default(),
            events: Vec::new(),
            fonts,
            size,
            bar: Vec::new(),
            page: Page::default(),
            scrolls: [0; PAGE_COUNT],
            shelf: Shelf::default(),
            focus: None,
            by_keys: false,
            hover: None,
            pressed: None,
            drag: None,
            typing: None,
            gaps: None,
            mouse: (-1, -1),
            dirty: true,
        };
        state.refresh();
        state
    }

    fn acts(&mut self) -> Acts<'_> {
        Acts {
            data: &mut self.data,
            view: &mut self.view,
            events: &mut self.events,
        }
    }

    fn sync(&mut self, data: PreferencesState) {
        if self.data == data {
            return;
        }
        // A deletion that is still in the queue has shifted the numbers.
        if self.data.company_names != data.company_names {
            self.view.deleting = None;
        }
        // Another pet: its name, not the one that was being typed.
        let other = self.data.selected_pet_id != data.selected_pet_id;
        self.data = data;
        self.refresh();
        if other && self.focus == Some(ID_NAME_EDIT) {
            self.begin_typing(ID_NAME_EDIT);
        }
    }

    /// Both parts of the window anew.
    fn refresh(&mut self) {
        let bar_w = self.fonts.px(BAR_W);
        self.bar = bar(&self.data, &self.view, &self.fonts, bar_w, self.size.1);
        let width = (self.size.0 - bar_w - self.fonts.px(RAIL)).max(1);
        self.page = page(&self.data, &self.view, &self.fonts, width);
        if self.spec(ID_MIN_GAP).is_none_or(|spec| !spec.enabled) {
            // Half an edit does not outlive its fields.
            self.gaps = None;
        }
        for spec in &mut self.page.specs {
            match (spec.kind, &self.gaps) {
                (Kind::Slider, _) => spec.note = scale_step(self.data.scale).to_string(),
                (Kind::Edit, Some([min, _])) if spec.id == ID_MIN_GAP => spec.text.clone_from(min),
                (Kind::Edit, Some([_, max])) if spec.id == ID_MAX_GAP => spec.text.clone_from(max),
                (Kind::Gallery, _) => {
                    self.shelf.width = spec.place[2];
                    let items = matching_activities(&self.view.query);
                    if self.shelf.items != items {
                        self.shelf.items = items;
                        self.shelf.choose(None);
                    }
                }
                _ => {}
            }
        }
        self.scroll_to(self.scroll());
        if self
            .focus
            .is_some_and(|id| self.spec(id).is_none_or(|spec| !spec.enabled))
        {
            // Or the keyboard would be dead.
            self.typing = None;
            self.focus = Some(ID_NAV_BASE + self.view.page as i32);
        }
        self.hover = self.under(self.mouse);
        self.dirty = true;
    }

    fn scroll(&self) -> i32 {
        self.scrolls[self.view.page]
    }

    fn scroll_to(&mut self, scroll: i32) {
        let most = (self.page.height - self.size.1).max(0);
        self.scrolls[self.view.page] = scroll.clamp(0, most);
        self.dirty = true;
    }

    fn spec(&self, id: i32) -> Option<&Spec> {
        self.bar
            .iter()
            .chain(&self.page.specs)
            .find(|spec| spec.id == id)
    }

    /// Where a control is in the window.
    fn area(&self, spec: &Spec) -> [i32; 4] {
        let [x, y, w, h] = spec.place;
        if matches!(spec.kind, Kind::Nav(_) | Kind::Rest) {
            spec.place
        } else {
            [x + self.fonts.px(BAR_W), y - self.scroll(), w, h]
        }
    }

    fn under(&self, mouse: (i32, i32)) -> Option<i32> {
        self.bar
            .iter()
            .chain(&self.page.specs)
            .filter(|spec| spec.enabled && !matches!(spec.kind, Kind::Label(_)))
            .find(|spec| {
                let [x, y, w, h] = self.area(spec);
                // A field is as large as the ground it stands on.
                let more = if spec.kind == Kind::Edit {
                    self.fonts.px(10)
                } else {
                    0
                };
                inside([x - more, y - more, w + 2 * more, h + 2 * more], mouse)
            })
            .map(|spec| spec.id)
    }

    /// The card of the gallery at this point.
    fn card(&self, (mx, my): (i32, i32)) -> Option<usize> {
        let [x, y, ..] = self.area(self.spec(ID_GALLERY)?);
        self.shelf.hit(self.fonts.scale, (mx - x, my - y))
    }

    /// The sign at the right, if the page goes on below the window.
    fn rail(&self) -> Option<[i32; 4]> {
        let (width, height) = self.size;
        let all = self.page.height;
        if all <= height {
            return None;
        }
        let long = (height * height / all).max(self.fonts.px(30));
        let top = (height - long) * self.scroll() / (all - height);
        let wide = self.fonts.px(RAIL);
        Some([width - wide, top, wide, long])
    }

    /// Nothing of this visit is left for the next one.
    fn close(&mut self) {
        self.leave_field();
        self.set_focus(None);
        self.gaps = None;
        (self.drag, self.pressed, self.hover) = (None, None, None);
        self.mouse = (-1, -1);
        self.shelf.choose(None);
        self.view.naming = None;
        self.view.deleting = None;
        self.refresh();
    }

    // ---- what the user does

    /// False if the window is to be closed.
    fn take(&mut self, frame: &mut Frame, event: &Event) -> bool {
        match event {
            Event::Expose(_) => self.dirty = true,
            Event::ConfigureNotify(e) => {
                let size = (i32::from(e.width), i32::from(e.height));
                if size != self.size {
                    self.size = size;
                    self.refresh();
                }
            }
            Event::ClientMessage(e) => return !frame.x.is_close(e),
            Event::MappingNotify(_) => {
                if let Some(keyboard) = Keyboard::read(&frame.x.conn) {
                    frame.keyboard = keyboard;
                }
            }
            // The menu "Do not disturb" takes the keyboard and gives it back.
            Event::FocusIn(e) | Event::FocusOut(e)
                if matches!(e.mode, NotifyMode::GRAB | NotifyMode::UNGRAB) => {}
            // What was typed counts, even if the user goes on elsewhere.
            Event::FocusOut(_) => {
                self.leave_field();
                if self.hover != Some(ID_GALLERY) {
                    self.shelf.choose(None);
                    self.dirty = true;
                }
            }
            Event::FocusIn(_) => {
                if let Some(id) = self.focus.filter(|_| self.typing.is_none()) {
                    self.begin_typing(id);
                    self.dirty = true;
                }
            }
            Event::MotionNotify(e) => self.moved((e.event_x.into(), e.event_y.into())),
            Event::LeaveNotify(_) if self.drag.is_none() => self.moved((-1, -1)),
            Event::ButtonPress(e) => {
                self.moved((e.event_x.into(), e.event_y.into()));
                match e.detail {
                    1 => self.press(),
                    4 => self.scroll_to(self.scroll() - self.fonts.px(60)),
                    5 => self.scroll_to(self.scroll() + self.fonts.px(60)),
                    _ => {}
                }
                self.moved(self.mouse);
            }
            Event::ButtonRelease(e) if e.detail == 1 => {
                self.moved((e.event_x.into(), e.event_y.into()));
                let at = Vec2::new(e.root_x.into(), e.root_y.into());
                if self.release() == After::AskHowLong {
                    popup::open(frame.window, crate::menu::rest_items(), at);
                }
            }
            Event::KeyPress(e) => {
                let key = frame.keyboard.key(e.detail, e.state.into());
                if key.control && key.latin == u32::from('v') {
                    if self.typing.is_some() {
                        frame.x.ask_clipboard(frame.window);
                    }
                    return true;
                }
                match self.key(key) {
                    None => return false,
                    Some(After::AskHowLong) => {
                        let at = super::platform::cursor_position().unwrap_or_default();
                        popup::open(frame.window, crate::menu::rest_items(), at);
                    }
                    Some(_) => {}
                }
            }
            Event::SelectionNotify(e) => {
                let text = frame.x.clipboard(e);
                self.insert(text.chars().filter(|c| !c.is_control()));
            }
            _ => {}
        }
        true
    }

    fn moved(&mut self, mouse: (i32, i32)) {
        self.mouse = mouse;
        match self.drag {
            Some(Drag::Slider) => return self.slide(mouse.0),
            Some(Drag::Rail(grip)) => {
                if let Some([_, _, _, long]) = self.rail() {
                    let way = (self.size.1 - long).max(1);
                    let most = self.page.height - self.size.1;
                    self.scroll_to((mouse.1 - grip) * most / way);
                }
                return;
            }
            None => {}
        }
        let hover = self.under(mouse);
        if hover == Some(ID_GALLERY) {
            let card = self.card(mouse);
            self.dirty |= self.shelf.choose(card);
        } else if self.hover == Some(ID_GALLERY) {
            self.dirty |= self.shelf.choose(None);
        }
        self.dirty |= self.hover != hover;
        self.hover = hover;
    }

    fn press(&mut self) {
        self.by_keys = false;
        if let Some([x, y, _, long]) = self.rail().filter(|r| self.mouse.0 >= r[0]) {
            let on_it = inside([x, y, self.size.0 - x, long], self.mouse);
            let grip = if on_it { self.mouse.1 - y } else { long / 2 };
            self.drag = Some(Drag::Rail(grip));
            return self.moved(self.mouse);
        }
        self.pressed = self.hover;
        let focus = self.hover.unwrap_or(ID_NAV_BASE + self.view.page as i32);
        let edit = self.spec(focus).is_some_and(|s| s.kind == Kind::Edit);
        if edit && self.focus == Some(focus) && self.typing.is_some() {
            self.put_caret(self.mouse.0);
        } else {
            // A click beside a field ends the typing.
            self.set_focus(Some(focus));
            if edit && self.typing.is_none() {
                self.begin_typing(focus);
            }
        }
        if self.pressed == Some(ID_SCALE) {
            self.drag = Some(Drag::Slider);
            self.slide(self.mouse.0);
        }
    }

    fn release(&mut self) -> After {
        self.drag = None;
        match self.pressed.take().filter(|id| Some(*id) == self.hover) {
            Some(ID_GALLERY) => {
                self.play();
                After::Nothing
            }
            Some(id) => self.click(id),
            None => After::Nothing,
        }
    }

    /// The scene of the chosen card.
    fn play(&mut self) {
        if let Some(&scene) = self.shelf.chosen.and_then(|n| self.shelf.items.get(n)) {
            self.acts().run(cmd::scene(CATALOG[scene].id));
        }
    }

    fn click(&mut self, id: i32) -> After {
        let Some(spec) = self.spec(id).filter(|spec| spec.enabled) else {
            return After::Nothing;
        };
        if matches!(spec.kind, Kind::Edit | Kind::Slider | Kind::Gallery) {
            return After::Nothing;
        }
        let on = spec.kind != Kind::Toggle || !spec.on;
        let before = (self.view.naming.is_some(), self.view.deleting);
        let after = self.acts().click(id, on);
        match after {
            After::Page(page) => self.open_page(page),
            After::SaveCompany => {
                let name = self.view.naming.clone().unwrap_or_default();
                self.acts().save_company(&name);
            }
            After::Nothing | After::AskHowLong => {}
        }
        self.refresh();
        // A question brings the focus along.
        if self.view.naming.is_some() && !before.0 {
            self.set_focus(Some(ID_SET_NAME));
        } else if self.view.deleting.is_some() && self.view.deleting != before.1 {
            self.set_focus(Some(ID_KEEP_SET));
        }
        after
    }

    fn open_page(&mut self, page: usize) {
        if page >= PAGE_COUNT || page == self.view.page {
            return;
        }
        if !self.leave_field() {
            // The page says below what is wrong with the name.
            self.begin_typing(ID_NAME_EDIT);
            self.scroll_to(self.page.height);
            return;
        }
        self.acts().open_page(page);
        self.shelf.choose(None);
        self.focus = Some(ID_NAV_BASE + page as i32);
        self.refresh();
    }

    fn slide(&mut self, x: i32) {
        let Some(spec) = self.spec(ID_SCALE) else {
            return;
        };
        let ([left, _, w, _], thumb) = (self.area(spec), self.fonts.px(THUMB));
        let way = (w - thumb).max(1);
        let step = ((x - left - thumb / 2).clamp(0, way) * SCALE_STEPS + way / 2) / way;
        if self.acts().set_scale_step(step) {
            self.refresh();
        }
    }

    // ---- the keyboard

    /// None closes the window.
    fn key(&mut self, key: Key) -> Option<After> {
        let is = |c: char| key.latin == u32::from(c);
        let page = self.view.page;
        self.dirty = true;
        if key.control {
            match key.name {
                named::TAB | named::BACK_TAB => {
                    let step = if key.shift { PAGE_COUNT - 1 } else { 1 };
                    self.by_keys = true;
                    self.open_page((page + step) % PAGE_COUNT);
                }
                _ if is('f') => {
                    self.open_page(ACTIVITIES);
                    if self.view.page == ACTIVITIES {
                        self.set_focus(Some(ID_SEARCH));
                    }
                }
                _ if is('a') => {
                    if let Some(typing) = &mut self.typing {
                        typing.all = true;
                    }
                }
                _ if is('w') => return None,
                _ => {}
            }
            return Some(After::Nothing);
        }
        match key.name {
            named::ESCAPE => {
                let question = self.acts().cancel();
                self.refresh();
                return question.then_some(After::Nothing);
            }
            named::TAB | named::BACK_TAB => {
                self.by_keys = true;
                self.go_on(key.shift || key.name == named::BACK_TAB);
                return Some(After::Nothing);
            }
            named::PAGE_UP => self.scroll_to(self.scroll() - self.size.1 * 4 / 5),
            named::PAGE_DOWN => self.scroll_to(self.scroll() + self.size.1 * 4 / 5),
            _ if self.typing.is_some() => self.type_key(key),
            _ => return Some(self.press_key(key.name)),
        }
        Some(After::Nothing)
    }

    /// A key while a button, a choice, the slider or a card has the focus.
    fn press_key(&mut self, name: u32) -> After {
        self.by_keys = true;
        let Some(id) = self.focus else {
            return After::Nothing;
        };
        let by = match name {
            named::LEFT => (-1, 0),
            named::RIGHT => (1, 0),
            named::UP => (0, -1),
            named::DOWN => (0, 1),
            named::ENTER | named::KEYPAD_ENTER | 0x20 => {
                if id == ID_GALLERY {
                    self.play();
                    return After::Nothing;
                }
                return self.click(id);
            }
            _ => return After::Nothing,
        };
        let step = by.0 + by.1;
        if id == ID_GALLERY {
            let card = self.shelf.step(self.fonts.scale, by);
            self.shelf.choose(Some(card));
            self.show_card(card);
        } else if id == ID_SCALE {
            // Up is larger.
            let step = scale_step(self.data.scale) + by.0 - by.1;
            if self.acts().set_scale_step(step) {
                self.refresh();
            }
        } else if let Some(next) = self.neighbour(id, step) {
            self.focus = Some(next);
            let after = self.click(next);
            self.show_focus();
            return after;
        }
        After::Nothing
    }

    /// The next one of the choices that belong together.
    fn neighbour(&self, id: i32, step: i32) -> Option<i32> {
        let specs = if self.bar.iter().any(|spec| spec.id == id) {
            &self.bar
        } else {
            &self.page.specs
        };
        let at = specs.iter().position(|spec| spec.id == id)?;
        let belongs = |spec: &Spec| spec.kind.is_choice();
        if !belongs(&specs[at]) {
            return None;
        }
        let next = at as i32 + step;
        let next = usize::try_from(next).ok()?;
        let other = specs.get(next).filter(|spec| belongs(spec))?;
        // `first` begins a group.
        let border = if step > 0 { other } else { &specs[at] };
        (!border.first).then_some(other.id)
    }

    /// With Tab: to every control, but only once to a group of choices.
    fn stops(&self) -> Vec<i32> {
        let mut stops: Vec<i32> = Vec::new();
        let mut group: Vec<&Spec> = Vec::new();
        let end = |group: &mut Vec<&Spec>, stops: &mut Vec<i32>| {
            let stop = group.iter().find(|spec| spec.on).or(group.first());
            stops.extend(stop.map(|spec| spec.id));
            group.clear();
        };
        for spec in self.bar.iter().chain(&self.page.specs) {
            if spec.kind.is_choice() {
                if spec.first {
                    end(&mut group, &mut stops);
                }
                group.push(spec);
                continue;
            }
            end(&mut group, &mut stops);
            if spec.enabled && !matches!(spec.kind, Kind::Label(_)) {
                stops.push(spec.id);
            }
        }
        end(&mut group, &mut stops);
        stops
    }

    fn go_on(&mut self, back: bool) {
        let stops = self.stops();
        let count = stops.len();
        let now = stops.iter().position(|id| Some(*id) == self.focus);
        let next = match (now, back) {
            (Some(n), false) => (n + 1) % count,
            (Some(n), true) => (n + count - 1) % count,
            (None, _) => 0,
        };
        if let Some(&id) = stops.get(next) {
            self.set_focus(Some(id));
            if id == ID_GALLERY && self.shelf.chosen.is_none() {
                self.shelf.choose(Some(0));
            }
            self.show_focus();
        }
    }

    fn show_focus(&mut self) {
        let place = self
            .focus
            .and_then(|id| self.page.specs.iter().find(|spec| spec.id == id))
            .map(|spec| spec.place);
        if let Some([_, y, _, h]) = place {
            self.show_part(y, h.min(self.size.1 / 2));
        }
    }

    fn show_card(&mut self, card: usize) {
        if let Some(spec) = self.spec(ID_GALLERY) {
            let top = spec.place[1];
            let [_, y, _, h] = self.shelf.place(self.fonts.scale, card);
            self.show_part(top + y, h);
        }
    }

    /// Scroll as little as it takes to see this part of the page.
    fn show_part(&mut self, top: i32, height: i32) {
        let air = self.fonts.px(16);
        let low = top + height + air - self.size.1;
        self.scroll_to(self.scroll().clamp(low.min(top - air), top - air));
    }

    // ---- the fields

    fn set_focus(&mut self, id: Option<i32>) {
        if self.focus == id {
            return;
        }
        let gap = |id: Option<i32>| matches!(id, Some(ID_MIN_GAP | ID_MAX_GAP));
        if gap(self.focus) && gap(id) {
            // Moving between the two is still one edit of the range.
            self.keep_gap();
            self.typing = None;
            self.refresh();
        } else {
            self.leave_field();
        }
        if id != Some(ID_GALLERY) && self.hover != Some(ID_GALLERY) {
            // Nobody looks at that card any more.
            self.shelf.choose(None);
        }
        self.focus = id;
        self.typing = None;
        if let Some(id) = id {
            self.begin_typing(id);
        }
        self.dirty = true;
    }

    fn begin_typing(&mut self, id: i32) {
        let Some(spec) = self.spec(id).filter(|spec| spec.kind == Kind::Edit) else {
            return;
        };
        let text: Vec<char> = spec.text.chars().collect();
        self.typing = Some(Typing {
            id,
            caret: text.len(),
            all: !text.is_empty(),
            text,
        });
    }

    fn keep_gap(&mut self) {
        let Some(typing) = &self.typing else { return };
        let text: String = typing.text.iter().collect();
        let mut gaps = self
            .gaps
            .take()
            .unwrap_or_else(|| [self.data.min_gap, self.data.max_gap].map(compact_number));
        gaps[usize::from(typing.id == ID_MAX_GAP)] = text;
        self.gaps = Some(gaps);
    }

    /// What stands in a field counts, whichever way the user leaves it.
    /// False if it is no name.
    fn leave_field(&mut self) -> bool {
        let Some(id) = self.typing.as_ref().map(|typing| typing.id) else {
            return true;
        };
        let mut refused = false;
        match id {
            ID_NAME_EDIT => {
                let text: String = self
                    .typing
                    .take()
                    .map_or_else(String::new, |typing| typing.text.into_iter().collect());
                refused = self.acts().rename(&text);
            }
            ID_MIN_GAP | ID_MAX_GAP => {
                self.keep_gap();
                if let Some([min, max]) = self.gaps.take() {
                    self.acts().set_own_spacing(&min, &max);
                }
            }
            _ => {}
        }
        self.typing = None;
        self.refresh();
        !refused
    }

    fn type_key(&mut self, key: Key) {
        let Some(typing) = &mut self.typing else {
            return;
        };
        let end = typing.text.len();
        match key.name {
            named::LEFT => typing.caret = typing.caret.saturating_sub(1),
            named::RIGHT => typing.caret = (typing.caret + 1).min(end),
            named::HOME => typing.caret = 0,
            named::END => typing.caret = end,
            named::BACKSPACE | named::DELETE => {
                if typing.all {
                    typing.text.clear();
                    typing.caret = 0;
                } else if key.name == named::DELETE && typing.caret < end {
                    typing.text.remove(typing.caret);
                } else if key.name == named::BACKSPACE && typing.caret > 0 {
                    typing.caret -= 1;
                    typing.text.remove(typing.caret);
                }
                typing.all = false;
                return self.typed();
            }
            named::ENTER | named::KEYPAD_ENTER => return self.accept(),
            _ => return self.insert(key.letter.into_iter()),
        }
        typing.all = false;
    }

    fn insert(&mut self, letters: impl Iterator<Item = char>) {
        let Some(typing) = &mut self.typing else {
            return;
        };
        let mut changed = false;
        for letter in letters {
            if std::mem::take(&mut typing.all) {
                typing.text.clear();
                typing.caret = 0;
            }
            // Names have up to 64; more than that is not looked at anyway.
            if typing.text.len() < 80 {
                typing.text.insert(typing.caret, letter);
                typing.caret += 1;
                changed = true;
            }
        }
        if changed {
            self.typed();
        }
    }

    /// Some fields count at once, not when they are left.
    fn typed(&mut self) {
        let Some(typing) = &self.typing else { return };
        let text: String = typing.text.iter().collect();
        match typing.id {
            ID_SEARCH => self.view.query = text,
            ID_SET_NAME => self.view.naming = Some(text),
            _ => {
                self.dirty = true;
                return;
            }
        }
        self.refresh();
    }

    fn accept(&mut self) {
        let Some(id) = self.focus else { return };
        if id == ID_SET_NAME {
            self.click(ID_SAVE_SET);
            return;
        }
        self.leave_field();
        self.begin_typing(id);
        self.dirty = true;
    }

    fn put_caret(&mut self, x: i32) {
        let Some(typing) = &self.typing else { return };
        let Some(spec) = self.spec(typing.id) else {
            return;
        };
        let way = f64::from(x - self.area(spec)[0]) + self.hidden(typing, spec.place[2]);
        let at = |n: usize| {
            let text: String = typing.text[..n].iter().collect();
            self.fonts.exact(self.fonts.text, &text)
        };
        let caret = (0..=typing.text.len())
            .min_by(|&a, &b| (at(a) - way).abs().total_cmp(&(at(b) - way).abs()))
            .unwrap_or(0);
        if let Some(typing) = &mut self.typing {
            (typing.caret, typing.all) = (caret, false);
        }
        self.dirty = true;
    }

    /// How much of a long text is to the left of its field.
    fn hidden(&self, typing: &Typing, width: i32) -> f64 {
        let before: String = typing.text[..typing.caret].iter().collect();
        (self.fonts.exact(self.fonts.text, &before) + 2.0 - f64::from(width)).max(0.0)
    }

    // ---- the picture

    fn paint(&mut self) -> Canvas {
        let c = Colors::OWN;
        let (width, height) = self.size;
        let bar_w = self.fonts.px(BAR_W);
        let mut canvas = Canvas::new(width.max(1) as usize, height.max(1) as usize);
        fill(&mut canvas, [0, 0, width, height], c.page);
        let scroll = self.scroll();
        plates(&mut canvas, &self.fonts, &self.page, (bar_w, scroll));
        self.shelf.offscreen = self.shelf.chosen.is_some();
        for spec in &self.page.specs {
            let area = self.area(spec);
            if area[1] >= height || area[1] + area[3] <= 0 {
                continue;
            }
            match spec.kind {
                Kind::Gallery => {
                    let color = self.data.selected_color();
                    let at = (area[0], area[1]);
                    self.shelf.paint(&mut canvas, &self.fonts, color, at);
                }
                Kind::Edit => self.paint_edit(&mut canvas, spec, area),
                _ => control(
                    &mut canvas,
                    &self.fonts,
                    &self.page,
                    spec,
                    area,
                    self.stand(spec),
                ),
            }
        }
        if let Some([x, y, w, h]) = self.rail() {
            let thin = self.fonts.px(4);
            fill(&mut canvas, [x + (w - thin) / 2, y, thin, h], c.line);
        }
        // Over whatever of the page may reach under it.
        fill(&mut canvas, [0, 0, bar_w, height], c.bar);
        for spec in &self.bar {
            control(
                &mut canvas,
                &self.fonts,
                &self.page,
                spec,
                spec.place,
                self.stand(spec),
            );
        }
        canvas
    }

    fn stand(&self, spec: &Spec) -> Stand {
        Stand {
            hot: self.hover == Some(spec.id),
            focus: self.by_keys && self.focus == Some(spec.id),
        }
    }

    fn paint_edit(&self, canvas: &mut Canvas, spec: &Spec, area: [i32; 4]) {
        let (c, f) = (Colors::OWN, &self.fonts);
        let [x, y, w, h] = area;
        let Some(typing) = self.typing.as_ref().filter(|t| t.id == spec.id) else {
            let empty = spec.text.is_empty();
            let (text, ink) = if empty {
                (&spec.note, c.quiet)
            } else {
                (&spec.text, c.text)
            };
            return f.say(canvas, f.text, text, area, Align::Left, ink);
        };
        // Only the part around the caret, cut to the field.
        let hidden = self.hidden(typing, w);
        let text: String = typing.text.iter().collect();
        let mut line = Canvas::new(w.max(1) as usize, h.max(1) as usize);
        let long = f.width(f.text, &text);
        let left = -hidden.round() as i32;
        fill(&mut line, [0, 0, w, h], c.well);
        if typing.all {
            fill(&mut line, [left, 0, long, h], c.accent);
        }
        let ink = if typing.all { c.on_accent } else { c.text };
        f.say(
            &mut line,
            f.text,
            &text,
            [left, 0, long + 1, h],
            Align::Left,
            ink,
        );
        if !typing.all {
            let before: String = typing.text[..typing.caret].iter().collect();
            let at = left + f.exact(f.text, &before).round() as i32;
            fill(&mut line, [at.min(w - 2), 0, f.px(1).max(1), h], c.text);
        }
        for (row, pixels) in (y..).zip(line.pixels.chunks_exact(line.width)) {
            for (column, &pixel) in (x..).zip(pixels) {
                canvas.pixel(column, row, pixel);
            }
        }
    }
}

#[cfg(test)]
mod tests;
