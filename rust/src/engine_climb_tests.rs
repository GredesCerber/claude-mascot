//! The engine's side of the way over a rim: where the pet is, and when.
use super::*;

const RECT: Rect = Rect {
    x: 700.0,
    y: 500.0,
    w: 500.0,
    h: 540.0,
};
const FLOOR: f64 = 1040.0;
const STEP: f64 = 1.0 / 240.0;

fn world() -> World {
    let mut world = World {
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    world.windows.push(WindowInfo {
        id: 9,
        rect: RECT,
        title: String::new(),
        active: false,
        fullscreen: false,
        is_file_manager: false,
        is_desktop_icon: false,
    });
    world
}

/// Climbs already, with the rim `gap` sprite pixels over its feet.
fn climber(world: &World, scale: f64, side: f64, gap: f64, way: Option<usize>) -> Pet {
    let rect = world.windows[0].rect;
    let edge = if side < 0.0 { rect.x } else { rect.right() };
    let mut p = Pet::new(
        1,
        Skin::Claude,
        Vec2::new(edge + side * 24.0 * scale, rect.y + gap * scale),
    );
    p.state = State::Idle;
    p.display_scale = scale;
    p.auto_activities = false;
    p.auto_reactions = false;
    p.activity_intensity = 0;
    p.frequencies.wandering = 0;
    p.frequencies.exploration = 0;
    p.show_variant(way);
    p.command(Command::Climb, world);
    assert_eq!(p.state, State::Climb);
    p
}

/// Until `after` seconds have passed since the grip.
fn finishing(world: &World, side: f64, way: usize, after: f64) -> Pet {
    let mut p = climber(world, 1.0, side, 80.0, Some(way));
    let mut grip = None;
    for _ in 0..2000 {
        p.update(STEP, world);
        grip = grip.or(p.climb_finish.map(|finish| finish.at));
        if grip.is_some_and(|at| p.time - at >= after) {
            return p;
        }
    }
    panic!("no grip");
}

#[test]
fn every_way_is_on_top_when_its_picture_is_at_any_frame_rate() {
    let w = world();
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for (side, way) in [(-1.0, 0), (1.0, 1), (-1.0, 2), (1.0, 3), (-1.0, 4)] {
            let edge = if side < 0.0 { RECT.x } else { RECT.right() };
            for fps in [30.0, 48.0, 60.0, 144.0, 240.0] {
                let step = 1.0 / fps;
                let mut p = climber(&w, scale, side, 130.0, Some(way));
                let mut finish = None;
                let (mut up, mut landed) = (None, None);
                let place = format!("{scale} {side} {way} {fps}");
                while p.state != State::Idle {
                    let before = p.pos;
                    p.update(step, &w);
                    assert!(p.time < 8.0, "{place}");
                    finish = finish.or(p.climb_finish);
                    let Some(finish) = finish else { continue };
                    let t = p.time - finish.at;
                    assert_eq!(finish.way, way);
                    // Up beside the window, then inwards on top of it.
                    assert!(p.pos.y <= before.y && (p.pos.x - before.x) * side <= 0.0);
                    if p.state == State::Climb {
                        assert_eq!(p.pos.x, edge + side * 24.0 * scale, "{place}");
                        assert!(t < finish.pace().up, "{place} {t}");
                    } else {
                        assert_eq!(p.pos.y, RECT.y, "{place}");
                        up.get_or_insert(t);
                    }
                    if finish.landed(p.time) {
                        landed.get_or_insert(t);
                        let inside = (edge - p.pos.x) * side - 24.0 * scale;
                        assert!(inside.abs() < 1e-6, "{place}: {inside}");
                    }
                }
                let pace = finish.unwrap().pace();
                assert!(up.unwrap() - pace.up < step, "{place}");
                assert!(landed.unwrap() - pace.land < step, "{place}");
                let idle = p.time - finish.unwrap().at - pace.land;
                assert!((0.12..0.18 + step).contains(&idle), "{place}: {idle}");
                assert!(p.climb_finish.is_none());
            }
        }
    }
}

#[test]
fn a_finish_can_be_stopped_at_any_moment() {
    for way in 0..5 {
        for (after, side) in [
            (0.03, -1.0),
            (0.17, 1.0),
            (0.30, -1.0),
            (0.42, 1.0),
            (0.60, -1.0),
            (0.90, 1.0),
            (1.40, -1.0),
            (2.90, 1.0),
        ] {
            for reason in [
                "sit",
                "sleep",
                "wander",
                "scene",
                "jump",
                "drag",
                "throw",
                "contact",
                "knock",
                "closed",
                "moved",
                "teleport",
                "covered",
                "fullscreen",
                "narrow",
            ] {
                let mut w = world();
                let mut p = finishing(&w, side, way, after);
                let place = format!("{reason} way {way} at {after}");
                match reason {
                    "sit" => p.command(Command::Sit, &w),
                    "sleep" => p.command(Command::Sleep, &w),
                    "wander" => p.command(Command::Wander, &w),
                    "scene" => p.command(Command::Activity(CATALOG[76].id), &w),
                    "jump" => p.jump(),
                    "drag" | "throw" => {
                        p.drag_to(p.pos);
                        p.update(STEP, &w);
                        assert!(p.climb_finish.is_none() && p.dragging, "{place}");
                        p.release(if reason == "drag" {
                            Vec2::default()
                        } else {
                            Vec2::new(-side * 500.0, -400.0)
                        });
                    }
                    "contact" => {
                        p.contact_impact(Vec2::new(side * 300.0, -100.0), true, None);
                        assert!(p.climb_finish.is_none(), "{place}");
                    }
                    "knock" => {
                        assert!(p.knock_back(Knock {
                            direction: side,
                            strength: 500.0,
                        }));
                        assert!(p.climb_finish.is_none(), "{place}");
                    }
                    "closed" => w.windows.clear(),
                    "teleport" => w.windows[0].rect.x += 700.0,
                    "covered" => {
                        let mut cover = w.windows[0].clone();
                        (cover.id, cover.rect.y) = (10, RECT.y - 60.0);
                        w.windows.push(cover);
                    }
                    "fullscreen" => w.windows[0].fullscreen = true,
                    "narrow" => {
                        // Its bottom comes up over the hands.
                        w.windows[0].rect.h = 20.0;
                    }
                    _ => (),
                }
                if ["closed", "teleport"].contains(&reason) {
                    p.update(STEP, &w);
                    assert!(p.is_airborne(), "{place}: {:?}", p.state);
                    assert!(p.climb_finish.is_none(), "{place}");
                }
                for tick in 0..6 * 240 {
                    if reason == "moved" && tick < 40 {
                        w.windows[0].rect.x += 3.0;
                        w.windows[0].rect.y -= 2.0;
                    }
                    p.update(STEP, &w);
                }
                // On the window or on the floor, nowhere in between.
                let top = w
                    .windows
                    .iter()
                    .any(|w| p.pos.y == w.rect.y && p.overlaps_x(w.rect));
                assert!(top || p.pos.y == FLOOR, "{place}: {:?}", p.pos);
                assert!(
                    !p.is_airborne() && !matches!(p.state, State::Climb | State::Ledge),
                    "{place}: {:?}",
                    p.state
                );
                assert!(p.climb_finish.is_none(), "{place}");
                match reason {
                    "sit" => assert_eq!(p.state, State::Sit, "{place}"),
                    "sleep" => assert_eq!(p.state, State::Sleep, "{place}"),
                    "moved" => {
                        let rect = w.windows[0].rect;
                        let edge = if side < 0.0 { rect.x } else { rect.right() };
                        assert!((p.pos.x - edge + side * 24.0).abs() < 1e-6, "{place}");
                        assert_eq!(p.pos.y, RECT.y - 80.0, "{place}");
                    }
                    _ => (),
                }
            }
        }
    }
}

#[test]
fn a_low_rim_is_stepped_over_without_a_finish() {
    for scale in [0.75, 1.0, 2.0, 3.0] {
        for gap in [30.0, 40.0, 55.0, 70.0, 74.9] {
            let w = world();
            let mut p = climber(&w, scale, 1.0, gap, None);
            while p.state != State::Idle {
                let before = p.pos;
                p.update(STEP, &w);
                assert!(p.climb_finish.is_none() && p.time < 3.0, "{scale} {gap}");
                assert!((before.y - p.pos.y) <= 65.0 * scale * STEP + 1e-6);
            }
            assert_eq!(p.pos, Vec2::new(RECT.right() - 24.0 * scale, RECT.y));
        }
    }
}

#[test]
fn a_window_shorter_than_the_reach_is_climbed_from_below_but_not_kept_when_it_shrinks() {
    let mut w = world();
    // 60 px high at 300%: the hands are on the rim while the feet hang far
    // under its bottom.
    w.windows[0].rect.h = 60.0;
    for way in 0..5 {
        let mut p = climber(&w, 3.0, -1.0, 120.0, Some(way));
        let mut below = false;
        while p.state != State::Idle {
            p.update(STEP, &w);
            below |= p.climb_finish.is_some() && p.climbing_from_below;
            assert!(matches!(p.state, State::Climb | State::Ledge | State::Idle));
        }
        assert!(below && p.pos.y == RECT.y && p.surface_id == Some(9));

        let mut p = finishing(&world(), -1.0, way, 0.05);
        let mut short = world();
        short.windows[0].rect.h = 20.0;
        p.update(STEP, &short);
        assert_eq!(p.state, State::Fall);
        assert!(p.climb_finish.is_none() && p.surface.is_none());
    }
}

#[test]
fn a_window_narrower_than_the_pet_is_landed_on_in_the_middle() {
    let mut w = world();
    w.windows[0].rect.w = 100.0;
    for (side, way) in [(-1.0, 0), (1.0, 1), (-1.0, 2), (1.0, 3)] {
        let mut p = climber(&w, 3.0, side, 90.0, Some(way));
        while p.state != State::Idle {
            p.update(STEP, &w);
            assert!(p.time < 8.0);
        }
        assert_eq!(p.pos, Vec2::new(750.0, RECT.y));
    }
}
