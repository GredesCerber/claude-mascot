//! The look of the window. The controls stay those of Windows and only their
//! painting is ours, so keys and screen readers work as in every other program.
use super::*;

/// RGB values of everything that is painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Colors {
    pub page: u32,
    pub bar: u32,
    pub plate: u32,
    pub raised: u32,
    pub well: u32,
    pub line: u32,
    pub text: u32,
    pub quiet: u32,
    pub gray: u32,
    pub section: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub off: u32,
    pub knob: u32,
    pub knob_on: u32,
    /// The user's own theme: every surface needs an outline.
    pub contrast: bool,
}
impl Colors {
    pub fn current() -> Self {
        if high_contrast() {
            Self::of_system()
        } else {
            Self::own()
        }
    }
    pub const fn own() -> Self {
        Self {
            page: 0x252220,
            bar: 0x211E1C,
            plate: 0x302B27,
            raised: 0x3A322D,
            well: 0x1D1A18,
            line: 0x4D443D,
            text: 0xF3EDE2,
            quiet: 0xA59D94,
            gray: 0x7F766D,
            section: 0xE8957A,
            accent: 0xD97757,
            on_accent: 0x211A16,
            off: 0x554B43,
            knob: 0xCFC5B8,
            knob_on: 0xFFFFFF,
            contrast: false,
        }
    }
    fn of_system() -> Self {
        // SAFETY: reads a table of the system.
        let system = |index| colorref(unsafe { GetSysColor(index) });
        let (window, text) = (system(COLOR_WINDOW), system(COLOR_WINDOWTEXT));
        let (accent, on_accent) = (system(COLOR_HIGHLIGHT), system(COLOR_HIGHLIGHTTEXT));
        Self {
            page: window,
            bar: window,
            plate: window,
            raised: window,
            well: window,
            line: text,
            text,
            quiet: text,
            gray: system(COLOR_GRAYTEXT),
            section: text,
            accent,
            on_accent,
            off: window,
            knob: text,
            knob_on: on_accent,
            contrast: true,
        }
    }
}

pub(super) unsafe fn apply_titlebar_theme(hwnd: HWND, colors: &Colors) {
    if colors.contrast {
        return;
    }
    // Keep the native caption buttons, snap layouts and window dragging.
    // Older Windows versions may reject the optional caption colors.
    for (attribute, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, 1u32),
        (DWMWA_CAPTION_COLOR, colorref(colors.bar)),
        (DWMWA_TEXT_COLOR, colorref(colors.text)),
    ] {
        DwmSetWindowAttribute(
            hwnd,
            attribute as u32,
            (&value as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
    }
}

fn rect([x, y, w, h]: [i32; 4]) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn inset(rect: RECT, by: i32) -> RECT {
    RECT {
        left: rect.left + by,
        top: rect.top + by,
        right: rect.right - by,
        bottom: rect.bottom - by,
    }
}
unsafe fn outline(dc: HDC, area: RECT, thick: i32, rgb: u32) {
    let RECT {
        left,
        top,
        right,
        bottom,
    } = area;
    for [l, t, r, b] in [
        [left, top, right, top + thick],
        [left, bottom - thick, right, bottom],
        [left, top, left + thick, bottom],
        [right - thick, top, right, bottom],
    ] {
        fill(
            dc,
            RECT {
                left: l,
                top: t,
                right: r,
                bottom: b,
            },
            rgb,
        );
    }
}

/// The page under its controls.
pub(super) unsafe fn paint_page(s: &WindowState, dc: HDC, clip: RECT) {
    let c = &s.colors;
    fill(dc, clip, c.page);
    let one = s.fonts.px(1).max(1);
    for &(plate, [x, y, w, h]) in &s.plates {
        let area = rect([x, y - s.scroll(), w, h]);
        if area.bottom <= clip.top || area.top >= clip.bottom {
            continue;
        }
        match plate {
            Plate::Row => fill(dc, area, c.plate),
            Plate::Well => fill(dc, area, c.well),
            Plate::Field { accent } => {
                fill(dc, area, c.well);
                if accent {
                    let line = RECT {
                        top: area.bottom - s.fonts.px(2),
                        ..area
                    };
                    fill(dc, line, c.accent);
                } else {
                    outline(dc, area, one, c.line);
                }
            }
        }
        if c.contrast {
            outline(dc, area, one, c.line);
        }
    }
}

/// The colors of a label or an edit: ground and ink.
pub(super) fn ground(s: &WindowState, spec: &Spec) -> (u32, u32) {
    let c = &s.colors;
    let ink = match spec.kind {
        Kind::Label(Ink::Section) => c.section,
        Kind::Label(Ink::Quiet) => c.quiet,
        _ => c.text,
    };
    // The plate that was put down last lies on top.
    let [x, y, ..] = spec.place;
    let below = s
        .plates
        .iter()
        .rev()
        .find(|(_, [px, py, pw, ph])| x >= *px && x < px + pw && y >= *py && y < py + ph);
    let paper = match below {
        Some((Plate::Row, _)) => c.plate,
        Some(_) => c.well,
        None => c.page,
    };
    (paper, ink)
}

/// How Windows sees the control at this moment.
struct State {
    hot: bool,
    pressed: bool,
    focus: bool,
}

/// NM_CUSTOMDRAW of buttons, check boxes and radio buttons.
pub(super) unsafe fn paint_control(s: &WindowState, draw: &NMCUSTOMDRAW) -> LRESULT {
    let hwnd = draw.hdr.hwndFrom;
    // Not in the list while it is brought into line; then it is painted
    // afterwards, and never in the look of Windows.
    let Some(control) = s.control_of(hwnd) else {
        return CDRF_SKIPDEFAULT as LRESULT;
    };
    if control.spec.kind == Kind::Slider {
        return paint_slider(s, draw);
    }
    if !matches!(draw.dwDrawStage, CDDS_PREERASE | CDDS_PREPAINT) {
        return CDRF_DODEFAULT as LRESULT;
    }
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let cues = SendMessageW(hwnd, WM_QUERYUISTATE, 0, 0) as u32 & UISF_HIDEFOCUS == 0;
    let state = State {
        hot: draw.uItemState & CDIS_HOT != 0,
        pressed: draw.uItemState & CDIS_SELECTED != 0,
        focus: cues && GetFocus() == hwnd,
    };
    // Off screen first, or hovering would flicker.
    let memory = CreateCompatibleDC(draw.hdc);
    let bitmap = CreateCompatibleBitmap(draw.hdc, client.right.max(1), client.bottom.max(1));
    let previous = SelectObject(memory, bitmap);
    paint_button(s, memory, client, hwnd, &control.spec, &state);
    BitBlt(
        draw.hdc,
        0,
        0,
        client.right,
        client.bottom,
        memory,
        0,
        0,
        SRCCOPY,
    );
    SelectObject(memory, previous);
    DeleteObject(bitmap);
    DeleteDC(memory);
    CDRF_SKIPDEFAULT as LRESULT
}

unsafe fn paint_button(
    s: &WindowState,
    dc: HDC,
    area: RECT,
    hwnd: HWND,
    spec: &Spec,
    state: &State,
) {
    let c = &s.colors;
    let f = &s.fonts;
    // Windows changes it before the next `refresh` does.
    let on = (spec.kind.is_choice() || spec.kind == Kind::Toggle)
        && SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT;
    let two = f.px(2).max(1);
    let one = f.px(1).max(1);
    let lit = state.hot || state.pressed;
    let label = units(&spec.text);
    let note = units(&spec.note);
    let middle = DT_CENTER | DT_VCENTER;
    match spec.kind {
        Kind::Nav(icon) => {
            fill(dc, area, if on || lit { c.raised } else { c.bar });
            if on {
                let mark = RECT {
                    right: area.left + f.px(3),
                    ..area
                };
                fill(dc, mark, c.accent);
            }
            let size = f.px(18);
            let left = area.left + f.px(14);
            paint_icon(
                dc,
                icon,
                left,
                (area.bottom - size) / 2,
                size,
                if on { c.accent } else { c.quiet },
            );
            let place = RECT {
                left: left + size + f.px(11),
                ..area
            };
            let font = if on { f.strong } else { f.text };
            text(dc, font, c.text, &label, place, DT_VCENTER);
        }
        Kind::Rest => {
            fill(dc, area, if lit { c.raised } else { c.plate });
            let place = RECT {
                top: area.top + f.px(12),
                ..inset(area, f.px(14))
            };
            text(dc, f.strong, c.text, &label, place, DT_TOP | DT_WORDBREAK);
            let place = RECT {
                top: place.top + text_height(f.strong, &label, place.right - place.left),
                bottom: area.bottom,
                ..place
            };
            text(dc, f.small, c.quiet, &note, place, DT_TOP | DT_WORDBREAK);
        }
        Kind::Toggle => {
            fill(dc, area, if lit { c.raised } else { c.plate });
            let pad = f.px(16);
            let (w, h) = (f.px(44), f.px(24));
            let switch = rect([area.right - pad - w, (area.bottom - h) / 2, w, h]);
            fill(dc, switch, if on { c.accent } else { c.off });
            if c.contrast {
                outline(dc, switch, one, c.line);
            }
            let knob = f.px(18);
            let edge = (h - knob) / 2;
            let left = if on {
                switch.right - edge - knob
            } else {
                switch.left + edge
            };
            let knob_color = if on { c.knob_on } else { c.knob };
            fill(dc, rect([left, switch.top + edge, knob, knob]), knob_color);
            let width = switch.left - f.px(14) - pad;
            let title_h = text_height(f.text, &label, width);
            let note_h = text_height(f.small, &note, width);
            let top = (area.bottom - title_h - note_h) / 2;
            let ink = if spec.enabled { c.text } else { c.gray };
            let place = rect([pad, top, width, title_h]);
            text(dc, f.text, ink, &label, place, DT_WORDBREAK);
            let place = rect([pad, top + title_h, width, note_h]);
            text(dc, f.small, c.quiet, &note, place, DT_WORDBREAK);
        }
        Kind::Segment => {
            let (paper, ink) = if on {
                (c.accent, c.on_accent)
            } else if lit {
                (c.raised, c.text)
            } else {
                (c.well, c.quiet)
            };
            fill(dc, area, paper);
            let font = if on { f.section } else { f.small };
            text(dc, font, ink, &label, area, middle);
        }
        Kind::Card(color) => {
            let paper = if on || lit { c.raised } else { c.plate };
            fill(dc, area, paper);
            let words = f.px(34);
            if let Some(picture) = Picture::portrait(color, paper, 4.0 * f.scale) {
                let left = (area.right - picture.width) / 2;
                let top = (area.bottom - words - picture.height) / 2 + f.px(6);
                picture.paint(dc, left, top);
            }
            let place = RECT {
                top: area.bottom - words,
                ..inset(area, f.px(6))
            };
            text(dc, f.text, c.text, &label, place, middle);
        }
        Kind::Preset(which) => {
            let paper = if on || lit { c.raised } else { c.plate };
            fill(dc, area, paper);
            let pad = f.px(14);
            let width = area.right - 2 * pad;
            let title_h = text_height(f.strong, &label, width);
            let note_h = text_height(f.small, &note, width);
            let top = area.bottom - f.px(12) - title_h - note_h;
            // The moments that show the character best.
            let moment = [
                None,
                Some(("sleeping-soundly", 1.5)),
                Some(("in-constant-loop", 2.0)),
                Some(("pixel-confetti-stomp", 1.6)),
            ][which.min(3)];
            let room = top - f.px(12);
            let picture = [3.0, 2.0, 1.0]
                .into_iter()
                .filter_map(|cell| Picture::moment(moment, paper, cell * f.scale))
                .find(|p| p.height <= room && p.width <= width + pad);
            if let Some(picture) = picture {
                let left = (area.right - picture.width) / 2;
                picture.paint(dc, left, f.px(8) + (room - picture.height).max(0) / 2);
            }
            let place = rect([pad, top, width, title_h]);
            text(dc, f.strong, c.text, &label, place, DT_WORDBREAK);
            let place = rect([pad, top + title_h, width, note_h]);
            text(dc, f.small, c.quiet, &note, place, DT_WORDBREAK);
        }
        Kind::Swatch(color) => {
            fill(dc, area, c.plate);
            fill(dc, inset(area, f.px(4)), color);
            if on || lit {
                outline(dc, area, two, if on { c.text } else { c.quiet });
            }
        }
        Kind::Invite => {
            fill(dc, area, if lit { c.plate } else { c.page });
            outline(dc, area, one, c.line);
            let (long, thick) = (f.px(16), two);
            let (x, y) = (area.right / 2, area.bottom / 2 - f.px(12));
            let ink = if spec.enabled { c.quiet } else { c.gray };
            fill(dc, rect([x - long / 2, y - thick / 2, long, thick]), ink);
            fill(dc, rect([x - thick / 2, y - long / 2, thick, long]), ink);
            let place = RECT {
                top: y + f.px(14),
                bottom: y + f.px(38),
                ..area
            };
            text(dc, f.text, ink, &label, place, middle);
        }
        Kind::Button(look) => {
            let below = ground(s, spec).0;
            let (paper, ink) = match look {
                _ if !spec.enabled => (below, c.gray),
                Look::Primary => (c.accent, c.on_accent),
                Look::Plain if lit => (c.off, c.text),
                Look::Plain => (c.raised, c.text),
                Look::Outline if lit => (c.raised, c.text),
                Look::Outline => (below, c.text),
            };
            fill(dc, area, paper);
            if look == Look::Outline || !spec.enabled || c.contrast {
                outline(dc, area, one, c.line);
            }
            if look == Look::Primary && state.hot {
                outline(dc, area, one, c.text);
            }
            let font = if look == Look::Primary {
                f.strong
            } else {
                f.text
            };
            text(dc, font, ink, &label, area, middle);
        }
        Kind::Label(_) | Kind::Slider | Kind::Edit | Kind::Gallery => {}
    }
    if on && matches!(spec.kind, Kind::Card(_) | Kind::Preset(_)) {
        outline(dc, area, two, c.accent);
    }
    if state.focus {
        // Inside the accent line, so that both can be told apart.
        let ring = if on && spec.kind != Kind::Toggle {
            inset(area, two)
        } else {
            area
        };
        let ink = if on && spec.kind == Kind::Segment {
            c.on_accent
        } else {
            c.text
        };
        outline(dc, ring, two, ink);
    }
}

unsafe fn paint_slider(s: &WindowState, draw: &NMCUSTOMDRAW) -> LRESULT {
    let c = &s.colors;
    match (draw.dwDrawStage, draw.dwItemSpec as u32) {
        (CDDS_PREPAINT, _) => CDRF_NOTIFYITEMDRAW as LRESULT,
        (CDDS_ITEMPREPAINT, TBCD_CHANNEL) => {
            let middle = (draw.rc.top + draw.rc.bottom) / 2;
            let half = s.fonts.px(2);
            let line = RECT {
                top: middle - half,
                bottom: middle + half,
                ..draw.rc
            };
            fill(draw.hdc, line, c.off);
            if c.contrast {
                outline(draw.hdc, line, 1, c.line);
            }
            CDRF_SKIPDEFAULT as LRESULT
        }
        (CDDS_ITEMPREPAINT, TBCD_THUMB) => {
            let focus = GetFocus() == draw.hdr.hwndFrom;
            fill(draw.hdc, draw.rc, c.accent);
            if focus {
                outline(draw.hdc, draw.rc, s.fonts.px(2).max(1), c.text);
            }
            CDRF_SKIPDEFAULT as LRESULT
        }
        (CDDS_ITEMPREPAINT, _) => CDRF_SKIPDEFAULT as LRESULT,
        _ => CDRF_DODEFAULT as LRESULT,
    }
}

/// Icons of 16 by 16 squares, drawn as rectangles: x, y, width, height.
const ICONS: [&[[i32; 4]]; PAGE_COUNT] = [
    &[
        [3, 4, 10, 7],
        [1, 6, 2, 3],
        [13, 6, 2, 3],
        [4, 11, 2, 3],
        [10, 11, 2, 3],
    ],
    &[[4, 2, 3, 13], [7, 4, 2, 9], [9, 6, 2, 5]],
    &[
        [7, 1, 2, 4],
        [4, 5, 8, 2],
        [2, 7, 12, 2],
        [4, 9, 8, 2],
        [3, 11, 3, 4],
        [10, 11, 3, 4],
    ],
    &[
        [1, 2, 14, 2],
        [1, 9, 14, 2],
        [1, 4, 2, 5],
        [13, 4, 2, 5],
        [6, 12, 4, 2],
    ],
    &[
        [2, 3, 8, 2],
        [11, 1, 2, 6],
        [2, 10, 3, 2],
        [6, 8, 2, 6],
        [9, 10, 5, 2],
    ],
];
unsafe fn paint_icon(dc: HDC, icon: usize, left: i32, top: i32, size: i32, rgb: u32) {
    let at = |value: i32| value * size / 16;
    for &[x, y, w, h] in ICONS[icon.min(PAGE_COUNT - 1)] {
        let square = RECT {
            left: left + at(x),
            top: top + at(y),
            right: left + at(x + w),
            bottom: top + at(y + h),
        };
        fill(dc, square, rgb);
    }
}
