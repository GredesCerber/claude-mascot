//! Turning control notifications into events.
use super::*;

fn scene_command(catalog_index: usize) -> u16 {
    cmd::scene(CATALOG[catalog_index].id)
}

pub(super) fn drain_gallery_runs(s: &mut WindowState) {
    if let Some(gallery) = s.gallery.as_mut() {
        s.events.extend(
            gallery
                .take_runs()
                .into_iter()
                .map(|id| PreferencesEvent::RunAction(scene_command(id))),
        );
    }
}
pub(super) unsafe fn handle_command(s: &mut WindowState, wparam: WPARAM, lparam: LPARAM) {
    let id = (wparam & 0xffff) as i32;
    let code = ((wparam >> 16) & 0xffff) as u32;
    // Keyboard/double-click plays are queued by the child control. Dispatch them
    // before the next click or pet switch can change their target in this frame.
    if matches!(code, BN_CLICKED | CBN_SELCHANGE) {
        drain_gallery_runs(s);
    }
    let control = lparam as HWND;
    if matches!(code, EN_SETFOCUS | CBN_SETFOCUS | BN_SETFOCUS) && !control.is_null() {
        if let Some(child) = s
            .children
            .iter()
            .find(|c| c.hwnd == control && c.page == s.page)
            .copied()
        {
            let mut bounds: RECT = std::mem::zeroed();
            GetWindowRect(control, &mut bounds);
            let top = child.y - s.scroll;
            let bottom = top + bounds.bottom - bounds.top;
            let pos = if top < scale(110, s.dpi) {
                child.y - scale(110, s.dpi)
            } else if bottom > s.client_height - scale(20, s.dpi) {
                s.scroll + bottom - s.client_height + scale(20, s.dpi)
            } else {
                s.scroll
            };
            scroll_to(s, pos.clamp(0, (s.content_height - s.client_height).max(0)));
        }
    }
    match (id, code) {
        (ID_RENAME_PET, BN_CLICKED) | (ID_SAVE_SET, BN_CLICKED) => {
            let edit = GetDlgItem(
                s.hwnd,
                if id == ID_RENAME_PET {
                    ID_NAME_EDIT
                } else {
                    ID_SET_NAME
                },
            );
            // Validate the full input: 64 non-BMP characters already occupy
            // 128 UTF-16 units. Saving a truncated prefix could replace a group.
            let mut value = vec![0u16; GetWindowTextLengthW(edit) as usize + 1];
            let n = GetWindowTextW(edit, value.as_mut_ptr(), value.len() as i32);
            let name = String::from_utf16_lossy(&value[..n.max(0) as usize])
                .trim()
                .to_owned();
            if name.is_empty() {
                set_text(
                    s.company_status,
                    crate::language::text("Enter a name.", "Введите имя."),
                );
            } else if name.chars().count() > 64 || name.chars().any(char::is_control) {
                set_text(
                    s.company_status,
                    crate::language::text(
                        "Use up to 64 characters without control codes.",
                        "Имя: до 64 символов, без управляющих знаков.",
                    ),
                );
            } else if id == ID_SAVE_SET
                && s.data.company_names.len() >= 8
                && !s.data.company_names.contains(&name)
            {
                set_text(
                    s.company_status,
                    crate::language::text(
                        "Up to 8 groups. Delete or replace an existing group.",
                        "До 8 наборов. Удалите или замените существующий.",
                    ),
                );
            } else {
                s.events.push(if id == ID_RENAME_PET {
                    PreferencesEvent::RenamePet(name)
                } else {
                    // Do not leave a different group armed while saving.
                    select_group(s, Some(&name));
                    s.pending_company = Some(name.clone());
                    PreferencesEvent::SaveCompany(name)
                });
            }
        }
        (ID_LOAD_SET, BN_CLICKED) | (ID_DELETE_SET, BN_CLICKED) => {
            // Indices are stale until the queued deletion has been applied.
            if s.events
                .iter()
                .any(|e| matches!(e, PreferencesEvent::DeleteCompany(_)))
            {
                return;
            }
            let index = SendMessageW(GetDlgItem(s.hwnd, ID_SET_COMBO), CB_GETCURSEL, 0, 0);
            if index >= 0 && (index as usize) < s.data.company_names.len() {
                s.events.push(if id == ID_LOAD_SET {
                    PreferencesEvent::LoadCompany(index as usize)
                } else {
                    // A repeated click in this frame would otherwise remove
                    // the group that shifts into the same index.
                    s.pending_company = None;
                    select_group(s, None);
                    PreferencesEvent::DeleteCompany(index as usize)
                });
            } else {
                set_text(
                    s.company_status,
                    crate::language::text("Choose a saved group.", "Выберите сохранённый набор."),
                );
            }
        }
        (ID_SET_COMBO, CBN_SELCHANGE) => update_group_buttons(s),
        (ID_ADD_PET, BN_CLICKED) => s.events.push(PreferencesEvent::AddPet),
        (ID_REMOVE_PET, BN_CLICKED) => s.events.push(PreferencesEvent::RemovePet),
        (ID_RETURN_ALL, BN_CLICKED) => s.events.push(PreferencesEvent::ReturnAll),
        (id, BN_CLICKED) if (ID_PRESET_BASE..ID_PRESET_BASE + 3).contains(&id) => {
            s.data.frequencies =
                Frequencies::uniform([25, 75, 100][(id - ID_PRESET_BASE) as usize]);
            s.events
                .push(PreferencesEvent::SetFrequencies(s.data.frequencies));
            sync_controls(s, true);
        }
        (id, CBN_SELCHANGE) if (ID_FREQ_BASE..ID_FREQ_BASE + 5).contains(&id) => {
            let value = (SendMessageW(control, CB_GETCURSEL, 0, 0).clamp(0, 4) * 25) as u8;
            match id - ID_FREQ_BASE {
                0 => s.data.frequencies.wandering = value,
                1 => s.data.frequencies.social = value,
                2 => s.data.frequencies.exploration = value,
                3 => s.data.frequencies.cursor = value,
                _ => s.data.frequencies.speech = value,
            }
            s.events
                .push(PreferencesEvent::SetFrequencies(s.data.frequencies));
        }
        (ID_PAUSE_ALL, BN_CLICKED) => {
            s.data.paused = !s.data.paused;
            s.events.push(PreferencesEvent::TogglePaused(s.data.paused));
            sync_controls(s, false);
        }
        (ID_CLEAR_SEARCH, BN_CLICKED) => {
            let search = GetDlgItem(s.hwnd, ID_ACTIVITY_SEARCH);
            SetFocus(search);
            set_text(search, "");
        }
        (ID_ACTIVITY_SEARCH, EN_CHANGE) => {
            let mut query = [0u16; 256];
            let n = GetWindowTextW(control, query.as_mut_ptr(), 256);
            filter_activities(s, &String::from_utf16_lossy(&query[..n.max(0) as usize]));
        }
        (id, BN_CLICKED) if (ID_NAV_BASE..ID_NAV_BASE + PAGES.len() as i32).contains(&id) => {
            select_page(s, (id - ID_NAV_BASE) as usize);
        }
        (id, BN_CLICKED)
            if id == quick_id(cmd::CHECK_UPDATES) || id == quick_id(cmd::UPDATE_RESULT) =>
        {
            s.events
                .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16));
        }
        (ID_PET, CBN_SELCHANGE) => {
            let index = SendMessageW(s.pet_combo, CB_GETCURSEL, 0, 0) as usize;
            if let Some(id) = s.data.pet_ids.get(index) {
                s.data.selected_pet_id = *id;
                s.events.push(PreferencesEvent::SelectPet(*id));
            }
        }
        (ID_LANGUAGE, CBN_SELCHANGE) => {
            use crate::language::Language;
            let language = match SendMessageW(control, CB_GETCURSEL, 0, 0) {
                0 => Language::English,
                1 => Language::Russian,
                _ => return,
            };
            if language != crate::language::current() {
                s.events.push(PreferencesEvent::SetLanguage(language));
            }
        }
        (ID_FPS, CBN_SELCHANGE) => {
            let index = SendMessageW(s.fps_combo, CB_GETCURSEL, 0, 0) as usize;
            if let Some(fps) = FPS_PRESETS.into_iter().chain(s.custom_fps).nth(index) {
                s.data.fps = fps;
                s.events.push(PreferencesEvent::SetFps(fps));
            }
        }
        (ID_RESET_SCALE, BN_CLICKED) => {
            s.data.scale = 1.0;
            SendMessageW(s.scale_slider, TBM_SETPOS, 1, 5);
            set_text(s.scale_value, "100%");
            s.events.push(PreferencesEvent::SetScale(1.0));
        }
        (ID_DISTINCT_COLORS, BN_CLICKED) => s
            .events
            .push(PreferencesEvent::RunAction(cmd::DISTINCT_COLORS)),
        (ID_COLOR_BUTTON, BN_CLICKED) => s.events.push(PreferencesEvent::ChooseColor),
        (ID_RESET_COLOR, BN_CLICKED) => s.events.push(PreferencesEvent::ResetColor),
        (ID_ACTIVITY, GALLERY_CHANGED) => update_activity_status(s),
        (ID_RUN_ACTIVITY, BN_CLICKED) => {
            if let Some(catalog_index) = s.gallery.as_mut().and_then(|g| g.restart_selected()) {
                s.events
                    .push(PreferencesEvent::RunAction(scene_command(catalog_index)));
            }
        }
        (ID_MIN_GAP, EN_KILLFOCUS) | (ID_MAX_GAP, EN_KILLFOCUS) => {
            // Moving between the two fields is still one edit of the range.
            let focused = GetFocus();
            if focused == s.min_edit || focused == s.max_edit {
                return;
            }
            let min = parse_edit(s.min_edit, f64::NAN);
            let max = parse_edit(s.max_edit, f64::NAN);
            if crate::settings::valid_personal_space(min, max) {
                if min == s.data.min_gap && max == s.data.max_gap {
                    return;
                }
                s.data.min_gap = min;
                s.data.max_gap = max;
                set_text(
                    s.spacing_status,
                    crate::language::text(
                        "Spacing updated for all pets.",
                        "Расстояние обновлено для всех питомцев.",
                    ),
                );
                s.events.push(PreferencesEvent::SetSpacing(min, max));
            } else {
                set_text(
                    s.spacing_status,
                    crate::language::text(
                        "Min: 8–256 px. Max: up to 512 px, at least 8 px above min.",
                        "Минимум 8–256 px. Максимум до 512 px и на 8 px больше минимума.",
                    ),
                );
            }
        }
        (_, BN_CLICKED)
            if id == ID_HIDE_FULLSCREEN
                || id == ID_AUTOSTART
                || id == ID_BUBBLES
                || id == ID_REACTIONS
                || id == ID_ACTIVITIES
                || id == ID_SOCIAL
                || id == ID_DESKTOP
                || id == ID_UI_PERCHES
                || id == ID_PAUSED
                || id == ID_QUIET_MODE
                || id == ID_AUTO_UPDATES
                || id == ID_AUTO_INSTALL =>
        {
            let value = SendMessageW(control, BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
            match id {
                ID_HIDE_FULLSCREEN => {
                    s.data.hide_fullscreen = value;
                    s.events.push(PreferencesEvent::ToggleHideFullscreen(value));
                }
                ID_AUTOSTART => {
                    s.data.autostart = value;
                    s.events.push(PreferencesEvent::ToggleAutostart(value));
                }
                ID_BUBBLES => {
                    s.data.show_bubbles = value;
                    s.events.push(PreferencesEvent::ToggleBubbles(value));
                }
                ID_QUIET_MODE => {
                    s.data.quiet_mode = value;
                    s.events.push(PreferencesEvent::ToggleQuietMode(value));
                }
                ID_REACTIONS => {
                    s.data.auto_reactions = value;
                    s.events.push(PreferencesEvent::ToggleReactions(value));
                }
                ID_ACTIVITIES => {
                    s.data.auto_activities = value;
                    s.events.push(PreferencesEvent::ToggleActivities(value));
                }
                ID_SOCIAL => {
                    s.data.social_enabled = value;
                    s.events.push(PreferencesEvent::ToggleSocial(value));
                }
                ID_UI_PERCHES => {
                    s.data.ui_perches = value;
                    s.events.push(PreferencesEvent::ToggleUiPerches(value));
                }
                ID_DESKTOP => {
                    s.data.desktop_perches = value;
                    s.events.push(PreferencesEvent::ToggleDesktop(value));
                }
                ID_AUTO_UPDATES => {
                    s.data.auto_updates = value;
                    s.events.push(PreferencesEvent::ToggleAutoUpdates(value));
                }
                ID_AUTO_INSTALL => {
                    s.data.auto_install_updates = value;
                    s.events.push(PreferencesEvent::ToggleAutoInstall(value));
                }
                _ => {
                    s.data.paused = value;
                    s.events.push(PreferencesEvent::TogglePaused(value));
                }
            }
        }
        _ if code == BN_CLICKED && (quick_id(cmd::WALK)..=quick_id(cmd::CHASE)).contains(&id) => s
            .events
            .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16)),
        _ if code == BN_CLICKED
            && (quick_id(cmd::JUMP)..=quick_id(cmd::LOOK_AROUND)).contains(&id) =>
        {
            s.events
                .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16))
        }
        _ if code == BN_CLICKED
            && (quick_id(cmd::PLAY_ANY)..=quick_id(cmd::PLAY_FIGHT)).contains(&id) =>
        {
            s.events
                .push(PreferencesEvent::RunAction((id - ID_QUICK_BASE) as u16))
        }
        _ => {}
    }
}
