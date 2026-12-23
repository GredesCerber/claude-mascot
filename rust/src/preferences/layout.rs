//! Pages, scrolling and monitor scales.
use super::*;

pub(super) unsafe fn layout_gallery(s: &mut WindowState) {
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
// Always scale from the original logical coordinates. Repeated moves across
// fractional display scales must not cumulatively round the controls.
pub(super) unsafe fn change_dpi(s: &mut WindowState, dpi: f64, rect: RECT) {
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
pub(super) unsafe fn update_scroll(s: &mut WindowState) {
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
pub(super) unsafe fn scroll(s: &mut WindowState, command: i32, track: i32) {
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
pub(super) unsafe fn scroll_to(s: &mut WindowState, pos: i32) {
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
pub(super) unsafe fn select_page(s: &mut WindowState, page: usize) {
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
