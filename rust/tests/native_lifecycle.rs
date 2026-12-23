#![cfg(windows)]
use claude_mascot::platform::{initialize, snapshot, InstanceGuard, NativeHost};
use claude_mascot::tray::TrayHost;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS, GR_USEROBJECTS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowLongPtrW, RegisterWindowMessageW, SendMessageW, GWL_EXSTYLE,
    WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
};

/// The tray icon and the window behind it, found the way a second start does.
fn tray(name: &str) -> (TrayHost, HWND) {
    let name = format!("{name} {}", std::process::id());
    let tray = TrayHost::new(&name, "Mascot test").unwrap();
    let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    // SAFETY: the title is nul-terminated and outlives the call.
    let window = unsafe { FindWindowW(std::ptr::null(), name.as_ptr()) };
    assert!(!window.is_null());
    (tray, window)
}

#[test]
fn native_surfaces_release_gdi_and_user_handles() {
    initialize().unwrap();
    // Warm up the window class, process graphics state and first GDI surface.
    {
        let mut h = NativeHost::new("Mascot native test", 16, 16).unwrap();
        h.present(&vec![0xFFAA4422; 256], 0, 0).unwrap();
    }
    // Creating the tray host verifies the embedded ICO can become a native
    // HICON and is registered; replay Explorer's restart notification as well.
    {
        let (_tray, window) = tray("Mascot tray lifecycle test");
        let taskbar_created = "TaskbarCreated"
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let message = unsafe { RegisterWindowMessageW(taskbar_created.as_ptr()) };
        assert_ne!(message, 0);
        assert_eq!(unsafe { SendMessageW(window, message, 0, 0) }, 0);
    }
    let counts = || unsafe {
        (
            GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS),
            GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS),
        )
    };
    let before = counts();
    let taskbar_created = "TaskbarCreated"
        .encode_utf16()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let taskbar_message = unsafe { RegisterWindowMessageW(taskbar_created.as_ptr()) };
    for i in 0..50 {
        let mut h = NativeHost::new("Mascot native test", 16, 16).unwrap();
        if i % 10 == 0 {
            let (tray, window) = tray("Mascot tray handle test");
            assert_eq!(unsafe { SendMessageW(window, taskbar_message, 0, 0) }, 0);
            tray.set_tooltip("Another tooltip");
        }
        assert!(h.present(&[], 0, 0).is_err());
        h.present(&vec![0x80804020; 256], 0, 0).unwrap();
        if i % 2 == 0 {
            h.set_size(24, 24).unwrap();
            assert!(h.present(&[0; 256], 0, 0).is_err());
            h.present(&[0; 576], 0, 0).unwrap();
        }
        h.set_input_transparent().unwrap();
        let styles = unsafe { GetWindowLongPtrW(h.hwnd(), GWL_EXSTYLE) } as u32;
        assert_eq!(
            styles & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE),
            WS_EX_TRANSPARENT | WS_EX_NOACTIVATE
        );
    }
    assert!(NativeHost::pump());
    // Exercise the per-call waitable timer through its RAII close path.
    NativeHost::wait_precise(std::time::Duration::from_millis(1));
    let after = counts();
    assert!(
        after.0 <= before.0 + 2,
        "GDI object leak: {before:?} -> {after:?}"
    );
    assert!(
        after.1 <= before.1 + 2,
        "USER object leak: {before:?} -> {after:?}"
    );
    let world = snapshot();
    assert!(!world.work_areas.is_empty());
    assert!(world.idle_seconds.is_finite());
    assert!(world
        .windows
        .iter()
        .all(|w| w.rect.w > 0.0 && w.rect.h > 0.0));
    let name = format!("Local\\MascotTest-{}", std::process::id());
    let guard = InstanceGuard::acquire(&name).unwrap().unwrap();
    assert!(InstanceGuard::acquire(&name).unwrap().is_none());
    drop(guard);
    assert!(InstanceGuard::acquire(&name).unwrap().is_some());
}
