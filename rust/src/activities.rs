//! Catalog of timed activities and their dispatch to authored animations.
//!
//! Scenes 0..75 are drawn by their timelines in `pack_actions`, the three
//! extra scenes by `showcase`. Everything is procedural pixel art; the app
//! loads no image files.

use crate::render::Canvas;
use crate::Vec2;

const SCENE_COUNT: usize = 75;
const ACTIVITY_COUNT: usize = 78;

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
    /// The scene that took this one in, if it was merged into another.
    pub fn retired_into(self) -> Option<Self> {
        MERGED
            .iter()
            .find(|(_, absorbed)| absorbed.contains(&self.0))
            .map(|&(scene, _)| Self(scene))
    }
    /// The scene to play when this one is asked for: itself, or the one that
    /// took it in. Old menu commands and slugs keep working this way.
    pub fn shown(self) -> Self {
        self.retired_into().unwrap_or(self)
    }
    /// The scene to play for a slug, also for the slug of a merged scene.
    pub fn from_slug(slug: &str) -> Option<Self> {
        let spec = CATALOG.iter().find(|spec| spec.slug == slug)?;
        Some(spec.id.shown())
    }
}

/// Scenes that were redrawn, each with the scenes that were merged into it.
/// The merged ones keep their IDs and slugs, but nothing offers or picks them.
/// `docs/reforge.md` has the same table with the names.
const MERGED: &[(u8, &[u8])] = &[
    (0, &[29, 31]),
    (2, &[15, 17, 40]),
    (7, &[32]),
    (13, &[70]),
    (20, &[23, 45]),
    (21, &[24, 47]),
    (25, &[46, 57]),
    (27, &[55]),
    (34, &[9, 51]),
    (38, &[16, 66, 67]),
    (42, &[52]),
    (44, &[77]),
    (54, &[36, 53]),
    (60, &[41]),
    (61, &[5]),
    (64, &[11, 48]),
    (68, &[71]),
    (73, &[3, 69]),
    (74, &[10, 49, 65]),
    (75, &[63]),
    (76, &[4, 14, 35]),
];

/// The scenes that can be seen and chosen, in the order of the catalog.
pub fn visible() -> impl Iterator<Item = &'static ActivitySpec> + Clone {
    CATALOG
        .iter()
        .filter(|spec| spec.id.retired_into().is_none())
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
    /// Short cosmetic bubble text. It describes the scene, never a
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
    /// The scenes that were merged into this one.
    pub fn absorbed(&self) -> impl Iterator<Item = &'static ActivitySpec> + '_ {
        CATALOG
            .iter()
            .filter(|spec| spec.id.retired_into() == Some(self.id))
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

/// Stable IDs: 75 authored scenes, followed by the three showcase activities.
pub const CATALOG: [ActivitySpec; ACTIVITY_COUNT] = [
    entry!(
        0,
        "angry-at-laptop",
        "Angry laptop",
        "Сердитый ноутбук",
        Coding,
        "Why won't you work?!",
        "Почему ты не работаешь?!",
        7.4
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
        "Wizard",
        "Волшебник",
        Mood,
        "And now, a trick!",
        "А сейчас будет фокус!",
        7.4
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
        "Ready for the worst!",
        "Готов к худшему!",
        7.0
    ),
    entry!(
        7,
        "artboard-25cla",
        "Dash",
        "Рывок",
        Strength,
        "On your marks... wait, my eyes!",
        "На старт... стойте, а глаза?",
        6.7
    ),
    entry!(
        8,
        "artboard-25cla2",
        "Video game",
        "Видеоигра",
        Coding,
        "Jump! Jump! Ju... oops.",
        "Прыг! Прыг! Пры... ой.",
        6.9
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
        "Ghost costume",
        "Костюм привидения",
        Mood,
        "Boo! Is it scary?",
        "Бу! Страшно?",
        6.9
    ),
    entry!(
        13,
        "artboard-3cla",
        "Chatterbox",
        "Болтун",
        Coding,
        "Bla-bla, and then, bla-bla...",
        "Бла-бла, а потом ещё бла-бла...",
        6.7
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
        "Stop. Once more, without the crash.",
        "Стоп. Ещё раз, но без вазы на полу.",
        7.0
    ),
    entry!(
        19,
        "baking-steaming-pie",
        "Pie",
        "Пирог",
        Food,
        "Only one slice. A small one.",
        "Только один кусочек. Маленький.",
        6.9
    ),
    entry!(
        20,
        "broken-heart-sad",
        "Broken heart",
        "Разбитое сердце",
        Mood,
        "A bandage helps too!",
        "Пластырь тоже помогает!",
        7.0
    ),
    entry!(
        21,
        "building-colorful-blocks",
        "Building blocks",
        "Кубики",
        Building,
        "Nobody breathe. The roof is next.",
        "Не дышать. Осталась крыша.",
        7.0
    ),
    entry!(
        22,
        "confusion-spiral-pixel",
        "Tangle of thoughts",
        "Клубок мыслей",
        Reflection,
        "Everything is tangled... wait!",
        "Всё запуталось... хотя стоп!",
        6.7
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
        "Detective",
        "Сыщик",
        Coding,
        "Somewhere here there's a bug...",
        "Где-то здесь жучок...",
        6.6
    ),
    entry!(
        26,
        "developer-pair-programming-scene",
        "Pair programming",
        "Парное программирование",
        Coding,
        "Let me explain this to the duck.",
        "Сейчас объясню это утке.",
        6.9
    ),
    entry!(
        27,
        "disconnected-plug-pixel",
        "Plug and socket",
        "Вилка и розетка",
        Coding,
        "One more step... just one!",
        "Ещё чуть-чуть... всего шаг!",
        7.0
    ),
    entry!(
        28,
        "dizzy-failed-state",
        "Pirouette",
        "Пируэт",
        Error,
        "Perfect! Floor, stand still.",
        "Идеально! Пол, стой смирно.",
        6.9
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
        "Globe",
        "Глобус",
        Reflection,
        "Spin, little planet!",
        "Крутись, планетка!",
        7.0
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
        "This is fine.",
        "Всё нормально.",
        7.2
    ),
    entry!(
        34,
        "growing-pixel-nature",
        "Growing a plant",
        "Росток",
        Nature,
        "It only grows when I do not look.",
        "Растёт, только когда не смотришь.",
        7.0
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
        "Come here, little leaf!",
        "Иди сюда, листик!",
        7.0
    ),
    entry!(
        38,
        "idea-lightbulb-pixel",
        "Light bulb idea",
        "Лампочка идеи",
        Reflection,
        "One tap and it lights up!",
        "Стукнул разок — и горит!",
        6.6
    ),
    entry!(
        39,
        "in-constant-loop",
        "Headphones",
        "Наушники",
        Mood,
        "My foot's tapping along!",
        "Лапка сама отбивает ритм!",
        7.2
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
        "It depends",
        "Как посмотреть",
        Reflection,
        "Yes. No. It depends.",
        "Да. Нет. Как посмотреть.",
        6.9
    ),
    entry!(
        43,
        "lab-science-testing",
        "Laboratory",
        "Лаборатория",
        Building,
        "Hm. It is copying me.",
        "Хм. Оно меня передразнивает.",
        6.9
    ),
    entry!(
        44,
        "lifting-heavy-barbell",
        "Barbell",
        "Штанга",
        Strength,
        "One... two... and lift!",
        "Раз... два... взяли!",
        7.6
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
        "Mushroom trampoline",
        "Гриб-батут",
        Nature,
        "Higher! Even higher!",
        "Выше! Ещё выше!",
        6.9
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
        "Pop-up book",
        "Книжка-раскладушка",
        Coding,
        "Page two is better not seen!",
        "Вторую страницу лучше не видеть!",
        6.9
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
        "Repair",
        "Ремонт",
        Building,
        "Three leaks, two hands. And a head!",
        "Три течи, две руки. И голова!",
        7.0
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
        "Rocket launch",
        "Запуск ракеты",
        Celebration,
        "Three lamps, and hold on tight!",
        "Три лампочки — и держись!",
        7.2
    ),
    entry!(
        59,
        "secure-access-padlock",
        "Padlock and key",
        "Замок и ключ",
        Security,
        "Occupied? In a padlock?",
        "Занято? В замке?",
        7.0
    ),
    entry!(
        60,
        "server-stack-pixel",
        "Server stack",
        "Стойка серверов",
        Security,
        "There, there. All green again.",
        "Ну-ну. Опять зелёный.",
        7.0
    ),
    entry!(
        61,
        "sleeping-soundly",
        "Deep sleep",
        "Крепкий сон",
        Mood,
        "Wake me up. Try it.",
        "Разбудите меня. Попробуйте.",
        7.0
    ),
    entry!(
        62,
        "stealth-ninja-security",
        "Ninja",
        "Ниндзя",
        Security,
        "Freeze... and vanish!",
        "Замри... и исчезни!",
        7.0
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
        "Error window",
        "Окно с ошибкой",
        Error,
        "Where did that button go?",
        "Куда делась эта кнопка?",
        6.6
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
        "Treasure map",
        "Карта сокровищ",
        Reflection,
        "The treasure must be near.",
        "Клад где-то рядом.",
        7.0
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
        "Welcome sign",
        "Табличка",
        Celebration,
        "Good to see you! My arm is tired.",
        "Рад видеть! Рука устала.",
        6.3
    ),
    entry!(
        73,
        "with-success-checkmark",
        "Green check mark",
        "Зелёная галочка",
        Celebration,
        "Done! And now the slide.",
        "Готово! А теперь с горки.",
        6.9
    ),
    entry!(
        74,
        "writing-software-code",
        "Writing code",
        "Пишет код",
        Coding,
        "Ten lines. Almost there!",
        "Десять строк. Почти готово!",
        6.9
    ),
    entry!(
        75,
        "pixel-flag-waver",
        "Flag",
        "Флаг",
        Celebration,
        "A little wind, please.",
        "Мне бы немного ветра.",
        7.0
    ),
    entry!(
        76,
        "pixel-confetti-stomp",
        "Confetti party",
        "Праздник с конфетти",
        Celebration,
        "The party buried me!",
        "Праздник накрыл с головой!",
        7.0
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
pub fn draw_activity(canvas: &mut Canvas, id: ActivityId, elapsed: f64, facing: f64, _gaze: Vec2) {
    if (SCENE_COUNT..ACTIVITY_COUNT).contains(&id.index()) {
        crate::showcase::draw(canvas, id.index(), elapsed, facing, id.duration());
        return;
    }
    // Every scene is drawn by its authored timeline in `pack_actions`.
    crate::pack_actions::draw(canvas, id.index(), elapsed, facing, id.duration());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FEET_X, FEET_Y, UNIT};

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
    fn every_scene_is_either_visible_or_merged_into_a_visible_one() {
        let shown: Vec<_> = visible().map(|spec| spec.id).collect();
        assert_eq!(shown.len(), 41);
        let merged: Vec<_> = MERGED.iter().flat_map(|(_, absorbed)| *absorbed).collect();
        assert_eq!(merged.len(), 37);
        for spec in &CATALOG {
            let times = merged.iter().filter(|&&&id| id == spec.id.0).count();
            assert_eq!(
                times,
                usize::from(!shown.contains(&spec.id)),
                "{}",
                spec.slug
            );
            assert!(shown.contains(&spec.id.shown()), "{}", spec.slug);
            assert_eq!(ActivityId::from_slug(spec.slug), Some(spec.id.shown()));
            assert_eq!(spec.id.retired_into().is_some(), spec.id.shown() != spec.id);
        }
        assert_eq!(
            visible().map(|spec| spec.absorbed().count()).sum::<usize>(),
            37
        );
        assert_eq!(ActivityId::from_slug("no-such-scene"), None);
    }

    #[test]
    fn activity_layer_never_draws_a_mascot_body_or_face() {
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
    fn back_layer_props_are_there_early() {
        for i in [0, 44, 57, 66, 72] {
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
