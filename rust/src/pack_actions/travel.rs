//! Each exception names one transition (inclusive endpoints). A repaired
//! transition must be removed even when its neighbours still exceed the limit.
use super::{advanced, frame, revised, wave41, wave71};
use crate::{activities::CATALOG, Vec2};

const EXCEPTIONS: &[(usize, (usize, usize), &str)] = &[
    (2, (17, 18), "Both raised arms drop on the lightning flash"),
    (6, (21, 22), "Free arm swings outward on shield recoil"),
    (
        7,
        (11, 12),
        "High arm pump with lifted feet and speed lines",
    ),
    (
        7,
        (17, 18),
        "Arm swings down as the feet swap and body drops",
    ),
    (7, (20, 21), "Quick upstroke on the faster dash stride"),
    (7, (23, 24), "Both arms reverse on the next footfall"),
    (7, (27, 28), "Final raised pump as the stride slows"),
    (
        27,
        (24, 25),
        "Free hand flicks back while plug stays seated",
    ),
    (
        38,
        (22, 23),
        "Bulb punches upward as the glass lights and rays appear",
    ),
    (76, (17, 18), "Right arm drops on the first confetti stomp"),
];

// Record independent prop anchors in the same feet-relative grid. Props drawn
// directly from a palm have no separate constraint to sample.
fn contacts(id: usize, t: f64, d: f64, hands: [Vec2; 2]) -> [Option<Vec2>; 2] {
    let p = t / d;
    let right = |point| [None, Some(point)];
    match id {
        12 if (0.15..0.48).contains(&p) || (0.76..0.89).contains(&p) => {
            let b = revised::hat(&frame(id, t, d).unwrap(), p);
            [
                Some(Vec2::new(b.x - 1., b.y + 1.)),
                Some(Vec2::new(b.x + 9., b.y + 1.)),
            ]
        }
        21 | 24 => {
            let cube = if id == 21 {
                advanced::stacking_pose(t, d).2
            } else {
                advanced::sorting_pose(t, d).2
            };
            [None, cube.map(|c| Vec2::new(c.x - 1., c.y + 2.))]
        }
        44 if (0.13..0.89).contains(&p) => {
            [-10., 8.].map(|x| Some(Vec2::new(x, wave41::height(p) - 1.)))
        }
        70 if (0.24..0.59).contains(&p) => [Some(Vec2::new(hands[0].x, wave71::slider_y(p))), None],
        72 if (0.14..0.90).contains(&p) => {
            let y = wave71::banner_bottom(p);
            [
                Some(Vec2::new(hands[0].x, y)),
                (!(0.56..0.75).contains(&p)).then(|| Vec2::new(hands[1].x, y)),
            ]
        }
        73 if p + 1. / (12. * d) >= 0.36 && p < 0.61 => {
            let tip = wave71::check_tip(&frame(id, t, d).unwrap(), p);
            right(Vec2::new(tip.x + 2., tip.y))
        }
        74 if (0.16..0.29).contains(&p) || (0.76..0.88).contains(&p) => {
            right(Vec2::new(11., -3. - wave71::lid(p)))
        }
        _ => [None; 2],
    }
}

fn palms(id: usize, t: f64, duration: f64) -> [Vec2; 2] {
    let pose = crate::showcase::pose(id, t)
        .or_else(|| frame(id, t, duration).map(|f| f.body))
        .unwrap();
    pose.hands
        .map(|h| Vec2::new(h.x + pose.body_x, h.y + pose.bob))
}

// Continuous holds in authored palm slots, before mirroring. A free arm
// may exceed the limit on the very same tick (shield recoil in scene 6).
// Outside this inventory, including screen props and effects: 0..=5, 7..=11,
// 13..=19, 22, 25..=26, 28..=35, 37, 39..=43, 45..=53, 55..=69, 71, 75..=77.
#[test]
fn held_prop_travel() {
    let holds = [
        (6, 1, 5..=42), // shield
        (12, 0, 8..=22),
        (12, 1, 8..=22), // hat
        (12, 0, 36..=41),
        (12, 1, 36..=41),
        (20, 0, 4..=21),
        (20, 1, 4..=21), // separate heart halves
        (21, 1, 8..=11),
        (21, 1, 16..=19), // stacked cubes
        (21, 1, 23..=26),
        (21, 1, 30..=33),
        (23, 1, 14..=42), // tissue
        (24, 1, 9..=11),
        (24, 1, 18..=20),
        (24, 1, 27..=29), // sorted cubes
        (27, 1, 9..=25),  // plug caught through seating and first withdrawal
        (36, 1, 4..=43),
        (36, 0, 10..=41), // roller and left grip until it pulls away
        (38, 1, 5..=45),  // bulb
        (44, 0, 7..=43),
        (44, 1, 7..=43),  // barbell
        (54, 1, 4..=42),  // document spine
        (70, 0, 12..=27), // slider
        (72, 0, 6..=34),
        (72, 1, 6..=21),
        (72, 1, 29..=34), // banner
        (73, 1, 16..=28), // check mark
        (74, 1, 8..=13),
        (74, 1, 36..=41), // laptop lid
    ];
    let mut flash = false;
    for (id, slot, ticks) in holds {
        let hand = |tick| palms(id, tick as f64 / 12., CATALOG[id].duration)[slot];
        for tick in ticks.skip(1) {
            let (a, b) = (hand(tick - 1), hand(tick));
            let travel = (b.x - a.x).abs().max((b.y - a.y).abs());
            if travel > 4. {
                assert_eq!(
                    (id, slot, tick, travel),
                    (38, 1, 23, 6.),
                    "held palm {a:?} -> {b:?}"
                );
                flash = true;
            }
        }
    }
    assert!(
        flash
            && EXCEPTIONS
                .iter()
                .any(|&(id, pair, _)| (id, pair) == (38, (22, 23))),
        "remove the stale bulb flash allowance"
    );
}

#[test]
fn palm_travel() {
    for facing in [-1., 1.] {
        let mut seen = vec![false; EXCEPTIONS.len()];
        // The palm occupies two cells. Mirror its left edge like the renderer.
        let mirror = |v: Vec2| {
            if facing < 0. {
                Vec2::new(-v.x - 2., v.y)
            } else {
                v
            }
        };
        for spec in &CATALOG {
            let id = spec.id.index();
            let mut previous = None::<[Vec2; 2]>;
            for tick in 0..=(spec.duration * 12.).ceil() as usize {
                let t = crate::render::pose_time(tick as f64 / 12.);
                let world = palms(id, t, spec.duration);
                let grips = contacts(id, t, spec.duration, world).map(|g| g.map(mirror));
                let hands = world.map(mirror);
                for (hand, grip) in hands.iter().zip(grips) {
                    if let Some(g) = grip {
                        assert_eq!(
                            (hand.x, hand.y),
                            (g.x, g.y),
                            "{} {facing} tick {tick}",
                            spec.slug
                        );
                    }
                }
                if let Some(old) = previous {
                    let travel = [0, 1].map(|i| {
                        (hands[i].x - old[i].x)
                            .abs()
                            .max((hands[i].y - old[i].y).abs())
                    });
                    if travel.iter().any(|&x| x > 4.) {
                        let Some(index) = EXCEPTIONS.iter().position(|&(scene, range, _)| {
                            scene == id && range == (tick - 1, tick)
                        }) else {
                            panic!("{} facing {facing} tick {tick}: {old:?} -> {hands:?}, travel {travel:?}, contacts {grips:?}",spec.slug)
                        };
                        seen[index] = true;
                    }
                }
                previous = Some(hands);
            }
        }
        for (hit, entry) in seen.into_iter().zip(EXCEPTIONS) {
            assert!(hit, "remove stale exception {entry:?} for facing {facing}");
        }
    }
}
