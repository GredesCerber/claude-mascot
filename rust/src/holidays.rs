//! The days of the year when pets dress up: the same everywhere, by the date
//! of the computer. Feasts whose date moves are left out.
use crate::settings::is_winter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holiday {
    /// Around New Year. There is snow to play with as well.
    NewYear,
    Valentine,
    WomensDay,
    AprilFools,
    /// The International Day of Human Space Flight.
    SpaceFlight,
    EarthDay,
    ChildrensDay,
    TeachersDay,
    Halloween,
}

/// Month and day.
type Date = (u16, u16);

/// First and last day. New Year is `is_winter`.
const DAYS: [(Holiday, Date, Date); 8] = [
    (Holiday::Valentine, (2, 12), (2, 14)),
    (Holiday::WomensDay, (3, 6), (3, 8)),
    (Holiday::AprilFools, (4, 1), (4, 1)),
    (Holiday::SpaceFlight, (4, 12), (4, 12)),
    (Holiday::EarthDay, (4, 22), (4, 22)),
    (Holiday::ChildrensDay, (6, 1), (6, 1)),
    (Holiday::TeachersDay, (10, 5), (10, 5)),
    (Holiday::Halloween, (10, 25), (10, 31)),
];

impl Holiday {
    pub const ALL: [Self; 9] = [
        Self::NewYear,
        Self::Valentine,
        Self::WomensDay,
        Self::AprilFools,
        Self::SpaceFlight,
        Self::EarthDay,
        Self::ChildrensDay,
        Self::TeachersDay,
        Self::Halloween,
    ];

    /// What is celebrated on this day.
    pub fn on(month: u16, day: u16) -> Option<Self> {
        if is_winter(month, day) {
            return Some(Self::NewYear);
        }
        DAYS.iter()
            .find(|(_, first, last)| (*first..=*last).contains(&(month, day)))
            .map(|(holiday, ..)| *holiday)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_holiday_has_its_days_and_most_of_the_year_has_none() {
        let mut days = [0; 9];
        let mut plain = 0;
        for month in 1..=12 {
            for day in 1..=31 {
                match Holiday::on(month, day) {
                    Some(holiday) => days[holiday as usize] += 1,
                    None => plain += 1,
                }
            }
        }
        assert_eq!(days, [31, 3, 3, 1, 1, 1, 1, 1, 7]);
        assert_eq!(plain, 12 * 31 - 49);
        assert_eq!(
            Holiday::ALL.map(|h| h as usize),
            [0, 1, 2, 3, 4, 5, 6, 7, 8]
        );
    }

    #[test]
    fn a_holiday_begins_and_ends_on_time() {
        for (month, day, holiday) in [
            (12, 14, None),
            (12, 15, Some(Holiday::NewYear)),
            (1, 14, Some(Holiday::NewYear)),
            (1, 15, None),
            (2, 11, None),
            (2, 12, Some(Holiday::Valentine)),
            (2, 14, Some(Holiday::Valentine)),
            (2, 15, None),
            (3, 8, Some(Holiday::WomensDay)),
            (3, 9, None),
            (10, 24, None),
            (10, 25, Some(Holiday::Halloween)),
            (10, 31, Some(Holiday::Halloween)),
            (11, 1, None),
            // The date is not known.
            (0, 0, None),
        ] {
            assert_eq!(Holiday::on(month, day), holiday, "{day}.{month}");
        }
    }
}
