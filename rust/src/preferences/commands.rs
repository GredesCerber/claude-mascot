//! What the controls tell, handed on to `acts`.
use super::*;

impl WindowState {
    pub(super) fn acts(&mut self) -> Acts<'_> {
        Acts {
            data: &mut self.data,
            view: &mut self.view,
            events: &mut self.events,
        }
    }
}

pub(super) fn drain_gallery_runs(s: &mut WindowState) {
    let runs = s.gallery.as_mut().map(|g| g.take_runs());
    for index in runs.into_iter().flatten() {
        s.acts().run(cmd::scene(CATALOG[index].id));
    }
}

pub(super) unsafe fn handle_command(s: &mut WindowState, wparam: WPARAM, lparam: LPARAM) {
    let id = (wparam & 0xffff) as i32;
    let code = ((wparam >> 16) & 0xffff) as u32;
    let control = lparam as HWND;
    // An edit that goes away with its page loses the focus once more.
    if code == EN_KILLFOCUS && s.control_of(control).is_none() {
        return;
    }
    match (id, code) {
        (ID_GALLERY, GALLERY_CHANGED) => {
            follow_card(s);
            return;
        }
        (ID_NAME_EDIT, EN_KILLFOCUS) => {
            rename(s);
        }
        (ID_MIN_GAP | ID_MAX_GAP, EN_KILLFOCUS) => {
            // Moving between the two fields is still one edit of the range.
            let focused = GetFocus();
            if focused.is_null()
                || focused != s.hwnd_of(ID_MIN_GAP) && focused != s.hwnd_of(ID_MAX_GAP)
            {
                set_own_spacing(s);
            }
        }
        (ID_SEARCH, EN_CHANGE) => {
            let query = text_of(control);
            if query == s.view.query {
                return;
            }
            s.view.query = query;
        }
        (_, BN_CLICKED) if !control.is_null() => {
            // Plays from the keyboard wait in the gallery. Dispatch them before
            // this click can change the pet they are for.
            drain_gallery_runs(s);
            clicked(s, id, control);
        }
        _ => return,
    }
    // The list may drop the very control that sent this message, so it is
    // renewed after the message.
    PostMessageW(s.hwnd, REFRESH, 0, 0);
}

unsafe fn clicked(s: &mut WindowState, id: i32, control: HWND) {
    if s.control(id).is_none_or(|c| !c.spec.enabled) {
        return;
    }
    let on = SendMessageW(control, BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT;
    match s.acts().click(id, on) {
        After::Nothing => {}
        After::Page(page) => select_page(s, page),
        After::AskHowLong => {
            PostMessageW(s.hwnd, ASK_HOW_LONG, 0, 0);
        }
        After::SaveCompany => save_company(s),
    }
}

/// Keep what stands in the name field. False if it is no name.
unsafe fn rename(s: &mut WindowState) -> bool {
    let edit = s.hwnd_of(ID_NAME_EDIT);
    if !edit.is_null() && s.acts().rename(&text_of(edit)) {
        set_text(edit, s.data.selected_name());
        return false;
    }
    true
}

unsafe fn set_own_spacing(s: &mut WindowState) {
    let [min, max] = [ID_MIN_GAP, ID_MAX_GAP].map(|id| text_of(s.hwnd_of(id)));
    s.acts().set_own_spacing(&min, &max);
}

unsafe fn save_company(s: &mut WindowState) {
    let name = text_of(s.hwnd_of(ID_SET_NAME));
    s.acts().save_company(&name);
}

pub(super) unsafe fn select_page(s: &mut WindowState, page: usize) {
    if page >= PAGE_COUNT || page == s.view.page {
        return;
    }
    if !commit_edits(s) {
        // The page says below what is wrong with the name.
        return;
    }
    s.acts().open_page(page);
    s.wheel_remainder = 0;
}

/// What an edit still holds counts, whichever way the user leaves it. False if
/// it is no name.
pub(super) unsafe fn commit_edits(s: &mut WindowState) -> bool {
    let focus = GetFocus();
    if focus.is_null() {
        return true;
    }
    if focus == s.hwnd_of(ID_NAME_EDIT) {
        return rename(s);
    } else if focus == s.hwnd_of(ID_MIN_GAP) || focus == s.hwnd_of(ID_MAX_GAP) {
        set_own_spacing(s);
    }
    true
}

/// Enter. A dialog without a default button leaves it to its window.
pub(super) unsafe fn accept(s: &mut WindowState) {
    let focus = GetFocus();
    let Some((id, kind)) = s.control_of(focus).map(|c| (c.spec.id, c.spec.kind)) else {
        return;
    };
    match id {
        ID_SET_NAME => save_company(s),
        _ if kind == Kind::Edit => {
            commit_edits(s);
            SendMessageW(focus, EM_SETSEL, 0, -1);
        }
        _ if kind.is_button() => {
            SendMessageW(focus, BM_CLICK, 0, 0);
        }
        _ => {}
    }
    PostMessageW(s.hwnd, REFRESH, 0, 0);
}

pub(super) unsafe fn slide(s: &mut WindowState) {
    let slider = s.hwnd_of(ID_SCALE);
    let percent = SendMessageW(slider, TBM_GETPOS, 0, 0) as i32;
    let mut step = scale_step(f64::from(percent) / 100.0);
    // The wheel may move it by less than a step, which is one all the same.
    if GetCapture() != slider && step == scale_step(s.data.scale) {
        step += (percent - (s.data.scale * 100.0).round() as i32).signum();
    }
    let snapped = 75 + step * 5;
    if percent != snapped {
        SendMessageW(slider, TBM_SETPOS, 1, snapped as LPARAM);
    }
    if s.acts().set_scale_step(step) {
        PostMessageW(s.hwnd, REFRESH, 0, 0);
    }
}
