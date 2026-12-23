//! The window procedure.
use super::*;

pub(super) unsafe extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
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
