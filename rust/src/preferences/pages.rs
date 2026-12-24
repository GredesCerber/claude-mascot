//! The words and the order of every page.
use super::*;
use crate::language::text;

/// What the program can do on this system. A page does not offer the rest.
pub(super) struct Abilities {
    pub icons: bool,
    pub buttons: bool,
    pub typing: bool,
    pub own_color: bool,
    /// How to say that it starts by itself, in English and Russian.
    pub start_with: (&'static str, &'static str),
}

/// What the window remembers besides the settings themselves.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct View {
    pub page: usize,
    /// Actions are for a pet of the application's choice.
    pub anyone: bool,
    /// The company is about to get this name.
    pub naming: Option<String>,
    /// The company that is about to be deleted.
    pub deleting: Option<usize>,
    /// The user wants to see the numbers behind the words.
    pub own_spacing: bool,
    pub own_fps: bool,
    /// What became of the last action with a company or a name.
    pub message: String,
    pub query: String,
}

pub(super) const PETS: usize = 0;
pub(super) const ACTIVITIES: usize = 1;
pub(super) const CHARACTER: usize = 2;
pub(super) const DESKTOP: usize = 3;
pub(super) const PROGRAM: usize = 4;
pub(super) const PAGE_COUNT: usize = 5;

pub(super) fn page_names() -> [&'static str; PAGE_COUNT] {
    [
        text("Pets", "Питомцы"),
        text("Activities", "Занятия"),
        text("Character", "Характер"),
        text("Desktop", "Рабочий стол"),
        text("Program", "Программа"),
    ]
}

/// The bar at the left: the sections, and "Do not disturb" at the bottom.
pub(super) fn bar(
    data: &PreferencesState,
    view: &View,
    fonts: &Fonts,
    width: i32,
    height: i32,
) -> Vec<Spec> {
    let side = fonts.px(10);
    let row = fonts.px(42);
    let control = |id, kind, text: &str, place| Spec {
        id,
        kind,
        text: text.into(),
        note: String::new(),
        place,
        on: false,
        enabled: true,
        first: true,
    };
    let mut specs = Vec::new();
    for (i, name) in page_names().iter().enumerate() {
        let y = fonts.px(14) + i as i32 * (row + fonts.px(4));
        let place = [side, y, width - 2 * side, row];
        specs.push(Spec {
            on: view.page == i,
            first: i == 0,
            ..control(ID_NAV_BASE + i as i32, Kind::Nav(i), name, place)
        });
    }
    let (name, note) = match &data.resting {
        Some(end) => (
            text("Bring them back", "Вернуть питомцев"),
            crate::localized_format!("Hidden {end}", "Спрятались {end}"),
        ),
        None => (
            text("Do not disturb", "Не мешать"),
            text("Hide them for a while", "Спрятать на время").into(),
        ),
    };
    let inner = width - 2 * side - fonts.px(28);
    let tall = fonts.height(fonts.strong, name, inner)
        + fonts.height(fonts.small, &note, inner)
        + fonts.px(24);
    // In a very low window it follows the sections instead of covering them.
    let y = (height - tall - side).max(specs.last().map_or(0, Spec::bottom) + side);
    specs.push(Spec {
        note,
        ..control(ID_REST, Kind::Rest, name, [side, y, width - 2 * side, tall])
    });
    specs
}

pub(super) fn page(data: &PreferencesState, view: &View, fonts: &Fonts, width: i32) -> Page {
    let mut w = Writer::new(fonts, width);
    match view.page {
        PETS => pets(&mut w, data, view),
        ACTIVITIES => activities_page(&mut w, data, view),
        CHARACTER => character(&mut w, data),
        DESKTOP => desktop(&mut w, data, view),
        PROGRAM => program(&mut w, data, view),
        _ => {}
    }
    w.finish()
}

fn pets(w: &mut Writer, data: &PreferencesState, view: &View) {
    w.title(
        text("Pets", "Питомцы"),
        text(
            "Click a pet to change it.",
            "Нажми на питомца, чтобы изменить его.",
        ),
    );
    let selected = data.selected();
    let mut cards: Vec<_> = (0..)
        .zip(data.pet_names.iter().zip(&data.pet_colors))
        .map(|(i, (name, color))| {
            Part::new(ID_CARD + i, Kind::Card(*color), name)
                .sized(122, 126)
                .chosen_if(i as usize == selected, i == 0)
        })
        .collect();
    if data.pet_ids.len() < crate::company::MOST_PETS {
        cards.push(
            Part::new(
                ID_ADD_PET,
                Kind::Invite,
                text("Call another", "Позвать ещё"),
            )
            .sized(122, 126),
        );
    }
    w.flow(10, cards);

    w.section(data.selected_name());
    let color = data.selected_color();
    let mut colors: Vec<_> = (0..)
        .zip(crate::palette::PRESETS)
        .map(|(i, &(_, _, rgb))| {
            Part::new(
                ID_SWATCH + i,
                Kind::Swatch(rgb),
                crate::palette::preset_name(i as usize),
            )
            .sized(38, 38)
            .chosen_if(rgb == color, i == 0)
        })
        .collect();
    if HERE.own_color {
        colors.push(Part::button(
            ID_OWN_COLOR,
            Look::Outline,
            text("Own color…", "Свой…"),
        ));
    }
    w.sheet(vec![
        (
            text("Name", "Имя"),
            vec![Part::Edit {
                id: ID_NAME_EDIT,
                text: data.selected_name().into(),
                hint: String::new(),
                width: 210,
                accent: true,
            }],
            vec![
                Part::button(
                    ID_RETURN_PET,
                    Look::Outline,
                    text("Bring back on screen", "Вернуть на экран"),
                ),
                Part::button(ID_REMOVE_PET, Look::Outline, text("Remove", "Убрать"))
                    .enabled_if(data.pet_ids.len() > 1),
            ],
        ),
        (text("Color", "Цвет"), colors, Vec::new()),
    ]);

    w.section(text("All pets", "Все питомцы"));
    w.row(
        text("Size", "Размер"),
        "",
        vec![
            Part::new(
                ID_SCALE,
                Kind::Slider,
                text("Size of all pets", "Размер всех питомцев"),
            )
            // As high as the thumb, which Windows puts at the top.
            .sized(280, 25),
            Part::Number(format!("{:.0}%", data.scale * 100.0), "300%"),
            Part::button(ID_RESET_SCALE, Look::Outline, text("Reset", "Сбросить"))
                .enabled_if(data.scale != 1.0),
        ],
    );
    w.row(
        text("Different colors for all", "Разные цвета для всех"),
        "",
        vec![Part::button(
            ID_DISTINCT_COLORS,
            Look::Plain,
            text("Hand out colors", "Раздать цвета"),
        )],
    );
    companies(w, data, view);
    w.remark(&view.message);
}

fn companies(w: &mut Writer, data: &PreferencesState, view: &View) {
    let title = text("Saved companies", "Сохранённые компании");
    if let Some(name) = &view.naming {
        let controls = vec![
            Part::Edit {
                id: ID_SET_NAME,
                text: name.clone(),
                hint: String::new(),
                width: 200,
                accent: true,
            },
            Part::button(ID_SAVE_SET, Look::Primary, text("Save", "Сохранить")),
            Part::button(ID_CANCEL_SET, Look::Outline, text("Cancel", "Отмена")),
        ];
        return w.row(
            text("What to call this company?", "Как назвать эту компанию?"),
            "",
            controls,
        );
    }
    if let Some(name) = view.deleting.and_then(|i| data.company_names.get(i)) {
        let question = crate::localized_format!("Delete “{name}”?", "Удалить «{name}»?");
        return w.row(
            &question,
            text(
                "The pets on the desktop stay.",
                "Питомцы на столе останутся.",
            ),
            vec![
                Part::button(ID_DELETE_SET, Look::Primary, text("Delete", "Удалить")),
                Part::button(ID_KEEP_SET, Look::Outline, text("Keep", "Оставить")),
            ],
        );
    }
    let save = Part::button(
        ID_NEW_SET,
        Look::Outline,
        text("+ Save these pets", "+ Сохранить этих"),
    );
    if data.company_names.is_empty() {
        return w.row(
            title,
            text(
                "Remember who is here now, to call them back with one click later",
                "Запомнить, кто сейчас на столе, чтобы потом вернуть одним нажатием",
            ),
            vec![save],
        );
    }
    w.row(
        title,
        text(
            "A click brings the company to the desktop",
            "Нажатие выпускает компанию на стол",
        ),
        vec![save],
    );
    let mut chips = Vec::new();
    for (i, name) in (0..).zip(&data.company_names) {
        chips.push(Part::button(ID_LOAD_SET + i, Look::Plain, name));
        chips.push(
            Part::button(ID_ASK_DELETE + i, Look::Outline, "×")
                .noted(&crate::localized_format!(
                    "Delete “{name}”",
                    "Удалить «{name}»"
                ))
                .sized(34, 38),
        );
    }
    w.flow(8, chips);
}

fn activities_page(w: &mut Writer, data: &PreferencesState, view: &View) {
    w.title(
        text("Activities", "Занятия"),
        text(
            "Click, and the pet does it at once.",
            "Нажми, и питомец сразу это сделает.",
        ),
    );
    let several = data.pet_ids.len() > 1;
    if several {
        let mut names: Vec<&str> = data.pet_names.iter().map(String::as_str).collect();
        names.push(text("Anyone", "Любой"));
        let on = if view.anyone {
            names.len() - 1
        } else {
            data.selected()
        };
        w.who(text("Who:", "Кто:"), ID_WHO, &names, on);
    }
    let mut actions = vec![(cmd::PET, text("Pet", "Погладить"))];
    actions.extend(crate::menu::action_names());
    w.flow(
        7,
        actions
            .into_iter()
            .map(|(id, name)| Part::button(quick_id(id), Look::Plain, name))
            .collect(),
    );
    w.section(text("All together", "Все вместе"));
    w.flow(
        7,
        crate::menu::game_names()
            .into_iter()
            .map(|(id, name)| Part::button(quick_id(id), Look::Plain, name).enabled_if(several))
            .collect(),
    );
    if !several {
        w.remark(text(
            "Call another pet on the page “Pets”, then they can play.",
            "Позови ещё питомца в разделе «Питомцы», тогда смогут поиграть.",
        ));
    }
    w.search(
        text("Scenes", "Сценки"),
        vec![
            Part::Edit {
                id: ID_SEARCH,
                text: view.query.clone(),
                hint: text("Find: coffee, tower, bug…", "Найти: кофе, башня, ошибка…").into(),
                width: 250,
                accent: false,
            },
            Part::button(ID_RANDOM, Look::Primary, text("Any scene", "Случайная")),
        ],
    );
    w.gallery(
        ID_GALLERY,
        text("Scenes", "Сценки"),
        matching_activities(&view.query).len(),
    );
}

fn character(w: &mut Writer, data: &PreferencesState) {
    w.title(
        text("Character", "Характер"),
        text(
            "How often pets do things of their own accord. For all of them.",
            "Как часто питомцы что-то делают сами. Для всех сразу.",
        ),
    );
    let chosen = data.character();
    let cards = [
        (
            text("Only when I ask", "Только когда прошу"),
            text("Sit and wait", "Сидят и ждут"),
        ),
        (
            text("Calm", "Спокойные"),
            text("Sit and sleep more", "Больше сидят и спят"),
        ),
        (
            text("Lively", "Живые"),
            text("Walk, play, climb", "Гуляют, играют, лазят"),
        ),
        (
            text("Chaos", "Хаос"),
            text("Not a quiet minute", "Ни минуты покоя"),
        ),
    ];
    w.columns(
        4,
        150,
        142,
        (0..)
            .zip(cards)
            .map(|(i, (name, about))| {
                Part::new(ID_PRESET + i, Kind::Preset(i as usize), name)
                    .noted(about)
                    .chosen_if(chosen == Some(i as usize), i == 0)
            })
            .collect(),
    );
    w.section(text("In detail", "Подробнее"));
    w.remark(if data.quiet_mode {
        text(
            "Now they wait for your word. Choose a value here and they come alive again.",
            "Сейчас они ждут твоей просьбы. Выбери здесь что-нибудь, и они снова оживут.",
        )
    } else {
        text(
            "A card above changes all of these at once.",
            "Карточка выше меняет все эти строки сразу.",
        )
    });
    let words = [
        text("Never", "Никогда"),
        text("Rarely", "Редко"),
        text("Normal", "Обычно"),
        text("Often", "Часто"),
        text("Very often", "Очень часто"),
    ];
    for (row, habit) in (0..).zip(HABITS) {
        let name = match habit {
            Habit::Walks => text("Walks", "Прогулки"),
            Habit::Games => text("Games with each other", "Игры друг с другом"),
            Habit::Climbing => text("Climbing windows", "Лазание по окнам"),
            Habit::Mouse => text("Chasing the mouse", "Погоня за мышкой"),
            Habit::Speech => text("Speech bubbles", "Реплики в облачках"),
            Habit::Scenes => text("Scenes on their own", "Сценки по своей воле"),
        };
        let level = (usize::from(data.habit(habit)) + 12) / 25;
        // A small value from an older version is not "never".
        let level = level.max(usize::from(data.habit(habit) > 0));
        let on = (!data.quiet_mode).then_some(level.min(4));
        w.row(
            name,
            "",
            vec![Part::segments(ID_HABIT + row * 10, &words, on)],
        );
    }
    w.toggle(
        ID_REACTIONS,
        text(
            "Notice what happens around",
            "Замечать, что происходит вокруг",
        ),
        text(
            "They look at new windows, wave back at the mouse, balance on a window you move",
            "Смотрят на новые окна, машут мышке в ответ, держат равновесие, когда ты двигаешь окно",
        ),
        data.auto_reactions,
    );
    w.toggle(
        ID_WINTER_HATS,
        text("Winter hats", "Зимние шапки"),
        text(
            "From 15 December to 14 January. Then they also throw snowballs of their own accord",
            "С 15 декабря по 14 января. В эти дни они и сами играют в снежки",
        ),
        data.winter_hats,
    );
}

/// Distances between pets behind the words Closer, Normal and Farther.
pub(super) const SPACINGS: [(f64, f64); 3] = [(12.0, 48.0), (24.0, 96.0), (48.0, 144.0)];

fn desktop(w: &mut Writer, data: &PreferencesState, view: &View) {
    w.title(
        text("Desktop", "Рабочий стол"),
        text(
            "Where pets may go and where not. For all of them.",
            "Куда питомцам можно, а куда нельзя. Для всех сразу.",
        ),
    );
    if HERE.typing {
        w.toggle(
            ID_AVOID_TYPING,
            text(
                "Keep clear of the place where I type",
                "Не заслонять место, где я печатаю",
            ),
            text(
                "They step aside from the text cursor. The program does not read the text",
                "Отойдут от места, где стоит текстовый курсор. Текст программа не читает",
            ),
            data.avoid_typing,
        );
    }
    if HERE.icons {
        w.toggle(
            ID_DESKTOP,
            text("Jump onto icons", "Прыгать на ярлыки"),
            text(
                "They sit on the icons of the desktop",
                "Запрыгивают на ярлыки рабочего стола и сидят там",
            ),
            data.desktop_perches,
        );
    }
    if HERE.buttons {
        w.toggle(
            ID_UI_PERCHES,
            text(
                "Sit on buttons and fields in windows",
                "Садиться на кнопки и поля в окнах",
            ),
            text(
                "Still an experiment. The program sees where a thing is, but not the text in it",
                "Пока как проба. Программа видит, где что стоит, но не текст",
            ),
            data.ui_perches,
        );
    }
    w.toggle(
        ID_HIDE_FULLSCREEN,
        text(
            "Hide while a game or a film fills the screen",
            "Прятаться, когда игра или видео на весь экран",
        ),
        text("They come back by themselves", "Вернутся сами"),
        data.hide_fullscreen,
    );
    let known = SPACINGS
        .iter()
        .position(|&pair| pair == (data.min_gap, data.max_gap));
    let own = view.own_spacing || known.is_none();
    w.row(
        text("Distance between pets", "Расстояние между питомцами"),
        text(
            "How close they come to each other",
            "Насколько близко они подходят друг к другу",
        ),
        vec![Part::segments(
            ID_SPACING,
            &[
                text("Closer", "Ближе"),
                text("Normal", "Обычно"),
                text("Farther", "Дальше"),
                text("Own…", "Своё…"),
            ],
            if own { Some(3) } else { known },
        )],
    );
    if own {
        let number = |id, value| Part::Edit {
            id,
            text: compact_number(value),
            hint: String::new(),
            width: 76,
            accent: false,
        };
        let word = |en, ru| Part::Word(Ink::Quiet, text(en, ru).into());
        w.row(
            text("In pixels", "В пикселях"),
            text(
                "At least 8 to 256, at most up to 512",
                "Наименьшее от 8 до 256, наибольшее до 512",
            ),
            vec![
                word("from", "от"),
                number(ID_MIN_GAP, data.min_gap),
                word("to", "до"),
                number(ID_MAX_GAP, data.max_gap),
            ],
        );
        w.remark(&view.message);
    }
    w.row(
        text("Somebody got lost?", "Кто-то потерялся?"),
        text(
            "All pets come back to where you can see them",
            "Все питомцы вернутся на видное место",
        ),
        vec![Part::button(
            ID_RETURN_ALL,
            Look::Plain,
            text("Bring everyone back on screen", "Вернуть всех на экран"),
        )],
    );
}

pub(super) const FPS_PRESETS: [u32; 5] = [30, 60, 120, 144, 240];

fn program(w: &mut Writer, data: &PreferencesState, view: &View) {
    w.title(text("Program", "Программа"), "");
    w.row(
        text("Language", "Язык"),
        "",
        vec![Part::segments(
            ID_LANGUAGE,
            &["English", "Русский"],
            Some(usize::from(crate::language::russian())),
        )],
    );
    w.toggle(
        ID_AUTOSTART,
        text(HERE.start_with.0, HERE.start_with.1),
        "",
        data.autostart,
    );
    let own = view.own_fps || !matches!(data.fps, 60 | 120);
    w.row(
        text("Smoothness", "Плавность"),
        text(
            "Normal is enough for almost everyone. High is for gaming monitors",
            "Обычной хватает почти всем. Высокая для игровых мониторов",
        ),
        vec![Part::segments(
            ID_SMOOTHNESS,
            &[
                text("Normal", "Обычная"),
                text("High", "Высокая"),
                text("Own…", "Своя…"),
            ],
            Some(if own { 2 } else { usize::from(data.fps == 120) }),
        )],
    );
    if own {
        let choices = fps_choices(data.fps);
        let words: Vec<_> = choices.iter().map(u32::to_string).collect();
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        w.row(
            text("Frames per second", "Кадров в секунду"),
            text(
                "Changes how smooth they move, not how fast",
                "Меняет плавность, а не скорость питомцев",
            ),
            vec![Part::segments(
                ID_FPS,
                &words,
                choices.iter().position(|&fps| fps == data.fps),
            )],
        );
    }
    w.section(text("Updates", "Обновления"));
    w.row(
        &crate::localized_format!("Version {}", "Версия {}", env!("CARGO_PKG_VERSION")),
        &data.update.note(),
        vec![Part::button(
            quick_id(cmd::CHECK_UPDATES),
            if matches!(data.update, UpdateStatus::Available(_)) {
                Look::Primary
            } else {
                Look::Plain
            },
            &data.update.button(),
        )
        .enabled_if(!data.update.busy())],
    );
    w.toggle(
        ID_AUTO_UPDATES,
        text(
            "Check for updates automatically",
            "Проверять обновления автоматически",
        ),
        "",
        data.auto_updates,
    );
    w.toggle(
        ID_AUTO_INSTALL,
        text(
            "Update at once, without asking",
            "Обновлять сразу, не спрашивая",
        ),
        text(
            "Otherwise the program offers it and waits",
            "Иначе программа предложит и подождёт",
        ),
        data.auto_install_updates,
    );
}

/// The usual rates and the one in use, if it is another.
pub(super) fn fps_choices(current: u32) -> Vec<u32> {
    let mut choices = FPS_PRESETS.to_vec();
    if !choices.contains(&current) {
        choices.push(current);
        choices.sort_unstable();
    }
    choices
}

pub(super) fn compact_number(value: f64) -> String {
    if !value.is_finite() {
        return "24".into();
    }
    if value.fract().abs() < 0.001 {
        format!("{:.0}", value)
    } else {
        format!("{value:.1}")
    }
}
