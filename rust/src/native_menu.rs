//! Shows a menu model as a native popup menu, in the colors of the program.
//!
//! It stays a menu of Windows: keys, screen readers and the pointer work as in
//! every other program. Only the painting is ours, and with a high-contrast
//! theme not even that.

use crate::engine::{Pet, Skin as PetSkin, State};
use crate::menu::Item;
use crate::platform::wide;
use crate::render::Renderer;
use crate::Vec2;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const BACKGROUND: u32 = 0x2B2623;
const LINE: u32 = 0x443B35;
const TEXT: u32 = 0xF3EDE2;
const QUIET_TEXT: u32 = 0xA59D94;
const GRAY_TEXT: u32 = 0x7F766D;
const ACCENT: u32 = 0xD97757;
const ON_ACCENT: u32 = 0x211A16;

/// Sizes at 96 DPI.
const ROW: i32 = 36;
const SEPARATOR: i32 = 13;
const HEADER: i32 = 70;
const SIDE: i32 = 16;
const ARROW: i32 = 24;
const NARROWEST: i32 = 210;
/// A drawn pixel of the pet in the header.
const PORTRAIT_CELL: f64 = 3.0;

/// What a screen reader looks for at the start of an own-drawn item's data.
#[repr(C)]
struct AccessibleText {
    signature: u32,
    length: u32,
    text: *const u16,
}
const ACCESSIBLE_SIGNATURE: u32 = 0xAA0D_F00D;

/// Everything Windows needs to hear again when it paints an item.
#[repr(C)]
struct Face {
    // First: Windows finds it through the item data.
    accessible: AccessibleText,
    spoken: Vec<u16>,
    label: Vec<u16>,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Command { on: bool, enabled: bool },
    Submenu,
    Header { note: Vec<u16> },
    Separator,
}

impl Face {
    // Boxed: the accessible text points into the same allocation.
    fn new(item: &Item) -> Box<Self> {
        let (label, kind) = match item {
            Item::Command {
                label, on, enabled, ..
            } => (
                label.as_str(),
                Kind::Command {
                    on: *on,
                    enabled: *enabled,
                },
            ),
            Item::Submenu { label, .. } => (label.as_str(), Kind::Submenu),
            Item::Header { title, note } => (
                title.as_str(),
                Kind::Header {
                    note: note.encode_utf16().collect(),
                },
            ),
            Item::Separator => ("", Kind::Separator),
        };
        let spoken = wide(&spoken(item));
        let mut face = Box::new(Self {
            accessible: AccessibleText {
                signature: ACCESSIBLE_SIGNATURE,
                length: spoken.len() as u32 - 1,
                text: null(),
            },
            spoken,
            label: label.encode_utf16().collect(),
            kind,
        });
        face.accessible.text = face.spoken.as_ptr();
        face
    }
}

/// The text of an item where nothing is painted by us.
fn spoken(item: &Item) -> String {
    match item {
        Item::Command { label, .. } | Item::Submenu { label, .. } => label.clone(),
        Item::Header { title, note } => format!("{title} · {note}"),
        Item::Separator => String::new(),
    }
}

/// A picture without half-transparent edges: `None` is background.
struct Picture {
    width: i32,
    height: i32,
    pixels: Vec<u32>,
}

struct Skin {
    scale: f64,
    font: HFONT,
    bold: HFONT,
    small: HFONT,
    background: HBRUSH,
    portrait: Option<Picture>,
    // Boxed: Windows holds the address of each while the list still grows.
    #[allow(clippy::vec_box)]
    faces: Vec<Box<Face>>,
}

impl Skin {
    fn new(scale: f64, portrait: Option<Picture>) -> Self {
        // SAFETY: plain creation; Drop deletes all four.
        unsafe {
            Self {
                scale,
                font: font(15.0 * scale, FW_NORMAL),
                bold: font(15.0 * scale, FW_SEMIBOLD),
                small: font(13.0 * scale, FW_NORMAL),
                background: CreateSolidBrush(colorref(BACKGROUND)),
                portrait,
                faces: Vec::new(),
            }
        }
    }

    fn px(&self, value: i32) -> i32 {
        (f64::from(value) * self.scale).round() as i32
    }

    fn text_left(&self, face: &Face) -> i32 {
        let portrait = match (&face.kind, &self.portrait) {
            (Kind::Header { .. }, Some(picture)) => picture.width + self.px(14),
            _ => 0,
        };
        self.px(SIDE) + portrait
    }

    fn size(&self, face: &Face) -> (i32, i32) {
        let width = |font, text: &[u16]| text_width(font, text);
        let (text, height) = match &face.kind {
            Kind::Separator => (0, SEPARATOR),
            Kind::Header { note } => (
                width(self.bold, &face.label).max(width(self.small, note)),
                HEADER,
            ),
            _ => (width(self.font, &face.label) + self.px(ARROW), ROW),
        };
        let wide = self.text_left(face) + text + self.px(SIDE);
        (wide.max(self.px(NARROWEST)), self.px(height))
    }

    /// # Safety
    /// `dc` must be a live device context.
    unsafe fn paint(&self, dc: HDC, rect: RECT, face: &Face, selected: bool) {
        let enabled = !matches!(face.kind, Kind::Command { enabled: false, .. });
        let lit = selected && enabled && matches!(face.kind, Kind::Command { .. } | Kind::Submenu);
        fill(dc, rect, if lit { ACCENT } else { BACKGROUND });
        SetBkMode(dc, TRANSPARENT as i32);
        let color = if lit {
            ON_ACCENT
        } else if enabled {
            TEXT
        } else {
            GRAY_TEXT
        };
        let mut place = RECT {
            left: rect.left + self.text_left(face),
            right: rect.right - self.px(SIDE),
            ..rect
        };
        match &face.kind {
            Kind::Separator => {
                let middle = (rect.top + rect.bottom) / 2;
                let line = RECT {
                    top: middle,
                    bottom: middle + self.px(1).max(1),
                    ..rect
                };
                fill(dc, line, LINE);
            }
            Kind::Header { note } => {
                if let Some(picture) = &self.portrait {
                    let left = rect.left + self.px(SIDE);
                    let top = (rect.top + rect.bottom - picture.height) / 2;
                    picture.paint(dc, left, top);
                }
                let middle = (rect.top + rect.bottom) / 2;
                place.bottom = middle + self.px(2);
                text(dc, self.bold, color, &face.label, place, DT_BOTTOM);
                place.top = middle + self.px(3);
                place.bottom = rect.bottom;
                text(dc, self.small, QUIET_TEXT, note, place, DT_TOP);
            }
            Kind::Command { on, .. } => {
                text(dc, self.font, color, &face.label, place, DT_VCENTER);
                if *on {
                    // A check mark of square pixels, like the pets.
                    let check = [(0, 3), (1, 4), (2, 5), (3, 4), (4, 3), (5, 2), (6, 1)];
                    self.pixels(dc, place, &check, color);
                }
            }
            Kind::Submenu => {
                place.right -= self.px(ARROW);
                text(dc, self.font, color, &face.label, place, DT_VCENTER);
                place.right += self.px(ARROW);
                let arrow = [(4, 1), (5, 2), (6, 3), (5, 4), (4, 5)];
                self.pixels(dc, place, &arrow, if lit { color } else { QUIET_TEXT });
                // Windows would draw its own arrow over ours.
                ExcludeClipRect(dc, rect.left, rect.top, rect.right, rect.bottom);
            }
        }
    }

    /// Paint cells of a 7 by 7 grid at the right end of an item.
    unsafe fn pixels(&self, dc: HDC, place: RECT, cells: &[(i32, i32)], color: u32) {
        let cell = self.px(2).max(1);
        let left = place.right - 7 * cell;
        let top = (place.top + place.bottom - 7 * cell) / 2;
        for (x, y) in cells {
            let square = RECT {
                left: left + x * cell,
                top: top + y * cell,
                right: left + (x + 1) * cell,
                bottom: top + (y + 1) * cell,
            };
            fill(dc, square, color);
        }
    }
}

impl Drop for Skin {
    fn drop(&mut self) {
        // SAFETY: created by `new`, selected into no device context any more.
        unsafe {
            for object in [self.font, self.bold, self.small, self.background] {
                DeleteObject(object);
            }
        }
    }
}

impl Picture {
    /// The pet as it stands there, cut to its outline.
    fn portrait(body_color: u32, scale: f64) -> Option<Self> {
        thread_local! {
            static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
        }
        RENDERER.with_borrow_mut(|cached| {
            if cached.is_none() {
                *cached = Renderer::new().ok();
            }
            let mut pet = Pet::new(1, PetSkin::Claude, Vec2::default());
            pet.state = State::Idle;
            pet.body_color = body_color;
            // The renderer draws a pet from cells of five pixels.
            let cell = (PORTRAIT_CELL * scale).round() / 5.0;
            let frame = cached.as_mut()?.frame_scaled(&pet, false, cell);
            let drawn = |x: usize, y: usize| frame.pixels[y * frame.width + x] >> 24 == 255;
            let columns: Vec<_> = (0..frame.width)
                .filter(|&x| (0..frame.height).any(|y| drawn(x, y)))
                .collect();
            let rows: Vec<_> = (0..frame.height)
                .filter(|&y| (0..frame.width).any(|x| drawn(x, y)))
                .collect();
            let (left, right) = (*columns.first()?, *columns.last()?);
            let (top, bottom) = (*rows.first()?, *rows.last()?);
            let mut pixels = Vec::new();
            for y in top..=bottom {
                for x in left..=right {
                    pixels.push(if drawn(x, y) {
                        frame.pixels[y * frame.width + x]
                    } else {
                        BACKGROUND
                    });
                }
            }
            Some(Self {
                width: (right - left + 1) as i32,
                height: (bottom - top + 1) as i32,
                pixels,
            })
        })
    }

    unsafe fn paint(&self, dc: HDC, left: i32, top: i32) {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = self.width;
        info.bmiHeader.biHeight = -self.height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        SetDIBitsToDevice(
            dc,
            left,
            top,
            self.width as u32,
            self.height as u32,
            0,
            0,
            0,
            self.height as u32,
            self.pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        );
    }
}

fn colorref(rgb: u32) -> COLORREF {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

unsafe fn fill(dc: HDC, rect: RECT, rgb: u32) {
    SetBkColor(dc, colorref(rgb));
    ExtTextOutW(dc, 0, 0, ETO_OPAQUE, &rect, null(), 0, null());
}

unsafe fn text(dc: HDC, font: HFONT, rgb: u32, text: &[u16], mut place: RECT, align: u32) {
    let previous = SelectObject(dc, font);
    SetTextColor(dc, colorref(rgb));
    DrawTextW(
        dc,
        text.as_ptr(),
        text.len() as i32,
        &mut place,
        align | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(dc, previous);
}

fn text_width(font: HFONT, text: &[u16]) -> i32 {
    // SAFETY: the screen context is released again; the font is alive.
    unsafe {
        let dc = GetDC(null_mut());
        let previous = SelectObject(dc, font);
        let mut size: SIZE = zeroed();
        GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size);
        SelectObject(dc, previous);
        ReleaseDC(null_mut(), dc);
        size.cx
    }
}

unsafe fn font(height: f64, weight: u32) -> HFONT {
    CreateFontW(
        -(height.round() as i32),
        0,
        0,
        0,
        weight as i32,
        0,
        0,
        0,
        u32::from(DEFAULT_CHARSET),
        u32::from(OUT_DEFAULT_PRECIS),
        u32::from(CLIP_DEFAULT_PRECIS),
        u32::from(CLEARTYPE_QUALITY),
        u32::from(DEFAULT_PITCH),
        wide("Segoe UI").as_ptr(),
    )
}

/// Owns a menu tree until it is attached to its parent (or explicitly destroyed).
/// DestroyMenu recursively frees any submenus already attached to the root.
struct MenuGuard(HMENU);
impl MenuGuard {
    unsafe fn popup() -> Option<Self> {
        let menu = CreatePopupMenu();
        (!menu.is_null()).then_some(Self(menu))
    }
    fn into_raw(self) -> HMENU {
        let menu = self.0;
        std::mem::forget(self);
        menu
    }
}
impl Drop for MenuGuard {
    fn drop(&mut self) {
        // SAFETY: the guard is the only owner.
        unsafe {
            DestroyMenu(self.0);
        }
    }
}

/// Turn the menu model into a native popup menu. Without a skin Windows paints it.
unsafe fn build(items: &[Item], mut skin: Option<&mut Skin>) -> Option<MenuGuard> {
    let menu = MenuGuard::popup()?;
    for (position, item) in items.iter().enumerate() {
        let label = wide(&spoken(item));
        let (kind, id, child) = match item {
            Item::Command {
                id, on, enabled, ..
            } => {
                let checked = if *on { MF_CHECKED } else { 0 };
                let gray = if *enabled { 0 } else { MF_GRAYED };
                (checked | gray, usize::from(*id), None)
            }
            Item::Header { .. } => (MF_DISABLED, 0, None),
            Item::Submenu { items, .. } => {
                let child = build(items, skin.as_deref_mut())?;
                (MF_POPUP, child.0 as usize, Some(child))
            }
            Item::Separator => (MF_SEPARATOR, 0, None),
        };
        if AppendMenuW(menu.0, MF_STRING | kind, id, label.as_ptr()) == 0 {
            return None;
        }
        if let Some(child) = child {
            child.into_raw(); // ownership moved to the parent
        }
        if let Some(skin) = skin.as_deref_mut() {
            let face = Face::new(item);
            let mut info: MENUITEMINFOW = zeroed();
            info.cbSize = size_of::<MENUITEMINFOW>() as u32;
            info.fMask = MIIM_FTYPE | MIIM_DATA;
            info.fType = MFT_OWNERDRAW;
            if *item == Item::Separator {
                info.fType |= MFT_SEPARATOR;
            }
            info.dwItemData = &*face as *const Face as usize;
            skin.faces.push(face);
            if SetMenuItemInfoW(menu.0, position as u32, 1, &info) == 0 {
                return None;
            }
        }
    }
    if let Some(skin) = skin {
        let mut info: MENUINFO = zeroed();
        info.cbSize = size_of::<MENUINFO>() as u32;
        info.fMask = MIM_BACKGROUND | MIM_STYLE;
        // No column for check marks: ours stand at the right end.
        info.dwStyle = MNS_NOCHECK;
        info.hbrBack = skin.background;
        SetMenuInfo(menu.0, &info);
    }
    Some(menu)
}

thread_local! {
    /// The look of the menu that is open right now. One at a time: Windows
    /// refuses a second one as well.
    static OPEN: RefCell<Option<Skin>> = const { RefCell::new(None) };
}

struct OpenGuard;
impl Drop for OpenGuard {
    fn drop(&mut self) {
        OPEN.with_borrow_mut(|open| *open = None);
    }
}

/// Show the menu at the pointer and wait for the choice. `portrait` is the
/// color of the pet in the header.
pub(crate) fn track(hwnd: HWND, items: &[Item], portrait: Option<u32>) -> Option<u16> {
    if OPEN.with_borrow(Option::is_some) {
        return None;
    }
    // SAFETY: the window is the caller's and alive. The skin outlives the menu:
    // locals are dropped in reverse order.
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let _open = OpenGuard;
        let mut skin = (!high_contrast()).then(|| {
            let scale = scale_at(p);
            Skin::new(
                scale,
                portrait.and_then(|color| Picture::portrait(color, scale)),
            )
        });
        let menu = build(items, skin.as_mut())?;
        OPEN.with_borrow_mut(|open| *open = skin);
        SetForegroundWindow(hwnd);
        let chosen = TrackPopupMenu(
            menu.0,
            TPM_RIGHTBUTTON | TPM_RETURNCMD,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        // Required for notification-area menus so Explorer dismisses the menu
        // after TrackPopupMenu returns.
        PostMessageW(hwnd, WM_NULL, 0, 0);
        (chosen != 0).then_some(chosen as u16)
    }
}

fn scale_at(p: POINT) -> f64 {
    let (mut x, mut y) = (96, 96);
    // SAFETY: both outputs are live; on an error they keep 96.
    unsafe {
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    }
    f64::from(x.max(96)) / 96.0
}

fn high_contrast() -> bool {
    #[repr(C)]
    struct HighContrast {
        size: u32,
        flags: u32,
        scheme: *mut u16,
    }
    const HCF_HIGHCONTRASTON: u32 = 1;
    let mut info = HighContrast {
        size: size_of::<HighContrast>() as u32,
        flags: 0,
        scheme: null_mut(),
    };
    // SAFETY: the structure has the layout and size of HIGHCONTRASTW.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            info.size,
            (&mut info as *mut HighContrast).cast(),
            0,
        ) != 0
            && info.flags & HCF_HIGHCONTRASTON != 0
    }
}

/// The messages of an own-drawn menu, for the window procedure of its owner.
///
/// # Safety
/// The arguments must be those of a message Windows sent.
pub(crate) unsafe fn message(msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if !matches!(msg, WM_MEASUREITEM | WM_DRAWITEM | WM_MENUCHAR) {
        return None;
    }
    OPEN.with_borrow(|open| {
        let skin = open.as_ref()?;
        // Item data comes back from Windows; only ours is followed.
        let face = |data: usize| {
            skin.faces
                .iter()
                .find(|face| &***face as *const Face as usize == data)
        };
        match msg {
            WM_MEASUREITEM => {
                let item = &mut *(lparam as *mut MEASUREITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return None;
                }
                let (width, height) = skin.size(face(item.itemData)?);
                item.itemWidth = width as u32;
                item.itemHeight = height as u32;
                Some(1)
            }
            WM_DRAWITEM => {
                let item = &*(lparam as *const DRAWITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return None;
                }
                let selected = item.itemState & ODS_SELECTED != 0;
                skin.paint(item.hDC, item.rcItem, face(item.itemData)?, selected);
                Some(1)
            }
            _ => {
                let menu = lparam as HMENU;
                let label = |position: i32| {
                    let mut info: MENUITEMINFOW = zeroed();
                    info.cbSize = size_of::<MENUITEMINFOW>() as u32;
                    info.fMask = MIIM_DATA | MIIM_STATE;
                    if GetMenuItemInfoW(menu, position as u32, 1, &mut info) == 0 {
                        return None;
                    }
                    let first = match &**face(info.dwItemData)? {
                        Face {
                            kind: Kind::Command { enabled: true, .. } | Kind::Submenu,
                            label,
                            ..
                        } => *label.first()?,
                        _ => return None,
                    };
                    Some((lower(first), info.fState & MFS_HILITE != 0))
                };
                let labels: Vec<_> = (0..GetMenuItemCount(menu)).map(label).collect();
                Some(chosen_by_key(lower(wparam as u16), &labels))
            }
        }
    })
}

/// The answer to WM_MENUCHAR: open the only item that starts with the letter,
/// or walk through several of them.
fn chosen_by_key(key: u16, labels: &[Option<(u16, bool)>]) -> LRESULT {
    let matching: Vec<_> = (0..labels.len())
        .filter(|&i| labels[i].is_some_and(|(first, _)| first == key))
        .collect();
    let lit = labels.iter().position(|l| l.is_some_and(|(_, lit)| lit));
    let answer = |what: u32, position: usize| ((what << 16) | position as u32) as LRESULT;
    match matching[..] {
        [] => 0,
        [only] => answer(MNC_EXECUTE, only),
        [first, ..] => {
            let next = matching
                .iter()
                .find(|&&i| lit.is_some_and(|lit| i > lit))
                .unwrap_or(&first);
            answer(MNC_SELECT, *next)
        }
    }
}

fn lower(unit: u16) -> u16 {
    // SAFETY: with a zero high word the argument is a character, not a pointer.
    unsafe { CharLowerW(usize::from(unit) as *mut u16) as usize as u16 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{self, Language};
    use crate::menu::{command, pet_items, tray_items, MenuState};

    unsafe fn native(menu: HMENU, position: i32) -> (u32, u32, String) {
        let mut label = [0u16; 128];
        let mut info: MENUITEMINFOW = zeroed();
        info.cbSize = size_of::<MENUITEMINFOW>() as u32;
        info.fMask = MIIM_FTYPE | MIIM_STATE | MIIM_STRING;
        info.dwTypeData = label.as_mut_ptr();
        info.cch = label.len() as u32;
        assert_ne!(GetMenuItemInfoW(menu, position as u32, 1, &mut info), 0);
        let text = String::from_utf16_lossy(&label[..info.cch as usize]);
        (info.fType, info.fState, text)
    }

    unsafe fn assert_same(menu: HMENU, items: &[Item], owner_drawn: bool) {
        assert_eq!(GetMenuItemCount(menu), items.len() as i32);
        for (position, item) in (0..).zip(items) {
            let (kind, state, label) = native(menu, position);
            assert_eq!(kind & MFT_OWNERDRAW != 0, owner_drawn, "{item:?}");
            assert_eq!(kind & MFT_SEPARATOR != 0, *item == Item::Separator);
            if *item != Item::Separator {
                assert_eq!(label, spoken(item));
            }
            match item {
                Item::Command {
                    id, on, enabled, ..
                } => {
                    assert_eq!(GetMenuItemID(menu, position), u32::from(*id));
                    assert_eq!(state & MFS_CHECKED != 0, *on, "{item:?}");
                    assert_eq!(state & MFS_DISABLED == 0, *enabled, "{item:?}");
                }
                Item::Header { .. } => assert_ne!(state & MFS_DISABLED, 0),
                Item::Submenu { items, .. } => {
                    assert_same(GetSubMenu(menu, position), items, owner_drawn);
                }
                Item::Separator => {}
            }
        }
    }

    #[test]
    fn native_menu_follows_the_model_with_and_without_our_painting() {
        for language in [Language::English, Language::Russian] {
            language::set(language);
            let state = MenuState {
                chase: true,
                pets: 1,
                resting: Some("until 14:30".into()),
                ..MenuState::default()
            };
            for items in [pet_items(&state), tray_items(&state)] {
                // SAFETY: the skin outlives the menu.
                unsafe {
                    let plain = build(&items, None).expect("Windows should build the menu");
                    assert_same(plain.0, &items, false);
                    let mut skin = Skin::new(1.5, None);
                    let drawn = build(&items, Some(&mut skin)).unwrap();
                    assert_same(drawn.0, &items, true);
                }
            }
        }
        language::set(Language::English);
    }

    #[test]
    fn own_drawn_items_tell_screen_readers_their_text() {
        let face = Face::new(&Item::Header {
            title: "Рыжик".into(),
            note: "Доволен".into(),
        });
        assert_eq!(
            &face.accessible as *const _ as usize,
            &*face as *const _ as usize
        );
        assert_eq!(face.accessible.signature, ACCESSIBLE_SIGNATURE);
        // SAFETY: the text lives in the same box.
        let text = unsafe {
            std::slice::from_raw_parts(face.accessible.text, face.accessible.length as usize + 1)
        };
        assert_eq!(text.last(), Some(&0));
        assert_eq!(
            String::from_utf16_lossy(&text[..text.len() - 1]),
            "Рыжик · Доволен"
        );
    }

    #[test]
    fn a_letter_opens_the_only_match_and_walks_through_several() {
        let label = |text: &str, lit| Some((lower(text.encode_utf16().next().unwrap()), lit));
        let key = |c: &str| lower(c.encode_utf16().next().unwrap());
        let labels = [
            None,
            label("Погладить", false),
            label("Показать сценку", true),
            label("Чем заняться", false),
            label("Поиграть вместе", false),
        ];
        let answer = |what: u32, position: u32| ((what << 16) | position) as LRESULT;
        assert_eq!(chosen_by_key(key("Ч"), &labels), answer(MNC_EXECUTE, 3));
        assert_eq!(chosen_by_key(key("п"), &labels), answer(MNC_SELECT, 4));
        assert_eq!(chosen_by_key(key("z"), &labels), 0);
        let last = [label("Pet", false), label("Play", true)];
        assert_eq!(chosen_by_key(key("P"), &last), answer(MNC_SELECT, 0));
    }

    #[test]
    fn items_have_room_for_their_text_at_every_scale() {
        for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let skin = Skin::new(scale, Picture::portrait(0x63B69A, scale));
            let picture = skin.portrait.as_ref().expect("the pet can be drawn");
            assert!(picture.height <= skin.px(HEADER) && picture.width <= skin.px(60));
            assert!(picture.pixels.contains(&0xFF63B69A), "its own color");
            for item in pet_items(&MenuState::default()) {
                let face = Face::new(&item);
                let (width, height) = skin.size(&face);
                let text = text_width(skin.font, &face.label);
                assert!(width >= skin.text_left(&face) + text, "{item:?}");
                assert!(height > 0 && width >= skin.px(NARROWEST));
            }
        }
    }

    #[test]
    fn messages_without_an_open_menu_go_to_windows() {
        // SAFETY: nothing is read from the arguments while no menu is open.
        unsafe {
            for msg in [WM_MEASUREITEM, WM_DRAWITEM, WM_MENUCHAR, WM_PAINT] {
                assert_eq!(message(msg, 0, 0), None);
            }
        }
        assert!(command::SCENES.contains(&100));
    }
}
