//! Modeless native preferences window. It owns only controls and a small event
//! queue; the application frame loop remains the sole message pump.
use crate::activities::{self, CATALOG};
use crate::animation_gallery::{AnimationGallery, CHANGED as GALLERY_CHANGED};
use crate::menu::command as cmd;
use crate::settings::Frequencies;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::{
    atomic::{AtomicIsize, Ordering},
    OnceLock,
};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetActiveWindow, GetFocus, GetKeyState, SetFocus, VK_CONTROL, VK_SHIFT, VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

mod commands;
mod controls;
mod gallery;
mod layout;
mod model;
mod pages;
mod sync;
#[cfg(test)]
mod tests;
mod theme;
mod window_proc;

use commands::*;
use controls::*;
use gallery::*;
use layout::*;
pub use model::{PreferencesEvent, PreferencesState};
use pages::*;
use sync::*;
use theme::*;
use window_proc::*;

const CLASS: &[u16] = &[
    67, 108, 97, 117, 100, 101, 77, 97, 115, 99, 111, 116, 80, 114, 101, 102, 115, 0,
];

const ID_NAV_BASE: i32 = 3000;
const FIXED: usize = usize::MAX;
const ACTIONS: usize = 7;
// Stable page IDs keep scroll positions and command routing independent of
// the order users see in the sidebar.
const PAGES: [(usize, (&str, &str)); 8] = [
    (0, ("Appearance", "Внешний вид")),
    (ACTIONS, ("Actions", "Действия")),
    (5, ("Gallery", "Галерея")),
    (1, ("Behavior", "Поведение")),
    (3, ("Friends", "Компания")),
    (2, ("Windows & icons", "Окна и ярлыки")),
    (4, ("System & FPS", "Система и FPS")),
    (6, ("Updates", "Обновления")),
];
const ID_FREQ_BASE: i32 = 2000;
const ID_PRESET_BASE: i32 = 2010;
const ID_RENAME_PET: i32 = 2023;
const ID_NAME_EDIT: i32 = 2024;
const ID_SET_NAME: i32 = 2025;
const ID_SAVE_SET: i32 = 2026;
const ID_LOAD_SET: i32 = 2027;
const ID_SET_COMBO: i32 = 2028;
const ID_DELETE_SET: i32 = 2029;
const ID_ADD_PET: i32 = 2020;
const ID_REMOVE_PET: i32 = 2021;
const ID_RETURN_ALL: i32 = 2022;
const ID_PET: i32 = 100;
const ID_LANGUAGE: i32 = 109;
const ID_FPS: i32 = 101;
const FPS_PRESETS: [u32; 5] = [30, 60, 120, 144, 240];
const ID_SCALE: i32 = 102;
const ID_RESET_SCALE: i32 = 106;
const ID_HIDE_FULLSCREEN: i32 = 107;
const ID_AUTOSTART: i32 = 108;
const ID_INTENSITY: i32 = 103;
const ID_MIN_GAP: i32 = 104;
const ID_MAX_GAP: i32 = 105;
const ID_BUBBLES: i32 = 111;
const ID_REACTIONS: i32 = 112;
const ID_ACTIVITIES: i32 = 113;
const ID_SOCIAL: i32 = 114;
const ID_DESKTOP: i32 = 115;
const ID_UI_PERCHES: i32 = 119;
const ID_PAUSED: i32 = 116;
const ID_AUTO_UPDATES: i32 = 117;
const ID_AUTO_INSTALL: i32 = 118;
const ID_CHOOSE_COLOR: i32 = 120;
const ID_COLOR_BUTTON: i32 = 140;
const ID_RESET_COLOR: i32 = 121;
const ID_DISTINCT_COLORS: i32 = 122;
const ID_QUIET_MODE: i32 = 123;
const ID_ACTIVITY: i32 = 130;
const ID_RUN_ACTIVITY: i32 = 131;
const ID_ACTIVITY_SEARCH: i32 = 132;
const ID_CLEAR_SEARCH: i32 = 133;
const ID_PAUSE_ALL: i32 = 3100;
// A button with this offset runs the menu command of the same number.
const ID_QUICK_BASE: i32 = 140;
const DARK_RGB: u32 = 0x252220;
const PANEL_RGB: u32 = 0x302B27;
const CREAM_RGB: u32 = 0xF3EDE2;
const ACCENT_RGB: u32 = 0xD97757;
static PREFERENCES_HWND: AtomicIsize = AtomicIsize::new(0);
const DEFAULT_CHARSET: u32 = 1;
const OUT_DEFAULT_PRECIS: u32 = 0;
const CLIP_DEFAULT_PRECIS: u32 = 0;
const DEFAULT_QUALITY: u32 = 0;
const DEFAULT_PITCH: u32 = 0;
const FW_NORMAL: i32 = 400;

#[derive(Clone, Copy)]
struct Child {
    logical: [i32; 4],
    logical_bottom: i32,
    page: usize,
    hwnd: HWND,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
struct WindowState {
    page: usize,
    build_page: usize,
    page_heights: [i32; PAGES.len()],
    page_scroll: [i32; PAGES.len()],
    scope_label: HWND,
    activity_items: Vec<usize>,
    activity_status: HWND,
    spacing_status: HWND,
    friends_status: HWND,
    company_status: HWND,
    hwnd: HWND,
    children: Vec<Child>,
    events: Vec<PreferencesEvent>,
    data: PreferencesState,
    font: HFONT,
    bold_font: HFONT,
    dark_brush: HBRUSH,
    panel_brush: HBRUSH,
    accent_brush: HBRUSH,
    section_headers: Vec<HWND>,
    color_brush: HBRUSH,
    small_icon: HICON,
    big_icon: HICON,
    color_value: u32,
    dpi: f64,
    scroll: i32,
    wheel_remainder: i32,
    content_height: i32,
    client_height: i32,
    pet_combo: HWND,
    pet_items: Vec<u64>,
    pet_labels: Vec<String>,
    company_labels: Vec<String>,
    pending_company: Option<String>,
    fps_combo: HWND,
    custom_fps: Option<u32>,
    scale_slider: HWND,
    scale_value: HWND,
    intensity: HWND,
    intensity_value: HWND,
    min_edit: HWND,
    max_edit: HWND,
    activity_gallery: HWND,
    gallery: Option<AnimationGallery>,
    color_swatch: HWND,
    built: bool,
}
impl WindowState {
    fn new() -> Self {
        Self {
            page: 0,
            build_page: FIXED,
            page_heights: [0; PAGES.len()],
            page_scroll: [0; PAGES.len()],
            scope_label: null_mut(),
            activity_items: Vec::new(),
            activity_status: null_mut(),
            spacing_status: null_mut(),
            friends_status: null_mut(),
            company_status: null_mut(),
            hwnd: null_mut(),
            children: Vec::new(),
            events: Vec::new(),
            data: PreferencesState::default(),
            font: null_mut(),
            bold_font: null_mut(),
            dark_brush: null_mut(),
            panel_brush: null_mut(),
            accent_brush: null_mut(),
            section_headers: Vec::new(),
            color_brush: null_mut(),
            small_icon: null_mut(),
            big_icon: null_mut(),
            color_value: u32::MAX,
            dpi: 1.0,
            scroll: 0,
            wheel_remainder: 0,
            content_height: 0,
            client_height: 0,
            pet_combo: null_mut(),
            pet_items: Vec::new(),
            pet_labels: Vec::new(),
            company_labels: Vec::new(),
            pending_company: None,
            fps_combo: null_mut(),
            custom_fps: None,
            scale_slider: null_mut(),
            scale_value: null_mut(),
            intensity: null_mut(),
            intensity_value: null_mut(),
            min_edit: null_mut(),
            max_edit: null_mut(),
            activity_gallery: null_mut(),
            gallery: None,
            color_swatch: null_mut(),
            built: false,
        }
    }
}

pub struct PreferencesWindow {
    hwnd: HWND,
    state: Box<WindowState>,
}
impl PreferencesWindow {
    pub fn new() -> Result<Self, String> {
        ensure_class()?;
        let mut state = Box::new(WindowState::new());
        let ptr = (&mut *state) as *mut WindowState;
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_CONTROLPARENT,
                CLASS.as_ptr(),
                wide(crate::language::text(
                    "Claude Mascot · Settings",
                    "Claude Mascot · Настройки",
                ))
                .as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VSCROLL | WS_CLIPCHILDREN,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                900,
                820,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                ptr.cast::<c_void>(),
            )
        };
        if hwnd.is_null() {
            return Err(last_error("CreateWindowExW preferences"));
        }
        state.hwnd = hwnd;
        unsafe {
            apply_titlebar_theme(hwnd);
        }
        state.dpi = unsafe { GetDpiForWindow(hwnd) as f64 / 96.0 }.max(1.0);
        state.font = unsafe { make_font(state.dpi, FW_NORMAL) };
        state.bold_font = unsafe { make_font(state.dpi, FW_BOLD as i32) };
        state.dark_brush = unsafe { CreateSolidBrush(colorref(DARK_RGB)) };
        state.panel_brush = unsafe { CreateSolidBrush(colorref(PANEL_RGB)) };
        state.accent_brush = unsafe { CreateSolidBrush(colorref(ACCENT_RGB)) };
        if state.font.is_null()
            || state.bold_font.is_null()
            || state.dark_brush.is_null()
            || state.panel_brush.is_null()
            || state.accent_brush.is_null()
        {
            unsafe {
                DestroyWindow(hwnd);
                release_gdi_resources(&state);
            }
            return Err(last_error("CreateFontW/CreateSolidBrush preferences"));
        }
        unsafe {
            state.small_icon = crate::platform::application_icon(scale(16, state.dpi));
            state.big_icon = crate::platform::application_icon(scale(32, state.dpi));
        }
        if state.small_icon.is_null() || state.big_icon.is_null() {
            unsafe {
                DestroyWindow(hwnd);
                release_gdi_resources(&state);
            }
            return Err("Cannot load embedded Claude window icons".into());
        }
        unsafe {
            SendMessageW(
                hwnd,
                WM_SETICON,
                ICON_SMALL as usize,
                state.small_icon as LPARAM,
            );
            SendMessageW(
                hwnd,
                WM_SETICON,
                ICON_BIG as usize,
                state.big_icon as LPARAM,
            );
        }
        if let Err(error) = unsafe { build_controls(&mut state) } {
            unsafe {
                DestroyWindow(hwnd);
                release_gdi_resources(&state);
            }
            return Err(error);
        }
        PREFERENCES_HWND.store(hwnd as isize, Ordering::Release);
        let mut window = Self { hwnd, state };
        window.resize_to_work_area();
        Ok(window)
    }
    /// Show or reopen the existing modeless window and synchronize values.
    pub fn show(&mut self, state: PreferencesState) {
        self.state.data = state;
        unsafe {
            sync_companies(&mut self.state);
            sync_controls(&mut self.state, true);
            ShowWindow(self.hwnd, SW_SHOWNORMAL);
            // A process launched with STARTUPINFO.wShowWindow=SW_HIDE can have
            // its first normal-show request suppressed. Follow with SW_SHOW.
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
            if let Some(gallery) = self.state.gallery.as_mut() {
                gallery.set_active(self.state.page == 5);
            }
        }
    }
    pub fn focus_language(&mut self) {
        unsafe {
            select_page(&mut self.state, 4);
            SetFocus(GetDlgItem(self.hwnd, ID_LANGUAGE));
        }
    }
    pub fn focus_name(&mut self) {
        unsafe {
            select_page(&mut self.state, 3);
            let name = GetDlgItem(self.hwnd, ID_NAME_EDIT);
            SetFocus(name);
            SendMessageW(name, EM_SETSEL, 0, -1);
        }
    }
    pub fn company_message(&mut self, message: &str) {
        unsafe {
            set_text(self.state.company_status, message);
        }
    }
    /// Drain actions emitted by native controls since the previous frame.
    pub fn poll(&mut self) -> Vec<PreferencesEvent> {
        drain_gallery_runs(&mut self.state);
        std::mem::take(&mut self.state.events)
    }
    /// Update values while preserving actively edited spacing fields.
    pub fn sync(&mut self, state: PreferencesState) {
        self.state.data = state;
        unsafe {
            sync_companies(&mut self.state);
            sync_controls(&mut self.state, false);
        }
    }
    pub fn hide(&mut self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }
    fn resize_to_work_area(&mut self) {
        unsafe {
            let mut area = RECT {
                left: 0,
                top: 0,
                right: 1280,
                bottom: 900,
            };
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
            // Avoid throwing away usable width on small displays: the fixed
            // controls need the same minimum width as WM_GETMINMAXINFO.
            let avail_w = (area.right - area.left).max(1);
            let avail_h = (area.bottom - area.top).max(1);
            let width = scale(850, self.state.dpi).min(avail_w);
            let height = scale(640, self.state.dpi).min(avail_h);
            SetWindowPos(
                self.hwnd,
                null_mut(),
                area.left + ((area.right - area.left - width) / 2),
                area.top + ((area.bottom - area.top - height) / 2),
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}
impl Drop for PreferencesWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_null() {
                DestroyWindow(self.hwnd);
            }
            let _ = PREFERENCES_HWND.compare_exchange(
                self.hwnd as isize,
                0,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            release_gdi_resources(&self.state);
        }
    }
}

fn ensure_class() -> Result<(), String> {
    static CLASS_RESULT: OnceLock<Result<(), String>> = OnceLock::new();
    CLASS_RESULT
        .get_or_init(|| unsafe {
            let init = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_BAR_CLASSES,
            };
            if InitCommonControlsEx(&init) == 0 {
                return Err(last_error("InitCommonControlsEx"));
            }
            let instance = GetModuleHandleW(null());
            if instance.is_null() {
                return Err(last_error("GetModuleHandleW"));
            }
            let class = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: CLASS.as_ptr(),
            };
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(last_error("RegisterClassW preferences"));
            }
            Ok(())
        })
        .clone()
}

fn scale(value: i32, dpi: f64) -> i32 {
    (value as f64 * dpi).round() as i32
}
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
fn quick_id(command: u16) -> i32 {
    ID_QUICK_BASE + i32::from(command)
}
fn last_error(api: &str) -> String {
    format!("{api} failed ({})", unsafe { GetLastError() })
}

fn adjacent_page(page: usize, backwards: bool) -> usize {
    let index = PAGES.iter().position(|&(id, _)| id == page).unwrap_or(0);
    PAGES[(index + if backwards { PAGES.len() - 1 } else { 1 }) % PAGES.len()].0
}

/// Let the app's existing pump handle Tab and Shift+Tab navigation for this dialog-like window.
pub fn preprocess_message(msg: &MSG) -> bool {
    let hwnd = PREFERENCES_HWND.load(Ordering::Acquire) as HWND;
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        if IsWindowVisible(hwnd) == 0 || GetActiveWindow() != hwnd {
            return false;
        }
        if msg.message == WM_KEYDOWN && GetKeyState(VK_CONTROL as i32) < 0 {
            let key = msg.wParam;
            if key == VK_TAB as usize || key == b'F' as usize {
                let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState;
                if state.is_null() {
                    return false;
                }
                let page = if key == VK_TAB as usize {
                    adjacent_page((*state).page, GetKeyState(VK_SHIFT as i32) < 0)
                } else {
                    5
                };
                SendMessageW(hwnd, WM_COMMAND, (ID_NAV_BASE + page as i32) as usize, 0);
                if key == b'F' as usize {
                    let search = GetDlgItem(hwnd, ID_ACTIVITY_SEARCH);
                    SetFocus(search);
                    SendMessageW(search, EM_SETSEL, 0, -1);
                }
                return true;
            }
        }
        IsDialogMessageW(hwnd, msg) != 0
    }
}
