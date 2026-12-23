//! What the context menu contains, apart from how Windows shows it.
use crate::language::text;

/// Command numbers of the menus. The settings window and the native host pass
/// the same numbers to the application, so they stay as they are.
pub mod command {
    use crate::activities::ActivityId;
    use std::ops::RangeInclusive;

    pub const WALK: u16 = 1;
    pub const SIT: u16 = 2;
    pub const SLEEP: u16 = 3;
    pub const CLIMB: u16 = 4;
    pub const CHASE: u16 = 5;
    pub const ADD_PET: u16 = 20;
    pub const REMOVE_PET: u16 = 30;
    pub const EXIT: u16 = 31;
    pub const RESUME: u16 = 40;
    pub const TOGGLE_FRIENDS: u16 = 45;
    pub const SETTINGS: u16 = 49;
    pub const CHECK_UPDATES: u16 = 60;
    pub const UPDATE_RESULT: u16 = 63;
    pub const JUMP: u16 = 70;
    pub const PET: u16 = 71;
    pub const DANCE: u16 = 72;
    pub const WAVE: u16 = 73;
    pub const LAPTOP: u16 = 74;
    pub const STRETCH: u16 = 75;
    pub const LOOK_AROUND: u16 = 76;
    pub const PLAY_ANY: u16 = 90;
    pub const PLAY_GREETING: u16 = 91;
    pub const PLAY_HIGH_FIVE: u16 = 92;
    pub const PLAY_DANCE: u16 = 93;
    pub const PLAY_LAPTOP: u16 = 94;
    pub const PLAY_COMFORT: u16 = 95;
    pub const PLAY_TAG: u16 = 96;
    pub const PLAY_TOWER: u16 = 97;
    pub const PLAY_LEAPFROG: u16 = 98;
    pub const PLAY_FIGHT: u16 = 99;
    pub const SCENES: RangeInclusive<u16> = 100..=177;
    pub const FIRST_COLOR: u16 = 180;
    pub const LAST_COLOR: u16 = 187;
    pub const CHOOSE_COLOR: u16 = 188;
    pub const DISTINCT_COLORS: u16 = 189;

    // In no menu any more, but the application still obeys them.
    pub const TOGGLE_HIDE_FULLSCREEN: u16 = 41;
    pub const TOGGLE_AUTOSTART: u16 = 42;
    pub const TOGGLE_BUBBLES: u16 = 43;
    pub const TOGGLE_ACTIVITIES: u16 = 46;
    pub const TOGGLE_REACTIONS: u16 = 47;
    pub const TOGGLE_DESKTOP: u16 = 48;
    pub const SCALE_SMALL: u16 = 50;
    pub const SCALE_NORMAL: u16 = 51;
    pub const SCALE_LARGE: u16 = 52;
    pub const TOGGLE_AUTO_UPDATES: u16 = 61;
    pub const TOGGLE_AUTO_INSTALL: u16 = 62;
    pub const FPS_30: u16 = 80;
    pub const FPS_60: u16 = 81;
    pub const FPS_120: u16 = 82;
    pub const FPS_144: u16 = 83;
    pub const FPS_240: u16 = 84;
    pub const SPACING_CLOSE: u16 = 85;
    pub const SPACING_NORMAL: u16 = 86;
    pub const SPACING_WIDE: u16 = 87;

    pub fn scene(id: ActivityId) -> u16 {
        SCENES.start() + id.0 as u16
    }

    pub fn scene_of(command: u16) -> Option<ActivityId> {
        SCENES
            .contains(&command)
            .then(|| ActivityId::new((command - SCENES.start()) as usize))
            .flatten()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MenuState {
    pub selected_action: u16,
    pub paused: bool,
    pub hide_fullscreen: bool,
    pub autostart: bool,
    pub auto_updates: bool,
    pub auto_install_updates: bool,
    pub chase: bool,
    pub scale: f64,
    pub target_fps: u32,
    pub show_bubbles: bool,
    pub social_enabled: bool,
    pub auto_activities: bool,
    pub auto_reactions: bool,
    pub desktop_perches: bool,
    pub personal_space_min: f64,
    pub personal_space_max: f64,
    pub body_color: u32,
    pub satisfaction: u8,
}
impl Default for MenuState {
    fn default() -> Self {
        Self {
            selected_action: 1,
            paused: false,
            hide_fullscreen: false,
            autostart: false,
            auto_updates: true,
            auto_install_updates: false,
            chase: false,
            scale: 1.0,
            target_fps: crate::timing::DEFAULT_FPS,
            show_bubbles: true,
            social_enabled: true,
            auto_activities: true,
            auto_reactions: true,
            desktop_perches: true,
            personal_space_min: 24.0,
            personal_space_max: 96.0,
            body_color: crate::palette::DEFAULT_BODY_COLOR,
            satisfaction: 75,
        }
    }
}

/// How an item shows that it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    Check,
    /// One of a group of which only one can be on.
    Radio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Command {
        id: u16,
        label: String,
        mark: Mark,
    },
    /// A line to read, not to choose.
    Info(String),
    Submenu {
        label: String,
        items: Vec<Item>,
    },
    Separator,
}

fn item(id: u16, label: &str) -> Item {
    marked(id, label, Mark::None)
}

fn marked(id: u16, label: &str, mark: Mark) -> Item {
    Item::Command {
        id,
        label: label.into(),
        mark,
    }
}

fn check(on: bool) -> Mark {
    if on {
        Mark::Check
    } else {
        Mark::None
    }
}

fn submenu(label: &str, items: Vec<Item>) -> Item {
    Item::Submenu {
        label: label.into(),
        items,
    }
}

/// The context menu of a pet, from top to bottom.
pub fn items(s: &MenuState) -> Vec<Item> {
    let mut root = Vec::new();
    if s.paused {
        root.push(item(command::RESUME, text("Resume", "Продолжить")));
        root.push(Item::Separator);
    }
    root.push(submenu(text("Activities", "Заняться"), activities(s)));
    root.push(Item::Info(crate::localized_format!(
        "Mood: {} · {}%",
        "Настроение: {} · {}%",
        if s.satisfaction >= 70 {
            text("happy", "доволен")
        } else if s.satisfaction >= 35 {
            text("calm", "спокоен")
        } else {
            text("angry", "сердится")
        },
        s.satisfaction.min(100)
    )));
    root.push(Item::Separator);
    root.push(submenu(text("Behavior", "Поведение"), behavior(s)));
    root.push(submenu(text("Friends", "Друзья"), friends(s)));
    root.push(item(
        command::SETTINGS,
        text("Open settings…", "Открыть настройки…"),
    ));
    root.push(Item::Separator);
    root.push(item(command::EXIT, text("Exit", "Выход")));
    root
}

fn activities(s: &MenuState) -> Vec<Item> {
    let mut items = vec![
        item(command::JUMP, text("Jump", "Прыгнуть")),
        item(command::PET, text("Pet", "Погладить")),
        item(command::DANCE, text("Dance", "Потанцевать")),
        item(command::WAVE, text("Wave", "Помахать")),
    ];
    for (id, label) in [
        (
            command::LAPTOP,
            text("Type on laptop", "Печатать на ноутбуке"),
        ),
        (command::STRETCH, text("Stretch", "Потянуться")),
        (command::LOOK_AROUND, text("Look around", "Осмотреться")),
    ] {
        items.push(marked(id, label, check(s.selected_action == id)));
    }
    // Groups in the order of their first scene.
    let mut groups: Vec<(_, Vec<Item>)> = Vec::new();
    let mut count = 0;
    for scene in crate::activities::visible() {
        count += 1;
        let id = command::scene(scene.id);
        let entry = marked(id, scene.title(), check(s.selected_action == id));
        match groups.iter_mut().find(|(group, _)| *group == scene.group) {
            Some((_, scenes)) => scenes.push(entry),
            None => groups.push((scene.group, vec![entry])),
        }
    }
    items.push(submenu(
        &crate::localized_format!("All activities ({})", "Все занятия ({})", count),
        groups
            .into_iter()
            .map(|(group, scenes)| submenu(group.label(), scenes))
            .collect(),
    ));
    items
}

fn behavior(s: &MenuState) -> Vec<Item> {
    let mut items: Vec<_> = [
        (command::WALK, text("Walk", "Гулять")),
        (command::SIT, text("Sit", "Сидеть")),
        (command::SLEEP, text("Sleep", "Спать")),
        (command::CLIMB, text("Climb", "Карабкаться")),
    ]
    .into_iter()
    .map(|(id, label)| {
        let mark = if s.selected_action == id {
            Mark::Radio
        } else {
            Mark::None
        };
        marked(id, label, mark)
    })
    .collect();
    items.push(marked(
        command::CHASE,
        text("Chase cursor", "Бегать за курсором"),
        check(s.chase),
    ));
    items
}

fn friends(s: &MenuState) -> Vec<Item> {
    let together = vec![
        item(command::PLAY_ANY, text("Choose together", "Выбрать вместе")),
        item(command::PLAY_GREETING, text("Say hello", "Поздороваться")),
        item(command::PLAY_HIGH_FIVE, text("High five", "Дать пять")),
        item(
            command::PLAY_DANCE,
            text("Dance together", "Потанцевать вместе"),
        ),
        item(
            command::PLAY_LAPTOP,
            text("Share a laptop", "Посидеть за ноутбуком"),
        ),
        item(
            command::PLAY_COMFORT,
            text("Cheer up a friend", "Подбодрить друга"),
        ),
        item(command::PLAY_TAG, text("Play tag", "Поиграть в догонялки")),
        item(
            command::PLAY_TOWER,
            text("Build a tower together", "Построить башню всем вместе"),
        ),
        item(
            command::PLAY_LEAPFROG,
            text("Play leapfrog", "Поиграть в чехарду"),
        ),
        item(
            command::PLAY_FIGHT,
            text("Start a play fight", "Устроить дружескую потасовку"),
        ),
    ];
    vec![
        item(command::ADD_PET, text("Invite Claude", "Позвать Claude")),
        submenu(text("With a friend", "Вместе с другом"), together),
        marked(
            command::TOGGLE_FRIENDS,
            text("Interact with friends", "Взаимодействовать с друзьями"),
            check(s.social_enabled),
        ),
        item(
            command::REMOVE_PET,
            text("Remove this pet", "Убрать этого питомца"),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{self, Language};

    /// The menu as an indented list: number, mark, label. Scenes only by count.
    fn outline(items: &[Item], depth: usize, out: &mut Vec<String>) {
        let indent = "  ".repeat(depth);
        for item in items {
            match item {
                Item::Command { id, label, mark } if !command::SCENES.contains(id) => {
                    let mark = match mark {
                        Mark::None => "",
                        Mark::Check => " [x]",
                        Mark::Radio => " (o)",
                    };
                    out.push(format!("{indent}{id}{mark} {label}"));
                }
                Item::Command { .. } => {}
                Item::Info(label) => out.push(format!("{indent}- {label}")),
                Item::Submenu { label, items } => {
                    out.push(format!("{indent}{label} >"));
                    outline(items, depth + 1, out);
                }
                Item::Separator => out.push(format!("{indent}---")),
            }
        }
    }

    #[test]
    fn menu_keeps_its_order_words_and_marks() {
        let mut lines = Vec::new();
        outline(
            &items(&MenuState {
                selected_action: command::SIT,
                chase: true,
                paused: true,
                satisfaction: 40,
                ..MenuState::default()
            }),
            0,
            &mut lines,
        );
        assert_eq!(
            lines.join("\n"),
            "\
40 Resume
---
Activities >
  70 Jump
  71 Pet
  72 Dance
  73 Wave
  74 Type on laptop
  75 Stretch
  76 Look around
  All activities (41) >
    Work and coding >
    Food >
    Mood >
    Adventures >
    Sports >
    Reflections >
    Workshop >
    Funny mishaps >
    Nature >
    Celebrations >
- Mood: calm · 40%
---
Behavior >
  1 Walk
  2 (o) Sit
  3 Sleep
  4 Climb
  5 [x] Chase cursor
Friends >
  20 Invite Claude
  With a friend >
    90 Choose together
    91 Say hello
    92 High five
    93 Dance together
    94 Share a laptop
    95 Cheer up a friend
    96 Play tag
    97 Build a tower together
    98 Play leapfrog
    99 Start a play fight
  45 [x] Interact with friends
  30 Remove this pet
49 Open settings…
---
31 Exit"
        );
    }

    fn scenes(items: &[Item], out: &mut Vec<(u16, String, Mark)>) {
        for item in items {
            match item {
                Item::Command { id, label, mark } if command::SCENES.contains(id) => {
                    out.push((*id, label.clone(), *mark));
                }
                Item::Submenu { items, .. } => scenes(items, out),
                _ => {}
            }
        }
    }

    #[test]
    fn every_visible_scene_is_in_the_menu_once_and_only_the_playing_one_is_marked() {
        for language in [Language::English, Language::Russian] {
            language::set(language);
            let playing = crate::activities::visible().nth(5).unwrap();
            let mut found = Vec::new();
            scenes(
                &items(&MenuState {
                    selected_action: command::scene(playing.id),
                    ..MenuState::default()
                }),
                &mut found,
            );
            found.sort_by_key(|(id, ..)| *id);
            let mut expected: Vec<_> = crate::activities::visible()
                .map(|scene| {
                    (
                        command::scene(scene.id),
                        scene.title().to_owned(),
                        check(scene.id == playing.id),
                    )
                })
                .collect();
            expected.sort_by_key(|(id, ..)| *id);
            assert_eq!(found, expected);
        }
        language::set(Language::English);
    }

    #[test]
    fn scene_commands_and_scenes_convert_both_ways() {
        for scene in &crate::activities::CATALOG {
            assert_eq!(command::scene_of(command::scene(scene.id)), Some(scene.id));
        }
        for other in [0, command::PLAY_FIGHT, 178, command::FIRST_COLOR, u16::MAX] {
            assert_eq!(command::scene_of(other), None);
        }
        assert_eq!(
            crate::activities::CATALOG.len(),
            command::SCENES.count(),
            "a new scene needs a number of its own"
        );
        for (id, ..) in crate::palette::PRESETS {
            assert!((command::FIRST_COLOR..=command::LAST_COLOR).contains(id));
        }
    }
}
