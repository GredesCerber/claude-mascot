//! Native, virtualized animation-card gallery. Previews never update the pets'
//! simulation: only visible cards render, on the 12Hz pose clock.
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
        Controls::{SetScrollInfo, SetWindowTheme},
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
const BG: u32 = 0x302B27;
const CARD: u32 = 0x252220;
const TEXT: u32 = 0xF3EDE2;
const MUTED: u32 = 0xB8AFA4;
const ACCENT: u32 = 0xD97757;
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
        let gap = (12.0 * dpi).round() as i32;
        let columns = ((width - gap).max(1) / (250.0 * dpi).round() as i32).max(1) as usize;
        let card_w = ((width - gap * (columns as i32 + 1)) / columns as i32).max(1);
        Self {
            columns,
            card_w,
            card_h: (208.0 * dpi).round() as i32,
            gap,
        }
    }
    fn bounds(self, row: usize, scroll: i32) -> RECT {
        let x = self.gap + (row % self.columns) as i32 * (self.card_w + self.gap);
        let y = self.gap + (row / self.columns) as i32 * (self.card_h + self.gap) - scroll;
        RECT {
            left: x,
            top: y,
            right: x + self.card_w,
            bottom: y + self.card_h,
        }
    }
    fn total(self, count: usize) -> i32 {
        count.div_ceil(self.columns) as i32 * (self.card_h + self.gap) + self.gap
    }
    fn hit(self, x: i32, y: i32, scroll: i32, count: usize) -> Option<usize> {
        let x = x - self.gap;
        let y = y + scroll - self.gap;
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
    fn visible(self, count: usize, scroll: i32, height: i32) -> std::ops::Range<usize> {
        let first = (scroll / (self.card_h + self.gap)).max(0) as usize * self.columns;
        let end = ((scroll + height) / (self.card_h + self.gap) + 1).max(0) as usize * self.columns;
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
    scroll: i32,
    width: i32,
    height: i32,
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
            scroll: 0,
            width: w,
            height: h,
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
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL,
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
            SetWindowTheme(hwnd, wide("DarkMode_Explorer").as_ptr(), null());
        }
        Ok(Self { hwnd, state })
    }
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
    pub fn selected(&self) -> Option<usize> {
        self.state.borrow().selected
    }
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
        state.scroll = 0;
        unsafe {
            state.update_scroll();
            state.ensure_selected_visible();
            state.update_accessible_name();
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn set_display(&mut self, dpi: f64, font: HFONT) {
        let mut state = self.state.borrow_mut();
        state.font = font;
        unsafe {
            state.reflow(dpi);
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
    pub fn restart_selected(&mut self) -> Option<usize> {
        unsafe { self.state.borrow_mut().restart_selected() }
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
    unsafe fn reflow(&mut self, dpi: f64) {
        // A pixel offset refers to different cards when the column count changes.
        // Follow a visible selection, but respect scrolling away from it to browse.
        let old = self.layout();
        let selected = self
            .selected
            .and_then(|id| self.items.iter().position(|&item| item == id))
            .filter(|&row| {
                let rect = old.bounds(row, self.scroll);
                rect.bottom > 0 && rect.top < self.height
            });
        let row = selected.unwrap_or_else(|| {
            old.visible(self.items.len(), self.scroll, self.height)
                .start
        });
        let top = old.bounds(row, self.scroll).top;
        let mut offset = (top as f64 * dpi / self.dpi).round() as i32;
        self.dpi = dpi;
        self.update_scroll();
        let layout = self.layout();
        if selected.is_some() {
            offset = offset.clamp(0, (self.height - layout.card_h).max(0));
        }
        let target = layout.bounds(row, 0).top - offset;
        if target != self.scroll {
            self.scroll_to(target);
        } else {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    unsafe fn update_scroll(&mut self) {
        // A native scrollbar can change client width synchronously. Reconcile
        // that geometry here because reentrant callbacks are borrow-guarded.
        for _ in 0..2 {
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(self.hwnd, &mut rect);
            self.width = rect.right;
            self.height = rect.bottom;
            let total = self.layout().total(self.items.len());
            self.scroll = self.scroll.clamp(0, (total - self.height).max(0));
            let info = SCROLLINFO {
                cbSize: size_of::<SCROLLINFO>() as u32,
                fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
                nMin: 0,
                nMax: (total - 1).max(0),
                nPage: self.height.max(1) as u32,
                nPos: self.scroll,
                nTrackPos: 0,
            };
            SetScrollInfo(self.hwnd, SB_VERT, &info, 1);
        }
    }
    unsafe fn scroll_to(&mut self, to: i32) {
        self.scroll = to;
        self.update_scroll();
        InvalidateRect(self.hwnd, null(), 0);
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
    unsafe fn ensure_selected_visible(&mut self) {
        if let Some(row) = self
            .selected
            .and_then(|id| self.items.iter().position(|i| *i == id))
        {
            let rect = self.layout().bounds(row, self.scroll);
            if rect.top < 0 {
                self.scroll_to(self.scroll + rect.top);
            } else if rect.bottom > self.height {
                self.scroll_to(self.scroll + rect.bottom - self.height);
            }
        }
    }
    unsafe fn restart_selected(&mut self) -> Option<usize> {
        let id = self.selected?;
        self.select(id, true);
        self.ensure_selected_visible();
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
            (self.height / (self.layout().card_h + self.layout().gap)).max(1) as usize * cols;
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
        self.ensure_selected_visible();
    }
    unsafe fn paint(&mut self, dc: HDC) {
        if !self.buffer.resize(dc, self.width, self.height) {
            return;
        }
        let target = self.buffer.dc;
        fill(
            target,
            RECT {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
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
                    "No matches. Try a different name.",
                    "Ничего не найдено. Попробуйте другое название.",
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
        for row in layout.visible(self.items.len(), self.scroll, self.height) {
            let id = self.items[row];
            let spec = &CATALOG[id];
            let rect = layout.bounds(row, self.scroll);
            fill(target, rect, CARD);
            let border = CreateSolidBrush(rgb(if self.selected == Some(id) {
                ACCENT
            } else {
                0x514940
            }));
            FrameRect(target, &rect, border);
            DeleteObject(border as HGDIOBJ);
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
            for &pixel in &frame.pixels {
                let a = pixel >> 24;
                let inv = 255 - a;
                let r = ((pixel >> 16) & 255) + ((CARD >> 16) & 255) * inv / 255;
                let g = ((pixel >> 8) & 255) + ((CARD >> 8) & 255) * inv / 255;
                let b = (pixel & 255) + (CARD & 255) * inv / 255;
                self.pixels.push(0xFF000000 | (r << 16) | (g << 8) | b);
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = WIDTH as i32;
            info.bmiHeader.biHeight = -(HEIGHT as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let pad = (12.0 * self.dpi).round() as i32;
            let picture_h = (148.0 * self.dpi).round() as i32;
            SetStretchBltMode(target, COLORONCOLOR);
            let picture_w =
                (picture_h * WIDTH as i32 / HEIGHT as i32).min((layout.card_w - pad * 2).max(1));
            let scaled_height = picture_w * HEIGHT as i32 / WIDTH as i32;
            StretchDIBits(
                target,
                rect.left + (layout.card_w - picture_w) / 2,
                rect.top + pad + (picture_h - scaled_height) / 2,
                picture_w,
                scaled_height,
                0,
                0,
                WIDTH as i32,
                HEIGHT as i32,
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
                    top: rect.top + picture_h + pad,
                    right: rect.right - pad,
                    bottom: rect.top + picture_h + pad + (23.0 * self.dpi) as i32,
                },
                TEXT,
                DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            text(
                target,
                &crate::localized_format!(
                    "{} · {:.1} s",
                    "{} · {:.1} с",
                    spec.group.label(),
                    spec.duration
                ),
                RECT {
                    left: rect.left + pad,
                    top: rect.top + picture_h + pad + (25.0 * self.dpi) as i32,
                    right: rect.right - pad,
                    bottom: rect.bottom - pad / 2,
                },
                MUTED,
                DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            if self.selected == Some(id) && GetFocus() == self.hwnd {
                let focus = RECT {
                    left: rect.left + 3,
                    top: rect.top + 3,
                    right: rect.right - 3,
                    bottom: rect.bottom - 3,
                };
                DrawFocusRect(target, &focus);
            }
        }
        SelectObject(target, previous_font);
        BitBlt(dc, 0, 0, self.width, self.height, target, 0, 0, SRCCOPY);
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
            let dpi = s.dpi;
            s.reflow(dpi);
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
            if let Some(row) = s.layout().hit(x, y, s.scroll, s.items.len()) {
                let id = s.items[row];
                if msg == WM_LBUTTONDBLCLK {
                    s.selected = Some(id);
                    s.play_selected();
                } else {
                    s.select(id, true);
                }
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
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as i16) as i32;
            let next = s.scroll - (delta as f64 * s.dpi * 0.75).round() as i32;
            s.scroll_to(next);
            0
        }
        WM_VSCROLL => {
            let mut info: SCROLLINFO = std::mem::zeroed();
            info.cbSize = size_of::<SCROLLINFO>() as u32;
            info.fMask = SIF_TRACKPOS;
            GetScrollInfo(hwnd, SB_VERT, &mut info);
            let next = match (wparam & 65535) as i32 {
                SB_LINEUP => s.scroll - (36.0 * s.dpi) as i32,
                SB_LINEDOWN => s.scroll + (36.0 * s.dpi) as i32,
                SB_PAGEUP => s.scroll - s.height,
                SB_PAGEDOWN => s.scroll + s.height,
                SB_TOP => 0,
                SB_BOTTOM => s.layout().total(s.items.len()),
                SB_THUMBTRACK | SB_THUMBPOSITION => info.nTrackPos,
                _ => s.scroll,
            };
            s.scroll_to(next);
            0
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
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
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
                let mut output = Buffer::default();
                let source = GetDC(hwnd);
                assert!(!source.is_null());
                let created = output.resize(source, w, h);
                ReleaseDC(hwnd, source);
                assert!(created);

                // Sample only the picture inside the final BitBlt, never the title or focus ring.
                let mut s = gallery.state.borrow_mut();
                let card = s.layout().bounds(0, s.scroll);
                let sample = || {
                    let mut colors = Vec::new();
                    for y in (16..156).step_by(4) {
                        for x in (-80..80).step_by(4) {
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
    fn double_click_queues_the_filtered_tile_after_scrolling_and_reflow() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            let hwnd = gallery.hwnd();
            assert_eq!(IsWindowVisible(hwnd), 0);
            EnableWindow(hwnd, 0); // Send window messages without transferring input focus.
            MoveWindow(hwnd, 0, 0, 900, 420, 0);
            gallery.set_display(1.0, null_mut());
            assert_eq!(gallery.state.borrow().layout().columns, 3);
            let items: Vec<_> = cards().into_iter().rev().collect();
            let row = 16;
            let previous = items[row];
            let intended = items[row + 1];
            assert_ne!(intended, row + 1);
            gallery.select(previous);
            gallery.set_items(items);
            gallery.set_display(1.5, null_mut());

            let (x, y) = {
                let state = gallery.state.borrow();
                assert_eq!(state.layout().columns, 2);
                assert!(state.scroll > 0);
                assert_eq!(state.selected, Some(previous));
                let rect = state.layout().bounds(row + 1, state.scroll);
                let x = (rect.left + rect.right) / 2;
                let y = (rect.top + rect.bottom) / 2;
                assert!(0 < x && x < state.width && 0 < y && y < state.height);
                (x, y)
            };
            let click = |msg, x: i32, y: i32| {
                let position = ((y as u32) << 16) | (x as u32 & 0xffff);
                SendMessageW(
                    hwnd,
                    msg,
                    usize::from(msg != WM_LBUTTONUP),
                    position as LPARAM,
                );
            };
            // Single click only selects. The second down in a double click is WM_LBUTTONDBLCLK.
            click(WM_LBUTTONDOWN, x, y);
            click(WM_LBUTTONUP, x, y);
            assert_eq!(gallery.selected(), Some(intended));
            assert!(gallery.state.borrow().runs.is_empty());
            click(WM_LBUTTONDBLCLK, x, y);
            click(WM_LBUTTONUP, x, y);

            // A filter change before the receiver consumes the event cannot reinterpret its ID.
            gallery.set_items(vec![previous]);
            assert_eq!(gallery.selected(), Some(previous));
            assert_eq!(gallery.take_runs(), vec![intended]);
            assert!(gallery.take_runs().is_empty());

            // A message in the outer gutter must not launch the newly selected card.
            click(WM_LBUTTONDBLCLK, 1, 60);
            assert!(gallery.take_runs().is_empty());
            drop(gallery);
            DestroyWindow(parent);
        }
    }

    #[test]
    fn gallery_reflow_keeps_the_current_card_in_view_without_restarting_it() {
        unsafe {
            let (parent, mut gallery) = hidden_gallery();
            let items: Vec<_> = cards().into_iter().rev().collect();
            let row = 17;
            let id = items[row];
            gallery.select(id);
            gallery.set_items(items);
            let since = gallery.state.borrow().selected_at;
            for (width, dpi) in [(900, 1.0), (900, 1.5), (400, 1.5), (400, 1.0)] {
                MoveWindow(gallery.hwnd(), 0, 0, width, 420, 0);
                gallery.set_display(dpi, null_mut());
                let state = gallery.state.borrow();
                let rect = state.layout().bounds(row, state.scroll);
                assert!(
                    rect.top >= 0 && rect.bottom <= state.height,
                    "at width {width} dpi {dpi}: card {}..{}, viewport {}",
                    rect.top,
                    rect.bottom,
                    state.height
                );
                assert_eq!(state.selected, Some(id));
                assert_eq!(state.selected_at, since);
                assert!(state.runs.is_empty());
            }
            // Browsing away from the selection must not snap back to that selection.
            SendMessageW(gallery.hwnd(), WM_VSCROLL, SB_TOP as usize, 0);
            MoveWindow(gallery.hwnd(), 0, 0, 900, 420, 0);
            assert_eq!(gallery.state.borrow().scroll, 0);
            gallery.state.borrow_mut().scroll_to(500);
            let anchor = {
                let state = gallery.state.borrow();
                let first = state
                    .layout()
                    .visible(state.items.len(), state.scroll, state.height)
                    .start;
                (first, state.layout().bounds(first, state.scroll).top)
            };
            MoveWindow(gallery.hwnd(), 0, 0, 400, 420, 0);
            let state = gallery.state.borrow();
            assert_eq!(state.layout().bounds(anchor.0, state.scroll).top, anchor.1);
            drop(state);
            gallery.set_items(Vec::new());
            MoveWindow(gallery.hwnd(), 0, 0, 900, 420, 0);
            assert_eq!(gallery.state.borrow().scroll, 0);
            assert_eq!(gallery.selected(), None);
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
            let state = gallery.state.borrow();
            let rect = state.layout().bounds(cards().len() - 1, state.scroll);
            assert!(rect.bottom <= state.height);
            drop(state);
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
            assert_eq!(gallery.restart_selected(), Some(last));
            assert!(gallery.state.borrow().selected_at > old);
            assert!(gallery.take_runs().is_empty());
            gallery.set_items(Vec::new());
            assert_eq!(gallery.restart_selected(), None);
            assert!(gallery.take_runs().is_empty());
            let n = GetWindowTextW(gallery.hwnd(), name.as_mut_ptr(), name.len() as i32);
            assert!(String::from_utf16_lossy(&name[..n as usize]).contains("no matches"));
            drop(gallery);
            DestroyWindow(parent);
        }
    }
    #[test]
    fn card_hit_testing_respects_gaps_and_scroll() {
        let l = Layout::new(570, 1.0);
        assert_eq!(l.columns, 2);
        assert_eq!(l.hit(20, 20, 0, 78), Some(0));
        assert_eq!(l.hit(l.card_w + 25, 20, 0, 78), Some(1));
        assert_eq!(l.hit(2, 20, 0, 78), None);
        assert_eq!(l.hit(20, l.card_h + 15, 0, 78), None);
        assert_eq!(l.hit(20, 20, l.card_h + l.gap, 78), Some(2));
    }
    #[test]
    fn rendering_window_is_bounded_even_for_a_large_catalog() {
        for dpi in [1.0, 1.5, 2.0] {
            let l = Layout::new((570.0 * dpi) as i32, dpi);
            let visible = l.visible(78, 1800, (360.0 * dpi) as i32);
            assert!(visible.len() <= 8);
            assert!(visible.end <= 78);
            assert_eq!(l.hit(-1, -1, 0, 78), None);
        }
    }
}
