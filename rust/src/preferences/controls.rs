//! Bringing the native controls into line with the list of a page.
use super::*;

pub(super) struct Control {
    pub hwnd: HWND,
    pub spec: Spec,
}

impl WindowState {
    pub fn control(&self, id: i32) -> Option<&Control> {
        self.bar.iter().chain(&self.items).find(|c| c.spec.id == id)
    }
    pub fn hwnd_of(&self, id: i32) -> HWND {
        self.control(id).map_or(null_mut(), |c| c.hwnd)
    }
    pub fn control_of(&self, hwnd: HWND) -> Option<&Control> {
        self.bar.iter().chain(&self.items).find(|c| c.hwnd == hwnd)
    }
}

/// Lay out both parts of the window anew and change only what is different.
pub(super) unsafe fn refresh(s: &mut WindowState) {
    // New controls are of the version that lets us paint them.
    let _styles = VisualStyles::enter();
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(s.hwnd, &mut client);
    let (width, height) = (client.right, client.bottom);
    let bar_w = s.fonts.px(BAR_W);
    let bar = bar(&s.data, &s.view, &s.fonts, bar_w, height);
    let mut controls = std::mem::take(&mut s.bar);
    reconcile(s, s.hwnd, &mut controls, bar, 0);
    s.bar = controls;

    let panel_w = (width - bar_w).max(1);
    SetWindowPos(
        s.panel,
        null_mut(),
        bar_w,
        0,
        panel_w,
        height.max(1),
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    s.panel_height = height.max(1);
    // Room for the scroll bar is always kept, so that a page does not change
    // its width when the bar comes or goes.
    let visible_w = panel_w - GetSystemMetricsForDpi(SM_CXVSCROLL, (96.0 * s.fonts.scale) as u32);
    let page = page(&s.data, &s.view, &s.fonts, visible_w);
    s.page_height = page.height;
    if s.plates != page.plates {
        s.plates = page.plates;
        InvalidateRect(s.panel, null(), 1);
    }
    let furthest = (s.page_height - s.panel_height).max(0);
    let scroll = s.scroll().clamp(0, furthest);
    s.moved = scroll != s.scroll();
    s.scrolls[s.view.page] = scroll;
    // Other controls: nothing of them shows before all are in place.
    let rebuilt = !same_controls(&s.items, &page.specs) && IsWindowVisible(s.panel) != 0;
    if rebuilt {
        SendMessageW(s.panel, WM_SETREDRAW, 0, 0);
    }
    let mut controls = std::mem::take(&mut s.items);
    reconcile(s, s.panel, &mut controls, page.specs, scroll);
    s.items = controls;
    if std::mem::take(&mut s.moved) {
        InvalidateRect(s.panel, null(), 1);
    }
    show_scroll(s);
    if rebuilt {
        SendMessageW(s.panel, WM_SETREDRAW, 1, 0);
        show_at_once(s);
    }
}

/// Whether the page has the same controls as before, one after the other.
fn same_controls(controls: &[Control], specs: &[Spec]) -> bool {
    controls.len() == specs.len()
        && controls
            .iter()
            .zip(specs)
            .all(|(old, new)| old.spec.id == new.id && reusable(&old.spec, new))
}

/// Put the page on the screen as one picture. Each control paints itself, and
/// one by one they would come up on top of what was there before.
unsafe fn show_at_once(s: &WindowState) {
    #[link(name = "user32")]
    extern "system" {
        fn PrintWindow(hwnd: HWND, dc: HDC, flags: u32) -> i32;
    }
    const CLIENT_ONLY: u32 = 1;
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(s.panel, &mut client);
    let (w, h) = (client.right.max(1), client.bottom.max(1));
    // This once over the controls as well, not only between them.
    let style = GetWindowLongW(s.panel, GWL_STYLE);
    SetWindowLongW(s.panel, GWL_STYLE, style & !(WS_CLIPCHILDREN as i32));
    let screen = GetDCEx(s.panel, null_mut(), DCX_CACHE);
    let memory = CreateCompatibleDC(screen);
    let bitmap = CreateCompatibleBitmap(screen, w, h);
    let previous = SelectObject(memory, bitmap);
    let printed = PrintWindow(s.panel, memory, CLIENT_ONLY) != 0;
    // The bar marks the section in the same moment.
    for control in &s.bar {
        UpdateWindow(control.hwnd);
    }
    if printed {
        BitBlt(screen, 0, 0, w, h, memory, 0, 0, SRCCOPY);
    }
    SelectObject(memory, previous);
    DeleteObject(bitmap);
    DeleteDC(memory);
    ReleaseDC(s.panel, screen);
    SetWindowLongW(s.panel, GWL_STYLE, style);
    // The same once more in their own way, with the scroll bar, and the bar
    // with the sections along with it.
    RedrawWindow(
        s.panel,
        null(),
        null_mut(),
        RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN,
    );
    RedrawWindow(s.hwnd, null(), null_mut(), RDW_UPDATENOW | RDW_ALLCHILDREN);
}

unsafe fn reconcile(
    s: &mut WindowState,
    parent: HWND,
    controls: &mut Vec<Control>,
    specs: Vec<Spec>,
    scroll: i32,
) {
    let same_order = same_controls(controls, &specs);
    let mut old: Vec<Option<Control>> = std::mem::take(controls).into_iter().map(Some).collect();
    // The tab stop of a group is at its choice, or at its first member.
    let mut stops = vec![false; specs.len()];
    let mut start = 0;
    for i in 0..specs.len() {
        if specs[i].first {
            start = i;
        }
        let group_ends = specs.get(i + 1).is_none_or(|next| next.first);
        if specs[i].kind.is_choice() && group_ends {
            let chosen = (start..=i).find(|&at| specs[at].on).unwrap_or(start);
            stops[chosen] = true;
        }
    }
    let mut previous = HWND_TOP;
    for (spec, stop) in specs.into_iter().zip(stops) {
        let found = old
            .iter_mut()
            .find(|c| {
                c.as_ref()
                    .is_some_and(|c| c.spec.id == spec.id && reusable(&c.spec, &spec))
            })
            .and_then(Option::take);
        let fresh = found.is_none();
        let (hwnd, before) = match found {
            Some(control) => (control.hwnd, Some(control.spec)),
            None => (create(s, parent, &spec), None),
        };
        if hwnd.is_null() {
            continue;
        }
        let [x, y, w, h] = spec.place;
        if fresh || !same_order || before.as_ref().is_some_and(|b| b.place != spec.place) || s.moved
        {
            SetWindowPos(
                hwnd,
                previous,
                x,
                y - scroll,
                w,
                h,
                SWP_NOACTIVATE | if same_order { SWP_NOZORDER } else { 0 },
            );
        }
        previous = hwnd;
        bring_up_to_date(s, hwnd, &spec, before.as_ref(), stop);
        controls.push(Control { hwnd, spec });
    }
    let focus = GetFocus();
    let mut lost_focus = false;
    for control in old.into_iter().flatten() {
        lost_focus |= control.hwnd == focus && !focus.is_null();
        if control.spec.kind == Kind::Gallery {
            s.gallery = None;
        } else {
            DestroyWindow(control.hwnd);
        }
    }
    if lost_focus {
        // The control under the user's fingers is gone. Stay on this page.
        let next = controls
            .iter()
            .find(|c| c.spec.kind == Kind::Edit)
            .or_else(|| s.bar.iter().find(|c| c.spec.on));
        if let Some(next) = next {
            SetFocus(next.hwnd);
        }
    }
}

fn reusable(old: &Spec, new: &Spec) -> bool {
    std::mem::discriminant(&old.kind) == std::mem::discriminant(&new.kind)
        && old.kind.style() == new.kind.style()
}

unsafe fn create(s: &mut WindowState, parent: HWND, spec: &Spec) -> HWND {
    if spec.kind == Kind::Gallery {
        let [x, y, w, h] = spec.place;
        let gallery =
            AnimationGallery::new(parent, spec.id, x, y, w, h, s.fonts.scale, s.fonts.text);
        s.gallery = gallery.ok();
        return s.gallery.as_ref().map_or(null_mut(), |g| g.hwnd());
    }
    let hwnd = CreateWindowExW(
        0,
        wide(spec.kind.class()).as_ptr(),
        null(),
        WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | spec.kind.style(),
        0,
        0,
        0,
        0,
        parent,
        spec.id as usize as HMENU,
        GetModuleHandleW(null()),
        null_mut(),
    );
    match spec.kind {
        // Reaching a choice with Tab must not choose it.
        kind if kind.is_choice() => {
            SendMessageW(hwnd, BM_SETDONTCLICK, 1, 0);
        }
        Kind::Slider => {
            SendMessageW(hwnd, TBM_SETRANGEMIN, 0, 75);
            SendMessageW(hwnd, TBM_SETRANGEMAX, 0, 300);
            SendMessageW(hwnd, TBM_SETLINESIZE, 0, 5);
            SendMessageW(hwnd, TBM_SETPAGESIZE, 0, 25);
        }
        Kind::Edit => {
            SendMessageW(hwnd, EM_SETLIMITTEXT, 256, 0);
        }
        _ => {}
    }
    hwnd
}

unsafe fn bring_up_to_date(
    s: &mut WindowState,
    hwnd: HWND,
    spec: &Spec,
    before: Option<&Spec>,
    stop: bool,
) {
    let fresh = before.is_none();
    // The words of another page may need another font.
    let other_kind = before.is_some_and(|b| b.kind != spec.kind);
    if fresh || s.new_fonts || other_kind {
        let font = match spec.kind {
            Kind::Label(ink) => s.fonts.ink(ink),
            _ => s.fonts.text,
        };
        if spec.kind != Kind::Gallery {
            SendMessageW(hwnd, WM_SETFONT, font as usize, 0);
        }
    }
    let changed = before != Some(spec);
    match spec.kind {
        Kind::Edit => {
            // What the user is typing wins over a value that is only repeated.
            let other_value = before.is_none_or(|b| b.text != spec.text);
            if other_value && (fresh || GetFocus() != hwnd || s.replace_edits) {
                set_text(hwnd, &spec.text);
            }
            if before.is_none_or(|b| b.note != spec.note) {
                SendMessageW(
                    hwnd,
                    EM_SETCUEBANNER,
                    1,
                    wide(&spec.note).as_ptr() as LPARAM,
                );
            }
        }
        Kind::Slider => {
            set_text(hwnd, &spec.text);
            let percent = (s.data.scale * 100.0).round_ties_even() as LRESULT;
            if GetCapture() != hwnd && SendMessageW(hwnd, TBM_GETPOS, 0, 0) != percent {
                SendMessageW(hwnd, TBM_SETPOS, 1, percent as LPARAM);
                // It has painted itself at once, while nobody knew it.
                InvalidateRect(hwnd, null(), 0);
            }
        }
        Kind::Gallery => {
            let items = matching_activities(&s.view.query);
            let color = s.data.selected_color();
            let (scale, font) = (s.fonts.scale, s.fonts.text);
            let new_fonts = s.new_fonts;
            if let Some(gallery) = s.gallery.as_mut() {
                if new_fonts {
                    gallery.set_display(scale, font);
                }
                if gallery.items() != items {
                    gallery.set_items(items);
                }
                gallery.set_pet(s.data.selected_pet_id, color);
                gallery.set_active(IsWindowVisible(s.hwnd) != 0);
            }
        }
        _ if changed => {
            // Screen readers say both lines.
            let name = if spec.note.is_empty() {
                spec.text.clone()
            } else if spec.text == "×" {
                spec.note.clone()
            } else {
                format!("{}\n{}", spec.text, spec.note)
            };
            set_text(hwnd, &name);
        }
        _ => {}
    }
    if spec.kind.is_button() {
        let on = if spec.on { BST_CHECKED } else { BST_UNCHECKED };
        if (spec.kind.is_choice() || spec.kind == Kind::Toggle)
            && SendMessageW(hwnd, BM_GETCHECK, 0, 0) != on as LRESULT
        {
            SendMessageW(hwnd, BM_SETCHECK, on as usize, 0);
        }
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let mut wanted = style & !WS_GROUP;
    if spec.first {
        wanted |= WS_GROUP;
    }
    if spec.kind.is_choice() {
        wanted = wanted & !WS_TABSTOP | if stop { WS_TABSTOP } else { 0 };
    }
    if wanted != style {
        SetWindowLongW(hwnd, GWL_STYLE, wanted as i32);
    }
    if (style & WS_DISABLED == 0) != spec.enabled {
        if GetFocus() == hwnd {
            // Or the keyboard would be dead.
            let bar = GetDlgItem(s.hwnd, ID_NAV_BASE + s.view.page as i32);
            SetFocus(bar);
        }
        EnableWindow(hwnd, i32::from(spec.enabled));
    }
    if changed || s.new_fonts {
        InvalidateRect(hwnd, null(), 0);
    }
}

pub(super) unsafe fn set_text(hwnd: HWND, text: &str) {
    // Do not redraw labels or reset an edit's selection without a need.
    if text_of(hwnd) != text {
        SetWindowTextW(hwnd, wide(text).as_ptr());
    }
}
pub(super) unsafe fn text_of(hwnd: HWND) -> String {
    let mut text = vec![0u16; GetWindowTextLengthW(hwnd) as usize + 1];
    let length = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32);
    String::from_utf16_lossy(&text[..length.max(0) as usize])
}

unsafe fn show_scroll(s: &mut WindowState) {
    let info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: (s.page_height - 1).max(0),
        nPage: s.panel_height as u32,
        nPos: s.scroll(),
        nTrackPos: 0,
    };
    SetScrollInfo(s.panel, SB_VERT, &info, 1);
    view_gallery(s);
}

/// The gallery paints only what the page shows of it.
unsafe fn view_gallery(s: &mut WindowState) {
    let scroll = s.scroll();
    let Some([_, y, _, h]) = s.control(ID_GALLERY).map(|c| c.spec.place) else {
        return;
    };
    let top = (scroll - y).clamp(0, h);
    let bottom = (scroll + s.panel_height - y).clamp(0, h);
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_view(top, bottom - top);
    }
}

pub(super) unsafe fn scroll_to(s: &mut WindowState, to: i32) {
    let to = to.clamp(0, (s.page_height - s.panel_height).max(0));
    let by = s.scroll() - to;
    if by == 0 {
        return;
    }
    s.scrolls[s.view.page] = to;
    ScrollWindowEx(
        s.panel,
        0,
        by,
        null(),
        null(),
        null_mut(),
        null_mut(),
        SW_SCROLLCHILDREN | SW_INVALIDATE | SW_ERASE,
    );
    show_scroll(s);
}

pub(super) unsafe fn scroll_by_bar(s: &mut WindowState, command: i32) {
    let mut info: SCROLLINFO = std::mem::zeroed();
    info.cbSize = size_of::<SCROLLINFO>() as u32;
    info.fMask = SIF_TRACKPOS;
    GetScrollInfo(s.panel, SB_VERT, &mut info);
    let line = s.fonts.px(40);
    let page = (s.panel_height - line).max(line);
    let to = match command {
        SB_LINEUP => s.scroll() - line,
        SB_LINEDOWN => s.scroll() + line,
        SB_PAGEUP => s.scroll() - page,
        SB_PAGEDOWN => s.scroll() + page,
        SB_TOP => 0,
        SB_BOTTOM => s.page_height,
        SB_THUMBPOSITION | SB_THUMBTRACK => info.nTrackPos,
        _ => return,
    };
    scroll_to(s, to);
}

pub(super) unsafe fn scroll_by_wheel(s: &mut WindowState, delta: i32) {
    // Precision wheels may deliver fractions of one detent.
    s.wheel_remainder += delta * s.fonts.px(100);
    let distance = s.wheel_remainder / WHEEL_DELTA as i32;
    s.wheel_remainder %= WHEEL_DELTA as i32;
    scroll_to(s, s.scroll() - distance);
}

/// Scroll so that this part of the page can be seen.
unsafe fn scroll_into_view(s: &mut WindowState, top: i32, bottom: i32) {
    let room = s.fonts.px(16);
    if top - room < s.scroll() {
        scroll_to(s, top - room);
    } else if bottom + room > s.scroll() + s.panel_height {
        scroll_to(s, bottom + room - s.panel_height);
    }
}

/// Keep the control with the keyboard focus in view.
pub(super) unsafe fn follow_focus(s: &mut WindowState) {
    let focus = GetFocus();
    if s.focus == focus {
        return;
    }
    s.focus = focus;
    show_control(s, focus);
}

/// Scroll the page to one of its controls.
pub(super) unsafe fn show_control(s: &mut WindowState, hwnd: HWND) {
    let Some((kind, [_, y, _, h])) = s
        .items
        .iter()
        .find(|c| c.hwnd == hwnd)
        .map(|c| (c.spec.kind, c.spec.place))
    else {
        return;
    };
    if kind == Kind::Gallery {
        follow_card(s);
    } else {
        scroll_into_view(s, y, y + h);
    }
}

pub(super) unsafe fn follow_card(s: &mut WindowState) {
    let Some(y) = s.control(ID_GALLERY).map(|c| c.spec.place[1]) else {
        return;
    };
    if let Some(card) = s.gallery.as_ref().and_then(|g| g.selected_bounds()) {
        scroll_into_view(s, y + card.top, y + card.bottom);
    }
}

/// Which control of Windows stands for it.
impl Kind {
    pub fn is_button(self) -> bool {
        !matches!(
            self,
            Self::Label(_) | Self::Slider | Self::Edit | Self::Gallery
        )
    }
    pub fn class(self) -> &'static str {
        match self {
            Self::Label(_) => "STATIC",
            Self::Slider => "msctls_trackbar32",
            Self::Edit => "EDIT",
            Self::Gallery => "",
            _ => "BUTTON",
        }
    }
    pub fn style(self) -> u32 {
        const SS_NOPREFIX: u32 = 0x80;
        match self {
            Self::Label(_) => SS_NOPREFIX,
            Self::Slider => TBS_HORZ | TBS_BOTH | TBS_NOTICKS | WS_TABSTOP,
            Self::Edit => WS_TABSTOP | ES_AUTOHSCROLL as u32,
            Self::Gallery => WS_TABSTOP,
            Self::Toggle => (BS_AUTOCHECKBOX | BS_MULTILINE) as u32 | WS_TABSTOP,
            // The tab stop of a group is set where the choice is.
            _ if self.is_choice() => BS_AUTORADIOBUTTON as u32,
            _ => (BS_PUSHBUTTON | BS_MULTILINE) as u32 | WS_TABSTOP,
        }
    }
}
