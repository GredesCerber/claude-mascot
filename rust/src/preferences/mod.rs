//! Modeless native preferences window. It owns only controls and a small event
//! queue; the application frame loop remains the sole message pump.
//!
//! A page is a list of controls (`pages`, `spec`), made anew after every
//! change, and `controls` changes the window only where the list differs. So the
//! width of the window, the scale of the monitor, the language and the number
//! of pets all go the same way, and an edit keeps its text and focus.
use crate::activities::{self, CATALOG};
use crate::animation_gallery::{AnimationGallery, CHANGED as GALLERY_CHANGED};
use crate::gdi::{colorref, fill, font, high_contrast, text, text_height, text_width, Picture};
use crate::menu::command as cmd;
use crate::platform::{last_error, wide};
use crate::settings::Frequencies;
use crate::visual_styles::VisualStyles;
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
    EnableWindow, GetActiveWindow, GetCapture, GetFocus, GetKeyState, SetFocus, VK_CONTROL,
    VK_SHIFT, VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

mod commands;
mod controls;
mod gallery;
mod model;
mod pages;
mod paint;
mod spec;
#[cfg(test)]
mod tests;
mod window_proc;

use commands::*;
use controls::*;
use gallery::*;
use model::{Habit, CHARACTERS, HABITS};
pub use model::{PreferencesEvent, PreferencesState, UpdateStatus};
use pages::*;
use paint::*;
use spec::*;
use window_proc::*;

const FRAME_CLASS: &str = "ClaudeMascotPrefs";
const PANEL_CLASS: &str = "ClaudeMascotPrefsPage";
/// Width of the bar with the sections.
const BAR_W: i32 = 206;

/// Lay the window out anew.
const REFRESH: u32 = WM_APP + 1;
/// Ask for how long the pets shall rest.
const ASK_HOW_LONG: u32 = WM_APP + 2;
// Not in windows-sys; from winuser.h.
const BM_SETDONTCLICK: u32 = 0xF8;
const TBM_GETPOS: u32 = WM_USER;

const ID_SCALE: i32 = 102;
const ID_RESET_SCALE: i32 = 106;
const ID_HIDE_FULLSCREEN: i32 = 107;
const ID_AUTOSTART: i32 = 108;
const ID_REACTIONS: i32 = 112;
const ID_DESKTOP: i32 = 115;
const ID_AUTO_UPDATES: i32 = 117;
const ID_AUTO_INSTALL: i32 = 118;
const ID_UI_PERCHES: i32 = 119;
const ID_DISTINCT_COLORS: i32 = 122;
const ID_AVOID_TYPING: i32 = 124;
const ID_MIN_GAP: i32 = 125;
const ID_MAX_GAP: i32 = 126;
const ID_WINTER_HATS: i32 = 127;
const ID_GALLERY: i32 = 130;
const ID_RANDOM: i32 = 131;
const ID_SEARCH: i32 = 132;
// A button with this offset runs the menu command of the same number.
const ID_QUICK_BASE: i32 = 140;
const ID_ADD_PET: i32 = 2020;
const ID_REMOVE_PET: i32 = 2021;
const ID_RETURN_ALL: i32 = 2022;
const ID_RETURN_PET: i32 = 2023;
const ID_NAME_EDIT: i32 = 2024;
const ID_SET_NAME: i32 = 2025;
const ID_SAVE_SET: i32 = 2026;
const ID_CANCEL_SET: i32 = 2027;
const ID_NEW_SET: i32 = 2028;
const ID_DELETE_SET: i32 = 2029;
const ID_KEEP_SET: i32 = 2030;
const ID_OWN_COLOR: i32 = 2031;
// Rows of controls: the first number, then one by one.
const ID_CARD: i32 = 2100;
const ID_SWATCH: i32 = 2110;
const ID_LOAD_SET: i32 = 2120;
const ID_ASK_DELETE: i32 = 2130;
const ID_WHO: i32 = 2140;
const ID_PRESET: i32 = 2150;
const ID_SPACING: i32 = 2160;
const ID_LANGUAGE: i32 = 2170;
const ID_SMOOTHNESS: i32 = 2180;
const ID_FPS: i32 = 2190;
/// Ten numbers for each habit.
const ID_HABIT: i32 = 2200;
const ID_NAV_BASE: i32 = 3000;
const ID_REST: i32 = 3100;
/// Words that are only read.
const ID_LABELS: i32 = 4000;

static PREFERENCES_HWND: AtomicIsize = AtomicIsize::new(0);

struct WindowState {
    hwnd: HWND,
    panel: HWND,
    data: PreferencesState,
    view: View,
    events: Vec<PreferencesEvent>,
    fonts: Fonts,
    colors: Colors,
    /// The bar at the left and the page.
    bar: Vec<Control>,
    items: Vec<Control>,
    gallery: Option<AnimationGallery>,
    plates: Vec<(Plate, [i32; 4])>,
    page_height: i32,
    panel_height: i32,
    scrolls: [i32; PAGE_COUNT],
    wheel_remainder: i32,
    /// What had the focus when the page was last scrolled for it.
    focus: HWND,
    asked_name: Option<String>,
    asked_delete: Option<usize>,
    new_fonts: bool,
    /// Edits show other values now, even where the user stands.
    replace_edits: bool,
    /// The page stands elsewhere than its controls.
    moved: bool,
    built: bool,
    small_icon: HICON,
    big_icon: HICON,
}
impl WindowState {
    fn scroll(&self) -> i32 {
        self.scrolls[self.view.page]
    }
}

pub struct PreferencesWindow {
    hwnd: HWND,
    state: Box<WindowState>,
}
impl PreferencesWindow {
    pub fn new() -> Result<Self, String> {
        ensure_classes()?;
        let mut state = Box::new(WindowState {
            hwnd: null_mut(),
            panel: null_mut(),
            data: PreferencesState::default(),
            view: View::default(),
            events: Vec::new(),
            fonts: Fonts::new(1.0),
            colors: Colors::current(),
            bar: Vec::new(),
            items: Vec::new(),
            gallery: None,
            plates: Vec::new(),
            page_height: 0,
            panel_height: 1,
            scrolls: [0; PAGE_COUNT],
            wheel_remainder: 0,
            focus: null_mut(),
            asked_name: None,
            asked_delete: None,
            new_fonts: false,
            replace_edits: false,
            moved: false,
            built: false,
            small_icon: null_mut(),
            big_icon: null_mut(),
        });
        let ptr = (&mut *state) as *mut WindowState;
        // SAFETY: the state stays in its Box until both windows are destroyed.
        unsafe {
            // The new controls are the ones that let us paint them.
            let _styles = VisualStyles::enter();
            let instance = GetModuleHandleW(null());
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_CONTROLPARENT,
                wide(FRAME_CLASS).as_ptr(),
                wide(window_title()).as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                900,
                700,
                null_mut(),
                null_mut(),
                instance,
                ptr.cast::<c_void>(),
            );
            if hwnd.is_null() {
                return Err(last_error("CreateWindowExW preferences"));
            }
            state.hwnd = hwnd;
            // From here on Drop cleans up after an error.
            let mut window = Self { hwnd, state };
            let s = &mut *window.state;
            s.fonts = Fonts::new((f64::from(GetDpiForWindow(hwnd)) / 96.0).max(1.0));
            apply_titlebar_theme(hwnd, &s.colors);
            s.panel = CreateWindowExW(
                WS_EX_CONTROLPARENT,
                wide(PANEL_CLASS).as_ptr(),
                null(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_CLIPCHILDREN,
                0,
                0,
                0,
                0,
                hwnd,
                null_mut(),
                instance,
                ptr.cast::<c_void>(),
            );
            if s.panel.is_null() {
                return Err(last_error("CreateWindowExW preferences page"));
            }
            SetWindowTheme(s.panel, wide("DarkMode_Explorer").as_ptr(), null());
            s.small_icon = crate::platform::application_icon(s.fonts.px(16));
            s.big_icon = crate::platform::application_icon(s.fonts.px(32));
            if s.small_icon.is_null() || s.big_icon.is_null() {
                return Err("Cannot load embedded Claude window icons".into());
            }
            for (size, icon) in [(ICON_SMALL, s.small_icon), (ICON_BIG, s.big_icon)] {
                SendMessageW(hwnd, WM_SETICON, size as usize, icon as LPARAM);
            }
            // Focus frames appear with the first use of the keyboard.
            SendMessageW(
                hwnd,
                WM_CHANGEUISTATE,
                (UIS_INITIALIZE | (UISF_HIDEFOCUS | UISF_HIDEACCEL) << 16) as usize,
                0,
            );
            s.built = true;
            refresh(s);
            PREFERENCES_HWND.store(hwnd as isize, Ordering::Release);
            window.resize_to_work_area();
            Ok(window)
        }
    }
    /// Show or reopen the existing modeless window and synchronize values.
    pub fn show(&mut self, state: PreferencesState) {
        self.sync(state);
        unsafe {
            ShowWindow(self.hwnd, SW_SHOWNORMAL);
            // A process launched with STARTUPINFO.wShowWindow=SW_HIDE can have
            // its first normal-show request suppressed. Follow with SW_SHOW.
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
            if GetFocus().is_null() || IsChild(self.hwnd, GetFocus()) == 0 {
                let page = self.state.view.page as i32;
                focus(&mut self.state, ID_NAV_BASE + page);
            }
            if let Some(gallery) = self.state.gallery.as_mut() {
                gallery.set_active(true);
            }
        }
    }
    /// Ready to type another name for the selected pet.
    pub fn focus_name(&mut self) {
        unsafe {
            select_page(&mut self.state, PETS);
            refresh_all(&mut self.state);
            focus(&mut self.state, ID_NAME_EDIT);
        }
    }
    /// All words again, after the language has changed. The rest stays.
    pub fn retranslate(&mut self) {
        unsafe {
            set_text(self.hwnd, window_title());
            self.state.view.message.clear();
            refresh_all(&mut self.state);
        }
    }
    /// What became of a company, below its row.
    pub fn company_message(&mut self, message: &str) {
        self.state.view.message = message.into();
    }
    /// Drain actions emitted by native controls since the previous frame.
    pub fn poll(&mut self) -> Vec<PreferencesEvent> {
        drain_gallery_runs(&mut self.state);
        std::mem::take(&mut self.state.events)
    }
    /// Update values while preserving what the user is typing.
    pub fn sync(&mut self, state: PreferencesState) {
        let s = &mut *self.state;
        // A deletion that is still in the queue has shifted the numbers.
        if s.data.company_names != state.company_names {
            s.view.deleting = None;
        }
        s.replace_edits = s.data.selected_pet_id != state.selected_pet_id;
        s.data = state;
        unsafe { refresh(s) };
        s.replace_edits = false;
    }
    pub fn hide(&mut self) {
        unsafe {
            SendMessageW(self.hwnd, WM_CLOSE, 0, 0);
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
            let (free_w, free_h) = (area.right - area.left, area.bottom - area.top);
            let width = self.state.fonts.px(964).min(free_w).max(1);
            let height = self.state.fonts.px(720).min(free_h).max(1);
            SetWindowPos(
                self.hwnd,
                null_mut(),
                area.left + (free_w - width) / 2,
                area.top + (free_h - height) / 2,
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
            // Before the window: the gallery is one of its children.
            self.state.gallery = None;
            DestroyWindow(self.hwnd);
            let _ = PREFERENCES_HWND.compare_exchange(
                self.hwnd as isize,
                0,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            for icon in [self.state.small_icon, self.state.big_icon] {
                if !icon.is_null() {
                    DestroyIcon(icon);
                }
            }
        }
    }
}

unsafe fn refresh_all(s: &mut WindowState) {
    s.replace_edits = true;
    refresh(s);
    s.replace_edits = false;
}

fn window_title() -> &'static str {
    crate::language::text("Claude Mascot · Settings", "Claude Mascot · Настройки")
}

fn ensure_classes() -> Result<(), String> {
    static RESULT: OnceLock<Result<(), String>> = OnceLock::new();
    RESULT
        .get_or_init(|| unsafe {
            let _styles = VisualStyles::enter();
            let init = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_BAR_CLASSES,
            };
            if InitCommonControlsEx(&init) == 0 {
                return Err(last_error("InitCommonControlsEx"));
            }
            type Procedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
            let classes = [
                (FRAME_CLASS, frame_proc as Procedure),
                (PANEL_CLASS, panel_proc as Procedure),
            ];
            for (name, procedure) in classes {
                let name = wide(name);
                let class = WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: GetModuleHandleW(null()),
                    hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                    lpszClassName: name.as_ptr(),
                    ..std::mem::zeroed()
                };
                if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(last_error("RegisterClassW preferences"));
                }
            }
            Ok(())
        })
        .clone()
}

fn quick_id(command: u16) -> i32 {
    ID_QUICK_BASE + i32::from(command)
}

/// Let the app's existing pump handle the keys of this dialog-like window.
pub fn preprocess_message(msg: &MSG) -> bool {
    let hwnd = PREFERENCES_HWND.load(Ordering::Acquire) as HWND;
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        if IsWindowVisible(hwnd) == 0 || GetActiveWindow() != hwnd {
            return false;
        }
        let Some(s) = (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState).as_mut() else {
            return false;
        };
        if msg.message == WM_KEYDOWN && GetKeyState(VK_CONTROL as i32) < 0 {
            if msg.wParam == VK_TAB as usize {
                let back = GetKeyState(VK_SHIFT as i32) < 0;
                let step = if back { PAGE_COUNT - 1 } else { 1 };
                go_to(s, (s.view.page + step) % PAGE_COUNT, None);
                return true;
            }
            if msg.wParam == b'F' as usize {
                go_to(s, ACTIVITIES, Some(ID_SEARCH));
                return true;
            }
        }
        let handled = IsDialogMessageW(hwnd, msg) != 0;
        follow_focus(s);
        handled
    }
}

unsafe fn go_to(s: &mut WindowState, page: usize, then: Option<i32>) {
    select_page(s, page);
    refresh(s);
    focus(s, then.unwrap_or(ID_NAV_BASE + page as i32));
}
