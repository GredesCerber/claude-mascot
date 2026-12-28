//! Native animation-card gallery. It is as high as all its cards and scrolls with
//! the page around it. Previews never update the pets' simulation: only the
//! cards in view render, on the 12Hz pose clock.
use crate::{
    activities::{self, CATALOG},
    engine::{Pet, Skin, State},
    render::{Renderer, HEIGHT, WIDTH},
    Vec2,
};
use std::{
    cell::RefCell,
    ffi::c_void,
    mem::size_of,
    ptr::{null, null_mut},
    sync::OnceLock,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{GetFocus, SetFocus},
        WindowsAndMessaging::*,
    },
};
const CLASS: &[u16] = &[
    67, 108, 97, 117, 100, 101, 65, 110, 105, 109, 97, 116, 105, 111, 110, 71, 97, 108, 108, 101,
    114, 121, 0,
];
const TIMER: usize = 1;
pub(crate) const CHANGED: u32 = 0x400;
const BG: u32 = 0x252220;
const CARD: u32 = 0x302B27;
const LIT_CARD: u32 = 0x3A322D;
const TEXT: u32 = 0xF3EDE2;
const MUTED: u32 = 0xB8AFA4;
const ACCENT: u32 = 0xD97757;
/// The part of a scene that a card shows: left, top, width, height. Only far
/// sparks and notes fall outside.
const PICTURE: [usize; 4] = [25, 40, 230, 182];
const CARD_W: f64 = 158.0;
const CARD_H: f64 = 154.0;
const PICTURE_H: f64 = 122.0;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn rgb(c: u32) -> u32 {
    ((c >> 16) & 255) | (c & 0xFF00) | ((c & 255) << 16)
}
#[derive(Clone, Copy, Debug)]
struct Layout {
    columns: usize,
    card_w: i32,
    card_h: i32,
    gap: i32,
}
impl Layout {
    fn new(width: i32, dpi: f64) -> Self {
        let gap = (10.0 * dpi).round() as i32;
        let narrowest = (CARD_W * dpi).round() as i32;
        let columns = ((width + gap) / (narrowest + gap)).max(1);
        Self {
            columns: columns as usize,
            card_w: ((width - gap * (columns - 1)) / columns).max(1),
            card_h: (CARD_H * dpi).round() as i32,
            gap,
        }
    }
    /// Where a card is, from the top of the gallery.
    fn bounds(self, row: usize) -> RECT {
        let x = (row % self.columns) as i32 * (self.card_w + self.gap);
        let y = (row / self.columns) as i32 * (self.card_h + self.gap);
        RECT {
            left: x,
            top: y,
            right: x + self.card_w,
            bottom: y + self.card_h,
        }
    }
    fn total(self, count: usize) -> i32 {
        // One row stays for the words that nothing was found.
        count.div_ceil(self.columns).max(1) as i32 * (self.card_h + self.gap) - self.gap
    }
    fn hit(self, x: i32, y: i32, count: usize) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }
        let column = x / (self.card_w + self.gap);
        let row = y / (self.card_h + self.gap);
        if column as usize >= self.columns
            || x % (self.card_w + self.gap) >= self.card_w
            || y % (self.card_h + self.gap) >= self.card_h
        {
            return None;
        }
        let index = row as usize * self.columns + column as usize;
        (index < count).then_some(index)
    }
    fn visible(self, count: usize, top: i32, height: i32) -> std::ops::Range<usize> {
        // Without the row that only its gap reaches into the view, and the one
        // that begins where the view ends.
        let pitch = self.card_h + self.gap;
        let first = ((top + self.gap) / pitch).max(0) as usize * self.columns;
        let end = ((top + height + pitch - 1) / pitch).max(0) as usize * self.columns;
        first.min(count)..end.min(count)
    }
}
#[derive(Default)]
struct Buffer {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    w: i32,
    h: i32,
}
impl Buffer {
    unsafe fn resize(&mut self, dc: HDC, w: i32, h: i32) -> bool {
        if self.w == w && self.h == h && !self.dc.is_null() {
            return true;
        }
        self.release();
        if w <= 0 || h <= 0 {
            return false;
        }
        self.dc = CreateCompatibleDC(dc);
        if self.dc.is_null() {
            return false;
        }
        self.bitmap = CreateCompatibleBitmap(dc, w, h);
        if self.bitmap.is_null() {
            self.release();
            return false;
        }
        self.old = SelectObject(self.dc, self.bitmap as HGDIOBJ);
        self.w = w;
        self.h = h;
        true
    }
    unsafe fn release(&mut self) {
        if !self.dc.is_null() {
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
            }
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap as HGDIOBJ);
            }
            DeleteDC(self.dc);
        }
        self.dc = null_mut();
        self.bitmap = null_mut();
        self.old = null_mut();
        self.w = 0;
        self.h = 0;
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            self.release();
        }
    }
}
struct GalleryState {
    hwnd: HWND,
    parent: HWND,
    id: i32,
    dpi: f64,
    font: HFONT,
    renderer: Renderer,
    pets: Vec<Pet>,
    items: Vec<usize>,
    selected: Option<usize>,
    width: i32,
    /// The part in view: its top and its height.
    view: (i32, i32),
    pet_id: u64,
    color: u32,
    start: Instant,
    selected_at: Instant,
    runs: Vec<usize>,
    active: bool,
    buffer: Buffer,
    pixels: Vec<u32>,
}
pub(crate) struct AnimationGallery {
    hwnd: HWND,
    state: Box<RefCell<GalleryState>>,
}
impl AnimationGallery {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        parent: HWND,
        id: i32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        dpi: f64,
        font: HFONT,
    ) -> Result<Self, String> {
        ensure_class()?;
        let renderer = Renderer::new()?;
        let pets = CATALOG
            .iter()
            .map(|spec| {
                let mut p = Pet::new(1, Skin::Claude, Vec2::default());
                p.state = State::Activity;
                p.activity = Some(spec.id);
                p
            })
            .collect();
        let mut state = Box::new(RefCell::new(GalleryState {
            hwnd: null_mut(),
            parent,
            id,
            dpi,
            font,
            renderer,
            pets,
            items: activities::visible().map(|spec| spec.id.index()).collect(),
            selected: Some(0),
            width: w,
            view: (0, h),
            pet_id: 1,
            color: 0xD97757,
            start: Instant::now(),
            selected_at: Instant::now(),
            runs: Vec::new(),
            active: false,
            buffer: Buffer::default(),
            pixels: Vec::with_capacity(WIDTH * HEIGHT),
        }));
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                CLASS.as_ptr(),
                wide(crate::language::text(
                    "Animation gallery",
                    "Галерея анимаций",
                ))
                .as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP,
                x,
                y,
                w,
                h,
                parent,
                id as usize as HMENU,
                GetModuleHandleW(null()),
                (&mut *state as *mut RefCell<GalleryState>).cast::<c_void>(),
            )
        };
        if hwnd.is_null() {
            return Err(crate::language::text(
                "Could not open the animation gallery",
                "Не удалось открыть галерею анимаций",
            )
            .into());
        }
        state.borrow_mut().hwnd = hwnd;
        unsafe {
            state.borrow().update_accessible_name();
        }
        Ok(Self { hwnd, state })
    }
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
    /// How high the gallery must be to show this many cards.
    pub fn height_for(width: i32, dpi: f64, count: usize) -> i32 {
        Layout::new(width, dpi).total(count)
    }
    /// Which part of the gallery the page around it shows.
    pub fn set_view(&mut self, top: i32, height: i32) {
        let mut state = self.state.borrow_mut();
        if state.view != (top, height) {
            state.view = (top, height);
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
        }
    }
    /// Where the selected card is, from the top of the gallery.
    pub fn selected_bounds(&self) -> Option<RECT> {
        let state = self.state.borrow();
        let row = state
            .items
            .iter()
            .position(|&i| Some(i) == state.selected)?;
        Some(state.layout().bounds(row))
    }
    #[cfg(test)]
    pub fn selected(&self) -> Option<usize> {
        self.state.borrow().selected
    }
    pub fn items(&self) -> Vec<usize> {
        self.state.borrow().items.clone()
    }
    #[cfg(test)]
    pub fn item_count(&self) -> usize {
        self.state.borrow().items.len()
    }
    #[cfg(test)]
    pub fn select(&mut self, id: usize) {
        unsafe {
            self.state.borrow_mut().select(id, true);
        }
    }
    pub fn set_items(&mut self, items: Vec<usize>) {
        let mut state = self.state.borrow_mut();
        state.items = items
            .into_iter()
            .filter(|i| activities::visible().any(|spec| spec.id.index() == *i))
            .collect();
        if !state.selected.is_some_and(|id| state.items.contains(&id)) {
            state.selected = state.items.first().copied();
            state.selected_at = Instant::now();
        }
        unsafe {
            state.update_accessible_name();
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn set_display(&mut self, dpi: f64, font: HFONT) {
        let mut state = self.state.borrow_mut();
        state.font = font;
        state.dpi = dpi;
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn set_pet(&mut self, pet_id: u64, color: u32) {
        let mut state = self.state.borrow_mut();
        if state.pet_id != pet_id || state.color != color {
            state.pet_id = pet_id;
            state.color = color;
            for pet in &mut state.pets {
                pet.id = pet_id;
            }
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
        }
    }
    pub fn set_active(&mut self, active: bool) {
        unsafe {
            self.state.borrow_mut().set_active(active);
        }
    }
    pub fn take_runs(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.state.borrow_mut().runs)
    }
}
impl Drop for AnimationGallery {
    fn drop(&mut self) {
        unsafe {
            if IsWindow(self.hwnd) != 0 {
                DestroyWindow(self.hwnd);
            }
        }
    }
}
impl GalleryState {
    fn layout(&self) -> Layout {
        Layout::new(self.width, self.dpi)
    }
    unsafe fn set_active(&mut self, active: bool) {
        self.active = active;
        if active {
            SetTimer(self.hwnd, TIMER, 83, None);
            InvalidateRect(self.hwnd, null(), 0);
        } else {
            KillTimer(self.hwnd, TIMER);
        }
    }
    unsafe fn select(&mut self, id: usize, reset: bool) {
        if !self.items.contains(&id) {
            return;
        }
        self.selected = Some(id);
        if reset {
            self.selected_at = Instant::now();
        }
        self.update_accessible_name();
        InvalidateRect(self.hwnd, null(), 0);
        PostMessageW(
            self.parent,
            WM_COMMAND,
            self.id as usize | ((CHANGED as usize) << 16),
            self.hwnd as LPARAM,
        );
    }
    unsafe fn update_accessible_name(&self) {
        let name = self.selected.map_or_else(
            || {
                crate::language::text(
                    "Animation gallery: no matches",
                    "Галерея анимаций: ничего не найдено",
                )
                .to_owned()
            },
            |id| {
                let spec = &CATALOG[id];
                crate::localized_format!(
                    "{} · {} · {:.1} s",
                    "{} · {} · {:.1} с",
                    spec.title(),
                    spec.group.label(),
                    spec.duration
                )
            },
        );
        SetWindowTextW(self.hwnd, wide(&name).as_ptr());
    }
    unsafe fn restart_selected(&mut self) -> Option<usize> {
        let id = self.selected?;
        self.select(id, true);
        Some(id)
    }
    unsafe fn play_selected(&mut self) {
        if let Some(id) = self.restart_selected() {
            self.runs.push(id);
        }
    }
    unsafe fn key(&mut self, key: u32) {
        if key == 0x0D || key == 0x20 {
            self.play_selected();
            return;
        }
        let Some(row) = self
            .selected
            .and_then(|id| self.items.iter().position(|i| *i == id))
        else {
            return;
        };
        let cols = self.layout().columns;
        let page =
            (self.view.1 / (self.layout().card_h + self.layout().gap)).max(1) as usize * cols;
        let next = match key {
            0x25 => row.saturating_sub(1),
            0x27 => row + 1,
            0x26 => row.checked_sub(cols).unwrap_or(row),
            0x28 => {
                if row + cols < self.items.len() {
                    row + cols
                } else {
                    row
                }
            }
            0x24 => 0,
            0x23 => self.items.len() - 1,
            0x21 => row.saturating_sub(page),
            0x22 => row + page,
            _ => return,
        };
        let id = self.items[next.min(self.items.len() - 1)];
        self.select(id, true);
    }
    unsafe fn paint(&mut self, dc: HDC) {
        let (view_top, view_height) = self.view;
        if !self.buffer.resize(dc, self.width, view_height) {
            return;
        }
        let target = self.buffer.dc;
        fill(
            target,
            RECT {
                left: 0,
                top: 0,
                right: self.width,
                bottom: view_height,
            },
            BG,
        );
        let previous_font = SelectObject(target, self.font as HGDIOBJ);
        SetBkMode(target, TRANSPARENT as i32);
        let layout = self.layout();
        if self.items.is_empty() {
            text(
                target,
                crate::language::text(
                    "Nothing found. Try another word.",
                    "Ничего не нашлось. Попробуй другое слово.",
                ),
                RECT {
                    left: 16,
                    top: 24,
                    right: self.width - 16,
                    bottom: 100,
                },
                MUTED,
                DT_CENTER | DT_WORDBREAK,
            );
        }
        let elapsed = self.start.elapsed().as_secs_f64();
        for row in layout.visible(self.items.len(), view_top, view_height) {
            let id = self.items[row];
            let spec = &CATALOG[id];
            let mut rect = layout.bounds(row);
            rect.top -= view_top;
            rect.bottom -= view_top;
            let focused = self.selected == Some(id) && GetFocus() == self.hwnd;
            let card = if focused { LIT_CARD } else { CARD };
            fill(target, rect, card);
            let phase = if self.selected == Some(id) {
                self.selected_at.elapsed().as_secs_f64()
            } else {
                elapsed + id as f64 * 0.37
            };
            let phase = phase % (spec.duration + 0.65);
            let pet = &mut self.pets[id];
            pet.body_color = self.color;
            pet.time = phase;
            pet.state = if phase < spec.duration {
                State::Activity
            } else {
                State::Idle
            };
            pet.activity = (pet.state == State::Activity).then_some(spec.id);
            pet.state_time = if pet.activity.is_some() {
                phase
            } else {
                phase - spec.duration
            };
            let frame = self.renderer.frame(pet, false);
            self.pixels.clear();
            let [left, top, width, height] = PICTURE;
            let rows = frame.pixels.chunks(WIDTH).skip(top).take(height);
            for &pixel in rows.flat_map(|row| &row[left..left + width]) {
                let a = pixel >> 24;
                let inv = 255 - a;
                let r = ((pixel >> 16) & 255) + ((card >> 16) & 255) * inv / 255;
                let g = ((pixel >> 8) & 255) + ((card >> 8) & 255) * inv / 255;
                let b = (pixel & 255) + (card & 255) * inv / 255;
                self.pixels.push(0xFF000000 | (r << 16) | (g << 8) | b);
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width as i32;
            info.bmiHeader.biHeight = -(height as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let pad = (10.0 * self.dpi).round() as i32;
            let picture_h = (PICTURE_H * self.dpi).round() as i32;
            let picture_w = picture_h * width as i32 / height as i32;
            SetStretchBltMode(target, COLORONCOLOR);
            StretchDIBits(
                target,
                rect.left + (layout.card_w - picture_w) / 2,
                rect.top + (2.0 * self.dpi) as i32,
                picture_w,
                picture_h,
                0,
                0,
                width as i32,
                height as i32,
                self.pixels.as_ptr().cast::<c_void>(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            text(
                target,
                spec.title(),
                RECT {
                    left: rect.left + pad,
                    top: rect.top + picture_h,
                    right: rect.right - pad,
                    bottom: rect.bottom,
                },
                TEXT,
                DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            if focused {
                let border = CreateSolidBrush(rgb(ACCENT));
                for inset in 0..(2.0 * self.dpi).round() as i32 {
                    let mut frame = rect;
                    InflateRect(&mut frame, -inset, -inset);
                    FrameRect(target, &frame, border);
                }
                DeleteObject(border as HGDIOBJ);
            }
        }
        SelectObject(target, previous_font);
        BitBlt(
            dc,
            0,
            view_top,
            self.width,
            view_height,
            target,
            0,
            0,
            SRCCOPY,
        );
    }
}
unsafe fn fill(dc: HDC, rect: RECT, color: u32) {
    let brush = CreateSolidBrush(rgb(color));
    FillRect(dc, &rect, brush);
    DeleteObject(brush as HGDIOBJ);
}
unsafe fn text(dc: HDC, value: &str, mut rect: RECT, color: u32, flags: u32) {
    let value = wide(value);
    SetTextColor(dc, rgb(color));
    DrawTextW(dc, value.as_ptr(), -1, &mut rect, flags);
}
fn ensure_class() -> Result<(), String> {
    static RESULT: OnceLock<Result<(), String>> = OnceLock::new();
    RESULT
        .get_or_init(|| unsafe {
            let class = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: GetModuleHandleW(null()),
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: CLASS.as_ptr(),
            };
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(crate::language::text(
                    "Could not register the gallery",
                    "Не удалось зарегистрировать галерею",
                )
                .into());
            }
            Ok(())
        })
        .clone()
}
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut RefCell<GalleryState>;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    // Win32 can re-enter while focus or non-client scrollbar geometry changes.
    // Keep those nested callbacks from aliasing the outer mutable state borrow.
    let Ok(mut s) = (*ptr).try_borrow_mut() else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    };
    s.hwnd = hwnd;
    match msg {
        WM_SIZE => {
            s.width = (lparam as u32 & 65535) as i32;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_SHOWWINDOW => {
            let parent_visible = IsWindowVisible(s.parent) != 0;
            s.set_active(wparam != 0 && parent_visible);
            0
        }
        WM_TIMER => {
            if s.active && IsWindowVisible(hwnd) != 0 {
                InvalidateRect(hwnd, null(), 0);
            } else {
                s.set_active(false);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            s.paint(dc);
            EndPaint(hwnd, &ps);
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            SetFocus(hwnd);
            let x = (lparam as u32 & 65535) as i16 as i32;
            let y = (lparam as u32 >> 16) as i16 as i32;
            // One click plays. The second one of a double click asks for nothing new.
            if let (WM_LBUTTONDOWN, Some(row)) = (msg, s.layout().hit(x, y, s.items.len())) {
                s.selected = Some(s.items[row]);
                s.play_selected();
            }
            0
        }
        WM_CHAR if wparam == 0x0D || wparam == 0x20 => 0,
        WM_KEYDOWN => {
            let repeated = lparam & (1 << 30) != 0;
            let activates = wparam == 0x0D || wparam == 0x20;
            if !activates || !repeated {
                s.key(wparam as u32);
            }
            0
        }
        WM_GETDLGCODE => {
            let key = if lparam != 0 {
                (*(lparam as *const MSG)).wParam as u32
            } else {
                0
            };
            if matches!(key, 0x0D | 0x20 | 0x21..=0x24) {
                DLGC_WANTMESSAGE as LRESULT
            } else {
                DLGC_WANTARROWS as LRESULT
            }
        }
        WM_SETFOCUS | WM_KILLFOCUS => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_DESTROY => {
            s.set_active(false);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => {
            // Windows sends WM_SIZE from in here.
            drop(s);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Catalog indices of the cards, first to last.
    fn cards() -> Vec<usize> {
        activities::visible().map(|spec| spec.id.index()).collect()
    }
    #[test]
    fn merged_scenes_have_no_card() {
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            assert_eq!(gallery.item_count(), cards().len());
            gallery.set_items((0..CATALOG.len() + 1).collect());
            assert_eq!(gallery.state.borrow().items, cards());
            // The arrow keys step over them.
            for (key, order) in [
                (0x27, cards()),
                (0x25, cards().into_iter().rev().collect::<Vec<_>>()),
            ] {
                for id in order {
                    assert_eq!(gallery.selected(), Some(id));
                    gallery.state.borrow_mut().key(key);
                }
            }
            gallery.set_items(vec![4]);
            assert_eq!(gallery.selected(), None);
            drop(gallery);
            DestroyWindow(parent);
        }
    }
    unsafe fn hidden_gallery() -> (HWND, AnimationGallery) {
        let parent = CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            wide("test").as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            600,
            400,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!parent.is_null());
        let gallery = AnimationGallery::new(parent, 1, 0, 0, 300, 250, 1.0, null_mut()).unwrap();
        (parent, gallery)
    }

    #[test]
    fn filtered_card_paints_neutral_pause_then_replays_in_the_offscreen_gallery() {
        use std::time::Duration;
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            let hwnd = gallery.hwnd();
            assert_eq!(IsWindowVisible(hwnd), 0);
            let id = CATALOG
                .iter()
                .position(|s| s.slug == "artboard-24cla3")
                .unwrap();
            gallery.set_items(vec![id]); // Green shield is now at row zero.
            gallery.set_pet(7, 0x609BD5);
            for dpi in [1.0, 1.5, 2.0, 3.0] {
                let (w, h) = ((300.0 * dpi) as i32, (250.0 * dpi) as i32);
                MoveWindow(hwnd, 0, 0, w, h, 0);
                gallery.set_display(dpi, null_mut());
                gallery.set_view(0, h);
                let mut output = Buffer::default();
                let source = GetDC(hwnd);
                assert!(!source.is_null());
                let created = output.resize(source, w, h);
                ReleaseDC(hwnd, source);
                assert!(created);

                // Sample only the picture inside the final BitBlt, never the title or focus ring.
                let mut s = gallery.state.borrow_mut();
                let card = s.layout().bounds(0);
                let sample = || {
                    let mut colors = Vec::new();
                    for y in (4..122).step_by(4) {
                        for x in (-72..72).step_by(4) {
                            let px = (card.left + card.right) / 2 + (x as f64 * dpi) as i32;
                            let py = card.top + (y as f64 * dpi) as i32;
                            let color = GetPixel(output.dc, px, py);
                            assert_ne!(color, u32::MAX);
                            colors.push(color);
                        }
                    }
                    assert!(
                        colors.iter().any(|c| *c != colors[0]),
                        "blank preview at {dpi}x"
                    );
                    colors
                };

                s.selected_at =
                    Instant::now() - Duration::from_secs_f64(CATALOG[id].duration + 0.01);
                s.paint(output.dc);
                assert_eq!(s.pets[id].state, State::Idle);
                assert_eq!(s.pets[id].activity, None);
                let neutral = sample();

                let pause_start = s.selected_at;
                assert_eq!(s.restart_selected(), Some(id));
                assert!(s.selected_at > pause_start);
                // The first frame can intentionally match idle. Advance the clock, not the thread.
                s.selected_at -= Duration::from_secs_f64(CATALOG[id].duration * 0.5);
                s.paint(output.dc);
                assert_eq!(s.pets[id].state, State::Activity);
                assert_eq!(s.pets[id].activity, Some(CATALOG[id].id));
                assert_eq!(s.pets[id].id, 7);
                assert_eq!(s.pets[id].body_color, 0x609BD5);
                assert!(sample() != neutral, "stale preview at {dpi}x");
                assert!(s.runs.is_empty());
            }
            drop(gallery);
            DestroyWindow(parent);
        }
    }

    #[test]
    fn a_click_plays_the_filtered_card_once_wherever_the_page_stands() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            let hwnd = gallery.hwnd();
            EnableWindow(hwnd, 0); // Send window messages without transferring input focus.
            let items: Vec<_> = cards().into_iter().rev().collect();
            gallery.set_items(items.clone());
            gallery.set_display(1.5, null_mut());
            let height = AnimationGallery::height_for(900, 1.5, items.len());
            MoveWindow(hwnd, 0, 0, 900, height, 0);
            gallery.set_view(700, 400);
            assert_eq!(gallery.state.borrow().layout().columns, 3);
            let row = 17;
            gallery.select(items[row]);
            let card = gallery.selected_bounds().unwrap();
            assert!(card.bottom <= height && card.top >= 700, "{}", card.top);
            gallery.select(items[0]);

            let click = |msg, x: i32, y: i32| {
                let position = ((y as u32) << 16) | (x as u32 & 0xffff);
                SendMessageW(
                    hwnd,
                    msg,
                    usize::from(msg != WM_LBUTTONUP),
                    position as LPARAM,
                );
            };
            let (x, y) = ((card.left + card.right) / 2, (card.top + card.bottom) / 2);
            // A double click sends these three.
            click(WM_LBUTTONDOWN, x, y);
            click(WM_LBUTTONUP, x, y);
            click(WM_LBUTTONDBLCLK, x, y);
            // A filter change before the receiver consumes the event cannot reinterpret its ID.
            gallery.set_items(vec![items[0]]);
            assert_eq!(gallery.take_runs(), vec![items[row]]);
            assert!(gallery.take_runs().is_empty());

            // Between the cards nothing is played.
            click(WM_LBUTTONDOWN, card.right + 2, 60);
            assert!(gallery.take_runs().is_empty());
            drop(gallery);
            DestroyWindow(parent);
        }
    }

    #[test]
    fn filtering_keeps_selection_visible_and_updates_its_name() {
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            let selected_since = gallery.state.borrow().selected_at;
            let colors = 0xD97757;
            for id in [4, 2] {
                gallery.set_pet(id, colors);
                let state = gallery.state.borrow();
                assert_eq!(state.selected_at, selected_since);
                assert_eq!(state.pets.len(), CATALOG.len());
                assert!(state.pets.iter().all(|pet| pet.id == id));
            }
            for key in 0x21..=0x24 {
                let mut message: MSG = std::mem::zeroed();
                message.wParam = key;
                let code = SendMessageW(
                    gallery.hwnd(),
                    WM_GETDLGCODE,
                    key,
                    &message as *const MSG as LPARAM,
                );
                assert_ne!(code & DLGC_WANTMESSAGE as isize, 0);
            }
            let last = *cards().last().unwrap();
            gallery.select(last);
            gallery.set_items(cards());
            let bottom = gallery.selected_bounds().unwrap().bottom;
            assert_eq!(
                bottom,
                AnimationGallery::height_for(300, 1.0, cards().len())
            );
            let mut name = [0u16; 256];
            let n = GetWindowTextW(gallery.hwnd(), name.as_mut_ptr(), name.len() as i32);
            assert!(String::from_utf16_lossy(&name[..n as usize]).contains(CATALOG[last].title()));
            for key in [0x0D, 0x20] {
                let old = Instant::now() - std::time::Duration::from_secs(2);
                gallery.state.borrow_mut().selected_at = old;
                SendMessageW(gallery.hwnd(), WM_KEYDOWN, key, 0);
                let replay = gallery.state.borrow().selected_at;
                assert!(replay > old);
                SendMessageW(gallery.hwnd(), WM_KEYDOWN, key, 1 << 30);
                assert_eq!(gallery.state.borrow().selected_at, replay);
                assert_eq!(gallery.take_runs(), vec![last]);
            }
            let old = Instant::now() - std::time::Duration::from_secs(2);
            gallery.state.borrow_mut().selected_at = old;
            assert_eq!(gallery.state.borrow_mut().restart_selected(), Some(last));
            assert!(gallery.state.borrow().selected_at > old);
            assert!(gallery.take_runs().is_empty());
            gallery.set_items(Vec::new());
            assert_eq!(gallery.state.borrow_mut().restart_selected(), None);
            assert!(gallery.selected_bounds().is_none());
            assert!(gallery.take_runs().is_empty());
            let n = GetWindowTextW(gallery.hwnd(), name.as_mut_ptr(), name.len() as i32);
            assert!(String::from_utf16_lossy(&name[..n as usize]).contains("no matches"));
            drop(gallery);
            DestroyWindow(parent);
        }
    }
    #[test]
    fn card_hit_testing_respects_gaps() {
        let l = Layout::new(570, 1.0);
        assert_eq!(l.columns, 3);
        assert_eq!(l.hit(20, 20, 78), Some(0));
        assert_eq!(l.hit(l.card_w + 25, 20, 78), Some(1));
        assert_eq!(l.hit(l.card_w + 2, 20, 78), None);
        assert_eq!(l.hit(20, l.card_h + 2, 78), None);
        assert_eq!(l.hit(20, l.card_h + l.gap + 5, 78), Some(3));
        assert_eq!(l.hit(20, l.card_h + l.gap + 5, 3), None);
    }
    #[test]
    fn only_cards_in_view_are_painted() {
        for dpi in [1.0, 1.5, 2.0] {
            let l = Layout::new((700.0 * dpi) as i32, dpi);
            assert_eq!(l.columns, 4);
            let visible = l.visible(78, 1800, (360.0 * dpi) as i32);
            assert!(visible.len() <= 16);
            assert!(visible.end <= 78);
            assert_eq!(l.hit(-1, -1, 78), None);
            // At every place of the page: all the cards that show, no other.
            let height = (338.0 * dpi) as i32;
            for top in 0..l.total(78) {
                let seen = |&n: &usize| {
                    let card = l.bounds(n);
                    card.bottom > top && card.top < top + height
                };
                let wanted: Vec<_> = (0..78).filter(seen).collect();
                let painted: Vec<_> = l.visible(78, top, height).collect();
                assert_eq!(painted, wanted, "{top} at {dpi}");
            }
        }
    }
}
