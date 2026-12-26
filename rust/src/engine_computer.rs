//! What a pet makes of the computer: music, the full hour, the battery and the
//! user who comes back. See `World::computer`: facts only, no titles.
use super::{sight_runtime::COMPUTER, Pet, State};
use crate::activities::Answer;
use crate::dialogue::SpeechEvent;
use crate::World;

/// Seconds without the user until coming back is worth a jump, and so long the
/// pet may take to notice it.
const AWAY: f64 = 300.0;
const LATE: f64 = 15.0;
/// So long without the user it stays awake for the music.
const LISTENS: f64 = 900.0;
/// So little is left in the battery, and so long until it complains again.
const LOW: u8 = 15;
const COMPLAINS: f64 = 240.0;
const FULL: f64 = 90.0;
/// It listens for so long before it moves to the music.
const EARS: f64 = 2.0;

/// What it remembers of the computer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComputerPlay {
    /// How long the music has been playing, and the pause between two dances.
    music: f64,
    rest: f64,
    dances: u8,
    /// The hour it has thought about, and whether it will call it.
    hour: Option<(u8, bool)>,
    charging: Option<bool>,
    /// Until when it may be glad about the charger, or about the user.
    fed: f64,
    /// A loose plug is not worth a jolt every time.
    full: f64,
    away: bool,
    back: f64,
    tired: f64,
    /// What it will say, and when.
    line: Option<(SpeechEvent, f64)>,
}

impl ComputerPlay {
    pub const NEW: Self = Self {
        music: 0.0,
        rest: 0.0,
        dances: 0,
        hour: None,
        charging: None,
        fed: 0.0,
        full: 0.0,
        away: false,
        back: 0.0,
        tired: 0.0,
        line: None,
    };
}

fn is_about_it(answer: Answer) -> bool {
    matches!(
        answer,
        Answer::Listen(_) | Answer::Cuckoo(_) | Answer::Drained | Answer::Charged | Answer::Welcome
    )
}

impl Pet {
    /// In every step: what has changed, its line, and the end of a dance when
    /// the music stops.
    pub(super) fn follow_computer(&mut self, dt: f64, world: &World) {
        let play = &mut self.computer_play;
        for rest in [
            &mut play.rest,
            &mut play.fed,
            &mut play.full,
            &mut play.back,
            &mut play.tired,
        ] {
            *rest = (*rest - dt).max(0.0);
        }
        let now = world.computer;
        play.music = if now.music { play.music + dt } else { 0.0 };
        if now.hour.is_none() {
            play.hour = None;
        }
        let charging = now.battery.map(|battery| battery.charging);
        if charging == Some(false) {
            play.fed = 0.0;
        }
        if play.charging == Some(false) && charging == Some(true) && play.full <= 0.0 {
            play.fed = LATE;
            // Not hungry any more.
            play.tired = 0.0;
        }
        play.charging = charging.or(play.charging);
        if world.idle_seconds.is_finite() {
            // Whoever watches or listens is there.
            let there = now.playing || now.music || world.video_window.is_some();
            if world.idle_seconds >= AWAY && !there {
                play.away = true;
            } else if play.away && world.idle_seconds < 2.0 {
                play.away = false;
                play.back = LATE;
            }
        }

        let busy = self
            .watch
            .map(|w| w.1)
            .filter(|&answer| self.state == State::Watch && is_about_it(answer));
        let Some(answer) = busy else {
            self.computer_play.line = None;
            return;
        };
        let over = matches!(answer, Answer::Listen(_)) && !now.music;
        if over || !self.auto_reactions || self.quiet_mode || self.activity_intensity == 0 {
            self.computer_play.line = None;
            self.end_watch();
            return;
        }
        let due = |line: &(SpeechEvent, f64)| self.state_time >= line.1;
        if let Some((event, _)) = self.computer_play.line.filter(due) {
            self.computer_play.line = None;
            self.speak(event, 2.4);
        }
    }

    /// A video, music or anything else that plays: no time to sleep.
    pub(super) fn has_something_on(&self, world: &World) -> bool {
        world.video_window.is_some()
            || (world.computer.playing || world.computer.music)
                && world.idle_seconds < LISTENS
                && self.auto_reactions
                && !self.quiet_mode
                && self.activity_intensity > 0
    }

    fn begins_about_it(&mut self, answer: Answer, line: SpeechEvent, at: f64) -> bool {
        self.cancel_auto_pursuit();
        self.attention_time = 0.0;
        self.attention_target = None;
        self.hush();
        self.answer_by_itself(answer);
        // All of them may be glad, but they do not all shout.
        let speaks = !self.company || self.random_chance(0.35);
        self.computer_play.line = speaks.then_some((line, at));
        true
    }

    /// An idle moment. True if it has begun something. While the computer does
    /// nothing special no random number is drawn here.
    pub(super) fn plays_with_computer(&mut self, dt: f64, world: &World) -> bool {
        if !self.auto_reactions
            || self.quiet_mode
            || self.activity_intensity == 0
            || world.fullscreen_active()
        {
            return false;
        }
        let now = world.computer;
        let play = &self.computer_play;
        let new_hour = now.hour.is_some_and(|hour| {
            (1..=12).contains(&hour) && play.hour.is_none_or(|known| known.0 != hour || known.1)
        });
        let something =
            play.back > 0.0 || play.fed > 0.0 || new_hour || play.music > EARS && play.rest <= 0.0;
        if something && self.goes_into_sight(COMPUTER, world) {
            return true;
        }
        if self.computer_play.back > 0.0 {
            self.computer_play.back = 0.0;
            return self.begins_about_it(Answer::Welcome, SpeechEvent::WelcomeBack, 0.5);
        }
        if self.computer_play.fed > 0.0 {
            self.computer_play.fed = 0.0;
            self.computer_play.full = FULL;
            return self.begins_about_it(Answer::Charged, SpeechEvent::BatteryFed, 1.6);
        }
        if let Some(hour) = now.hour.filter(|hour| (1..=12).contains(hour)) {
            let (_, calls) = match self.computer_play.hour {
                Some(known) if known.0 == hour => known,
                _ => {
                    // Of several clocks not all go.
                    let calls = !self.company || self.random_chance(0.5);
                    *self.computer_play.hour.insert((hour, calls))
                }
            };
            if calls {
                self.computer_play.hour = Some((hour, false));
                return self.begins_about_it(Answer::Cuckoo(hour), SpeechEvent::FullHour, 1.0);
            }
        }
        let low = now
            .battery
            .is_some_and(|battery| battery.percent <= LOW && !battery.charging);
        if low && self.computer_play.tired <= 0.0 && self.random_chance(dt / 4.0) {
            self.computer_play.tired = COMPLAINS * (1.0 + 0.5 * self.random());
            return self.begins_about_it(Answer::Drained, SpeechEvent::BatteryLow, 1.2);
        }
        if self.computer_play.music > EARS
            && self.computer_play.rest <= 0.0
            && self.random_chance(dt / 2.0)
        {
            let play = &mut self.computer_play;
            let way = play.dances % 3;
            play.dances = play.dances.wrapping_add(1);
            // Two or three in a row, and then something else for a while.
            let eager = 50.0 / f64::from(self.activity_intensity.clamp(25, 100));
            // The longer it has been playing the less often: it is no news.
            let (again, rest) = match self.computer_play.music {
                ..=120.0 => (0.6, 25.0),
                ..=600.0 => (0.25, 60.0),
                _ => (0.0, 110.0),
            };
            let pause = if self.random_chance(again) {
                0.0
            } else {
                rest * (1.0 + 1.2 * self.random()) * eager
            };
            self.computer_play.rest = Answer::Listen(way).duration() + pause;
            // It does not talk through the whole song.
            let begun = self.begins_about_it(Answer::Listen(way), SpeechEvent::Music, 1.4);
            if way != 0 {
                self.computer_play.line = None;
            }
            return begun;
        }
        false
    }
}
