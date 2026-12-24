//! There is no settings window on Linux yet, only a hint where the file is.
use crate::settings::Frequencies;

#[path = "../preferences/model.rs"]
#[allow(dead_code)]
mod model;
pub use model::{PreferencesEvent, PreferencesState, UpdateStatus};

pub struct PreferencesWindow;

impl PreferencesWindow {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }

    pub fn show(&mut self, _state: PreferencesState) {
        // Not opened for the user: the running program would write over it.
        let words = crate::localized_format!(
            "There is no settings window on Linux yet. Quit the pets, change this file and start them again:\n{}",
            "Окна настроек на Linux пока нет. Закрой питомцев, поправь этот файл и запусти их снова:\n{}",
            crate::settings::config_path().display()
        );
        super::platform::message("Claude Mascot", &words, false);
    }

    pub fn focus_name(&mut self) {}

    pub fn retranslate(&mut self) {}

    pub fn company_message(&mut self, _message: &str) {}

    pub fn poll(&mut self) -> Vec<PreferencesEvent> {
        Vec::new()
    }

    pub fn sync(&mut self, _state: PreferencesState) {}

    pub fn is_visible(&self) -> bool {
        false
    }
}
