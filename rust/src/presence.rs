//! Whether the pets are on the desktop, and when they come back.
use crate::language::text;
use crate::settings::DoNotDisturb;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Here,
    /// The user asked not to be disturbed.
    Resting,
    /// Hidden behind a game or a film for as long as it fills the screen.
    Fullscreen,
}

impl Presence {
    pub fn new(do_not_disturb: bool, fullscreen: bool) -> Self {
        if do_not_disturb {
            Self::Resting
        } else if fullscreen {
            Self::Fullscreen
        } else {
            Self::Here
        }
    }

    pub fn here(self) -> bool {
        self == Self::Here
    }
}

/// For how long the user does not want to be disturbed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    HalfHour,
    Hour,
    /// Until the next morning.
    Tomorrow,
    OpenEnd,
}

const DAY: u64 = 24 * 60 * 60;
const MORNING: u64 = 8 * 60 * 60;
/// Closer than this, "tomorrow" means the morning after the next one.
const SHORTEST_NIGHT: u64 = 3 * 60 * 60;

impl Rest {
    /// `now` counts seconds since the Unix epoch. `local` tells the seconds since
    /// the local midnight at such a moment.
    pub fn from(self, now: u64, local: impl Fn(u64) -> u64) -> DoNotDisturb {
        let end = match self {
            Self::HalfHour => now + 30 * 60,
            Self::Hour => now + 60 * 60,
            Self::Tomorrow => {
                let mut wait = (MORNING + DAY - local(now) % DAY) % DAY;
                if wait < SHORTEST_NIGHT {
                    wait += DAY;
                }
                // The clocks may change during the night.
                let end = now + wait;
                let late = (local(end) % DAY + DAY + DAY / 2 - MORNING) % DAY;
                end + DAY / 2 - late
            }
            Self::OpenEnd => return DoNotDisturb::OpenEnd,
        };
        DoNotDisturb::Until(end)
    }
}

/// "until 14:30", to stand after a word such as "Hidden".
pub fn end_text(rest: DoNotDisturb, now: u64, local: impl Fn(u64) -> u64) -> String {
    let DoNotDisturb::Until(end) = rest else {
        return text("until you bring them back", "пока не вернёшь").into();
    };
    // A deadline inside a minute reads as the minute in which it has passed.
    let minutes = (local(end) % DAY).div_ceil(60) % (24 * 60);
    let (hours, minutes) = (minutes / 60, minutes % 60);
    if end.saturating_sub(now) >= DAY - local(now) % DAY {
        crate::localized_format!(
            "until tomorrow, {}:{:02}",
            "до завтра, {}:{:02}",
            hours,
            minutes
        )
    } else {
        crate::localized_format!("until {}:{:02}", "до {}:{:02}", hours, minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{self, Language};

    /// A moment at which it is midnight in the test's time zone.
    const MIDNIGHT: u64 = 1_800_000_000 / DAY * DAY;

    fn at(hours: u64, minutes: u64) -> u64 {
        MIDNIGHT + hours * 3600 + minutes * 60
    }
    fn plain(moment: u64) -> u64 {
        moment % DAY
    }

    #[test]
    fn do_not_disturb_hides_pets_whether_or_not_something_fills_the_screen() {
        assert_eq!(Presence::new(false, false), Presence::Here);
        assert_eq!(Presence::new(false, true), Presence::Fullscreen);
        assert_eq!(Presence::new(true, false), Presence::Resting);
        assert_eq!(Presence::new(true, true), Presence::Resting);
        assert!(Presence::Here.here() && !Presence::Fullscreen.here());
    }

    #[test]
    fn short_rests_count_from_now_and_tomorrow_is_the_next_morning() {
        let now = at(14, 10);
        assert_eq!(
            Rest::HalfHour.from(now, plain),
            DoNotDisturb::Until(at(14, 40))
        );
        assert_eq!(Rest::Hour.from(now, plain), DoNotDisturb::Until(at(15, 10)));
        assert_eq!(Rest::OpenEnd.from(now, plain), DoNotDisturb::OpenEnd);
        for (now, end) in [
            (at(14, 10), at(24 + 8, 0)),
            (at(23, 59), at(24 + 8, 0)),
            // After midnight the user still means the coming morning.
            (at(0, 0), at(8, 0)),
            (at(4, 59), at(8, 0)),
            // An early riser does not.
            (at(5, 1), at(24 + 8, 0)),
            (at(8, 0), at(24 + 8, 0)),
        ] {
            let rest = Rest::Tomorrow.from(now, plain);
            assert_eq!(rest, DoNotDisturb::Until(end));
            assert!(rest.active(now), "no choice may count as a wrong clock");
        }
    }

    #[test]
    fn tomorrow_is_eight_by_the_local_clock_even_when_the_clocks_change() {
        for shift in [-3600i64, 3600] {
            let change = at(24 + 2, 0);
            let local = |moment: u64| {
                (moment as i64 + if moment >= change { shift } else { 0 }) as u64 % DAY
            };
            for now in [at(5, 1), at(20, 0), at(23, 30)] {
                let rest = Rest::Tomorrow.from(now, local);
                let DoNotDisturb::Until(end) = rest else {
                    panic!()
                };
                assert_eq!(local(end), MORNING);
                assert!(rest.active(now));
            }
        }
    }

    #[test]
    fn the_end_is_told_as_a_time_of_today_or_tomorrow() {
        let told = |end, now| end_text(DoNotDisturb::Until(end), now, plain);
        assert_eq!(told(at(14, 5), at(13, 35)), "until 14:05");
        assert_eq!(told(at(14, 5) + 1, at(13, 35)), "until 14:06");
        assert_eq!(told(at(24, 10), at(23, 40)), "until tomorrow, 0:10");
        assert_eq!(told(at(8, 0), at(1, 0)), "until 8:00");
        assert_eq!(
            end_text(DoNotDisturb::OpenEnd, 0, plain),
            "until you bring them back"
        );
        language::set(Language::Russian);
        assert_eq!(told(at(24 + 8, 0), at(20, 0)), "до завтра, 8:00");
        assert_eq!(told(at(14, 5), at(13, 35)), "до 14:05");
        language::set(Language::English);
    }
}
