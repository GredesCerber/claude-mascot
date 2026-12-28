//! The window procedures of the frame and of the page in it.
use super::*;

pub(super) unsafe fn state<'a>(
    hwnd: HWND,
    msg: u32,
    lparam: LPARAM,
) -> Option<&'a mut WindowState> {
    if msg == WM_NCCREATE {
        let create = lparam as *const CREATESTRUCTW;
        if !create.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize);
        }
    }
    (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState).as_mut()
}

pub(super) unsafe extern "system" fn frame_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(result) = crate::native_menu::message(msg, wparam, lparam) {
        return result;
    }
    let Some(s) = state(hwnd, msg, lparam) else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    };
    match msg {
        WM_THEMECHANGED | WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => {
            s.colors = Colors::current();
            apply_titlebar_theme(hwnd, &s.colors);
            RedrawWindow(
                hwnd,
                null(),
                null_mut(),
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
            );
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            commit_edits(s);
            if let Some(gallery) = s.gallery.as_mut() {
                gallery.set_active(false);
            }
            s.acts().cancel();
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DPICHANGED if lparam != 0 && s.built => {
            let place = *(lparam as *const RECT);
            change_scale(s, ((wparam & 0xffff) as f64 / 96.0).max(1.0));
            SetWindowPos(
                hwnd,
                null_mut(),
                place.left,
                place.top,
                place.right - place.left,
                place.bottom - place.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            refresh(s);
            0
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam as *mut MINMAXINFO);
            let mut monitor: MONITORINFO = std::mem::zeroed();
            monitor.cbSize = size_of::<MONITORINFO>() as u32;
            let handle = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(handle, &mut monitor) != 0 {
                let work = monitor.rcWork;
                info.ptMinTrackSize.x = s.fonts.px(760).min(work.right - work.left);
                info.ptMinTrackSize.y = s.fonts.px(420).min(work.bottom - work.top);
            }
            0
        }
        WM_SIZE => {
            if s.built && wparam != SIZE_MINIMIZED as usize {
                refresh(s);
            }
            0
        }
        WM_ERASEBKGND => {
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            client.right = client.right.min(s.fonts.px(BAR_W));
            fill(wparam as HDC, client, s.colors.bar);
            1
        }
        REFRESH => {
            refresh(s);
            if s.view.naming.is_some() && s.asked_name != s.view.naming {
                focus(hwnd, ID_SET_NAME);
            } else if s.view.deleting.is_some() && s.asked_delete != s.view.deleting {
                focus(hwnd, ID_KEEP_SET);
            }
            if let Some(s) = state(hwnd, 0, 0) {
                s.asked_name.clone_from(&s.view.naming);
                s.asked_delete = s.view.deleting;
            }
            0
        }
        ASK_HOW_LONG => {
            // The menu runs a message loop of its own: nothing may be borrowed
            // from the window meanwhile.
            let choice = crate::native_menu::track(hwnd, &crate::menu::rest_items(), None);
            if let (Some(command), Some(s)) = (choice, state(hwnd, 0, 0)) {
                s.events.push(PreferencesEvent::RunAction(command));
            }
            0
        }
        // IsDialogMessage translates Enter and Escape into these.
        WM_COMMAND if wparam == IDOK as usize && lparam == 0 => {
            accept(s);
            0
        }
        WM_COMMAND if wparam == IDCANCEL as usize && lparam == 0 => {
            if s.acts().cancel() {
                PostMessageW(hwnd, REFRESH, 0, 0);
            } else {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => common(s, hwnd, msg, wparam, lparam),
    }
}

pub(super) unsafe extern "system" fn panel_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let Some(s) = state(hwnd, msg, lparam) else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    };
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            paint_page(s, dc, paint.rcPaint);
            EndPaint(hwnd, &paint);
            0
        }
        WM_LBUTTONDOWN => {
            // A click beside an edit ends the editing.
            commit_edits(s);
            let frame = s.hwnd;
            focus(frame, ID_NAV_BASE + s.view.page as i32);
            PostMessageW(frame, REFRESH, 0, 0);
            0
        }
        WM_VSCROLL => {
            scroll_by_bar(s, (wparam & 0xffff) as i32);
            0
        }
        WM_HSCROLL => {
            slide(s);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => common(s, hwnd, msg, wparam, lparam),
    }
}

/// What controls tell their parent, whichever of the two it is.
unsafe fn common(
    s: &mut WindowState,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            handle_command(s, wparam, lparam);
            0
        }
        WM_MOUSEWHEEL => {
            scroll_by_wheel(s, i32::from((wparam >> 16) as i16));
            0
        }
        WM_NOTIFY if (*(lparam as *const NMHDR)).code == NM_CUSTOMDRAW => {
            paint_control(s, &*(lparam as *const NMCUSTOMDRAW))
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
            let (paper, ink) = match s.control_of(lparam as HWND) {
                Some(control) => ground(s, &control.spec),
                None => (s.colors.page, s.colors.text),
            };
            let dc = wparam as HDC;
            SetTextColor(dc, colorref(ink));
            SetBkColor(dc, colorref(paper));
            // One brush of the system for every color.
            SetDCBrushColor(dc, colorref(paper));
            GetStockObject(DC_BRUSH) as LRESULT
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub(super) unsafe fn focus(frame: HWND, id: i32) {
    let Some((hwnd, kind)) = state(frame, 0, 0)
        .and_then(|s| s.control(id))
        .map(|c| (c.hwnd, c.spec.kind))
    else {
        return;
    };
    SetFocus(hwnd);
    if kind == Kind::Edit {
        SendMessageW(hwnd, EM_SETSEL, 0, -1);
    }
    if let Some(s) = state(frame, 0, 0) {
        follow_focus(s);
    }
}

pub(super) unsafe fn change_scale(s: &mut WindowState, scale: f64) {
    if (scale - s.fonts.scale).abs() < 0.001 {
        return;
    }
    let ratio = scale / s.fonts.scale;
    for scroll in &mut s.scrolls {
        *scroll = (f64::from(*scroll) * ratio).round() as i32;
    }
    // The old fonts live until every control has got a new one.
    let old = std::mem::replace(&mut s.fonts, Fonts::new(scale));
    s.new_fonts = true;
    refresh(s);
    s.new_fonts = false;
    drop(old);
}
