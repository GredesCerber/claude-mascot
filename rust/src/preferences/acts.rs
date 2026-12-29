//! What a click means: the same rules on every system. Nothing here knows a
//! window. It changes what the window shows, and the events tell the program.
use super::*;

/// The parts of the window that a click can change.
pub(super) struct Acts<'a> {
    pub data: &'a mut PreferencesState,
    pub view: &'a mut View,
    pub events: &'a mut Vec<PreferencesEvent>,
}

/// What only the window itself can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum After {
    Nothing,
    Page(usize),
    /// A menu asks for how long the pets shall rest.
    AskHowLong,
    /// `save_company` with the name that stands in its field.
    SaveCompany,
}

impl Acts<'_> {
    /// A click on this control, or its key. `on` is how a switch stands then.
    pub fn click(&mut self, id: i32, on: bool) -> After {
        if let Some(page) = member(id, ID_NAV_BASE, PAGE_COUNT) {
            return After::Page(page);
        }
        match id {
            ID_REST if self.data.resting.is_none() => return After::AskHowLong,
            ID_SAVE_SET => return After::SaveCompany,
            _ => self.choose(id, on),
        }
        After::Nothing
    }

    fn choose(&mut self, id: i32, on: bool) {
        use PreferencesEvent::*;
        let toggle = |field: &mut bool, event: fn(bool) -> PreferencesEvent| {
            *field = on;
            event(on)
        };
        if let Some(index) = member(id, ID_CARD, self.data.pet_ids.len()) {
            return self.select_pet(index);
        }
        if let Some(index) = member(id, ID_WHO, self.data.pet_ids.len() + 1) {
            self.view.anyone = index == self.data.pet_ids.len();
            if !self.view.anyone {
                self.select_pet(index);
            }
            return;
        }
        if let Some(index) = member(id, ID_SWATCH, crate::palette::PRESETS.len()) {
            let (command, _, rgb) = crate::palette::PRESETS[index];
            let selected = self.data.selected();
            if let Some(color) = self.data.pet_colors.get_mut(selected) {
                *color = rgb;
            }
            return self.events.push(RunAction(command));
        }
        if let Some(index) = member(id, ID_LOAD_SET, self.data.company_names.len()) {
            return self.events.push(LoadCompany(index));
        }
        if let Some(index) = member(id, ID_ASK_DELETE, self.data.company_names.len()) {
            self.view.deleting = Some(index);
            return self.view.message.clear();
        }
        if let Some(card) = member(id, ID_PRESET, CHARACTERS.len()) {
            return self.choose_character(card);
        }
        if let Some(cell) = member(id, ID_HABIT, HABITS.len() * 10) {
            let value = (cell % 10 * 25).min(100) as u8;
            if std::mem::take(&mut self.data.quiet_mode) {
                self.events.push(ToggleQuietMode(false));
            }
            let events = self.data.set_habit(HABITS[cell / 10], value);
            return self.events.extend(events);
        }
        if let Some(index) = member(id, ID_SPACING, SPACINGS.len() + 1) {
            self.view.own_spacing = index == SPACINGS.len();
            self.view.message.clear();
            if let Some(&(min, max)) = SPACINGS.get(index) {
                (self.data.min_gap, self.data.max_gap) = (min, max);
                self.events.push(SetSpacing(min, max));
            }
            return;
        }
        if let Some(index) = member(id, ID_LANGUAGE, 2) {
            use crate::language::Language;
            let language = [Language::English, Language::Russian][index];
            if language != crate::language::current() {
                self.events.push(SetLanguage(language));
            }
            return;
        }
        if let Some(index) = member(id, ID_SMOOTHNESS, 3) {
            self.view.own_fps = index == 2;
            if let Some(&fps) = [60, 120].get(index) {
                self.set_fps(fps);
            }
            return;
        }
        let rates = fps_choices(self.data.fps);
        if let Some(index) = member(id, ID_FPS, rates.len()) {
            // The row stays open even if the rate has a word of its own.
            self.view.own_fps = true;
            return self.set_fps(rates[index]);
        }
        let event = match id {
            ID_REST => RunAction(cmd::BRING_BACK),
            ID_ADD_PET => AddPet,
            ID_REMOVE_PET => RemovePet,
            ID_RETURN_PET => ReturnPet,
            ID_RETURN_ALL => ReturnAll,
            ID_OWN_COLOR => ChooseColor,
            ID_DISTINCT_COLORS => RunAction(cmd::DISTINCT_COLORS),
            ID_RESET_SCALE => {
                self.data.scale = 1.0;
                SetScale(1.0)
            }
            ID_NEW_SET => {
                self.view.message.clear();
                self.view.naming = Some(free_company_name(&self.data.company_names));
                return;
            }
            ID_CANCEL_SET => {
                self.view.naming = None;
                return;
            }
            ID_KEEP_SET => {
                self.view.deleting = None;
                return;
            }
            ID_DELETE_SET => {
                let Some(index) = self.view.deleting.take() else {
                    return;
                };
                if index < self.data.company_names.len() {
                    // A second click in this frame must not hit the next company.
                    self.data.company_names.remove(index);
                }
                DeleteCompany(index)
            }
            ID_RANDOM => return self.run(cmd::ANY_SCENE),
            ID_REACTIONS => toggle(&mut self.data.auto_reactions, ToggleReactions),
            ID_AVOID_TYPING => toggle(&mut self.data.avoid_typing, ToggleAvoidTyping),
            ID_WINTER_HATS => toggle(&mut self.data.winter_hats, ToggleWinterHats),
            ID_DESKTOP => toggle(&mut self.data.desktop_perches, ToggleDesktop),
            ID_UI_PERCHES => toggle(&mut self.data.ui_perches, ToggleUiPerches),
            ID_HIDE_FULLSCREEN => toggle(&mut self.data.hide_fullscreen, ToggleHideFullscreen),
            ID_AUTOSTART => toggle(&mut self.data.autostart, ToggleAutostart),
            ID_AUTO_UPDATES => toggle(&mut self.data.auto_updates, ToggleAutoUpdates),
            ID_AUTO_INSTALL => toggle(&mut self.data.auto_install_updates, ToggleAutoInstall),
            _ if id == quick_id(cmd::CHECK_UPDATES) => RunAction(cmd::CHECK_UPDATES),
            _ => {
                if let Ok(command) = u16::try_from(id - ID_QUICK_BASE) {
                    if cmd::needs_pets(command) {
                        self.run(command);
                    }
                }
                return;
            }
        };
        self.events.push(event);
    }

    fn select_pet(&mut self, index: usize) {
        let id = self.data.pet_ids[index];
        self.view.anyone = false;
        if id != self.data.selected_pet_id {
            self.data.selected_pet_id = id;
            self.view.message.clear();
            self.events.push(PreferencesEvent::SelectPet(id));
        }
    }

    fn choose_character(&mut self, card: usize) {
        let quiet = card == 0;
        if self.data.quiet_mode != quiet {
            self.data.quiet_mode = quiet;
            self.events.push(PreferencesEvent::ToggleQuietMode(quiet));
        }
        if !quiet {
            for habit in HABITS {
                let events = self.data.set_habit(habit, CHARACTERS[card]);
                self.events.extend(events);
            }
            // One event with all values is enough.
            let last = self
                .events
                .iter()
                .rposition(|e| matches!(e, PreferencesEvent::SetFrequencies(_)));
            let mut index = 0;
            self.events.retain(|e| {
                let keep = !matches!(e, PreferencesEvent::SetFrequencies(_)) || Some(index) == last;
                index += 1;
                keep
            });
        }
    }

    fn set_fps(&mut self, fps: u32) {
        if self.data.fps != fps {
            self.data.fps = fps;
            self.events.push(PreferencesEvent::SetFps(fps));
        }
    }

    /// Keep this name for the selected pet, or say what is wrong with it. True
    /// if the field has to show the old name again.
    pub fn rename(&mut self, name: &str) -> bool {
        let index = self.data.selected();
        if index >= self.data.pet_names.len() {
            return false;
        }
        match valid_name(name) {
            Ok(name) if name == self.data.pet_names[index] => {}
            Ok(name) => {
                self.data.pet_names[index].clone_from(&name);
                self.view.message.clear();
                let id = self.data.pet_ids[index];
                self.events.push(PreferencesEvent::RenamePet(id, name));
            }
            Err(message) => {
                self.view.message = message.into();
                return true;
            }
        }
        false
    }

    pub fn set_own_spacing(&mut self, min: &str, max: &str) {
        let value = |text: &str| {
            text.trim()
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(f64::NAN)
        };
        let (min, max) = (value(min), value(max));
        if !crate::settings::valid_personal_space(min, max) {
            self.view.message = crate::language::text(
                "These numbers do not fit: “from” is 8 to 256, “to” is 512 at most and at least 8 more than “from”.",
                "Такие числа не подходят: в поле «от» нужно от 8 до 256, в поле «до» не больше 512 и хотя бы на 8 больше, чем в «от».",
            )
            .into();
        } else {
            self.view.message.clear();
            if (min, max) != (self.data.min_gap, self.data.max_gap) {
                (self.data.min_gap, self.data.max_gap) = (min, max);
                self.view.own_spacing = true;
                self.events.push(PreferencesEvent::SetSpacing(min, max));
            }
        }
    }

    pub fn save_company(&mut self, name: &str) {
        let taken = &self.data.company_names;
        match valid_name(name) {
            Ok(name) if taken.len() >= 8 && !taken.contains(&name) => {
                self.view.message = crate::language::text(
                    "There is room for 8 companies. Delete one or use its name.",
                    "Помещается 8 компаний. Удали одну или возьми её имя.",
                )
                .into();
            }
            Ok(name) => {
                self.view.naming = None;
                self.events.push(PreferencesEvent::SaveCompany(name));
            }
            Err(message) => self.view.message = message.into(),
        }
    }

    /// The slider stands at this step. True if that is another size.
    pub fn set_scale_step(&mut self, step: i32) -> bool {
        let scale = scale_of_step(step);
        let other = (self.data.scale - scale).abs() > f64::EPSILON;
        if other {
            self.data.scale = scale;
            self.events.push(PreferencesEvent::SetScale(scale));
        }
        other
    }

    /// Another page. What stands in the edits is kept before.
    pub fn open_page(&mut self, page: usize) {
        self.view.page = page;
        self.view.naming = None;
        self.view.deleting = None;
        self.view.message.clear();
    }

    /// Escape. Returns whether there was a question to take back.
    pub fn cancel(&mut self) -> bool {
        self.view.naming.take().is_some() | self.view.deleting.take().is_some()
    }

    pub fn run(&mut self, command: u16) {
        self.events
            .push(if self.view.anyone && self.data.pet_ids.len() > 1 {
                PreferencesEvent::RunForAnyone(command)
            } else {
                PreferencesEvent::RunAction(command)
            });
    }
}

/// `id` belongs to a row of `count` controls that starts at `base`.
fn member(id: i32, base: i32, count: usize) -> Option<usize> {
    usize::try_from(id - base).ok().filter(|&i| i < count)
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

/// "Company 1", or the next number that is free.
fn free_company_name(taken: &[String]) -> String {
    (1..)
        .map(|n| crate::localized_format!("Company {n}", "Компания {n}"))
        .find(|name| !taken.contains(name))
        .unwrap()
}

/// The slider goes from 75 to 300 percent in steps of 5.
pub(super) const SCALE_STEPS: i32 = 45;
pub(super) fn scale_step(scale: f64) -> i32 {
    (((scale * 100.0 - 75.0) / 5.0).round() as i32).clamp(0, SCALE_STEPS)
}
pub(super) fn scale_of_step(step: i32) -> f64 {
    f64::from(75 + step.clamp(0, SCALE_STEPS) * 5) / 100.0
}

#[cfg(test)]
mod act_tests {
    use super::*;

    fn act<T>(
        data: &mut PreferencesState,
        view: &mut View,
        with: impl FnOnce(&mut Acts) -> T,
    ) -> (T, Vec<PreferencesEvent>) {
        let mut events = Vec::new();
        let result = with(&mut Acts {
            data,
            view,
            events: &mut events,
        });
        (result, events)
    }

    #[test]
    fn a_click_changes_the_window_and_tells_the_program() {
        use PreferencesEvent::*;
        let (mut data, mut view) = (PreferencesState::default(), View::default());
        let mut click = |id, on| act(&mut data, &mut view, |acts| acts.click(id, on));
        assert_eq!(click(ID_NAV_BASE + 2, true), (After::Page(2), vec![]));
        assert_eq!(click(ID_REST, false), (After::AskHowLong, vec![]));
        assert_eq!(click(ID_SAVE_SET, false), (After::SaveCompany, vec![]));
        let nothing = |events| (After::Nothing, events);
        assert_eq!(
            click(ID_WINTER_HATS, false),
            nothing(vec![ToggleWinterHats(false)])
        );
        assert_eq!(click(ID_SMOOTHNESS + 1, true), nothing(vec![SetFps(120)]));
        assert_eq!(click(ID_SMOOTHNESS + 1, true), nothing(vec![]), "again");
        assert_eq!(click(9999, true), nothing(vec![]));
        assert!(!data.winter_hats && data.fps == 120);
        data.resting = Some("until 14:30".into());
        let (after, events) = act(&mut data, &mut view, |acts| acts.click(ID_REST, false));
        assert_eq!(after, After::Nothing);
        assert_eq!(events, [RunAction(cmd::BRING_BACK)]);
    }

    #[test]
    fn words_that_do_not_fit_are_refused_with_a_reason() {
        let (mut data, mut view) = (PreferencesState::default(), View::default());
        let (back, events) = act(&mut data, &mut view, |acts| acts.rename("  "));
        assert!(back && events.is_empty() && !view.message.is_empty());
        let (back, events) = act(&mut data, &mut view, |acts| acts.rename(" Bob "));
        assert!(!back && view.message.is_empty());
        assert_eq!(events, [PreferencesEvent::RenamePet(1, "Bob".into())]);
        let ((), events) = act(&mut data, &mut view, |acts| {
            acts.set_own_spacing("30,5", "x")
        });
        assert!(events.is_empty() && !view.message.is_empty());
        let ((), events) = act(&mut data, &mut view, |acts| {
            acts.set_own_spacing("30,5", "144")
        });
        assert_eq!(events, [PreferencesEvent::SetSpacing(30.5, 144.0)]);
        let (other, events) = act(&mut data, &mut view, |acts| acts.set_scale_step(45));
        assert!(other);
        assert_eq!(events, [PreferencesEvent::SetScale(3.0)]);
        assert!(!act(&mut data, &mut view, |acts| acts.set_scale_step(99)).0);
    }
}
