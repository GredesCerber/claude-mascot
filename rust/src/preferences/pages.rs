//! The controls of every page.
use super::*;

pub(super) unsafe fn build_controls(s: &mut WindowState) -> Result<(), String> {
    s.build_page = FIXED;
    heading(s, "Claude Mascot", 20, 21, 172)?;
    label(
        s,
        crate::language::text("Ctrl+Tab · sections", "Ctrl+Tab · разделы"),
        20,
        60,
        172,
    )?;
    label(s, crate::language::text("Pet", "Питомец"), 220, 22, 90)?;
    s.pet_combo = combo(s, ID_PET, 310, 18, 308)?;
    button(
        s,
        crate::language::text("Do not disturb", "Не мешать"),
        ID_PAUSE_ALL,
        638,
        16,
        152,
    )?;
    s.scope_label = add_child(s, "STATIC", "", 0, 0, 0, 220, 60, 574, 24);
    for (row, &(page, title)) in PAGES.iter().enumerate() {
        button(
            s,
            crate::language::text(title.0, title.1),
            ID_NAV_BASE + page as i32,
            14,
            108 + row as i32 * 34,
            174,
        )?;
    }
    s.build_page = 0;
    let mut y = 112;
    heading(
        s,
        crate::language::text("Appearance", "Внешний вид"),
        20,
        y,
        400,
    )?;
    y += 38;
    label(
        s,
        crate::language::text("Body color", "Цвет тела"),
        20,
        y,
        150,
    )?;
    s.color_swatch = add_child(
        s,
        "STATIC",
        "",
        ID_CHOOSE_COLOR,
        WS_BORDER,
        0,
        190,
        y,
        54,
        32,
    );
    if s.color_swatch.is_null() {
        return Err(last_error("CreateWindowExW color swatch"));
    }
    button(
        s,
        crate::language::text("Choose color…", "Выбрать цвет…"),
        ID_COLOR_BUTTON,
        255,
        y,
        150,
    )?;
    button(
        s,
        crate::language::text("Reset color", "Сбросить цвет"),
        ID_RESET_COLOR,
        435,
        y,
        120,
    )?;
    y += 46;
    label(
        s,
        crate::language::text("Pet size", "Общий размер"),
        20,
        y,
        150,
    )?;
    s.scale_slider = add_child(
        s,
        "msctls_trackbar32",
        crate::language::text("Size for all pets", "Размер всех питомцев"),
        ID_SCALE,
        TBS_AUTOTICKS | TBS_HORZ | WS_TABSTOP,
        0,
        190,
        y,
        330,
        34,
    );
    if s.scale_slider.is_null() {
        return Err(last_error("CreateWindowExW size slider"));
    }
    SendMessageW(s.scale_slider, TBM_SETRANGEMIN, 1, 0);
    SendMessageW(s.scale_slider, TBM_SETRANGEMAX, 1, 45);
    SendMessageW(s.scale_slider, TBM_SETTICFREQ, 5, 0);
    SendMessageW(s.scale_slider, TBM_SETPAGESIZE, 0, 5);
    s.scale_value = add_child(s, "STATIC", "100%", 0, 0, 0, 530, y + 4, 65, 24);
    if s.scale_value.is_null() {
        return Err(last_error("CreateWindowExW size label"));
    }
    label(
        s,
        crate::language::text("75% to 300% in 5% steps.", "От 75 до 300% с шагом 5%."),
        190,
        236,
        400,
    )?;
    button(
        s,
        crate::language::text("Default size (100%)", "Обычный размер (100%)"),
        ID_RESET_SCALE,
        20,
        276,
        260,
    )?;
    button(
        s,
        crate::language::text("Give each pet a color", "Всем разные цвета"),
        ID_DISTINCT_COLORS,
        300,
        276,
        260,
    )?;
    s.build_page = 1;
    checkbox(
        s,
        crate::language::text(
            "Quiet mode: fewer distractions, commands still work",
            "Тихий режим: меньше движений, команды работают",
        ),
        ID_QUIET_MODE,
        20,
        150,
    )?;
    y = 188;
    heading(
        s,
        crate::language::text("Behavior", "Поведение"),
        20,
        112,
        400,
    )?;
    label(
        s,
        crate::language::text("Intensity", "Интенсивность"),
        20,
        y,
        120,
    )?;
    s.intensity_value = add_child(s, "STATIC", "50%", 0, 0, 0, 140, y, 40, 22);
    if s.intensity_value.is_null() {
        return Err(last_error("CreateWindowExW intensity label"));
    }
    s.intensity = add_child(
        s,
        "msctls_trackbar32",
        "",
        ID_INTENSITY,
        TBS_AUTOTICKS | TBS_HORZ | WS_TABSTOP,
        0,
        190,
        y,
        400,
        34,
    );
    if s.intensity.is_null() {
        return Err(last_error("CreateWindowExW trackbar"));
    }
    SendMessageW(s.intensity, TBM_SETRANGEMIN, 1, 0);
    SendMessageW(s.intensity, TBM_SETRANGEMAX, 1, 100);
    for (index, title) in [
        crate::language::text("Calm", "Спокойные"),
        crate::language::text("Lively", "Живые"),
        crate::language::text("Chaos", "Хаос"),
    ]
    .iter()
    .enumerate()
    {
        button(
            s,
            title,
            ID_PRESET_BASE + index as i32,
            20 + index as i32 * 180,
            268,
            165,
        )?;
    }
    for (index, title) in [
        crate::language::text("Walks", "Прогулки"),
        crate::language::text("Games with friends", "Игры с друзьями"),
        crate::language::text("Exploring and climbing", "Исследование и лазание"),
        crate::language::text("Chasing the cursor", "Погоня за курсором"),
        crate::language::text("Speech", "Речь"),
    ]
    .iter()
    .enumerate()
    {
        let row = 318 + index as i32 * 42;
        label(s, title, 20, row, 280)?;
        let control = combo(s, ID_FREQ_BASE + index as i32, 320, row, 220)?;
        for item in [
            crate::language::text("Off", "Выключено"),
            crate::language::text("Rarely", "Редко"),
            crate::language::text("Normal", "Обычно"),
            crate::language::text("Often", "Часто"),
            crate::language::text("Very often", "Очень часто"),
        ] {
            combo_item(control, item);
        }
    }
    s.build_page = 4;
    label(s, "Language / Язык", 20, 116, 155)?;
    let lang = combo(s, ID_LANGUAGE, 190, 112, 400)?;
    combo_item(lang, "English");
    combo_item(lang, "Русский");
    SendMessageW(
        lang,
        CB_SETCURSEL,
        usize::from(crate::language::russian()),
        0,
    );
    y = 200;
    heading(
        s,
        crate::language::text("Motion smoothness", "Плавность движения"),
        20,
        162,
        400,
    )?;
    label(
        s,
        crate::language::text("Frame rate", "Частота кадров"),
        20,
        y,
        150,
    )?;
    s.fps_combo = combo(s, ID_FPS, 190, y, 400)?;
    for fps in FPS_PRESETS {
        combo_item(s.fps_combo, &format!("{fps} FPS"));
    }
    label(
        s,
        crate::language::text(
            "FPS changes how smooth movement looks, not how fast pets move.",
            "FPS меняет плавность движения, а не скорость питомцев.",
        ),
        20,
        250,
        590,
    )?;
    label(
        s,
        crate::language::text(
            "60 for most displays; 120–240 for high refresh rates.",
            "60 — обычный режим; 120–240 — для быстрых мониторов.",
        ),
        20,
        282,
        590,
    )?;
    heading(
        s,
        crate::language::text("Startup and visibility", "Запуск и видимость"),
        20,
        332,
        500,
    )?;
    s.build_page = 3;
    y = 112;
    heading(s, crate::language::text("Friends", "Компания"), 20, y, 400)?;
    button(
        s,
        crate::language::text("Add", "Добавить"),
        ID_ADD_PET,
        20,
        150,
        160,
    )?;
    button(
        s,
        crate::language::text("Remove selected", "Убрать выбранного"),
        ID_REMOVE_PET,
        200,
        150,
        200,
    )?;
    button(
        s,
        crate::language::text("Bring all back on screen", "Вернуть всех на экран"),
        ID_RETURN_ALL,
        20,
        190,
        240,
    )?;
    label(
        s,
        crate::language::text("Selected pet’s name", "Имя выбранного"),
        20,
        235,
        150,
    )?;
    add_child(
        s,
        "EDIT",
        "",
        ID_NAME_EDIT,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        175,
        230,
        200,
        28,
    );
    button(
        s,
        crate::language::text("Rename", "Переименовать"),
        ID_RENAME_PET,
        390,
        230,
        160,
    )?;
    label(
        s,
        crate::language::text("Group name", "Название набора"),
        20,
        278,
        150,
    )?;
    add_child(
        s,
        "EDIT",
        "",
        ID_SET_NAME,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        175,
        273,
        200,
        28,
    );
    button(
        s,
        crate::language::text("Save", "Сохранить"),
        ID_SAVE_SET,
        390,
        273,
        160,
    )?;
    let sets = combo(s, ID_SET_COMBO, 20, 316, 350)?;
    let _ = sets;
    button(
        s,
        crate::language::text("Load", "Загрузить"),
        ID_LOAD_SET,
        390,
        316,
        160,
    )?;
    button(
        s,
        crate::language::text("Delete group", "Удалить набор"),
        ID_DELETE_SET,
        390,
        355,
        160,
    )?;
    s.company_status = add_child(s, "STATIC", "", 0, 0, 0, 20, 355, 350, 42);
    if s.company_status.is_null() {
        return Err(last_error("CreateWindowExW company status"));
    }
    y = 415;
    heading(
        s,
        crate::language::text("Space between pets", "Расстояние между питомцами"),
        20,
        y,
        400,
    )?;
    y += 30;
    label(
        s,
        crate::language::text("Minimum gap (px)", "Минимальный свободный зазор (px)"),
        20,
        y,
        300,
    )?;
    s.min_edit = add_child(
        s,
        "EDIT",
        "",
        ID_MIN_GAP,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        360,
        y,
        100,
        28,
    );
    if s.min_edit.is_null() {
        return Err(last_error("CreateWindowExW min edit"));
    }
    y += 36;
    label(
        s,
        crate::language::text("Maximum gap (px)", "Максимальный зазор (px)"),
        20,
        y,
        300,
    )?;
    s.max_edit = add_child(
        s,
        "EDIT",
        "",
        ID_MAX_GAP,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        360,
        y,
        100,
        28,
    );
    if s.max_edit.is_null() {
        return Err(last_error("CreateWindowExW max edit"));
    }
    s.spacing_status = add_child(
        s,
        "STATIC",
        crate::language::text(
            "Min: 8–256 px. Max: up to 512 px, at least 8 px above min.",
            "8–256 px; максимум до 512 px, на 8 px больше минимума.",
        ),
        0,
        0,
        0,
        20,
        519,
        590,
        22,
    );
    s.build_page = 2;
    heading(
        s,
        crate::language::text("Windows & icons", "Окна и ярлыки"),
        20,
        112,
        400,
    )?;
    label(
        s,
        crate::language::text(
            "Pets can climb onto windows and desktop icons.",
            "Питомец может забираться на окна и ярлыки рабочего стола.",
        ),
        20,
        150,
        570,
    )?;
    label(
        s,
        crate::language::text(
            "Perching on text fields and dividers is experimental.",
            "Опоры внутри окна — поля ввода и разделители. Это эксперимент.",
        ),
        20,
        182,
        590,
    )?;
    s.build_page = 1;
    label(
        s,
        crate::language::text(
            "Higher intensity makes pets act on their own more often.",
            "Чем выше, тем чаще питомцы действуют сами.",
        ),
        190,
        226,
        400,
    )?;
    s.build_page = 6;
    heading(
        s,
        crate::language::text("Updates", "Обновления"),
        20,
        112,
        400,
    )?;
    label(
        s,
        &crate::localized_format!(
            "Installed version: {}",
            "Установлена версия {}",
            env!("CARGO_PKG_VERSION")
        ),
        20,
        150,
        500,
    )?;
    button(
        s,
        crate::language::text("Check for updates", "Проверить обновления"),
        quick_id(cmd::CHECK_UPDATES),
        20,
        270,
        260,
    )?;
    button(
        s,
        crate::language::text("Last result", "Последний результат"),
        quick_id(cmd::UPDATE_RESULT),
        300,
        270,
        260,
    )?;
    label(
        s,
        crate::language::text(
            "Installation normally starts when you select Update now.",
            "Обычно установка начинается после «Обновить сейчас».",
        ),
        20,
        322,
        590,
    )?;
    label(
        s,
        crate::language::text(
            "Enable automatic installation only if you want to skip confirmation.",
            "Включите автоустановку, только если подтверждение не нужно.",
        ),
        20,
        354,
        590,
    )?;
    for (id, text) in [
        (
            ID_HIDE_FULLSCREEN,
            crate::language::text("Hide in full screen", "Скрывать в полноэкранном режиме"),
        ),
        (
            ID_AUTOSTART,
            crate::language::text("Start with Windows", "Запускать вместе с Windows"),
        ),
        (
            ID_BUBBLES,
            crate::language::text("Show speech bubbles", "Показывать реплики"),
        ),
        (
            ID_REACTIONS,
            crate::language::text("React to desktop events", "Реакции на рабочий стол"),
        ),
        (
            ID_ACTIVITIES,
            crate::language::text("Automatic activities", "Автоматические занятия"),
        ),
        (
            ID_SOCIAL,
            crate::language::text("Let pets interact", "Взаимодействия между питомцами"),
        ),
        (
            ID_DESKTOP,
            crate::language::text("Jump onto desktop icons", "Прыжки на ярлыки"),
        ),
        (
            ID_UI_PERCHES,
            crate::language::text("Perch on window controls", "Опоры на элементах окон"),
        ),
        (
            ID_PAUSED,
            crate::language::text(
                "Do not disturb: hide the pets",
                "Не мешать: спрятать питомцев",
            ),
        ),
        (
            ID_AUTO_UPDATES,
            crate::language::text(
                "Check for updates automatically",
                "Проверять обновления автоматически",
            ),
        ),
        (
            ID_AUTO_INSTALL,
            crate::language::text(
                "Install updates without confirmation",
                "Устанавливать обновления без подтверждения",
            ),
        ),
    ] {
        let (page, top) = match id {
            ID_BUBBLES => (0, 324),
            ID_HIDE_FULLSCREEN => (4, 370),
            ID_AUTOSTART => (4, 407),
            ID_REACTIONS => (1, 548),
            ID_ACTIVITIES => (1, 585),
            ID_PAUSED => (1, 622),
            ID_SOCIAL => (3, 555),
            ID_DESKTOP => (2, 230),
            ID_UI_PERCHES => (2, 267),
            ID_AUTO_UPDATES => (6, 190),
            _ => (6, 227),
        };
        s.build_page = page;
        checkbox(s, text, id, 25, top)?;
    }
    s.build_page = 5;
    heading(
        s,
        crate::language::text("Animation gallery", "Галерея анимаций"),
        20,
        112,
        500,
    )?;
    label(
        s,
        crate::language::text(
            "Search by name or group  ·  Ctrl+F",
            "Поиск по названию или группе  ·  Ctrl+F",
        ),
        20,
        150,
        570,
    )?;
    let search = add_child(
        s,
        "EDIT",
        "",
        ID_ACTIVITY_SEARCH,
        WS_TABSTOP | ES_AUTOHSCROLL as u32,
        WS_EX_CLIENTEDGE,
        20,
        180,
        448,
        30,
    );
    if search.is_null() {
        return Err(last_error("CreateWindowExW gallery search"));
    }
    button(
        s,
        crate::language::text("Clear", "Очистить"),
        ID_CLEAR_SEARCH,
        480,
        180,
        110,
    )?;
    button(
        s,
        crate::language::text("Play on selected pet", "Запустить у питомца"),
        ID_RUN_ACTIVITY,
        20,
        224,
        220,
    )?;
    s.activity_status = add_child(
        s, "STATIC", "", 0, 0x4000, // SS_ENDELLIPSIS
        0, 255, 230, 335, 22,
    );
    label(
        s,
        crate::language::text(
            "Use arrows to select. Double-click or press Enter or Space to play.",
            "Стрелки — выбор. Двойной щелчок, Enter или пробел — запуск.",
        ),
        20,
        263,
        590,
    )?;
    {
        let x = scale(220, s.dpi);
        let y = scale(292, s.dpi);
        let w = scale(570, s.dpi);
        let h = scale(270, s.dpi);
        let gallery = AnimationGallery::new(s.hwnd, ID_ACTIVITY, x, y, w, h, s.dpi, s.font)?;
        s.activity_gallery = gallery.hwnd();
        s.children.push(Child {
            logical: [220, 292, 570, 270],
            logical_bottom: 582,
            page: 5,
            hwnd: s.activity_gallery,
            x,
            y,
            w,
            h,
        });
        s.page_heights[5] = y + h + scale(20, s.dpi);
        s.gallery = Some(gallery);
    }
    filter_activities(s, "");
    s.build_page = ACTIONS;
    y = 112;
    heading(
        s,
        crate::language::text("Pet actions", "Действия питомца"),
        20,
        y,
        300,
    )?;
    y += 30;
    for (idx, (text, action)) in [
        (crate::language::text("Walk", "Погулять"), cmd::WALK),
        (crate::language::text("Sit", "Сесть"), cmd::SIT),
        (crate::language::text("Sleep", "Спать"), cmd::SLEEP),
        (crate::language::text("Climb", "Залезть"), cmd::CLIMB),
        (
            crate::language::text("Chase cursor", "Бежать за мышкой"),
            cmd::CHASE,
        ),
        (crate::language::text("Jump", "Прыжок"), cmd::JUMP),
        (crate::language::text("Pet", "Погладить"), cmd::PET),
        (crate::language::text("Dance", "Танец"), cmd::DANCE),
        (crate::language::text("Wave", "Помахать"), cmd::WAVE),
        (crate::language::text("Laptop", "Ноутбук"), cmd::LAPTOP),
        (crate::language::text("Stretch", "Потянуться"), cmd::STRETCH),
        (
            crate::language::text("Look around", "Оглядеться"),
            cmd::LOOK_AROUND,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        button(s, text, quick_id(action), 20 + col * 190, y + row * 38, 175)?;
    }
    s.friends_status = add_child(s, "STATIC", "", 0, 0, 0, 20, 362, 570, 22);
    y = 332;
    heading(
        s,
        crate::language::text("Group games", "Совместные игры"),
        20,
        y,
        400,
    )?;
    y += 66;
    for (idx, (text, action)) in [
        (
            crate::language::text("Say hello", "Приветствие"),
            cmd::PLAY_GREETING,
        ),
        (
            crate::language::text("High five", "Дать пять"),
            cmd::PLAY_HIGH_FIVE,
        ),
        (crate::language::text("Dance", "Танец"), cmd::PLAY_DANCE),
        (
            crate::language::text("Share laptop", "Общий ноутбук"),
            cmd::PLAY_LAPTOP,
        ),
        (
            crate::language::text("Comfort", "Утешить"),
            cmd::PLAY_COMFORT,
        ),
        (crate::language::text("Tag", "Догонялки"), cmd::PLAY_TAG),
        (crate::language::text("Tower", "Башня"), cmd::PLAY_TOWER),
        (
            crate::language::text("Leapfrog", "Чехарда"),
            cmd::PLAY_LEAPFROG,
        ),
        (
            crate::language::text("Play fight", "Потасовка"),
            cmd::PLAY_FIGHT,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let col = (idx % 3) as i32;
        let row = (idx / 3) as i32;
        button(s, text, quick_id(action), 20 + col * 190, y + row * 38, 175)?;
    }
    s.built = true;
    select_page(s, 0);
    Ok(())
}
