use super::*;
use crate::language::{self, Language};
use PreferencesEvent::*;

fn company(count: u64) -> PreferencesState {
    PreferencesState {
        pet_ids: (1..=count).collect(),
        pet_names: (1..=count).map(|i| format!("Pet {i}")).collect(),
        pet_colors: (0..count as usize)
            .map(crate::palette::distinct_color)
            .collect(),
        ..PreferencesState::default()
    }
}
fn window(data: PreferencesState) -> PreferencesWindow {
    let mut panel = PreferencesWindow::new().unwrap();
    panel.sync(data);
    panel
}
/// Press a control as the mouse or the space key would, and let the window
/// do what it has put off until after the message.
fn click(panel: &mut PreferencesWindow, id: i32) -> Vec<PreferencesEvent> {
    let hwnd = panel.state.hwnd_of(id);
    assert!(!hwnd.is_null(), "control {id} is not on the page");
    unsafe {
        SendMessageW(hwnd, BM_CLICK, 0, 0);
        refresh(&mut panel.state);
    }
    panel.poll()
}
fn go(panel: &mut PreferencesWindow, page: usize) {
    assert!(click(panel, ID_NAV_BASE + page as i32).is_empty());
    assert_eq!(panel.state.view.page, page);
}
fn type_into(panel: &mut PreferencesWindow, id: i32, text: &str) {
    unsafe { set_text(panel.state.hwnd_of(id), text) };
}
fn leave(panel: &mut PreferencesWindow, id: i32) -> Vec<PreferencesEvent> {
    let hwnd = panel.state.hwnd_of(id);
    let what = id as usize | (EN_KILLFOCUS as usize) << 16;
    unsafe {
        SendMessageW(panel.state.panel, WM_COMMAND, what, hwnd as LPARAM);
        refresh(&mut panel.state);
    }
    panel.poll()
}
fn shown(panel: &PreferencesWindow, id: i32) -> String {
    unsafe { text_of(panel.state.hwnd_of(id)) }
}
fn checked(panel: &PreferencesWindow, id: i32) -> bool {
    unsafe { SendMessageW(panel.state.hwnd_of(id), BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT }
}

/// Every page in every state it can be in.
fn every_page(mut check: impl FnMut(&str, &Page, &Fonts, i32)) {
    let long = "Очень длинное имя питомца, которое едва помещается в шестьдесят".to_owned();
    let mut crowd = company(8);
    crowd.pet_names = vec![long.clone(); 8];
    crowd.company_names = vec![long; 8];
    crowd.fps = 75;
    crowd.min_gap = 33.5;
    crowd.update = UpdateStatus::Failed("the server did not answer in time".into());
    for (name, data) in [("one", company(1)), ("four", company(4)), ("crowd", crowd)] {
        for scale in [1.0, 1.5, 3.0] {
            let fonts = Fonts::new(scale);
            for width in [540, 740, 1300] {
                for page_number in 0..PAGE_COUNT {
                    for state in 0..3 {
                        let view = View {
                            page: page_number,
                            naming: (state == 1).then(|| "Company 1".into()),
                            deleting: (state == 2).then_some(0),
                            own_spacing: state > 0,
                            own_fps: state > 0,
                            message: ["", "A message", ""][state].into(),
                            ..View::default()
                        };
                        let width = fonts.px(width);
                        let what = format!("{name} page {page_number} state {state} x{scale}");
                        check(&what, &page(&data, &view, &fonts, width), &fonts, width);
                    }
                }
            }
        }
    }
}

#[test]
fn controls_of_every_page_fit_and_do_not_overlap_in_both_languages() {
    for language in [Language::English, Language::Russian] {
        language::set(language);
        every_page(|what, page, fonts, width| {
            for (i, a) in page.specs.iter().enumerate() {
                let [x, y, w, h] = a.place;
                assert!(w > 0 && h > 0, "{what}: empty {a:?}");
                assert!(
                    x >= fonts.px(MARGIN) - 1 && x + w <= width - fonts.px(MARGIN) + 1,
                    "{what}: outside of {width} {a:?}"
                );
                assert!(y >= 0 && y + h <= page.height, "{what}: below {a:?}");
                for b in &page.specs[i + 1..] {
                    let [bx, by, bw, bh] = b.place;
                    let apart = x + w <= bx || bx + bw <= x || y + h <= by || by + bh <= y;
                    assert!(apart, "{what}: {a:?} and {b:?}");
                    assert_ne!(a.id, b.id, "{what}: {a:?} and {b:?}");
                }
            }
        });
    }
    language::set(Language::English);
}

#[test]
fn the_size_controls_fit_on_a_narrow_high_dpi_display() {
    let fonts = Fonts::new(2.0);
    let mut data = company(1);
    data.scale = 1.5;
    let width = 1080 - fonts.px(BAR_W) - fonts.px(32);
    for language in [Language::English, Language::Russian] {
        language::set(language);
        let layout = page(&data, &View::default(), &fonts, width);
        for id in [ID_SCALE, ID_RESET_SCALE] {
            let spec = layout.specs.iter().find(|s| s.id == id).unwrap();
            let [x, _, w, _] = spec.place;
            assert!(w > 0 && x + w <= width - fonts.px(MARGIN), "{spec:?}");
        }
    }
    language::set(Language::English);
}

#[test]
fn words_of_buttons_have_room_and_every_control_has_a_name() {
    language::set(Language::Russian);
    every_page(|what, page, fonts, _| {
        for spec in &page.specs {
            assert!(
                !spec.text.is_empty() || spec.kind == Kind::Edit,
                "{what}: {spec:?}"
            );
            // Names that the user gave may be cut with an ellipsis.
            let given = spec.text.starts_with("Очень длинное");
            if matches!(spec.kind, Kind::Button(_) | Kind::Segment) && !given {
                let width = fonts.width(fonts.strong, &spec.text);
                assert!(width <= spec.place[2], "{what}: {spec:?}");
            }
        }
    });
    language::set(Language::English);
}

#[test]
fn every_group_has_one_stop_for_the_tab_key_and_starts_a_group() {
    let mut panel = window(company(4));
    for page in 0..PAGE_COUNT {
        if page > 0 {
            go(&mut panel, page);
        }
        let s = &panel.state;
        for controls in [&s.bar, &s.items] {
            let style = |c: &Control| unsafe { GetWindowLongW(c.hwnd, GWL_STYLE) as u32 };
            assert!(style(&controls[0]) & WS_GROUP != 0);
            let mut group: Vec<&Control> = Vec::new();
            for control in controls {
                assert_eq!(style(control) & WS_GROUP != 0, control.spec.first);
                if control.spec.first {
                    group.clear();
                }
                group.push(control);
                if !control.spec.kind.is_choice() {
                    continue;
                }
                let stops = group.iter().filter(|c| style(c) & WS_TABSTOP != 0).count();
                assert!(stops <= 1, "{:?}", control.spec);
                if control.spec.on {
                    assert!(style(control) & WS_TABSTOP != 0, "{:?}", control.spec);
                }
            }
        }
    }
}

#[test]
fn another_language_changes_the_words_and_keeps_the_controls() {
    let mut panel = window(company(2));
    go(&mut panel, DESKTOP);
    let before: Vec<_> = panel.state.items.iter().map(|c| c.hwnd).collect();
    assert_eq!(
        shown(&panel, ID_RETURN_ALL),
        "Bring everyone back on screen"
    );
    language::set(Language::Russian);
    panel.retranslate();
    assert_eq!(shown(&panel, ID_RETURN_ALL), "Вернуть всех на экран");
    assert_eq!(shown(&panel, ID_NAV_BASE), "Питомцы");
    assert!(unsafe { text_of(panel.hwnd) }.contains("Настройки"));
    language::set(Language::English);
    panel.retranslate();
    let after: Vec<_> = panel.state.items.iter().map(|c| c.hwnd).collect();
    assert_eq!(before, after);
}

#[test]
fn language_is_asked_for_only_when_it_is_another() {
    let mut panel = window(company(1));
    go(&mut panel, PROGRAM);
    assert!(checked(&panel, ID_LANGUAGE));
    assert!(click(&mut panel, ID_LANGUAGE).is_empty());
    assert_eq!(
        click(&mut panel, ID_LANGUAGE + 1),
        [SetLanguage(Language::Russian)]
    );
}

#[test]
fn monitor_scales_move_every_control_there_and_back_without_drift() {
    let mut panel = window(company(3));
    let places = |panel: &PreferencesWindow| -> Vec<_> {
        panel.state.items.iter().map(|c| c.spec.place).collect()
    };
    unsafe {
        change_scale(&mut panel.state, 1.0);
        let before = places(&panel);
        for scale in [1.25, 1.5, 3.0, 1.75] {
            change_scale(&mut panel.state, scale);
            assert_eq!(panel.state.fonts.scale, scale);
            for control in &panel.state.items {
                let font = SendMessageW(control.hwnd, WM_GETFONT, 0, 0) as HFONT;
                let wanted = match control.spec.kind {
                    // It has no words.
                    Kind::Slider => continue,
                    Kind::Label(ink) => panel.state.fonts.ink(ink),
                    _ => panel.state.fonts.text,
                };
                assert_eq!(font, wanted, "{:?}", control.spec);
            }
        }
        change_scale(&mut panel.state, 1.0);
        assert_eq!(places(&panel), before);
    }
}

#[test]
fn labels_get_their_own_font_when_a_page_takes_them_over() {
    let mut panel = window(company(4));
    for page in [ACTIVITIES, CHARACTER, DESKTOP, PROGRAM, PETS] {
        go(&mut panel, page);
        for control in &panel.state.items {
            if let Kind::Label(ink) = control.spec.kind {
                let font = unsafe { SendMessageW(control.hwnd, WM_GETFONT, 0, 0) } as HFONT;
                assert_eq!(font, panel.state.fonts.ink(ink), "{:?}", control.spec);
            }
        }
    }
}

#[test]
fn cards_select_pets_and_colors_belong_to_the_selected_one() {
    let mut panel = window(company(3));
    assert!(checked(&panel, ID_CARD));
    assert_eq!(click(&mut panel, ID_CARD + 1), [SelectPet(2)]);
    assert!(checked(&panel, ID_CARD + 1) && !checked(&panel, ID_CARD));
    assert!(checked(&panel, ID_SWATCH + 1), "the second pet is coral");
    assert_eq!(click(&mut panel, ID_SWATCH + 4), [RunAction(184)]);
    assert_eq!(panel.state.data.pet_colors[1], 0x609BD5);
    assert_eq!(shown(&panel, ID_NAME_EDIT), "Pet 2");
    assert_eq!(click(&mut panel, ID_OWN_COLOR), [ChooseColor]);
    assert_eq!(click(&mut panel, ID_RETURN_PET), [ReturnPet]);
    assert_eq!(click(&mut panel, ID_REMOVE_PET), [RemovePet]);
    assert_eq!(click(&mut panel, ID_ADD_PET), [AddPet]);
    assert_eq!(
        click(&mut panel, ID_DISTINCT_COLORS),
        [RunAction(cmd::DISTINCT_COLORS)]
    );
}

#[test]
fn the_last_pet_cannot_be_removed_and_eight_leave_no_room_for_another() {
    let mut panel = window(company(1));
    let gray = |panel: &PreferencesWindow| unsafe {
        GetWindowLongW(panel.state.hwnd_of(ID_REMOVE_PET), GWL_STYLE) as u32 & WS_DISABLED != 0
    };
    assert!(gray(&panel));
    assert!(click(&mut panel, ID_REMOVE_PET).is_empty());
    panel.sync(company(8));
    assert!(!gray(&panel));
    assert!(panel.state.hwnd_of(ID_ADD_PET).is_null());
    assert!(!panel.state.hwnd_of(ID_CARD + 7).is_null());
}

#[test]
fn a_name_is_kept_when_the_field_is_left_and_nonsense_is_taken_back() {
    let mut panel = window(company(2));
    assert!(
        leave(&mut panel, ID_NAME_EDIT).is_empty(),
        "nothing changed"
    );
    type_into(&mut panel, ID_NAME_EDIT, "  Рыжик  ");
    assert_eq!(
        leave(&mut panel, ID_NAME_EDIT),
        [RenamePet(1, "Рыжик".into())]
    );
    assert_eq!(shown(&panel, ID_CARD), "Рыжик");
    // 64 letters outside the basic plane take 128 units and still fit.
    let widest = "\u{1f43e}".repeat(64);
    type_into(&mut panel, ID_NAME_EDIT, &widest);
    assert_eq!(
        leave(&mut panel, ID_NAME_EDIT),
        [RenamePet(1, widest.clone())]
    );
    for nonsense in ["", "   ", &"x".repeat(65), &"\u{1f43e}".repeat(65)] {
        type_into(&mut panel, ID_NAME_EDIT, nonsense);
        assert!(leave(&mut panel, ID_NAME_EDIT).is_empty(), "{nonsense}");
        assert_eq!(shown(&panel, ID_NAME_EDIT), widest);
        assert!(!panel.state.view.message.is_empty());
    }
}

#[test]
fn another_pet_with_the_same_name_does_not_get_the_draft() {
    let mut data = company(2);
    data.pet_names = vec!["Alex".into(), "Alex".into()];
    let mut panel = window(data.clone());
    unsafe { SetFocus(panel.state.hwnd_of(ID_NAME_EDIT)) };
    type_into(&mut panel, ID_NAME_EDIT, "Ginger");
    panel.sync(data.clone());
    assert_eq!(shown(&panel, ID_NAME_EDIT), "Ginger");
    data.selected_pet_id = 2;
    panel.sync(data);
    assert_eq!(shown(&panel, ID_NAME_EDIT), "Alex");
    assert!(leave(&mut panel, ID_NAME_EDIT).is_empty());
}

#[test]
fn a_name_reaches_its_pet_when_the_user_goes_elsewhere_at_once() {
    let mut panel = window(company(2));
    unsafe {
        SetFocus(panel.state.hwnd_of(ID_NAME_EDIT));
        assert_eq!(GetFocus(), panel.state.hwnd_of(ID_NAME_EDIT));
        type_into(&mut panel, ID_NAME_EDIT, "Ginger");
        SetFocus(panel.state.hwnd_of(ID_CARD + 1));
        SendMessageW(panel.state.hwnd_of(ID_CARD + 1), BM_CLICK, 0, 0);
        refresh(&mut panel.state);
        assert_eq!(panel.poll(), [RenamePet(1, "Ginger".into()), SelectPet(2)]);
        assert_eq!(shown(&panel, ID_NAME_EDIT), "Pet 2");

        // Closing the window counts as leaving, and so does another section.
        SetFocus(panel.state.hwnd_of(ID_NAME_EDIT));
        type_into(&mut panel, ID_NAME_EDIT, "Mint");
        SendMessageW(panel.hwnd, WM_CLOSE, 0, 0);
        assert_eq!(panel.poll(), [RenamePet(2, "Mint".into())]);
        type_into(&mut panel, ID_NAME_EDIT, "Sky");
        go_to(panel.hwnd, DESKTOP, None);
        assert_eq!(panel.poll(), [RenamePet(2, "Sky".into())]);
    }
}

#[test]
fn a_refused_name_keeps_its_page_and_says_why() {
    let mut panel = window(company(2));
    unsafe {
        SetFocus(panel.state.hwnd_of(ID_NAME_EDIT));
        type_into(&mut panel, ID_NAME_EDIT, &"x".repeat(65));
        go_to(panel.hwnd, ACTIVITIES, None);
        assert_eq!(panel.state.view.page, PETS);
        assert!(!panel.state.view.message.is_empty());
        assert_eq!(shown(&panel, ID_NAME_EDIT), "Pet 1");
        assert!(panel.poll().is_empty());
        type_into(&mut panel, ID_NAME_EDIT, "Ginger");
        go_to(panel.hwnd, ACTIVITIES, None);
        assert_eq!(panel.state.view.page, ACTIVITIES);
        assert_eq!(
            panel.poll(),
            [PreferencesEvent::RenamePet(1, "Ginger".into())]
        );
    }
}

#[test]
fn repeated_values_do_not_disturb_what_is_being_typed() {
    let mut panel = window(company(2));
    unsafe { SetFocus(panel.state.hwnd_of(ID_NAME_EDIT)) };
    type_into(&mut panel, ID_NAME_EDIT, "Gin");
    let mut data = company(2);
    data.resting = Some("until 14:30".into());
    panel.sync(data.clone());
    assert_eq!(shown(&panel, ID_NAME_EDIT), "Gin");
    // Another pet is another name, wherever the user stands.
    data.selected_pet_id = 2;
    panel.sync(data);
    assert_eq!(shown(&panel, ID_NAME_EDIT), "Pet 2");
}

#[test]
fn size_goes_up_to_three_hundred_percent_and_back() {
    let mut panel = window(company(1));
    unsafe {
        let slider = panel.state.hwnd_of(ID_SCALE);
        assert_eq!(SendMessageW(slider, TBM_GETRANGEMIN, 0, 0), 75);
        assert_eq!(SendMessageW(slider, TBM_GETRANGEMAX, 0, 0), 300);
        assert_eq!(SendMessageW(slider, TBM_GETLINESIZE, 0, 0), 5);
        assert_eq!(SendMessageW(slider, TBM_GETPAGESIZE, 0, 0), 25);
        assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 100);
        SendMessageW(slider, TBM_SETPOS, 1, 300);
        let what = SB_THUMBTRACK as usize;
        SendMessageW(panel.state.panel, WM_HSCROLL, what, slider as LPARAM);
        SendMessageW(panel.state.panel, WM_HSCROLL, what, slider as LPARAM);
        refresh(&mut panel.state);
        assert_eq!(panel.poll(), [SetScale(3.0)]);
        let says = |panel: &PreferencesWindow, number: &str| {
            panel.state.items.iter().any(|c| c.spec.text == number)
        };
        assert!(says(&panel, "300%"));
        assert_eq!(click(&mut panel, ID_RESET_SCALE), [SetScale(1.0)]);
        assert!(says(&panel, "100%"));
        assert!(
            click(&mut panel, ID_RESET_SCALE).is_empty(),
            "nothing left to reset"
        );
        assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 100);
        SendMessageW(slider, TBM_SETPOS, 1, 103);
        SendMessageW(panel.state.panel, WM_HSCROLL, what, slider as LPARAM);
        assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 105);
        assert_eq!(panel.poll(), [SetScale(1.05)]);
        SendMessageW(slider, TBM_SETPOS, 1, 104);
        SendMessageW(panel.state.panel, WM_HSCROLL, what, slider as LPARAM);
        assert_eq!(panel.poll(), [SetScale(1.0)]);
        SendMessageW(slider, TBM_SETPOS, 1, 75);
        SendMessageW(panel.state.panel, WM_HSCROLL, what, slider as LPARAM);
        assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 75);
        assert_eq!(panel.poll(), [SetScale(0.75)]);
    }
    for step in 0..=SCALE_STEPS {
        assert_eq!(scale_step(scale_of_step(step)), step);
        assert!(crate::settings::valid_scale(scale_of_step(step)));
    }
}

#[test]
fn a_company_is_saved_under_a_free_or_a_chosen_name() {
    let mut data = company(2);
    data.company_names = vec!["Company 1".into()];
    let mut panel = window(data);
    assert!(click(&mut panel, ID_NEW_SET).is_empty());
    assert_eq!(shown(&panel, ID_SET_NAME), "Company 2");
    assert!(click(&mut panel, ID_CANCEL_SET).is_empty());
    assert!(panel.state.hwnd_of(ID_SET_NAME).is_null());

    click(&mut panel, ID_NEW_SET);
    type_into(&mut panel, ID_SET_NAME, "  ");
    assert!(click(&mut panel, ID_SAVE_SET).is_empty());
    assert!(!panel.state.hwnd_of(ID_SET_NAME).is_null(), "still asking");
    // The same name saves the company anew.
    type_into(&mut panel, ID_SET_NAME, " Company 1 ");
    assert_eq!(
        click(&mut panel, ID_SAVE_SET),
        [SaveCompany("Company 1".into())]
    );
    assert!(panel.state.hwnd_of(ID_SET_NAME).is_null());
}

#[test]
fn eight_companies_leave_room_only_for_a_known_name() {
    let mut data = company(2);
    data.company_names = (1..=8).map(|i| format!("Set {i}")).collect();
    let mut panel = window(data);
    click(&mut panel, ID_NEW_SET);
    assert!(click(&mut panel, ID_SAVE_SET).is_empty());
    assert!(panel.state.view.message.contains('8'));
    type_into(&mut panel, ID_SET_NAME, "Set 3");
    assert_eq!(
        click(&mut panel, ID_SAVE_SET),
        [SaveCompany("Set 3".into())]
    );
}

#[test]
fn a_company_is_deleted_only_after_a_question_and_only_once() {
    let mut data = company(2);
    data.company_names = vec!["Work".into(), "Weekend".into()];
    let mut panel = window(data);
    assert_eq!(click(&mut panel, ID_LOAD_SET + 1), [LoadCompany(1)]);
    assert!(click(&mut panel, ID_ASK_DELETE).is_empty());
    assert!(click(&mut panel, ID_KEEP_SET).is_empty());
    assert!(panel.state.hwnd_of(ID_DELETE_SET).is_null());
    click(&mut panel, ID_ASK_DELETE);
    let button = panel.state.hwnd_of(ID_DELETE_SET);
    unsafe {
        // Two clicks before the window is laid out anew.
        SendMessageW(button, BM_CLICK, 0, 0);
        SendMessageW(button, BM_CLICK, 0, 0);
        refresh(&mut panel.state);
    }
    assert_eq!(panel.poll(), [DeleteCompany(0)]);
    assert_eq!(shown(&panel, ID_LOAD_SET), "Weekend");
    // Escape takes the question back before it closes the window.
    click(&mut panel, ID_ASK_DELETE);
    assert!(panel.state.acts().cancel());
    assert!(!panel.state.acts().cancel());
}

#[test]
fn actions_go_to_the_chosen_pet_or_to_anyone() {
    let mut panel = window(company(3));
    go(&mut panel, ACTIVITIES);
    assert_eq!(
        click(&mut panel, quick_id(cmd::DANCE)),
        [RunAction(cmd::DANCE)]
    );
    assert_eq!(click(&mut panel, ID_WHO + 2), [SelectPet(3)]);
    assert_eq!(click(&mut panel, ID_RANDOM), [RunAction(cmd::ANY_SCENE)]);
    assert!(click(&mut panel, ID_WHO + 3).is_empty());
    assert!(checked(&panel, ID_WHO + 3));
    assert_eq!(
        click(&mut panel, quick_id(cmd::PLAY_TOWER)),
        [RunForAnyone(cmd::PLAY_TOWER)]
    );
    for (id, _) in crate::menu::action_names() {
        assert_eq!(click(&mut panel, quick_id(id)), [RunForAnyone(id)]);
    }
    // Alone there is nobody to choose and nobody to play with.
    panel.sync(company(1));
    assert!(panel.state.hwnd_of(ID_WHO).is_null());
    assert!(click(&mut panel, quick_id(cmd::PLAY_TAG)).is_empty());
    assert_eq!(click(&mut panel, quick_id(cmd::PET)), [RunAction(cmd::PET)]);
}

#[test]
fn a_scene_from_the_gallery_is_for_the_pet_of_that_moment() {
    let mut panel = window(company(2));
    go(&mut panel, ACTIVITIES);
    let scene = cmd::scene(CATALOG[matching_activities("")[0]].id);
    unsafe {
        let gallery = panel.state.hwnd_of(ID_GALLERY);
        SendMessageW(gallery, WM_KEYDOWN, 0x0D, 0);
        let who = panel.state.hwnd_of(ID_WHO + 1);
        SendMessageW(who, BM_CLICK, 0, 0);
        SendMessageW(gallery, WM_KEYDOWN, 0x0D, 0);
    }
    assert_eq!(
        panel.poll(),
        [RunAction(scene), SelectPet(2), RunAction(scene)]
    );
}

#[test]
fn search_narrows_the_gallery_and_survives_another_page() {
    let mut panel = window(company(1));
    go(&mut panel, ACTIVITIES);
    let all = panel.state.page_height;
    type_into(&mut panel, ID_SEARCH, "coffee");
    unsafe { refresh(&mut panel.state) };
    let found = matching_activities("coffee");
    assert!(!found.is_empty() && found.len() < 41);
    assert_eq!(panel.state.gallery.as_ref().unwrap().items(), found);
    assert!(panel.state.page_height < all);
    go(&mut panel, PETS);
    assert!(panel.state.gallery.is_none());
    go(&mut panel, ACTIVITIES);
    assert_eq!(shown(&panel, ID_SEARCH), "coffee");
    assert_eq!(panel.state.gallery.as_ref().unwrap().items(), found);
    type_into(&mut panel, ID_SEARCH, "no such scene");
    unsafe { refresh(&mut panel.state) };
    assert!(panel.state.gallery.as_ref().unwrap().items().is_empty());
    assert!(panel.poll().is_empty(), "searching plays nothing");
}

#[test]
fn a_character_is_marked_only_while_the_values_are_its_own() {
    let mut data = company(1);
    assert_eq!(data.character(), Some(2), "a new profile is lively");
    data.frequencies.cursor = 25;
    assert_eq!(data.character(), None);
    let mut panel = window(data);
    go(&mut panel, CHARACTER);
    assert!((0..4).all(|i| !checked(&panel, ID_PRESET + i)));
    let events = click(&mut panel, ID_PRESET + 3);
    assert_eq!(
        events,
        [SetFrequencies(Frequencies::uniform(100)), SetIntensity(100)]
    );
    assert!(checked(&panel, ID_PRESET + 3));
    assert!((0..6).all(|row| checked(&panel, ID_HABIT + row * 10 + 4)));
    click(&mut panel, ID_HABIT);
    assert!(!checked(&panel, ID_PRESET + 3));
}

#[test]
fn quiet_pets_keep_their_values_and_wake_up_with_a_choice() {
    let mut panel = window(company(1));
    go(&mut panel, CHARACTER);
    assert_eq!(click(&mut panel, ID_PRESET), [ToggleQuietMode(true)]);
    assert_eq!(panel.state.data.frequencies, Frequencies::default());
    assert!((0..5).all(|level| !checked(&panel, ID_HABIT + level)));
    let wanted = Frequencies {
        wandering: 75,
        ..Frequencies::default()
    };
    assert_eq!(
        click(&mut panel, ID_HABIT + 3),
        [ToggleQuietMode(false), SetFrequencies(wanted)]
    );
}

#[test]
fn never_and_back_switch_what_stands_behind_a_habit() {
    let mut panel = window(company(1));
    go(&mut panel, CHARACTER);
    let mut wanted = Frequencies::default();
    let mut with = |change: fn(&mut Frequencies)| {
        change(&mut wanted);
        SetFrequencies(wanted)
    };
    // Rows: 1 games, 4 speech, 5 scenes.
    let events = click(&mut panel, ID_HABIT + 10);
    assert_eq!(events, [ToggleSocial(false), with(|f| f.social = 0)]);
    let events = click(&mut panel, ID_HABIT + 40);
    assert_eq!(events, [ToggleBubbles(false), with(|f| f.speech = 0)]);
    let events = click(&mut panel, ID_HABIT + 50);
    assert_eq!(events, [ToggleActivities(false), SetIntensity(0)]);
    let events = click(&mut panel, ID_HABIT + 41);
    assert_eq!(events, [ToggleBubbles(true), with(|f| f.speech = 25)]);
    let events = click(&mut panel, ID_HABIT + 54);
    assert_eq!(events, [ToggleActivities(true), SetIntensity(100)]);
    // Switched off by an older version, the value behind it still waits.
    let mut old = company(1);
    old.social_enabled = false;
    assert_eq!(old.habit(Habit::Games), 0);
    assert_eq!(old.character(), None);
    // A small value is not "never".
    old.frequencies.wandering = 3;
    panel.sync(old);
    assert!(checked(&panel, ID_HABIT + 1) && checked(&panel, ID_HABIT + 10));
}

#[test]
fn switches_say_what_they_do_and_read_out_both_lines() {
    let mut panel = window(company(1));
    let mut seen = Vec::new();
    for (page, id) in [
        (CHARACTER, ID_REACTIONS),
        (CHARACTER, ID_WINTER_HATS),
        (DESKTOP, ID_AVOID_TYPING),
        (DESKTOP, ID_DESKTOP),
        (DESKTOP, ID_UI_PERCHES),
        (DESKTOP, ID_HIDE_FULLSCREEN),
        (PROGRAM, ID_AUTOSTART),
        (PROGRAM, ID_AUTO_UPDATES),
        (PROGRAM, ID_AUTO_INSTALL),
    ] {
        if panel.state.view.page != page {
            go(&mut panel, page);
        }
        let before = checked(&panel, id);
        seen.extend(click(&mut panel, id));
        assert_eq!(checked(&panel, id), !before);
    }
    assert_eq!(
        seen,
        [
            ToggleReactions(false),
            ToggleWinterHats(false),
            ToggleAvoidTyping(false),
            ToggleDesktop(false),
            ToggleUiPerches(true),
            ToggleHideFullscreen(false),
            ToggleAutostart(true),
            ToggleAutoUpdates(false),
            ToggleAutoInstall(true),
        ]
    );
    assert_eq!(
        shown(&panel, ID_AUTO_INSTALL),
        "Update at once, without asking\nOtherwise the program offers it and waits"
    );
}

#[test]
fn distances_have_words_and_the_numbers_behind_them() {
    let mut panel = window(company(2));
    go(&mut panel, DESKTOP);
    assert!(checked(&panel, ID_SPACING + 1));
    assert_eq!(click(&mut panel, ID_SPACING + 2), [SetSpacing(48.0, 144.0)]);
    assert!(panel.state.hwnd_of(ID_MIN_GAP).is_null());
    assert!(click(&mut panel, ID_SPACING + 3).is_empty());
    assert_eq!(shown(&panel, ID_MAX_GAP), "144");
    type_into(&mut panel, ID_MIN_GAP, "30,5");
    assert_eq!(leave(&mut panel, ID_MIN_GAP), [SetSpacing(30.5, 144.0)]);
    assert!(leave(&mut panel, ID_MIN_GAP).is_empty(), "unchanged");
    for nonsense in ["", "oops", "513", "NaN", "1e999", "31"] {
        type_into(&mut panel, ID_MAX_GAP, nonsense);
        assert!(leave(&mut panel, ID_MAX_GAP).is_empty(), "{nonsense}");
        assert!(!panel.state.view.message.is_empty());
        // What was typed stays there to be corrected.
        assert_eq!(shown(&panel, ID_MAX_GAP), nonsense);
    }
    assert_eq!(panel.state.data.max_gap, 144.0);
    // Neither does the field that disappears complain about itself.
    unsafe { SetFocus(panel.state.hwnd_of(ID_MAX_GAP)) };
    assert_eq!(click(&mut panel, ID_SPACING), [SetSpacing(12.0, 48.0)]);
    assert!(panel.state.view.message.is_empty());
}

#[test]
fn reopening_spacing_fields_keeps_the_exact_values() {
    let mut data = company(2);
    data.min_gap = 30.56;
    data.max_gap = 96.0001;
    let mut panel = window(data);
    go(&mut panel, DESKTOP);
    go(&mut panel, PROGRAM);
    go(&mut panel, DESKTOP);
    assert!(leave(&mut panel, ID_MIN_GAP).is_empty());
    assert_eq!(panel.state.data.min_gap, 30.56);
    assert_eq!(panel.state.data.max_gap, 96.0001);
}

#[test]
fn a_rate_of_its_own_can_be_chosen_again() {
    assert_eq!(fps_choices(60), FPS_PRESETS);
    let mut data = company(1);
    data.fps = 75;
    let mut panel = window(data);
    go(&mut panel, PROGRAM);
    assert!(checked(&panel, ID_SMOOTHNESS + 2));
    assert_eq!(shown(&panel, ID_FPS + 2), "75");
    assert!(checked(&panel, ID_FPS + 2));
    assert_eq!(click(&mut panel, ID_FPS + 3), [SetFps(120)]);
    // The row of numbers stays under the user's hand.
    assert!(checked(&panel, ID_FPS + 2) && shown(&panel, ID_FPS + 2) == "120");
    assert_eq!(click(&mut panel, ID_SMOOTHNESS), [SetFps(60)]);
    assert!(panel.state.hwnd_of(ID_FPS).is_null());
    assert_eq!(click(&mut panel, ID_SMOOTHNESS + 1), [SetFps(120)]);
}

#[test]
fn the_update_button_says_what_comes_next() {
    let mut panel = window(company(1));
    go(&mut panel, PROGRAM);
    let button = quick_id(cmd::CHECK_UPDATES);
    assert_eq!(click(&mut panel, button), [RunAction(cmd::CHECK_UPDATES)]);
    for (update, words, enabled) in [
        (UpdateStatus::Checking, "Check now", false),
        (
            UpdateStatus::Latest { hour: 9, minute: 5 },
            "Check again",
            true,
        ),
        (
            UpdateStatus::Available("1.2.3".into()),
            "Update to 1.2.3",
            true,
        ),
        (
            UpdateStatus::Downloading("1.2.3".into()),
            "Update to 1.2.3",
            false,
        ),
        (
            UpdateStatus::Ready("1.2.3".into()),
            "Update to 1.2.3",
            false,
        ),
        (UpdateStatus::Failed("no answer".into()), "Try again", true),
    ] {
        let note = update.note();
        panel.sync(PreferencesState {
            update,
            ..company(1)
        });
        assert_eq!(shown(&panel, button), words);
        assert_eq!(click(&mut panel, button).len(), usize::from(enabled));
        let said = |c: &Control| c.spec.text == note;
        assert!(panel.state.items.iter().any(said), "{note}");
    }
    assert_eq!(
        UpdateStatus::Latest { hour: 9, minute: 5 }.note(),
        "The latest one. Checked at 9:05"
    );
}

#[test]
fn resting_pets_are_brought_back_with_one_click() {
    let mut data = company(1);
    let mut panel = window(data.clone());
    assert_eq!(
        shown(&panel, ID_REST),
        "Do not disturb\nHide them for a while"
    );
    data.resting = Some("until 14:30".into());
    panel.sync(data);
    assert_eq!(
        shown(&panel, ID_REST),
        "Bring them back\nHidden until 14:30"
    );
    assert_eq!(click(&mut panel, ID_REST), [RunAction(cmd::BRING_BACK)]);
}

#[test]
fn pages_scroll_by_fractions_of_the_wheel_and_remember_their_place() {
    let mut panel = window(company(2));
    unsafe {
        SetWindowPos(
            panel.hwnd,
            null_mut(),
            0,
            0,
            1,
            1,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    go(&mut panel, ACTIVITIES);
    let wheel = |panel: &PreferencesWindow, delta: i16| unsafe {
        let what = usize::from(delta as u16) << 16;
        SendMessageW(panel.state.panel, WM_MOUSEWHEEL, what, 0);
    };
    let y = |panel: &PreferencesWindow, id| unsafe {
        let mut rect: RECT = std::mem::zeroed();
        GetWindowRect(panel.state.hwnd_of(id), &mut rect);
        rect.top
    };
    let top = y(&panel, ID_WHO);
    for _ in 0..4 {
        wheel(&panel, -30);
    }
    let one = panel.state.scroll();
    assert_eq!(one, panel.state.fonts.px(100));
    assert_eq!(y(&panel, ID_WHO), top - one, "controls move along");
    wheel(&panel, -120);
    assert_eq!(panel.state.scroll(), 2 * one);
    go(&mut panel, CHARACTER);
    assert_eq!(panel.state.scroll(), 0);
    go(&mut panel, ACTIVITIES);
    assert_eq!(panel.state.scroll(), 2 * one);
    assert_eq!(y(&panel, ID_WHO), top - 2 * one);
    for _ in 0..200 {
        wheel(&panel, -120);
    }
    let furthest = panel.state.page_height - panel.state.panel_height;
    assert_eq!(panel.state.scroll(), furthest);
    for _ in 0..200 {
        wheel(&panel, 120);
    }
    assert_eq!(panel.state.scroll(), 0);
}

#[test]
fn a_control_with_the_focus_is_scrolled_into_view_without_running_it() {
    let mut panel = window(company(2));
    unsafe {
        SetWindowPos(
            panel.hwnd,
            null_mut(),
            0,
            0,
            1,
            1,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        go(&mut panel, CHARACTER);
        let ids: Vec<_> = panel
            .state
            .items
            .iter()
            .filter(|c| !matches!(c.spec.kind, Kind::Label(_)))
            .map(|c| c.spec.id)
            .collect();
        for &id in ids.iter().chain(ids.iter().rev()) {
            let hwnd = panel.state.hwnd_of(id);
            show_control(&mut panel.state, hwnd);
            let s = &panel.state;
            let [_, y, _, h] = s.control(id).unwrap().spec.place;
            assert!(y >= s.scroll() && y + h <= s.scroll() + s.panel_height);
        }
    }
    assert!(panel.poll().is_empty());
}

#[test]
fn controls_are_painted_by_us_and_keep_their_state() {
    if high_contrast() {
        return;
    }
    let mut panel = window(company(1));
    go(&mut panel, DESKTOP);
    let colors = Colors::OWN;
    for (id, on) in [(ID_DESKTOP, true), (ID_UI_PERCHES, false)] {
        unsafe {
            let hwnd = panel.state.hwnd_of(id);
            let mut area: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut area);
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
            let previous = SelectObject(dc, bitmap);
            SendMessageW(
                hwnd,
                WM_PRINTCLIENT,
                dc as usize,
                (PRF_CLIENT | PRF_ERASEBKGND) as LPARAM,
            );
            let corner = GetPixel(dc, 1, 1);
            let px = |value| panel.state.fonts.px(value);
            // Just inside the edge of the switch.
            let switch = GetPixel(dc, area.right - px(16) - px(44) + 1, area.bottom / 2);
            SelectObject(dc, previous);
            DeleteObject(bitmap);
            DeleteDC(dc);
            ReleaseDC(null_mut(), screen);
            assert_eq!(corner, colorref(colors.plate));
            let wanted = if on { colors.accent } else { colors.off };
            assert_eq!(switch, colorref(wanted), "{id}");
        }
        assert_eq!(checked(&panel, id), on);
    }
}

#[test]
fn colors_of_text_have_enough_contrast() {
    let light = |rgb: u32| {
        let channel = |shift: u32| {
            let v = f64::from((rgb >> shift) & 255) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    };
    let contrast = |a, b| {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    let c = Colors::OWN;
    for (ink, paper) in [
        (c.text, c.page),
        (c.text, c.raised),
        (c.text, c.off),
        (c.quiet, c.page),
        (c.quiet, c.plate),
        (c.quiet, c.raised),
        (c.quiet, c.well),
        (c.section, c.page),
        (c.on_accent, c.accent),
    ] {
        assert!(contrast(ink, paper) >= 4.5, "{ink:06X} on {paper:06X}");
    }
}

#[test]
fn the_window_has_its_icons_in_both_sizes() {
    let panel = window(company(1));
    for size in [ICON_SMALL, ICON_BIG] {
        assert_ne!(
            unsafe { SendMessageW(panel.hwnd, WM_GETICON, size as usize, 0) },
            0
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
    let mut panel = window(company(1));
    go(&mut panel, ACTIVITIES);
    {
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
            type_into(&mut panel, ID_SEARCH, query);
            unsafe { refresh(&mut panel.state) };
            let expected = CATALOG
                .iter()
                .position(|item| item.title_en == title)
                .unwrap();
            assert_eq!(matching_activities(query), vec![expected], "{query}");
            assert_eq!(
                panel.state.gallery.as_ref().unwrap().selected(),
                Some(expected)
            );
        }
        assert!(panel.poll().is_empty());
    }
}
