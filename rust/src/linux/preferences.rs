//! There is no settings window on Linux yet: the file with the settings opens
//! in the program that the user has chosen for such files.
use crate::language::text;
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
        let file = crate::settings::config_path();
        let opened = std::process::Command::new("xdg-open")
            .arg(&file)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        match opened {
            Ok(mut child) => {
                // Nobody waits for it, but it must not stay behind either.
                std::thread::spawn(move || child.wait());
            }
            Err(_) => {
                let place = crate::localized_format!(
                    "The settings are in this file. They count after the next start.\n{}",
                    "Настройки лежат в этом файле. Они подействуют после перезапуска.\n{}",
                    file.display()
                );
                super::platform::message("Claude Mascot", &place, false);
            }
        }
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
