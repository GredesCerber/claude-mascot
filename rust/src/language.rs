//! The native message loop owns the UI, renderer and speech selection.
//! Keep language local to that thread so previews and tests stay independent.
use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "ru")]
    Russian,
    #[default]
    #[serde(rename = "en", other)]
    English,
}
thread_local! { static CURRENT: Cell<Language> = const { Cell::new(Language::English) }; }
pub fn set(language: Language) {
    CURRENT.set(language);
}
pub fn current() -> Language {
    CURRENT.get()
}
pub fn russian() -> bool {
    current() == Language::Russian
}
pub fn text(en: &'static str, ru: &'static str) -> &'static str {
    if russian() {
        ru
    } else {
        en
    }
}

#[macro_export]
macro_rules! localized_format {
    ($en:literal, $ru:literal $(, $($arg:tt)*)?) => {{
        if $crate::language::russian() {
            format!($ru $(, $($arg)*)?)
        } else {
            format!($en $(, $($arg)*)?)
        }
    }};
}

/// Render helper results in the current language, including older saved messages.
pub fn update_result(value: Option<&serde_json::Value>) -> String {
    let Some(result) = value else {
        return text(
            "The built-in installer has not run yet.",
            "Встроенный установщик ещё не запускался.",
        )
        .into();
    };
    if result["ok"].as_bool() == Some(true) {
        return text("Update installed", "Обновление установлено").into();
    }
    let title = text(
        "Could not install the update",
        "Не удалось установить обновление",
    );
    let Some(detail) = result["error"]
        .as_str()
        .or_else(|| result["message"].as_str())
    else {
        return title.into();
    };
    let detail = detail
        .strip_prefix("Не удалось установить обновление: ")
        .or_else(|| detail.strip_prefix("Could not install the update: "))
        .unwrap_or(detail);
    format!("{title}: {detail}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{activities::CATALOG, activity_dialogue, dialogue::ALL_EVENTS, settings::Settings};

    #[test]
    fn updater_result_uses_the_current_language_not_the_helpers() {
        let old =
            serde_json::json!({"ok":false,"message":"Не удалось установить обновление: 1603"});
        let new = serde_json::json!({"ok":false,"error":"1603"});
        assert_eq!(
            update_result(Some(&old)),
            "Could not install the update: 1603"
        );
        set(Language::Russian);
        assert_eq!(
            update_result(Some(&new)),
            "Не удалось установить обновление: 1603"
        );
        set(Language::English);
    }
    #[test]
    fn legacy_and_unknown_languages_fall_back_to_english() {
        for json in [r#"{}"#, r#"{"language":"unknown"}"#, r#"{"language":"en"}"#] {
            assert_eq!(
                serde_json::from_str::<Settings>(json).unwrap().language,
                Language::English
            );
        }
        assert_eq!(
            serde_json::to_string(&Language::Russian).unwrap(),
            r#""ru""#
        );
        assert_eq!(
            serde_json::to_string(&Language::English).unwrap(),
            r#""en""#
        );
    }

    #[test]
    fn each_language_covers_every_scene_group_and_voice_bank() {
        assert_eq!(current(), Language::English);
        for language in [Language::English, Language::Russian] {
            set(language);
            let validate = |text: &str| {
                assert!(!text.trim().is_empty());
                if language == Language::English {
                    assert!(
                        !text
                            .chars()
                            .any(|c| ('А'..='я').contains(&c) || c == 'Ё' || c == 'ё'),
                        "{text}"
                    );
                }
            };
            for scene in &CATALOG {
                validate(scene.title());
                validate(scene.caption());
                validate(scene.group.label());
                assert_eq!(
                    scene.title(),
                    if russian() {
                        scene.title_ru
                    } else {
                        scene.title_en
                    }
                );
            }
            let banks = activity_dialogue::lines();
            assert_eq!(banks.len(), CATALOG.len());
            for bank in banks
                .iter()
                .copied()
                .chain(ALL_EVENTS.iter().map(|e| e.lines()))
            {
                assert!(bank.len() >= 4);
                assert_eq!(
                    bank.iter().collect::<std::collections::HashSet<_>>().len(),
                    bank.len()
                );
                for line in bank {
                    validate(line);
                    assert!(line.chars().count() <= 40, "{line}");
                }
            }
        }
        set(Language::English);
    }
}
