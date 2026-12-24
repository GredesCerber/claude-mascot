//! A train of pets: it lines up, rides without gaps, turns round at the end of
//! the floor, and closes up when the user takes somebody out.
use claude_mascot::{
    engine::{Command, Pet, State},
    social::{SocialKind, SocialRole},
    Rect, Vec2, WindowInfo,
};
mod desk;
use desk::{Desk, FLOOR, STEP};

fn rides(p: &Pet) -> bool {
    p.social.is_some_and(|s| s.kind == SocialKind::Train)
}

fn leader(desk: &Desk) -> Option<usize> {
    desk.pets.iter().position(|p| {
        p.social
            .is_some_and(|s| s.kind == SocialKind::Train && s.role == SocialRole::Initiator)
    })
}

/// Places from the first wagon to the last one along the way it goes.
fn gaps(desk: &Desk) -> Vec<f64> {
    let mut x: Vec<_> = desk
        .pets
        .iter()
        .filter(|p| rides(p))
        .map(|p| p.pos.x)
        .collect();
    x.sort_by(f64::total_cmp);
    x.windows(2).map(|two| two[1] - two[0]).collect()
}

fn departed(count: u64, scale: f64) -> Desk {
    let mut desk = Desk::new(count, scale);
    desk.run(0.3);
    desk.social.request_for(2, Some(SocialKind::Train));
    for _ in 0..(8.0 / STEP) as usize {
        desk.step();
        let moves = leader(&desk).is_some_and(|i| desk.pets[i].state == State::Run);
        if moves {
            desk.run(1.0);
            return desk;
        }
    }
    let states: Vec<_> = desk.pets.iter().map(|p| (p.pos.x, p.state)).collect();
    panic!("it never leaves: {states:?}");
}

#[test]
fn everybody_rides_close_together_and_there_and_back() {
    for (count, scale) in [(3, 1.0), (5, 1.0), (3, 1.5), (2, 1.0)] {
        let mut desk = departed(count, scale);
        let mut leaders = std::collections::BTreeSet::new();
        let mut last: Vec<_> = desk.pets.iter().map(|p| p.pos.x).collect();
        let mut time = 0.0;
        while desk.pets.iter().any(rides) {
            leaders.extend(leader(&desk));
            for gap in gaps(&desk) {
                let short = gap / scale;
                assert!(
                    (50.0..95.0).contains(&short),
                    "{count} at {scale}, {time:.2}: {short}"
                );
            }
            desk.step();
            time += STEP;
            for (p, x) in desk.pets.iter().zip(&mut last) {
                assert!((p.pos.y - FLOOR).abs() < 1.0);
                assert!((p.pos.x - *x).abs() < 300.0 * STEP, "a jump");
                *x = p.pos.x;
            }
            assert!(time < 20.0, "it rides forever");
        }
        assert!(time > 9.0, "{count} at {scale}: only {time} s");
        assert!(leaders.len() > 1, "{count} at {scale}: it never turned");
        assert_eq!(desk.social.stats.completed, 1);
        desk.run(3.0);
        assert!(desk
            .pets
            .iter()
            .all(|p| p.social.is_none() && p.state != State::Social));
    }
}

#[test]
fn whoever_is_taken_out_leaves_no_gap() {
    let mut desk = departed(4, 1.0);
    let mut order: Vec<_> = (0..4).collect();
    order.sort_by(|&a, &b| desk.pets[a].pos.x.total_cmp(&desk.pets[b].pos.x));
    let out = order[1];
    let at = desk.pets[out].pos;
    desk.carry(out, Vec2::new(at.x, 300.0));
    assert!(!rides(&desk.pets[out]));
    for _ in 0..(1.5 / STEP) as usize {
        desk.pets[out].drag_to(Vec2::new(at.x, 300.0));
        desk.step();
    }
    assert_eq!(desk.pets.iter().filter(|p| rides(p)).count(), 3);
    assert!(gaps(&desk).iter().all(|gap| (50.0..95.0).contains(gap)));
    // One alone is no train.
    for who in [order[0], order[2]] {
        let at = desk.pets[who].pos;
        desk.carry(who, Vec2::new(at.x, 300.0));
        desk.let_go(who);
    }
    desk.let_go(out);
    desk.run(4.0);
    assert!(!desk.pets.iter().any(rides));
}

#[test]
fn it_stops_before_a_stranger_and_needs_room() {
    // Somebody sleeps on the way.
    let mut desk = departed(4, 1.0);
    desk.run(16.0);
    desk.pets[3].pos = Vec2::new(1300.0, FLOOR);
    desk.pets[3].state = State::Idle;
    let world = desk.world.clone();
    desk.pets[3].command(Command::Sleep, &world);
    for (p, x) in desk.pets.iter_mut().zip([500.0, 590.0, 680.0]) {
        p.pos = Vec2::new(x, FLOOR);
        p.state = State::Idle;
    }
    desk.social.request_for(1, Some(SocialKind::Train));
    for _ in 0..(15.0 / STEP) as usize {
        desk.step();
        for p in desk.pets.iter().take(3) {
            assert!(p.pos.x < 1300.0 - 70.0, "{}", p.pos.x);
        }
    }
    assert!((desk.pets[3].pos.x - 1300.0).abs() < 2.0);

    // On a short window there is nowhere to go.
    let mut desk = Desk::new(3, 1.0);
    let rect = Rect::new(700.0, 500.0, 360.0, 300.0);
    desk.world.windows = vec![WindowInfo {
        id: 7,
        rect,
        title: String::new(),
        active: true,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    }];
    for (p, x) in desk.pets.iter_mut().zip([780.0, 870.0, 960.0]) {
        p.pos = Vec2::new(x, rect.y - 2.0);
        p.state = State::Fall;
    }
    desk.run(1.0);
    desk.social.request_for(1, Some(SocialKind::Train));
    for _ in 0..(4.0 / STEP) as usize {
        desk.step();
        assert!(!desk.pets.iter().any(rides));
    }
}

#[test]
fn it_passes_whoever_gets_off_and_leaves_on_the_free_side() {
    // The user tells one in the middle to sleep.
    let mut desk = departed(4, 1.0);
    let mut order: Vec<_> = (0..4).collect();
    order.sort_by(|&a, &b| desk.pets[a].pos.x.total_cmp(&desk.pets[b].pos.x));
    let out = order[1];
    let world = desk.world.clone();
    desk.pets[out].command(Command::Sleep, &world);
    let bed = desk.pets[out].pos.x;
    desk.run(2.0);
    assert!((desk.pets[out].pos.x - bed).abs() < 2.0, "it is shoved");
    assert_eq!(desk.pets.iter().filter(|p| rides(p)).count(), 3);

    // Somebody sleeps right beside them: they leave the other way.
    let mut desk = Desk::new(3, 1.0);
    for (p, x) in desk.pets.iter_mut().zip([700.0, 790.0, 920.0]) {
        p.pos.x = x;
    }
    let world = desk.world.clone();
    desk.pets[2].command(Command::Sleep, &world);
    desk.run(0.3);
    desk.social.request_for(1, Some(SocialKind::Train));
    desk.run(5.0);
    assert!(rides(&desk.pets[0]) && rides(&desk.pets[1]));
    assert!(desk.pets[0].pos.x < 500.0, "{}", desk.pets[0].pos.x);
}
