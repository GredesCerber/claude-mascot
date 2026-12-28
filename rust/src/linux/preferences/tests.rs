//! The window without a screen: clicks and keys go in, events and pictures out.
use super::*;

fn company(pets: usize) -> PreferencesState {
    PreferencesState {
        pet_ids: (1..=pets as u64).collect(),
        pet_names: (1..=pets).map(|n| format!("Claude #{n}")).collect(),
        pet_colors: vec![crate::palette::DEFAULT_BODY_COLOR; pets],
        ..PreferencesState::default()
    }
}

fn window(data: PreferencesState) -> State {
    let mut state = State::new(Fonts::new(1.0));
    state.sync(data);
    state
}

/// A click in the middle of a control, after scrolling to it.
fn click(state: &mut State, id: i32) -> Vec<PreferencesEvent> {
    let place = state.spec(id).unwrap_or_else(|| panic!("no {id}")).place;
    if !state.bar.iter().any(|spec| spec.id == id) {
        state.show_part(place[1], place[3]);
    }
    let [x, y, w, h] = state.area(state.spec(id).unwrap());
    state.moved((x + w / 2, y + h / 2));
    assert_eq!(state.hover, Some(id), "something else is on top");
    state.press();
    state.release();
    std::mem::take(&mut state.events)
}

fn key(name: u32) -> Key {
    Key {
        name,
        latin: name,
        letter: None,
        shift: false,
        control: false,
    }
}

fn write(state: &mut State, text: &str) {
    for letter in text.chars() {
        let key = Key {
            letter: Some(letter),
            ..key(0)
        };
        assert!(state.key(key).is_some());
    }
}

#[test]
#[ignore = "needs two monitors of 1280x1024 on one X screen, see rust.yml"]
fn settings_fit_one_monitor() {
    let mut settings = PreferencesWindow {
        state: State::new(Fonts::new(2.0)),
        frame: None,
    };
    let frame = settings.open().unwrap();
    assert_eq!(frame.x.size, (2560, 1024));
    let hints = frame.x.numbers(
        frame.window,
        AtomEnum::WM_NORMAL_HINTS.into(),
        AtomEnum::WM_SIZE_HINTS,
    );
    assert!(hints[0] & (1 << 4) != 0, "no minimum size");
    assert!(hints[5] > 0 && hints[5] <= 1280);
    assert!((1..=1280).contains(&settings.state.size.0));
}

#[test]
fn every_page_stays_in_its_window_at_every_size() {
    for (width, scale) in [(760, 1.0), (964, 1.0), (1700, 1.0), (1928, 2.0)] {
        let mut state = window(company(8));
        state.fonts = Fonts::new(scale);
        state.size = (width, 700);
        for page in 0..PAGE_COUNT {
            state.open_page(page);
            state.view.own_spacing = true;
            state.view.own_fps = true;
            state.refresh();
            let right = width - state.fonts.px(BAR_W);
            for spec in &state.page.specs {
                let [x, y, w, h] = spec.place;
                assert!(x >= 0 && x + w <= right, "{width} {scale}: {spec:?}");
                assert!(y >= 0 && y + h <= state.page.height, "{spec:?}");
            }
            let canvas = state.paint();
            assert!(canvas.pixels.iter().all(|pixel| pixel >> 24 == 255));
        }
    }
}

#[test]
fn what_is_not_possible_here_is_not_offered() {
    let mut state = window(company(1));
    for id in [ID_AVOID_TYPING, ID_DESKTOP, ID_UI_PERCHES, ID_OWN_COLOR] {
        for page in 0..PAGE_COUNT {
            state.open_page(page);
            assert!(state.spec(id).is_none());
        }
    }
}

#[test]
fn clicks_reach_the_program() {
    use PreferencesEvent::*;
    let mut state = window(company(2));
    assert_eq!(click(&mut state, ID_CARD + 1), [SelectPet(2)]);
    assert!(click(&mut state, ID_NAV_BASE + PROGRAM as i32).is_empty());
    assert_eq!(state.view.page, PROGRAM);
    assert_eq!(click(&mut state, ID_AUTOSTART), [ToggleAutostart(true)]);
    assert_eq!(click(&mut state, ID_AUTOSTART), [ToggleAutostart(false)]);
    click(&mut state, ID_NAV_BASE + CHARACTER as i32);
    assert_eq!(click(&mut state, ID_WINTER_HATS), [ToggleWinterHats(false)]);
    click(&mut state, ID_NAV_BASE + ACTIVITIES as i32);
    let dance = quick_id(cmd::DANCE);
    assert_eq!(click(&mut state, dance), [RunAction(cmd::DANCE)]);
    // Pressed here and let go there is no click.
    let [x, y, ..] = state.area(state.spec(dance).unwrap());
    state.moved((x + 2, y + 2));
    state.press();
    state.moved((1, 1));
    state.release();
    assert!(state.events.is_empty());
}

#[test]
fn a_name_is_typed_kept_and_refused() {
    use PreferencesEvent::*;
    let mut state = window(company(2));
    click(&mut state, ID_NAME_EDIT);
    write(&mut state, "Рыжик");
    // The first letter took the place of all that was there.
    assert!(state.key(key(named::BACKSPACE)).is_some());
    assert!(state.key(key(named::LEFT)).is_some());
    write(&mut state, "!");
    assert!(state.key(key(named::ENTER)).is_some());
    assert_eq!(state.events, [RenamePet(1, "Рыж!и".into())]);
    state.events.clear();
    state.key(key(named::BACKSPACE));
    assert!(click(&mut state, ID_CARD).is_empty());
    assert!(!state.view.message.is_empty(), "a name needs a letter");
    assert_eq!(state.spec(ID_NAME_EDIT).unwrap().text, "Рыж!и");
}

#[test]
fn a_refused_name_keeps_its_page_and_says_why() {
    let mut state = window(company(2));
    let old = state.data.selected_name().to_owned();
    click(&mut state, ID_NAME_EDIT);
    state.key(key(named::BACKSPACE));
    for name in [named::TAB, u32::from('f')] {
        state.key(Key {
            control: true,
            ..key(name)
        });
        assert_eq!(state.view.page, PETS);
        assert!(!state.view.message.is_empty());
        assert_eq!(state.focus, Some(ID_NAME_EDIT));
        assert_eq!(state.spec(ID_NAME_EDIT).unwrap().text, old);
        // Ready for another one.
        state.key(key(named::BACKSPACE));
    }
    write(&mut state, "Bob");
    state.key(Key {
        control: true,
        ..key(named::TAB)
    });
    assert_ne!(state.view.page, PETS);
    assert_eq!(state.events, [PreferencesEvent::RenamePet(1, "Bob".into())]);
}

#[test]
fn both_distances_are_one_edit() {
    let mut state = window(company(2));
    state.open_page(DESKTOP);
    click(&mut state, ID_SPACING + 3);
    click(&mut state, ID_MIN_GAP);
    write(&mut state, "150");
    // Larger than the other one, but that one follows.
    state.key(key(named::TAB));
    assert_eq!(state.focus, Some(ID_MAX_GAP));
    assert!(state.events.is_empty() && state.view.message.is_empty());
    assert_eq!(state.spec(ID_MIN_GAP).unwrap().text, "150", "still shown");
    // Back and forth changes nothing.
    state.set_focus(Some(ID_MIN_GAP));
    state.set_focus(Some(ID_MAX_GAP));
    write(&mut state, "300");
    state.key(key(named::TAB));
    assert_eq!(state.events, [PreferencesEvent::SetSpacing(150.0, 300.0)]);
}

#[test]
fn half_an_edit_does_not_outlive_its_fields() {
    let mut state = window(company(2));
    state.open_page(DESKTOP);
    click(&mut state, ID_SPACING + 3);
    click(&mut state, ID_MIN_GAP);
    write(&mut state, "150");
    state.key(key(named::TAB));
    // Somebody else has chosen one of the usual distances meanwhile.
    state.view.own_spacing = false;
    state.refresh();
    state.view.own_spacing = true;
    state.refresh();
    let shown = &state.spec(ID_MIN_GAP).unwrap().text;
    assert_eq!(*shown, compact_number(state.data.min_gap));
}

#[test]
fn a_company_is_saved_and_deleted() {
    use PreferencesEvent::*;
    let mut state = window(company(2));
    assert!(click(&mut state, ID_NEW_SET).is_empty());
    assert_eq!(state.focus, Some(ID_SET_NAME));
    write(&mut state, "Friends");
    state.key(key(named::ENTER));
    assert_eq!(state.events, [SaveCompany("Friends".into())]);
    state.events.clear();
    let mut data = state.data.clone();
    data.company_names = vec!["Friends".into()];
    state.sync(data);
    click(&mut state, ID_ASK_DELETE);
    assert_eq!(state.focus, Some(ID_KEEP_SET));
    assert!(state.key(key(named::ESCAPE)).is_some(), "takes it back");
    click(&mut state, ID_ASK_DELETE);
    assert_eq!(click(&mut state, ID_DELETE_SET), [DeleteCompany(0)]);
    assert!(state.key(key(named::ESCAPE)).is_none(), "closes the window");
}

#[test]
fn scenes_are_found_and_played() {
    let mut state = window(company(1));
    state.open_page(ACTIVITIES);
    let all = state.shelf.items.len();
    click(&mut state, ID_SEARCH);
    write(&mut state, "кофе");
    assert!(!state.shelf.items.is_empty() && state.shelf.items.len() < all);
    assert_eq!(state.focus, Some(ID_SEARCH));
    state.key(key(named::TAB));
    state.key(key(named::TAB));
    assert_eq!(state.focus, Some(ID_GALLERY));
    state.key(key(named::ENTER));
    let scene = cmd::scene(CATALOG[state.shelf.items[0]].id);
    assert_eq!(state.events, [PreferencesEvent::RunAction(scene)]);
}

#[test]
fn the_keyboard_reaches_every_control() {
    for page in 0..PAGE_COUNT {
        let mut state = window(company(3));
        state.open_page(page);
        let stops = state.stops();
        for _ in 0..stops.len() {
            state.key(key(named::TAB));
            let id = state.focus.unwrap();
            assert!(stops.contains(&id));
            if let Some(spec) = state.page.specs.iter().find(|spec| spec.id == id) {
                let [_, y, _, h] = state.area(spec);
                assert!(y < state.size.1 && y + h > 0, "out of sight: {spec:?}");
            }
        }
        // And from there with the arrows to every choice.
        let mut reached = stops.clone();
        for &stop in &stops {
            for step in [-1, 1] {
                let mut id = stop;
                while let Some(next) = state.neighbour(id, step) {
                    reached.push(next);
                    id = next;
                }
            }
        }
        for spec in state.bar.iter().chain(&state.page.specs) {
            let silent = matches!(spec.kind, Kind::Label(_)) || !spec.enabled;
            assert!(silent || reached.contains(&spec.id), "{spec:?}");
        }
    }
}

#[test]
fn an_offscreen_card_does_not_request_animation() {
    let mut state = window(company(1));
    state.size = (760, 420);
    state.open_page(ACTIVITIES);
    state.set_focus(Some(ID_GALLERY));
    state.shelf.choose(Some(0));

    // Leave room to scroll even with just one row of cards.
    let top = state.spec(ID_GALLERY).unwrap().place[1];
    let [_, _, _, h] = state.shelf.place(state.fonts.scale, 0);
    state.page.height = top + h + state.size.1;
    state.scroll_to(top);
    state.key(key(named::PAGE_DOWN));
    assert_eq!(state.scroll(), top + h);
    state.paint();
    assert_eq!(state.shelf.chosen, Some(0));
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(!state.shelf.moves());

    state.key(key(named::PAGE_UP));
    state.paint();
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(state.shelf.moves());
}

#[test]
fn a_card_stops_when_nobody_looks_and_nothing_is_left_after_closing() {
    let mut state = window(company(1));
    state.open_page(ACTIVITIES);
    state.set_focus(Some(ID_GALLERY));
    state.shelf.choose(Some(0));
    assert!(state.shelf.moves());
    state.key(key(named::TAB));
    assert!(!state.shelf.moves(), "it would be painted for ever");
    state.open_page(PETS);
    let [x, y, w, h] = state.area(state.spec(ID_SCALE).unwrap());
    state.moved((x + w / 2, y + h / 2));
    state.press();
    state.close();
    state.events.clear();
    state.moved((x, y));
    assert!(state.events.is_empty(), "nobody holds the slider");
}

#[test]
fn a_name_is_kept_when_the_user_goes_on_elsewhere() {
    let mut state = window(company(1));
    click(&mut state, ID_NAME_EDIT);
    write(&mut state, "Bob");
    state.leave_field();
    assert_eq!(state.events, [PreferencesEvent::RenamePet(1, "Bob".into())]);
    // A click into the same field starts anew.
    click(&mut state, ID_NAME_EDIT);
    assert!(state.typing.is_some());
}

#[test]
fn the_slider_follows_mouse_and_keys() {
    let mut state = window(company(1));
    let [x, y, w, h] = state.area(state.spec(ID_SCALE).unwrap());
    state.moved((x + w - 1, y + h / 2));
    state.press();
    assert_eq!(state.events, [PreferencesEvent::SetScale(3.0)]);
    state.moved((x - 500, y));
    assert_eq!(state.data.scale, 0.75);
    state.release();
    state.events.clear();
    state.key(key(named::RIGHT));
    assert_eq!(state.events, [PreferencesEvent::SetScale(0.8)]);
}
