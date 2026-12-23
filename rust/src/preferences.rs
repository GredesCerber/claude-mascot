//! Modeless native preferences window. It owns only controls and a small event
//! queue; the application frame loop remains the sole message pump.
use crate::activities::{self, CATALOG};
use crate::animation_gallery::{AnimationGallery, CHANGED as GALLERY_CHANGED};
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

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesState {
    pub selected_pet_id: u64,
    pub pet_ids: Vec<u64>,
    pub pet_names: Vec<String>,
    pub company_names: Vec<String>,
    /// RGB in the low 24 bits, matching the application's color setting.
    pub body_color: u32,
    pub fps: u32,
    pub scale: f64,
    pub intensity: u8,
    pub quiet_mode: bool,
    pub frequencies: Frequencies,
    pub min_gap: f64,
    pub max_gap: f64,
    pub show_bubbles: bool,
    pub auto_reactions: bool,
    pub auto_activities: bool,
    pub social_enabled: bool,
    pub desktop_perches: bool,
    pub ui_perches: bool,
    pub paused: bool,
    pub hide_fullscreen: bool,
    pub autostart: bool,
    pub auto_updates: bool,
    pub auto_install_updates: bool,
}
impl Default for PreferencesState {
    fn default() -> Self {
        Self {
            selected_pet_id: 1,
            pet_ids: vec![1],
            pet_names: vec![crate::language::text("Claude #1", "Клод №1").into()],
            company_names: Vec::new(),
            body_color: 0xD97757,
            fps: 60,
            scale: 1.0,
            intensity: 50,
            quiet_mode: false,
            frequencies: Frequencies::default(),
            min_gap: 24.0,
            max_gap: 96.0,
            show_bubbles: true,
            auto_reactions: true,
            auto_activities: true,
            social_enabled: true,
            desktop_perches: true,
            ui_perches: false,
            paused: false,
            hide_fullscreen: true,
            autostart: false,
            auto_updates: true,
            auto_install_updates: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreferencesEvent {
    SetLanguage(crate::language::Language),
    SelectPet(u64),
    SetFps(u32),
    SetScale(f64),
    SetIntensity(u8),
    SetFrequencies(Frequencies),
    RenamePet(String),
    SaveCompany(String),
    LoadCompany(usize),
    DeleteCompany(usize),
    AddPet,
    RemovePet,
    ReturnAll,
    SetSpacing(f64, f64),
    ToggleBubbles(bool),
    ToggleReactions(bool),
    ToggleActivities(bool),
    ToggleSocial(bool),
    ToggleDesktop(bool),
    ToggleUiPerches(bool),
    TogglePaused(bool),
    ToggleQuietMode(bool),
    ToggleHideFullscreen(bool),
    ToggleAutostart(bool),
    ToggleAutoUpdates(bool),
    ToggleAutoInstall(bool),
    ChooseColor,
    ResetColor,
    RunAction(u16),
}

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

unsafe fn make_font(dpi: f64, weight: i32) -> HFONT {
    let face: Vec<u16> = "Segoe UI"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    CreateFontW(
        -scale(14, dpi),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        DEFAULT_QUALITY,
        DEFAULT_PITCH,
        face.as_ptr(),
    )
}
fn scale(value: i32, dpi: f64) -> i32 {
    (value as f64 * dpi).round() as i32
}
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
fn last_error(api: &str) -> String {
    format!("{api} failed ({})", unsafe { GetLastError() })
}
unsafe fn release_gdi_resources(s: &WindowState) {
    for icon in [s.small_icon, s.big_icon] {
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
    for object in [
        s.font as HGDIOBJ,
        s.bold_font as HGDIOBJ,
        s.dark_brush as HGDIOBJ,
        s.panel_brush as HGDIOBJ,
        s.accent_brush as HGDIOBJ,
        s.color_brush as HGDIOBJ,
    ] {
        if !object.is_null() {
            DeleteObject(object);
        }
    }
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

// Mirrors Win32 child-control creation with explicit layout coordinates.
#[allow(clippy::too_many_arguments)]
unsafe fn add_child(
    s: &mut WindowState,
    class: &str,
    text: &str,
    id: i32,
    style: u32,
    ex: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> HWND {
    let class = wide(class);
    let text = wide(text);
    let hwnd = CreateWindowExW(
        ex,
        class.as_ptr(),
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        scale(x + if s.build_page == FIXED { 0 } else { 200 }, s.dpi),
        scale(y, s.dpi),
        scale(w, s.dpi),
        scale(h, s.dpi),
        s.hwnd,
        id as usize as HMENU,
        GetModuleHandleW(null()),
        null_mut(),
    );
    if !hwnd.is_null() {
        SendMessageW(hwnd, WM_SETFONT, s.font as usize, 1);
        let logical_bottom = y + if class == wide("COMBOBOX") { 40 } else { h } + 24;
        if s.build_page != FIXED {
            s.page_heights[s.build_page] =
                s.page_heights[s.build_page].max(scale(logical_bottom, s.dpi));
        }
        s.children.push(Child {
            logical: [x + if s.build_page == FIXED { 0 } else { 200 }, y, w, h],
            logical_bottom,
            page: s.build_page,
            hwnd,
            x: scale(x + if s.build_page == FIXED { 0 } else { 200 }, s.dpi),
            y: scale(y, s.dpi),
            w: scale(w, s.dpi),
            h: scale(h, s.dpi),
        });
    }
    hwnd
}
unsafe fn label(s: &mut WindowState, text: &str, x: i32, y: i32, w: i32) -> Result<(), String> {
    if add_child(s, "STATIC", text, 0, 0, 0, x, y, w, 22).is_null() {
        Err(last_error("CreateWindowExW label"))
    } else {
        Ok(())
    }
}
unsafe fn heading(s: &mut WindowState, text: &str, x: i32, y: i32, w: i32) -> Result<(), String> {
    let hwnd = add_child(s, "STATIC", text, 0, 0, 0, x, y, w, 24);
    if hwnd.is_null() {
        return Err(last_error("CreateWindowExW section header"));
    }
    SendMessageW(hwnd, WM_SETFONT, s.bold_font as usize, 1);
    s.section_headers.push(hwnd);
    Ok(())
}
unsafe fn button(
    s: &mut WindowState,
    text: &str,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
) -> Result<HWND, String> {
    let h = add_child(
        s,
        "BUTTON",
        text,
        id,
        BS_OWNERDRAW as u32 | BS_NOTIFY as u32 | WS_TABSTOP,
        0,
        x,
        y,
        w,
        30,
    );
    if h.is_null() {
        Err(last_error("CreateWindowExW button"))
    } else {
        Ok(h)
    }
}
unsafe fn checkbox(s: &mut WindowState, text: &str, id: i32, x: i32, y: i32) -> Result<(), String> {
    if add_child(
        s,
        "BUTTON",
        text,
        id,
        BS_AUTOCHECKBOX as u32 | BS_NOTIFY as u32 | WS_TABSTOP,
        0,
        x,
        y,
        560,
        28,
    )
    .is_null()
    {
        Err(last_error("CreateWindowExW checkbox"))
    } else {
        Ok(())
    }
}
unsafe fn combo(s: &mut WindowState, id: i32, x: i32, y: i32, w: i32) -> Result<HWND, String> {
    // Keep insertion order stable: combo sorting would break FPS/activity IDs.
    let h = add_child(
        s,
        "COMBOBOX",
        "",
        id,
        CBS_DROPDOWNLIST as u32 | WS_TABSTOP,
        WS_EX_CLIENTEDGE,
        x,
        y,
        w,
        250,
    );
    if h.is_null() {
        Err(last_error("CreateWindowExW combo"))
    } else {
        Ok(h)
    }
}
unsafe fn combo_item(hwnd: HWND, text: &str) {
    let text = wide(text);
    SendMessageW(hwnd, CB_ADDSTRING, 0, text.as_ptr() as LPARAM);
}

unsafe fn build_controls(s: &mut WindowState) -> Result<(), String> {
    s.build_page = FIXED;
    heading(s, "Claude Mascot", 20, 21, 172)?;
    label(
        s,
        crate::language::text("Ctrl+Tab · sections", "Ctrl+Tab · разделы"),
        20,
        60,
        172,
    )?;
    label(s, crate::language::text("Pet", "Питомец"), 220, 22, 90)?;
    s.pet_combo = combo(s, ID_PET, 310, 18, 308)?;
    button(
        s,
        crate::language::text("Pause all", "Пауза всем"),
        ID_PAUSE_ALL,
        638,
        16,
        152,
    )?;
    s.scope_label = add_child(s, "STATIC", "", 0, 0, 0, 220, 60, 574, 24);
    for (row, &(page, title)) in PAGES.iter().enumerate() {
        button(
            s,
            crate::language::text(title.0, title.1),
            ID_NAV_BASE + page as i32,
            14,
            108 + row as i32 * 34,
            174,
        )?;
    }
    s.build_page = 0;
    let mut y = 112;
    heading(
        s,
        crate::language::text("Appearance", "Внешний вид"),
        20,
        y,
        400,
    )?;
    y += 38;
    label(
        s,
        crate::language::text("Body color", "Цвет тела"),
        20,
        y,
        150,
    )?;
    s.color_swatch = add_child(
        s,
        "STATIC",
        "",
        ID_CHOOSE_COLOR,
        WS_BORDER,
        0,
        190,
        y,
        54,
        32,
    );
    if s.color_swatch.is_null() {
        return Err(last_error("CreateWindowExW color swatch"));
    }
    button(
        s,
        crate::language::text("Choose color…", "Выбрать цвет…"),
        ID_COLOR_BUTTON,
        255,
        y,
        150,
    )?;
    button(
        s,
        crate::language::text("Reset color", "Сбросить цвет"),
        ID_RESET_COLOR,
        435,
        y,
        120,
    )?;
    y += 46;
    label(
        s,
        crate::language::text("Pet size", "Общий размер"),
        20,
        y,
        150,
    )?;
    s.scale_slider = add_child(
        s,
        "msctls_trackbar32",
        crate::language::text("Size for all pets", "Размер всех питомцев"),
        ID_SCALE,
        TBS_AUTOTICKS | TBS_HORZ | WS_TABSTOP,
        0,
        190,
        y,
        330,
        34,
    );
    if s.scale_slider.is_null() {
        return Err(last_error("CreateWindowExW size slider"));
    }
    SendMessageW(s.scale_slider, TBM_SETRANGEMIN, 1, 0);
    SendMessageW(s.scale_slider, TBM_SETRANGEMAX, 1, 45);
    SendMessageW(s.scale_slider, TBM_SETTICFREQ, 5, 0);
    SendMessageW(s.scale_slider, TBM_SETPAGESIZE, 0, 5);
    s.scale_value = add_child(s, "STATIC", "100%", 0, 0, 0, 530, y + 4, 65, 24);
    if s.scale_value.is_null() {
        return Err(last_error("CreateWindowExW size label"));
    }
    label(
        s,
        crate::language::text("75% to 300% in 5% steps.", "От 75 до 300% с шагом 5%."),
        190,
        236,
        400,
    )?;
    button(
        s,
        crate::language::text("Default size (100%)", "Обычный размер (100%)"),
        ID_RESET_SCALE,
        20,
        276,
        260,
    )?;
    button(
        s,
        crate::language::text("Give each pet a color", "Всем разные цвета"),
        ID_DISTINCT_COLORS,
        300,
        276,
        260,
    )?;
    s.build_page = 1;
    checkbox(
        s,
        crate::language::text(
            "Quiet mode: fewer distractions, commands still work",
            "Тихий режим: меньше движений, команды работают",
        ),
        ID_QUIET_MODE,
        20,
        150,
    )?;
    y = 188;
    heading(
        s,
        crate::language::text("Behavior", "Поведение"),
        20,
        112,
        400,
    )?;
    label(
        s,
        crate::language::text("Intensity", "Интенсивность"),
        20,
        y,
        120,
    )?;
    s.intensity_value = add_child(s, "STATIC", "50%", 0, 0, 0, 140, y, 40, 22);
    if s.intensity_value.is_null() {
        return Err(last_error("CreateWindowExW intensity label"));
    }
    s.intensity = add_child(
        s,
        "msctls_trackbar32",
        "",
        ID_INTENSITY,
        TBS_AUTOTICKS | TBS_HORZ | WS_TABSTOP,
        0,
        190,
        y,
        400,
        34,
    );
    if s.intensity.is_null() {
        return Err(last_error("CreateWindowExW trackbar"));
    }
    SendMessageW(s.intensity, TBM_SETRANGEMIN, 1, 0);
    SendMessageW(s.intensity, TBM_SETRANGEMAX, 1, 100);
    for (index, title) in [
        crate::language::text("Calm", "Спокойные"),
        crate::language::text("Lively", "Живые"),
        crate::language::text("Chaos", "Хаос"),
    ]
    .iter()
    .enumerate()
    {
        button(
            s,
            title,
            ID_PRESET_BASE + index as i32,
            20 + index as i32 * 180,
            268,
            165,
        )?;
    }
    for (index, title) in [
        crate::language::text("Walks", "Прогулки"),
        crate::language::text("Games with friends", "Игры с друзьями"),
        crate::language::text("Exploring and climbing", "Исследование и лазание"),
        crate::language::text("Chasing the cursor", "Погоня за курсором"),
        crate::language::text("Speech", "Речь"),
    ]
    .iter()
    .enumerate()
    {
        let row = 318 + index as i32 * 42;
        label(s, title, 20, row, 280)?;
        let control = combo(s, ID_FREQ_BASE + index as i32, 320, row, 220)?;
        for item in [
            crate::language::text("Off", "Выключено"),
            crate::language::text("Rarely", "Редко"),
            crate::language::text("Normal", "Обычно"),
            crate::language::text("Often", "Часто"),
            crate::language::text("Very often", "Очень часто"),
        ] {
            combo_item(control, item);
        }
    }
    s.build_page = 4;
    label(s, "Language / Язык", 20, 116, 155)?;
    let lang = combo(s, ID_LANGUAGE, 190, 112, 400)?;
    combo_item(lang, "English");
    combo_item(lang, "Русский");
    SendMessageW(
        lang,
        CB_SETCURSEL,
        usize::from(crate::language::russian()),
        0,
    );
    y = 200;
    heading(
        s,
        crate::language::text("Motion smoothness", "Плавность движения"),
        20,
        162,
        400,
    )?;
    label(
        s,
        crate::language::text("Frame rate", "Частота кадров"),
        20,
        y,
        150,
    )?;
    s.fps_combo = combo(s, ID_FPS, 190, y, 400)?;
    for fps in FPS_PRESETS {
        combo_item(s.fps_combo, &format!("{fps} FPS"));
    }
    label(
        s,
        crate::language::text(
            "FPS changes how smooth movement looks, not how fast pets move.",
            "FPS меняет плавность движения, а не скорость питомцев.",
        ),
        20,
        250,
        590,
    )?;
    label(
        s,
        crate::language::text(
            "60 for most displays; 120–240 for high refresh rates.",
            "60 — обычный режим; 120–240 — для быстрых мониторов.",
        ),
        20,
        282,
        590,
    )?;
    heading(
        s,
        crate::language::text("Startup and visibility", "Запуск и видимость"),
        20,
        332,
        500,
    )?;
    s.build_page = 3;
    y = 112;
    heading(s, crate::language::text("Friends", "Компания"), 20, y, 400)?;
    button(
        s,
        crate::language::text("Add", "Добавить"),
        ID_ADD_PET,
        20,
        150,
        160,
    )?;
    button(
        s,
        crate::language::text("Remove selected", "Убрать выбранного"),
        ID_REMOVE_PET,
        200,
        150,
        200,
    )?;
    button(
        s,
        crate::language::text("Bring all back on screen", "Вернуть всех на экран"),
        ID_RETURN_ALL,
        20,
        190,
        240,
    )?;
    label(
        s,
        crate::language::text("Selected pet’s name", "Имя выбранного"),
        20,
        235,
        150,
    )?;
    add_child(
        s,
        "EDIT",
        "",
        ID_NAME_EDIT,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        175,
        230,
        200,
        28,
    );
    button(
        s,
        crate::language::text("Rename", "Переименовать"),
        ID_RENAME_PET,
        390,
        230,
        160,
    )?;
    label(
        s,
        crate::language::text("Group name", "Название набора"),
        20,
        278,
        150,
    )?;
    add_child(
        s,
        "EDIT",
        "",
        ID_SET_NAME,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        175,
        273,
        200,
        28,
    );
    button(
        s,
        crate::language::text("Save", "Сохранить"),
        ID_SAVE_SET,
        390,
        273,
        160,
    )?;
    let sets = combo(s, ID_SET_COMBO, 20, 316, 350)?;
    let _ = sets;
    button(
        s,
        crate::language::text("Load", "Загрузить"),
        ID_LOAD_SET,
        390,
        316,
        160,
    )?;
    button(
        s,
        crate::language::text("Delete group", "Удалить набор"),
        ID_DELETE_SET,
        390,
        355,
        160,
    )?;
    s.company_status = add_child(s, "STATIC", "", 0, 0, 0, 20, 355, 350, 42);
    if s.company_status.is_null() {
        return Err(last_error("CreateWindowExW company status"));
    }
    y = 415;
    heading(
        s,
        crate::language::text("Space between pets", "Расстояние между питомцами"),
        20,
        y,
        400,
    )?;
    y += 30;
    label(
        s,
        crate::language::text("Minimum gap (px)", "Минимальный свободный зазор (px)"),
        20,
        y,
        300,
    )?;
    s.min_edit = add_child(
        s,
        "EDIT",
        "",
        ID_MIN_GAP,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        360,
        y,
        100,
        28,
    );
    if s.min_edit.is_null() {
        return Err(last_error("CreateWindowExW min edit"));
    }
    y += 36;
    label(
        s,
        crate::language::text("Maximum gap (px)", "Максимальный зазор (px)"),
        20,
        y,
        300,
    )?;
    s.max_edit = add_child(
        s,
        "EDIT",
        "",
        ID_MAX_GAP,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        360,
        y,
        100,
        28,
    );
    if s.max_edit.is_null() {
        return Err(last_error("CreateWindowExW max edit"));
    }
    s.spacing_status = add_child(
        s,
        "STATIC",
        crate::language::text(
            "Min: 8–256 px. Max: up to 512 px, at least 8 px above min.",
            "8–256 px; максимум до 512 px, на 8 px больше минимума.",
        ),
        0,
        0,
        0,
        20,
        519,
        590,
        22,
    );
    s.build_page = 2;
    heading(
        s,
        crate::language::text("Windows & icons", "Окна и ярлыки"),
        20,
        112,
        400,
    )?;
    label(
        s,
        crate::language::text(
            "Pets can climb onto windows and desktop icons.",
            "Питомец может забираться на окна и ярлыки рабочего стола.",
        ),
        20,
        150,
        570,
    )?;
    label(
        s,
        crate::language::text(
            "Perching on text fields and dividers is experimental.",
            "Опоры внутри окна — поля ввода и разделители. Это эксперимент.",
        ),
        20,
        182,
        590,
    )?;
    s.build_page = 1;
    label(
        s,
        crate::language::text(
            "Higher intensity makes pets act on their own more often.",
            "Чем выше, тем чаще питомцы действуют сами.",
        ),
        190,
        226,
        400,
    )?;
    s.build_page = 6;
    heading(
        s,
        crate::language::text("Updates", "Обновления"),
        20,
        112,
        400,
    )?;
    label(
        s,
        &crate::localized_format!(
            "Installed version: {}",
            "Установлена версия {}",
            env!("CARGO_PKG_VERSION")
        ),
        20,
        150,
        500,
    )?;
    button(
        s,
        crate::language::text("Check for updates", "Проверить обновления"),
        ID_QUICK_BASE + 60,
        20,
        270,
        260,
    )?;
    button(
        s,
        crate::language::text("Last result", "Последний результат"),
        ID_QUICK_BASE + 63,
        300,
        270,
        260,
    )?;
    label(
        s,
        crate::language::text(
            "Installation normally starts when you select Update now.",
            "Обычно установка начинается после «Обновить сейчас».",
        ),
        20,
        322,
        590,
    )?;
    label(
        s,
        crate::language::text(
            "Enable automatic installation only if you want to skip confirmation.",
            "Включите автоустановку, только если подтверждение не нужно.",
        ),
        20,
        354,
        590,
    )?;
    for (id, text) in [
        (
            ID_HIDE_FULLSCREEN,
            crate::language::text("Hide in full screen", "Скрывать в полноэкранном режиме"),
        ),
        (
            ID_AUTOSTART,
            crate::language::text("Start with Windows", "Запускать вместе с Windows"),
        ),
        (
            ID_BUBBLES,
            crate::language::text("Show speech bubbles", "Показывать реплики"),
        ),
        (
            ID_REACTIONS,
            crate::language::text("React to desktop events", "Реакции на рабочий стол"),
        ),
        (
            ID_ACTIVITIES,
            crate::language::text("Automatic activities", "Автоматические занятия"),
        ),
        (
            ID_SOCIAL,
            crate::language::text("Let pets interact", "Взаимодействия между питомцами"),
        ),
        (
            ID_DESKTOP,
            crate::language::text("Jump onto desktop icons", "Прыжки на ярлыки"),
        ),
        (
            ID_UI_PERCHES,
            crate::language::text("Perch on window controls", "Опоры на элементах окон"),
        ),
        (ID_PAUSED, crate::language::text("Pause", "Пауза")),
        (
            ID_AUTO_UPDATES,
            crate::language::text(
                "Check for updates automatically",
                "Проверять обновления автоматически",
            ),
        ),
        (
            ID_AUTO_INSTALL,
            crate::language::text(
                "Install updates without confirmation",
                "Устанавливать обновления без подтверждения",
            ),
        ),
    ] {
        let (page, top) = match id {
            ID_BUBBLES => (0, 324),
            ID_HIDE_FULLSCREEN => (4, 370),
            ID_AUTOSTART => (4, 407),
            ID_REACTIONS => (1, 548),
            ID_ACTIVITIES => (1, 585),
            ID_PAUSED => (1, 622),
            ID_SOCIAL => (3, 555),
            ID_DESKTOP => (2, 230),
            ID_UI_PERCHES => (2, 267),
            ID_AUTO_UPDATES => (6, 190),
            _ => (6, 227),
        };
        s.build_page = page;
        checkbox(s, text, id, 25, top)?;
    }
    s.build_page = 5;
    heading(
        s,
        crate::language::text("Animation gallery", "Галерея анимаций"),
        20,
        112,
        500,
    )?;
    label(
        s,
        crate::language::text(
            "Search by name or group  ·  Ctrl+F",
            "Поиск по названию или группе  ·  Ctrl+F",
        ),
        20,
        150,
        570,
    )?;
    let search = add_child(
        s,
        "EDIT",
        "",
        ID_ACTIVITY_SEARCH,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        20,
        180,
        448,
        30,
    );
    if search.is_null() {
        return Err(last_error("CreateWindowExW gallery search"));
    }
    button(
        s,
        crate::language::text("Clear", "Очистить"),
        ID_CLEAR_SEARCH,
        480,
        180,
        110,
    )?;
    button(
        s,
        crate::language::text("Play on selected pet", "Запустить у питомца"),
        ID_RUN_ACTIVITY,
        20,
        224,
        220,
    )?;
    s.activity_status = add_child(
        s, "STATIC", "", 0, 0x4000, // SS_ENDELLIPSIS
        0, 255, 230, 335, 22,
    );
    label(
        s,
        crate::language::text(
            "Use arrows to select. Double-click or press Enter or Space to play.",
            "Стрелки — выбор. Двойной щелчок, Enter или пробел — запуск.",
        ),
        20,
        263,
        590,
    )?;
    {
        let x = scale(220, s.dpi);
        let y = scale(292, s.dpi);
        let w = scale(570, s.dpi);
        let h = scale(270, s.dpi);
        let gallery = AnimationGallery::new(s.hwnd, ID_ACTIVITY, x, y, w, h, s.dpi, s.font)?;
        s.activity_gallery = gallery.hwnd();
        s.children.push(Child {
            logical: [220, 292, 570, 270],
            logical_bottom: 582,
            page: 5,
            hwnd: s.activity_gallery,
            x,
            y,
            w,
            h,
        });
        s.page_heights[5] = y + h + scale(20, s.dpi);
        s.gallery = Some(gallery);
    }
    filter_activities(s, "");
    s.build_page = ACTIONS;
    y = 112;
    heading(
        s,
        crate::language::text("Pet actions", "Действия питомца"),
        20,
        y,
        300,
    )?;
    y += 30;
    for (idx, (text, action)) in [
        (crate::language::text("Walk", "Погулять"), 1u16),
        (crate::language::text("Sit", "Сесть"), 2),
        (crate::language::text("Sleep", "Спать"), 3),
        (crate::language::text("Climb", "Залезть"), 4),
        (crate::language::text("Chase cursor", "Бежать за мышкой"), 5),
        (crate::language::text("Jump", "Прыжок"), 70),
        (crate::language::text("Pet", "Погладить"), 71),
        (crate::language::text("Dance", "Танец"), 72),
        (crate::language::text("Wave", "Помахать"), 73),
        (crate::language::text("Laptop", "Ноутбук"), 74),
        (crate::language::text("Stretch", "Потянуться"), 75),
        (crate::language::text("Look around", "Оглядеться"), 76),
    ]
    .into_iter()
    .enumerate()
    {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        button(
            s,
            text,
            ID_QUICK_BASE + action as i32,
            20 + col * 190,
            y + row * 38,
            175,
        )?;
    }
    s.friends_status = add_child(s, "STATIC", "", 0, 0, 0, 20, 362, 570, 22);
    y = 332;
    heading(
        s,
        crate::language::text("Group games", "Совместные игры"),
        20,
        y,
        400,
    )?;
    y += 66;
    for (idx, (text, action)) in [
        (crate::language::text("Say hello", "Приветствие"), 91u16),
        (crate::language::text("High five", "Дать пять"), 92),
        (crate::language::text("Dance", "Танец"), 93),
        (crate::language::text("Share laptop", "Общий ноутбук"), 94),
        (crate::language::text("Comfort", "Утешить"), 95),
        (crate::language::text("Tag", "Догонялки"), 96),
        (crate::language::text("Tower", "Башня"), 97),
        (crate::language::text("Leapfrog", "Чехарда"), 98),
        (crate::language::text("Play fight", "Потасовка"), 99),
    ]
    .into_iter()
    .enumerate()
    {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        button(
            s,
            text,
            ID_QUICK_BASE + action as i32,
            20 + col * 190,
            y + row * 38,
            175,
        )?;
    }
    s.built = true;
    select_page(s, 0);
    Ok(())
}
fn gallery_search_key(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

fn matching_activities(query: &str) -> Vec<usize> {
    // Titles and groups are fixed in both languages, independent of the UI locale.
    // A scene is also found by the names of those that were merged into it.
    static INDEX: OnceLock<Vec<(usize, String, String)>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        activities::visible()
            .map(|spec| {
                let mut text = format!(
                    "{} {} {} {}",
                    spec.group.label_ru(),
                    spec.title_ru,
                    spec.group.label_en(),
                    spec.title_en
                );
                let mut joined = spec.title_en.to_ascii_lowercase();
                for old in spec.absorbed() {
                    // A line break keeps a term from spanning two names.
                    text += &format!("\n{}\n{}", old.title_ru, old.title_en);
                    joined += &format!("\n{}", old.title_en.to_ascii_lowercase());
                }
                let joined = joined.replace([' ', '-'], "");
                (spec.id.index(), gallery_search_key(&text), joined)
            })
            .collect()
    });
    let key = gallery_search_key(query);
    let terms = key.split_whitespace();
    let find = |allow_joined: bool| {
        index
            .iter()
            .filter(|(_, text, joined)| {
                terms
                    .clone()
                    .all(|term| text.contains(term) || (allow_joined && joined.contains(term)))
            })
            .map(|&(id, ..)| id)
            .collect::<Vec<_>>()
    };
    // Accept "checkmark" and "onscreen" without polluting ordinary substring results.
    let matches = find(false);
    if matches.is_empty() {
        find(true)
    } else {
        matches
    }
}
unsafe fn update_activity_status(s: &mut WindowState) {
    let selected = s.gallery.as_ref().and_then(|g| g.selected());
    EnableWindow(
        GetDlgItem(s.hwnd, ID_RUN_ACTIVITY),
        i32::from(selected.is_some()),
    );
    let count = s.gallery.as_ref().map_or(0, |g| g.item_count());
    set_text(
        s.activity_status,
        &if let Some(id) = selected {
            crate::localized_format!(
                "{} of {} · {:.1} s",
                "{} из {} · {:.1} с",
                count,
                activities::visible().count(),
                CATALOG[id].duration
            )
        } else {
            crate::language::text(
                "No matches. Try a different search.",
                "Ничего не найдено. Измените запрос.",
            )
            .into()
        },
    );
}
unsafe fn filter_activities(s: &mut WindowState, query: &str) {
    EnableWindow(
        GetDlgItem(s.hwnd, ID_CLEAR_SEARCH),
        i32::from(!query.is_empty()),
    );
    s.activity_items = matching_activities(query);
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_items(s.activity_items.clone());
    }
    update_activity_status(s);
}
unsafe fn layout_gallery(s: &mut WindowState) {
    if s.activity_gallery.is_null() {
        return;
    }
    let mut rect: RECT = std::mem::zeroed();
    GetClientRect(s.hwnd, &mut rect);
    if let Some(child) = s
        .children
        .iter_mut()
        .find(|child| child.hwnd == s.activity_gallery)
    {
        child.w = (rect.right - child.x - scale(20, s.dpi)).max(scale(180, s.dpi));
        child.h = (s.client_height - child.y - scale(20, s.dpi)).max(scale(120, s.dpi));
        s.page_heights[5] = (child.y + child.h + scale(20, s.dpi)).max(s.client_height);
        SetWindowPos(
            child.hwnd,
            null_mut(),
            child.x,
            child.y - if s.page == 5 { s.scroll.max(0) } else { 0 },
            child.w,
            child.h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

unsafe fn update_group_buttons(s: &WindowState) {
    let selected = SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_GETCURSEL, 0, 0) >= 0;
    EnableWindow(GetDlgItem(s.hwnd, ID_LOAD_SET), selected as i32);
    EnableWindow(GetDlgItem(s.hwnd, ID_DELETE_SET), selected as i32);
}

unsafe fn select_group(s: &WindowState, name: Option<&str>) {
    let index = name
        .and_then(|name| s.company_labels.iter().position(|label| label == name))
        .unwrap_or(usize::MAX);
    SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_SETCURSEL, index, 0);
    update_group_buttons(s);
}

// Only the application can confirm a save. Local control refreshes (e.g.
// pause) must not consume the request before the new labels arrive.
unsafe fn sync_companies(s: &mut WindowState) {
    let sets = GetDlgItem(s.hwnd, ID_SET_COMBO);
    if s.company_labels != s.data.company_names {
        let initial = s.company_labels.is_empty();
        SendMessageW(sets, CB_RESETCONTENT, 0, 0);
        for name in &s.data.company_names {
            combo_item(sets, name);
        }
        s.company_labels.clone_from(&s.data.company_names);
        // A delete must not silently arm the next group for deletion.
        if initial && !s.company_labels.is_empty() {
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
        }
    }
    if let Some(name) = s.pending_company.take() {
        select_group(s, Some(&name));
    } else {
        update_group_buttons(s);
    }
}

unsafe fn sync_controls(s: &mut WindowState, force: bool) {
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_pet(s.data.selected_pet_id, s.data.body_color);
    }
    let focused = GetFocus();
    if force
        || (focused != s.pet_combo
            && (s.pet_items != s.data.pet_ids || s.pet_labels != s.data.pet_names))
    {
        SendMessageW(s.pet_combo, CB_RESETCONTENT, 0, 0);
        for (index, id) in s.data.pet_ids.iter().enumerate() {
            let name = s
                .data
                .pet_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| crate::localized_format!("Claude #{id}", "Клод №{id}"));
            combo_item(s.pet_combo, &name);
        }
        s.pet_items.clone_from(&s.data.pet_ids);
        s.pet_labels.clone_from(&s.data.pet_names);
    }
    if force || focused != s.pet_combo {
        let selected = s
            .data
            .pet_ids
            .iter()
            .position(|id| *id == s.data.selected_pet_id)
            .unwrap_or(0);
        SendMessageW(s.pet_combo, CB_SETCURSEL, selected, 0);
    }
    if force || focused != s.fps_combo {
        let fps_index = FPS_PRESETS
            .into_iter()
            .chain(s.custom_fps)
            .position(|fps| fps == s.data.fps)
            .unwrap_or_else(|| {
                // Keep the custom row selectable even after choosing a preset.
                if s.custom_fps.replace(s.data.fps).is_some() {
                    SendMessageW(s.fps_combo, CB_DELETESTRING, FPS_PRESETS.len(), 0);
                }
                combo_item(s.fps_combo, &format!("{} FPS", s.data.fps));
                FPS_PRESETS.len()
            });
        SendMessageW(s.fps_combo, CB_SETCURSEL, fps_index, 0);
    }
    if force || focused != s.scale_slider {
        let position = ((s.data.scale * 100.0 - 75.0) / 5.0)
            .round()
            .clamp(0.0, 45.0);
        SendMessageW(s.scale_slider, TBM_SETPOS, 1, position as LPARAM);
    }
    set_text(s.scale_value, &format!("{:.0}%", s.data.scale * 100.0));
    if force || focused != s.intensity {
        SendMessageW(
            s.intensity,
            TBM_SETPOS,
            1,
            s.data.intensity.min(100) as LPARAM,
        );
    }
    set_text(
        s.intensity_value,
        &format!("{}%", s.data.intensity.min(100)),
    );
    for (index, value) in [
        s.data.frequencies.wandering,
        s.data.frequencies.social,
        s.data.frequencies.exploration,
        s.data.frequencies.cursor,
        s.data.frequencies.speech,
    ]
    .iter()
    .enumerate()
    {
        let control = GetDlgItem(s.hwnd, ID_FREQ_BASE + index as i32);
        if force || focused != control {
            SendMessageW(
                control,
                CB_SETCURSEL,
                ((*value as usize + 12) / 25).min(4),
                0,
            );
        }
    }
    EnableWindow(
        GetDlgItem(s.hwnd, ID_ADD_PET),
        (s.data.pet_ids.len() < 8) as i32,
    );
    EnableWindow(
        GetDlgItem(s.hwnd, ID_REMOVE_PET),
        (s.data.pet_ids.len() > 1) as i32,
    );
    for (id, value) in [
        (ID_HIDE_FULLSCREEN, s.data.hide_fullscreen),
        (ID_AUTOSTART, s.data.autostart),
        (ID_BUBBLES, s.data.show_bubbles),
        (ID_REACTIONS, s.data.auto_reactions),
        (ID_ACTIVITIES, s.data.auto_activities),
        (ID_SOCIAL, s.data.social_enabled),
        (ID_DESKTOP, s.data.desktop_perches),
        (ID_UI_PERCHES, s.data.ui_perches),
        (ID_PAUSED, s.data.paused),
        (ID_QUIET_MODE, s.data.quiet_mode),
        (ID_AUTO_UPDATES, s.data.auto_updates),
        (ID_AUTO_INSTALL, s.data.auto_install_updates),
    ] {
        let control = GetDlgItem(s.hwnd, id);
        SendMessageW(
            control,
            BM_SETCHECK,
            if value { BST_CHECKED as usize } else { 0 },
            0,
        );
    }
    if force || (focused != s.min_edit && focused != s.max_edit) {
        set_text(s.min_edit, &compact_number(s.data.min_gap));
    }
    if force || (focused != s.min_edit && focused != s.max_edit) {
        set_text(s.max_edit, &compact_number(s.data.max_gap));
    }
    let color = s.data.body_color & 0x00ff_ffff;
    if color != s.color_value {
        if !s.color_brush.is_null() {
            DeleteObject(s.color_brush as HGDIOBJ);
        }
        s.color_brush = CreateSolidBrush(colorref(color));
        s.color_value = color;
    }
    let has_friends = s.data.pet_ids.len() >= 2;
    for action in 91..=99 {
        let button = GetDlgItem(s.hwnd, ID_QUICK_BASE + action);
        let was_enabled = GetWindowLongW(button, GWL_STYLE) as u32 & WS_DISABLED == 0;
        if was_enabled != has_friends {
            EnableWindow(button, i32::from(has_friends));
            InvalidateRect(button, null(), 1);
        }
    }
    set_text(
        s.friends_status,
        if has_friends {
            crate::language::text(
                "Available pets will meet up and start playing.",
                "Свободные питомцы подойдут друг к другу и начнут игру.",
            )
        } else {
            crate::language::text(
                "Add a pet in Friends to play together.",
                "Для игр вдвоём добавьте питомца в разделе «Компания».",
            )
        },
    );
    let pause = GetDlgItem(s.hwnd, ID_PAUSE_ALL);
    let title = if s.data.paused {
        crate::language::text("Resume", "Продолжить")
    } else {
        crate::language::text("Pause all", "Пауза всем")
    };
    let mut current = [0u16; 64];
    let n = GetWindowTextW(pause, current.as_mut_ptr(), 64);
    if String::from_utf16_lossy(&current[..n.max(0) as usize]) != title {
        set_text(pause, title);
        InvalidateRect(pause, null(), 1);
    }
    InvalidateRect(s.color_swatch, null(), 1);
}
unsafe fn set_text(hwnd: HWND, text: &str) {
    // The host synchronizes the model every 200 ms. Do not redraw static
    // labels or reset an edit's selection when its text has not changed.
    let t = wide(text);
    if GetWindowTextLengthW(hwnd) as usize + 1 == t.len() {
        let mut current = vec![0; t.len()];
        GetWindowTextW(hwnd, current.as_mut_ptr(), current.len() as i32);
        if current == t {
            return;
        }
    }
    SetWindowTextW(hwnd, t.as_ptr());
}
fn compact_number(value: f64) -> String {
    if !value.is_finite() {
        return "24".into();
    }
    if value.fract().abs() < 0.001 {
        format!("{:.0}", value)
    } else {
        format!("{value:.1}")
    }
}
unsafe fn apply_titlebar_theme(hwnd: HWND) {
    // Keep the native caption buttons, snap layouts and window dragging.
    // Older Windows versions may reject the optional caption colors.
    for (attribute, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, 1u32),
        (DWMWA_CAPTION_COLOR, colorref(DARK_RGB)),
        (DWMWA_TEXT_COLOR, colorref(CREAM_RGB)),
    ] {
        DwmSetWindowAttribute(
            hwnd,
            attribute as u32,
            (&value as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
    }
}

fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam as *const CREATESTRUCTW;
        if !cs.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        }
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let s = &mut *ptr;
    match msg {
        WM_THEMECHANGED | WM_SETTINGCHANGE => {
            apply_titlebar_theme(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            if let Some(gallery) = s.gallery.as_mut() {
                gallery.set_active(false);
            }
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DPICHANGED if lparam != 0 && !s.font.is_null() => {
            change_dpi(
                s,
                ((wparam & 0xffff) as f64 / 96.0).max(1.0),
                *(lparam as *const RECT),
            );
            0
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam as *mut MINMAXINFO);
            let mut monitor: MONITORINFO = std::mem::zeroed();
            monitor.cbSize = size_of::<MONITORINFO>() as u32;
            let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(handle, &mut monitor) != 0 {
                info.ptMinTrackSize.x =
                    scale(850, s.dpi).min(monitor.rcWork.right - monitor.rcWork.left);
                info.ptMinTrackSize.y =
                    scale(420, s.dpi).min(monitor.rcWork.bottom - monitor.rcWork.top);
            }
            0
        }
        WM_SIZE => {
            s.client_height = (lparam as u32 >> 16) as i32;
            layout_gallery(s);
            update_scroll(s);
            0
        }
        WM_ERASEBKGND => {
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetClientRect(hwnd, &mut rect);
            FillRect(wparam as HDC, &rect, s.dark_brush);
            let panel = RECT {
                left: scale(202, s.dpi),
                top: scale(102, s.dpi),
                right: rect.right - scale(12, s.dpi),
                bottom: rect.bottom - scale(18, s.dpi),
            };
            FillRect(wparam as HDC, &panel, s.panel_brush);
            1
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetClientRect(hwnd, &mut rect);
            FrameRect(dc, &rect, s.accent_brush);
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            let line = RECT {
                left: scale(12, s.dpi),
                top: height - scale(5, s.dpi),
                right: width - scale(12, s.dpi),
                bottom: height - scale(2, s.dpi),
            };
            FillRect(dc, &line, s.accent_brush);
            let mid = width / 2;
            for step in 0..4 {
                let inset = scale(step * 3, s.dpi);
                let tail = RECT {
                    left: mid - scale(9, s.dpi) + inset,
                    top: height - scale(9 - step, s.dpi),
                    right: mid + scale(9, s.dpi) - inset,
                    bottom: height - scale(5 - step, s.dpi),
                };
                FillRect(dc, &tail, s.accent_brush);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_VSCROLL => {
            scroll(
                s,
                (wparam & 0xffff) as i32,
                ((wparam >> 16) & 0xffff) as i32,
            );
            0
        }
        WM_MOUSEWHEEL => {
            if s.page == 5 && !s.activity_gallery.is_null() {
                let mut point: POINT = std::mem::zeroed();
                let mut bounds: RECT = std::mem::zeroed();
                GetCursorPos(&mut point);
                GetWindowRect(s.activity_gallery, &mut bounds);
                if point.x >= bounds.left
                    && point.x < bounds.right
                    && point.y >= bounds.top
                    && point.y < bounds.bottom
                {
                    SendMessageW(s.activity_gallery, WM_MOUSEWHEEL, wparam, lparam);
                    return 0;
                }
            }

            let delta = ((wparam >> 16) as i16) as i32;
            // Precision wheels may deliver fractions of one detent.
            s.wheel_remainder += delta;
            let steps = s.wheel_remainder / WHEEL_DELTA as i32;
            s.wheel_remainder %= WHEEL_DELTA as i32;
            let next = s.scroll - steps * scale(48, s.dpi);
            scroll_to(
                s,
                next.clamp(0, (s.content_height - s.client_height).max(0)),
            );
            0
        }
        WM_COMMAND if wparam == IDCANCEL as usize && lparam == 0 => {
            // IsDialogMessage translates Escape to IDCANCEL. Defer closing
            // to the same path as the caption button.
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
            0
        }
        WM_COMMAND => {
            handle_command(s, wparam, lparam);
            0
        }
        WM_HSCROLL if lparam as HWND == s.scale_slider => {
            let position = SendMessageW(s.scale_slider, WM_USER, 0, 0).clamp(0, 45);
            let value = (75 + position * 5) as f64 / 100.0;
            if (s.data.scale - value).abs() > f64::EPSILON {
                s.data.scale = value;
                set_text(s.scale_value, &format!("{:.0}%", value * 100.0));
                s.events.push(PreferencesEvent::SetScale(value));
            }
            0
        }
        WM_HSCROLL if lparam as HWND == s.intensity => {
            let value = SendMessageW(s.intensity, WM_USER, 0, 0).clamp(0, 100) as u8;
            s.data.intensity = value;
            set_text(s.intensity_value, &format!("{value}%"));
            s.events.push(PreferencesEvent::SetIntensity(value));
            0
        }
        WM_CTLCOLORSTATIC => {
            let child = lparam as HWND;
            if child == s.color_swatch && !s.color_brush.is_null() {
                SetBkMode(wparam as HDC, OPAQUE as i32);
                SetBkColor(wparam as HDC, colorref(s.color_value));
                s.color_brush as LRESULT
            } else {
                SetBkMode(wparam as HDC, OPAQUE as i32);
                SetTextColor(
                    wparam as HDC,
                    colorref(if s.section_headers.contains(&child) {
                        ACCENT_RGB
                    } else {
                        CREAM_RGB
                    }),
                );
                let content = s
                    .children
                    .iter()
                    .any(|c| c.hwnd == child && c.page != FIXED);
                SetBkColor(
                    wparam as HDC,
                    colorref(if content { PANEL_RGB } else { DARK_RGB }),
                );
                if content {
                    s.panel_brush as LRESULT
                } else {
                    s.dark_brush as LRESULT
                }
            }
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN | WM_CTLCOLORDLG
        | WM_CTLCOLORSCROLLBAR => {
            SetTextColor(wparam as HDC, colorref(CREAM_RGB));
            SetBkColor(wparam as HDC, colorref(DARK_RGB));
            SetBkMode(wparam as HDC, OPAQUE as i32);
            s.dark_brush as LRESULT
        }
        WM_DRAWITEM => {
            let item = lparam as *const DRAWITEMSTRUCT;
            if !item.is_null() && (*item).CtlType == ODT_BUTTON {
                draw_button(s, &*item);
                1
            } else {
                0
            }
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
fn drain_gallery_runs(s: &mut WindowState) {
    if let Some(gallery) = s.gallery.as_mut() {
        s.events.extend(
            gallery
                .take_runs()
                .into_iter()
                .map(|id| PreferencesEvent::RunAction(100 + id as u16)),
        );
    }
}

unsafe fn handle_command(s: &mut WindowState, wparam: WPARAM, lparam: LPARAM) {
    let id = (wparam & 0xffff) as i32;
    let code = ((wparam >> 16) & 0xffff) as u32;
    // Keyboard/double-click plays are queued by the child control. Dispatch them
    // before the next click or pet switch can change their target in this frame.
    if matches!(code, BN_CLICKED | CBN_SELCHANGE) {
        drain_gallery_runs(s);
    }
    let control = lparam as HWND;
    if matches!(code, EN_SETFOCUS | CBN_SETFOCUS | BN_SETFOCUS) && !control.is_null() {
        if let Some(child) = s
            .children
            .iter()
            .find(|c| c.hwnd == control && c.page == s.page)
            .copied()
        {
            let mut bounds: RECT = std::mem::zeroed();
            GetWindowRect(control, &mut bounds);
            let top = child.y - s.scroll;
            let bottom = top + bounds.bottom - bounds.top;
            let pos = if top < scale(110, s.dpi) {
                child.y - scale(110, s.dpi)
            } else if bottom > s.client_height - scale(20, s.dpi) {
                s.scroll + bottom - s.client_height + scale(20, s.dpi)
            } else {
                s.scroll
            };
            scroll_to(s, pos.clamp(0, (s.content_height - s.client_height).max(0)));
        }
    }
    match (id, code) {
        (ID_RENAME_PET, BN_CLICKED) | (ID_SAVE_SET, BN_CLICKED) => {
            let edit = GetDlgItem(
                s.hwnd,
                if id == ID_RENAME_PET {
                    ID_NAME_EDIT
                } else {
                    ID_SET_NAME
                },
            );
            // Validate the full input: 64 non-BMP characters already occupy
            // 128 UTF-16 units. Saving a truncated prefix could replace a group.
            let mut value = vec![0u16; GetWindowTextLengthW(edit) as usize + 1];
            let n = GetWindowTextW(edit, value.as_mut_ptr(), value.len() as i32);
            let name = String::from_utf16_lossy(&value[..n.max(0) as usize])
                .trim()
                .to_owned();
            if name.is_empty() {
                set_text(
                    s.company_status,
                    crate::language::text("Enter a name.", "Введите имя."),
                );
            } else if name.chars().count() > 64 || name.chars().any(char::is_control) {
                set_text(
                    s.company_status,
                    crate::language::text(
                        "Use up to 64 characters without control codes.",
                        "Имя: до 64 символов, без управляющих знаков.",
                    ),
                );
            } else if id == ID_SAVE_SET
                && s.data.company_names.len() >= 8
                && !s.data.company_names.contains(&name)
            {
                set_text(
                    s.company_status,
                    crate::language::text(
                        "Up to 8 groups. Delete or replace an existing group.",
                        "До 8 наборов. Удалите или замените существующий.",
                    ),
                );
            } else {
                s.events.push(if id == ID_RENAME_PET {
                    PreferencesEvent::RenamePet(name)
                } else {
                    // Do not leave a different group armed while saving.
                    select_group(s, Some(&name));
                    s.pending_company = Some(name.clone());
                    PreferencesEvent::SaveCompany(name)
                });
            }
        }
        (ID_LOAD_SET, BN_CLICKED) | (ID_DELETE_SET, BN_CLICKED) => {
            // Indices are stale until the queued deletion has been applied.
            if s.events
                .iter()
                .any(|e| matches!(e, PreferencesEvent::DeleteCompany(_)))
            {
                return;
            }
            let index = SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_GETCURSEL, 0, 0);
            if index >= 0 && (index as usize) < s.data.company_names.len() {
                s.events.push(if id == ID_LOAD_SET {
                    PreferencesEvent::LoadCompany(index as usize)
                } else {
                    // A repeated click in this frame would otherwise remove
                    // the group that shifts into the same index.
                    s.pending_company = None;
                    select_group(s, None);
                    PreferencesEvent::DeleteCompany(index as usize)
                });
            } else {
                set_text(
                    s.company_status,
                    crate::language::text("Choose a saved group.", "Выберите сохранённый набор."),
                );
            }
        }
        (ID_SET_COMBO, CBN_SELCHANGE) => update_group_buttons(s),
        (ID_ADD_PET, BN_CLICKED) => s.events.push(PreferencesEvent::AddPet),
        (ID_REMOVE_PET, BN_CLICKED) => s.events.push(PreferencesEvent::RemovePet),
        (ID_RETURN_ALL, BN_CLICKED) => s.events.push(PreferencesEvent::ReturnAll),
        (id, BN_CLICKED) if (ID_PRESET_BASE..ID_PRESET_BASE + 3).contains(&id) => {
            s.data.frequencies =
                Frequencies::uniform([25, 75, 100][(id - ID_PRESET_BASE) as usize]);
            s.events
                .push(PreferencesEvent::SetFrequencies(s.data.frequencies));
            sync_controls(s, true);
        }
        (id, CBN_SELCHANGE) if (ID_FREQ_BASE..ID_FREQ_BASE + 5).contains(&id) => {
            let value = (SendMessageW(control, CB_GETCURSEL, 0, 0).clamp(0, 4) * 25) as u8;
            match id - ID_FREQ_BASE {
                0 => s.data.frequencies.wandering = value,
                1 => s.data.frequencies.social = value,
                2 => s.data.frequencies.exploration = value,
                3 => s.data.frequencies.cursor = value,
                _ => s.data.frequencies.speech = value,
            }
            s.events
                .push(PreferencesEvent::SetFrequencies(s.data.frequencies));
        }
        (ID_PAUSE_ALL, BN_CLICKED) => {
            s.data.paused = !s.data.paused;
            s.events.push(PreferencesEvent::TogglePaused(s.data.paused));
            sync_controls(s, false);
        }
        (ID_CLEAR_SEARCH, BN_CLICKED) => {
            let search = GetDlgItem(s.hwnd, ID_ACTIVITY_SEARCH);
            SetFocus(search);
            set_text(search, "");
        }
        (ID_ACTIVITY_SEARCH, EN_CHANGE) => {
            let mut query = [0u16; 256];
            let n = GetWindowTextW(control, query.as_mut_ptr(), 256);
            filter_activities(s, &String::from_utf16_lossy(&query[..n.max(0) as usize]));
        }
        (id, BN_CLICKED) if (ID_NAV_BASE..ID_NAV_BASE + PAGES.len() as i32).contains(&id) => {
            select_page(s, (id - ID_NAV_BASE) as usize);
        }
        (id, BN_CLICKED) if id == ID_QUICK_BASE + 60 || id == ID_QUICK_BASE + 63 => {
            s.events
                .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16));
        }
        (ID_PET, CBN_SELCHANGE) => {
            let index = SendMessageW(s.pet_combo, CB_GETCURSEL, 0, 0) as usize;
            if let Some(id) = s.data.pet_ids.get(index) {
                s.data.selected_pet_id = *id;
                s.events.push(PreferencesEvent::SelectPet(*id));
            }
        }
        (ID_LANGUAGE, CBN_SELCHANGE) => {
            use crate::language::Language;
            let language = match SendMessageW(control, CB_GETCURSEL, 0, 0) {
                0 => Language::English,
                1 => Language::Russian,
                _ => return,
            };
            if language != crate::language::current() {
                s.events.push(PreferencesEvent::SetLanguage(language));
            }
        }
        (ID_FPS, CBN_SELCHANGE) => {
            let index = SendMessageW(s.fps_combo, CB_GETCURSEL, 0, 0) as usize;
            if let Some(fps) = FPS_PRESETS.into_iter().chain(s.custom_fps).nth(index) {
                s.data.fps = fps;
                s.events.push(PreferencesEvent::SetFps(fps));
            }
        }
        (ID_RESET_SCALE, BN_CLICKED) => {
            s.data.scale = 1.0;
            SendMessageW(s.scale_slider, TBM_SETPOS, 1, 5);
            set_text(s.scale_value, "100%");
            s.events.push(PreferencesEvent::SetScale(1.0));
        }
        (ID_DISTINCT_COLORS, BN_CLICKED) => s.events.push(PreferencesEvent::RunAction(189)),
        (ID_COLOR_BUTTON, BN_CLICKED) => s.events.push(PreferencesEvent::ChooseColor),
        (ID_RESET_COLOR, BN_CLICKED) => s.events.push(PreferencesEvent::ResetColor),
        (ID_ACTIVITY, GALLERY_CHANGED) => update_activity_status(s),
        (ID_RUN_ACTIVITY, BN_CLICKED) => {
            if let Some(catalog_index) = s.gallery.as_mut().and_then(|g| g.restart_selected()) {
                s.events
                    .push(PreferencesEvent::RunAction(100 + catalog_index as u16));
            }
        }
        (ID_MIN_GAP, EN_KILLFOCUS) | (ID_MAX_GAP, EN_KILLFOCUS) => {
            // Moving between the two fields is still one edit of the range.
            let focused = GetFocus();
            if focused == s.min_edit || focused == s.max_edit {
                return;
            }
            let min = parse_edit(s.min_edit, f64::NAN);
            let max = parse_edit(s.max_edit, f64::NAN);
            if crate::settings::valid_personal_space(min, max) {
                if min == s.data.min_gap && max == s.data.max_gap {
                    return;
                }
                s.data.min_gap = min;
                s.data.max_gap = max;
                set_text(
                    s.spacing_status,
                    crate::language::text(
                        "Spacing updated for all pets.",
                        "Расстояние обновлено для всех питомцев.",
                    ),
                );
                s.events.push(PreferencesEvent::SetSpacing(min, max));
            } else {
                set_text(
                    s.spacing_status,
                    crate::language::text(
                        "Min: 8–256 px. Max: up to 512 px, at least 8 px above min.",
                        "Минимум 8–256 px. Максимум до 512 px и на 8 px больше минимума.",
                    ),
                );
            }
        }
        (_, BN_CLICKED)
            if id == ID_HIDE_FULLSCREEN
                || id == ID_AUTOSTART
                || id == ID_BUBBLES
                || id == ID_REACTIONS
                || id == ID_ACTIVITIES
                || id == ID_SOCIAL
                || id == ID_DESKTOP
                || id == ID_UI_PERCHES
                || id == ID_PAUSED
                || id == ID_QUIET_MODE
                || id == ID_AUTO_UPDATES
                || id == ID_AUTO_INSTALL =>
        {
            let value = SendMessageW(control, BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
            match id {
                ID_HIDE_FULLSCREEN => {
                    s.data.hide_fullscreen = value;
                    s.events.push(PreferencesEvent::ToggleHideFullscreen(value));
                }
                ID_AUTOSTART => {
                    s.data.autostart = value;
                    s.events.push(PreferencesEvent::ToggleAutostart(value));
                }
                ID_BUBBLES => {
                    s.data.show_bubbles = value;
                    s.events.push(PreferencesEvent::ToggleBubbles(value));
                }
                ID_QUIET_MODE => {
                    s.data.quiet_mode = value;
                    s.events.push(PreferencesEvent::ToggleQuietMode(value));
                }
                ID_REACTIONS => {
                    s.data.auto_reactions = value;
                    s.events.push(PreferencesEvent::ToggleReactions(value));
                }
                ID_ACTIVITIES => {
                    s.data.auto_activities = value;
                    s.events.push(PreferencesEvent::ToggleActivities(value));
                }
                ID_SOCIAL => {
                    s.data.social_enabled = value;
                    s.events.push(PreferencesEvent::ToggleSocial(value));
                }
                ID_UI_PERCHES => {
                    s.data.ui_perches = value;
                    s.events.push(PreferencesEvent::ToggleUiPerches(value));
                }
                ID_DESKTOP => {
                    s.data.desktop_perches = value;
                    s.events.push(PreferencesEvent::ToggleDesktop(value));
                }
                ID_AUTO_UPDATES => {
                    s.data.auto_updates = value;
                    s.events.push(PreferencesEvent::ToggleAutoUpdates(value));
                }
                ID_AUTO_INSTALL => {
                    s.data.auto_install_updates = value;
                    s.events.push(PreferencesEvent::ToggleAutoInstall(value));
                }
                _ => {
                    s.data.paused = value;
                    s.events.push(PreferencesEvent::TogglePaused(value));
                }
            }
        }
        _ if code == BN_CLICKED && (ID_QUICK_BASE + 1..=ID_QUICK_BASE + 5).contains(&id) => s
            .events
            .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16)),
        _ if code == BN_CLICKED && (ID_QUICK_BASE + 70..=ID_QUICK_BASE + 76).contains(&id) => s
            .events
            .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16)),
        _ if code == BN_CLICKED && (ID_QUICK_BASE + 90..=ID_QUICK_BASE + 99).contains(&id) => s
            .events
            .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16)),
        _ => {}
    }
}
unsafe fn draw_button(s: &WindowState, item: &DRAWITEMSTRUCT) {
    let selected = item.itemState & ODS_SELECTED != 0
        || GetDlgCtrlID(item.hwndItem) == ID_NAV_BASE + s.page as i32;
    let fill = if selected {
        s.accent_brush
    } else {
        s.panel_brush
    };
    FillRect(item.hDC, &item.rcItem, fill);
    FrameRect(item.hDC, &item.rcItem, s.accent_brush);
    if item.itemState & ODS_FOCUS != 0 {
        let mut focus = item.rcItem;
        focus.left += scale(4, s.dpi);
        focus.top += scale(4, s.dpi);
        focus.right -= scale(4, s.dpi);
        focus.bottom -= scale(4, s.dpi);
        DrawFocusRect(item.hDC, &focus);
    }
    SetBkMode(item.hDC, TRANSPARENT as i32);
    SetTextColor(
        item.hDC,
        colorref(if item.itemState & ODS_DISABLED != 0 {
            0xA59D94
        } else if selected {
            DARK_RGB
        } else {
            CREAM_RGB
        }),
    );
    let mut text = [0u16; 128];
    let len = GetWindowTextW(item.hwndItem, text.as_mut_ptr(), text.len() as i32);
    let mut rect = item.rcItem;
    let pad = scale(5, s.dpi);
    rect.left += pad;
    rect.right -= pad;
    let nav = GetDlgCtrlID(item.hwndItem) - ID_NAV_BASE;
    if (0..PAGES.len() as i32).contains(&nav) {
        // Tiny pixel glyphs use GDI rectangles: no emoji font or runtime SVG.
        let pieces: &[(i32, i32, i32, i32)] = match nav {
            0 => &[(1, 1, 6, 6), (9, 1, 6, 6), (1, 9, 6, 6), (9, 9, 6, 6)],
            1 => &[(2, 1, 5, 7), (9, 8, 5, 7)],
            2 => &[(0, 4, 16, 3), (3, 11, 13, 3)],
            3 => &[(1, 1, 5, 5), (10, 1, 5, 5), (0, 8, 7, 7), (9, 8, 7, 7)],
            4 => &[(1, 10, 3, 6), (6, 6, 3, 10), (11, 1, 3, 15)],
            7 => &[(6, 0, 4, 6), (1, 6, 14, 4), (6, 10, 4, 6)],
            5 => &[(3, 1, 3, 14), (6, 3, 3, 10), (9, 5, 3, 6), (12, 7, 3, 2)],
            _ => &[
                (6, 0, 4, 9),
                (2, 6, 4, 3),
                (10, 6, 4, 3),
                (4, 9, 8, 3),
                (0, 14, 16, 2),
            ],
        };
        for &(x, y, w, h) in pieces {
            let left = item.rcItem.left + scale(8 + x, s.dpi);
            let top = item.rcItem.top + scale(7 + y, s.dpi);
            FillRect(
                item.hDC,
                &RECT {
                    left,
                    top,
                    right: left + scale(w, s.dpi),
                    bottom: top + scale(h, s.dpi),
                },
                if selected {
                    s.dark_brush
                } else {
                    GetStockObject(WHITE_BRUSH) as HBRUSH
                },
            );
        }
        rect.left += scale(27, s.dpi);
    }
    DrawTextW(
        item.hDC,
        text.as_ptr(),
        len,
        &mut rect,
        (if (0..PAGES.len() as i32).contains(&nav) {
            DT_LEFT
        } else {
            DT_CENTER
        }) | DT_VCENTER
            | DT_SINGLELINE
            | DT_NOPREFIX
            | DT_END_ELLIPSIS,
    );
}
unsafe fn parse_edit(hwnd: HWND, fallback: f64) -> f64 {
    let mut buf = [0u16; 64];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(fallback)
}
// Always scale from the original logical coordinates. Repeated moves across
// fractional display scales must not cumulatively round the controls.
unsafe fn change_dpi(s: &mut WindowState, dpi: f64, rect: RECT) {
    if dpi != s.dpi {
        let font = make_font(dpi, FW_NORMAL);
        let bold = make_font(dpi, FW_BOLD as i32);
        if font.is_null() || bold.is_null() {
            for f in [font, bold] {
                if !f.is_null() {
                    DeleteObject(f as HGDIOBJ);
                }
            }
            return;
        }
        let old_fonts = [s.font, s.bold_font];
        let ratio = dpi / s.dpi;
        s.font = font;
        s.bold_font = bold;
        s.dpi = dpi;
        s.scroll = scale(s.scroll, ratio);
        for pos in &mut s.page_scroll {
            *pos = scale(*pos, ratio);
        }
        s.page_heights = [0; PAGES.len()];
        for c in &mut s.children {
            [c.x, c.y, c.w, c.h] = c.logical.map(|v| scale(v, dpi));
            if c.page != FIXED {
                s.page_heights[c.page] = s.page_heights[c.page].max(scale(c.logical_bottom, dpi));
            }
            let face = if s.section_headers.contains(&c.hwnd) {
                bold
            } else {
                font
            };
            SendMessageW(c.hwnd, WM_SETFONT, face as usize, 0);
        }
        if let Some(gallery) = s.gallery.as_mut() {
            gallery.set_display(dpi, font);
        }
        for f in old_fonts {
            DeleteObject(f as HGDIOBJ);
        }
    }
    SetWindowPos(
        s.hwnd,
        null_mut(),
        rect.left,
        rect.top,
        rect.right - rect.left,
        rect.bottom - rect.top,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    layout_gallery(s);
    update_scroll(s);
    let pos = s.scroll;
    s.scroll = -1;
    scroll_to(s, pos);
    InvalidateRect(s.hwnd, null(), 1);
}

unsafe fn update_scroll(s: &mut WindowState) {
    s.content_height = s.page_heights[s.page];
    let visible = (s.content_height - s.client_height).max(0);
    let info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: s.content_height.max(0),
        nPage: s.client_height.max(1) as u32,
        nPos: s.scroll,
        nTrackPos: 0,
    };
    SetScrollInfo(s.hwnd, SB_VERT, &info, 1);
    if s.scroll > visible {
        scroll_to(s, visible);
    }
}
unsafe fn scroll(s: &mut WindowState, command: i32, track: i32) {
    let page = (s.client_height - scale(80, s.dpi)).max(scale(36, s.dpi));
    let pos = match command {
        SB_LINEUP => s.scroll - scale(32, s.dpi),
        SB_LINEDOWN => s.scroll + scale(32, s.dpi),
        SB_PAGEUP => s.scroll - page,
        SB_PAGEDOWN => s.scroll + page,
        SB_TOP => 0,
        SB_BOTTOM => s.content_height,
        SB_THUMBPOSITION | SB_THUMBTRACK => track,
        _ => s.scroll,
    };
    scroll_to(s, pos.clamp(0, (s.content_height - s.client_height).max(0)));
}
unsafe fn scroll_to(s: &mut WindowState, pos: i32) {
    if pos == s.scroll {
        return;
    }
    s.scroll = pos;
    for child in &s.children {
        let top = child.y - if child.page == FIXED { 0 } else { pos };
        SetWindowPos(
            child.hwnd,
            null_mut(),
            child.x,
            top,
            child.w,
            child.h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let mut bounds: RECT = std::mem::zeroed();
        GetWindowRect(child.hwnd, &mut bounds);
        let height = bounds.bottom - bounds.top;
        let clip = (scale(100, s.dpi) - top).max(0);
        // Keep clipped controls in the active tab chain. Hiding them makes
        // Shift+Tab skip previous rows after scrolling down.
        let visible = child.page == FIXED || child.page == s.page;
        if child.page != FIXED && visible && clip > 0 {
            let region = CreateRectRgn(0, clip.min(height), child.w, height);
            if SetWindowRgn(child.hwnd, region, 1) == 0 {
                DeleteObject(region as HGDIOBJ);
            }
        } else {
            SetWindowRgn(child.hwnd, null_mut(), 1);
        }
        ShowWindow(child.hwnd, if visible { SW_SHOWNA } else { SW_HIDE });
    }
    let info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as u32,
        fMask: SIF_POS,
        nMin: 0,
        nMax: 0,
        nPage: 0,
        nPos: s.scroll,
        nTrackPos: 0,
    };
    SetScrollInfo(s.hwnd, SB_VERT, &info, 1);
}

unsafe fn select_page(s: &mut WindowState, page: usize) {
    if page >= s.page_heights.len() {
        return;
    }
    // Commit a spacing edit via its existing focus-loss handler before hiding it.
    SetFocus(GetDlgItem(s.hwnd, ID_NAV_BASE + page as i32));
    s.page_scroll[s.page] = s.scroll.max(0);
    s.page = page;
    s.wheel_remainder = 0;
    layout_gallery(s);
    let pos = s.page_scroll[page].min((s.page_heights[page] - s.client_height).max(0));
    s.scroll = -1;
    scroll_to(s, pos);
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_active(page == 5 && IsWindowVisible(s.hwnd) != 0);
    }

    EnableWindow(s.pet_combo, i32::from(matches!(page, 0 | 3 | 5 | ACTIONS)));
    set_text(
        s.scope_label,
        match page {
            0 => crate::language::text(
                "Color applies to the selected pet. Size and visibility apply to all.",
                "Цвет — выбранному питомцу. Масштаб и видимость — всем.",
            ),
            ACTIONS => crate::language::text(
                "Actions control the selected pet. Group games need a friend.",
                "Команды — выбранному питомцу. Для игр нужен друг.",
            ),
            1 => crate::language::text(
                "Frequency and intensity apply to all pets.",
                "Частота и интенсивность общие для всей компании.",
            ),
            3 => crate::language::text(
                "Rename a pet or save a group of friends.",
                "Здесь можно переименовать питомца или сохранить компанию.",
            ),
            5 => crate::language::text(
                "The selected pet will play the animation.",
                "Анимацию выполнит выбранный питомец.",
            ),
            _ => {
                crate::language::text("Settings for all pets", "Общие настройки для всех питомцев")
            }
        },
    );
    update_scroll(s);
    for &(id, _) in &PAGES {
        InvalidateRect(GetDlgItem(s.hwnd, ID_NAV_BASE + id as i32), null(), 1);
    }
    InvalidateRect(s.hwnd, null(), 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_switch_rebuilds_labels_and_keeps_bilingual_gallery_search() {
        use crate::language::{self, Language};
        for (from, to, expected) in [
            (Language::English, Language::Russian, "Actions"),
            (Language::Russian, Language::English, "Действия"),
        ] {
            language::set(from);
            let mut panel = PreferencesWindow::new().unwrap();
            unsafe {
                select_page(&mut panel.state, 4);
                let language = GetDlgItem(panel.hwnd, ID_LANGUAGE);
                let button = GetDlgItem(panel.hwnd, ID_NAV_BASE + ACTIONS as i32);
                let mut title = [0u16; 64];
                let n = GetWindowTextW(button, title.as_mut_ptr(), 64);
                assert_eq!(String::from_utf16_lossy(&title[..n as usize]), expected);
                assert_eq!(
                    SendMessageW(language, CB_GETCURSEL, 0, 0),
                    isize::from(from == Language::Russian)
                );
                SendMessageW(
                    language,
                    CB_SETCURSEL,
                    usize::from(to == Language::Russian),
                    0,
                );
                SendMessageW(
                    panel.hwnd,
                    WM_COMMAND,
                    ((CBN_SELCHANGE as usize) << 16) | ID_LANGUAGE as usize,
                    language as isize,
                );
                assert_eq!(panel.poll(), vec![PreferencesEvent::SetLanguage(to)]);
                for query in ["dumbbell", "гантель"] {
                    filter_activities(&mut panel.state, query);
                    assert_eq!(panel.state.activity_items, vec![44]); // the barbell
                }
            }
        }
        language::set(Language::English);
    }
    #[test]
    fn moving_between_monitor_scales_reflows_existing_controls_without_drift() {
        let panel = PreferencesWindow::new().unwrap();
        unsafe {
            let selected = panel.state.gallery.as_ref().unwrap().selected();
            for dpi in [120usize, 192, 96, 144, 120] {
                let factor = dpi as f64 / 96.0;
                let bounds = RECT {
                    left: 0,
                    top: 0,
                    right: scale(850, factor),
                    bottom: scale(640, factor),
                };
                SendMessageW(
                    panel.hwnd,
                    WM_DPICHANGED,
                    dpi | (dpi << 16),
                    &bounds as *const _ as isize,
                );
                assert_eq!(panel.state.dpi, factor);
                let gallery = panel
                    .state
                    .children
                    .iter()
                    .find(|c| c.hwnd == panel.state.activity_gallery)
                    .unwrap();
                assert_eq!(
                    (gallery.x, gallery.y),
                    (scale(220, factor), scale(292, factor))
                );
                assert_eq!(panel.state.gallery.as_ref().unwrap().selected(), selected);
                assert_eq!(
                    SendMessageW(panel.state.pet_combo, WM_GETFONT, 0, 0),
                    panel.state.font as isize
                );
                // The OS may clamp the suggested size to the test display.
                let mut client: RECT = std::mem::zeroed();
                GetClientRect(panel.hwnd, &mut client);
                assert_eq!(panel.state.client_height, client.bottom);
                assert_eq!(
                    gallery.w,
                    (client.right - scale(220, factor) - scale(20, factor)).max(scale(180, factor))
                );
            }
        }
    }
    #[test]
    fn sidebar_order_matches_keyboard_navigation_in_both_directions() {
        let panel = PreferencesWindow::new().unwrap();
        let mut current = 0;
        for (row, &(id, _)) in PAGES.iter().enumerate() {
            assert_eq!(current, id);
            let child = panel
                .state
                .children
                .iter()
                .find(|c| unsafe { GetDlgCtrlID(c.hwnd) == ID_NAV_BASE + id as i32 })
                .unwrap();
            assert_eq!(child.y, scale(108 + row as i32 * 34, panel.state.dpi));
            current = adjacent_page(id, false);
            assert_eq!(adjacent_page(current, true), id);
        }
        assert_eq!(current, 0);
    }
    #[test]
    fn every_settings_page_has_non_overlapping_controls() {
        let panel = PreferencesWindow::new().unwrap();
        for page in (0..panel.state.page_heights.len()).chain([FIXED]) {
            let children: Vec<_> = panel
                .state
                .children
                .iter()
                .filter(|child| child.page == page)
                .collect();
            for (i, first) in children.iter().enumerate() {
                for second in &children[i + 1..] {
                    unsafe {
                        let mut a: RECT = std::mem::zeroed();
                        let mut b: RECT = std::mem::zeroed();
                        GetWindowRect(first.hwnd, &mut a);
                        GetWindowRect(second.hwnd, &mut b);
                        let overlap_w = a.right.min(b.right) - a.left.max(b.left);
                        let overlap_h = a.bottom.min(b.bottom) - a.top.max(b.top);
                        assert!(
                            overlap_w <= 1 || overlap_h <= 1,
                            "page {page}: controls {} and {} overlap by {overlap_w}×{overlap_h}",
                            GetDlgCtrlID(first.hwnd),
                            GetDlgCtrlID(second.hwnd)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn company_limit_validation_and_delete_dispatch() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
            let delete = GetDlgItem(panel.hwnd, ID_DELETE_SET);
            panel.sync(PreferencesState::default());
            assert_eq!(
                windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
                0
            );
            set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "   ");
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert!(panel.state.events.is_empty());
            let mut message = [0u16; 128];
            assert!(GetWindowTextW(panel.state.company_status, message.as_mut_ptr(), 128) > 0);
            panel.sync(PreferencesState {
                company_names: (0..8).map(|i| format!("Набор {i}")).collect(),
                ..PreferencesState::default()
            });
            assert_ne!(
                windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
                0
            );
            set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Девятый");
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert!(panel.state.events.is_empty());
            let n = GetWindowTextW(panel.state.company_status, message.as_mut_ptr(), 128);
            assert!(String::from_utf16_lossy(&message[..n as usize]).contains('8'));
            set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Набор 0");
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::SaveCompany("Набор 0".into()))
            );
            handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::DeleteCompany(0))
            );
        }
    }
    #[test]
    fn company_save_selects_the_saved_group_once() {
        let mut panel = PreferencesWindow::new().unwrap();
        let mut state = PreferencesState {
            company_names: vec!["First".into()],
            ..PreferencesState::default()
        };
        unsafe {
            let sets = GetDlgItem(panel.hwnd, ID_SET_COMBO);
            let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
            let load = GetDlgItem(panel.hwnd, ID_LOAD_SET);
            panel.sync(state.clone());
            for _ in 0..2 {
                // Saving a new group appends it; replacing it keeps the same labels.
                SendMessageW(sets, CB_SETCURSEL, 0, 0);
                set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Team");
                handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
                assert_eq!(
                    panel.poll(),
                    vec![PreferencesEvent::SaveCompany("Team".into())]
                );
                state.company_names = vec!["First".into(), "Team".into()];
                panel.sync(state.clone());
                handle_command(&mut panel.state, ID_LOAD_SET as usize, load as isize);
                assert_eq!(panel.poll(), vec![PreferencesEvent::LoadCompany(1)]);
            }
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
            panel.sync(state);
            assert_eq!(SendMessageW(sets, CB_GETCURSEL, 0, 0), 0);
        }
    }
    #[test]
    fn company_delete_does_not_retarget_another_group() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            let delete = GetDlgItem(panel.hwnd, ID_DELETE_SET);
            panel.sync(PreferencesState {
                company_names: vec!["First".into(), "Second".into()],
                ..PreferencesState::default()
            });
            handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
            let sets = GetDlgItem(panel.hwnd, ID_SET_COMBO);
            assert_eq!(SendMessageW(sets, CB_GETCURSEL, 0, 0), -1);
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
            handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::DeleteCompany(0)]);
            panel.sync(PreferencesState {
                company_names: vec!["Second".into()],
                ..PreferencesState::default()
            });
            assert_eq!(
                windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
                0
            );
            handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
            assert!(panel.poll().is_empty());
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
            handle_command(
                &mut panel.state,
                ID_SET_COMBO as usize | ((CBN_SELCHANGE as usize) << 16),
                sets as isize,
            );
            assert_ne!(
                windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
                0
            );
            handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::DeleteCompany(0)]);
        }
    }
    #[test]
    fn company_names_reject_oversized_unicode_without_overwriting_a_prefix() {
        let mut panel = PreferencesWindow::new().unwrap();
        let name = "\u{1f43e}".repeat(64);
        panel.sync(PreferencesState {
            company_names: vec![name.clone()],
            ..PreferencesState::default()
        });
        unsafe {
            let edit = GetDlgItem(panel.hwnd, ID_SET_NAME);
            let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
            set_text(edit, &format!("{name}X"));
            assert_eq!(GetWindowTextLengthW(edit), 129);
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert!(
                panel.poll().is_empty(),
                "must not overwrite the matching prefix"
            );

            set_text(GetDlgItem(panel.hwnd, ID_NAME_EDIT), &format!("{name}X"));
            handle_command(
                &mut panel.state,
                ID_RENAME_PET as usize,
                GetDlgItem(panel.hwnd, ID_RENAME_PET) as isize,
            );
            assert!(panel.poll().is_empty());

            set_text(edit, &name);
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::SaveCompany(name)]);
        }
    }
    #[test]
    fn names_and_companies_dispatch_control_values() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            set_text(GetDlgItem(panel.hwnd, ID_NAME_EDIT), "Рыжик");
            handle_command(
                &mut panel.state,
                ID_RENAME_PET as usize,
                GetDlgItem(panel.hwnd, ID_RENAME_PET) as isize,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::RenamePet("Рыжик".into()))
            );
            set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Друзья");
            handle_command(
                &mut panel.state,
                ID_SAVE_SET as usize,
                GetDlgItem(panel.hwnd, ID_SAVE_SET) as isize,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::SaveCompany("Друзья".into()))
            );
            panel.sync(PreferencesState {
                company_names: vec!["Друзья".into()],
                ..PreferencesState::default()
            });
            handle_command(
                &mut panel.state,
                ID_LOAD_SET as usize,
                GetDlgItem(panel.hwnd, ID_LOAD_SET) as isize,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::LoadCompany(0))
            );
        }
    }
    #[test]
    fn pacing_quiet_checkbox_is_bilingual_and_does_not_overwrite_presets() {
        use crate::language::{self, Language};
        let previous = language::current();
        for (lang, prefix) in [
            (Language::English, "Quiet mode"),
            (Language::Russian, "Тихий режим"),
        ] {
            language::set(lang);
            let mut panel = PreferencesWindow::new().unwrap();
            unsafe {
                select_page(&mut panel.state, 1);
                let control = GetDlgItem(panel.hwnd, ID_QUIET_MODE);
                assert!(!control.is_null());
                let mut title = [0u16; 120];
                let n = GetWindowTextW(control, title.as_mut_ptr(), 120);
                assert!(String::from_utf16_lossy(&title[..n as usize]).starts_with(prefix));
                assert_eq!(SendMessageW(control, BM_GETCHECK, 0, 0), 0);
                for enabled in [true, false] {
                    SendMessageW(control, BM_SETCHECK, usize::from(enabled), 0);
                    SendMessageW(
                        panel.hwnd,
                        WM_COMMAND,
                        ID_QUIET_MODE as usize,
                        control as isize,
                    );
                    assert_eq!(panel.poll(), [PreferencesEvent::ToggleQuietMode(enabled)]);
                    assert_eq!(panel.state.data.quiet_mode, enabled);
                    assert_eq!(panel.state.data.frequencies, Frequencies::default());
                    assert!(!panel.state.data.paused);
                }
                let calm = GetDlgItem(panel.hwnd, ID_PRESET_BASE);
                SendMessageW(
                    panel.hwnd,
                    WM_COMMAND,
                    ID_PRESET_BASE as usize,
                    calm as isize,
                );
                assert_eq!(
                    panel.poll(),
                    [PreferencesEvent::SetFrequencies(Frequencies::uniform(25))]
                );
            }
        }
        language::set(previous);
    }

    #[test]
    fn distinct_colors_button_dispatches_only_on_click() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            let control = GetDlgItem(panel.hwnd, ID_DISTINCT_COLORS);
            assert!(!control.is_null());
            handle_command(
                &mut panel.state,
                ID_DISTINCT_COLORS as usize | ((BN_SETFOCUS as usize) << 16),
                control as isize,
            );
            assert!(panel.state.events.is_empty());
            handle_command(
                &mut panel.state,
                ID_DISTINCT_COLORS as usize,
                control as isize,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::RunAction(189))
            );
        }
    }
    #[test]
    fn tab_focus_scrolls_commands_into_view_without_running_them() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            SetWindowPos(
                panel.hwnd,
                null_mut(),
                0,
                0,
                scale(850, panel.state.dpi),
                scale(420, panel.state.dpi),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            select_page(&mut panel.state, ACTIONS);
            let button = GetDlgItem(panel.hwnd, ID_QUICK_BASE + 99);
            handle_command(
                &mut panel.state,
                (ID_QUICK_BASE + 99) as usize | ((BN_SETFOCUS as usize) << 16),
                button as isize,
            );
            assert!(panel.state.scroll > 0);
            assert!(panel.state.events.is_empty());
            handle_command(
                &mut panel.state,
                (ID_QUICK_BASE + 99) as usize,
                button as isize,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::RunAction(99))
            );
        }
    }
    #[test]
    fn gallery_search_keeps_literal_hits_for_all_titles_and_substrings() {
        for spec in &CATALOG {
            for title in [spec.title_ru, spec.title_en] {
                let shown = spec.id.shown().index();
                assert!(matching_activities(title).contains(&shown), "{title}");
            }
        }
        let has_title = |title: &str| {
            matching_activities("es")
                .iter()
                .any(|&id| CATALOG[id].title_en == title)
        };
        assert!(has_title("Growing a plant")); // It took in the "Tiny trees".
        assert!(!has_title("Welcome sign")); // "es" only spans the space in "welcomesign".
    }

    #[test]
    fn gallery_search_accepts_common_spellings_without_playing_a_scene() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            select_page(&mut panel.state, 5);
            let search = GetDlgItem(panel.hwnd, ID_ACTIVITY_SEARCH);
            for (query, title) in [
                ("зеленый щит", "Green shield"),
                ("ЗЕЛЁНЫЙ щит", "Green shield"),
                ("  nature  зеленый    лист ", "Green leaf"),
                // Names of merged scenes lead to the scene that took them in.
                ("пузырек мыслей", "Light bulb idea"),
                ("on-screen note", "Error window"),
                ("onscreen note", "Error window"),
                ("checkmark", "Green check mark"),
                ("lightbulb", "Light bulb idea"),
            ] {
                set_text(search, query);
                let expected = CATALOG
                    .iter()
                    .position(|item| item.title_en == title)
                    .unwrap();
                assert_eq!(panel.state.activity_items, vec![expected], "{query}");
                assert_eq!(
                    panel.state.gallery.as_ref().unwrap().selected(),
                    Some(expected)
                );
            }
            assert!(panel.poll().is_empty());
        }
    }
    #[test]
    fn clearing_gallery_search_restores_all_cards_without_playing_a_scene() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            select_page(&mut panel.state, 5);
            let search = GetDlgItem(panel.hwnd, ID_ACTIVITY_SEARCH);
            let clear = GetDlgItem(panel.hwnd, ID_CLEAR_SEARCH);
            set_text(search, "гантель");
            assert_eq!(panel.state.activity_items.len(), 1);
            assert_eq!(GetWindowLongW(clear, GWL_STYLE) as u32 & WS_DISABLED, 0);
            SendMessageW(clear, BM_CLICK, 0, 0);
            assert_eq!(GetWindowTextLengthW(search), 0);
            assert_ne!(GetWindowLongW(clear, GWL_STYLE) as u32 & WS_DISABLED, 0);
            assert_eq!(
                panel.state.activity_items.len(),
                activities::visible().count()
            );
            assert!(panel.poll().is_empty());
        }
    }
    #[test]
    fn gallery_replay_precedes_a_pet_switch_in_the_same_frame() {
        let mut panel = PreferencesWindow::new().unwrap();
        panel.sync(PreferencesState {
            pet_ids: vec![1, 2],
            pet_names: vec!["First".into(), "Second".into()],
            ..PreferencesState::default()
        });
        unsafe {
            filter_activities(&mut panel.state, "green shield");
            let first = panel.state.gallery.as_ref().unwrap().selected().unwrap();
            SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x0D, 0);
            let combo = panel.state.pet_combo;
            SendMessageW(combo, CB_SETCURSEL, 1, 0);
            SendMessageW(
                panel.hwnd,
                WM_COMMAND,
                ID_PET as usize | ((CBN_SELCHANGE as usize) << 16),
                combo as LPARAM,
            );
            filter_activities(&mut panel.state, "globe");
            let second = panel.state.gallery.as_ref().unwrap().selected().unwrap();
            SendMessageW(GetDlgItem(panel.hwnd, ID_RUN_ACTIVITY), BM_CLICK, 0, 0);
            assert_eq!(
                panel.poll(),
                vec![
                    PreferencesEvent::RunAction(100 + first as u16),
                    PreferencesEvent::SelectPet(2),
                    PreferencesEvent::RunAction(100 + second as u16),
                ]
            );
            assert!(panel.poll().is_empty());
        }
    }

    #[test]
    fn gallery_keyboard_launches_the_filtered_catalog_item() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            filter_activities(&mut panel.state, "гантель");
            assert_eq!(panel.state.gallery.as_ref().unwrap().item_count(), 1);
            let id = panel.state.gallery.as_ref().unwrap().selected().unwrap();
            SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x0D, 0);
            assert_eq!(
                panel.poll(),
                vec![PreferencesEvent::RunAction(100 + id as u16)]
            );
            filter_activities(&mut panel.state, "");
            SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x23, 0);
            assert_eq!(
                panel.state.gallery.as_ref().unwrap().selected(),
                activities::visible().last().map(|spec| spec.id.index())
            );
            SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x24, 0);
            assert_eq!(panel.state.gallery.as_ref().unwrap().selected(), Some(0));
        }
    }
    #[test]
    fn filtered_activity_runs_catalog_identity_and_empty_search_is_safe() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            let target = activities::visible().last().unwrap().id.index();
            filter_activities(&mut panel.state, CATALOG[target].title_ru);
            assert!(panel.state.activity_items.contains(&target));
            panel.state.gallery.as_mut().unwrap().select(target);
            handle_command(&mut panel.state, ID_RUN_ACTIVITY as usize, 0);
            assert_eq!(
                panel.poll(),
                vec![PreferencesEvent::RunAction(100 + target as u16)]
            );
            filter_activities(&mut panel.state, "zzzz-no-such-activity");
            assert!(panel.state.activity_items.is_empty());
            assert_ne!(
                GetWindowLongW(GetDlgItem(panel.hwnd, ID_RUN_ACTIVITY), GWL_STYLE) as u32
                    & WS_DISABLED,
                0
            );
            handle_command(&mut panel.state, ID_RUN_ACTIVITY as usize, 0);
            assert!(panel.poll().is_empty());
            filter_activities(&mut panel.state, "");
            assert_eq!(
                panel.state.activity_items.len(),
                activities::visible().count()
            );
        }
    }
    #[test]
    fn page_scroll_scope_and_global_pause_work_across_sections() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            SetWindowPos(
                panel.hwnd,
                null_mut(),
                0,
                0,
                scale(850, panel.state.dpi),
                scale(420, panel.state.dpi),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            select_page(&mut panel.state, 1);
            scroll_to(&mut panel.state, 60);
            select_page(&mut panel.state, 4);
            assert_ne!(
                GetWindowLongW(panel.state.pet_combo, GWL_STYLE) as u32 & WS_DISABLED,
                0
            );
            select_page(&mut panel.state, 1);
            assert_eq!(panel.state.scroll, 60);
            select_page(&mut panel.state, ACTIONS);
            assert_eq!(
                GetWindowLongW(panel.state.pet_combo, GWL_STYLE) as u32 & WS_DISABLED,
                0
            );
            handle_command(&mut panel.state, ID_PAUSE_ALL as usize, 0);
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::TogglePaused(true))
            );
            assert_eq!(
                SendMessageW(GetDlgItem(panel.hwnd, ID_PAUSED), BM_GETCHECK, 0, 0),
                BST_CHECKED as isize
            );
            handle_command(&mut panel.state, ID_PAUSE_ALL as usize, 0);
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::TogglePaused(false))
            );
        }
    }
    #[test]
    fn invalid_spacing_text_is_not_silently_saved_or_clamped() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            for invalid in ["", "oops", "513", "NaN", "1e999"] {
                set_text(panel.state.min_edit, "30");
                set_text(panel.state.max_edit, invalid);
                handle_command(
                    &mut panel.state,
                    ID_MAX_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                    0,
                );
                assert!(panel.poll().is_empty(), "invalid gap: {invalid}");
            }
        }
    }
    #[test]
    fn earlier_rows_remain_in_the_tab_chain_after_scrolling() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            select_page(&mut panel.state, 3);
            scroll_to(&mut panel.state, 300);
            let first = GetDlgItem(panel.hwnd, ID_ADD_PET);
            assert_ne!(GetWindowLongW(first, GWL_STYLE) as u32 & WS_VISIBLE, 0);
            let region = CreateRectRgn(0, 0, 0, 0);
            assert_eq!(GetWindowRgn(first, region), NULLREGION);
            DeleteObject(region as HGDIOBJ);
            handle_command(
                &mut panel.state,
                ID_ADD_PET as usize | ((BN_SETFOCUS as usize) << 16),
                first as LPARAM,
            );
            assert!(panel.state.scroll <= scale(40, panel.state.dpi));
            assert!(panel.poll().is_empty());
        }
    }
    #[test]
    fn high_resolution_wheel_scrolls_by_lines_not_whole_pages() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            SetWindowPos(
                panel.hwnd,
                null_mut(),
                0,
                0,
                scale(850, panel.state.dpi),
                scale(420, panel.state.dpi),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            select_page(&mut panel.state, 3);
            let wheel = |delta: i16| {
                SendMessageW(panel.hwnd, WM_MOUSEWHEEL, (delta as u16 as usize) << 16, 0);
            };
            wheel(-60);
            assert_eq!(panel.state.scroll, 0);
            wheel(-60);
            assert_eq!(panel.state.scroll, scale(48, panel.state.dpi));
            wheel(120);
            assert_eq!(panel.state.scroll, 0);
        }
    }
    #[test]
    fn decimal_comma_is_supported_and_unchanged_spacing_is_not_rewritten() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            set_text(panel.state.min_edit, "24,5");
            set_text(panel.state.max_edit, "72");
            for _ in 0..2 {
                handle_command(
                    &mut panel.state,
                    ID_MIN_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                    0,
                );
            }
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetSpacing(24.5, 72.0)]);
        }
    }
    #[test]
    fn invalid_spacing_does_not_dispatch_unusable_settings() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            set_text(panel.state.min_edit, "200");
            set_text(panel.state.max_edit, "100");
            handle_command(
                &mut panel.state,
                ID_MIN_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                0,
            );
            assert!(panel.state.events.is_empty());
            assert_eq!(panel.state.data.min_gap, 24.0);
            set_text(panel.state.max_edit, "240");
            handle_command(
                &mut panel.state,
                ID_MAX_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                0,
            );
            assert_eq!(
                panel.state.events.pop(),
                Some(PreferencesEvent::SetSpacing(200.0, 240.0))
            );
        }
    }
    #[test]
    fn preferences_has_embedded_small_and_big_window_icons() {
        let panel = PreferencesWindow::new().unwrap();
        unsafe {
            assert!(!panel.state.small_icon.is_null());
            assert!(!panel.state.big_icon.is_null());
            assert_eq!(
                SendMessageW(panel.hwnd, WM_GETICON, ICON_SMALL as usize, 0),
                panel.state.small_icon as isize
            );
            assert_eq!(
                SendMessageW(panel.hwnd, WM_GETICON, ICON_BIG as usize, 0),
                panel.state.big_icon as isize
            );
        }
    }
    #[test]
    fn pages_hide_other_controls_keep_header_fixed_and_preserve_values() {
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            let visible = |h| GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0;
            assert!(visible(panel.state.color_swatch));
            assert!(!visible(panel.state.fps_combo));
            let mut before: RECT = std::mem::zeroed();
            GetWindowRect(panel.state.pet_combo, &mut before);
            select_page(&mut panel.state, 4);
            assert!(visible(panel.state.fps_combo));
            assert!(!visible(panel.state.color_swatch));
            assert!(visible(panel.state.pet_combo));
            select_page(&mut panel.state, 3);
            set_text(panel.state.min_edit, "40");
            select_page(&mut panel.state, 6);
            select_page(&mut panel.state, 3);
            assert_eq!(parse_edit(panel.state.min_edit, 0.0), 40.0);
            scroll_to(&mut panel.state, 50);
            let mut after: RECT = std::mem::zeroed();
            GetWindowRect(panel.state.pet_combo, &mut after);
            assert_eq!(before.top, after.top);
        }
    }
    #[test]
    fn size_slider_applies_three_hundred_percent_and_resets_without_duplicate_events() {
        let mut panel = PreferencesWindow::new().unwrap();
        panel.sync(PreferencesState {
            scale: 1.15,
            autostart: true,
            hide_fullscreen: false,
            ..PreferencesState::default()
        });
        unsafe {
            let slider = panel.state.scale_slider;
            assert_eq!(SendMessageW(slider, WM_USER, 0, 0), 8);
            SendMessageW(slider, TBM_SETPOS, 1, 45);
            SendMessageW(
                panel.hwnd,
                WM_HSCROLL,
                TB_THUMBTRACK as usize,
                slider as LPARAM,
            );
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetScale(3.0)]);
            SendMessageW(
                panel.hwnd,
                WM_HSCROLL,
                TB_ENDTRACK as usize,
                slider as LPARAM,
            );
            assert!(panel.poll().is_empty());
            handle_command(&mut panel.state, ID_RESET_SCALE as usize, 0);
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetScale(1.0)]);
            assert_eq!(SendMessageW(slider, WM_USER, 0, 0), 5);
            assert_eq!(
                SendMessageW(GetDlgItem(panel.hwnd, ID_AUTOSTART), BM_GETCHECK, 0, 0),
                BST_CHECKED as isize
            );
            assert_eq!(
                SendMessageW(
                    GetDlgItem(panel.hwnd, ID_HIDE_FULLSCREEN),
                    BM_GETCHECK,
                    0,
                    0
                ),
                0
            );
            for (id, event) in [
                (ID_AUTOSTART, PreferencesEvent::ToggleAutostart(false)),
                (
                    ID_HIDE_FULLSCREEN,
                    PreferencesEvent::ToggleHideFullscreen(true),
                ),
            ] {
                let control = GetDlgItem(panel.hwnd, id);
                SendMessageW(
                    control,
                    BM_SETCHECK,
                    if id == ID_AUTOSTART { 0 } else { 1 },
                    0,
                );
                handle_command(&mut panel.state, id as usize, control as LPARAM);
                assert_eq!(panel.poll(), vec![event]);
            }
        }
    }
    #[test]
    fn custom_fps_can_be_reselected_after_a_preset() {
        let mut panel = PreferencesWindow::new().unwrap();
        let fps = panel.state.fps_combo;
        let change = ID_FPS as usize | ((CBN_SELCHANGE as usize) << 16);
        unsafe {
            for custom in [75, 90] {
                panel.sync(PreferencesState {
                    fps: custom,
                    ..PreferencesState::default()
                });
                assert_eq!(SendMessageW(fps, CB_GETCOUNT, 0, 0), 6);
                SendMessageW(fps, CB_SETCURSEL, 1, 0);
                handle_command(&mut panel.state, change, fps as isize);
                assert_eq!(panel.poll(), vec![PreferencesEvent::SetFps(60)]);
                panel.sync(PreferencesState::default());
                SendMessageW(fps, CB_SETCURSEL, 5, 0);
                handle_command(&mut panel.state, change, fps as isize);
                assert_eq!(panel.poll(), vec![PreferencesEvent::SetFps(custom)]);
                SendMessageW(fps, CB_SETCURSEL, usize::MAX, 0);
                handle_command(&mut panel.state, change, fps as isize);
                assert!(panel.poll().is_empty());
            }
        }
    }
    #[test]
    fn real_controls_represent_preferences_and_scroll_more_than_once() {
        let mut panel = PreferencesWindow::new().unwrap();
        panel.sync(PreferencesState {
            pet_ids: vec![1, 4, 7],
            selected_pet_id: 7,
            fps: 120,
            intensity: 80,
            show_bubbles: true,
            ..PreferencesState::default()
        });
        unsafe {
            assert_eq!(SendMessageW(panel.state.pet_combo, CB_GETCOUNT, 0, 0), 3);
            assert_eq!(SendMessageW(panel.state.pet_combo, CB_GETCURSEL, 0, 0), 2);
            assert_eq!(SendMessageW(panel.state.fps_combo, CB_GETCURSEL, 0, 0), 2);
            assert_eq!(
                panel.state.gallery.as_ref().unwrap().item_count(),
                activities::visible().count()
            );
            assert!(
                GetDlgItem(panel.hwnd, 110).is_null(),
                "old mood bar control"
            );
            // TBM_GETPOS is WM_USER (not exported by this windows-sys version).
            assert_eq!(SendMessageW(panel.state.intensity, WM_USER, 0, 0), 80);
            assert_eq!(
                SendMessageW(GetDlgItem(panel.hwnd, ID_BUBBLES), BM_GETCHECK, 0, 0),
                BST_CHECKED as isize
            );
            panel.sync(PreferencesState {
                show_bubbles: false,
                ..PreferencesState::default()
            });
            assert_eq!(
                SendMessageW(GetDlgItem(panel.hwnd, ID_BUBBLES), BM_GETCHECK, 0, 0),
                0
            );
            panel.sync(PreferencesState {
                fps: 90,
                ..PreferencesState::default()
            });
            assert_eq!(SendMessageW(panel.state.fps_combo, CB_GETCURSEL, 0, 0), 5);
            let child = panel.state.color_swatch;
            scroll_to(&mut panel.state, 100);
            let mut first: RECT = std::mem::zeroed();
            GetWindowRect(child, &mut first);
            scroll_to(&mut panel.state, 200);
            let mut second: RECT = std::mem::zeroed();
            GetWindowRect(child, &mut second);
            assert_eq!(second.top - first.top, -100);
        }
    }
}
