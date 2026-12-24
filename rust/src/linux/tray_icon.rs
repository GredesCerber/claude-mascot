//! The icon in the tray, by the protocol that KDE has brought and most
//! desktops know (StatusNotifierItem). GNOME needs an extension for it, which
//! Ubuntu has. Where nobody shows icons, nothing happens.
//!
//! All of it runs on threads of its own: a slow desktop never holds the pets.
use super::tray::TrayEvent;
use crate::menu::{tray_items, Item, MenuState};
use ksni::blocking::TrayMethods as _;
use ksni::menu::{CheckmarkItem, StandardItem, Submenu};
use ksni::MenuItem;
use std::cell::RefCell;
use std::sync::mpsc::{Receiver, Sender};

/// What the icon shows now.
#[derive(Clone, Default, PartialEq)]
struct Face {
    menu: MenuState,
    words: String,
}

struct Icon {
    face: Face,
    picture: Vec<ksni::Icon>,
    events: Sender<TrayEvent>,
}

pub(super) struct TrayIcon {
    faces: Sender<Face>,
    events: Receiver<TrayEvent>,
    shown: RefCell<Face>,
}

impl TrayIcon {
    /// None if there is no thread for it.
    pub fn new(words: &str) -> Option<Self> {
        let (faces, changes) = std::sync::mpsc::channel::<Face>();
        let (tell, events) = std::sync::mpsc::channel();
        let face = Face {
            words: words.into(),
            ..Face::default()
        };
        let first = face.clone();
        std::thread::Builder::new()
            .name("mascot-tray".into())
            .spawn(move || {
                let icon = Icon {
                    face: first,
                    picture: picture(),
                    events: tell,
                };
                // The desktop may still be starting: then the icon comes later.
                let Ok(handle) = icon.assume_sni_available(true).spawn() else {
                    return;
                };
                while let Ok(mut face) = changes.recv() {
                    // Only the newest one counts.
                    while let Ok(newer) = changes.try_recv() {
                        face = newer;
                    }
                    if handle.update(|icon| icon.face = face).is_none() {
                        return;
                    }
                }
                handle.shutdown().wait();
            })
            .ok()?;
        Some(Self {
            faces,
            events,
            shown: RefCell::new(face),
        })
    }

    pub fn take_events(&self) -> impl Iterator<Item = TrayEvent> + '_ {
        self.events.try_iter()
    }

    pub fn set_menu_state(&self, menu: MenuState) {
        self.change(|face| face.menu = menu);
    }

    pub fn set_tooltip(&self, words: &str) {
        self.change(|face| words.clone_into(&mut face.words));
    }

    /// Asked for at every frame: only what is new goes to the desktop.
    fn change(&self, with: impl FnOnce(&mut Face)) {
        let mut shown = self.shown.borrow_mut();
        let before = shown.clone();
        with(&mut shown);
        if *shown != before {
            let _ = self.faces.send(shown.clone());
        }
    }
}

/// In the byte order of the protocol: opacity first.
fn picture() -> Vec<ksni::Icon> {
    let Some(icon) = super::x11::icon() else {
        return Vec::new();
    };
    vec![ksni::Icon {
        width: icon[0] as i32,
        height: icon[1] as i32,
        data: icon[2..].iter().flat_map(|p| p.to_be_bytes()).collect(),
    }]
}

impl ksni::Tray for Icon {
    /// Every click opens the menu, as on Windows.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "claude-mascot".into()
    }

    fn title(&self) -> String {
        "Claude Mascot".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.picture.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: self.face.words.clone(),
            ..ksni::ToolTip::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        items(tray_items(&self.face.menu))
    }
}

fn items(list: Vec<Item>) -> Vec<MenuItem<Icon>> {
    let quiet = |label: String| {
        StandardItem {
            label: plain(&label),
            enabled: false,
            ..StandardItem::default()
        }
        .into()
    };
    list.into_iter()
        .map(|item| match item {
            Item::Separator => MenuItem::Separator,
            Item::Header { title, note } => quiet(format!("{title} · {note}")),
            Item::Remark(text) => quiet(text),
            Item::Submenu { label, items: list } => Submenu {
                label: plain(&label),
                submenu: items(list),
                ..Submenu::default()
            }
            .into(),
            Item::Command {
                id,
                label,
                on: true,
                enabled,
            } => CheckmarkItem {
                label: plain(&label),
                enabled,
                checked: true,
                activate: Box::new(move |icon: &mut Icon, _| icon.tell(id)),
                ..CheckmarkItem::default()
            }
            .into(),
            Item::Command {
                id, label, enabled, ..
            } => StandardItem {
                label: plain(&label),
                enabled,
                activate: Box::new(move |icon: &mut Icon, _| icon.tell(id)),
                ..StandardItem::default()
            }
            .into(),
        })
        .collect()
}

/// A single underscore would mark the key of a menu line.
fn plain(label: &str) -> String {
    label.replace('_', "__")
}

impl Icon {
    fn tell(&mut self, command: u16) {
        let _ = self.events.send(TrayEvent::Command(command));
    }
}
