//! Creating child controls and reading or writing their text.
use super::*;

// Mirrors Win32 child-control creation with explicit layout coordinates.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn add_child(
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
pub(super) unsafe fn label(
    s: &mut WindowState,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
) -> Result<(), String> {
    if add_child(s, "STATIC", text, 0, 0, 0, x, y, w, 22).is_null() {
        Err(last_error("CreateWindowExW label"))
    } else {
        Ok(())
    }
}
pub(super) unsafe fn heading(
    s: &mut WindowState,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
) -> Result<(), String> {
    let hwnd = add_child(s, "STATIC", text, 0, 0, 0, x, y, w, 24);
    if hwnd.is_null() {
        return Err(last_error("CreateWindowExW section header"));
    }
    SendMessageW(hwnd, WM_SETFONT, s.bold_font as usize, 1);
    s.section_headers.push(hwnd);
    Ok(())
}
pub(super) unsafe fn button(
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
pub(super) unsafe fn checkbox(
    s: &mut WindowState,
    text: &str,
    id: i32,
    x: i32,
    y: i32,
) -> Result<(), String> {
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
pub(super) unsafe fn combo(
    s: &mut WindowState,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
) -> Result<HWND, String> {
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
pub(super) unsafe fn combo_item(hwnd: HWND, text: &str) {
    let text = wide(text);
    SendMessageW(hwnd, CB_ADDSTRING, 0, text.as_ptr() as LPARAM);
}
pub(super) unsafe fn set_text(hwnd: HWND, text: &str) {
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
pub(super) fn compact_number(value: f64) -> String {
    if !value.is_finite() {
        return "24".into();
    }
    if value.fract().abs() < 0.001 {
        format!("{:.0}", value)
    } else {
        format!("{value:.1}")
    }
}
pub(super) unsafe fn parse_edit(hwnd: HWND, fallback: f64) -> f64 {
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
