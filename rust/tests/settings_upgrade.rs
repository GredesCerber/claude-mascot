//! Settings files written by the released 0.18.0 program load unchanged. The
//! only difference is the pause, which became an open-ended "do not disturb".
use claude_mascot::settings::{DoNotDisturb, Settings};
use serde_json::{json, Value};

fn upgrade(name: &str, source: &str) -> (Settings, Value, Value) {
    let path = std::env::temp_dir().join(format!("mascot-{name}-{}.json", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let settings = Settings::load(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
    settings.save(&path).unwrap();
    let saved = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let again = Settings::load(&path).unwrap();
    assert_eq!(again.dnd, settings.dnd);
    std::fs::remove_file(path).unwrap();
    (settings, serde_json::from_str(source).unwrap(), saved)
}

fn assert_kept(old: &Value, saved: &Value) {
    let (old, saved) = (old.as_object().unwrap(), saved.as_object().unwrap());
    for (key, value) in old.iter().filter(|(key, _)| *key != "paused") {
        assert_eq!(saved.get(key), Some(value), "{key}");
    }
    let new: Vec<_> = saved.keys().filter(|key| !old.contains_key(*key)).collect();
    assert_eq!(new, ["avoid_typing", "dnd", "winter_hats"]);
    assert_eq!(saved["version"], json!(1));
    assert_eq!(saved["paused"], json!(false));
}

#[test]
fn untouched_profile_gets_only_the_new_defaults() {
    let (settings, old, saved) = upgrade(
        "upgrade-default",
        include_str!("fixtures/settings-0.18.0-default.json"),
    );
    assert_kept(&old, &saved);
    assert_eq!(settings.dnd, None);
    assert!(settings.avoid_typing);
}

#[test]
fn custom_profile_keeps_every_choice_and_its_pause_becomes_do_not_disturb() {
    let (settings, old, saved) = upgrade(
        "upgrade-custom",
        include_str!("fixtures/settings-0.18.0-custom.json"),
    );
    assert_eq!(old["paused"], json!(true), "the sample was saved paused");
    assert_kept(&old, &saved);
    assert_eq!(settings.dnd, Some(DoNotDisturb::OpenEnd));
    assert_eq!(saved["dnd"], json!("open_end"));
    assert!(settings.quiet_mode && settings.ui_perches);
    assert_eq!(settings.pet_names[&5], "Мятный");
}

#[test]
fn a_deadline_survives_a_restart() {
    let (settings, _, saved) = upgrade(
        "upgrade-deadline",
        r#"{"dnd":{"until":1800000000},"avoid_typing":false}"#,
    );
    assert_eq!(settings.dnd, Some(DoNotDisturb::Until(1_800_000_000)));
    assert_eq!(saved["dnd"], json!({"until": 1_800_000_000}));
    assert!(!settings.avoid_typing);
}
