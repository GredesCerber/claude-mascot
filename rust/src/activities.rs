//! Catalog of timed activities. `rig::scenes` draws them. Everything is
//! procedural pixel art; the app loads no image files.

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

/// How far a scene reaches along the floor, behind the pet and ahead of it, in
/// pixels at 100%. Measured on the pictures at the height of a friend's body;
/// a few sparks may go farther. `rig::scenes::tests` compares it with them.
#[rustfmt::skip]
const REACH: &[(u8, u8, u8)] = &[
    (0, 67, 43), (1, 40, 57), (2, 54, 56), (6, 73, 79), (7, 76, 90), (8, 79, 121),
    (12, 103, 129), (13, 82, 81), (18, 118, 111), (19, 48, 113), (20, 63, 62), (21, 93, 88),
    (22, 79, 99), (25, 43, 119), (26, 38, 103), (27, 43, 129), (28, 50, 81), (30, 41, 115),
    (33, 124, 123), (34, 48, 83), (37, 69, 50), (38, 39, 48), (39, 45, 84), (42, 87, 115),
    (43, 61, 119), (44, 124, 123), (50, 38, 110), (54, 68, 117), (56, 62, 89), (58, 92, 114),
    (59, 64, 110), (60, 38, 109), (61, 38, 140), (62, 141, 124), (64, 76, 124), (68, 111, 100),
    (72, 43, 96), (73, 116, 60), (74, 86, 127), (75, 51, 41), (76, 64, 69),
];

/// The floor a scene takes: behind the pet and ahead of it, at 100%.
pub fn reach(id: ActivityId) -> (f64, f64) {
    let id = id.shown();
    REACH
        .iter()
        .find(|&&(scene, ..)| scene == id.0)
        .map_or((38.0, 38.0), |&(_, behind, ahead)| {
            (behind.into(), ahead.into())
        })
}

/// All that there is to see of a scene, also over the heads of friends: behind
/// the pet, ahead of it and above its feet, in pixels at 100%. One moment in
/// twenty may be larger. Compared with the pictures like `REACH`.
#[rustfmt::skip]
const EXTENT: &[(u8, u8, u8, u8)] = &[
    (0, 66, 75, 83), (1, 41, 61, 173), (2, 52, 83, 188), (6, 74, 129, 108), (7, 74, 95, 75),
    (8, 81, 119, 107), (12, 101, 127, 151), (13, 80, 79, 134), (18, 125, 111, 114),
    (19, 46, 113, 86), (20, 63, 62, 100), (21, 96, 87, 197), (22, 77, 104, 146), (25, 44, 138, 127),
    (26, 99, 101, 136), (27, 138, 131, 86), (28, 51, 85, 88), (30, 110, 113, 215),
    (33, 122, 125, 100), (34, 54, 91, 143), (37, 85, 115, 162), (38, 56, 71, 130),
    (39, 99, 100, 148), (42, 91, 119, 131), (43, 66, 119, 79), (44, 122, 121, 116),
    (50, 40, 114, 195), (54, 70, 117, 82), (56, 60, 87, 100), (58, 92, 114, 191),
    (59, 71, 115, 150), (60, 40, 117, 155), (61, 44, 138, 75), (62, 139, 123, 95),
    (64, 74, 122, 157), (68, 111, 100, 99), (72, 43, 100, 151), (73, 119, 107, 147),
    (74, 84, 125, 131), (75, 54, 46, 158), (76, 84, 135, 214),
];

pub(crate) fn extent(id: ActivityId) -> (f64, f64, f64) {
    let id = id.shown();
    EXTENT
        .iter()
        .find(|row| row.0 == id.0)
        .map_or((38.0, 38.0, 63.0), |&(_, behind, ahead, high)| {
            (behind.into(), ahead.into(), high.into())
        })
}

/// What a friend does who watches a scene; `rig::scenes::audience` draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Toasts one over the fire.
    Marshmallow,
    Cheer,
    Groove,
    Applause,
    Worry,
    Sniff,
    Hush,
    /// A card with a mark, 3 to 10, for a throw of the user's.
    Mark(u8),
    /// Counts down from 1 to 10, a card a second.
    Count(u8),
    /// Rockets, sparklers or a cracker.
    Firework(u8),
    // At a window of the user's, see `rig::scenes::windows`.
    /// Leafs through a folder.
    Leaf,
    /// Head first into a folder.
    Dive,
    /// Reads along: does not get it, laughs, falls asleep.
    Read(u8),
    Magnify,
    Knock,
    Polish,
    /// The window is gone.
    Startle,
    // On an icon of the desktop, see `rig::scenes::{bin, flap, icons}`.
    /// In the recycle bin: rummages; finds it empty; looks what has been
    /// thrown away. 3 and 4 are the first two through a door in its front, for
    /// a bin with no room above it. 5 is before such a one, too: it knocks, and
    /// something comes out.
    Bin(u8),
    /// On a folder: peeps in and pulls something out; gets stuck; hides. 3 is
    /// before one that has no room above it, and so is 4: a paper plane.
    Flap(u8),
    /// Knocks at a program.
    Door,
    /// Pushes an icon with its shoulder.
    Nudge,
    /// Measures something new.
    Measure,
    // What the computer does, see `rig::scenes::computer`.
    /// To music: with headphones, as a conductor, on an air guitar.
    Listen(u8),
    /// A cuckoo that calls so many times, 1 to 12.
    Cuckoo(u8),
    /// The battery is nearly empty.
    Drained,
    /// The charger is in.
    Charged,
    /// The user is back.
    Welcome,
    // At the edge of a window, on one that moves, and with the mouse, see
    // `rig::scenes::edges`.
    /// On a window that is being dragged: on a board; flat, holding on.
    Surf(u8),
    /// The window has been shaken.
    Dizzy,
    /// The mouse lies there: pokes it with a stick; leans on it. 2 is below one
    /// that lies too high: it jumps for it.
    Pointer(u8),
    /// Goes behind the edge of a window: peeps round it; waves from there.
    Hide(u8),
}

impl Answer {
    pub const ALL: [Self; 55] = [
        Self::Marshmallow,
        Self::Cheer,
        Self::Groove,
        Self::Applause,
        Self::Worry,
        Self::Sniff,
        Self::Hush,
        Self::Mark(3),
        Self::Mark(7),
        Self::Mark(10),
        Self::Count(3),
        Self::Count(10),
        Self::Firework(0),
        Self::Firework(1),
        Self::Firework(2),
        Self::Leaf,
        Self::Dive,
        Self::Read(0),
        Self::Read(1),
        Self::Read(2),
        Self::Magnify,
        Self::Knock,
        Self::Polish,
        Self::Startle,
        Self::Bin(0),
        Self::Bin(1),
        Self::Bin(2),
        Self::Bin(3),
        Self::Bin(4),
        Self::Bin(5),
        Self::Flap(0),
        Self::Flap(1),
        Self::Flap(2),
        Self::Flap(3),
        Self::Flap(4),
        Self::Door,
        Self::Nudge,
        Self::Measure,
        Self::Listen(0),
        Self::Listen(1),
        Self::Listen(2),
        Self::Cuckoo(1),
        Self::Cuckoo(3),
        Self::Cuckoo(12),
        Self::Drained,
        Self::Charged,
        Self::Welcome,
        Self::Surf(0),
        Self::Surf(1),
        Self::Dizzy,
        Self::Pointer(0),
        Self::Pointer(1),
        Self::Pointer(2),
        Self::Hide(0),
        Self::Hide(1),
    ];

    /// To a scene that asks for one. The others are only looked at.
    pub fn to(scene: ActivityId) -> Option<Self> {
        Some(match scene.shown().0 {
            33 => Self::Marshmallow,
            7 | 8 | 21 | 44 | 73 | 75 => Self::Cheer,
            39 | 76 => Self::Groove,
            2 | 6 | 12 | 30 | 34 | 38 | 43 | 58 | 62 => Self::Applause,
            0 | 20 | 22 | 27 | 28 | 64 => Self::Worry,
            1 | 19 | 50 => Self::Sniff,
            54 | 61 => Self::Hush,
            _ => return None,
        })
    }

    /// When there is something to answer: seconds into the scene.
    pub fn cue(scene: ActivityId) -> f64 {
        match scene.shown().0 {
            // The barbell goes up at last.
            44 => 2.9,
            // The trick goes wrong first, and then there is a flower.
            2 => 4.1,
            // Lift-off.
            58 => 3.2,
            // It shines for good.
            38 => 3.9,
            // Something climbs out of the flask.
            43 => 1.9,
            // The camera looks the other way.
            62 => 3.6,
            // Here comes the wind.
            75 => 2.2,
            // The pirouette begins to stagger.
            28 => 3.4,
            _ => 0.9,
        }
    }

    pub const fn duration(self) -> f64 {
        match self {
            Self::Marshmallow => 5.0,
            Self::Cheer => 3.6,
            Self::Groove => 4.4,
            Self::Applause => 3.3,
            Self::Worry => 3.7,
            Self::Sniff => 3.9,
            Self::Hush => 3.4,
            Self::Mark(_) => 2.8,
            Self::Count(from) => from as f64,
            Self::Firework(_) => 6.0,
            Self::Leaf => 6.6,
            Self::Dive => 5.8,
            Self::Read(_) => 6.4,
            Self::Magnify => 6.0,
            Self::Knock => 5.0,
            Self::Polish => 5.8,
            Self::Startle => 2.8,
            Self::Bin(0 | 3) => 8.0,
            Self::Bin(1 | 4) => 6.0,
            Self::Bin(5) => 7.0,
            Self::Bin(_) => 5.0,
            Self::Flap(_) => 7.0,
            Self::Door => 6.0,
            Self::Nudge => 5.0,
            Self::Measure => 6.0,
            Self::Listen(_) => 8.0,
            Self::Cuckoo(calls) => 2.4 + 0.8 * calls as f64,
            Self::Drained => 7.0,
            Self::Charged => 5.0,
            Self::Welcome => 4.0,
            Self::Surf(_) => 8.0,
            Self::Dizzy => 4.0,
            Self::Pointer(_) => 7.0,
            Self::Hide(_) => 9.0,
        }
    }
}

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

/// Stable IDs, also of the scenes that were merged into others.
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
    fn every_visible_scene_has_several_poses() {
        use std::hash::{Hash, Hasher};
        let mut renderer = crate::render::Renderer::new().unwrap();
        for spec in visible() {
            let at = crate::Vec2::default();
            let mut pet = crate::engine::Pet::new(1, crate::engine::Skin::Claude, at);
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
        }
    }
}
