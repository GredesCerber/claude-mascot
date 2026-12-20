//! Each exception names one transition (inclusive endpoints). A repaired
//! transition must be removed even when its neighbours still exceed the limit.
use super::{advanced, frame, revised, wave41, wave71};
use crate::{activities::CATALOG, Vec2};

const EXCEPTIONS: &[(usize, (usize, usize), &str)] = &[
    (2, (17, 18), "Intentional lightning strike"),
    (6, (21, 22), "Free arm swings outward on shield recoil"),
    (7, (11, 12), "Alternating arm pump on a dash stride"),
    (7, (17, 18), "Alternating arm pump on a dash stride"),
    (7, (20, 21), "Alternating arm pump on a dash stride"),
    (7, (23, 24), "Alternating arm pump on a dash stride"),
    (7, (27, 28), "Alternating arm pump on a dash stride"),
    (25, (6, 7), "Debugging reach crosses the body"),
    (25, (8, 9), "Debugging reach crosses the body"),
    (26, (25, 26), "Hand rises from keyboard"),
    (26, (26, 27), "Hand rises from keyboard"),
    (26, (29, 30), "Hand returns to keyboard"),
    (26, (30, 31), "Hand returns to keyboard"),
    (26, (45, 46), "Hand sweeps back to rest"),
    (26, (46, 47), "Hand sweeps back to rest"),
    (
        27,
        (24, 25),
        "Free hand flicks back while plug stays seated",
    ),
    (29, (5, 6), "Error gesture sweeps across the body"),
    (29, (6, 7), "Error gesture sweeps across the body"),
    (29, (7, 8), "Error gesture sweeps across the body"),
    (29, (21, 22), "Error gesture sweeps across the body"),
    (29, (22, 23), "Error gesture sweeps across the body"),
    (29, (23, 24), "Error gesture sweeps across the body"),
    (36, (9, 10), "Left hand reaches roller"),
    (36, (15, 16), "Left grip opens scroll"),
    (36, (29, 30), "Left grip rolls inward"),
    (36, (36, 37), "Left grip closes scroll"),
    (36, (43, 44), "Left hand releases scroll"),
    (38, (16, 17), "Tapping hand reaches across torso"),
    (38, (22, 23), "Bulb punches upward on flash"),
    (38, (37, 38), "Tapping hand returns across torso"),
    (54, (15, 16), "Page finger reaches hinge"),
    (54, (30, 31), "Page finger leaves turned page"),
    (54, (37, 38), "Closing hand returns across torso"),
    (76, (17, 18), "Confetti stomp arm accent"),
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
                let pose = crate::showcase::pose(id, t)
                    .or_else(|| frame(id, t, spec.duration).map(|f| f.body))
                    .unwrap();
                let world = pose
                    .hands
                    .map(|h| Vec2::new(h.x + pose.body_x, h.y + pose.bob));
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
