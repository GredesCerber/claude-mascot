//! Turning control notifications into events.
use super::*;

pub(super) fn drain_gallery_runs(s: &mut WindowState) {
    let runs = s.gallery.as_mut().map(|g| g.take_runs());
    for index in runs.into_iter().flatten() {
        run(s, cmd::scene(CATALOG[index].id));
    }
}

fn run(s: &mut WindowState, command: u16) {
    s.events.push(if s.view.anyone && s.data.pet_ids.len() > 1 {
        PreferencesEvent::RunForAnyone(command)
    } else {
        PreferencesEvent::RunAction(command)
    });
}

/// `id` belongs to a row of `count` controls that starts at `base`.
fn member(id: i32, base: i32, count: usize) -> Option<usize> {
    usize::try_from(id - base).ok().filter(|&i| i < count)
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
        (ID_NAME_EDIT, EN_KILLFOCUS) => rename(s),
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
    use PreferencesEvent::*;
    if s.control(id).is_none_or(|c| !c.spec.enabled) {
        return;
    }
    let on = SendMessageW(control, BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT;
    let toggle = |field: &mut bool, event: fn(bool) -> PreferencesEvent| {
        *field = on;
        event(on)
    };
    if let Some(page) = member(id, ID_NAV_BASE, PAGE_COUNT) {
        return select_page(s, page);
    }
    if let Some(index) = member(id, ID_CARD, s.data.pet_ids.len()) {
        return select_pet(s, index);
    }
    if let Some(index) = member(id, ID_WHO, s.data.pet_ids.len() + 1) {
        s.view.anyone = index == s.data.pet_ids.len();
        if !s.view.anyone {
            select_pet(s, index);
        }
        return;
    }
    if let Some(index) = member(id, ID_SWATCH, crate::palette::PRESETS.len()) {
        let (command, _, rgb) = crate::palette::PRESETS[index];
        let selected = s.data.selected();
        if let Some(color) = s.data.pet_colors.get_mut(selected) {
            *color = rgb;
        }
        return s.events.push(RunAction(command));
    }
    if let Some(index) = member(id, ID_LOAD_SET, s.data.company_names.len()) {
        return s.events.push(LoadCompany(index));
    }
    if let Some(index) = member(id, ID_ASK_DELETE, s.data.company_names.len()) {
        s.view.deleting = Some(index);
        return s.view.message.clear();
    }
    if let Some(card) = member(id, ID_PRESET, CHARACTERS.len()) {
        return choose_character(s, card);
    }
    if let Some(cell) = member(id, ID_HABIT, HABITS.len() * 10) {
        let value = (cell % 10 * 25).min(100) as u8;
        if std::mem::take(&mut s.data.quiet_mode) {
            s.events.push(ToggleQuietMode(false));
        }
        let events = s.data.set_habit(HABITS[cell / 10], value);
        return s.events.extend(events);
    }
    if let Some(index) = member(id, ID_SPACING, SPACINGS.len() + 1) {
        s.view.own_spacing = index == SPACINGS.len();
        s.view.message.clear();
        if let Some(&(min, max)) = SPACINGS.get(index) {
            (s.data.min_gap, s.data.max_gap) = (min, max);
            s.events.push(SetSpacing(min, max));
        }
        return;
    }
    if let Some(index) = member(id, ID_LANGUAGE, 2) {
        use crate::language::Language;
        let language = [Language::English, Language::Russian][index];
        if language != crate::language::current() {
            s.events.push(SetLanguage(language));
        }
        return;
    }
    if let Some(index) = member(id, ID_SMOOTHNESS, 3) {
        s.view.own_fps = index == 2;
        if let Some(&fps) = [60, 120].get(index) {
            set_fps(s, fps);
        }
        return;
    }
    let rates = fps_choices(s.data.fps);
    if let Some(index) = member(id, ID_FPS, rates.len()) {
        // The row stays open even if the rate has a word of its own.
        s.view.own_fps = true;
        return set_fps(s, rates[index]);
    }
    let event = match id {
        ID_REST => {
            if s.data.resting.is_some() {
                RunAction(cmd::BRING_BACK)
            } else {
                PostMessageW(s.hwnd, ASK_HOW_LONG, 0, 0);
                return;
            }
        }
        ID_ADD_PET => AddPet,
        ID_REMOVE_PET => RemovePet,
        ID_RETURN_PET => ReturnPet,
        ID_RETURN_ALL => ReturnAll,
        ID_OWN_COLOR => ChooseColor,
        ID_DISTINCT_COLORS => RunAction(cmd::DISTINCT_COLORS),
        ID_RESET_SCALE => {
            s.data.scale = 1.0;
            SetScale(1.0)
        }
        ID_NEW_SET => {
            s.view.message.clear();
            s.view.naming = Some(free_company_name(&s.data.company_names));
            return;
        }
        ID_CANCEL_SET => {
            s.view.naming = None;
            return;
        }
        ID_SAVE_SET => return save_company(s),
        ID_KEEP_SET => {
            s.view.deleting = None;
            return;
        }
        ID_DELETE_SET => {
            let Some(index) = s.view.deleting.take() else {
                return;
            };
            if index < s.data.company_names.len() {
                // A second click in this frame must not hit the next company.
                s.data.company_names.remove(index);
            }
            DeleteCompany(index)
        }
        ID_RANDOM => return run(s, cmd::ANY_SCENE),
        ID_REACTIONS => toggle(&mut s.data.auto_reactions, ToggleReactions),
        ID_AVOID_TYPING => toggle(&mut s.data.avoid_typing, ToggleAvoidTyping),
        ID_WINTER_HATS => toggle(&mut s.data.winter_hats, ToggleWinterHats),
        ID_DESKTOP => toggle(&mut s.data.desktop_perches, ToggleDesktop),
        ID_UI_PERCHES => toggle(&mut s.data.ui_perches, ToggleUiPerches),
        ID_HIDE_FULLSCREEN => toggle(&mut s.data.hide_fullscreen, ToggleHideFullscreen),
        ID_AUTOSTART => toggle(&mut s.data.autostart, ToggleAutostart),
        ID_AUTO_UPDATES => toggle(&mut s.data.auto_updates, ToggleAutoUpdates),
        ID_AUTO_INSTALL => toggle(&mut s.data.auto_install_updates, ToggleAutoInstall),
        _ if id == quick_id(cmd::CHECK_UPDATES) => RunAction(cmd::CHECK_UPDATES),
        _ => {
            if let Ok(command) = u16::try_from(id - ID_QUICK_BASE) {
                if cmd::needs_pets(command) {
                    run(s, command);
                }
            }
            return;
        }
    };
    s.events.push(event);
}

pub(super) unsafe fn select_page(s: &mut WindowState, page: usize) {
    if page >= PAGE_COUNT || page == s.view.page {
        return;
    }
    commit_edits(s);
    s.view.page = page;
    s.view.naming = None;
    s.view.deleting = None;
    s.view.message.clear();
    s.wheel_remainder = 0;
}

fn select_pet(s: &mut WindowState, index: usize) {
    let id = s.data.pet_ids[index];
    s.view.anyone = false;
    if id != s.data.selected_pet_id {
        s.data.selected_pet_id = id;
        s.view.message.clear();
        s.events.push(PreferencesEvent::SelectPet(id));
    }
}

fn choose_character(s: &mut WindowState, card: usize) {
    let quiet = card == 0;
    if s.data.quiet_mode != quiet {
        s.data.quiet_mode = quiet;
        s.events.push(PreferencesEvent::ToggleQuietMode(quiet));
    }
    if !quiet {
        for habit in HABITS {
            let events = s.data.set_habit(habit, CHARACTERS[card]);
            s.events.extend(events);
        }
        // One event with all values is enough.
        let last = s
            .events
            .iter()
            .rposition(|e| matches!(e, PreferencesEvent::SetFrequencies(_)));
        let mut index = 0;
        s.events.retain(|e| {
            let keep = !matches!(e, PreferencesEvent::SetFrequencies(_)) || Some(index) == last;
            index += 1;
            keep
        });
    }
}

fn set_fps(s: &mut WindowState, fps: u32) {
    if s.data.fps != fps {
        s.data.fps = fps;
        s.events.push(PreferencesEvent::SetFps(fps));
    }
}

/// A name that can be kept, or what is wrong with it.
fn valid_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        Err(crate::language::text(
            "A name needs at least one letter.",
            "Нужна хотя бы одна буква.",
        ))
    } else if name.chars().count() > 64 || name.chars().any(char::is_control) {
        Err(crate::language::text(
            "A name can have up to 64 characters.",
            "Имя может быть не длиннее 64 знаков.",
        ))
    } else {
        Ok(name.to_owned())
    }
}

/// Keep what stands in the name field.
unsafe fn rename(s: &mut WindowState) {
    let edit = s.hwnd_of(ID_NAME_EDIT);
    let index = s.data.selected();
    if edit.is_null() || index >= s.data.pet_names.len() {
        return;
    }
    match valid_name(&text_of(edit)) {
        Ok(name) if name == s.data.pet_names[index] => {}
        Ok(name) => {
            s.data.pet_names[index].clone_from(&name);
            s.view.message.clear();
            s.events
                .push(PreferencesEvent::RenamePet(s.data.pet_ids[index], name));
        }
        Err(message) => {
            s.view.message = message.into();
            set_text(edit, &s.data.pet_names[index]);
        }
    }
}

unsafe fn set_own_spacing(s: &mut WindowState) {
    let value = |id| {
        text_of(s.hwnd_of(id))
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .unwrap_or(f64::NAN)
    };
    let (min, max) = (value(ID_MIN_GAP), value(ID_MAX_GAP));
    if !crate::settings::valid_personal_space(min, max) {
        s.view.message = crate::language::text(
            "These numbers do not fit: from 8 to 256, and up to 512 but at least 8 more.",
            "Такие числа не подходят: от 8 до 256 и до 512, но хотя бы на 8 больше.",
        )
        .into();
    } else {
        s.view.message.clear();
        if (min, max) != (s.data.min_gap, s.data.max_gap) {
            (s.data.min_gap, s.data.max_gap) = (min, max);
            s.view.own_spacing = true;
            s.events.push(PreferencesEvent::SetSpacing(min, max));
        }
    }
}

unsafe fn save_company(s: &mut WindowState) {
    match valid_name(&text_of(s.hwnd_of(ID_SET_NAME))) {
        Ok(name) if s.data.company_names.len() >= 8 && !s.data.company_names.contains(&name) => {
            s.view.message = crate::language::text(
                "There is room for 8 companies. Delete one or use its name.",
                "Помещается 8 компаний. Удали одну или возьми её имя.",
            )
            .into();
        }
        Ok(name) => {
            s.view.naming = None;
            s.events.push(PreferencesEvent::SaveCompany(name));
        }
        Err(message) => s.view.message = message.into(),
    }
}

/// "Company 1", or the next number that is free.
fn free_company_name(taken: &[String]) -> String {
    (1..)
        .map(|n| crate::localized_format!("Company {n}", "Компания {n}"))
        .find(|name| !taken.contains(name))
        .unwrap()
}

/// What an edit still holds counts, whichever way the user leaves it.
pub(super) unsafe fn commit_edits(s: &mut WindowState) {
    let focus = GetFocus();
    if focus.is_null() {
        return;
    }
    if focus == s.hwnd_of(ID_NAME_EDIT) {
        rename(s);
    } else if focus == s.hwnd_of(ID_MIN_GAP) || focus == s.hwnd_of(ID_MAX_GAP) {
        set_own_spacing(s);
    }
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

/// Escape. Returns whether there was a question to take back.
pub(super) fn cancel(s: &mut WindowState) -> bool {
    s.view.naming.take().is_some() | s.view.deleting.take().is_some()
}

pub(super) unsafe fn slide(s: &mut WindowState) {
    let step = SendMessageW(s.hwnd_of(ID_SCALE), TBM_GETPOS, 0, 0) as i32;
    let scale = scale_of_step(step);
    if (s.data.scale - scale).abs() > f64::EPSILON {
        s.data.scale = scale;
        s.events.push(PreferencesEvent::SetScale(scale));
        PostMessageW(s.hwnd, REFRESH, 0, 0);
    }
}
