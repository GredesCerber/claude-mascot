//! Bringing the controls in line with the application state.
use super::*;

pub(super) unsafe fn update_group_buttons(s: &WindowState) {
    let selected = SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_GETCURSEL, 0, 0) >= 0;
    EnableWindow(GetDlgItem(s.hwnd, ID_LOAD_SET), selected as i32);
    EnableWindow(GetDlgItem(s.hwnd, ID_DELETE_SET), selected as i32);
}
pub(super) unsafe fn select_group(s: &WindowState, name: Option<&str>) {
    let index = name
        .and_then(|name| s.company_labels.iter().position(|label| label == name))
        .unwrap_or(usize::MAX);
    SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_SETCURSEL, index, 0);
    update_group_buttons(s);
}
// Only the application can confirm a save. Local control refreshes (e.g.
// pause) must not consume the request before the new labels arrive.
pub(super) unsafe fn sync_companies(s: &mut WindowState) {
    let sets = GetDlgItem(s.hwnd, ID_SET_COMBO);
    if s.company_labels != s.data.company_names {
        let initial = s.company_labels.is_empty();
        SendMessageW(sets, CB_RESETCONTENT, 0, 0);
        for name in &s.data.company_names {
            combo_item(sets, name);
        }
        s.company_labels.clone_from(&s.data.company_names);
        // A delete must not silently arm the next group for deletion.
        if initial && !s.company_labels.is_empty() {
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
        }
    }
    if let Some(name) = s.pending_company.take() {
        select_group(s, Some(&name));
    } else {
        update_group_buttons(s);
    }
}
pub(super) unsafe fn sync_controls(s: &mut WindowState, force: bool) {
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_pet(s.data.selected_pet_id, s.data.body_color);
    }
    let focused = GetFocus();
    if force
        || (focused != s.pet_combo
            && (s.pet_items != s.data.pet_ids || s.pet_labels != s.data.pet_names))
    {
        SendMessageW(s.pet_combo, CB_RESETCONTENT, 0, 0);
        for (index, id) in s.data.pet_ids.iter().enumerate() {
            let name = s
                .data
                .pet_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| crate::localized_format!("Claude #{id}", "Клод №{id}"));
            combo_item(s.pet_combo, &name);
        }
        s.pet_items.clone_from(&s.data.pet_ids);
        s.pet_labels.clone_from(&s.data.pet_names);
    }
    if force || focused != s.pet_combo {
        let selected = s
            .data
            .pet_ids
            .iter()
            .position(|id| *id == s.data.selected_pet_id)
            .unwrap_or(0);
        SendMessageW(s.pet_combo, CB_SETCURSEL, selected, 0);
    }
    if force || focused != s.fps_combo {
        let fps_index = FPS_PRESETS
            .into_iter()
            .chain(s.custom_fps)
            .position(|fps| fps == s.data.fps)
            .unwrap_or_else(|| {
                // Keep the custom row selectable even after choosing a preset.
                if s.custom_fps.replace(s.data.fps).is_some() {
                    SendMessageW(s.fps_combo, CB_DELETESTRING, FPS_PRESETS.len(), 0);
                }
                combo_item(s.fps_combo, &format!("{} FPS", s.data.fps));
                FPS_PRESETS.len()
            });
        SendMessageW(s.fps_combo, CB_SETCURSEL, fps_index, 0);
    }
    if force || focused != s.scale_slider {
        let position = ((s.data.scale * 100.0 - 75.0) / 5.0)
            .round()
            .clamp(0.0, 45.0);
        SendMessageW(s.scale_slider, TBM_SETPOS, 1, position as LPARAM);
    }
    set_text(s.scale_value, &format!("{:.0}%", s.data.scale * 100.0));
    if force || focused != s.intensity {
        SendMessageW(
            s.intensity,
            TBM_SETPOS,
            1,
            s.data.intensity.min(100) as LPARAM,
        );
    }
    set_text(
        s.intensity_value,
        &format!("{}%", s.data.intensity.min(100)),
    );
    for (index, value) in [
        s.data.frequencies.wandering,
        s.data.frequencies.social,
        s.data.frequencies.exploration,
        s.data.frequencies.cursor,
        s.data.frequencies.speech,
    ]
    .iter()
    .enumerate()
    {
        let control = GetDlgItem(s.hwnd, ID_FREQ_BASE + index as i32);
        if force || focused != control {
            SendMessageW(
                control,
                CB_SETCURSEL,
                ((*value as usize + 12) / 25).min(4),
                0,
            );
        }
    }
    EnableWindow(
        GetDlgItem(s.hwnd, ID_ADD_PET),
        (s.data.pet_ids.len() < 8) as i32,
    );
    EnableWindow(
        GetDlgItem(s.hwnd, ID_REMOVE_PET),
        (s.data.pet_ids.len() > 1) as i32,
    );
    for (id, value) in [
        (ID_HIDE_FULLSCREEN, s.data.hide_fullscreen),
        (ID_AUTOSTART, s.data.autostart),
        (ID_BUBBLES, s.data.show_bubbles),
        (ID_REACTIONS, s.data.auto_reactions),
        (ID_ACTIVITIES, s.data.auto_activities),
        (ID_SOCIAL, s.data.social_enabled),
        (ID_DESKTOP, s.data.desktop_perches),
        (ID_UI_PERCHES, s.data.ui_perches),
        (ID_PAUSED, s.data.paused),
        (ID_QUIET_MODE, s.data.quiet_mode),
        (ID_AUTO_UPDATES, s.data.auto_updates),
        (ID_AUTO_INSTALL, s.data.auto_install_updates),
    ] {
        let control = GetDlgItem(s.hwnd, id);
        SendMessageW(
            control,
            BM_SETCHECK,
            if value { BST_CHECKED as usize } else { 0 },
            0,
        );
    }
    if force || (focused != s.min_edit && focused != s.max_edit) {
        set_text(s.min_edit, &compact_number(s.data.min_gap));
    }
    if force || (focused != s.min_edit && focused != s.max_edit) {
        set_text(s.max_edit, &compact_number(s.data.max_gap));
    }
    let color = s.data.body_color & 0x00ff_ffff;
    if color != s.color_value {
        if !s.color_brush.is_null() {
            DeleteObject(s.color_brush as HGDIOBJ);
        }
        s.color_brush = CreateSolidBrush(colorref(color));
        s.color_value = color;
    }
    let has_friends = s.data.pet_ids.len() >= 2;
    for action in cmd::PLAY_GREETING..=cmd::PLAY_FIGHT {
        let button = GetDlgItem(s.hwnd, quick_id(action));
        let was_enabled = GetWindowLongW(button, GWL_STYLE) as u32 & WS_DISABLED == 0;
        if was_enabled != has_friends {
            EnableWindow(button, i32::from(has_friends));
            InvalidateRect(button, null(), 1);
        }
    }
    set_text(
        s.friends_status,
        if has_friends {
            crate::language::text(
                "Available pets will meet up and start playing.",
                "Свободные питомцы подойдут друг к другу и начнут игру.",
            )
        } else {
            crate::language::text(
                "Add a pet in Friends to play together.",
                "Для игр вдвоём добавьте питомца в разделе «Компания».",
            )
        },
    );
    let pause = GetDlgItem(s.hwnd, ID_PAUSE_ALL);
    let title = if s.data.paused {
        crate::language::text("Bring them back", "Вернуть питомцев")
    } else {
        crate::language::text("Do not disturb", "Не мешать")
    };
    let mut current = [0u16; 64];
    let n = GetWindowTextW(pause, current.as_mut_ptr(), 64);
    if String::from_utf16_lossy(&current[..n.max(0) as usize]) != title {
        set_text(pause, title);
        InvalidateRect(pause, null(), 1);
    }
    InvalidateRect(s.color_swatch, null(), 1);
}
