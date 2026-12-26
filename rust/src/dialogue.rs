//! Local, deterministic speech selection independent from the physics RNG.
use crate::activities::ActivityId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SpeechEvent {
    Wake,
    Wander,
    Laptop,
    Stretch,
    LookAround,
    RoughThrow,
    Petted,
    Falling,
    FolderOpened,
    NewWindow,
    VideoPeek,
    CursorHold,
    Dance,
    Wave,
    Chase,
    Jump,
    Greeting,
    GreetingReply,
    HighFive,
    HighFiveReply,
    DanceTogether,
    ShareLaptop,
    WatchLaptop,
    Comfort,
    ComfortReply,
    TagChaser,
    TagRunner,
    TagCaught,
    TowerTop,
    TowerHigh,
    TowerAll,
    TowerTired,
    SatOn,
    TowerFalls,
    CatchCall,
    Caught,
    Missed,
    Strike,
    Boo,
    Startled,
    LeapfrogJump,
    LeapfrogWait,
    SocialInvite,
    SocialBusy,
    SocialSelfBusy,
    SocialTooFar,
    SocialNoRoom,
    TowerLowCeiling,
    TowerNoRoom,
    FolderFocused,
    Climb,
    Rest,
    Sleep,
    Knocked,
    Dizzy,
    Recovered,
    RoughPlay,
    RoughPlayReply,
    PlayTumble,
    PlayLaugh,
    Snowballs,
    SnowballsReply,
    Train,
    Present,
    PresentReply,
    Fireworks,
    NewYear,
    ReadWindow,
    KnockWindow,
    PolishWindow,
    WindowClosed,
    ChinUps,
    TypeAlong,
    BinFull,
    BinEmpty,
    BinThrown,
    FolderPeek,
    FolderStuck,
    FolderHide,
    ProgramDoor,
    IconPush,
    IconNew,
    IconMoved,
    IconGone,
    Music,
    FullHour,
    BatteryLow,
    BatteryFed,
    WelcomeBack,
    WindowRide,
    WindowShaken,
    PointerRests,
    PointerMoves,
    PeekABoo,
    EdgeCaught,
    TowerWins,
    TowerLoses,
    TowerEven,
    Domino,
    Splat,
}
pub const EVENT_COUNT: usize = SpeechEvent::Splat as usize + 1;
pub const ALL_EVENTS: [SpeechEvent; EVENT_COUNT] = [
    SpeechEvent::Wake,
    SpeechEvent::Wander,
    SpeechEvent::Laptop,
    SpeechEvent::Stretch,
    SpeechEvent::LookAround,
    SpeechEvent::RoughThrow,
    SpeechEvent::Petted,
    SpeechEvent::Falling,
    SpeechEvent::FolderOpened,
    SpeechEvent::NewWindow,
    SpeechEvent::VideoPeek,
    SpeechEvent::CursorHold,
    SpeechEvent::Dance,
    SpeechEvent::Wave,
    SpeechEvent::Chase,
    SpeechEvent::Jump,
    SpeechEvent::Greeting,
    SpeechEvent::GreetingReply,
    SpeechEvent::HighFive,
    SpeechEvent::HighFiveReply,
    SpeechEvent::DanceTogether,
    SpeechEvent::ShareLaptop,
    SpeechEvent::WatchLaptop,
    SpeechEvent::Comfort,
    SpeechEvent::ComfortReply,
    SpeechEvent::TagChaser,
    SpeechEvent::TagRunner,
    SpeechEvent::TagCaught,
    SpeechEvent::TowerTop,
    SpeechEvent::TowerHigh,
    SpeechEvent::TowerAll,
    SpeechEvent::TowerTired,
    SpeechEvent::SatOn,
    SpeechEvent::TowerFalls,
    SpeechEvent::CatchCall,
    SpeechEvent::Caught,
    SpeechEvent::Missed,
    SpeechEvent::Strike,
    SpeechEvent::Boo,
    SpeechEvent::Startled,
    SpeechEvent::LeapfrogJump,
    SpeechEvent::LeapfrogWait,
    SpeechEvent::SocialInvite,
    SpeechEvent::SocialBusy,
    SpeechEvent::SocialSelfBusy,
    SpeechEvent::SocialTooFar,
    SpeechEvent::SocialNoRoom,
    SpeechEvent::TowerLowCeiling,
    SpeechEvent::TowerNoRoom,
    SpeechEvent::FolderFocused,
    SpeechEvent::Climb,
    SpeechEvent::Rest,
    SpeechEvent::Sleep,
    SpeechEvent::Knocked,
    SpeechEvent::Dizzy,
    SpeechEvent::Recovered,
    SpeechEvent::RoughPlay,
    SpeechEvent::RoughPlayReply,
    SpeechEvent::PlayTumble,
    SpeechEvent::PlayLaugh,
    SpeechEvent::Snowballs,
    SpeechEvent::SnowballsReply,
    SpeechEvent::Train,
    SpeechEvent::Present,
    SpeechEvent::PresentReply,
    SpeechEvent::Fireworks,
    SpeechEvent::NewYear,
    SpeechEvent::ReadWindow,
    SpeechEvent::KnockWindow,
    SpeechEvent::PolishWindow,
    SpeechEvent::WindowClosed,
    SpeechEvent::ChinUps,
    SpeechEvent::TypeAlong,
    SpeechEvent::BinFull,
    SpeechEvent::BinEmpty,
    SpeechEvent::BinThrown,
    SpeechEvent::FolderPeek,
    SpeechEvent::FolderStuck,
    SpeechEvent::FolderHide,
    SpeechEvent::ProgramDoor,
    SpeechEvent::IconPush,
    SpeechEvent::IconNew,
    SpeechEvent::IconMoved,
    SpeechEvent::IconGone,
    SpeechEvent::Music,
    SpeechEvent::FullHour,
    SpeechEvent::BatteryLow,
    SpeechEvent::BatteryFed,
    SpeechEvent::WelcomeBack,
    SpeechEvent::WindowRide,
    SpeechEvent::WindowShaken,
    SpeechEvent::PointerRests,
    SpeechEvent::PointerMoves,
    SpeechEvent::PeekABoo,
    SpeechEvent::EdgeCaught,
    SpeechEvent::TowerWins,
    SpeechEvent::TowerLoses,
    SpeechEvent::TowerEven,
    SpeechEvent::Domino,
    SpeechEvent::Splat,
];
impl SpeechEvent {
    pub(crate) fn explicit_feedback(self) -> bool {
        matches!(
            self,
            SpeechEvent::SocialBusy
                | SpeechEvent::SocialSelfBusy
                | SpeechEvent::SocialTooFar
                | SpeechEvent::SocialNoRoom
                | SpeechEvent::TowerLowCeiling
                | SpeechEvent::TowerNoRoom
        )
    }

    pub fn lines(self) -> &'static [&'static str] {
        if crate::language::russian() {
            return self.lines_ru();
        }
        match self {
            Self::Wake => &[
                "I'm awake!",
                "I'm here!",
                "So, what'd I miss?",
                "Back in action!",
                "Oh, you're back!",
                "Crab checking in!",
                "Shall we keep going?",
                "All rested :)",
            ],
            Self::Wander => &[
                "Going for a stroll",
                "Time to stretch my legs",
                "I'll run around a bit",
                "What's beyond the edge?",
                "I won't go far",
            ],
            Self::Laptop => &[
                "Time to get some work done",
                "Where's my keyboard?",
                "Claws on the keys!",
                "I've got a little idea",
                "Now, where was I?",
                "Crab in focus mode",
            ],
            Self::Stretch => &[
                "Time for a stretch",
                "My legs fell asleep",
                "Like thiiis!",
                "Biiig stretch",
                "Crab calisthenics",
            ],
            Self::LookAround => &[
                "What's interesting here?",
                "Let's have a look around",
                "Well, well...",
                "What's the buzz?",
                "I see everything!",
            ],
            Self::RoughThrow => &[
                "Hey, careful!",
                "I'm not a ball!",
                "Easy on the little crab",
                "What a jolt!",
                "Watch the claws!",
            ],
            Self::Petted => &[
                "That's nice :) ",
                "Purr-r... crab-r-r",
                "A little more?",
                "That's the spot",
                "Happy claws!",
                "I'm nicer already",
            ],
            Self::Falling => &[
                "Aaaah!",
                "I'm flyyying!",
                "Cleared to land?",
                "Where are the brakes?!",
                "Catch the crab!",
            ],
            Self::FolderOpened => &[
                "Ooh, a folder!",
                "Folder's open!",
                "Whoa, what's inside?",
                "What are we looking for?",
                "Show me too!",
                "So, what's opening?",
                "Looking for something important?",
                "Folders galore!",
                "I'm curious...",
            ],
            Self::NewWindow => &[
                "Ooh, a new window!",
                "Who's in here?",
                "What did we open?",
                "Whoa!",
                "I wonder what's in there?",
            ],
            Self::VideoPeek => &[
                "What are we watching?",
                "I'll watch too",
                "Movie time for the crab?",
                "Can I sit at the edge?",
                "I'll get comfy",
            ],
            Self::CursorHold => &[
                "I'm hanging on!",
                "Caught the cursor!",
                "Hanging on by my claws!",
                "Give me a ride!",
                "I'm hooked on!",
            ],
            Self::Dance => &[
                "These legs just want to dance",
                "Cue the music!",
                "Crab dance!",
                "One-two, one-two!",
                "And now, my big number",
            ],
            Self::Wave => &[
                "Hiya!",
                "Here I am!",
                "Waving a claw!",
                "I see you!",
                "This crab says hi",
            ],
            Self::Chase => &[
                "Hey, wait up!",
                "I'll catch that cursor!",
                "Go, little legs!",
                "Where are you off to?",
                "Follow that arrow!",
            ],
            Self::Jump => &[
                "Boing!",
                "Higher!",
                "Claws off the ground!",
                "Watch what I can do!",
                "Taking off!",
            ],
            Self::Greeting => &[
                "Hi!",
                "Hey, buddy!",
                "How are the claws?",
                "Good to see you!",
                "Hey, little crab!",
            ],
            Self::GreetingReply => &[
                "Hi :) ",
                "Hi right back!",
                "I'm here!",
                "All good!",
                "Nice to have company!",
            ],
            Self::HighFive => &["High five!", "Claw bump!", "Crab five!", "Up top!"],
            Self::HighFiveReply => &["Five!", "Here you go!", "Catch this claw!", "Made contact!"],
            Self::DanceTogether => &[
                "Care to dance?",
                "Claws to the beat!",
                "We're up!",
                "One-two!",
                "Now that's a beat!",
            ],
            Self::ShareLaptop => &[
                "Look here",
                "I've got an idea!",
                "Take a look at the code",
                "This line here?",
                "We'll figure it out together",
            ],
            Self::WatchLaptop => &[
                "I see it!",
                "Aha, got it!",
                "Interesting!",
                "Show me more",
                "Let's think it through",
            ],
            Self::Comfort => &[
                "I'm here with you",
                "Things will get better",
                "Hang in there, buddy",
                "Need a helping claw?",
                "Let's take a breather",
            ],
            Self::ComfortReply => &[
                "Thanks!",
                "I feel better now",
                "Glad you're here",
                "Deep breath...",
                "A friendly claw :)",
            ],
            Self::TagChaser => &[
                "I'll catch you!",
                "I'm it!",
                "You won't get far!",
                "Catch the crab!",
                "I'm gonna get you!",
            ],
            Self::TagRunner => &[
                "You can't catch me!",
                "I'm faster!",
                "I'm outta here!",
                "Don't fail me now, legs!",
                "Catch me first!",
            ],
            Self::TagCaught => &["Gotcha!", "Caught you!", "You're it!", "Tag!"],
            Self::TowerTop => &[
                "I'm on top!",
                "Higher than everyone!",
                "I'm holding on!",
                "What a view!",
                "Made it to the top!",
            ],
            Self::TowerHigh => &[
                "Don't look down!",
                "I can see everything from here!",
                "Everybody alive down there?",
                "Nobody sneeze!",
                "Who is groaning down there?",
            ],
            Self::TowerAll => &[
                "All of us in one tower!",
                "Is that a record?",
                "The whole crew is here!",
                "Take a picture, quick!",
            ],
            Self::TowerTired => &[
                "It's shaking down there!",
                "All down, one by one!",
                "Time to get down",
                "That's it, down we go",
            ],
            Self::SatOn => &[
                "Oh, did I wake you?",
                "What a soft pillow!",
                "Shh, sleep on",
                "Sorry, I didn't see you",
            ],
            Self::TowerFalls => &[
                "We're tipping!",
                "Whoa, whoa, whoa!",
                "Quick, straighten it!",
                "Hold on tight!",
            ],
            Self::CatchCall => &["I've got you!", "Mine!", "I'm coming!", "Over here!"],
            Self::Caught => &[
                "Phew, you caught me!",
                "A soft landing!",
                "What a catch!",
                "Thanks, buddy!",
            ],
            Self::Missed => &[
                "Oops, missed!",
                "Butterfingers...",
                "Sorry, the sun was in my eyes!",
                "Next time for sure!",
            ],
            Self::Strike => &[
                "Strike!",
                "Ten out of ten!",
                "Bowling!",
                "Sorry, everybody!",
            ],
            Self::Boo => &["Boo!", "Ta-daaa!", "Guess who!", "Surprise!"],
            Self::Startled => &[
                "Hey! You scared me!",
                "Just you wait!",
                "That's not funny!",
                "Come here, you!",
            ],
            Self::LeapfrogJump => &["I'm jumping!", "Hop, skip!", "My turn!", "I'm flying!"],
            Self::LeapfrogWait => &["Jump!", "I'm waiting!", "Go on!", "Your turn!"],
            Self::SocialInvite => &[
                "Who's with me?",
                "Wanna play?",
                "Any takers?",
                "Friends, over here!",
                "Crab crew!",
            ],
            Self::SocialBusy => &[
                "My friends are busy right now",
                "No one's free to play",
                "I'll wait for my friends",
                "Everyone's busy just now",
            ],
            Self::SocialSelfBusy => &[
                "I'm busy right now",
                "Can't play right now",
                "Let's play a bit later",
                "I need a breather",
            ],
            Self::SocialTooFar => &[
                "My friends are on another platform",
                "I can't reach my friends",
                "We're too far apart",
                "We need to share a platform",
            ],
            Self::SocialNoRoom => &[
                "Not much room to play here",
                "We need more space",
                "It's too cramped to play here",
                "Let's try somewhere roomier",
            ],
            Self::TowerLowCeiling => &[
                "The ceiling's too low",
                "A tower won't fit here",
                "We need a higher ceiling",
                "I'll bump my head on the ceiling",
            ],
            Self::TowerNoRoom => &[
                "Not enough room for a tower",
                "We need a wider platform",
                "It's a little crowded here",
                "A tower needs a wider base",
            ],
            Self::FolderFocused => &[
                "Back to the folders?",
                "What are we looking for?",
                "I'll look too",
                "What have we got here?",
                "Find anything?",
                "Folder business!",
            ],
            Self::Climb => &[
                "I'll try to climb up",
                "Claws up!",
                "What's up there?",
                "I'll find a clawhold",
            ],
            Self::Rest => &[
                "I'll sit for a bit",
                "Time to rest my claws",
                "I'm comfy right here",
                "I'll get comfy",
            ],
            Self::Sleep => &[
                "Wake me up later?",
                "Off to crab dreamland",
                "Resting my claws",
                "Five more minutes...",
            ],
            Self::Knocked => &[
                "Oh nooo!",
                "I got knocked over!",
                "Somersault!",
                "Here we gooo!",
                "Oof, what a hit!",
                "He-hey, easy there!",
            ],
            Self::Dizzy => &[
                "Everything's spinning...",
                "Which way is up?",
                "I see stars...",
                "My head is spinning",
                "Let me catch my breath...",
            ],
            Self::Recovered => &[
                "I'm okay!",
                "Safe and sound",
                "All claws accounted for",
                "Back in action",
                "Phew, I landed",
            ],
            Self::Present => &[
                "For you!",
                "A little something!",
                "Guess what's inside!",
                "Open it, open it!",
            ],
            Self::PresentReply => &[
                "What a surprise!",
                "You shouldn't have!",
                "Oh wow, for me?",
                "I did not expect that!",
            ],
            Self::Fireworks => &["Hooray!", "So pretty!", "Ooooh! Aaaah!", "Again, again!"],
            Self::NewYear => &[
                "Happy New Year!",
                "Happy New Year, everyone!",
                "Hooray, it's New Year!",
                "Best wishes from us all!",
            ],
            Self::ReadWindow => &[
                "Interesting...",
                "Who wrote this?",
                "So many letters",
                "I'll finish it later",
                "Now I get it. No, I don't",
            ],
            Self::KnockWindow => &[
                "Knock, knock!",
                "Anybody home?",
                "Hello in there!",
                "Open up, it's me!",
            ],
            Self::PolishWindow => &[
                "Spick and span!",
                "Look how it shines!",
                "Not a speck left",
                "You could thank me",
            ],
            Self::WindowClosed => &[
                "Hey, I was reading!",
                "Where did it go?",
                "It was just here!",
                "Put it back, please",
            ],
            Self::ChinUps => &[
                "One... two...",
                "One more!",
                "Morning exercise!",
                "Watch these arms!",
            ],
            Self::TypeAlong => &[
                "I'll type too!",
                "Who is faster?",
                "Working together!",
                "Tap-tap-tap!",
                "Almost done, right?",
            ],
            Self::BinFull => &[
                "Ooh, treasure!",
                "Who throws this away?",
                "Still good!",
                "I'll keep this one",
            ],
            Self::BinEmpty => &[
                "Hello? Echo!",
                "Not a crumb",
                "So clean in here",
                "Somebody was here first",
            ],
            Self::BinThrown => &[
                "Sure you don't need it?",
                "Let me have a look!",
                "Wait, what was that?",
                "I'd have kept it",
            ],
            Self::FolderPeek => &[
                "What's in here?",
                "Just one look...",
                "It smells of paper",
                "Anybody in there?",
            ],
            Self::FolderStuck => &[
                "Help! I'm stuck!",
                "Pull me out!",
                "It was wider before",
                "One moment...",
            ],
            Self::FolderHide => &[
                "I'm not here",
                "Shh, I'm hiding",
                "Peekaboo!",
                "You can't see me",
            ],
            Self::ProgramDoor => &[
                "Knock, knock!",
                "Delivery!",
                "Is it open?",
                "Anybody at work?",
            ],
            Self::IconPush => &[
                "Heave-ho!",
                "Is it glued on?",
                "It won't budge",
                "A little to the left!",
            ],
            Self::IconNew => &[
                "Something new!",
                "Where did this come from?",
                "It wasn't here before",
                "Let me measure it",
            ],
            Self::IconMoved => &[
                "Hey, I was standing on that!",
                "Where are you taking it?",
                "Wait for me!",
                "Whoa, no floor!",
            ],
            Self::IconGone => &[
                "It was right here!",
                "Who took it?",
                "Gone, just like that",
                "I was used to it",
            ],
            Self::Music => &["My song!", "Turn it up!", "What a beat!", "One more time!"],
            Self::FullHour => &["Cuckoo!", "That late already?", "On the dot!", "Time flies"],
            Self::BatteryLow => &[
                "I need a socket...",
                "Running out of juice",
                "Feed me, please",
                "So... tired...",
            ],
            Self::BatteryFed => &[
                "Oh, that's good!",
                "I'm alive again!",
                "What a jolt!",
                "Full power!",
            ],
            Self::WelcomeBack => &[
                "You're back!",
                "There you are!",
                "I missed you!",
                "Where have you been?",
            ],
            Self::WindowRide => &["Surf's up!", "Wheee!", "Faster!", "Hold on!"],
            Self::WindowShaken => &[
                "Is it an earthquake?",
                "Everything's spinning",
                "Easy, please!",
                "Oof...",
            ],
            Self::PointerRests => &[
                "Is it asleep?",
                "Hey, you, arrow",
                "Not moving...",
                "Nice thing to lean on",
            ],
            Self::PointerMoves => &["It's alive!", "It moved!", "Hey, I was leaning!", "Whoa!"],
            Self::PeekABoo => &["Peekaboo!", "You can't see me", "I'm not here", "Found me!"],
            Self::EdgeCaught => &["Got it!", "Holding on!", "Phew, caught it", "Up we go!"],
            Self::TowerWins => &[
                "We're higher!",
                "Look up here!",
                "Ours is taller!",
                "Hello, down there!",
            ],
            Self::TowerLoses => &[
                "Not for long!",
                "Just you wait",
                "We need one more",
                "That's not fair",
            ],
            Self::TowerEven => &[
                "It's a draw!",
                "Same height!",
                "Just like us!",
                "Hello, neighbours!",
            ],
            Self::Domino => &[
                "Domino!",
                "One after the other!",
                "And the next one!",
                "What a row!",
            ],
            Self::Splat => &["Oof!", "Who put this here?", "Flat as a pancake", "Splat!"],
            Self::Train => &[
                "Choo-choo!",
                "All aboard!",
                "Next stop: the edge!",
                "Hold on tight!",
            ],
            Self::Snowballs => &[
                "Snowball fight!",
                "Look, snow!",
                "Heads up, snow!",
                "Fresh snow today!",
            ],
            Self::SnowballsReply => &[
                "You asked for it!",
                "My paws are cold already!",
                "Not in the face!",
                "I never miss!",
            ],
            Self::RoughPlay => &[
                "Let's wrestle!",
                "Here comes a shove!",
                "Side bump incoming!",
                "Play fight!",
                "Defend yourself!",
            ],
            Self::RoughPlayReply => &[
                "Bring it on!",
                "I'm ready!",
                "You can't budge me!",
                "Just try it!",
                "I'm holding tight!",
            ],
            Self::PlayTumble => &[
                "Wheee!",
                "Ha, a somersault!",
                "I'm flyyying!",
                "Hehe, knocked you over!",
            ],
            Self::PlayLaugh => &[
                "One more time!",
                "That was fun!",
                "Haha, you got me!",
                "Rematch!",
                "I'm not even tired",
            ],
        }
    }
    fn lines_ru(self) -> &'static [&'static str] {
        match self {
            Self::Wake => &[
                "Проснулся!",
                "Я тут!",
                "Так, что пропустил?",
                "Снова в деле!",
                "О, ты вернулся!",
                "Крабик на связи!",
                "Ну что, продолжаем?",
                "Выспался :)",
            ],
            Self::Wander => &[
                "Пойду прогуляюсь",
                "Разомну лапки",
                "Я тут побегаю",
                "Проверю, что за краем",
                "Далеко не уйду",
            ],
            Self::Laptop => &[
                "Сейчас поработаю",
                "Где моя клавиатура?",
                "Лапки на клавиши!",
                "Есть одна идейка",
                "Так, на чём я остановился?",
                "Сосредоточенный краб",
            ],
            Self::Stretch => &[
                "Разомнусь немного",
                "Лапки затекли",
                "Во-о-от так!",
                "Потяну-у-улись",
                "Зарядка для крабика",
            ],
            Self::LookAround => &[
                "Что тут интересного?",
                "Огляжусь немного",
                "Так-так...",
                "Что за движ?",
                "Я всё вижу!",
            ],
            Self::RoughThrow => &[
                "Эй, аккуратнее!",
                "Я же не мячик!",
                "Полегче с крабиком",
                "Вот это встряска!",
                "Лапки побереги!",
            ],
            Self::Petted => &[
                "Приятно :) ",
                "Мр-р... краб-р-р",
                "Ещё немного?",
                "Вот так хорошо",
                "Лапки довольны!",
                "Я уже добрее",
            ],
            Self::Falling => &[
                "А-а-а!",
                "Лечу-у!",
                "Посадку разрешаете?",
                "Где тормоза?!",
                "Держите крабика!",
            ],
            Self::FolderOpened => &[
                "О, папка!",
                "Папка открылась!",
                "Ого, что там?",
                "Чего ищем?",
                "И мне покажи!",
                "Так, что открываем?",
                "Ищем что-то важное?",
                "Папки-папочки!",
                "Любопытно...",
            ],
            Self::NewWindow => &[
                "О, новое окошко!",
                "Кто тут у нас?",
                "Что открыли?",
                "Ого!",
                "Интересно, что там?",
            ],
            Self::VideoPeek => &[
                "Что смотрим?",
                "И я посмотрю",
                "Кино для крабика?",
                "Можно с краешку?",
                "Устроюсь поудобнее",
            ],
            Self::CursorHold => &[
                "Вишу!",
                "Поймал курсор!",
                "Держусь лапками!",
                "Подвези меня!",
                "Я прицепился!",
            ],
            Self::Dance => &[
                "Лапки сами пляшут",
                "Музыку в студию!",
                "Крабий танец!",
                "Раз-два, раз-два!",
                "А вот и мой номер",
            ],
            Self::Wave => &[
                "Привет-привет!",
                "Я здесь!",
                "Лапкой машу!",
                "Вижу тебя!",
                "Крабик передаёт привет",
            ],
            Self::Chase => &[
                "А ну, постой!",
                "Догоню курсор!",
                "Лапки, вперёд!",
                "Куда это ты?",
                "За этой стрелочкой!",
            ],
            Self::Jump => &[
                "Прыг!",
                "Выше!",
                "Лапки от пола!",
                "Смотри, как умею!",
                "Сейчас взлечу!",
            ],
            Self::Greeting => &[
                "Привет!",
                "О, дружище!",
                "Как лапки?",
                "Рад тебя видеть!",
                "Крабик, привет!",
            ],
            Self::GreetingReply => &[
                "Привет :) ",
                "И тебе привет!",
                "Я тут!",
                "Всё хорошо!",
                "Рад компании!",
            ],
            Self::HighFive => &["Дай пять!", "Лапку!", "Крабьи пять!", "Пять сюда!"],
            Self::HighFiveReply => &["Пять!", "Держи!", "Лови лапку!", "Есть контакт!"],
            Self::DanceTogether => &[
                "Потанцуем?",
                "Лапки в такт!",
                "Наш выход!",
                "Раз-два!",
                "Вот это ритм!",
            ],
            Self::ShareLaptop => &[
                "Смотри сюда",
                "Есть идея!",
                "Глянь на код",
                "Вот эту строчку?",
                "Разберёмся вместе",
            ],
            Self::WatchLaptop => &[
                "Вижу!",
                "Ага, понял",
                "Интересно!",
                "Покажи ещё",
                "Давай подумаем",
            ],
            Self::Comfort => &[
                "Я рядом",
                "Всё наладится",
                "Держись, друг",
                "Лапку помощи?",
                "Давай передохнём",
            ],
            Self::ComfortReply => &[
                "Спасибо!",
                "Уже легче",
                "Хорошо, что ты тут",
                "Выдохнул...",
                "Дружеская лапка :)",
            ],
            Self::TagChaser => &[
                "Догоню!",
                "Теперь я вожу!",
                "Далеко не убежишь!",
                "Лови крабика!",
                "Сейчас поймаю!",
            ],
            Self::TagRunner => &[
                "Не поймаешь!",
                "А я быстрее!",
                "Убегаю!",
                "Лапки, не подведите!",
                "Догони сначала!",
            ],
            Self::TagCaught => &["Попался!", "Поймал!", "Теперь ты водишь!", "Есть!"],
            Self::TowerTop => &[
                "Я сверху!",
                "Выше всех!",
                "Держусь!",
                "Вот это вид!",
                "Вершина!",
            ],
            Self::TowerHigh => &[
                "Не смотрите вниз!",
                "Отсюда видно всё!",
                "Внизу все живы?",
                "Только не чихайте!",
                "Кто там внизу кряхтит?",
            ],
            Self::TowerAll => &[
                "Мы все в одной башне!",
                "Это рекорд?",
                "Вся компания в сборе!",
                "Скорее, фото на память!",
            ],
            Self::TowerTired => &[
                "Внизу уже дрожат!",
                "Слезаем по одному!",
                "Пора спускаться",
                "Всё, спускаемся",
            ],
            Self::SatOn => &[
                "Ой, я тебя разбудил?",
                "Какая мягкая подушка!",
                "Тсс, спи дальше",
                "Извини, не заметил",
            ],
            Self::TowerFalls => &[
                "Падаем!",
                "Ой-ой, качает!",
                "Скорее, выровняй!",
                "Держитесь крепче!",
            ],
            Self::CatchCall => &["Ловлю!", "Мой!", "Бегу-бегу!", "Сюда, сюда!"],
            Self::Caught => &[
                "Фух, поймали!",
                "Мягкая посадка!",
                "Вот это ловкость!",
                "Спасибо, дружище!",
            ],
            Self::Missed => &[
                "Ой, не поймал!",
                "Дырявые лапки...",
                "Прости, солнце в глаза!",
                "В следующий раз точно!",
            ],
            Self::Strike => &["Страйк!", "Десять из десяти!", "Боулинг!", "Простите все!"],
            Self::Boo => &["Бу!", "А вот и я!", "Угадай, кто!", "Сюрприз!"],
            Self::Startled => &[
                "Эй! Напугал!",
                "Ну, погоди!",
                "Не смешно!",
                "А ну иди сюда!",
            ],
            Self::LeapfrogJump => &["Прыгаю!", "Прыг-скок!", "Мой ход!", "Лечу!"],
            Self::LeapfrogWait => &["Прыгай!", "Жду!", "Давай!", "Твой ход!"],
            Self::SocialInvite => &[
                "Кто со мной?",
                "Поиграем?",
                "Есть желающие?",
                "Друзья, я тут!",
                "Крабья компания!",
            ],
            Self::SocialBusy => &[
                "Друзья пока заняты",
                "Некому сейчас играть",
                "Подожду друзей",
                "Все пока при деле",
            ],
            Self::SocialSelfBusy => &[
                "Я сейчас занят",
                "Сейчас не до игры",
                "Чуть позже поиграем",
                "Мне нужна передышка",
            ],
            Self::SocialTooFar => &[
                "Друзья на другой площадке",
                "Не добраться до друзей",
                "Мы слишком далеко",
                "Нужна общая площадка",
            ],
            Self::SocialNoRoom => &[
                "Здесь не разыграться",
                "Нужно больше места",
                "Тут для игры тесно",
                "Попробуем на просторе",
            ],
            Self::TowerLowCeiling => &[
                "Потолок слишком низкий",
                "Тут башня не поместится",
                "Нужен потолок повыше",
                "Головой в потолок упрусь",
            ],
            Self::TowerNoRoom => &[
                "Мало места для башни",
                "Нужна площадка пошире",
                "Тут тесновато для всех",
                "Для башни нужна опора шире",
            ],
            Self::FolderFocused => &[
                "Снова к папкам?",
                "Чего ищем?",
                "Я тоже посмотрю",
                "Что у нас здесь?",
                "Нашлось что-нибудь?",
                "Папочные дела!",
            ],
            Self::Climb => &[
                "Попробую забраться",
                "Лапками вверх!",
                "Что там наверху?",
                "Найду за что зацепиться",
            ],
            Self::Rest => &[
                "Посижу немножко",
                "Передышка для лапок",
                "Мне и тут хорошо",
                "Устроюсь поудобнее",
            ],
            Self::Sleep => &[
                "Разбудишь потом?",
                "Ушёл в крабьи сны",
                "Лапки отдыхают",
                "Ещё пять минуточек...",
            ],
            Self::Knocked => &[
                "Ой-ой-ой!",
                "Меня сбили!",
                "Кувырок!",
                "Полетели-и!",
                "Ух, вот это удар!",
                "Э-эй, полегче!",
            ],
            Self::Dizzy => &[
                "Всё кружится...",
                "Где верх, где низ?",
                "Звёздочки...",
                "Голова кругом",
                "Сейчас, отдышусь...",
            ],
            Self::Recovered => &[
                "Я в порядке!",
                "Цел и невредим",
                "Лапки на месте",
                "Снова в строю",
                "Фух, приземлился",
            ],
            Self::Present => &[
                "Это тебе!",
                "У меня подарок!",
                "Угадай, что внутри!",
                "Открывай скорее!",
            ],
            Self::PresentReply => &[
                "Вот это сюрприз!",
                "Ого, это мне?",
                "Такого я не ждал!",
                "Ну ты даёшь!",
            ],
            Self::Fireworks => &["Ура-а!", "Красота!", "Ого! Вот это да!", "Ещё, ещё!"],
            Self::NewYear => &[
                "С Новым годом!",
                "С Новым годом всех!",
                "Ура, Новый год!",
                "С праздником!",
            ],
            Self::ReadWindow => &[
                "Интере-есно...",
                "Кто это писал?",
                "Сколько букв!",
                "Потом дочитаю",
                "Всё понял. Хотя нет",
            ],
            Self::KnockWindow => &[
                "Тук-тук!",
                "Есть кто дома?",
                "Эй, там, внутри!",
                "Откройте, это я!",
            ],
            Self::PolishWindow => &[
                "Блестит!",
                "Чистота!",
                "Ни пятнышка",
                "Можно сказать спасибо",
            ],
            Self::WindowClosed => &[
                "Эй, я же читал!",
                "А куда оно делось?",
                "Только что тут было!",
                "Верни, пожалуйста",
            ],
            Self::ChinUps => &[
                "И раз... и два...",
                "Ещё разок!",
                "Зарядка!",
                "Видал, какие лапы?",
            ],
            Self::TypeAlong => &[
                "И я попечатаю!",
                "Кто быстрее?",
                "Работаем вместе!",
                "Тык-тык-тык!",
                "Мы почти закончили, да?",
            ],
            Self::BinFull => &[
                "О, сокровища!",
                "И кто это выбросил?",
                "Ещё хорошее!",
                "Это я возьму",
            ],
            Self::BinEmpty => &["Ау-у! Эхо!", "Ни крошки", "Чисто-то как", "Меня опередили"],
            Self::BinThrown => &[
                "Точно не нужно?",
                "Дай гляну!",
                "Стой, а что это было?",
                "Я бы оставил",
            ],
            Self::FolderPeek => &[
                "А что тут внутри?",
                "Одним глазком...",
                "Бумагой пахнет",
                "Там кто-нибудь есть?",
            ],
            Self::FolderStuck => &[
                "Помогите, застрял!",
                "Тяните меня!",
                "Раньше была шире",
                "Минуточку...",
            ],
            Self::FolderHide => &[
                "Меня тут нет",
                "Тсс, я прячусь",
                "Ку-ку!",
                "Ты меня не видишь",
            ],
            Self::ProgramDoor => &["Тук-тук!", "Доставка!", "Открыто?", "Есть кто на работе?"],
            Self::IconPush => &[
                "И-и раз!",
                "Приклеено, что ли?",
                "Не идёт",
                "Чуть-чуть левее!",
            ],
            Self::IconNew => &[
                "Что-то новенькое!",
                "А это откуда?",
                "Этого тут не было",
                "Сейчас измерим",
            ],
            Self::IconMoved => &[
                "Эй, я же тут стоял!",
                "Куда понесли?",
                "Меня подождите!",
                "Ой, а где пол?",
            ],
            Self::IconGone => &[
                "Только что тут был!",
                "Кто взял?",
                "Раз, и нету",
                "А я к нему привык",
            ],
            Self::Music => &["Моя песня!", "Погромче!", "Вот это ритм!", "Ещё разок!"],
            Self::FullHour => &["Ку-ку!", "Уже столько?", "Ровно!", "Как время летит"],
            Self::BatteryLow => &[
                "Мне бы розетку...",
                "Силы на исходе",
                "Покорми, а?",
                "Что-то... устал...",
            ],
            Self::BatteryFed => &[
                "О-о, хорошо!",
                "Я снова жив!",
                "Вот это заряд!",
                "Полный вперёд!",
            ],
            Self::WelcomeBack => &["Ты вернулся!", "Наконец-то!", "Я скучал!", "Где пропадал?"],
            Self::WindowRide => &["Лови волну!", "Уиии!", "Быстрее!", "Держусь!"],
            Self::WindowShaken => &["Землетрясение?", "Всё кружится", "Потише там!", "Ох..."],
            Self::PointerRests => &[
                "Уснула, что ли?",
                "Эй, стрелка!",
                "Не шевелится...",
                "Удобная штука",
            ],
            Self::PointerMoves => &["Она живая!", "Шевельнулась!", "Эй, я же опирался!", "Ой!"],
            Self::PeekABoo => &["Ку-ку, я тут!", "Меня не видно", "Меня тут нет", "Нашёл!"],
            Self::EdgeCaught => &["Держусь!", "Поймал край!", "Фух, зацепился", "Лезу наверх!"],
            Self::TowerWins => &[
                "Мы выше!",
                "Смотрите наверх!",
                "Наша выше!",
                "Эй, там, внизу!",
            ],
            Self::TowerLoses => &[
                "Это ненадолго!",
                "Ну погодите",
                "Нужен ещё один",
                "Так нечестно",
            ],
            Self::TowerEven => &["Ничья!", "Одинаковые!", "Прямо как мы!", "Привет, соседи!"],
            Self::Domino => &["Домино!", "Одна за другой!", "И следующая!", "Вот это ряд!"],
            Self::Splat => &["Шмяк!", "Кто тут стену поставил?", "Я блинчик", "Ой, стена"],
            Self::Train => &[
                "Ту-ту-у!",
                "Поехали! Чух-чух!",
                "Следующая остановка: край!",
                "Держитесь крепче!",
            ],
            Self::Snowballs => &[
                "Играем в снежки!",
                "Смотри, снег!",
                "Берегись, снежок!",
                "Свежий снежок!",
            ],
            Self::SnowballsReply => &[
                "Ну держись!",
                "Уже лапки замёрзли!",
                "Только не в лицо!",
                "Я не промахнусь!",
            ],
            Self::RoughPlay => &[
                "Давай поборемся!",
                "Сейчас толкну!",
                "Лови бочком!",
                "Шуточная потасовка!",
                "Защищайся!",
            ],
            Self::RoughPlayReply => &[
                "Ну давай!",
                "Я готов!",
                "Не сдвинешь!",
                "Попробуй-ка!",
                "Держусь крепко!",
            ],
            Self::PlayTumble => &["Уи-и-и!", "Ха, кувырок!", "Лечу-у-у!", "Хи-хи, опрокинул!"],
            Self::PlayLaugh => &[
                "Ещё разок!",
                "Вот это было весело!",
                "Ха-ха, твоя взяла!",
                "Реванш!",
                "Я даже не устал",
            ],
        }
    }
    fn ambient(self) -> bool {
        matches!(self, Self::NewWindow | Self::VideoPeek)
    }
}

const KEYS: usize = EVENT_COUNT + crate::activities::CATALOG.len();
#[derive(Clone, Debug)]
pub struct Dialogue {
    rng: u64,
    previous: [u8; KEYS],
    recent: [Option<&'static str>; 4],
    recent_at: usize,
    last_key: Option<usize>,
    last_time: f64,
    ambient_after: f64,
    frequency: u8,
}
impl Dialogue {
    pub fn new(pet_id: u64) -> Self {
        Self {
            rng: pet_id
                .wrapping_mul(0xD1342543DE82EF95)
                .wrapping_add(0x9E3779B97F4A7C15),
            previous: [u8::MAX; KEYS],
            recent: [None; 4],
            recent_at: 0,
            last_key: None,
            last_time: f64::NEG_INFINITY,
            ambient_after: 0.0,
            frequency: 50,
        }
    }
    pub fn allow_frequency(&mut self, frequency: u8) -> bool {
        self.frequency = frequency;
        if frequency >= 50 {
            return true;
        }
        if frequency == 0 {
            return false;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng % 50 < frequency as u64
    }
    pub fn event(&mut self, event: SpeechEvent, now: f64) -> Option<&'static str> {
        let refusal = event.explicit_feedback();
        self.select(event as usize, event.lines(), now, event.ambient(), refusal)
    }
    /// The number of a line of the scene; `activity_dialogue::moment` says when
    /// it is due.
    pub fn scene_line(&mut self, id: ActivityId, now: f64) -> Option<usize> {
        let bank = crate::activity_dialogue::lines()[id.index()];
        // Also when the user starts the same scene over at once.
        let text = self.select(EVENT_COUNT + id.index(), bank, now, false, true)?;
        bank.iter().position(|line| *line == text)
    }
    pub fn activity(&mut self, id: ActivityId, now: f64) -> Option<&'static str> {
        let bank = crate::activity_dialogue::lines().get(id.index())?;
        self.select(EVENT_COUNT + id.index(), bank, now, false, false)
    }
    fn select(
        &mut self,
        key: usize,
        bank: &'static [&'static str],
        now: f64,
        ambient: bool,
        explicit_refusal: bool,
    ) -> Option<&'static str> {
        if !now.is_finite()
            || bank.is_empty()
            || (!explicit_refusal && self.last_key == Some(key) && now - self.last_time < 1.2)
            || (ambient && now < self.ambient_after)
        {
            return None;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let start = (self.rng as usize) % bank.len();
        let index = (0..bank.len())
            .map(|offset| (start + offset) % bank.len())
            .find(|&i| self.previous[key] != i as u8 && !self.recent.contains(&Some(bank[i])))
            .or_else(|| {
                (0..bank.len())
                    .map(|offset| (start + offset) % bank.len())
                    .find(|&i| self.previous[key] != i as u8)
            })
            .unwrap_or(start);
        let text = bank[index];
        self.previous[key] = index as u8;
        self.recent[self.recent_at] = Some(text);
        self.recent_at = (self.recent_at + 1) % 4;
        self.last_key = Some(key);
        self.last_time = now;
        self.ambient_after = now + 200.0 / self.frequency.max(1) as f64;
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn events_have_short_distinct_variants_and_no_instant_repeats() {
        for event in ALL_EVENTS {
            let bank = event.lines();
            assert!(bank.len() >= 4);
            let unique: std::collections::HashSet<_> = bank.iter().collect();
            assert_eq!(unique.len(), bank.len(), "{event:?}");
            assert!(bank
                .iter()
                .all(|line| !line.trim().is_empty() && line.chars().count() <= 40));
        }
        let mut speech = Dialogue::new(7);
        let mut previous = None;
        let mut seen = std::collections::HashSet::new();
        for step in 0..40 {
            let line = speech
                .event(SpeechEvent::FolderOpened, step as f64 * 2.0)
                .unwrap();
            assert_ne!(Some(line), previous);
            assert!(line.chars().count() <= 40);
            seen.insert(line);
            previous = Some(line);
        }
        assert!(seen.len() >= 4);
        assert!(speech.event(SpeechEvent::FolderOpened, 78.1).is_none());
    }
    #[test]
    fn every_activity_uses_its_bank_and_keeps_recent_choices_varied() {
        for spec in crate::activities::CATALOG {
            let bank = crate::activity_dialogue::lines()[spec.id.index()];
            assert!(bank.len() >= 4, "{}", spec.slug);
            assert!(bank
                .iter()
                .all(|s| !s.trim().is_empty() && s.chars().count() <= 40));
            let mut speech = Dialogue::new(8);
            let mut last = None;
            for step in 0..12 {
                let line = speech.activity(spec.id, step as f64 * 2.0).unwrap();
                assert!(bank.contains(&line));
                assert_ne!(Some(line), last);
                last = Some(line);
            }
        }
    }
    #[test]
    fn ambient_chatter_does_not_replace_a_fresh_action() {
        let mut speech = Dialogue::new(1);
        assert!(speech.event(SpeechEvent::Wake, 0.0).is_some());
        assert!(speech.event(SpeechEvent::NewWindow, 1.0).is_none());
        assert!(speech.event(SpeechEvent::FolderOpened, 1.0).is_some());
    }
}
