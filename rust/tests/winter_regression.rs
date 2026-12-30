//! What winter changes: pets that wear hats throw snowballs of their own
//! accord, the others only when the user asks for it. Presents know no season.
use claude_mascot::{
    engine::{Pet, Skin, State},
    holidays::Holiday,
    settings::{is_winter, year_ends_in},
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

/// How many games begin within 40 minutes, and how many of them are snowball
/// fights and presents.
fn games(winter: bool) -> (u64, usize, usize) {
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, 1920.0, FLOOR)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    let mut pets: Vec<_> = [800.0, 960.0]
        .into_iter()
        .enumerate()
        .map(|(i, x)| {
            let mut p = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(x, FLOOR));
            p.holiday = winter.then_some(Holiday::NewYear);
            p
        })
        .collect();
    let mut social = SocialCoordinator::new();
    let (mut started, mut snow, mut presents) = (0, 0, 0);
    for _ in 0..(40.0 * 60.0 / STEP) as usize {
        for (p, x) in pets.iter_mut().zip([800.0, 960.0]) {
            // Always in the mood, and never far away.
            p.satisfaction = 80.0;
            if p.social.is_none() && p.state == State::Idle {
                p.pos = Vec2::new(x, FLOOR);
            }
            p.update(STEP, &world);
        }
        social.update(STEP, pets.iter_mut(), &world);
        if social.stats.started > started {
            started = social.stats.started;
            let kind = pets[0].social.map(|s| s.kind);
            snow += usize::from(kind == Some(SocialKind::Snowballs));
            presents += usize::from(kind == Some(SocialKind::Present));
        }
    }
    (started, snow, presents)
}

#[test]
fn snowballs_fly_of_their_own_accord_in_winter_only_and_presents_all_year() {
    let (started, snow, presents) = games(false);
    assert!(started > 10, "{started} games");
    assert_eq!(snow, 0);
    assert!(presents > 0, "no presents in {started} games");
    assert!(presents * 3 <= started as usize, "{presents} of {started}");
    let (started, snow, presents) = games(true);
    assert!(presents > 0, "no presents in {started} games");
    assert!(snow > 0, "no snow in {started} games");
    let both = snow + presents;
    assert!(both * 3 <= 2 * started as usize, "{both} of {started}");
}

#[test]
fn winter_lasts_from_the_middle_of_december_to_the_middle_of_january() {
    for (month, day, winter) in [
        (12, 14, false),
        (12, 15, true),
        (12, 31, true),
        (1, 1, true),
        (1, 14, true),
        (1, 15, false),
        (7, 1, false),
        (0, 0, false),
    ] {
        assert_eq!(is_winter(month, day), winter, "{day}.{month}");
    }
}

#[test]
fn the_year_ends_once() {
    let day = 24.0 * 60.0 * 60.0;
    assert_eq!(year_ends_in((12, 31), day - 10.0), Some(10.0));
    assert_eq!(year_ends_in((12, 31), day - 0.5), Some(0.5));
    for (today, seconds) in [
        ((12, 31), 0.0),
        ((12, 31), day - 10.1),
        ((12, 31), day),
        ((1, 1), 0.0),
        ((12, 30), day - 5.0),
        ((11, 30), day - 5.0),
        ((0, 0), day - 5.0),
    ] {
        assert_eq!(year_ends_in(today, seconds), None, "{today:?} {seconds}");
    }
}
