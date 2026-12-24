//! What the window shows and what it asks the application to do.
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesState {
    pub selected_pet_id: u64,
    pub pet_ids: Vec<u64>,
    pub pet_names: Vec<String>,
    /// RGB in the low 24 bits, matching the application's color setting.
    pub pet_colors: Vec<u32>,
    pub company_names: Vec<String>,
    pub fps: u32,
    pub scale: f64,
    pub intensity: u8,
    pub quiet_mode: bool,
    pub frequencies: Frequencies,
    pub min_gap: f64,
    pub max_gap: f64,
    pub show_bubbles: bool,
    pub auto_reactions: bool,
    pub auto_activities: bool,
    pub social_enabled: bool,
    pub desktop_perches: bool,
    pub ui_perches: bool,
    pub avoid_typing: bool,
    pub winter_hats: bool,
    /// While the pets rest: "until 14:30".
    pub resting: Option<String>,
    pub hide_fullscreen: bool,
    pub autostart: bool,
    pub auto_updates: bool,
    pub auto_install_updates: bool,
    pub update: UpdateStatus,
}
impl Default for PreferencesState {
    fn default() -> Self {
        Self {
            selected_pet_id: 1,
            pet_ids: vec![1],
            pet_names: vec![crate::language::text("Claude #1", "Клод №1").into()],
            pet_colors: vec![crate::palette::DEFAULT_BODY_COLOR],
            company_names: Vec::new(),
            fps: 60,
            scale: 1.0,
            intensity: 50,
            quiet_mode: false,
            frequencies: Frequencies::default(),
            min_gap: 24.0,
            max_gap: 96.0,
            show_bubbles: true,
            auto_reactions: true,
            auto_activities: true,
            social_enabled: true,
            desktop_perches: true,
            ui_perches: false,
            avoid_typing: true,
            winter_hats: true,
            resting: None,
            hide_fullscreen: true,
            autostart: false,
            auto_updates: true,
            auto_install_updates: false,
            update: UpdateStatus::Unknown,
        }
    }
}
impl PreferencesState {
    /// Which card is selected.
    pub(super) fn selected(&self) -> usize {
        self.pet_ids
            .iter()
            .position(|&id| id == self.selected_pet_id)
            .unwrap_or(0)
    }
    pub(super) fn selected_name(&self) -> &str {
        self.pet_names
            .get(self.selected())
            .map_or("Claude", String::as_str)
    }
    pub(super) fn selected_color(&self) -> u32 {
        self.pet_colors
            .get(self.selected())
            .map_or(crate::palette::DEFAULT_BODY_COLOR, |c| c & 0xFF_FFFF)
    }

    /// What the row of the character page shows, from 0 (never) to 100.
    pub(super) fn habit(&self, habit: Habit) -> u8 {
        let only_if = |on: bool, value: u8| if on { value.min(100) } else { 0 };
        let f = self.frequencies;
        match habit {
            Habit::Walks => f.wandering.min(100),
            Habit::Games => only_if(self.social_enabled, f.social),
            Habit::Climbing => f.exploration.min(100),
            Habit::Mouse => f.cursor.min(100),
            Habit::Speech => only_if(self.show_bubbles, f.speech),
            Habit::Scenes => only_if(self.auto_activities, self.intensity),
        }
    }

    /// Change one habit here and say which settings follow from it.
    pub(super) fn set_habit(&mut self, habit: Habit, value: u8) -> Vec<PreferencesEvent> {
        use PreferencesEvent::*;
        let on = value > 0;
        let mut events = Vec::new();
        let mut switch = |field: &mut bool, event: fn(bool) -> PreferencesEvent| {
            if *field != on {
                *field = on;
                events.push(event(on));
            }
        };
        let before = self.frequencies;
        match habit {
            Habit::Walks => self.frequencies.wandering = value,
            Habit::Climbing => self.frequencies.exploration = value,
            Habit::Mouse => self.frequencies.cursor = value,
            Habit::Games => {
                switch(&mut self.social_enabled, ToggleSocial);
                self.frequencies.social = value;
            }
            Habit::Speech => {
                switch(&mut self.show_bubbles, ToggleBubbles);
                self.frequencies.speech = value;
            }
            Habit::Scenes => {
                switch(&mut self.auto_activities, ToggleActivities);
                if self.intensity != value {
                    self.intensity = value;
                    events.push(SetIntensity(value));
                }
            }
        }
        if self.frequencies != before {
            events.push(SetFrequencies(self.frequencies));
        }
        events
    }

    /// The card of the character page whose values these are, if any.
    pub(super) fn character(&self) -> Option<usize> {
        if self.quiet_mode {
            return Some(0);
        }
        (1..CHARACTERS.len()).find(|&card| {
            HABITS
                .iter()
                .all(|&habit| self.habit(habit) == CHARACTERS[card])
        })
    }
}

/// What pets do of their own accord, in the order of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Habit {
    Walks,
    Games,
    Climbing,
    Mouse,
    Speech,
    Scenes,
}
pub(super) const HABITS: [Habit; 6] = [
    Habit::Walks,
    Habit::Games,
    Habit::Climbing,
    Habit::Mouse,
    Habit::Speech,
    Habit::Scenes,
];
/// The value a card gives to every habit. The first card is the quiet mode,
/// which leaves the values as they are.
pub(super) const CHARACTERS: [u8; 4] = [0, 25, 50, 100];

/// How far the search for a new version has come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Unknown,
    Checking,
    /// Nothing newer, looked at this local time.
    Latest {
        hour: u32,
        minute: u32,
    },
    Available(String),
    Downloading(String),
    /// Will be installed as soon as this window is closed.
    Ready(String),
    Failed(String),
}
impl UpdateStatus {
    pub(super) fn note(&self) -> String {
        use crate::language::text;
        match self {
            Self::Unknown => text("Not checked yet", "Ещё не проверялась").into(),
            Self::Checking => text("Checking…", "Проверяю…").into(),
            Self::Latest { hour, minute } => crate::localized_format!(
                "The latest one. Checked at {}:{:02}",
                "Последняя. Проверено в {}:{:02}",
                hour,
                minute
            ),
            Self::Available(version) => {
                crate::localized_format!("Version {version} is out", "Вышла версия {version}")
            }
            Self::Downloading(version) => {
                crate::localized_format!("Downloading {version}…", "Скачиваю {version}…")
            }
            Self::Ready(version) => crate::localized_format!(
                "{version} is here. Close this window, and the pets restart with it",
                "{version} уже здесь. Закрой это окно, и питомцы перезапустятся с ней"
            ),
            Self::Failed(reason) => {
                crate::localized_format!("It did not work: {reason}", "Не получилось: {reason}")
            }
        }
    }
    pub(super) fn button(&self) -> String {
        use crate::language::text;
        match self {
            Self::Unknown | Self::Checking => text("Check now", "Проверить").into(),
            Self::Latest { .. } => text("Check again", "Проверить ещё раз").into(),
            Self::Available(version) | Self::Downloading(version) | Self::Ready(version) => {
                crate::localized_format!("Update to {version}", "Обновить до {version}")
            }
            Self::Failed(_) => text("Try again", "Попробовать ещё раз").into(),
        }
    }
    pub(super) fn busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Downloading(_) | Self::Ready(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreferencesEvent {
    SetLanguage(crate::language::Language),
    SelectPet(u64),
    SetFps(u32),
    SetScale(f64),
    SetIntensity(u8),
    SetFrequencies(Frequencies),
    RenamePet(u64, String),
    SaveCompany(String),
    LoadCompany(usize),
    DeleteCompany(usize),
    AddPet,
    RemovePet,
    /// Bring the selected pet to a place where it can be seen.
    ReturnPet,
    ReturnAll,
    SetSpacing(f64, f64),
    ToggleBubbles(bool),
    ToggleReactions(bool),
    ToggleActivities(bool),
    ToggleSocial(bool),
    ToggleDesktop(bool),
    ToggleUiPerches(bool),
    ToggleAvoidTyping(bool),
    ToggleWinterHats(bool),
    ToggleQuietMode(bool),
    ToggleHideFullscreen(bool),
    ToggleAutostart(bool),
    ToggleAutoUpdates(bool),
    ToggleAutoInstall(bool),
    ChooseColor,
    /// A command of the menu, for the selected pet.
    RunAction(u16),
    /// The same for a pet of the application's choice.
    RunForAnyone(u16),
}
