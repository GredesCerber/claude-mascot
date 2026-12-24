//! Short scene-specific dialogue in both languages. Indices match the stable
//! activity catalog.
use crate::activities::ActivityId;

/// When each line of a scene is said, from and to, in seconds of the scene: a
/// line belongs to what the picture shows. Merged scenes have none, they are
/// never played. A new scene needs its moments here, a test asks for them.
#[rustfmt::skip]
const MOMENTS: &[(u8, [(f64, f64); 4])] = &[
    (0, [(3.35, 5.0), (4.1, 5.2), (5.3, 6.7), (5.8, 7.3)]),
    (1, [(0.5, 2.2), (1.2, 2.5), (0.5, 2.2), (2.25, 4.0)]),
    (2, [(0.7, 2.0), (1.05, 2.6), (4.4, 5.5), (5.0, 6.5)]),
    (6, [(0.6, 2.4), (2.3, 3.6), (3.3, 5.2), (5.95, 7.3)]),
    (7, [(0.5, 1.6), (3.0, 4.6), (4.0, 5.4), (4.4, 6.0)]),
    (8, [(2.4, 4.4), (3.7, 5.6), (4.4, 6.1), (5.0, 6.4)]),
    (12, [(1.7, 3.4), (5.3, 6.8), (4.2, 5.6), (5.1, 6.6)]),
    (13, [(1.0, 3.0), (3.4, 5.0), (4.3, 5.8), (5.8, 7.2)]),
    (18, [(2.6, 4.6), (4.9, 6.4), (4.5, 6.2), (5.5, 7.0)]),
    (19, [(1.9, 3.9), (0.9, 2.7), (4.3, 5.7), (5.6, 7.0)]),
    (20, [(5.0, 6.6), (1.6, 3.5), (3.8, 5.4), (5.5, 7.0)]),
    (21, [(2.0, 3.6), (4.7, 6.0), (5.2, 6.5), (5.3, 6.5)]),
    (22, [(0.8, 2.8), (2.2, 4.0), (4.4, 6.0), (5.75, 7.2)]),
    (25, [(1.1, 2.9), (2.75, 4.2), (3.7, 5.0), (5.0, 6.3)]),
    (26, [(0.7, 2.6), (3.0, 4.8), (4.2, 6.0), (5.4, 6.9)]),
    (27, [(2.0, 3.8), (2.8, 4.4), (4.25, 5.6), (5.2, 6.6)]),
    (28, [(2.5, 4.3), (4.4, 6.0), (4.8, 6.3), (6.1, 7.5)]),
    (30, [(1.3, 3.0), (3.5, 5.2), (4.6, 6.4), (5.4, 6.8)]),
    (33, [(2.2, 4.2), (4.0, 5.9), (5.7, 7.2), (5.8, 7.3)]),
    (34, [(3.9, 5.4), (4.4, 5.6), (5.2, 6.9), (5.4, 6.9)]),
    (37, [(1.2, 3.0), (5.1, 6.6), (5.7, 7.2), (6.1, 7.5)]),
    (38, [(4.3, 5.8), (2.6, 4.0), (3.2, 4.4), (4.5, 6.0)]),
    (39, [(2.4, 4.3), (1.6, 3.6), (4.0, 5.6), (6.35, 7.6)]),
    (42, [(2.2, 4.0), (5.5, 7.0), (4.7, 6.0), (3.2, 5.0)]),
    (43, [(3.2, 5.0), (3.75, 5.2), (4.4, 5.8), (5.0, 6.4)]),
    (44, [(3.5, 4.9), (2.6, 4.2), (4.6, 6.4), (4.9, 6.6)]),
    (50, [(1.3, 3.0), (5.0, 6.4), (5.2, 6.7), (5.4, 6.9)]),
    (54, [(2.8, 4.6), (4.4, 5.8), (4.75, 6.2), (2.5, 4.3)]),
    (56, [(3.25, 4.5), (3.6, 4.9), (4.3, 5.6), (5.5, 7.0)]),
    (58, [(1.4, 3.0), (2.4, 4.0), (2.95, 4.4), (4.6, 6.2)]),
    (59, [(2.4, 4.0), (3.0, 4.6), (5.6, 7.0), (4.9, 6.3)]),
    (60, [(1.9, 3.8), (4.0, 5.6), (4.4, 6.0), (5.0, 6.6)]),
    (61, [(0.9, 2.8), (5.3, 6.6), (6.0, 7.3), (3.1, 4.9)]),
    (62, [(3.3, 4.6), (2.4, 4.0), (1.4, 3.2), (4.9, 6.4)]),
    (64, [(3.9, 5.2), (2.0, 3.8), (4.4, 5.6), (5.3, 6.7)]),
    (68, [(0.9, 2.8), (2.6, 4.2), (3.6, 5.4), (5.1, 6.7)]),
    (72, [(2.0, 3.9), (3.5, 5.2), (4.4, 5.7), (5.0, 6.3)]),
    (73, [(2.0, 3.8), (1.7, 3.0), (3.7, 5.3), (5.0, 6.5)]),
    (74, [(2.5, 4.3), (4.2, 5.4), (5.4, 6.7), (5.6, 7.0)]),
    (75, [(1.2, 2.9), (4.2, 5.5), (5.7, 7.0), (6.0, 7.4)]),
    (76, [(4.7, 6.2), (1.2, 2.4), (5.4, 6.7), (4.55, 5.55)]),
];

/// From when to when the line is said, in seconds of the scene.
pub fn moment(scene: ActivityId, line: usize) -> Option<(f64, f64)> {
    let (_, lines) = MOMENTS
        .iter()
        .find(|(id, _)| usize::from(*id) == scene.index())?;
    lines.get(line).copied()
}

pub const ACTIVITY_LINES: [&[&str]; 78] = [
    // angry-at-laptop
    &[
        "Почему ты не работаешь?!",
        "Печатать сильнее не помогло.",
        "Стоило отвернуться, и всё прошло.",
        "Мы помирились. На сегодня.",
    ],
    // angry-pixel-coffee
    &[
        "Кофе поможет проснуться!",
        "Глоточек для бодрости",
        "Без кофе лапки не те",
        "Вот теперь я проснулся",
    ],
    // angry-powerful-lightning
    &[
        "А сейчас будет фокус!",
        "Абра... кадабра?",
        "Почти получилось",
        "Та-дам! Цветочек!",
    ],
    // api-success-pixel
    &[
        "Нарисую ответ API!",
        "Ответ в моём окошке готов",
        "Галочка на макете!",
        "Красиво получилось",
    ],
    // artboard-24cla
    &[
        "Устрою маленький праздник!",
        "Мой маленький праздник",
        "Ура, золотой момент!",
        "Надо это отметить",
    ],
    // artboard-24cla2
    &[
        "Немного отдыха...",
        "Ещё пять минуточек",
        "Глазки закрываются",
        "Я только прикрою глаза",
    ],
    // artboard-24cla3
    &[
        "Готов к худшему!",
        "И это было худшее?",
        "Снег на лице не считается.",
        "Снежинка попалась тяжёлая.",
    ],
    // artboard-25cla
    &[
        "На старт... внимание...",
        "Глаза отстали.",
        "Один поймал!",
        "Всё снова на месте.",
    ],
    // artboard-25cla2
    &[
        "Прыг! Прыг! Пры... ой.",
        "Прыжок был. Только не у героя.",
        "Кнопку, оказывается, тоже надо жать.",
        "Осталось две жизни. Хватит.",
    ],
    // artboard-25cla3
    &[
        "Растёт мой сад!",
        "Вот мой маленький сад",
        "Полюбуюсь росточками",
        "Зелени много не бывает",
    ],
    // artboard-2cla
    &[
        "Соберу диаграмму!",
        "Столбик сюда, столбик туда",
        "Красивый график вышел",
        "Люблю ровные диаграммы",
    ],
    // artboard-2cla2
    &[
        "Ой, пиксельная ошибка!",
        "Ой, значок покраснел",
        "Вот это поворот",
        "Такой крестик мне не нравится",
    ],
    // artboard-2cla3
    &[
        "Бу! Страшно?",
        "Напугал сам себя.",
        "Кто это был в зеркале?",
        "Это же я. Привет, я.",
    ],
    // artboard-3cla
    &[
        "Бла-бла, а потом ещё бла-бла...",
        "Наговорил лишнего.",
        "Слова бывают тяжёлыми.",
        "Давай немного помолчим.",
    ],
    // artboard-3cla2
    &[
        "Искры летят!",
        "Вот это искорки!",
        "Салют для крабика",
        "Не дотянуться до искры",
    ],
    // artboard-3cla3
    &[
        "Подумаю над идеей!",
        "Лучик подсказал идею",
        "Кажется, что-то придумалось",
        "Светлая мысль!",
    ],
    // artboard-4cla
    &[
        "Берегу эту идею!",
        "Идея прямо в сердечке",
        "Держу бережно",
        "Вот это мне по душе",
    ],
    // artboard-4cla2
    &[
        "Пиксели кружатся!",
        "Куда все пиксели побежали?",
        "Какой переполох!",
        "Сейчас бы всё это собрать",
    ],
    // artboard-4cla3
    &[
        "Стоп. Ещё раз, но без вазы на полу.",
        "Вазу лучше отодвинуть.",
        "Отмотал назад.",
        "Никто ничего не видел.",
    ],
    // baking-steaming-pie
    &[
        "Только один кусочек. Маленький.",
        "Пахнет хорошей идеей.",
        "Остальному было одиноко.",
        "Извините. Это пирог.",
    ],
    // broken-heart-sad
    &[
        "Пластырь тоже помогает!",
        "Сердечко… треснуло",
        "Сейчас сложу половинки.",
        "Как новое, только с пластырем!",
    ],
    // building-colorful-blocks
    &[
        "Не дышать. Осталась крыша.",
        "Рухнуло... аккуратно?",
        "Так и было задумано. Честно.",
        "Башню я перенёс. Сам.",
    ],
    // confusion-spiral-pixel
    &[
        "Всё запуталось... хотя стоп!",
        "Потянул за одну ниточку.",
        "И это вся мысль?",
        "Меня осенило. Прямо по голове.",
    ],
    // crying-sad-reaction
    &[
        "Слёзы скоро высохнут.",
        "Что-то загрустил",
        "Посижу тихонечко",
        "Сейчас выдохну и пройдёт",
    ],
    // data-blocks-pixel
    &[
        "Разложу блоки по местам!",
        "Каждому блоку своё место",
        "Навожу порядок в кубиках",
        "Вот так гораздо понятнее",
    ],
    // debugging-system-bugs
    &[
        "Где-то здесь жучок...",
        "Ага, вот ты где!",
        "Под шляпу его!",
        "Эй, моя шляпа!",
    ],
    // developer-pair-programming-scene
    &[
        "Сейчас объясню это утке.",
        "Вот тут у нас... ой. ОЙ!",
        "Утка, ты гений.",
        "Кажется, она знала с самого начала.",
    ],
    // disconnected-plug-pixel
    &[
        "Ещё чуть-чуть... всего шаг!",
        "Опять провод короткий.",
        "Ой. Я же на нём стою.",
        "И стал свет.",
    ],
    // dizzy-failed-state
    &[
        "Идеально! Пол, стой смирно.",
        "Кто наклонил комнату?",
        "Пять оборотов и четыре звезды.",
        "Одна звезда теперь моя.",
    ],
    // error-state-pixel
    &[
        "Ой, что-то пошло не так!",
        "Розовый значок удивил",
        "Упс, ещё одна попытка",
        "Так, спокойно, разберёмся",
    ],
    // examining-green-globe
    &[
        "Крутись, планетка!",
        "Там кто-то живёт.",
        "А кто крутит нашу?",
        "Эй, там, наверху!",
    ],
    // failed-process-error
    &[
        "Попробую ещё раз!",
        "Первая попытка не считается",
        "В этот раз получится",
        "Ничего, начинаю заново",
    ],
    // fast-performance-trail
    &[
        "Быстро-быстро!",
        "Только лапки мелькают",
        "Попробуй догони!",
        "Вот это разгон",
    ],
    // fine-under-pressure
    &[
        "Всё нормально.",
        "Всё горит. Зато чай удался.",
        "Один взгляд, и огонь передумал.",
        "Спокойствие тоже огнетушитель.",
    ],
    // growing-pixel-nature
    &[
        "Растёт, только когда не смотришь.",
        "Я не смотрю. Расти давай.",
        "Вода, терпение и одна хитрость.",
        "У него мои глаза!",
    ],
    // happy-pixel-celebrating
    &[
        "Ура, получилось!",
        "Получилось, получилось!",
        "Лапки сами радуются",
        "Маленькая крабья победа",
    ],
    // holding-ancient-scroll
    &[
        "Читаю старый свиток!",
        "Что же в этом свитке?",
        "Буквы будто древние",
        "Читаю очень внимательно",
    ],
    // holding-green-leaf
    &[
        "Иди сюда, листик!",
        "Перестал ловить, и он прилетел.",
        "Посидел у меня на голове.",
        "Ветер забрал его обратно.",
    ],
    // idea-lightbulb-pixel
    &[
        "Стукнул разок — и горит!",
        "Ой, идея погасла…",
        "Ну-ка, потрясу лампочку.",
        "Вот и идея вернулась!",
    ],
    // in-constant-loop
    &[
        "Лапка сама отбивает ритм!",
        "В наушниках моя любимая песня!",
        "Раз, два, три, прыжок!",
        "Ой, ещё одна нотка!",
    ],
    // in-glowing-aura
    &[
        "Сияю понемногу!",
        "От меня немного света",
        "Сегодня сияющее настроение",
        "Тёплое облачко вокруг",
    ],
    // infrastructure-server-stacks
    &[
        "Соберу башню из кубиков!",
        "Кубики похожи на серверы",
        "Эта башенка будет ровной",
        "Стойка для моего макета",
    ],
    // it-depends-sign
    &[
        "Да. Нет. Как посмотреть.",
        "Даже весы пожали плечами.",
        "Яблоко как яблоко. Или нет?",
        "Подержу. Вот теперь точно.",
    ],
    // lab-science-testing
    &[
        "Хм. Оно меня передразнивает.",
        "Не повторяй. Не повторяй.",
        "Быстро учится. Даже подозрительно.",
        "А теперь обратно в колбу.",
    ],
    // lifting-heavy-barbell
    &[
        "Раз... два... взяли!",
        "Ух, тяжёлая штука!",
        "Не идёт... а теперь идёт!",
        "Лапки становятся сильнее",
    ],
    // love-cloud-pixel
    &[
        "Посылаю тёплый привет!",
        "Облачко доброты летит",
        "Лови маленькое сердечко",
        "От крабика с теплом",
    ],
    // malware-detection-window
    &[
        "Разглядываю пиксельное окно.",
        "Жучки только на рисунке",
        "Что за значки в окошке?",
        "Разгляжу этот макет поближе",
    ],
    // managing-server-rack
    &[
        "Расставлю кубики ровно!",
        "Стойка любит ровные ряды",
        "Этот кубик чуть левее",
        "Всё на своих полочках",
    ],
    // marking-critical-error
    &[
        "Отмечу эту деталь!",
        "На макете важная пометка",
        "Вот эту строчку замечу",
        "Значок, не теряйся",
    ],
    // multi-window-workflow
    &[
        "Переключаю окошки!",
        "Сколько тут окошек!",
        "Это сюда, а это туда",
        "Нужна ещё пара лапок",
    ],
    // nature-growth-mushrooms
    &[
        "Выше! Ещё выше!",
        "Какой оттуда вид!",
        "Вернулся со шляпой.",
        "У природы отличные пружины.",
    ],
    // planting-small-trees
    &[
        "Посажу ещё росток!",
        "Ещё одно маленькое дерево",
        "Держись, росточек!",
        "Когда-нибудь тут будет лес",
    ],
    // processing-logic-symbols
    &[
        "Сложу знаки в ряд!",
        "Этот значок к тому значку",
        "Логика понемногу сходится",
        "Надо сложить всё по порядку",
    ],
    // professional-documentation-audit
    &[
        "Проверю записи в рисунке.",
        "Буквы любят аккуратность",
        "Проверю нарисованные заметки",
        "Каждой записи своё место",
    ],
    // reading-data-document
    &[
        "Вторую страницу лучше не видеть!",
        "Перевернул не глядя.",
        "На третьей странице котик.",
        "В очках всё страшнее.",
    ],
    // refresh-sync-pixel
    &[
        "Кручу пиксельный цикл!",
        "Стрелочки бегут по кругу",
        "Кружок за кружком",
        "Снова оборот!",
    ],
    // repairing-with-tools
    &[
        "Три течи, две руки. И голова!",
        "Надо просто держать. Всегда.",
        "Ой. Тут, оказывается, кран.",
        "Починил! На пол не смотрите.",
    ],
    // reviewing-long-data-log
    &[
        "Листаю длинную ленту!",
        "Ого, длинная лента",
        "Ещё строчка, ещё строчка",
        "Где у этого рулона конец?",
    ],
    // rocket-launch-success
    &[
        "Три лампочки — и держись!",
        "Зажигание… я не смотрю!",
        "Уже? Можно подглядеть?",
        "Пока-пока, ракета!",
    ],
    // secure-access-padlock
    &[
        "Занято? В замке?",
        "Там кто-то моргнул.",
        "В следующий раз постучу.",
        "Извините! Не та дверь!",
    ],
    // server-stack-pixel
    &[
        "Ну-ну. Опять зелёный.",
        "Теперь все хотят на ручки.",
        "Идите сюда, все сразу.",
        "Главное для сервера: ласка.",
    ],
    // sleeping-soundly
    &[
        "Разбудите меня. Попробуйте.",
        "Будильник сдался первым.",
        "Он ушёл в моём колпаке.",
        "Ещё пять минуточек.",
    ],
    // stealth-ninja-security
    &[
        "Замри... и исчезни!",
        "Меня почти не видно",
        "Тихо-тихо, на лапочках",
        "Тук-тук. Угадай, кто?",
    ],
    // success-achievement-milestone
    &[
        "Вот это достижение!",
        "Ещё одна маленькая вершина",
        "Заслуженная галочка!",
        "Надо собой погордиться",
    ],
    // system-error-alert
    &[
        "Куда делась эта кнопка?",
        "Она не хочет, чтобы её нажали.",
        "Нашлась. На моей голове.",
        "Ошибка закрыта. Вручную.",
    ],
    // system-monitoring-dashboard
    &[
        "Смотрю на огоньки панели!",
        "Огоньки подмигивают",
        "Мой маленький пульт",
        "Люблю смотреть на лампочки",
    ],
    // thinking-in-code
    &[
        "Думаю над строкой кода.",
        "Строчка не идёт из головы",
        "А если скобочку сюда?",
        "Надо ещё чуть-чуть подумать",
    ],
    // thinking-pixel-bubble
    &[
        "Мысль всплыла!",
        "Мысль уплывает в пузырёк",
        "Кажется, почти придумал",
        "Поймаю идею за хвостик",
    ],
    // tracking-multiple-locations
    &[
        "Клад где-то рядом.",
        "Искал везде. Почти.",
        "Карта была вверх ногами.",
        "Крестик был там, где я стоял.",
    ],
    // trending-up-pixel
    &[
        "Стрелка ползёт вверх!",
        "Вверх, ещё чуточку вверх",
        "Стрелка растёт!",
        "Вот бы и настроение так росло",
    ],
    // user-profile-settings
    &[
        "Подберу цвета аватару!",
        "Аватару идёт этот цвет",
        "Может, другой оттенок?",
        "Соберу красивый образ",
    ],
    // visualizing-tree-data
    &[
        "Рисую ветви данных!",
        "Ветка к ветке, лист к листу",
        "Это дерево из данных",
        "Не запутаться бы в веточках",
    ],
    // welcome-pixel-banner
    &[
        "Рад видеть! Рука устала.",
        "Табличка помашет за меня.",
        "Дай пять!",
        "Работает без перерыва.",
    ],
    // with-success-checkmark
    &[
        "Готово! А теперь с горки.",
        "Одним махом.",
        "Лучшая часть готовой задачи.",
        "Ещё раз? Нужна новая задача.",
    ],
    // writing-software-code
    &[
        "Десять строк. Почти готово!",
        "Удалить. Удалить. Удалить.",
        "Одна строка, зато верная.",
        "Лучший код тот, что я удалил.",
    ],
    &[
        "Мне бы немного ветра.",
        "Хватит! Хватит ветра!",
        "Я просил ветерок.",
        "Флаг из меня вышел лучше.",
    ],
    &[
        "Праздник накрыл с головой!",
        "Раз, два… дёргаю верёвочку!",
        "Бумаги больше, чем меня?",
        "Откопайте, я тут!",
    ],
    &[
        "Ещё два повторения!",
        "Лапки становятся сильнее",
        "Поднять, задержать, опустить",
        "Всё, теперь отдыхаю",
    ],
];
const ENGLISH: [&[&str]; 78] = [
    // angry-at-laptop
    &[
        "Why won't you work?!",
        "Typing harder did not help.",
        "I looked away, and it passed.",
        "We made up. For today.",
    ],
    // angry-pixel-coffee
    &[
        "Coffee will wake me up!",
        "A sip for a little pep",
        "My claws need coffee",
        "Now I'm awake",
    ],
    // angry-powerful-lightning
    &[
        "And now, a trick!",
        "Abra... cadabra?",
        "It almost worked",
        "Ta-da! A flower!",
    ],
    // api-success-pixel
    &[
        "I'll draw the API response!",
        "The reply's in my window",
        "A check mark on the mockup!",
        "That turned out nicely",
    ],
    // artboard-24cla
    &[
        "Time for a little party!",
        "My own little party",
        "Hooray, a golden moment!",
        "That calls for a celebration",
    ],
    // artboard-24cla2
    &[
        "A little rest...",
        "Five more minutes",
        "My eyes are closing",
        "I'll just rest my eyes",
    ],
    // artboard-24cla3
    &[
        "Ready for the worst!",
        "That was the worst?",
        "Snow does not count as a face.",
        "It was a very heavy snowflake.",
    ],
    // artboard-25cla
    &[
        "On your marks... get set...",
        "The eyes could not keep up.",
        "Caught one!",
        "Everything back in place.",
    ],
    // artboard-25cla2
    &[
        "Jump! Jump! Ju... oops.",
        "I jumped. The hero did not.",
        "You have to press the button, too.",
        "Two lives left. Plenty.",
    ],
    // artboard-25cla3
    &[
        "My garden's growing!",
        "Here's my little garden",
        "Look at these little sprouts",
        "You can never have too much green",
    ],
    // artboard-2cla
    &[
        "I'll make a chart!",
        "A bar here, a bar there",
        "That's a nice-looking chart",
        "I like a tidy chart",
    ],
    // artboard-2cla2
    &[
        "Oops, a pixel error!",
        "Oh, the icon turned red",
        "Well, that's a twist",
        "I don't like that little X",
    ],
    // artboard-2cla3
    &[
        "Boo! Is it scary?",
        "I scared myself.",
        "Who was that in the mirror?",
        "It is just me. Hello, me.",
    ],
    // artboard-3cla
    &[
        "Bla-bla, and then, bla-bla...",
        "I said too much.",
        "Words can be heavy.",
        "Let us be silent for a moment.",
    ],
    // artboard-3cla2
    &[
        "Sparks are flying!",
        "Look at those sparks!",
        "Fireworks for a little crab",
        "I can't reach that spark",
    ],
    // artboard-3cla3
    &[
        "Let me think of an idea!",
        "A little light gave me an idea",
        "I think I've got something",
        "A bright idea!",
    ],
    // artboard-4cla
    &[
        "I'm keeping this idea safe!",
        "This idea's close to my heart",
        "I'll hold it gently",
        "I like this one",
    ],
    // artboard-4cla2
    &[
        "The pixels are spinning!",
        "Where'd all the pixels go?",
        "What a commotion!",
        "Now to put it all together",
    ],
    // artboard-4cla3
    &[
        "Stop. Once more, without the crash.",
        "Now the vase stands further away.",
        "I took it back.",
        "Nobody saw anything.",
    ],
    // baking-steaming-pie
    &[
        "Only one slice. A small one.",
        "It smells like a good idea.",
        "The rest was lonely.",
        "Pardon me. That was the pie.",
    ],
    // broken-heart-sad
    &[
        "A bandage helps too!",
        "My heart… it cracked",
        "I'll put the halves together.",
        "Good as new, only with a bandage!",
    ],
    // building-colorful-blocks
    &[
        "Nobody breathe. The roof is next.",
        "It fell over... tidily?",
        "That was the plan. Exactly the plan.",
        "I moved the tower. By hand.",
    ],
    // confusion-spiral-pixel
    &[
        "Everything is tangled... wait!",
        "I pulled one thread.",
        "And that was the whole thought?",
        "It hit me. On the head.",
    ],
    // crying-sad-reaction
    &[
        "The tears will dry soon.",
        "I'm a little sad",
        "I'll sit quietly for a bit",
        "I'll breathe out and let it pass",
    ],
    // data-blocks-pixel
    &[
        "I'll put these blocks in place!",
        "A spot for every block",
        "Tidying up my blocks",
        "That's much clearer",
    ],
    // debugging-system-bugs
    &[
        "Somewhere here there's a bug...",
        "Aha, there you are!",
        "Under the hat with you!",
        "Hey, my hat!",
    ],
    // developer-pair-programming-scene
    &[
        "Let me explain this to the duck.",
        "So here we... oh. OH!",
        "Duck, you are a genius.",
        "I have a feeling it knew.",
    ],
    // disconnected-plug-pixel
    &[
        "One more step... just one!",
        "The cord is too short. Again.",
        "Oh. I am standing on it.",
        "And there was light.",
    ],
    // dizzy-failed-state
    &[
        "Perfect! Floor, stand still.",
        "Who tipped the room over?",
        "I counted five turns and four stars.",
        "One star is mine now.",
    ],
    // error-state-pixel
    &[
        "Oops, something went wrong!",
        "That pink icon surprised me",
        "Oops, let's try again",
        "Easy now, we'll figure it out",
    ],
    // examining-green-globe
    &[
        "Spin, little planet!",
        "Somebody lives up there.",
        "And who is spinning ours?",
        "Hello up there!",
    ],
    // failed-process-error
    &[
        "I'll try again!",
        "The first try doesn't count",
        "I'll get it this time",
        "No worries. Starting over",
    ],
    // fast-performance-trail
    &[
        "Quick, quick!",
        "My feet are a blur",
        "Try and catch me!",
        "Look at me go",
    ],
    // fine-under-pressure
    &[
        "This is fine.",
        "It all burns. But the tea is good.",
        "One look. The fire thinks better of it.",
        "Calm is a kind of fire extinguisher.",
    ],
    // growing-pixel-nature
    &[
        "It only grows when I do not look.",
        "I am not looking. Go on.",
        "Water, patience and one trick.",
        "It has my eyes!",
    ],
    // happy-pixel-celebrating
    &[
        "Hooray, it worked!",
        "I did it! I did it!",
        "Even my claws are cheering",
        "A little crab victory",
    ],
    // holding-ancient-scroll
    &[
        "Reading an old scroll!",
        "What's in this scroll?",
        "These letters look ancient",
        "I'm reading very carefully",
    ],
    // holding-green-leaf
    &[
        "Come here, little leaf!",
        "I stopped chasing it, and it came.",
        "It sat on my head for a while.",
        "The wind wants it back.",
    ],
    // idea-lightbulb-pixel
    &[
        "One tap and it lights up!",
        "Oops, my idea went out…",
        "I'll give the bulb a shake.",
        "My idea's back!",
    ],
    // in-constant-loop
    &[
        "My foot's tapping along!",
        "My favorite song is on!",
        "One, two, three, jump!",
        "Oops, one more note!",
    ],
    // in-glowing-aura
    &[
        "I'm glowing a little!",
        "Just a little light from me",
        "I'm in a glowing mood today",
        "A warm little cloud around me",
    ],
    // infrastructure-server-stacks
    &[
        "I'll build a block tower!",
        "These blocks look like servers",
        "This little tower will be straight",
        "A rack for my mockup",
    ],
    // it-depends-sign
    &[
        "Yes. No. It depends.",
        "Even the scales are shrugging.",
        "An apple is an apple. Or is it?",
        "I will hold it. Now it is exact.",
    ],
    // lab-science-testing
    &[
        "Hm. It is copying me.",
        "Do not do that. Do not do that.",
        "It learns fast. Suspiciously fast.",
        "Back into the flask, please.",
    ],
    // lifting-heavy-barbell
    &[
        "One... two... and lift!",
        "Whew, that's heavy!",
        "It won't budge... now it does!",
        "My claws are getting stronger",
    ],
    // love-cloud-pixel
    &[
        "Sending a warm hello!",
        "Here comes a cloud of kindness",
        "Catch this little heart",
        "With love from a little crab",
    ],
    // malware-detection-window
    &[
        "Looking at a pixel window.",
        "The bugs are only in the picture",
        "What are those icons?",
        "I'll take a closer look at this mockup",
    ],
    // managing-server-rack
    &[
        "I'll line up these blocks!",
        "This rack likes tidy rows",
        "This block goes a little left",
        "Everything on its own shelf",
    ],
    // marking-critical-error
    &[
        "I'll mark this detail!",
        "An important mark on the mockup",
        "I'll keep an eye on this line",
        "Don't get lost, little icon",
    ],
    // multi-window-workflow
    &[
        "Switching windows!",
        "So many windows!",
        "This goes here, that goes there",
        "I need another pair of claws",
    ],
    // nature-growth-mushrooms
    &[
        "Higher! Even higher!",
        "What a view from up there.",
        "I came back with a hat.",
        "Nature has excellent springs.",
    ],
    // planting-small-trees
    &[
        "I'll plant another sprout!",
        "One more little tree",
        "Hang in there, little sprout!",
        "There'll be a forest here someday",
    ],
    // processing-logic-symbols
    &[
        "I'll line up the symbols!",
        "This icon goes with that one",
        "The logic is coming together",
        "Let's put everything in order",
    ],
    // professional-documentation-audit
    &[
        "Checking the notes in the picture.",
        "Letters like to be neat",
        "I'll check these drawn notes",
        "A place for every note",
    ],
    // reading-data-document
    &[
        "Page two is better not seen!",
        "I turned it without looking.",
        "The cat is on page three.",
        "With glasses everything is scarier.",
    ],
    // refresh-sync-pixel
    &[
        "Spinning a pixel loop!",
        "The arrows go round and round",
        "Lap after lap",
        "Another turn!",
    ],
    // repairing-with-tools
    &[
        "Three leaks, two hands. And a head!",
        "I only need to hold it. Forever.",
        "Oh. There was a tap.",
        "Fixed! Nobody look at the floor.",
    ],
    // reviewing-long-data-log
    &[
        "Scrolling through a long feed!",
        "Wow, this feed is long",
        "Another line, then another",
        "Where does this roll end?",
    ],
    // rocket-launch-success
    &[
        "Three lamps, and hold on tight!",
        "Ignition… I'm not looking!",
        "Is it off yet? May I peek?",
        "Bye, little rocket!",
    ],
    // secure-access-padlock
    &[
        "Occupied? In a padlock?",
        "Something blinked in there.",
        "I will knock next time.",
        "Sorry! Wrong door!",
    ],
    // server-stack-pixel
    &[
        "There, there. All green again.",
        "Now they all want a hug.",
        "Come here, all of you.",
        "Uptime is mostly hugs.",
    ],
    // sleeping-soundly
    &[
        "Wake me up. Try it.",
        "The alarm clock gave up first.",
        "It went away in my cap.",
        "Five more minutes.",
    ],
    // stealth-ninja-security
    &[
        "Freeze... and vanish!",
        "You can barely see me",
        "Very quiet, on little feet",
        "Tap-tap. Guess who?",
    ],
    // success-achievement-milestone
    &[
        "What an achievement!",
        "Another little summit",
        "That's a well-earned check mark!",
        "I should be proud of myself",
    ],
    // system-error-alert
    &[
        "Where did that button go?",
        "It does not want to be pressed.",
        "Found it. It was on my head.",
        "Error closed. By hand.",
    ],
    // system-monitoring-dashboard
    &[
        "Watching the panel lights!",
        "The lights are winking",
        "My little control panel",
        "I like watching the lights",
    ],
    // thinking-in-code
    &[
        "Thinking about a line of code.",
        "I can't get that line out of my head",
        "What if the bracket goes here?",
        "I need to think a little longer",
    ],
    // thinking-pixel-bubble
    &[
        "A thought popped up!",
        "My thought floats into a bubble",
        "I think I've almost got it",
        "I'll catch that idea by the tail",
    ],
    // tracking-multiple-locations
    &[
        "The treasure must be near.",
        "I looked everywhere. Almost.",
        "The map was upside down.",
        "X marks the place where I stood.",
    ],
    // trending-up-pixel
    &[
        "The arrow's creeping up!",
        "Up, a little higher",
        "The arrow's growing!",
        "If only my mood went up like that",
    ],
    // user-profile-settings
    &[
        "Picking avatar colors!",
        "This color suits the avatar",
        "Maybe a different shade?",
        "I'll put together a nice look",
    ],
    // visualizing-tree-data
    &[
        "Drawing data branches!",
        "Branch by branch, leaf by leaf",
        "It's a tree made of data",
        "Hope I don't get tangled in the branches",
    ],
    // welcome-pixel-banner
    &[
        "Good to see you! My arm is tired.",
        "The sign waves for me.",
        "High five!",
        "It works without a break.",
    ],
    // with-success-checkmark
    &[
        "Done! And now the slide.",
        "Painted at one go.",
        "The best part of a finished task.",
        "Once more? Then a new task.",
    ],
    // writing-software-code
    &[
        "Ten lines. Almost there!",
        "Delete. Delete. Delete.",
        "One line, and it is the right one.",
        "The best code is the code I removed.",
    ],
    &[
        "A little wind, please.",
        "Enough! Enough wind!",
        "I asked for a breeze.",
        "I was the better flag.",
    ],
    &[
        "The party buried me!",
        "One, two… pull the string!",
        "Is there more paper than me?",
        "Dig me out, I'm in here!",
    ],
    &[
        "Two more reps!",
        "My claws are getting stronger",
        "Lift, hold, lower",
        "That's it. Time to rest",
    ],
];
pub fn lines() -> &'static [&'static [&'static str]; 78] {
    if crate::language::russian() {
        &ACTIVITY_LINES
    } else {
        &ENGLISH
    }
}

pub const ACTIVITY_SLUGS: [&str; 78] = [
    "angry-at-laptop",
    "angry-pixel-coffee",
    "angry-powerful-lightning",
    "api-success-pixel",
    "artboard-24cla",
    "artboard-24cla2",
    "artboard-24cla3",
    "artboard-25cla",
    "artboard-25cla2",
    "artboard-25cla3",
    "artboard-2cla",
    "artboard-2cla2",
    "artboard-2cla3",
    "artboard-3cla",
    "artboard-3cla2",
    "artboard-3cla3",
    "artboard-4cla",
    "artboard-4cla2",
    "artboard-4cla3",
    "baking-steaming-pie",
    "broken-heart-sad",
    "building-colorful-blocks",
    "confusion-spiral-pixel",
    "crying-sad-reaction",
    "data-blocks-pixel",
    "debugging-system-bugs",
    "developer-pair-programming-scene",
    "disconnected-plug-pixel",
    "dizzy-failed-state",
    "error-state-pixel",
    "examining-green-globe",
    "failed-process-error",
    "fast-performance-trail",
    "fine-under-pressure",
    "growing-pixel-nature",
    "happy-pixel-celebrating",
    "holding-ancient-scroll",
    "holding-green-leaf",
    "idea-lightbulb-pixel",
    "in-constant-loop",
    "in-glowing-aura",
    "infrastructure-server-stacks",
    "it-depends-sign",
    "lab-science-testing",
    "lifting-heavy-barbell",
    "love-cloud-pixel",
    "malware-detection-window",
    "managing-server-rack",
    "marking-critical-error",
    "multi-window-workflow",
    "nature-growth-mushrooms",
    "planting-small-trees",
    "processing-logic-symbols",
    "professional-documentation-audit",
    "reading-data-document",
    "refresh-sync-pixel",
    "repairing-with-tools",
    "reviewing-long-data-log",
    "rocket-launch-success",
    "secure-access-padlock",
    "server-stack-pixel",
    "sleeping-soundly",
    "stealth-ninja-security",
    "success-achievement-milestone",
    "system-error-alert",
    "system-monitoring-dashboard",
    "thinking-in-code",
    "thinking-pixel-bubble",
    "tracking-multiple-locations",
    "trending-up-pixel",
    "user-profile-settings",
    "visualizing-tree-data",
    "welcome-pixel-banner",
    "with-success-checkmark",
    "writing-software-code",
    "pixel-flag-waver",
    "pixel-confetti-stomp",
    "pixel-dumbbell-workout",
];
#[cfg(test)]
mod tests {
    use super::*;
    use crate::activities::visible;

    #[test]
    fn banks_match_the_stable_catalog() {
        for (i, spec) in crate::activities::CATALOG.iter().enumerate() {
            assert_eq!(super::ACTIVITY_SLUGS[i], spec.slug);
            let bank = super::ACTIVITY_LINES[i];
            assert_eq!(bank.len(), 4);
            let unique: std::collections::HashSet<_> = bank.iter().collect();
            assert_eq!(unique.len(), 4);
        }
    }

    #[test]
    fn every_line_has_its_moment_in_the_scene() {
        assert_eq!(MOMENTS.len(), visible().count());
        for spec in visible() {
            let n = spec.id.index();
            assert_eq!(ACTIVITY_LINES[n].len(), ENGLISH[n].len(), "{}", spec.slug);
            for line in 0..ACTIVITY_LINES[n].len() {
                let (from, to) = moment(spec.id, line).unwrap();
                // Time to read it, and it does not begin after the end.
                assert!((1.0..=4.0).contains(&(to - from)), "{} {line}", spec.slug);
                assert!(from >= 0.4, "{} {line}", spec.slug);
                assert!(from <= spec.duration - 0.6, "{} {line}", spec.slug);
                assert!(to <= spec.duration + 0.65, "{} {line}", spec.slug);
            }
        }
    }
}
