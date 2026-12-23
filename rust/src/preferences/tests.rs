use super::*;
#[test]
fn language_switch_rebuilds_labels_and_keeps_bilingual_gallery_search() {
    use crate::language::{self, Language};
    for (from, to, expected) in [
        (Language::English, Language::Russian, "Actions"),
        (Language::Russian, Language::English, "Действия"),
    ] {
        language::set(from);
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            select_page(&mut panel.state, 4);
            let language = GetDlgItem(panel.hwnd, ID_LANGUAGE);
            let button = GetDlgItem(panel.hwnd, ID_NAV_BASE + ACTIONS as i32);
            let mut title = [0u16; 64];
            let n = GetWindowTextW(button, title.as_mut_ptr(), 64);
            assert_eq!(String::from_utf16_lossy(&title[..n as usize]), expected);
            assert_eq!(
                SendMessageW(language, CB_GETCURSEL, 0, 0),
                isize::from(from == Language::Russian)
            );
            SendMessageW(
                language,
                CB_SETCURSEL,
                usize::from(to == Language::Russian),
                0,
            );
            SendMessageW(
                panel.hwnd,
                WM_COMMAND,
                ((CBN_SELCHANGE as usize) << 16) | ID_LANGUAGE as usize,
                language as isize,
            );
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetLanguage(to)]);
            for query in ["dumbbell", "гантель"] {
                filter_activities(&mut panel.state, query);
                assert_eq!(panel.state.activity_items, vec![44]); // the barbell
            }
        }
    }
    language::set(Language::English);
}
#[test]
fn moving_between_monitor_scales_reflows_existing_controls_without_drift() {
    let panel = PreferencesWindow::new().unwrap();
    unsafe {
        let selected = panel.state.gallery.as_ref().unwrap().selected();
        for dpi in [120usize, 192, 96, 144, 120] {
            let factor = dpi as f64 / 96.0;
            let bounds = RECT {
                left: 0,
                top: 0,
                right: scale(850, factor),
                bottom: scale(640, factor),
            };
            SendMessageW(
                panel.hwnd,
                WM_DPICHANGED,
                dpi | (dpi << 16),
                &bounds as *const _ as isize,
            );
            assert_eq!(panel.state.dpi, factor);
            let gallery = panel
                .state
                .children
                .iter()
                .find(|c| c.hwnd == panel.state.activity_gallery)
                .unwrap();
            assert_eq!(
                (gallery.x, gallery.y),
                (scale(220, factor), scale(292, factor))
            );
            assert_eq!(panel.state.gallery.as_ref().unwrap().selected(), selected);
            assert_eq!(
                SendMessageW(panel.state.pet_combo, WM_GETFONT, 0, 0),
                panel.state.font as isize
            );
            // The OS may clamp the suggested size to the test display.
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(panel.hwnd, &mut client);
            assert_eq!(panel.state.client_height, client.bottom);
            assert_eq!(
                gallery.w,
                (client.right - scale(220, factor) - scale(20, factor)).max(scale(180, factor))
            );
        }
    }
}
#[test]
fn sidebar_order_matches_keyboard_navigation_in_both_directions() {
    let panel = PreferencesWindow::new().unwrap();
    let mut current = 0;
    for (row, &(id, _)) in PAGES.iter().enumerate() {
        assert_eq!(current, id);
        let child = panel
            .state
            .children
            .iter()
            .find(|c| unsafe { GetDlgCtrlID(c.hwnd) == ID_NAV_BASE + id as i32 })
            .unwrap();
        assert_eq!(child.y, scale(108 + row as i32 * 34, panel.state.dpi));
        current = adjacent_page(id, false);
        assert_eq!(adjacent_page(current, true), id);
    }
    assert_eq!(current, 0);
}
#[test]
fn every_settings_page_has_non_overlapping_controls() {
    let panel = PreferencesWindow::new().unwrap();
    for page in (0..panel.state.page_heights.len()).chain([FIXED]) {
        let children: Vec<_> = panel
            .state
            .children
            .iter()
            .filter(|child| child.page == page)
            .collect();
        for (i, first) in children.iter().enumerate() {
            for second in &children[i + 1..] {
                unsafe {
                    let mut a: RECT = std::mem::zeroed();
                    let mut b: RECT = std::mem::zeroed();
                    GetWindowRect(first.hwnd, &mut a);
                    GetWindowRect(second.hwnd, &mut b);
                    let overlap_w = a.right.min(b.right) - a.left.max(b.left);
                    let overlap_h = a.bottom.min(b.bottom) - a.top.max(b.top);
                    assert!(
                        overlap_w <= 1 || overlap_h <= 1,
                        "page {page}: controls {} and {} overlap by {overlap_w}×{overlap_h}",
                        GetDlgCtrlID(first.hwnd),
                        GetDlgCtrlID(second.hwnd)
                    );
                }
            }
        }
    }
}
#[test]
fn company_limit_validation_and_delete_dispatch() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
        let delete = GetDlgItem(panel.hwnd, ID_DELETE_SET);
        panel.sync(PreferencesState::default());
        assert_eq!(
            windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
            0
        );
        set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "   ");
        handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
        assert!(panel.state.events.is_empty());
        let mut message = [0u16; 128];
        assert!(GetWindowTextW(panel.state.company_status, message.as_mut_ptr(), 128) > 0);
        panel.sync(PreferencesState {
            company_names: (0..8).map(|i| format!("Набор {i}")).collect(),
            ..PreferencesState::default()
        });
        assert_ne!(
            windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
            0
        );
        set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Девятый");
        handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
        assert!(panel.state.events.is_empty());
        let n = GetWindowTextW(panel.state.company_status, message.as_mut_ptr(), 128);
        assert!(String::from_utf16_lossy(&message[..n as usize]).contains('8'));
        set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Набор 0");
        handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::SaveCompany("Набор 0".into()))
        );
        handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::DeleteCompany(0))
        );
    }
}
#[test]
fn company_save_selects_the_saved_group_once() {
    let mut panel = PreferencesWindow::new().unwrap();
    let mut state = PreferencesState {
        company_names: vec!["First".into()],
        ..PreferencesState::default()
    };
    unsafe {
        let sets = GetDlgItem(panel.hwnd, ID_SET_COMBO);
        let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
        let load = GetDlgItem(panel.hwnd, ID_LOAD_SET);
        panel.sync(state.clone());
        for _ in 0..2 {
            // Saving a new group appends it; replacing it keeps the same labels.
            SendMessageW(sets, CB_SETCURSEL, 0, 0);
            set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Team");
            handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
            assert_eq!(
                panel.poll(),
                vec![PreferencesEvent::SaveCompany("Team".into())]
            );
            state.company_names = vec!["First".into(), "Team".into()];
            panel.sync(state.clone());
            handle_command(&mut panel.state, ID_LOAD_SET as usize, load as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::LoadCompany(1)]);
        }
        SendMessageW(sets, CB_SETCURSEL, 0, 0);
        panel.sync(state);
        assert_eq!(SendMessageW(sets, CB_GETCURSEL, 0, 0), 0);
    }
}
#[test]
fn company_delete_does_not_retarget_another_group() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        let delete = GetDlgItem(panel.hwnd, ID_DELETE_SET);
        panel.sync(PreferencesState {
            company_names: vec!["First".into(), "Second".into()],
            ..PreferencesState::default()
        });
        handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
        let sets = GetDlgItem(panel.hwnd, ID_SET_COMBO);
        assert_eq!(SendMessageW(sets, CB_GETCURSEL, 0, 0), -1);
        SendMessageW(sets, CB_SETCURSEL, 0, 0);
        handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
        assert_eq!(panel.poll(), vec![PreferencesEvent::DeleteCompany(0)]);
        panel.sync(PreferencesState {
            company_names: vec!["Second".into()],
            ..PreferencesState::default()
        });
        assert_eq!(
            windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
            0
        );
        handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
        assert!(panel.poll().is_empty());
        SendMessageW(sets, CB_SETCURSEL, 0, 0);
        handle_command(
            &mut panel.state,
            ID_SET_COMBO as usize | ((CBN_SELCHANGE as usize) << 16),
            sets as isize,
        );
        assert_ne!(
            windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(delete),
            0
        );
        handle_command(&mut panel.state, ID_DELETE_SET as usize, delete as isize);
        assert_eq!(panel.poll(), vec![PreferencesEvent::DeleteCompany(0)]);
    }
}
#[test]
fn company_names_reject_oversized_unicode_without_overwriting_a_prefix() {
    let mut panel = PreferencesWindow::new().unwrap();
    let name = "\u{1f43e}".repeat(64);
    panel.sync(PreferencesState {
        company_names: vec![name.clone()],
        ..PreferencesState::default()
    });
    unsafe {
        let edit = GetDlgItem(panel.hwnd, ID_SET_NAME);
        let save = GetDlgItem(panel.hwnd, ID_SAVE_SET);
        set_text(edit, &format!("{name}X"));
        assert_eq!(GetWindowTextLengthW(edit), 129);
        handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
        assert!(
            panel.poll().is_empty(),
            "must not overwrite the matching prefix"
        );

        set_text(GetDlgItem(panel.hwnd, ID_NAME_EDIT), &format!("{name}X"));
        handle_command(
            &mut panel.state,
            ID_RENAME_PET as usize,
            GetDlgItem(panel.hwnd, ID_RENAME_PET) as isize,
        );
        assert!(panel.poll().is_empty());

        set_text(edit, &name);
        handle_command(&mut panel.state, ID_SAVE_SET as usize, save as isize);
        assert_eq!(panel.poll(), vec![PreferencesEvent::SaveCompany(name)]);
    }
}
#[test]
fn names_and_companies_dispatch_control_values() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        set_text(GetDlgItem(panel.hwnd, ID_NAME_EDIT), "Рыжик");
        handle_command(
            &mut panel.state,
            ID_RENAME_PET as usize,
            GetDlgItem(panel.hwnd, ID_RENAME_PET) as isize,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::RenamePet("Рыжик".into()))
        );
        set_text(GetDlgItem(panel.hwnd, ID_SET_NAME), "Друзья");
        handle_command(
            &mut panel.state,
            ID_SAVE_SET as usize,
            GetDlgItem(panel.hwnd, ID_SAVE_SET) as isize,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::SaveCompany("Друзья".into()))
        );
        panel.sync(PreferencesState {
            company_names: vec!["Друзья".into()],
            ..PreferencesState::default()
        });
        handle_command(
            &mut panel.state,
            ID_LOAD_SET as usize,
            GetDlgItem(panel.hwnd, ID_LOAD_SET) as isize,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::LoadCompany(0))
        );
    }
}
#[test]
fn pacing_quiet_checkbox_is_bilingual_and_does_not_overwrite_presets() {
    use crate::language::{self, Language};
    let previous = language::current();
    for (lang, prefix) in [
        (Language::English, "Quiet mode"),
        (Language::Russian, "Тихий режим"),
    ] {
        language::set(lang);
        let mut panel = PreferencesWindow::new().unwrap();
        unsafe {
            select_page(&mut panel.state, 1);
            let control = GetDlgItem(panel.hwnd, ID_QUIET_MODE);
            assert!(!control.is_null());
            let mut title = [0u16; 120];
            let n = GetWindowTextW(control, title.as_mut_ptr(), 120);
            assert!(String::from_utf16_lossy(&title[..n as usize]).starts_with(prefix));
            assert_eq!(SendMessageW(control, BM_GETCHECK, 0, 0), 0);
            for enabled in [true, false] {
                SendMessageW(control, BM_SETCHECK, usize::from(enabled), 0);
                SendMessageW(
                    panel.hwnd,
                    WM_COMMAND,
                    ID_QUIET_MODE as usize,
                    control as isize,
                );
                assert_eq!(panel.poll(), [PreferencesEvent::ToggleQuietMode(enabled)]);
                assert_eq!(panel.state.data.quiet_mode, enabled);
                assert_eq!(panel.state.data.frequencies, Frequencies::default());
                assert!(!panel.state.data.paused);
            }
            let calm = GetDlgItem(panel.hwnd, ID_PRESET_BASE);
            SendMessageW(
                panel.hwnd,
                WM_COMMAND,
                ID_PRESET_BASE as usize,
                calm as isize,
            );
            assert_eq!(
                panel.poll(),
                [PreferencesEvent::SetFrequencies(Frequencies::uniform(25))]
            );
        }
    }
    language::set(previous);
}

#[test]
fn distinct_colors_button_dispatches_only_on_click() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        let control = GetDlgItem(panel.hwnd, ID_DISTINCT_COLORS);
        assert!(!control.is_null());
        handle_command(
            &mut panel.state,
            ID_DISTINCT_COLORS as usize | ((BN_SETFOCUS as usize) << 16),
            control as isize,
        );
        assert!(panel.state.events.is_empty());
        handle_command(
            &mut panel.state,
            ID_DISTINCT_COLORS as usize,
            control as isize,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::RunAction(189))
        );
    }
}
#[test]
fn tab_focus_scrolls_commands_into_view_without_running_them() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        SetWindowPos(
            panel.hwnd,
            null_mut(),
            0,
            0,
            scale(850, panel.state.dpi),
            scale(420, panel.state.dpi),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        select_page(&mut panel.state, ACTIONS);
        let button = GetDlgItem(panel.hwnd, ID_QUICK_BASE + 99);
        handle_command(
            &mut panel.state,
            (ID_QUICK_BASE + 99) as usize | ((BN_SETFOCUS as usize) << 16),
            button as isize,
        );
        assert!(panel.state.scroll > 0);
        assert!(panel.state.events.is_empty());
        handle_command(
            &mut panel.state,
            (ID_QUICK_BASE + 99) as usize,
            button as isize,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::RunAction(99))
        );
    }
}
#[test]
fn gallery_search_keeps_literal_hits_for_all_titles_and_substrings() {
    for spec in &CATALOG {
        for title in [spec.title_ru, spec.title_en] {
            let shown = spec.id.shown().index();
            assert!(matching_activities(title).contains(&shown), "{title}");
        }
    }
    let has_title = |title: &str| {
        matching_activities("es")
            .iter()
            .any(|&id| CATALOG[id].title_en == title)
    };
    assert!(has_title("Growing a plant")); // It took in the "Tiny trees".
    assert!(!has_title("Welcome sign")); // "es" only spans the space in "welcomesign".
}

#[test]
fn gallery_search_accepts_common_spellings_without_playing_a_scene() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        select_page(&mut panel.state, 5);
        let search = GetDlgItem(panel.hwnd, ID_ACTIVITY_SEARCH);
        for (query, title) in [
            ("зеленый щит", "Green shield"),
            ("ЗЕЛЁНЫЙ щит", "Green shield"),
            ("  nature  зеленый    лист ", "Green leaf"),
            // Names of merged scenes lead to the scene that took them in.
            ("пузырек мыслей", "Light bulb idea"),
            ("on-screen note", "Error window"),
            ("onscreen note", "Error window"),
            ("checkmark", "Green check mark"),
            ("lightbulb", "Light bulb idea"),
        ] {
            set_text(search, query);
            let expected = CATALOG
                .iter()
                .position(|item| item.title_en == title)
                .unwrap();
            assert_eq!(panel.state.activity_items, vec![expected], "{query}");
            assert_eq!(
                panel.state.gallery.as_ref().unwrap().selected(),
                Some(expected)
            );
        }
        assert!(panel.poll().is_empty());
    }
}
#[test]
fn clearing_gallery_search_restores_all_cards_without_playing_a_scene() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        select_page(&mut panel.state, 5);
        let search = GetDlgItem(panel.hwnd, ID_ACTIVITY_SEARCH);
        let clear = GetDlgItem(panel.hwnd, ID_CLEAR_SEARCH);
        set_text(search, "гантель");
        assert_eq!(panel.state.activity_items.len(), 1);
        assert_eq!(GetWindowLongW(clear, GWL_STYLE) as u32 & WS_DISABLED, 0);
        SendMessageW(clear, BM_CLICK, 0, 0);
        assert_eq!(GetWindowTextLengthW(search), 0);
        assert_ne!(GetWindowLongW(clear, GWL_STYLE) as u32 & WS_DISABLED, 0);
        assert_eq!(
            panel.state.activity_items.len(),
            activities::visible().count()
        );
        assert!(panel.poll().is_empty());
    }
}
#[test]
fn gallery_replay_precedes_a_pet_switch_in_the_same_frame() {
    let mut panel = PreferencesWindow::new().unwrap();
    panel.sync(PreferencesState {
        pet_ids: vec![1, 2],
        pet_names: vec!["First".into(), "Second".into()],
        ..PreferencesState::default()
    });
    unsafe {
        filter_activities(&mut panel.state, "green shield");
        let first = panel.state.gallery.as_ref().unwrap().selected().unwrap();
        SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x0D, 0);
        let combo = panel.state.pet_combo;
        SendMessageW(combo, CB_SETCURSEL, 1, 0);
        SendMessageW(
            panel.hwnd,
            WM_COMMAND,
            ID_PET as usize | ((CBN_SELCHANGE as usize) << 16),
            combo as LPARAM,
        );
        filter_activities(&mut panel.state, "globe");
        let second = panel.state.gallery.as_ref().unwrap().selected().unwrap();
        SendMessageW(GetDlgItem(panel.hwnd, ID_RUN_ACTIVITY), BM_CLICK, 0, 0);
        assert_eq!(
            panel.poll(),
            vec![
                PreferencesEvent::RunAction(100 + first as u16),
                PreferencesEvent::SelectPet(2),
                PreferencesEvent::RunAction(100 + second as u16),
            ]
        );
        assert!(panel.poll().is_empty());
    }
}

#[test]
fn gallery_keyboard_launches_the_filtered_catalog_item() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        filter_activities(&mut panel.state, "гантель");
        assert_eq!(panel.state.gallery.as_ref().unwrap().item_count(), 1);
        let id = panel.state.gallery.as_ref().unwrap().selected().unwrap();
        SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x0D, 0);
        assert_eq!(
            panel.poll(),
            vec![PreferencesEvent::RunAction(100 + id as u16)]
        );
        filter_activities(&mut panel.state, "");
        SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x23, 0);
        assert_eq!(
            panel.state.gallery.as_ref().unwrap().selected(),
            activities::visible().last().map(|spec| spec.id.index())
        );
        SendMessageW(panel.state.activity_gallery, WM_KEYDOWN, 0x24, 0);
        assert_eq!(panel.state.gallery.as_ref().unwrap().selected(), Some(0));
    }
}
#[test]
fn filtered_activity_runs_catalog_identity_and_empty_search_is_safe() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        let target = activities::visible().last().unwrap().id.index();
        filter_activities(&mut panel.state, CATALOG[target].title_ru);
        assert!(panel.state.activity_items.contains(&target));
        panel.state.gallery.as_mut().unwrap().select(target);
        handle_command(&mut panel.state, ID_RUN_ACTIVITY as usize, 0);
        assert_eq!(
            panel.poll(),
            vec![PreferencesEvent::RunAction(100 + target as u16)]
        );
        filter_activities(&mut panel.state, "zzzz-no-such-activity");
        assert!(panel.state.activity_items.is_empty());
        assert_ne!(
            GetWindowLongW(GetDlgItem(panel.hwnd, ID_RUN_ACTIVITY), GWL_STYLE) as u32 & WS_DISABLED,
            0
        );
        handle_command(&mut panel.state, ID_RUN_ACTIVITY as usize, 0);
        assert!(panel.poll().is_empty());
        filter_activities(&mut panel.state, "");
        assert_eq!(
            panel.state.activity_items.len(),
            activities::visible().count()
        );
    }
}
#[test]
fn page_scroll_scope_and_global_pause_work_across_sections() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        SetWindowPos(
            panel.hwnd,
            null_mut(),
            0,
            0,
            scale(850, panel.state.dpi),
            scale(420, panel.state.dpi),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        select_page(&mut panel.state, 1);
        scroll_to(&mut panel.state, 60);
        select_page(&mut panel.state, 4);
        assert_ne!(
            GetWindowLongW(panel.state.pet_combo, GWL_STYLE) as u32 & WS_DISABLED,
            0
        );
        select_page(&mut panel.state, 1);
        assert_eq!(panel.state.scroll, 60);
        select_page(&mut panel.state, ACTIONS);
        assert_eq!(
            GetWindowLongW(panel.state.pet_combo, GWL_STYLE) as u32 & WS_DISABLED,
            0
        );
        handle_command(&mut panel.state, ID_PAUSE_ALL as usize, 0);
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::TogglePaused(true))
        );
        assert_eq!(
            SendMessageW(GetDlgItem(panel.hwnd, ID_PAUSED), BM_GETCHECK, 0, 0),
            BST_CHECKED as isize
        );
        handle_command(&mut panel.state, ID_PAUSE_ALL as usize, 0);
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::TogglePaused(false))
        );
    }
}
#[test]
fn invalid_spacing_text_is_not_silently_saved_or_clamped() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        for invalid in ["", "oops", "513", "NaN", "1e999"] {
            set_text(panel.state.min_edit, "30");
            set_text(panel.state.max_edit, invalid);
            handle_command(
                &mut panel.state,
                ID_MAX_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                0,
            );
            assert!(panel.poll().is_empty(), "invalid gap: {invalid}");
        }
    }
}
#[test]
fn earlier_rows_remain_in_the_tab_chain_after_scrolling() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        select_page(&mut panel.state, 3);
        scroll_to(&mut panel.state, 300);
        let first = GetDlgItem(panel.hwnd, ID_ADD_PET);
        assert_ne!(GetWindowLongW(first, GWL_STYLE) as u32 & WS_VISIBLE, 0);
        let region = CreateRectRgn(0, 0, 0, 0);
        assert_eq!(GetWindowRgn(first, region), NULLREGION);
        DeleteObject(region as HGDIOBJ);
        handle_command(
            &mut panel.state,
            ID_ADD_PET as usize | ((BN_SETFOCUS as usize) << 16),
            first as LPARAM,
        );
        assert!(panel.state.scroll <= scale(40, panel.state.dpi));
        assert!(panel.poll().is_empty());
    }
}
#[test]
fn high_resolution_wheel_scrolls_by_lines_not_whole_pages() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        SetWindowPos(
            panel.hwnd,
            null_mut(),
            0,
            0,
            scale(850, panel.state.dpi),
            scale(420, panel.state.dpi),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        select_page(&mut panel.state, 3);
        let wheel = |delta: i16| {
            SendMessageW(panel.hwnd, WM_MOUSEWHEEL, (delta as u16 as usize) << 16, 0);
        };
        wheel(-60);
        assert_eq!(panel.state.scroll, 0);
        wheel(-60);
        assert_eq!(panel.state.scroll, scale(48, panel.state.dpi));
        wheel(120);
        assert_eq!(panel.state.scroll, 0);
    }
}
#[test]
fn decimal_comma_is_supported_and_unchanged_spacing_is_not_rewritten() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        set_text(panel.state.min_edit, "24,5");
        set_text(panel.state.max_edit, "72");
        for _ in 0..2 {
            handle_command(
                &mut panel.state,
                ID_MIN_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
                0,
            );
        }
        assert_eq!(panel.poll(), vec![PreferencesEvent::SetSpacing(24.5, 72.0)]);
    }
}
#[test]
fn invalid_spacing_does_not_dispatch_unusable_settings() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        set_text(panel.state.min_edit, "200");
        set_text(panel.state.max_edit, "100");
        handle_command(
            &mut panel.state,
            ID_MIN_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
            0,
        );
        assert!(panel.state.events.is_empty());
        assert_eq!(panel.state.data.min_gap, 24.0);
        set_text(panel.state.max_edit, "240");
        handle_command(
            &mut panel.state,
            ID_MAX_GAP as usize | ((EN_KILLFOCUS as usize) << 16),
            0,
        );
        assert_eq!(
            panel.state.events.pop(),
            Some(PreferencesEvent::SetSpacing(200.0, 240.0))
        );
    }
}
#[test]
fn preferences_has_embedded_small_and_big_window_icons() {
    let panel = PreferencesWindow::new().unwrap();
    unsafe {
        assert!(!panel.state.small_icon.is_null());
        assert!(!panel.state.big_icon.is_null());
        assert_eq!(
            SendMessageW(panel.hwnd, WM_GETICON, ICON_SMALL as usize, 0),
            panel.state.small_icon as isize
        );
        assert_eq!(
            SendMessageW(panel.hwnd, WM_GETICON, ICON_BIG as usize, 0),
            panel.state.big_icon as isize
        );
    }
}
#[test]
fn pages_hide_other_controls_keep_header_fixed_and_preserve_values() {
    let mut panel = PreferencesWindow::new().unwrap();
    unsafe {
        let visible = |h| GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0;
        assert!(visible(panel.state.color_swatch));
        assert!(!visible(panel.state.fps_combo));
        let mut before: RECT = std::mem::zeroed();
        GetWindowRect(panel.state.pet_combo, &mut before);
        select_page(&mut panel.state, 4);
        assert!(visible(panel.state.fps_combo));
        assert!(!visible(panel.state.color_swatch));
        assert!(visible(panel.state.pet_combo));
        select_page(&mut panel.state, 3);
        set_text(panel.state.min_edit, "40");
        select_page(&mut panel.state, 6);
        select_page(&mut panel.state, 3);
        assert_eq!(parse_edit(panel.state.min_edit, 0.0), 40.0);
        scroll_to(&mut panel.state, 50);
        let mut after: RECT = std::mem::zeroed();
        GetWindowRect(panel.state.pet_combo, &mut after);
        assert_eq!(before.top, after.top);
    }
}
#[test]
fn size_slider_applies_three_hundred_percent_and_resets_without_duplicate_events() {
    let mut panel = PreferencesWindow::new().unwrap();
    panel.sync(PreferencesState {
        scale: 1.15,
        autostart: true,
        hide_fullscreen: false,
        ..PreferencesState::default()
    });
    unsafe {
        let slider = panel.state.scale_slider;
        assert_eq!(SendMessageW(slider, WM_USER, 0, 0), 8);
        SendMessageW(slider, TBM_SETPOS, 1, 45);
        SendMessageW(
            panel.hwnd,
            WM_HSCROLL,
            TB_THUMBTRACK as usize,
            slider as LPARAM,
        );
        assert_eq!(panel.poll(), vec![PreferencesEvent::SetScale(3.0)]);
        SendMessageW(
            panel.hwnd,
            WM_HSCROLL,
            TB_ENDTRACK as usize,
            slider as LPARAM,
        );
        assert!(panel.poll().is_empty());
        handle_command(&mut panel.state, ID_RESET_SCALE as usize, 0);
        assert_eq!(panel.poll(), vec![PreferencesEvent::SetScale(1.0)]);
        assert_eq!(SendMessageW(slider, WM_USER, 0, 0), 5);
        assert_eq!(
            SendMessageW(GetDlgItem(panel.hwnd, ID_AUTOSTART), BM_GETCHECK, 0, 0),
            BST_CHECKED as isize
        );
        assert_eq!(
            SendMessageW(
                GetDlgItem(panel.hwnd, ID_HIDE_FULLSCREEN),
                BM_GETCHECK,
                0,
                0
            ),
            0
        );
        for (id, event) in [
            (ID_AUTOSTART, PreferencesEvent::ToggleAutostart(false)),
            (
                ID_HIDE_FULLSCREEN,
                PreferencesEvent::ToggleHideFullscreen(true),
            ),
        ] {
            let control = GetDlgItem(panel.hwnd, id);
            SendMessageW(
                control,
                BM_SETCHECK,
                if id == ID_AUTOSTART { 0 } else { 1 },
                0,
            );
            handle_command(&mut panel.state, id as usize, control as LPARAM);
            assert_eq!(panel.poll(), vec![event]);
        }
    }
}
#[test]
fn custom_fps_can_be_reselected_after_a_preset() {
    let mut panel = PreferencesWindow::new().unwrap();
    let fps = panel.state.fps_combo;
    let change = ID_FPS as usize | ((CBN_SELCHANGE as usize) << 16);
    unsafe {
        for custom in [75, 90] {
            panel.sync(PreferencesState {
                fps: custom,
                ..PreferencesState::default()
            });
            assert_eq!(SendMessageW(fps, CB_GETCOUNT, 0, 0), 6);
            SendMessageW(fps, CB_SETCURSEL, 1, 0);
            handle_command(&mut panel.state, change, fps as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetFps(60)]);
            panel.sync(PreferencesState::default());
            SendMessageW(fps, CB_SETCURSEL, 5, 0);
            handle_command(&mut panel.state, change, fps as isize);
            assert_eq!(panel.poll(), vec![PreferencesEvent::SetFps(custom)]);
            SendMessageW(fps, CB_SETCURSEL, usize::MAX, 0);
            handle_command(&mut panel.state, change, fps as isize);
            assert!(panel.poll().is_empty());
        }
    }
}
#[test]
fn real_controls_represent_preferences_and_scroll_more_than_once() {
    let mut panel = PreferencesWindow::new().unwrap();
    panel.sync(PreferencesState {
        pet_ids: vec![1, 4, 7],
        selected_pet_id: 7,
        fps: 120,
        intensity: 80,
        show_bubbles: true,
        ..PreferencesState::default()
    });
    unsafe {
        assert_eq!(SendMessageW(panel.state.pet_combo, CB_GETCOUNT, 0, 0), 3);
        assert_eq!(SendMessageW(panel.state.pet_combo, CB_GETCURSEL, 0, 0), 2);
        assert_eq!(SendMessageW(panel.state.fps_combo, CB_GETCURSEL, 0, 0), 2);
        assert_eq!(
            panel.state.gallery.as_ref().unwrap().item_count(),
            activities::visible().count()
        );
        assert!(
            GetDlgItem(panel.hwnd, 110).is_null(),
            "old mood bar control"
        );
        // TBM_GETPOS is WM_USER (not exported by this windows-sys version).
        assert_eq!(SendMessageW(panel.state.intensity, WM_USER, 0, 0), 80);
        assert_eq!(
            SendMessageW(GetDlgItem(panel.hwnd, ID_BUBBLES), BM_GETCHECK, 0, 0),
            BST_CHECKED as isize
        );
        panel.sync(PreferencesState {
            show_bubbles: false,
            ..PreferencesState::default()
        });
        assert_eq!(
            SendMessageW(GetDlgItem(panel.hwnd, ID_BUBBLES), BM_GETCHECK, 0, 0),
            0
        );
        panel.sync(PreferencesState {
            fps: 90,
            ..PreferencesState::default()
        });
        assert_eq!(SendMessageW(panel.state.fps_combo, CB_GETCURSEL, 0, 0), 5);
        let child = panel.state.color_swatch;
        scroll_to(&mut panel.state, 100);
        let mut first: RECT = std::mem::zeroed();
        GetWindowRect(child, &mut first);
        scroll_to(&mut panel.state, 200);
        let mut second: RECT = std::mem::zeroed();
        GetWindowRect(child, &mut second);
        assert_eq!(second.top - first.top, -100);
    }
}
