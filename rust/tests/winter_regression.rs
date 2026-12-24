//! What winter changes: pets that wear hats throw snowballs of their own
//! accord, the others only when the user asks for it.
use claude_mascot::{
    engine::{Pet, Skin, State},
    settings::is_winter,
    social::{SocialCoordinator, SocialKind},
    Rect, Vec2, World,
};

const STEP: f64 = 1.0 / 60.0;
const FLOOR: f64 = 1040.0;

/// How many of the games that begin within 40 minutes are snowball fights.
fn fights(winter: bool) -> (u64, usize) {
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
            p.winter = winter;
            p
        })
        .collect();
    let mut social = SocialCoordinator::new();
    let (mut started, mut snow) = (0, 0);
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
        }
    }
    (started, snow)
}

#[test]
fn snowballs_fly_of_their_own_accord_in_winter_only() {
    let (started, snow) = fights(false);
    assert!(started > 10, "{started} games");
    assert_eq!(snow, 0);
    let (started, snow) = fights(true);
    assert!(snow > 0, "no snow in {started} games");
    assert!(snow * 2 <= started as usize, "{snow} of {started}");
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
