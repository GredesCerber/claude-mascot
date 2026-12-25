//! What the menus of a pet and of the tray icon contain, apart from how Windows
//! shows them.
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
    pub const REST_HALF_HOUR: u16 = 32;
    pub const REST_HOUR: u16 = 33;
    pub const REST_TOMORROW: u16 = 34;
    pub const REST_OPEN_END: u16 = 35;
    pub const NAME_AND_COLOR: u16 = 36;
    pub const RETURN_ALL: u16 = 37;
    /// Ends "do not disturb".
    pub const BRING_BACK: u16 = 40;
    pub const SETTINGS: u16 = 49;
    pub const CHECK_UPDATES: u16 = 60;
    pub const ICON: u16 = 68;
    pub const WINDOW: u16 = 69;
    pub const JUMP: u16 = 70;
    pub const PET: u16 = 71;
    pub const DANCE: u16 = 72;
    pub const WAVE: u16 = 73;
    pub const LAPTOP: u16 = 74;
    pub const STRETCH: u16 = 75;
    pub const LOOK_AROUND: u16 = 76;
    pub const ANY_SCENE: u16 = 77;
    /// Not a game: one pet is enough, and friends join in.
    pub const FIREWORKS: u16 = 78;
    pub const PLAY_PRESENT: u16 = 79;
    pub const PLAY_TRAIN: u16 = 88;
    pub const PLAY_SNOWBALLS: u16 = 89;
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
    pub const TOGGLE_FRIENDS: u16 = 45;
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

    /// Whether the command asks a pet to do something the user wants to see.
    /// Pets that rest come back for it.
    pub fn needs_pets(command: u16) -> bool {
        matches!(
            command,
            WALK..=CHASE
                | ADD_PET
                | RETURN_ALL
                | ICON..=PLAY_PRESENT
                | PLAY_TRAIN..=PLAY_FIGHT
        ) || scene_of(command).is_some()
    }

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

/// The pet whose menu it is, and the company it lives in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuState {
    pub name: String,
    /// 0 to 100.
    pub satisfaction: u8,
    pub body_color: u32,
    pub chase: bool,
    /// How many pets there are.
    pub pets: usize,
    /// While the pets rest: "until 14:30".
    pub resting: Option<String>,
}
impl Default for MenuState {
    fn default() -> Self {
        Self {
            name: text("Claude", "Клод").into(),
            satisfaction: 75,
            body_color: crate::palette::DEFAULT_BODY_COLOR,
            chase: false,
            pets: 1,
            resting: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Command {
        id: u16,
        label: String,
        /// Shown as a check mark.
        on: bool,
        enabled: bool,
    },
    /// Whose menu it is. To read, not to choose.
    Header {
        title: String,
        note: String,
    },
    /// A quiet line that explains what follows.
    Remark(String),
    Submenu {
        label: String,
        items: Vec<Item>,
    },
    Separator,
}

fn item(id: u16, label: &str) -> Item {
    Item::Command {
        id,
        label: label.into(),
        on: false,
        enabled: true,
    }
}

fn submenu(label: &str, items: Vec<Item>) -> Item {
    Item::Submenu {
        label: label.into(),
        items,
    }
}

/// The menu of a pet, from top to bottom.
pub fn pet_items(s: &MenuState) -> Vec<Item> {
    let mood = if s.satisfaction >= 70 {
        text("Happy", "Доволен")
    } else if s.satisfaction >= 35 {
        text("Calm", "Спокоен")
    } else {
        text("Angry", "Сердится")
    };
    vec![
        Item::Header {
            title: s.name.clone(),
            note: mood.into(),
        },
        Item::Separator,
        item(command::PET, text("Pet", "Погладить")),
        item(command::ANY_SCENE, text("Show a scene", "Показать сценку")),
        submenu(text("What to do", "Чем заняться"), actions(s)),
        submenu(text("Play together", "Поиграть вместе"), games()),
        Item::Separator,
        do_not_disturb(),
        item(
            command::NAME_AND_COLOR,
            text("Name and color…", "Имя и цвет…"),
        ),
        call_another(s),
        Item::Command {
            id: command::REMOVE_PET,
            label: text("Remove this pet", "Убрать этого питомца").into(),
            on: false,
            // Without its last pet the program would be gone too.
            enabled: s.pets > 1,
        },
        Item::Separator,
        settings(),
        quit(),
    ]
}

/// The menu of the tray icon: what concerns all pets.
pub fn tray_items(s: &MenuState) -> Vec<Item> {
    let note = match &s.resting {
        Some(end) => crate::localized_format!("Hidden {end}", "Спрятались {end}"),
        None if crate::language::russian() => {
            let pets = if s.pets == 1 {
                "питомец"
            } else if s.pets < 5 {
                "питомца"
            } else {
                "питомцев"
            };
            format!("На столе {} {pets}", s.pets)
        }
        None if s.pets == 1 => "1 pet on the desktop".into(),
        None => format!("{} pets on the desktop", s.pets),
    };
    let mut items = vec![
        Item::Header {
            title: "Claude Mascot".into(),
            note,
        },
        Item::Separator,
    ];
    if s.resting.is_some() {
        items.push(item(
            command::BRING_BACK,
            text("Bring the pets back", "Вернуть питомцев"),
        ));
        items.push(do_not_disturb());
    } else {
        items.extend([
            do_not_disturb(),
            item(
                command::RETURN_ALL,
                text("Bring everyone back on screen", "Вернуть всех на экран"),
            ),
            item(
                command::PLAY_TOWER,
                text("Build a tower", "Построить башню"),
            ),
            call_another(s),
        ]);
    }
    items.extend([Item::Separator, settings(), quit()]);
    items
}

fn do_not_disturb() -> Item {
    submenu(text("Do not disturb", "Не мешать"), rest_items())
}

/// For how long.
pub fn rest_items() -> Vec<Item> {
    vec![
        Item::Remark(text("All pets will hide", "Все питомцы спрячутся").into()),
        item(command::REST_HALF_HOUR, text("30 minutes", "30 минут")),
        item(command::REST_HOUR, text("1 hour", "1 час")),
        item(command::REST_TOMORROW, text("Until tomorrow", "До завтра")),
        item(
            command::REST_OPEN_END,
            text("Until I bring them back", "Пока не верну сам"),
        ),
    ]
}

fn call_another(s: &MenuState) -> Item {
    Item::Command {
        id: command::ADD_PET,
        label: text("Call another pet", "Позвать ещё питомца").into(),
        on: false,
        enabled: s.pets < crate::company::MOST_PETS,
    }
}

fn settings() -> Item {
    item(command::SETTINGS, text("Settings…", "Настройки…"))
}

fn quit() -> Item {
    item(command::EXIT, text("Quit", "Выйти из программы"))
}

/// What one pet can be asked to do, in the words of the menu and the window.
pub fn action_names() -> [(u16, &'static str); 14] {
    [
        (command::DANCE, text("Dance", "Потанцевать")),
        (command::WAVE, text("Wave", "Помахать")),
        (command::JUMP, text("Jump", "Прыгнуть")),
        (command::WALK, text("Walk", "Погулять")),
        (command::SIT, text("Sit", "Сесть")),
        (command::SLEEP, text("Sleep", "Поспать")),
        (command::CLIMB, text("Climb a window", "Залезть на окно")),
        (
            command::ICON,
            text("Rummage on the desktop", "Пошарить на рабочем столе"),
        ),
        (
            command::WINDOW,
            text("Play with a window", "Поиграть с окном"),
        ),
        (command::CHASE, text("Chase the mouse", "Бегать за мышкой")),
        (command::LAPTOP, text("Use the laptop", "Сесть за ноутбук")),
        (command::STRETCH, text("Stretch", "Потянуться")),
        (command::LOOK_AROUND, text("Look around", "Осмотреться")),
        (command::FIREWORKS, text("Fireworks", "Устроить салют")),
    ]
}

/// What pets can be asked to do together.
pub fn game_names() -> [(u16, &'static str); 12] {
    [
        (
            command::PLAY_TOWER,
            text("Build a tower", "Построить башню"),
        ),
        (command::PLAY_TRAIN, text("Train", "Паровозик")),
        (command::PLAY_HIGH_FIVE, text("High five", "Дать пять")),
        (command::PLAY_TAG, text("Tag", "Догонялки")),
        (command::PLAY_LEAPFROG, text("Leapfrog", "Чехарда")),
        (command::PLAY_DANCE, text("Dance together", "Общий танец")),
        (
            command::PLAY_LAPTOP,
            text("Share a laptop", "Один ноутбук на двоих"),
        ),
        (
            command::PLAY_COMFORT,
            text("Cheer up a friend", "Утешить друга"),
        ),
        (command::PLAY_FIGHT, text("Play fight", "Повозиться")),
        (command::PLAY_SNOWBALLS, text("Snowballs", "Снежки")),
        (
            command::PLAY_PRESENT,
            text("Give a present", "Подарить подарок"),
        ),
        (command::PLAY_GREETING, text("Say hello", "Поздороваться")),
    ]
}

fn actions(s: &MenuState) -> Vec<Item> {
    let mut items: Vec<_> = action_names()
        .into_iter()
        .map(|(id, label)| Item::Command {
            id,
            label: label.into(),
            on: id == command::CHASE && s.chase,
            enabled: true,
        })
        .collect();
    // Groups in the order of their first scene.
    let mut groups: Vec<(_, Vec<Item>)> = Vec::new();
    for scene in crate::activities::visible() {
        let entry = item(command::scene(scene.id), scene.title());
        match groups.iter_mut().find(|(group, _)| *group == scene.group) {
            Some((_, scenes)) => scenes.push(entry),
            None => groups.push((scene.group, vec![entry])),
        }
    }
    items.push(Item::Separator);
    items.push(submenu(
        text("All scenes", "Все сценки"),
        groups
            .into_iter()
            .map(|(group, scenes)| submenu(group.label(), scenes))
            .collect(),
    ));
    items
}

fn games() -> Vec<Item> {
    let mut items: Vec<_> = game_names()
        .into_iter()
        .map(|(id, label)| item(id, label))
        .collect();
    items.push(Item::Separator);
    items.push(item(
        command::PLAY_ANY,
        text("Let them choose", "Пусть выберут сами"),
    ));
    items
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
                Item::Command {
                    id,
                    label,
                    on,
                    enabled,
                } if !command::SCENES.contains(id) => {
                    let mark = if *on { " [x]" } else { "" };
                    let gray = if *enabled { "" } else { " (gray)" };
                    out.push(format!("{indent}{id}{mark} {label}{gray}"));
                }
                Item::Command { .. } => {}
                Item::Header { title, note } => out.push(format!("{indent}{title}: {note}")),
                Item::Remark(text) => out.push(format!("{indent}({text})")),
                Item::Submenu { label, items } => {
                    out.push(format!("{indent}{label} >"));
                    outline(items, depth + 1, out);
                }
                Item::Separator => out.push(format!("{indent}---")),
            }
        }
    }

    fn text_of(items: &[Item]) -> String {
        let mut lines = Vec::new();
        outline(items, 0, &mut lines);
        lines.join("\n")
    }

    #[test]
    fn pet_menu_keeps_its_order_words_and_marks() {
        let menu = text_of(&pet_items(&MenuState {
            name: "Ginger".into(),
            chase: true,
            satisfaction: 40,
            ..MenuState::default()
        }));
        assert_eq!(
            menu,
            "\
Ginger: Calm
---
71 Pet
77 Show a scene
What to do >
  72 Dance
  73 Wave
  70 Jump
  1 Walk
  2 Sit
  3 Sleep
  4 Climb a window
  68 Rummage on the desktop
  69 Play with a window
  5 [x] Chase the mouse
  74 Use the laptop
  75 Stretch
  76 Look around
  78 Fireworks
  ---
  All scenes >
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
Play together >
  97 Build a tower
  88 Train
  92 High five
  96 Tag
  98 Leapfrog
  93 Dance together
  94 Share a laptop
  95 Cheer up a friend
  99 Play fight
  89 Snowballs
  79 Give a present
  91 Say hello
  ---
  90 Let them choose
---
Do not disturb >
  (All pets will hide)
  32 30 minutes
  33 1 hour
  34 Until tomorrow
  35 Until I bring them back
36 Name and color…
20 Call another pet
30 Remove this pet (gray)
---
49 Settings…
31 Quit"
        );
    }

    #[test]
    fn tray_menu_is_about_everyone_and_offers_the_way_back_first() {
        let company = MenuState {
            pets: 4,
            ..MenuState::default()
        };
        let rests = "\
Do not disturb >
  (All pets will hide)
  32 30 minutes
  33 1 hour
  34 Until tomorrow
  35 Until I bring them back";
        assert_eq!(
            text_of(&tray_items(&company)),
            format!(
                "\
Claude Mascot: 4 pets on the desktop
---
{rests}
37 Bring everyone back on screen
97 Build a tower
20 Call another pet
---
49 Settings…
31 Quit"
            )
        );
        assert_eq!(
            text_of(&tray_items(&MenuState {
                resting: Some("until 14:30".into()),
                ..company
            })),
            format!(
                "\
Claude Mascot: Hidden until 14:30
---
40 Bring the pets back
{rests}
---
49 Settings…
31 Quit"
            )
        );
    }

    #[test]
    fn company_is_counted_in_both_languages_and_its_limits_are_gray() {
        let of = |pets| MenuState {
            pets,
            ..MenuState::default()
        };
        let note = |pets| match &tray_items(&of(pets))[0] {
            Item::Header { note, .. } => note.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(note(1), "1 pet on the desktop");
        assert_eq!(note(8), "8 pets on the desktop");
        language::set(Language::Russian);
        assert_eq!(note(1), "На столе 1 питомец");
        assert_eq!(note(4), "На столе 4 питомца");
        assert_eq!(note(5), "На столе 5 питомцев");
        language::set(Language::English);
        let enabled = |pets, wanted| {
            pet_items(&of(pets)).iter().any(
                |item| matches!(item, Item::Command { id, enabled: true, .. } if *id == wanted),
            )
        };
        assert!(!enabled(1, command::REMOVE_PET) && enabled(1, command::ADD_PET));
        assert!(enabled(8, command::REMOVE_PET) && !enabled(8, command::ADD_PET));
    }

    fn commands(items: &[Item], out: &mut Vec<(u16, String)>) {
        for item in items {
            match item {
                Item::Command { id, label, .. } => out.push((*id, label.clone())),
                Item::Submenu { items, .. } => commands(items, out),
                _ => {}
            }
        }
    }

    #[test]
    fn every_command_and_every_visible_scene_is_in_the_menu_once() {
        for language in [Language::English, Language::Russian] {
            language::set(language);
            let mut found = Vec::new();
            commands(&pet_items(&MenuState::default()), &mut found);
            found.sort();
            assert!(found.windows(2).all(|pair| pair[0].0 != pair[1].0));
            found.retain(|(id, _)| command::SCENES.contains(id));
            let mut expected: Vec<_> = crate::activities::visible()
                .map(|scene| (command::scene(scene.id), scene.title().to_owned()))
                .collect();
            expected.sort();
            assert_eq!(found, expected);
        }
        language::set(Language::English);
    }

    #[test]
    fn resting_pets_return_for_actions_but_not_for_settings() {
        use command::*;
        for id in [
            WALK, CHASE, ADD_PET, RETURN_ALL, JUMP, PET, ANY_SCENE, PLAY_ANY, PLAY_TOWER, 100,
        ] {
            assert!(needs_pets(id), "{id}");
        }
        for id in [
            REMOVE_PET,
            EXIT,
            REST_HALF_HOUR,
            REST_OPEN_END,
            NAME_AND_COLOR,
            SETTINGS,
            CHECK_UPDATES,
            FIRST_COLOR,
            CHOOSE_COLOR,
            178,
        ] {
            assert!(!needs_pets(id), "{id}");
        }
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
