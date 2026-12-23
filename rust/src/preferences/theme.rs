//! Fonts, colors, the caption and the own-drawn buttons.
use super::*;

pub(super) unsafe fn make_font(dpi: f64, weight: i32) -> HFONT {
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
pub(super) unsafe fn release_gdi_resources(s: &WindowState) {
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
pub(super) unsafe fn apply_titlebar_theme(hwnd: HWND) {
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
pub(super) fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}
pub(super) unsafe fn draw_button(s: &WindowState, item: &DRAWITEMSTRUCT) {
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
