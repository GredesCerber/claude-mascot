//! Cosmetic, timed prop activities built from the supplied art pack.
//!
//! The source artwork is converted at development time to compact integer
//! rectangle records in `assets/activity-scenes.bin`; no SVG or PNG decoding
//! occurs in the running application. The imported mascot bodies and faces
//! are removed during import. This module only draws accessories and effects.

use crate::render::{alt, strength_raised, Canvas, FEET_X, FEET_Y, UNIT};
use crate::Vec2;

const SCENE_DATA: &[u8] = include_bytes!("../assets/activity-scenes.bin");
const SCENE_COUNT: usize = 75;
const ACTIVITY_COUNT: usize = 78;
const GRID_UNIT: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActivityId(pub u8);

impl ActivityId {
    pub const fn new(index: usize) -> Option<Self> {
        if index < ACTIVITY_COUNT {
            Some(Self(index as u8))
        } else {
            None
        }
    }
    pub const fn index(self) -> usize {
        self.0 as usize
    }
    pub fn spec(self) -> &'static ActivitySpec {
        CATALOG
            .get(self.index())
            .filter(|spec| spec.id == self)
            .unwrap_or(&CATALOG[0])
    }
    pub const fn duration(self) -> f64 {
        if self.index() < ACTIVITY_COUNT {
            CATALOG[self.index()].duration
        } else {
            3.8
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActivityGroup {
    Mood,
    Coding,
    Building,
    Nature,
    Food,
    Celebration,
    Error,
    Security,
    Reflection,
    Strength,
}
impl ActivityGroup {
    pub const fn label_ru(self) -> &'static str {
        match self {
            Self::Mood => "Настроение",
            Self::Coding => "Работа и код",
            Self::Building => "Мастерская",
            Self::Nature => "Природа",
            Self::Food => "Еда",
            Self::Celebration => "Праздник",
            Self::Error => "Забавные неудачи",
            Self::Security => "Приключения",
            Self::Reflection => "Размышления",
            Self::Strength => "Спорт",
        }
    }
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Mood => "Mood",
            Self::Coding => "Work and coding",
            Self::Building => "Workshop",
            Self::Nature => "Nature",
            Self::Food => "Food",
            Self::Celebration => "Celebrations",
            Self::Error => "Funny mishaps",
            Self::Security => "Adventures",
            Self::Reflection => "Reflections",
            Self::Strength => "Sports",
        }
    }
    pub fn label(self) -> &'static str {
        crate::language::text(self.label_en(), self.label_ru())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActivitySpec {
    pub id: ActivityId,
    pub slug: &'static str,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub phrase_en: &'static str,
    pub group: ActivityGroup,
    /// Short cosmetic bubble text. It describes the illustration, never a
    /// real system scan, network action, or security result.
    pub phrase: &'static str,
    pub duration: f64,
}

impl ActivitySpec {
    pub fn title(&self) -> &'static str {
        crate::language::text(self.title_en, self.title_ru)
    }
    pub fn caption(&self) -> &'static str {
        crate::language::text(self.phrase_en, self.phrase)
    }
}
macro_rules! entry {
    ($index:literal, $slug:literal, $title_en:literal, $title:literal, $group:ident, $phrase_en:literal, $phrase:literal, $duration:literal) => {
        ActivitySpec {
            id: ActivityId($index),
            slug: $slug,
            title_ru: $title,
            title_en: $title_en,
            phrase_en: $phrase_en,
            group: ActivityGroup::$group,
            phrase: $phrase,
            duration: $duration,
        }
    };
}

/// Stable IDs: 75 sorted imported SVGs, followed by procedural activities.
pub const CATALOG: [ActivitySpec; ACTIVITY_COUNT] = [
    entry!(
        0,
        "angry-at-laptop",
        "Angry laptop",
        "Сердитый ноутбук",
        Coding,
        "Typing furious code!",
        "Печатаю сердитый код!",
        3.8
    ),
    entry!(
        1,
        "angry-pixel-coffee",
        "Strong coffee",
        "Крепкий кофе",
        Food,
        "Coffee will wake me up!",
        "Кофе поможет проснуться!",
        3.5
    ),
    entry!(
        2,
        "angry-powerful-lightning",
        "Lightning boost",
        "Молния энергии",
        Mood,
        "What a jolt!",
        "Вот это заряд!",
        3.4
    ),
    entry!(
        3,
        "api-success-pixel",
        "API success",
        "Удачный API",
        Coding,
        "Drawing an API response!",
        "Нарисую ответ API!",
        3.0
    ),
    entry!(
        4,
        "artboard-24cla",
        "Golden celebration",
        "Золотое торжество",
        Celebration,
        "Time for a little party!",
        "Устрою маленький праздник!",
        4.1
    ),
    entry!(
        5,
        "artboard-24cla2",
        "Sleepy smile",
        "Сонная улыбка",
        Mood,
        "Just resting a bit...",
        "Немного отдыха...",
        3.6
    ),
    entry!(
        6,
        "artboard-24cla3",
        "Green shield",
        "Зелёный щит",
        Security,
        "Holding my shield tight!",
        "Держу щит крепко!",
        3.8
    ),
    entry!(
        7,
        "artboard-25cla",
        "Quick steps",
        "Быстрые шаги",
        Strength,
        "One step at a time!",
        "Шаг за шагом!",
        3.6
    ),
    entry!(
        8,
        "artboard-25cla2",
        "Pixel game",
        "Пиксельная игра",
        Coding,
        "Time for some pixels!",
        "Поиграю в пиксели!",
        3.9
    ),
    entry!(
        9,
        "artboard-25cla3",
        "Tiny garden",
        "Маленький сад",
        Nature,
        "My garden is growing!",
        "Растёт мой сад!",
        4.0
    ),
    entry!(
        10,
        "artboard-2cla",
        "Green chart",
        "Зелёная диаграмма",
        Coding,
        "Building a chart!",
        "Соберу диаграмму!",
        3.8
    ),
    entry!(
        11,
        "artboard-2cla2",
        "Error sign",
        "Знак ошибки",
        Error,
        "Oops, a pixel error!",
        "Ой, пиксельная ошибка!",
        3.5
    ),
    entry!(
        12,
        "artboard-2cla3",
        "Blue suit",
        "Синий костюм",
        Mood,
        "Trying a new look!",
        "Сегодня новый образ!",
        3.9
    ),
    entry!(
        13,
        "artboard-3cla",
        "Two bubbles",
        "Два пузырька",
        Coding,
        "Chatting with bubbles!",
        "Поговорю с пузырьками!",
        3.8
    ),
    entry!(
        14,
        "artboard-3cla2",
        "Colorful sparks",
        "Цветные искры",
        Celebration,
        "Watch the sparks fly!",
        "Искры летят!",
        3.6
    ),
    entry!(
        15,
        "artboard-3cla3",
        "Ray of light",
        "Луч света",
        Reflection,
        "Thinking up an idea!",
        "Подумаю над идеей!",
        3.8
    ),
    entry!(
        16,
        "artboard-4cla",
        "Heart of an idea",
        "Сердце идеи",
        Celebration,
        "Keeping this idea safe!",
        "Берегу эту идею!",
        4.0
    ),
    entry!(
        17,
        "artboard-4cla2",
        "Pixel frenzy",
        "Пиксельный переполох",
        Mood,
        "Spinning pixels!",
        "Пиксели кружатся!",
        3.7
    ),
    entry!(
        18,
        "artboard-4cla3",
        "Hourglass",
        "Песочные часы",
        Reflection,
        "Just one more moment!",
        "Подожду ещё миг!",
        3.9
    ),
    entry!(
        19,
        "baking-steaming-pie",
        "Pixel pie",
        "Пирог из пикселей",
        Food,
        "The pie is almost ready!",
        "Пирог почти готов!",
        4.2
    ),
    entry!(
        20,
        "broken-heart-sad",
        "Sad heart",
        "Грустное сердечко",
        Mood,
        "This heart needs a hug.",
        "Обниму сердечко.",
        3.7
    ),
    entry!(
        21,
        "building-colorful-blocks",
        "Colorful blocks",
        "Цветные кубики",
        Building,
        "One block at a time!",
        "Сложу кубик к кубику!",
        4.0
    ),
    entry!(
        22,
        "confusion-spiral-pixel",
        "Spiral of thoughts",
        "Спираль мыслей",
        Reflection,
        "Untangling a thought!",
        "Распутаю эту мысль!",
        3.8
    ),
    entry!(
        23,
        "crying-sad-reaction",
        "Teardrops",
        "Капли грусти",
        Mood,
        "These tears will dry soon.",
        "Слёзы скоро высохнут.",
        3.8
    ),
    entry!(
        24,
        "data-blocks-pixel",
        "Data blocks",
        "Блоки данных",
        Coding,
        "Sorting my blocks!",
        "Разложу блоки по местам!",
        3.7
    ),
    entry!(
        25,
        "debugging-system-bugs",
        "Pixel debugging",
        "Пиксельная отладка",
        Coding,
        "Spot the bug in my drawing!",
        "Ищу жучка в рисунке!",
        4.0
    ),
    entry!(
        26,
        "developer-pair-programming-scene",
        "Pair programming",
        "Парное программирование",
        Coding,
        "Coding together!",
        "Пишем код вместе!",
        4.1
    ),
    entry!(
        27,
        "disconnected-plug-pixel",
        "Plug and socket",
        "Вилка и розетка",
        Coding,
        "Checking my pixel plug!",
        "Проверю соединение на рисунке!",
        3.1
    ),
    entry!(
        28,
        "dizzy-failed-state",
        "Dizzy glitch",
        "Головокружительный сбой",
        Error,
        "Catching my breath!",
        "Нужно отдышаться!",
        3.7
    ),
    entry!(
        29,
        "error-state-pixel",
        "Pink alert",
        "Розовое предупреждение",
        Error,
        "Oops, that went wrong!",
        "Ой, что-то пошло не так!",
        3.0
    ),
    entry!(
        30,
        "examining-green-globe",
        "Green orb",
        "Зелёный шар",
        Reflection,
        "Taking a closer look!",
        "Рассмотрю шар поближе!",
        3.7
    ),
    entry!(
        31,
        "failed-process-error",
        "Failed attempt",
        "Неудачная попытка",
        Error,
        "Trying again!",
        "Попробую ещё раз!",
        3.8
    ),
    entry!(
        32,
        "fast-performance-trail",
        "Speed trail",
        "Скоростной след",
        Strength,
        "Quick, quick!",
        "Быстро-быстро!",
        3.5
    ),
    entry!(
        33,
        "fine-under-pressure",
        "Calm in the flames",
        "Спокойствие в огне",
        Mood,
        "Slow, steady breaths.",
        "Дышу ровно и спокойно.",
        4.0
    ),
    entry!(
        34,
        "growing-pixel-nature",
        "Pixel greenery",
        "Пиксельная зелень",
        Nature,
        "Let it grow!",
        "Пусть всё растёт!",
        4.1
    ),
    entry!(
        35,
        "happy-pixel-celebrating",
        "Happy dance",
        "Радостный танец",
        Celebration,
        "Yay, I did it!",
        "Ура, получилось!",
        4.0
    ),
    entry!(
        36,
        "holding-ancient-scroll",
        "Ancient scroll",
        "Древний свиток",
        Reflection,
        "Reading an old scroll!",
        "Читаю старый свиток!",
        3.9
    ),
    entry!(
        37,
        "holding-green-leaf",
        "Green leaf",
        "Зелёный лист",
        Nature,
        "Holding this leaf gently.",
        "Бережно держу листочек.",
        3.7
    ),
    entry!(
        38,
        "idea-lightbulb-pixel",
        "Light bulb moment",
        "Лампочка идеи",
        Reflection,
        "I think I've got it!",
        "Кажется, придумал!",
        4.0
    ),
    entry!(
        39,
        "in-constant-loop",
        "Ring of pixels",
        "Кольцо пикселей",
        Coding,
        "Pixel by pixel!",
        "Пиксель за пикселем!",
        3.8
    ),
    entry!(
        40,
        "in-glowing-aura",
        "Soft glow",
        "Мягкое сияние",
        Mood,
        "Glowing a little!",
        "Сияю понемногу!",
        3.7
    ),
    entry!(
        41,
        "infrastructure-server-stacks",
        "Colorful servers",
        "Цветные серверы",
        Security,
        "Building a block tower!",
        "Соберу башню из кубиков!",
        4.0
    ),
    entry!(
        42,
        "it-depends-sign",
        "Dependency sign",
        "Знак зависимости",
        Reflection,
        "It depends on context!",
        "Тут всё зависит от контекста!",
        3.8
    ),
    entry!(
        43,
        "lab-science-testing",
        "Pixel lab",
        "Пиксельная лаборатория",
        Building,
        "Setting up an experiment!",
        "Ставлю опыт на стол!",
        3.9
    ),
    entry!(
        44,
        "lifting-heavy-barbell",
        "Pixel barbell",
        "Пиксельная штанга",
        Strength,
        "Lifting on three!",
        "Подниму на счёт три!",
        4.1
    ),
    entry!(
        45,
        "love-cloud-pixel",
        "Love cloud",
        "Облачко любви",
        Celebration,
        "Sending a warm hello!",
        "Посылаю тёплый привет!",
        4.0
    ),
    entry!(
        46,
        "malware-detection-window",
        "Pixel window",
        "Окошко с пикселями",
        Security,
        "Looking at my pixel window.",
        "Разглядываю пиксельное окно.",
        3.9
    ),
    entry!(
        47,
        "managing-server-rack",
        "Block rack",
        "Стойка из кубиков",
        Security,
        "Lining up my blocks!",
        "Расставлю кубики ровно!",
        4.0
    ),
    entry!(
        48,
        "marking-critical-error",
        "On-screen note",
        "Заметка на экране",
        Error,
        "Jotting that down!",
        "Отмечу эту деталь!",
        3.8
    ),
    entry!(
        49,
        "multi-window-workflow",
        "Many windows",
        "Много окошек",
        Coding,
        "Switching windows!",
        "Переключаю окошки!",
        3.9
    ),
    entry!(
        50,
        "nature-growth-mushrooms",
        "Pixel mushrooms",
        "Пиксельные грибочки",
        Nature,
        "My mushrooms are growing!",
        "Грибочки подрастают!",
        4.1
    ),
    entry!(
        51,
        "planting-small-trees",
        "Tiny trees",
        "Маленькие деревца",
        Nature,
        "Planting another sprout!",
        "Посажу ещё росток!",
        4.0
    ),
    entry!(
        52,
        "processing-logic-symbols",
        "Logic symbols",
        "Знаки логики",
        Coding,
        "Lining up symbols!",
        "Сложу знаки в ряд!",
        3.9
    ),
    entry!(
        53,
        "professional-documentation-audit",
        "Tidy notes",
        "Аккуратные заметки",
        Coding,
        "Checking my pixel notes.",
        "Проверю записи в рисунке.",
        3.8
    ),
    entry!(
        54,
        "reading-data-document",
        "Reading a document",
        "Чтение документа",
        Coding,
        "Reading a pixel page!",
        "Читаю пиксельную страницу!",
        3.8
    ),
    entry!(
        55,
        "refresh-sync-pixel",
        "Refresh loop",
        "Круг обновления",
        Coding,
        "Spinning a pixel loop!",
        "Кручу пиксельный цикл!",
        3.7
    ),
    entry!(
        56,
        "repairing-with-tools",
        "Repair tools",
        "Инструменты ремонта",
        Building,
        "Fixing my toy!",
        "Починю игрушечную деталь!",
        4.0
    ),
    entry!(
        57,
        "reviewing-long-data-log",
        "Long feed",
        "Длинная лента",
        Coding,
        "Scrolling through a long feed!",
        "Листаю длинную ленту!",
        3.9
    ),
    entry!(
        58,
        "rocket-launch-success",
        "Pixel rocket",
        "Пиксельная ракета",
        Celebration,
        "Three, two, one, lift off!",
        "Три, два, один, полёт!",
        4.1
    ),
    entry!(
        59,
        "secure-access-padlock",
        "Lock and key",
        "Замочек с ключом",
        Security,
        "Locking my padlock!",
        "Закрою замочек!",
        3.9
    ),
    entry!(
        60,
        "server-stack-pixel",
        "Server stack",
        "Стопка серверов",
        Security,
        "Counting my blocks!",
        "Считаю стопку кубиков!",
        3.9
    ),
    entry!(
        61,
        "sleeping-soundly",
        "Deep sleep",
        "Крепкий сон",
        Mood,
        "Sleeping quietly...",
        "Тихо сплю...",
        4.2
    ),
    entry!(
        62,
        "stealth-ninja-security",
        "Silent ninja",
        "Тихий ниндзя",
        Security,
        "Tiptoeing across pixels!",
        "Тихо ступаю по пикселям!",
        3.9
    ),
    entry!(
        63,
        "success-achievement-milestone",
        "New milestone",
        "Новый рубеж",
        Celebration,
        "What an achievement!",
        "Вот это достижение!",
        4.0
    ),
    entry!(
        64,
        "system-error-alert",
        "Pink card",
        "Розовая карточка",
        Error,
        "Studying this card.",
        "Смотрю на карточку.",
        3.8
    ),
    entry!(
        65,
        "system-monitoring-dashboard",
        "Pixel dashboard",
        "Пиксельная панель",
        Coding,
        "Watching the lights!",
        "Смотрю на огоньки панели!",
        3.9
    ),
    entry!(
        66,
        "thinking-in-code",
        "Thinking in code",
        "Мысли в коде",
        Reflection,
        "Pondering a line of code.",
        "Думаю над строкой кода.",
        3.9
    ),
    entry!(
        67,
        "thinking-pixel-bubble",
        "Thought bubble",
        "Пузырёк мыслей",
        Reflection,
        "A thought popped up!",
        "Мысль всплыла!",
        3.8
    ),
    entry!(
        68,
        "tracking-multiple-locations",
        "Map markers",
        "Точки на карте",
        Reflection,
        "Marking the map!",
        "Поставлю точки на карту!",
        3.9
    ),
    entry!(
        69,
        "trending-up-pixel",
        "Rising arrow",
        "Растущая стрелка",
        Celebration,
        "Up goes the arrow!",
        "Стрелка ползёт вверх!",
        3.9
    ),
    entry!(
        70,
        "user-profile-settings",
        "Avatar settings",
        "Настройки аватара",
        Coding,
        "Picking avatar colors!",
        "Подберу цвета аватару!",
        3.9
    ),
    entry!(
        71,
        "visualizing-tree-data",
        "Data tree",
        "Дерево данных",
        Coding,
        "Drawing data branches!",
        "Рисую ветви данных!",
        3.9
    ),
    entry!(
        72,
        "welcome-pixel-banner",
        "Welcome",
        "Добро пожаловать",
        Celebration,
        "Good to see you!",
        "Рад тебя видеть!",
        3.2
    ),
    entry!(
        73,
        "with-success-checkmark",
        "Green check mark",
        "Зелёная галочка",
        Celebration,
        "Done, check it off!",
        "Готово, ставлю галочку!",
        3.9
    ),
    entry!(
        74,
        "writing-software-code",
        "Pixel code",
        "Пиксельный код",
        Coding,
        "Typing pixel code!",
        "Печатаю пиксельный код!",
        3.9
    ),
    entry!(
        75,
        "pixel-flag-waver",
        "Flag wave",
        "Махать флагом",
        Celebration,
        "Raising our flag!",
        "Поднимаю наш флаг!",
        6.0
    ),
    entry!(
        76,
        "pixel-confetti-stomp",
        "Confetti stomp",
        "Топать с конфетти",
        Celebration,
        "A party on both feet!",
        "Праздник на обе лапки!",
        5.0
    ),
    entry!(
        77,
        "pixel-dumbbell-workout",
        "Dumbbell workout",
        "Тренировка с гантелью",
        Strength,
        "Two more reps!",
        "Ещё два повторения!",
        8.0
    ),
];

/// Draw props and cosmetic effects for one activity. The caller draws its
/// canonical Claude body separately; this function never paints a mascot.
pub fn draw_activity(canvas: &mut Canvas, id: ActivityId, elapsed: f64, facing: f64, gaze: Vec2) {
    if (SCENE_COUNT..ACTIVITY_COUNT).contains(&id.index()) {
        crate::showcase::draw(canvas, id.index(), elapsed, facing, id.duration());
        return;
    }
    let authored = crate::pack_actions::frame(id.index(), elapsed, id.duration());
    if authored.is_some_and(|frame| frame.replace_props) {
        crate::pack_actions::draw(canvas, id.index(), elapsed, facing, id.duration());
        return;
    }
    let id = if id.index() < SCENE_COUNT {
        id
    } else {
        ActivityId(0)
    };
    let (min_x, min_y, max_x, max_y, body_min_x, _body_min_y, body_max_x, body_max_y, cells) =
        scene(id.index());
    let body_cx = (body_min_x + body_max_x) as f64 * 0.5;
    let feet_y = FEET_Y.min(canvas.height as f64 - 1.0);
    // A source grid cell maps to five renderer pixels, matching Claude's
    // canonical pixel unit. Large scenes may only scale down to fit bounds.
    let mut scale = 5.0_f64;
    if max_x > min_x && max_y > min_y {
        let scene_w = (max_x - min_x) as f64 * GRID_UNIT;
        let scene_h = (max_y - min_y) as f64 * GRID_UNIT;
        scale = scale.min(140.0 / scene_w).min(128.0 / scene_h);
        scale = scale.min(FEET_X / ((body_cx - min_x as f64).max(0.5) * GRID_UNIT));
        scale = scale
            .min((canvas.width as f64 - FEET_X) / ((max_x as f64 - body_cx).max(0.5) * GRID_UNIT));
        scale = scale.min(feet_y / ((body_max_y - min_y).max(1) as f64 * GRID_UNIT));
        if max_y > body_max_y {
            scale = scale.min(
                (canvas.height as f64 - feet_y - 1.0) / ((max_y - body_max_y) as f64 * GRID_UNIT),
            );
        }
    }
    if !scale.is_finite() || scale <= 0.0 {
        return;
    }
    let cell_size = GRID_UNIT * scale;
    // Effects use the renderer-owned base mascot's stable bounds, never an
    // imported activity's body dimensions.
    let width = 50.0;
    let height = 62.0;
    let left = FEET_X - width * 0.5;
    let top = feet_y - height;

    let t = crate::render::pose_time(elapsed);
    let duration = id.duration();
    let reveal = (t / 0.26).clamp(0.0, 1.0);
    let close = ((duration - t) / 0.34).clamp(0.0, 1.0);
    let alpha = ((reveal.min(close) * 3.0).ceil() / 3.0 * 255.0).round() as u32;
    let (chunks, remainder) = cells.as_chunks::<8>();
    debug_assert!(remainder.is_empty());
    let suppress_source_props = matches!(
        id.spec().slug,
        "angry-powerful-lightning"
            | "developer-pair-programming-scene"
            | "artboard-2cla3"
            | "malware-detection-window"
            | "reading-data-document"
            | "stealth-ninja-security"
    );
    let floor_lift = (max_y.saturating_sub(body_max_y) as f64 * cell_size).max(0.0);
    for chunk in chunks.iter().filter(|_| !suppress_source_props) {
        let x = chunk[0] as f64;
        let y = chunk[1] as f64;
        let w = chunk[2] as f64;
        let h = chunk[3] as f64;
        let rgb = ((chunk[4] as u32) << 16) | ((chunk[5] as u32) << 8) | chunk[6] as u32;
        let color = (alpha << 24) | rgb;
        let tag = chunk[7];
        let mirror = facing < 0.0;
        let source_x = if mirror { 2.0 * body_cx - x - w } else { x };
        let mut px = FEET_X + (source_x - body_cx) * cell_size;
        let mut py = feet_y - (body_max_y as f64 - y) * cell_size - floor_lift;
        if tag == 1 {
            let dy = if let Some(frame) = authored {
                px += frame.primary_shift.x * UNIT * if mirror { -1.0 } else { 1.0 };
                frame.primary_shift.y * UNIT
            } else {
                match id.spec().slug {
                    "rocket-launch-success" => {
                        -(((t - 0.55).max(0.0) * 7.0) / UNIT).floor().min(2.0) * UNIT
                    }
                    "lifting-heavy-barbell" => {
                        if strength_raised(t) {
                            -UNIT
                        } else {
                            0.0
                        }
                    }
                    "baking-steaming-pie" => {
                        if alt(t, 3.0) {
                            0.0
                        } else {
                            -UNIT
                        }
                    }
                    "planting-small-trees" | "nature-growth-mushrooms" | "growing-pixel-nature" => {
                        if alt(t, 2.0) {
                            0.0
                        } else {
                            -UNIT
                        }
                    }
                    _ => 0.0,
                }
            };
            py += dy;
        }
        canvas.rect(px, py, w * cell_size, h * cell_size, color);
    }
    if alpha < 24 {
        return;
    }
    if authored.is_some() {
        crate::pack_actions::draw(canvas, id.index(), elapsed, facing, id.duration());
    }
    if authored.is_some_and(|frame| frame.replace_effects) {
        return;
    }
    draw_effect(
        canvas,
        EffectContext {
            id,
            group: id.spec().group,
            t,
            alpha,
            facing,
            gaze,
            left,
            top,
            width,
            height,
        },
    );
}

fn scene(index: usize) -> (u8, u8, u8, u8, u8, u8, u8, u8, &'static [u8]) {
    let bytes = SCENE_DATA;
    if bytes.len() < 5 + SCENE_COUNT * 4
        || &bytes[..4] != b"APSP"
        || bytes[4] as usize != SCENE_COUNT
    {
        return (0, 0, 0, 0, 0, 0, 0, 0, &[]);
    }
    let index_at = 5 + index * 4;
    let offset = u32::from_le_bytes(bytes[index_at..index_at + 4].try_into().unwrap()) as usize;
    if offset + 10 > bytes.len() {
        return (0, 0, 0, 0, 0, 0, 0, 0, &[]);
    }
    let min_x = bytes[offset];
    let min_y = bytes[offset + 1];
    let max_x = bytes[offset + 2];
    let max_y = bytes[offset + 3];
    let body_min_x = bytes[offset + 4];
    let body_min_y = bytes[offset + 5];
    let body_max_x = bytes[offset + 6];
    let body_max_y = bytes[offset + 7];
    let count = u16::from_le_bytes([bytes[offset + 8], bytes[offset + 9]]) as usize;
    let start = offset + 10;
    let end = match start.checked_add(count.saturating_mul(8)) {
        Some(end) if end <= bytes.len() => end,
        _ => return (0, 0, 0, 0, 0, 0, 0, 0, &[]),
    };
    (
        min_x,
        min_y,
        max_x,
        max_y,
        body_min_x,
        body_min_y,
        body_max_x,
        body_max_y,
        &bytes[start..end],
    )
}

struct EffectContext {
    id: ActivityId,
    group: ActivityGroup,
    t: f64,
    alpha: u32,
    facing: f64,
    gaze: Vec2,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// Whole-logical-pixel block: position snaps to Claude's 5 px grid and size is
/// counted in logical pixels, so effects share the body's pixel size.
fn cell(canvas: &mut Canvas, x: f64, y: f64, w: f64, h: f64, color: u32) {
    canvas.rect(
        (x / UNIT).round() * UNIT,
        (y / UNIT).round() * UNIT,
        w * UNIT,
        h * UNIT,
        color,
    );
}

fn draw_effect(canvas: &mut Canvas, effect: EffectContext) {
    let EffectContext {
        id,
        group,
        t,
        alpha,
        facing,
        gaze,
        left,
        top,
        width,
        height,
    } = effect;
    // Accents blink on and off at 3 Hz instead of fading smoothly.
    let on = alt(t, 6.0);
    let a = alpha;
    let dir = if facing < 0.0 { -1.0 } else { 1.0 };
    let gy = (gaze.y.clamp(-1.0, 1.0) * 1.0).round();
    let cx = left + width * 0.5;
    let prop = left + width * (if dir > 0.0 { 0.73 } else { 0.27 });
    let sky = (top - 6.0).max(42.0);
    let floor = FEET_Y - 15.0;
    match group {
        ActivityGroup::Food => {
            // Three separate steam puffs step upward above the food prop.
            for n in 0..3 {
                let phase = (t * 1.1 + n as f64 * 0.34).fract();
                let x = prop + ((n as f64 - 1.0) * 2.0 * UNIT);
                let y = floor - 34.0 - phase * 23.0;
                let color = if n % 2 == 0 { 0xD8E4E7 } else { 0xF7F1DE };
                cell(canvas, x, y + gy, 1.0, 1.0, (a << 24) | color);
            }
        }
        ActivityGroup::Nature => {
            // The sprout grows in three whole-pixel steps.
            let steps = ((t * 0.8).fract() * 3.0).floor();
            let stem = 1.0 + steps;
            let base = floor - stem * UNIT;
            cell(canvas, cx, base, 1.0, stem, (a << 24) | 0x27B262);
            cell(canvas, cx - UNIT, base, 1.0, 1.0, (a << 24) | 0x5BEF7E);
            if steps >= 1.0 {
                cell(
                    canvas,
                    cx + UNIT,
                    base + UNIT,
                    1.0,
                    1.0,
                    (a << 24) | 0x169986,
                );
            }
        }
        ActivityGroup::Coding | ActivityGroup::Building => {
            // A blinking pixel cursor and two short strokes of code/assembly.
            let px = prop + dir * 2.0 * UNIT;
            if on {
                cell(
                    canvas,
                    px,
                    floor - 35.0 + gy,
                    1.0,
                    1.0,
                    (a << 24) | 0x51F4A3,
                );
            }
            cell(
                canvas,
                px - UNIT,
                floor - 30.0 + gy,
                2.0,
                1.0,
                (a << 24) | 0x55CFF4,
            );
            cell(
                canvas,
                px,
                floor - 25.0 + gy,
                2.0,
                1.0,
                (a << 24) | 0xFFCC52,
            );
            if group == ActivityGroup::Building {
                let rise = ((t * 1.4).fract() * 3.0).floor();
                cell(
                    canvas,
                    cx,
                    floor - UNIT - rise * UNIT,
                    1.0,
                    1.0,
                    (a << 24) | 0xDA64DD,
                );
            }
        }
        ActivityGroup::Celebration => {
            // Short irregular burst; confetti rises, then falls and fades in steps.
            let cycle = (t * 0.9).fract();
            let fade = ((1.0 - cycle * 0.75) * 3.0).ceil() / 3.0;
            for n in 0..7 {
                let seed = n as f64 * 1.618 + 0.37;
                let x = cx + (seed.sin() * 25.0);
                let y = sky + ((seed * 4.7).fract() * 12.0) + cycle * 18.0;
                let colors = [0xFFFFC431, 0xFF55E233, 0xFFEA3F99, 0xFF55A8FF];
                let c = colors[n % colors.len()];
                cell(
                    canvas,
                    x,
                    y,
                    1.0,
                    1.0,
                    (((alpha as f64 * fade) as u32) << 24) | (c & 0x00FFFFFF),
                );
            }
        }
        ActivityGroup::Error => {
            // A small warning tile: a three-pixel frame with a blinking mark.
            let (x, y) = (prop, sky + 2.0 * UNIT);
            let c = (a << 24) | 0xFF738E;
            cell(canvas, x, y, 3.0, 1.0, c);
            cell(canvas, x, y + 2.0 * UNIT, 3.0, 1.0, c);
            cell(canvas, x, y + UNIT, 1.0, 1.0, c);
            cell(canvas, x + 2.0 * UNIT, y + UNIT, 1.0, 1.0, c);
            if on {
                cell(canvas, x + UNIT, y + UNIT, 1.0, 1.0, c);
            }
        }
        ActivityGroup::Security => {
            // Status lamps blink in a staggered sequence as a harmless prop.
            for n in 0..3 {
                let lit = (t * 2.2 + n as f64 * 0.31).fract() < 0.48;
                let color = if lit {
                    [0x66E879, 0x4FC8FF, 0xFFC431][n]
                } else {
                    0x34545C
                };
                cell(
                    canvas,
                    prop + (n as f64 - 1.0) * 2.0 * UNIT,
                    floor - 20.0,
                    1.0,
                    1.0,
                    (a << 24) | color,
                );
            }
        }
        ActivityGroup::Mood => {
            // Light motion accents; crying scenes get explicitly animated drops.
            let tears = matches!(id.spec().slug, "crying-sad-reaction" | "broken-heart-sad");
            if tears {
                for n in 0..2 {
                    let drop = ((t * 1.3 + n as f64 * 0.5).fract() * 3.0).floor();
                    cell(
                        canvas,
                        cx + (n as f64 * 2.0 - 1.0) * UNIT,
                        top + height * 0.42 + drop * UNIT,
                        1.0,
                        1.0,
                        (a << 24) | 0x3EADFF,
                    );
                }
            } else {
                // The accent hops between two cells instead of vanishing.
                let hop = if alt(t, 2.0) { 23.0 } else { 28.0 };
                cell(
                    canvas,
                    cx + dir * hop,
                    top + height * 0.28 + gy,
                    1.0,
                    1.0,
                    (a << 24) | 0xFFF2A4,
                );
            }
        }
        ActivityGroup::Reflection => {
            // Orbiting thought pixels sit near the upper prop without shifting feet.
            let angle = (t * 4.0).floor() * 0.55;
            let x = cx + angle.cos() * 10.0;
            let y = sky + 15.0 + angle.sin() * 5.0;
            cell(canvas, x, y, 1.0, 1.0, (a << 24) | 0xA88AF4);
            cell(canvas, x - UNIT, y + UNIT, 1.0, 1.0, (a << 24) | 0x55D8B2);
        }
        ActivityGroup::Strength => {
            // A small effort sparkle; prop movement is applied to the imported
            // barbell component and no body/hand/limb pixels are added here.
            let y = floor - if strength_raised(t) { 40.0 } else { 35.0 };
            let x = cx + if alt(t, 2.0) { -UNIT } else { UNIT };
            cell(canvas, x, y, 1.0, 1.0, (a << 24) | 0xFFC431);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_stable_imported_ids_and_appended_procedural_entries() {
        assert_eq!(CATALOG.len(), 78);
        for (index, spec) in CATALOG.iter().enumerate() {
            assert_eq!(spec.id.index(), index);
            assert!((3.0..=8.0).contains(&spec.duration));
            assert!(!spec.slug.is_empty() && !spec.title_ru.is_empty());
            assert!(CATALOG[..index].iter().all(|other| other.slug != spec.slug));
        }
        assert!(ActivityId::new(74).is_some());
        assert!(ActivityId::new(77).is_some());
        assert!(ActivityId::new(78).is_none());
    }

    #[test]
    fn compiled_pack_has_all_well_formed_props_only_scenes() {
        assert_eq!(&SCENE_DATA[..4], b"APSP");
        assert_eq!(SCENE_DATA[4] as usize, SCENE_COUNT);
        for i in 0..SCENE_COUNT {
            let (x0, y0, x1, y1, bx0, by0, bx1, by1, cells) = scene(i);
            assert!(bx1 > bx0 && by1 > by0);
            assert!(x1 <= 64 && y1 <= 64);
            assert!(cells.len() % 8 == 0);
            let (chunks, remainder) = cells.as_chunks::<8>();
            assert!(remainder.is_empty());
            for c in chunks {
                assert!(c[2] > 0 && c[3] > 0);
                assert!(
                    c[2] <= 1 && c[3] <= 1,
                    "scene {i} cell exceeds the 5px source grid"
                );
                assert!(c[7] <= 1);
                assert!(c[0] >= x0 && c[1] >= y0);
                assert!(c[0] + c[2] <= x1 && c[1] + c[3] <= y1);
                let rgb = (u32::from(c[4]) << 16) | (u32::from(c[5]) << 8) | u32::from(c[6]);
                assert_ne!(rgb, 0xD97757, "scene {i} includes imported mascot orange");
                let in_face = c[0] >= bx0 && c[0] < bx1 && c[1] >= by0 && c[1] < by1;
                if in_face {
                    let min = c[4].min(c[5]).min(c[6]);
                    let max = c[4].max(c[5]).max(c[6]);
                    let dark_or_white_face =
                        max <= 90 || min >= 232 || (max - min <= 12 && (max <= 150 || min >= 230));
                    assert!(!dark_or_white_face, "scene {i} includes source face pixels");
                }
            }
        }
    }

    #[test]
    fn activity_layer_never_draws_the_imported_mascot_body_or_face() {
        let mut canvas = Canvas::new(280, 240);
        for (i, spec) in CATALOG.iter().enumerate() {
            let mut has_props = false;
            for phase in 0..=12 {
                let t = spec.duration * f64::from(phase) / 12.0;
                canvas.clear();
                draw_activity(&mut canvas, spec.id, t, 1.0, Vec2::default());
                crate::pack_actions::draw_foreground(&mut canvas, i, t, 1.0, spec.duration);
                assert!(
                    !canvas.pixels.contains(&0xFFD97757),
                    "scene {} drew source body orange at phase {phase}",
                    spec.slug
                );
                has_props |= canvas.pixels.iter().any(|&p| p != 0);
            }
            assert!(has_props, "scene {} has no prop/effect activity", spec.slug);
        }
    }

    #[test]
    fn sleepy_scene_leaves_anticipation_empty_and_adds_zs_only_in_the_sleep_hold() {
        let spec = &CATALOG[5];
        assert_eq!(spec.slug, "artboard-24cla2");
        let mut canvas = Canvas::new(280, 240);
        for (t, expected) in [
            (0.0, false),
            (1.2, false),
            (spec.duration * 0.5, true),
            (spec.duration, false),
        ] {
            canvas.clear();
            draw_activity(&mut canvas, spec.id, t, 1.0, Vec2::default());
            crate::pack_actions::draw_foreground(
                &mut canvas,
                spec.id.index(),
                t,
                1.0,
                spec.duration,
            );
            assert_eq!(canvas.pixels.iter().any(|&px| px != 0), expected, "t={t}");
        }
    }

    #[test]
    fn animated_accents_change_without_moving_the_floor_anchor() {
        let id = ActivityId::new(19).unwrap(); // pie steam
        let mut first = Canvas::new(280, 240);
        let mut second = Canvas::new(280, 240);
        draw_activity(&mut first, id, 1.0, 1.0, Vec2::default());
        draw_activity(&mut second, id, 1.5, 1.0, Vec2::default());
        assert_ne!(first.pixels, second.pixels);
        for i in [0, 19, 44, 57, 66, 72] {
            let mut canvas = Canvas::new(280, 240);
            draw_activity(&mut canvas, ActivityId(i), 1.2, 1.0, Vec2::new(0.4, -0.2));
            assert_eq!(canvas.pixels.len(), 280 * 240);
            assert!(
                canvas.pixels.iter().any(|&p| p != 0),
                "{} should already have a back-layer prop",
                CATALOG[i as usize].slug
            );
        }
    }

    #[test]
    fn animated_greenery_starts_in_the_paw_then_roots_at_the_planter_rim() {
        let spec = &CATALOG[34];
        assert_eq!(spec.slug, "growing-pixel-nature");
        let mut back = Canvas::new(280, 240);
        let mut front = Canvas::new(280, 240);
        let draw = |back: &mut Canvas, front: &mut Canvas, t| {
            back.clear();
            front.clear();
            draw_activity(back, spec.id, t, 1.0, Vec2::new(0.4, -0.2));
            crate::pack_actions::draw_foreground(front, 34, t, 1.0, spec.duration);
        };

        draw(&mut back, &mut front, 1.2);
        assert!(
            back.pixels.iter().all(|&p| p == 0),
            "no stem while the paw carries the planter"
        );
        assert!(
            front.pixels.contains(&0xFFEBA984),
            "the carried planter has an opaque rim"
        );

        draw(&mut back, &mut front, 2.1);
        let x = (FEET_X + 14.5 * UNIT) as usize;
        let rim_row = (FEET_Y - 4.0 * UNIT) as usize;
        assert_eq!(
            back.pixels[(rim_row - 1) * back.width + x],
            0xFF559A72,
            "the stem touches the rim"
        );
        assert_eq!(
            front.pixels[rim_row * front.width + x],
            0xFFEBA984,
            "the rim stays at the planted support"
        );
        assert_eq!(
            back.pixels[rim_row * back.width + x],
            0,
            "the stem does not sink through the rim"
        );
    }

    #[test]
    fn every_catalog_scene_has_multiple_held_poses_and_clears_both_prop_layers() {
        use std::hash::{Hash, Hasher};
        let mut renderer = crate::render::Renderer::new().unwrap();
        for spec in &CATALOG {
            let mut pet = crate::engine::Pet::new(1, crate::engine::Skin::Claude, Vec2::default());
            pet.state = crate::engine::State::Activity;
            pet.activity = Some(spec.id);
            pet.time = 1.0;
            let mut poses = std::collections::BTreeSet::new();
            for sample in 1..12 {
                pet.state_time = spec.duration * sample as f64 / 12.0;
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                renderer.frame(&pet, false).pixels.hash(&mut hash);
                poses.insert(hash.finish());
            }
            assert!(
                poses.len() >= 3,
                "{} has too few genuine poses: {}",
                spec.slug,
                poses.len()
            );
            let mut props = Canvas::new(280, 240);
            draw_activity(
                &mut props,
                spec.id,
                spec.duration + 0.1,
                1.0,
                Vec2::default(),
            );
            crate::pack_actions::draw_foreground(
                &mut props,
                spec.id.index(),
                spec.duration + 0.1,
                1.0,
                spec.duration,
            );
            assert!(
                props.pixels.iter().all(|p| *p == 0),
                "{} leaves props after ending",
                spec.slug
            );
        }
    }
}
