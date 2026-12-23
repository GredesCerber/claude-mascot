//! The notification-area icon. It lives on its own window that is never
//! shown, so it depends on no pet, and a second start of the program finds the
//! running one through that window.

use crate::menu::MenuState;
use crate::platform::{application_icon, last_error, track_menu, wide, InstanceGuard};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS_NAME: &str = "claude-mascot-tray";
const ICON_ID: u32 = 1;
const ICON_MESSAGE: u32 = WM_APP + 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    /// A command of the context menu.
    Command(u16),
    /// The program was started again: its pets should show themselves.
    ShowPets,
    /// Something outside asked the program to close.
    Quit,
}

struct TrayState {
    events: Mutex<Vec<TrayEvent>>,
    menu_state: Mutex<MenuState>,
    tooltip: Mutex<String>,
    hwnd: HWND,
    icon: HICON,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct TrayHost {
    state: Box<TrayState>,
}

impl TrayHost {
    /// `instance` is the name of the running copy's `InstanceGuard`.
    pub fn new(instance: &str, tooltip: &str) -> Result<Self, String> {
        ensure_class()?;
        let mut state = Box::new(TrayState {
            events: Mutex::new(Vec::new()),
            menu_state: Mutex::new(MenuState::default()),
            tooltip: Mutex::new(tooltip.to_owned()),
            hwnd: null_mut(),
            icon: null_mut(),
        });
        // A message-only window would not do: it gets no broadcasts, and
        // Explorer announces a new taskbar with one.
        // SAFETY: the class is registered, the strings outlive the call, and the
        // state stays in its Box until the window is destroyed in Drop.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                wide(CLASS_NAME).as_ptr(),
                wide(instance).as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                (&mut *state as *mut TrayState).cast(),
            )
        };
        if hwnd.is_null() {
            return Err(last_error("CreateWindowExW tray"));
        }
        state.hwnd = hwnd;
        // From here on Drop cleans up after an error.
        let mut host = Self { state };
        // SAFETY: the window is ours and alive. A copy that runs elevated must
        // hear a second start that does not; the message carries no data.
        unsafe {
            ChangeWindowMessageFilterEx(hwnd, show_message(), MSGFLT_ALLOW, null_mut());
        }
        // SAFETY: the icon is embedded; Drop destroys it after the tray entry.
        host.state.icon = unsafe { application_icon(32) };
        if host.state.icon.is_null() {
            return Err("embedded tray icon could not be decoded".into());
        }
        if !notify(&host.state, NIM_ADD) {
            return Err(last_error("Shell_NotifyIconW(NIM_ADD)"));
        }
        Ok(host)
    }

    pub fn take_events(&self) -> Vec<TrayEvent> {
        std::mem::take(&mut *lock(&self.state.events))
    }

    pub fn set_menu_state(&self, menu_state: MenuState) {
        *lock(&self.state.menu_state) = menu_state;
    }

    /// Cheap to call on every frame: the shell hears only of changes.
    pub fn set_tooltip(&self, tooltip: &str) {
        {
            let mut current = lock(&self.state.tooltip);
            if *current == tooltip {
                return;
            }
            tooltip.clone_into(&mut current);
        }
        notify(&self.state, NIM_MODIFY);
    }
}

impl Drop for TrayHost {
    fn drop(&mut self) {
        notify(&self.state, NIM_DELETE);
        // SAFETY: both handles belong to this host and are not used again.
        unsafe {
            DestroyWindow(self.state.hwnd);
            if !self.state.icon.is_null() {
                DestroyIcon(self.state.icon);
            }
        }
    }
}

/// Become the only running copy. If there is one already, ask it to show its
/// pets and return `None`. The other copy may be starting up or just closing,
/// so both are tried until `patience` runs out.
pub fn acquire_or_show(
    instance: &str,
    patience: Duration,
) -> Result<Option<InstanceGuard>, String> {
    let start = Instant::now();
    loop {
        if let Some(guard) = InstanceGuard::acquire(instance)? {
            return Ok(Some(guard));
        }
        if show_running(instance) || start.elapsed() >= patience {
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn show_running(instance: &str) -> bool {
    let (class, title) = (wide(CLASS_NAME), wide(instance));
    // SAFETY: both strings outlive the calls; a window that has gone meanwhile
    // only makes the post fail.
    unsafe {
        let hwnd = FindWindowW(class.as_ptr(), title.as_ptr());
        !hwnd.is_null() && PostMessageW(hwnd, show_message(), 0, 0) != 0
    }
}

fn show_message() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: the name is nul-terminated and outlives the call.
    *MESSAGE.get_or_init(|| unsafe {
        RegisterWindowMessageW(wide("ClaudeMascotRust.ShowPets.v1").as_ptr())
    })
}

fn taskbar_created_message() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: the name is nul-terminated and outlives the call.
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) })
}

fn notify(state: &TrayState, action: NOTIFY_ICON_MESSAGE) -> bool {
    // SAFETY: NOTIFYICONDATAW is plain data, all zero is a valid value.
    let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = state.hwnd;
    data.uID = ICON_ID;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = ICON_MESSAGE;
    data.hIcon = state.icon;
    fill_tip(&mut data.szTip, &lock(&state.tooltip));
    // SAFETY: the window and the icon belong to `state` and are alive.
    unsafe { Shell_NotifyIconW(action, &data) != 0 }
}

/// Cut a long tooltip between characters and always leave room for the zero.
fn fill_tip(tip: &mut [u16], text: &str) {
    let mut used = 0;
    for c in text.chars() {
        if used + c.len_utf16() >= tip.len() {
            break;
        }
        used += c.encode_utf16(&mut tip[used..]).len();
    }
    tip[used] = 0;
}

fn ensure_class() -> Result<(), String> {
    static CLASS: OnceLock<Result<(), String>> = OnceLock::new();
    CLASS
        .get_or_init(|| {
            let name = wide(CLASS_NAME);
            // SAFETY: the name outlives the call and the procedure is static.
            unsafe {
                let class = WNDCLASSW {
                    lpfnWndProc: Some(wndproc),
                    hInstance: GetModuleHandleW(null()),
                    lpszClassName: name.as_ptr(),
                    ..zeroed()
                };
                if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(last_error("RegisterClassW tray"));
                }
            }
            Ok(())
        })
        .clone()
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        // SAFETY: Windows passes a valid CREATESTRUCTW with this message, and
        // its parameter is the still-live Box of `TrayHost::new`.
        let create = &*(lparam as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const TrayState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    // SAFETY: TrayHost keeps the state in a Box until DestroyWindow has returned;
    // the callback changes only what is behind a Mutex.
    let state = &*ptr;
    if msg == taskbar_created_message() {
        // While `TrayHost::new` still runs there is no icon to bring back.
        if !state.icon.is_null() {
            notify(state, NIM_ADD);
        }
        return 0;
    }
    if msg == show_message() {
        lock(&state.events).push(TrayEvent::ShowPets);
        return 0;
    }
    match msg {
        ICON_MESSAGE => {
            if matches!(lparam as u32, WM_RBUTTONUP | WM_CONTEXTMENU | WM_LBUTTONUP) {
                let menu_state = *lock(&state.menu_state);
                if let Some(command) = track_menu(hwnd, menu_state) {
                    lock(&state.events).push(TrayEvent::Command(command));
                }
            }
            0
        }
        WM_CLOSE => {
            lock(&state.events).push(TrayEvent::Quit);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::NativeHost;

    fn name(test: &str) -> String {
        format!("Local\\MascotTrayTest-{test}-{}", std::process::id())
    }

    #[test]
    fn second_start_asks_the_running_copy_to_show_its_pets() {
        let instance = name("second");
        let first = acquire_or_show(&instance, Duration::ZERO)
            .unwrap()
            .expect("nothing runs yet");
        // The first copy is still starting: the second one gives up quietly.
        assert!(acquire_or_show(&instance, Duration::ZERO)
            .unwrap()
            .is_none());

        let tray = TrayHost::new(&instance, "test").unwrap();
        let other = TrayHost::new(&name("other"), "test").unwrap();
        NativeHost::pump();
        assert!(tray.take_events().is_empty());
        assert!(acquire_or_show(&instance, Duration::from_secs(5))
            .unwrap()
            .is_none());
        NativeHost::pump();
        assert_eq!(tray.take_events(), [TrayEvent::ShowPets]);
        assert!(other.take_events().is_empty(), "another copy was addressed");

        drop((tray, first));
        assert!(acquire_or_show(&instance, Duration::ZERO)
            .unwrap()
            .is_some());
    }

    #[test]
    fn second_start_waits_for_a_copy_that_is_still_starting_or_closing() {
        let instance = name("patience");
        let first = InstanceGuard::acquire(&instance).unwrap().unwrap();
        let waiting = {
            let instance = instance.clone();
            std::thread::spawn(move || {
                acquire_or_show(&instance, Duration::from_secs(20))
                    .unwrap()
                    .is_some()
            })
        };
        std::thread::sleep(Duration::from_millis(120));
        drop(first);
        assert!(waiting.join().unwrap(), "takes over from a closing copy");

        let first = InstanceGuard::acquire(&instance).unwrap().unwrap();
        let waiting = {
            let instance = instance.clone();
            std::thread::spawn(move || {
                acquire_or_show(&instance, Duration::from_secs(20))
                    .unwrap()
                    .is_none()
            })
        };
        std::thread::sleep(Duration::from_millis(120));
        let tray = TrayHost::new(&instance, "test").unwrap();
        assert!(waiting.join().unwrap(), "finds a copy that starts late");
        NativeHost::pump();
        assert_eq!(tray.take_events(), [TrayEvent::ShowPets]);
        drop(first);
    }

    #[test]
    fn close_request_becomes_an_event_and_keeps_the_window() {
        let tray = TrayHost::new(&name("close"), "test").unwrap();
        // SAFETY: the window belongs to this thread and is alive.
        unsafe {
            SendMessageW(tray.state.hwnd, WM_CLOSE, 0, 0);
            assert_ne!(IsWindow(tray.state.hwnd), 0);
            assert_eq!(IsWindowVisible(tray.state.hwnd), 0);
        }
        assert_eq!(tray.take_events(), [TrayEvent::Quit]);
    }

    #[test]
    fn long_tooltip_is_cut_between_characters_and_stays_terminated() {
        let mut tip = [7u16; 8];
        fill_tip(&mut tip, "Клод");
        assert_eq!(String::from_utf16_lossy(&tip[..4]), "Клод");
        assert_eq!(tip[4], 0);
        fill_tip(&mut tip, "abcdefghij");
        assert_eq!(tip, [97, 98, 99, 100, 101, 102, 103, 0]);
        // The paw takes two units and would leave no room for the zero.
        fill_tip(&mut tip, "abcdef\u{1f43e}");
        assert_eq!(tip[..7], [97, 98, 99, 100, 101, 102, 0]);
        tip = [7; 8];
        fill_tip(&mut tip, "");
        assert_eq!(tip[0], 0);
    }
}
