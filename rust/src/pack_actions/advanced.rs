//! Authored object timelines. The renderer alone owns bodies, faces and palms.
use super::{alpha, cell, stage, Frame};
use crate::{render::Canvas, Vec2};
mod redraw_26_30;

const IDS: [usize; 52] = [
    0, 2, 4, 7, 8, 9, 10, 12, 13, 14, 15, 17, 19, 21, 22, 24, 25, 26, 27, 28, 29, 31, 32, 33, 34,
    35, 39, 41, 43, 44, 46, 47, 48, 49, 50, 51, 52, 53, 55, 56, 57, 58, 60, 62, 63, 65, 66, 68, 69,
    70, 71, 74,
];
pub(super) mod gallery_31_35;
const INK: u32 = 0x44506C;
const GREEN: u32 = 0x63C493;
const BLUE: u32 = 0x668ED4;
const PURPLE: u32 = 0x9873D2;
const GOLD: u32 = 0xE7BF57;
const PAPER: u32 = 0xEDE0B9;
const PINK: u32 = 0xDE78A8;
fn phase(t: f64, d: f64) -> usize {
    stage(t.max(0.), d.max(0.01), 12)
}
fn active(q: usize) -> bool {
    (2..=9).contains(&q)
}
fn opacity(t: f64, d: f64, q: usize) -> u32 {
    alpha(t, d).min(match q {
        1 | 10 => 85,
        2 | 9 => 170,
        3..=8 => 255,
        _ => 0,
    })
}
fn rh(f: &mut Frame, x: f64, y: f64) {
    f.body.hands[1] = Vec2::new(x, y);
}
fn lh(f: &mut Frame, x: f64, y: f64) {
    f.body.hands[0] = Vec2::new(x, y);
}
fn both(f: &mut Frame, y: f64) {
    lh(f, -8., y);
    rh(f, 6., y);
}
fn palm(f: &Frame, n: usize) -> Vec2 {
    let h = f.body.hands[n];
    Vec2::new(h.x + f.body.body_x, h.y + f.body.bob)
}
// Gallery samples authored cells at 12 Hz. The flying pixel gets its own
// four-cell arc so the catch is not an instantaneous right-to-left swap.
fn pixel_handoff_cel(t: f64, duration: f64) -> usize {
    let tick = (t * 12.).round() as usize;
    let launch = (5. * duration).ceil() as usize;
    tick.saturating_sub(launch).min(3)
}

// Positions of pins and graph marks in the foot-local grid. The acting
// paw is staged at the same coordinates before each marker appears.
const LOCATION_PINS: [(f64, f64); 3] = [(12., -7.), (18., -11.), (15., -15.)];
const TREND_MARKS: [(f64, f64); 6] = [
    (9., -7.),
    (11., -9.),
    (13., -11.),
    (15., -12.),
    (17., -14.),
    (19., -16.),
];

fn bar_height(q: usize) -> f64 {
    [
        -5., -5., -5., -8., -13., -18., -18., -13., -8., -5., -5., -5.,
    ][q]
}

// Tap / release on the same 12 Hz clock as the rest of the rig.
fn tiny_game_input(t: f64, q: usize) -> usize {
    if !(3..=8).contains(&q) || (t * 12.).round() as usize % 6 >= 2 {
        return 0;
    }
    if q < 6 {
        1
    } else {
        2
    }
}
/// The moving cube is palm-owned until the contact beat. From there the
/// stack owns it while the empty hand withdraws and the feet stay on the desk.
fn stacking_pose(t: f64, duration: f64) -> (Frame, usize, Option<Vec2>) {
    let mut f = Frame::neutral();
    let tick = stage(t, duration, 48);
    let mut placed = 0;
    for (level, start) in [7, 15, 22, 29].into_iter().enumerate() {
        if tick < start {
            break;
        }
        let floor_y = -4. - level as f64 * 4.;
        let contact_y = floor_y + 2.;
        let beat = tick - start;
        let poses = [
            (8., -7.),
            (8., contact_y - 6.),
            (9., contact_y - 7.),
            (10., contact_y - 5.),
            (11., contact_y - 2.),
            (11., contact_y),
            (11., contact_y),
            (8., -8.),
        ];
        // Later cubes start slightly sooner while the previous plant holds.
        if beat < poses.len() {
            let (x, y) = poses[beat];
            rh(&mut f, x, y);
            lh(&mut f, -7., if beat < 5 { -6. } else { -7. });
            f.gaze = Vec2::new(2., if beat < 4 { -1. } else { 1. });
            let held = (1..5).contains(&beat).then(|| Vec2::new(x + 1., y - 2.));
            return (f, placed + usize::from(beat >= 5), held);
        }
        placed += 1;
    }
    (f, placed, None)
}

// Sorting is a reach, lift and low slide; the tray cells stay put.
fn sorting_pose(t: f64, duration: f64) -> (Frame, usize, Option<Vec2>) {
    let mut f = Frame::neutral();
    let tick = stage(t, duration, 48);
    let starts = [7, 17, 27];
    let mut placed = 0;
    for (slot, &start) in starts.iter().enumerate() {
        if tick < start {
            break;
        }
        let tx = 9. + slot as f64 * 4.;
        let poses = [
            (6., -8.),
            (8., -6.),
            (8., -9.),
            (tx - 2., -8.),
            (tx - 1., -6.),
            (tx - 1., -3.),
            (tx - 1., -3.),
            (tx - 3., -5.),
            (8., -7.),
            (7., -8.),
        ];
        let beat = tick - start;
        if beat < poses.len() {
            let (x, y) = poses[beat];
            rh(&mut f, x, y);
            lh(&mut f, -7., -6.);
            f.gaze = Vec2::new(2., 1.);
            f.body.bob = f64::from(beat == 1 || beat == 5 || beat == 6);
            let held = (2..5).contains(&beat).then(|| Vec2::new(x + 1., y - 2.));
            return (f, placed + usize::from(beat >= 5), held);
        }
        placed += 1;
    }
    (f, placed, None)
}

pub(crate) fn frame(id: usize, t: f64, d: f64) -> Option<Frame> {
    if IDS.contains(&id) && super::wave41::owns(id) {
        return Some(super::wave41::frame(id, t, d));
    }
    if (31..=34).contains(&id) {
        return Some(gallery_31_35::frame(id, t, d));
    }
    if matches!(id, 15 | 17 | 19) {
        return super::restaged::frame(id, t, d);
    }
    if id == 24 && t > 0. && t < d {
        return Some(sorting_pose(t, d).0);
    }
    if id == 21 && t > 0. && t < d {
        return Some(stacking_pose(t, d).0);
    }
    if !IDS.contains(&id) {
        return None;
    }
    if super::revised::owns(id) {
        return Some(super::revised::frame(id, t, d));
    }
    if matches!(id, 25..=29) {
        return Some(redraw_26_30::frame(id, t, d));
    }
    let mut f = Frame::neutral();
    let q = phase(t, d);
    if (46..=49).contains(&id) {
        return super::gallery_46_50::frame(id, t, d);
    }
    if t <= 0. || t >= d || q == 0 || q == 11 {
        return Some(f);
    }
    if !active(q) {
        match id {
            7 if q == 1 => {
                f.body.body_x = -2.;
                f.body.bob = 1.;
                lh(&mut f, -7., -7.);
                rh(&mut f, 5., -9.);
            }
            8 if q == 1 => {
                f.body.bob = 1.;
                lh(&mut f, -7., -6.);
                rh(&mut f, 5., -6.);
            }
            9 if q == 1 => {
                f.body.bob = 2.;
                f.gaze = Vec2::new(2., 2.);
                rh(&mut f, 7., -6.);
            }
            7..=9 => {}
            35 if q == 1 => {
                f.body.bob = 2.;
                f.body.body_x = -1.;
                lh(&mut f, -7., -6.);
                rh(&mut f, 5., -6.);
            }
            39 if q == 1 => {
                f.body.bob = 1.;
                lh(&mut f, -6., -7.);
                rh(&mut f, 7., -7.);
                f.gaze.x = 1.;
            }
            35 | 39 => {}
            65 | 68 | 69 if q == 1 => {
                f.body.bob = 1.;
                f.gaze.x = 1.;
                rh(&mut f, 7., -6.);
            }
            66 if q == 1 => {
                f.body.bob = 1.;
                lh(&mut f, -6., -9.);
                f.gaze.y = 1.;
            }
            65 | 68 | 69 => rh(&mut f, 7., -8.),
            66 => {}
            44 => {
                f.body.bob = 1.;
                both(&mut f, -6.);
            }
            _ => rh(&mut f, 7., -7.),
        }
        return Some(f);
    }
    // Fingers alternate on whole pose ticks while the lid is fully open.
    let key_down = (3..=8).contains(&q) && crate::render::alt(t, 3.0);
    match id {
        0 => {
            lh(&mut f, 6., if key_down { -5. } else { -6. });
            rh(&mut f, 8., if key_down { -6. } else { -5. });
            f.gaze = Vec2::new(2., 1.);
        }
        2 => {
            both(&mut f, if (4..=7).contains(&q) { -16. } else { -12. });
            f.body.bob = if q == 5 || q == 7 { -1. } else { 0. };
        }
        4 => {
            both(
                &mut f,
                if q < 5 {
                    -12.
                } else if q < 9 {
                    -16.
                } else {
                    -10.
                },
            );
            f.gaze.y = -2.;
        }
        7 => {
            // Prep, a short accelerating dash, and a two-pair brake.
            f.body.body_x = [-2., -1., 0., 1., 2., 2., 1., 0.][q - 2];
            if q < 9 {
                let tick = (t * 12.).round() as usize;
                let pair = tick / if (4..=6).contains(&q) { 3 } else { 4 } % 2;
                f.body.lifted_pair = Some(pair);
                f.body.bob = if pair == 0 { 0. } else { -1. };
                lh(&mut f, -8., if pair == 0 { -7. } else { -11. });
                rh(&mut f, 6., if pair == 0 { -11. } else { -7. });
            } else {
                f.body.bob = 1.;
                lh(&mut f, -7., -7.);
                rh(&mut f, 6., -7.);
            }
        }
        8 => {
            let tap = tiny_game_input(t, q);
            // The controller sits just below the resting thumb tips. A
            // depressed thumb extends into the buttons, never behind the face.
            f.body.bob = if q <= 3 { 1. } else { 0. };
            lh(&mut f, -5., if tap == 1 || q == 9 { -5. } else { -7. });
            rh(&mut f, 3., if tap == 2 || q == 9 { -5. } else { -7. });
            f.gaze = Vec2::new(0., if q < 5 || tap != 0 { 1. } else { -1. });
        }
        9 => {
            match q {
                2 => rh(&mut f, 8., -6.), // pick up the can before tipping it
                3 => rh(&mut f, 9., -6.),
                4 | 5 => rh(&mut f, 10., -6.),
                6 => rh(&mut f, 8., -7.), // turn the can upright in the same paw
                7 => rh(&mut f, 7., -7.), // finish drawing the paw back from the sprouts
                _ => {}
            }
            f.body.bob = if q < 5 { 1. } else { 0. };
            f.gaze = Vec2::new(2., 2.);
        }
        22 => {
            // Scratch the temple, trace the open corner, then relax the paw.
            let (x, y) = [
                (6., -8.),
                (6., -8.),
                (4., -13.),
                (5., -14.),
                (7., -16.),
                (7., -13.),
                (3., -13.),
                (1., -14.),
                (2., -13.),
                (5., -9.),
                (6., -8.),
                (6., -8.),
            ][q];
            rh(&mut f, x, y);
            f.body.body_x = [0., 0., -1., -1., 0., 1., 1., 0., 0., 0., 0., 0.][q];
            f.body.bob = f64::from(q == 2 || q == 9);
            f.gaze = Vec2::new(if q < 6 { 1. } else { -1. }, -1.);
        }
        35 => {
            // Two phrases, a grounded catch between them and a little bow.
            // Keep at least one visible pair on the floor throughout.
            let i = q - 2;
            f.body.body_x = [-1., 1., 2., 0., -1., -1., 0., 0.][i];
            f.body.bob = [0., -1., 0., 1., 0., -1., 1., 1.][i];
            f.body.lifted_pair = [
                Some(1),
                Some(0),
                Some(1),
                None,
                Some(0),
                Some(1),
                None,
                None,
            ][i];
            let (lx, ly) = [
                (-8., -11.),
                (-10., -8.),
                (-8., -10.),
                (-8., -7.),
                (-10., -15.),
                (-9., -14.),
                (-7., -8.),
                (-7., -7.),
            ][i];
            let (rx, ry) = [
                (7., -9.),
                (7., -14.),
                (9., -9.),
                (6., -7.),
                (8., -8.),
                (8., -14.),
                (5., -8.),
                (5., -7.),
            ][i];
            lh(&mut f, lx, ly);
            rh(&mut f, rx, ry);
            f.gaze = Vec2::new(
                [0., 1., 1., 0., 0., 0., 0., 0.][i],
                if q >= 8 { 1. } else { 0. },
            );
        }
        39 => {
            // Scoop at floor level, guide the bright pixel upward with the
            // right paw, pass to the left, then deliberately let the loop fly.
            f.body.bob = [1., 0., -1., -1., 0., 1., 1., 0.][q - 2];
            f.body.body_x = [0., 1., 1., 0., -1., -1., 0., 0.][q - 2];
            match q {
                2 => rh(&mut f, 10., -8.),
                3 => rh(&mut f, 12., -11.),
                4 => rh(&mut f, 10., -15.),
                5 => {
                    let i = pixel_handoff_cel(t, d);
                    rh(&mut f, [5., 6., 7., 7.][i], [-17., -16., -14., -12.][i]);
                    lh(&mut f, [-6., -6., -7., -8.][i], [-12., -13., -14., -14.][i]);
                }
                6 => {
                    lh(&mut f, -8., -15.);
                    rh(&mut f, 6., -10.);
                }
                7 => lh(&mut f, -11., -11.),
                8 => lh(&mut f, -9., -8.),
                _ => {}
            }
            f.gaze = Vec2::new(
                if q < 5 || (q == 5 && pixel_handoff_cel(t, d) < 2) {
                    1.
                } else {
                    -1.
                },
                if q == 2 || q >= 8 { 1. } else { -1. },
            );
        }
        50 => {
            // Notice the near cap, inspect it at soil level, then recoil
            // slightly when the second cap grows on the opposite side.
            let poses = [
                ((-9., -8.), (6., -8.), 0., 0.),
                ((-11., -7.), (6., -7.), -1., 1.),
                ((-13., -6.), (7., -8.), -1., 2.),
                ((-11., -8.), (6., -8.), -1., 1.),
                ((-9., -11.), (8., -10.), 0., 0.),
                ((-8., -8.), (9., -9.), 1., 0.),
                ((-8., -8.), (10., -11.), 1., 0.),
                ((-8., -8.), (7., -8.), 0., 0.),
            ];
            let (left, right, x, bob) = poses[q - 2];
            lh(&mut f, left.0, left.1);
            rh(&mut f, right.0, right.1);
            f.body.body_x = x;
            f.body.bob = bob;
            f.gaze = Vec2::new(if q < 6 { -2. } else { 2. }, if q == 6 { -1. } else { 1. });
        }
        51 => {
            // Two distinct scoops, touches and releases at fixed planters.
            let poses = [
                ((-10., -7.), (6., -8.), -1., 1.),
                ((-12., -5.), (6., -8.), -1., 2.),
                ((-10., -7.), (7., -8.), 0., 1.),
                ((-8., -8.), (9., -7.), 0., 0.),
                ((-8., -8.), (12., -5.), 1., 1.),
                ((-8., -8.), (10., -7.), 1., 0.),
                ((-8., -8.), (8., -11.), 0., 0.),
                ((-8., -8.), (6., -8.), 0., 0.),
            ];
            let (left, right, x, bob) = poses[q - 2];
            lh(&mut f, left.0, left.1);
            rh(&mut f, right.0, right.1);
            f.body.body_x = x;
            f.body.bob = bob;
            f.gaze = Vec2::new(if q < 5 { -2. } else { 2. }, if q < 8 { 2. } else { -1. });
        }
        52 => {
            // Left input, transfer attention, right input, then wait for result.
            let poses = [
                ((-9., -9.), (6., -8.), 0., 0.),
                ((-12., -13.), (6., -9.), -1., 0.),
                ((-9., -11.), (7., -8.), -1., 1.),
                ((-8., -8.), (9., -10.), 0., 0.),
                ((-8., -8.), (12., -13.), 1., 0.),
                ((-7., -9.), (9., -10.), 1., 1.),
                ((-8., -12.), (8., -12.), 0., 0.),
                ((-8., -8.), (6., -8.), 0., 0.),
            ];
            let (left, right, x, bob) = poses[q - 2];
            lh(&mut f, left.0, left.1);
            rh(&mut f, right.0, right.1);
            f.body.body_x = x;
            f.body.bob = bob;
            f.gaze = Vec2::new(
                if q < 5 {
                    -2.
                } else if q < 8 {
                    2.
                } else {
                    0.
                },
                -1.,
            );
        }
        53 => {
            return Some(audit_pose(t, d).0);
        }
        55 => {
            if q < 6 {
                lh(&mut f, -9., -14.);
            } else {
                rh(&mut f, 8., -6.);
            }
            f.gaze.x = if q < 6 { -1. } else { 1. };
        }
        56 => {
            lh(&mut f, -9., -8.);
            let hammer_y = match q {
                4 | 6 => -15.,
                5 | 7 => -10.,
                _ => -12.,
            };
            rh(&mut f, 14., hammer_y);
            f.gaze.x = 2.;
        }
        57 => {
            lh(&mut f, -8., -13.);
            rh(&mut f, -9., if q.is_multiple_of(2) { -8. } else { -10. });
            f.gaze.y = 1.;
        }
        58 => {
            rh(
                &mut f,
                9.,
                if q < 5 {
                    -10.
                } else if q < 8 {
                    -15.
                } else {
                    -12.
                },
            );
            f.gaze = Vec2::new(2., if q < 5 { -1. } else { -4. });
        }
        60 => {
            lh(
                &mut f,
                -9.,
                if q < 5 {
                    -5.
                } else if q < 8 {
                    -11.
                } else {
                    -17.
                },
            );
            f.gaze.x = -2.;
        }
        62 => {
            f.body.body_x = if q < 6 { 1. } else { -1. };
            both(&mut f, -9.);
            f.body.lifted_pair = Some(q % 2);
        }
        63 => {
            rh(&mut f, 9., if q < 6 { -10. } else { -15. });
            f.gaze.y = -2.;
        }
        65 => {
            // Open panel, click rows, travel down to the bars, acknowledge,
            // then step back while the display narrows.
            let i = q - 2;
            f.body.body_x = [0., 1., 1., 0., 0., 1., 0., 0.][i];
            let (x, y) = [
                (9., -8.),
                (10., -13.),
                (11., -15.),
                (10., -10.),
                (12., -6.),
                (11., -6.),
                (9., -8.),
                (8., -7.),
            ][i];
            rh(&mut f, x, y);
            lh(&mut f, -8., if q == 8 { -10. } else { -8. });
            f.gaze = Vec2::new(1., if q < 5 { -1. } else { 1. });
        }
        66 => {
            // Think low, place the first bracket with the right paw,
            // balance it with the left, then watch the code settle overhead.
            f.body.bob = [1., 0., 0., -1., 0., 0., 1., 0.][q - 2];
            let (lx, ly) = [
                (-5., -9.),
                (-7., -8.),
                (-8., -9.),
                (-9., -14.),
                (-8., -17.),
                (-8., -11.),
                (-7., -8.),
                (-8., -8.),
            ][q - 2];
            let (rx, ry) = [
                (5., -8.),
                (8., -12.),
                (10., -15.),
                (8., -10.),
                (6., -8.),
                (7., -9.),
                (6., -7.),
                (6., -8.),
            ][q - 2];
            lh(&mut f, lx, ly);
            rh(&mut f, rx, ry);
            f.gaze = Vec2::new(
                if q == 5 || q == 6 { -1. } else { 1. },
                if q == 2 { 1. } else { -1. },
            );
        }
        68 => {
            // Approach each destination before its marker resolves.
            let i = q - 2;
            let (a, b, c) = (LOCATION_PINS[0], LOCATION_PINS[1], LOCATION_PINS[2]);
            let (x, y) = [
                (9., -7.),
                (a.0 - 1., a.1),
                (14., -8.),
                (b.0 - 1., b.1),
                (16., -13.),
                (c.0 - 1., c.1),
                (13., -13.),
                (10., -9.),
            ][i];
            rh(&mut f, x, y);
            f.body.bob = if q == 8 { 1. } else { 0. };
            f.gaze = Vec2::new(1., if q < 5 { 1. } else { -1. });
        }
        69 => {
            // Draw the rising line from the fingertip, then lift away.
            f.body.bob = if q == 2 {
                1.
            } else if q == 8 {
                -1.
            } else {
                0.
            };
            let (x, y) = if q < 8 {
                TREND_MARKS[q - 2]
            } else if q == 8 {
                (17., -16.)
            } else {
                (12., -10.)
            };
            let palm_y = y + 1. - f.body.bob;
            rh(&mut f, x - 1., palm_y);
            lh(
                &mut f,
                if q == 8 { -9. } else { -8. },
                if q == 8 { -10. } else { -8. },
            );
            f.gaze = Vec2::new(1., if q < 4 { 1. } else { -1. });
        }
        70 => {
            lh(&mut f, -9., -9.);
            rh(&mut f, 8., if q < 6 { -7. } else { -11. });
            f.gaze.x = -2.;
        }
        71 => {
            rh(
                &mut f,
                10.,
                if q < 5 {
                    -8.
                } else if q < 8 {
                    -13.
                } else {
                    -18.
                },
            );
            f.gaze.x = 2.;
        }
        74 => {
            lh(&mut f, 6., if key_down { -5. } else { -6. });
            rh(&mut f, 8., if key_down { -6. } else { -5. });
            f.gaze = Vec2::new(2., 1.);
        }
        _ => unreachable!(),
    }
    Some(f)
}

// Audit pencil passes from a ledge to the hand and back without a
// screen-spanning prop jump; only the sheet retains the three marks.
fn audit_pose(t: f64, d: f64) -> (Frame, AuditPencil, usize) {
    let tick = stage(t, d, 48);
    let mut f = Frame::neutral();
    let track = [
        (8., -8.),
        (10., -8.),
        (12., -7.),
        (14., -6.),
        (16., -5.),
        (18., -4.),
        (19., -4.),
        (18., -5.),
        (17., -6.),
        (15., -8.),
        (14., -10.),
        (14., -12.),
        (14., -13.),
        (14., -13.),
        (15., -12.),
        (15., -11.),
        (14., -10.),
        (14., -10.),
        (14., -10.),
        (15., -9.),
        (15., -8.),
        (14., -7.),
        (14., -7.),
        (14., -7.),
        (14., -7.),
        (15., -6.),
        (16., -5.),
        (17., -4.),
        (18., -4.),
        (19., -4.),
        (19., -4.),
        (17., -5.),
        (14., -6.),
        (12., -7.),
        (10., -8.),
        (8., -8.),
    ];
    if (5..5 + track.len()).contains(&tick) {
        let (x, y) = track[tick - 5];
        rh(&mut f, (x - 4_f64).max(6.), y);
        f.gaze = Vec2::new(2., if tick <= 11 || tick >= 32 { 1. } else { 0. });
        lh(
            &mut f,
            -8.,
            if (15..29).contains(&tick) { -7. } else { -8. },
        );
    }
    let r = palm(&f, 1);
    let pencil = if [12, 32].contains(&tick) {
        AuditPencil {
            x: r.x - 2.,
            y: r.y + 1.,
            tilt: 1,
        }
    } else if (13..32).contains(&tick) {
        // Bare tip at the left, then wood and grip, then the eraser.
        AuditPencil {
            x: r.x - 3.,
            y: r.y,
            tilt: 2,
        }
    } else if tick == 33 {
        AuditPencil {
            x: r.x - 1.,
            y: -3.,
            tilt: 0,
        }
    } else {
        // Same exact nib position lying in its tray and at both handoffs.
        AuditPencil {
            x: 14.,
            y: -3.,
            tilt: 0,
        }
    };
    (f, pencil, tick)
}

struct AuditPencil {
    x: f64,
    y: f64,
    tilt: u8,
}

struct Ink<'a> {
    c: &'a mut Canvas,
    facing: f64,
    a: u32,
}
impl Ink<'_> {
    fn r(&mut self, x: f64, y: f64, w: f64, h: f64, col: u32) {
        cell(self.c, self.facing, x, y, w, h, col, self.a);
    }
    fn panel(&mut self, x: f64, y: f64, w: f64, h: f64, col: u32) {
        self.r(x, y, w, h, col);
        self.r(x, y, w, 2., INK);
        for i in 0..3 {
            self.r(x + 1. + i as f64 * 2., y, 1., 1., PINK);
        }
    }
    fn line(&mut self, x: f64, y: f64, w: f64, col: u32) {
        self.r(x, y, w, 1., col);
    }
    fn plus(&mut self, x: f64, y: f64, col: u32) {
        self.r(x + 1., y, 1., 3., col);
        self.r(x, y + 1., 3., 1., col);
    }
    fn check(&mut self, x: f64, y: f64) {
        self.r(x, y + 2., 2., 2., GREEN);
        self.r(x + 2., y, 2., 3., GREEN);
        self.r(x + 4., y - 2., 2., 3., GREEN);
    }
    fn leaf(&mut self, x: f64, y: f64, col: u32) {
        self.r(x + 1., y, 3., 2., col);
        self.r(x, y + 1., 3., 2., col);
        self.r(x + 1., y + 2., 1., 2., GREEN);
    }
    fn plant(&mut self, x: f64, base: f64, h: f64) {
        self.r(x, base - h, 1., h, GREEN);
        if h > 3. {
            self.leaf(x + 1., base - h, GREEN);
            self.leaf(x - 3., base - h + 2., 0x389C78);
        }
    }
    fn cube(&mut self, x: f64, y: f64, col: u32) {
        self.r(x, y, 4., 4., col);
        self.r(x, y, 4., 1., PAPER);
        self.r(x + 3., y + 1., 1., 3., INK);
    }
    fn server(&mut self, x: f64, y: f64, col: u32, on: bool) {
        self.r(x, y, 9., 5., col);
        self.r(x + 1., y + 1., 5., 1., 0xB1C9CD);
        self.r(x + 1., y + 3., 3., 1., INK);
        self.r(x + 7., y + 2., 1., 1., if on { GREEN } else { PINK });
    }
    fn laptop(&mut self, phase: usize, color: u32) {
        self.r(6., -3., 17., 2., INK);
        self.r(7., -4., 15., 1., 0xB2A5C7);
        // The hinge stays fixed while the projected lid grows in pixel steps.
        let height = match phase {
            1 | 10 => 1.,
            2 | 9 => 4.,
            _ => 8.,
        };
        self.r(9., -4. - height, 13., height, color);
        if height >= 4. {
            self.r(10., -3. - height, 1., height - 2., 0xAEA0C4);
            self.r(15., -4. - height / 2., 2., 1., 0xC8BED5);
        }
    }
    fn arrow(&mut self, x: f64, y: f64, col: u32) {
        self.line(x - 3., y, 5., col);
        self.r(x, y + 1., 2., 4., col);
    }
}

pub(crate) fn draw(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64) {
    if IDS.contains(&id) && super::wave41::owns(id) {
        super::wave41::draw(c, id, t, facing, d);
        return;
    }
    if (31..=34).contains(&id) {
        return gallery_31_35::draw(c, id, t, facing, d, false);
    }
    if IDS.contains(&id) && super::revised::owns(id) {
        super::revised::draw(c, id, t, facing, d);
        return;
    }
    if matches!(id, 15 | 17 | 19) {
        return super::restaged::draw(c, id, t, facing, d, false);
    }
    if id == 24 && t > 0. && t < d {
        let tick = stage(t, d, 48);
        if (5..46).contains(&tick) {
            let mut p = Ink {
                c,
                facing,
                a: alpha(t, d),
            };
            let (_, placed, held) = sorting_pose(t, d);
            let colors = [GREEN, BLUE, GOLD];
            p.r(8., -1., 13., 1., PURPLE);
            for (i, color) in colors.into_iter().enumerate() {
                let x = 9. + i as f64 * 4.;
                if i < placed {
                    p.cube(x, -5., color);
                } else {
                    p.r(x, -1., 2., 1., color);
                }
            }
            if let Some(h) = held {
                p.cube(h.x, h.y, colors[placed]);
            }
        }
        return;
    }
    if id == 21 && t > 0. && t < d {
        let tick = stage(t, d, 48);
        if (7..46).contains(&tick) {
            let mut p = Ink {
                c,
                facing,
                a: alpha(t, d),
            };
            let (_, placed, held) = stacking_pose(t, d);
            let colors = [BLUE, PINK, GREEN, GOLD];
            for (level, &color) in colors.iter().take(placed).enumerate() {
                p.cube(12., -4. - level as f64 * 4., color);
            }
            if let Some(h) = held {
                p.cube(h.x, h.y, colors[placed]);
            }
        }
        return;
    }
    if matches!(id, 25..=29) {
        return redraw_26_30::draw(c, id, t, facing, d);
    }
    let Some(f) = frame(id, t, d) else {
        return;
    };
    if (46..=49).contains(&id) {
        return super::gallery_46_50::draw(c, id, t, facing, d, false);
    }
    let q = phase(t, d);
    if t <= 0. || t >= d || q == 0 || q == 11 {
        return;
    }
    let mut p = Ink {
        c,
        facing,
        a: opacity(t, d, q),
    };
    // Keep completed structures and marks during cleanup. They fade as a whole;
    // the tower must not suddenly lose three blocks and the map must retain pins.
    let presentation_phase = q;
    let q = q.min(9);
    let on = active(q);
    let k = if on { q - 2 } else { 0 };
    let r = palm(&f, 1);
    let l = palm(&f, 0);
    match id {
        0 => {
            p.laptop(presentation_phase, PURPLE);
            if (4..=7).contains(&q) {
                for n in 0..3 {
                    let x = 11. + n as f64 * 4.;
                    let y = -17. - ((q + n) % 3) as f64;
                    p.r(x, y, 2., 3., GOLD);
                    p.r(x + 1., y - 3., 1., 3., PINK);
                }
            }
        }
        2 => {
            if on {
                let bolt = [
                    (1., -26., 3.),
                    (0., -24., 3.),
                    (-1., -22., 5.),
                    (1., -20., 2.),
                    (0., -18., 2.),
                ];
                for &(x, y, width) in bolt.iter().take(k + 1) {
                    p.r(x, y, width, 2., if q < 7 { GREEN } else { GOLD });
                }
                if q >= 5 {
                    p.plus(-13., -21., GOLD);
                    p.plus(11., -21., GREEN);
                }
            }
        }
        4 => {
            p.r(-10., -1., 20., 1., GREEN);
            if on {
                let y = -17. - k.min(3) as f64;
                p.r(-7., y, 14., 3., GOLD);
                for (x, height) in [(-7., 3.), (-1., 4.), (5., 3.)] {
                    p.r(x, y - height, 2., height, GOLD);
                }
                p.r(-1., y, 2., 2., PINK);
                if q >= 5 {
                    for n in 0..4 {
                        p.plus(-15. + n as f64 * 9., -10. - ((q + n) % 3) as f64 * 3., GOLD);
                    }
                }
            }
        }
        7 => {
            if on {
                let tick = (t * 12.).round() as usize;
                let width = if tick.is_multiple_of(3) { 2. } else { 1. };
                for n in 0..(k + 1).min(4) {
                    p.r(
                        -12. - n as f64 * 3.,
                        if n == 0 && width > 1. && q < 9 {
                            -2.
                        } else {
                            -1.
                        },
                        width,
                        1.,
                        if n % 2 == 0 { GOLD } else { PINK },
                    );
                }
            }
        }
        8 => {
            if q >= 4 {
                let prev = t - 1. / 12.;
                let tap = tiny_game_input(prev, phase(prev, d));
                let h = if q == 4 || q == 9 { 4. } else { 8. };
                let top = -18. - h;
                p.panel(-6., top, 12., h, INK);
                let cursor = match tap {
                    1 => -4.,
                    2 => 2.,
                    _ if q < 6 => -1.,
                    _ => 0.,
                };
                if h > 4. {
                    p.r(cursor, -23., 2., 2., if tap != 0 { GOLD } else { GREEN });
                    p.r(-4., -20., 8., 1., 0x324059);
                }
            }
        }
        9 => {
            p.r(9., -1., 14., 1., 0x8A805B);
            // Finish the pour before foliage can obscure the can or paw.
            // The first shoot shares a beat with the upright can, not the drops.
            let heights = match q {
                6 => [1., 0., 0.],
                7 => [3., 2., 1.],
                8 => [5., 4., 3.],
                9 => [6., 6., 6.],
                _ => [0.; 3],
            };
            for (n, h) in heights.into_iter().enumerate().filter(|&(_, h)| h > 0.) {
                let root = 10. + n as f64 * 4.;
                p.r(root, -2., 1., 1., GREEN); // join the shoot to the soil
                p.plant(root, -2., h);
            }
            let x = r.x + 1.;
            if q == 2 {
                p.r(x, r.y - 2., 3., 4., GOLD);
                p.r(x + 3., r.y - 3., 2., 1., GOLD);
            } else if (3..=5).contains(&q) {
                p.r(x, r.y - 1., 4., 3., GOLD);
                p.r(x + 4., r.y - 1., 2., 1., GOLD);
                p.r(x + 5., r.y - 2., 2., 1., GOLD);
                let drop = r.y + (t * 12.).round().rem_euclid(3.);
                p.r(x + 6., drop, 1., 1., BLUE);
                if q == 4 && drop > r.y {
                    p.r(x + 5., drop - 2., 1., 1., BLUE);
                }
            } else if q == 6 {
                let withdrawn = t * 12. / d - 6.;
                p.a = p.a.min(if withdrawn < 0.45 {
                    255
                } else if withdrawn < 0.7 {
                    170
                } else {
                    85
                });
                p.r(x, r.y - 2., 3., 4., GOLD);
                p.r(x + 3., r.y - 2., 2., 1., GOLD);
                p.r(x + 4., r.y - 4., 1., 2., GOLD);
            }
        }
        22 => {
            if on && q >= 3 {
                let path = [
                    (-6., -23., 12., 1.),
                    (5., -22., 1., 9.),
                    (-6., -14., 12., 1.),
                    (-6., -22., 1., 8.),
                    (-5., -21., 8., 1.),
                    (2., -20., 1., 4.),
                    (-2., -17., 5., 1.),
                ];
                let segments = [0, 0, 0, 1, 2, 3, 5, 6, 7, 7, 7, 7][q];
                for &(x, y, w, h) in path.iter().take(segments) {
                    p.r(x, y, w, h, PURPLE);
                }
                if q == 9 {
                    p.line(-2., -26., 4., GREEN);
                }
            }
        }
        31 => {
            p.panel(10., -19., 12., 11., BLUE);
            if on {
                if q < 6 {
                    for offset in 0..5 {
                        let step = offset as f64;
                        p.r(13. + step, -16. + step, 1., 1., PINK);
                        p.r(17. - step, -16. + step, 1., 1., PINK);
                    }
                } else {
                    p.line(12., -15., (k - 2) as f64 * 2., GREEN);
                    if q >= 8 {
                        p.check(13., -13.);
                    }
                }
            }
        }
        32 => {
            if on {
                for n in 0..3 {
                    let len = (k + n) % 4 + 2;
                    p.r(
                        -13. - len as f64,
                        -10. + n as f64 * 3.,
                        len as f64,
                        1.,
                        [PURPLE, GOLD, GREEN][n],
                    );
                }
                p.r(r.x + 1., r.y - 3., 3., 5., PAPER);
                p.line(r.x + 2., r.y - 3., 2., GREEN);
            }
        }
        33 => {
            p.r(9., -2., 5., 1., INK);
            let cup_y = if on { r.y } else { -5. };
            p.r(10., cup_y, 4., 3., PAPER);
            p.r(9., cup_y, 1., 2., PAPER);
            p.r(11., cup_y, 2., 1., 0x946845);
            if on {
                for n in 0..5 {
                    let h = if q < 7 { ((k + n) % 3 + 2) as f64 } else { 1. };
                    p.r(-13. + n as f64 * 3., -h, 2., h, GOLD);
                    p.r(-12. + n as f64 * 3., -h - 2., 1., 2., PINK);
                }
                if q >= 8 {
                    p.plus(13., -17., GREEN);
                }
            }
        }
        34 => {
            if on {
                for n in 0..5 {
                    let x = -12. + n as f64 * 6.;
                    let delay = [0, 2, 1, 2, 0][n];
                    let height = (k + 1).saturating_sub(delay) as f64 * 2.;
                    if height > 0. {
                        p.plant(x, -2., height);
                    }
                }
            }
        }
        35 => {
            // Short upward confetti tosses on the raised-arm beats; the
            // particles then arc out and settle rather than orbiting in place.
            if q >= 3 {
                let first = 0.25 * d;
                let second = 0.50 * d;
                let (launch, x, y, side) = if t < second {
                    (first, 8., -15., 1.)
                } else {
                    (second, -10., -16., -1.)
                };
                let age = ((t - launch) * 12.).floor().clamp(0., 18.);
                for n in 0..5 {
                    let delay = (n % 3) as f64;
                    if age < delay {
                        continue;
                    }
                    let drift = ((age - delay) * (1. + n as f64 / 5.) / 2.).floor();
                    let arc = if age < 4. {
                        (age * 1.5).floor()
                    } else {
                        (7. - (age - 4.) * 0.75).floor()
                    };
                    let offset = n as f64 - 2.;
                    p.r(
                        (x + side * (offset * 3. + drift)).clamp(-25., 24.),
                        (y - arc + offset.abs()).min(-2.),
                        if (n + k) % 3 == 0 { 1. } else { 2. },
                        1.,
                        [GOLD, PINK, GREEN, BLUE, PAPER][n],
                    );
                }
            }
        }
        39 => {
            if q >= 2 {
                // Finish a ring clockwise around the body. The guiding wrists
                // retain the sole bright pixel while the older path cools.
                let ring = [
                    (-12., -13.),
                    (-8., -20.),
                    (-1., -23.),
                    (6., -23.),
                    (12., -19.),
                    (15., -13.),
                    (13., -6.),
                    (8., -3.),
                    (0., -2.),
                    (-8., -3.),
                    (-13., -7.),
                ];
                let count = [1, 2, 4, 6, 8, 10, 11, 11][q - 2];
                let start = 5;
                for i in 0..count {
                    let (x, y) = ring[(start + ring.len() - i) % ring.len()];
                    p.r(x, y, if (i + k) % 4 == 0 { 1. } else { 2. }, 2., PURPLE);
                }
                let (x, y) = match q {
                    2..=4 => (r.x + 2., r.y - 1.),
                    5 => {
                        [(7., -19.), (3., -21.), (-2., -21.), (-7., -19.)][pixel_handoff_cel(t, d)]
                    }
                    6 | 7 => (l.x - 2., l.y - 1.),
                    8 => (-13., -7.),
                    _ => (-8., -3.),
                };
                p.r(x, y, 2., 2., GREEN);
                if q == 8 {
                    p.r(x - 2., y - 2., 1., 1., PAPER);
                }
            }
        }
        46 => {
            p.panel(-23., -21., 15., 16., 0x345C54);
            if on {
                for n in 0..4 {
                    p.line(
                        -21.,
                        -17. + n as f64 * 3.,
                        10. - (n % 2) as f64 * 3.,
                        if n == k % 4 { GOLD } else { GREEN },
                    );
                }
                if q < 7 {
                    p.r(-19., -15., 3., 3., PINK);
                    p.line(-20., -14., 5., PINK);
                } else {
                    p.check(-19., -15.);
                }
            }
        }
        47 => {
            let count = if on { (k / 2 + 1).min(3) } else { 1 };
            for n in 0..count {
                p.server(12., -5. - n as f64 * 5., PURPLE, q >= 4 + n);
            }
            if on && q.is_multiple_of(2) {
                p.r(r.x + 1., r.y, 2., 2., GOLD);
            }
        }
        48 => {
            p.panel(-7., -25., 14., 9., PINK);
            if on {
                if q < 6 {
                    p.r(-3., -21., 6., 1., INK);
                    p.r(-1., -23., 2., 5., INK);
                } else {
                    p.r(-4., -21., 8., 1., PAPER);
                    p.check(-2., -21.);
                }
                for step in 0..4 {
                    p.r(r.x - step as f64 + 1., r.y - step as f64, 2., 1., GOLD);
                }
                p.r(r.x - 2., r.y - 4., 1., 1., INK);
            }
        }
        49 => {
            let cards = [(-21., -23., BLUE), (9., -27., PURPLE), (10., -10., GOLD)];
            let selected = if q < 5 {
                0
            } else if q < 8 {
                1
            } else {
                2
            };
            let count = selected + 1;
            for (n, &(x, y, col)) in cards.iter().take(count).enumerate() {
                p.panel(x, y, 11., 7., col);
                if n == selected {
                    p.line(x + 2., y + 4., 7., PAPER);
                }
            }
        }
        50 => {
            // Two kinds on fixed soil: stem, rounded cap, then speckles.
            // The second starts later, with a squat bell rather than a copy.
            for (x, stem, cap, shade) in [
                (
                    -16.,
                    [0., 1., 2., 4., 5., 5., 5., 5.][q.saturating_sub(2)],
                    PURPLE,
                    0x7756A4,
                ),
                (
                    14.,
                    [0., 0., 0., 0., 1., 2., 3., 3.][q.saturating_sub(2)],
                    BLUE,
                    0x405D9A,
                ),
            ] {
                p.r(x - 5., -1., 11., 1., 0x786153);
                if stem > 0. {
                    p.r(x, -1. - stem, 2., stem, PAPER);
                    if stem >= 2. {
                        let (left, width) = if x < 0. { (x - 4., 9.) } else { (x - 3., 7.) };
                        p.r(left, -3. - stem, width, 2., cap);
                        p.r(left + 1., -4. - stem, width - 2., 1., cap);
                        p.r(left, -2. - stem, width, 1., shade);
                        if stem >= 3. {
                            p.r(x - 1., -4. - stem, 1., 1., PAPER);
                            p.r(
                                x + 2.,
                                -3. - stem,
                                1.,
                                1.,
                                if x < 0. { PINK } else { PAPER },
                            );
                        }
                    }
                }
            }
        }
        51 => {
            for (x, color) in [(-15., 0x98685F), (14., 0xB07E4F)] {
                p.r(x - 2., -3., 6., 3., color);
                p.r(x - 3., -4., 8., 1., PAPER);
            }
            if q == 2 {
                p.r(l.x - 2., l.y, 2., 1., GOLD);
            }
            if q == 5 {
                p.r(r.x + 1., r.y, 2., 1., GOLD);
            }
            let h1 = [0., 0., 1., 2., 4., 5., 6., 6.][q.saturating_sub(2)];
            let h2 = [0., 0., 0., 0., 0., 1., 3., 5.][q.saturating_sub(2)];
            for (x, height) in [(-15., h1), (14., h2)] {
                if height > 0. {
                    p.plant(x, -4., height);
                    if height == 2. || height == 3. {
                        p.r(x - 1., -5. - height, 3., 1., GREEN);
                    }
                }
            }
            if q == 3 || q == 6 {
                let x = if q == 3 { -15. } else { 14. };
                p.r(x, -5., 1., 1., GOLD);
                p.r(x - 5., -6., 1., 1., 0xA17854);
                p.r(x + 4., -7., 1., 1., 0xA17854);
            }
        }
        52 => {
            // Fixed lanes preserve where each pulse came from; the output
            // stays dark until both physically touched inputs have fired.
            p.r(-19., -19., 7., 7., if q >= 3 { BLUE } else { INK });
            p.r(12., -19., 7., 7., if q >= 6 { PINK } else { INK });
            p.plus(-17., -17., PAPER);
            p.r(14., -17., 3., 3., PAPER);
            p.r(15., -16., 1., 1., if q >= 6 { PINK } else { INK });
            p.line(-15., -23., 30., INK);
            p.r(-15., -23., 1., 4., INK);
            p.r(14., -23., 1., 4., INK);
            for (x, color, first) in [(-14., BLUE, 3usize), (13., PINK, 6usize)] {
                if q >= first {
                    let reach = ((q - first + 1) * 7).min(14) as f64;
                    p.line(if x < 0. { x } else { x - reach + 1. }, -23., reach, color);
                }
            }
            p.r(-2., -28., 5., 6., if q >= 8 { GREEN } else { INK });
            if q >= 8 {
                p.check(-3., -34.);
            }
        }
        53 => {
            let (_, pen, tick) = audit_pose(t, d);
            if (5..44).contains(&tick) {
                p.r(6., -17., 12., 13., PAPER);
                p.r(6., -17., 12., 2., INK);
                p.r(10., -18., 4., 2., 0xA2A9B7);
                p.r(8., -4., 9., 1., INK);
                p.r(13., -2., 6., 1., INK);
                for (i, beat) in [17, 22, 27].into_iter().enumerate() {
                    let y = -13. + i as f64 * 3.;
                    p.r(7., y, 2., 2., if tick >= beat { GREEN } else { 0xA4AEAC });
                    p.line(10., y, 6. - i as f64, INK);
                    if tick >= beat {
                        p.r(8., y - 1., 1., 1., GREEN);
                    }
                }
                if tick >= 29 {
                    p.check(13., -22.);
                }
                let (x, y) = (pen.x, pen.y);
                if pen.tilt == 2 {
                    p.r(x, y + 1., 1., 1., 0xAFA891);
                    p.r(x + 1., y + 1., 2., 1., GOLD);
                    p.r(x + 3., y, 2., 1., GOLD);
                    p.r(x + 5., y - 1., 1., 1., PINK);
                } else if pen.tilt == 1 {
                    p.r(x, y, 1., 1., 0xAFA891);
                    p.r(x + 1., y, 2., 1., GOLD);
                    p.r(x + 3., y - 1., 2., 1., GOLD);
                    p.r(x + 5., y - 1., 1., 1., PINK);
                } else {
                    p.r(x, y, 1., 1., 0xAFA891);
                    p.r(x + 1., y, 3., 1., GOLD);
                    p.r(x + 4., y, 1., 1., PINK);
                }
            }
        }
        55 => {
            if on {
                // Build two clockwise arrows around the pet, one pixel step at a time.
                let span = (k + 1).min(4) as f64 * 4.;
                p.line(-8., -24., span, GREEN);
                p.line(8. - span, -3., span, GREEN);
                if k >= 3 {
                    p.r(7., -24., 2., 4., GREEN);
                    p.r(9., -21., 2., 3., GREEN);
                    p.r(-9., -6., 2., 4., GREEN);
                    p.r(-11., -8., 2., 3., GREEN);
                }
                if k >= 4 {
                    p.line(7., -19., 6., GREEN);
                    p.line(8., -18., 4., GREEN);
                    p.line(9., -17., 2., GREEN);
                    p.line(-13., -8., 6., GREEN);
                    p.line(-12., -9., 4., GREEN);
                    p.line(-11., -10., 2., GREEN);
                }
            }
        }
        56 => {
            if on {
                p.r(-6., -14., 12., 2., GOLD);
                p.r(-4., -17., 8., 3., GOLD);
            }
            p.r(12., -3., 8., 2., INK);
            p.r(14., -5., 4., 2., BLUE);
            p.r(l.x - 1., l.y - 3., 2., 6., 0xAABDC9);
            p.r(l.x - 2., l.y - 4., 4., 2., 0xAABDC9);
            p.r(l.x - 1., l.y - 4., 2., 1., INK);
            p.r(r.x + 1., r.y, 1., 5., BLUE);
            p.r(r.x - 1., r.y + 4., 5., 2., 0xAABDC9);
            if q == 5 || q == 7 {
                p.plus(19., -8., GOLD);
            }
        }
        57 => {
            let w = if on { 8. + k.min(4) as f64 } else { 5. };
            p.r(-20., -23., w, 18., 0xC3BBDD);
            p.r(-21., -24., w + 2., 2., PURPLE);
            p.r(-21., -6., w + 2., 2., PURPLE);
            if on {
                for n in 0..6 {
                    p.line(
                        -19.,
                        -21. + n as f64 * 2.,
                        if (n + k) % 3 == 0 { w - 3. } else { w - 5. },
                        INK,
                    );
                }
                p.r(-22. + w, -21. + k.min(5) as f64 * 2., 1., 2., GOLD);
            }
        }
        58 => {
            let rise = match q {
                0..=4 => 0.,
                5 => 3.,
                6 => 7.,
                7 => 12.,
                8 => 18.,
                9 => 24.,
                _ => 0.,
            };
            let x = 12.;
            let y = -12. - rise;
            if q < 10 {
                p.r(x, y, 5., 8., PAPER);
                p.r(x + 1., y - 2., 3., 2., PINK);
                p.r(x + 2., y - 4., 1., 2., PINK);
                p.r(x + 1., y + 2., 3., 3., BLUE);
                p.r(x - 2., y + 5., 2., 4., PURPLE);
                p.r(x + 5., y + 5., 2., 4., PURPLE);
                if q >= 5 {
                    p.r(x + 1., y + 8., 3., 4. + (k % 2) as f64, GOLD);
                    p.r(x + 2., y + 11., 1., 2., PINK);
                }
            }
            p.r(10., -1., 10., 1., INK);
            if (3..5).contains(&q) {
                for n in 0..(5 - q) {
                    p.r(20., -16. - n as f64 * 3., 2., 2., GOLD);
                }
            }
        }
        60 => {
            let count = if on { (k / 2 + 1).min(3) } else { 1 };
            for n in 0..count {
                p.server(-21., -5. - n as f64 * 6., BLUE, q >= 3 + n);
            }
            if on && q >= 8 {
                p.check(-20., -26.);
            }
        }
        62 => {
            if on {
                let x = f.body.body_x;
                p.r(-7. + x, -13., 14., 2., GREEN);
                p.r(7. + x, -12., 5., 1., GREEN);
                p.r(10. + x, -11., 4., 1., GOLD);
                if q >= 5 {
                    p.r(-17., -5., 3., 1., 0xBBCBB3);
                    p.r(14., -8., 3., 1., 0xBBCBB3);
                }
            }
        }
        63 => {
            p.r(r.x + 2., r.y - 5., 1., 7., GOLD);
            if on {
                if q < 6 {
                    p.r(r.x, r.y - 3., 5., 2., GOLD);
                } else {
                    p.r(r.x - 1., r.y - 5., 7., 2., GOLD);
                    p.r(r.x + 1., r.y - 7., 3., 6., GOLD);
                    p.check(-4., -24.);
                }
            }
        }
        65 => {
            let width = [0., 5., 9., 14., 14., 14., 14., 14., 14., 8.][q];
            p.panel(11., -22., width, 18., INK);
            if on {
                for n in 0..3 {
                    let height = if q >= 7 {
                        [2., 4., 6.][n]
                    } else {
                        [1., 2., 2.][n]
                    };
                    let x = 13. + n as f64 * 3.;
                    if x + 2. <= 11. + width {
                        p.r(
                            x,
                            -5. - height,
                            2.,
                            height,
                            if q >= 7 { GREEN } else { BLUE },
                        );
                    }
                }
                for n in 0..3 {
                    let highlighted = q >= 4 && n == 1;
                    let w = (if highlighted { 9.0_f64 } else { 5. }).min(width - 3.);
                    p.line(
                        13.,
                        -18. + n as f64 * 2.,
                        w,
                        if highlighted { PAPER } else { GREEN },
                    );
                }
                if q == 4 || q == 6 {
                    p.r(r.x + 1., r.y, 1., 1., GOLD);
                }
            }
        }
        66 => {
            // Make room for the thought first. Place the bracket on the
            // side touched by the paw; the written lines arrive afterward.
            if q >= 3 {
                for (x, lip, visible) in [(10., 8., true), (-10., -10., q >= 5)] {
                    if visible {
                        p.r(x, -20., 1., 5., GREEN);
                        p.line(lip, -20., 3., GREEN);
                        p.line(lip, -16., 3., GREEN);
                    }
                }
                if q == 3 {
                    p.r(r.x + 1., r.y - 1., 1., 1., PAPER);
                }
                if q >= 4 {
                    p.line(-4., -24., 8., BLUE);
                }
                if q >= 6 {
                    p.line(-2., -22., 5., GREEN);
                }
                if (7..=8).contains(&q) {
                    p.check(-2., -18.);
                }
            }
        }
        68 => {
            p.r(10., -18., 13., 14., 0xB3D8C0);
            p.line(12., -11., 8., BLUE);
            p.r(16., -16., 1., 10., BLUE);
            if on {
                let points = [3, 5, 7].iter().take_while(|&&t| q >= t).count();
                for &(x, y) in LOCATION_PINS.iter().take(points) {
                    p.r(x - 1., y - 2., 3., 3., PINK);
                    p.r(x, y + 1., 1., 1., PINK);
                }
                if q == 3 || q == 5 || q == 7 {
                    let (x, y) = LOCATION_PINS[points - 1];
                    p.r(x, y - 1., 1., 1., PAPER);
                }
                if q >= 8 {
                    p.check(15., -24.);
                }
            }
        }
        69 => {
            if on {
                for &(x, y) in TREND_MARKS.iter().take((k + 1).min(6)) {
                    p.r(x, y, 3., 2., GREEN);
                }
                if q >= 8 {
                    p.arrow(22., -17., GREEN);
                    if q == 8 {
                        p.plus(-11., -18., BLUE);
                    }
                }
            }
        }
        70 => {
            p.panel(-23., -19., 15., 12., GOLD);
            p.r(-21., -15., 4., 5., PURPLE);
            if on {
                p.line(-15., -15., 5., GREEN);
                p.line(-15., -12., 5., BLUE);
                p.r(-15. + (k % 4) as f64, -16., 1., 3., PAPER);
                if q >= 7 {
                    p.r(-21., -15., 4., 5., GREEN);
                    p.check(-19., -24.);
                }
            }
        }
        71 => {
            if on {
                p.r(14., -8., 1., 6., PURPLE);
                if q >= 4 {
                    p.r(14., -13., 1., 5., PURPLE);
                    p.r(10., -13., 9., 1., PURPLE);
                    p.r(10., -13., 1., 4., PURPLE);
                    p.r(18., -13., 1., 4., PURPLE);
                    p.r(9., -10., 3., 3., BLUE);
                    p.r(17., -10., 3., 3., BLUE);
                }
                if q >= 6 {
                    p.r(14., -19., 1., 6., PURPLE);
                    p.r(9., -19., 12., 1., PURPLE);
                    for x in [8., 13., 19.] {
                        p.r(x, -22., 2., 3., GREEN);
                    }
                }
            }
        }
        74 => {
            p.laptop(presentation_phase, GREEN);
            if (3..=8).contains(&presentation_phase) {
                p.panel(9., -27., 15., 11., INK);
                for n in 0..k.min(4) {
                    p.line(
                        11. + (n % 2) as f64,
                        -24. + n as f64 * 2.,
                        7. - (n % 3) as f64,
                        GREEN,
                    );
                }
                if q >= 8 {
                    p.check(16., -31.);
                }
            }
        }
        _ => {}
    }
}

/// Only accessories that genuinely sit in front of the canonical shell.
pub(crate) fn draw_foreground(c: &mut Canvas, id: usize, t: f64, facing: f64, d: f64) {
    if (31..=34).contains(&id) {
        return gallery_31_35::draw(c, id, t, facing, d, true);
    }
    if super::revised::owns(id) {
        return;
    }
    if matches!(id, 15 | 17 | 19) {
        return super::restaged::draw(c, id, t, facing, d, true);
    }
    let Some(f) = frame(id, t, d) else {
        return;
    };
    if (46..=49).contains(&id) {
        return super::gallery_46_50::draw(c, id, t, facing, d, true);
    }
    let q = phase(t, d);
    if q == 0 || q == 11 || t <= 0. || t >= d {
        return;
    }
    let mut p = Ink {
        c,
        facing,
        a: opacity(t, d, q),
    };
    let x = f.body.body_x;
    let y = f.body.bob;
    if id == 8 && q >= 2 {
        let tap = tiny_game_input(t, q);
        let top = (-4. + y).min(-4.);
        p.r(-6. + x, top + 1., 12., 2., 0x4F6DB8);
        // Expose a small notch under the pressed thumb. The mascot renderer's
        // own paint (with the selected palette) stays visible beneath it.
        let cap = match tap {
            1 => [(-6., 1.), (-3., 9.)],
            2 => [(-6., 9.), (5., 1.)],
            _ => [(-6., 12.), (6., 0.)],
        };
        for (left, width) in cap {
            p.r(left + x, top, width, 1., 0x4F6DB8);
        }
        p.r(-7. + x, top + 1., 2., 2., BLUE);
        p.r(5. + x, top + 1., 2., 2., BLUE);
        p.r(-5. + x, top + 2., 3., 1., if tap == 1 { GOLD } else { INK });
        p.r(-4. + x, top + 1., 1., 3., if tap == 1 { GOLD } else { INK });
        p.r(
            3. + x,
            top + 1.,
            1.,
            1.,
            if tap == 2 { PAPER } else { PINK },
        );
        p.r(4. + x, top + 2., 1., 1., GOLD);
    }
    if id == 62 {
        p.r(-6. + x, -12. + y, 12., 1., GREEN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FEET_X, FEET_Y, UNIT};
    #[test]
    fn audit_pencil_uses_one_slot_and_same_grip_at_both_handoffs() {
        let d = 3.8;
        let sample = |tick| audit_pose((tick as f64 + 0.5) * d / 48., d);
        for tick in [10, 11, 34, 35, 36] {
            let (_, pencil, _) = sample(tick);
            assert_eq!((pencil.x, pencil.y, pencil.tilt), (14., -3., 0));
        }
        for tick in 12..33 {
            let (f, pencil, _) = sample(tick);
            let hand = palm(&f, 1);
            let shallow = [12, 32].contains(&tick);
            assert_eq!(pencil.tilt, if shallow { 1 } else { 2 });
            assert_eq!(pencil.x + if shallow { 2. } else { 3. }, hand.x);
            assert_eq!(pencil.y - f64::from(shallow), hand.y);
            let next = palm(&sample(tick + 1).0, 1);
            assert!((hand.x - next.x).abs() <= 2. && (hand.y - next.y).abs() <= 2.);
        }
        for tick in 10..36 {
            let (_, held, _) = sample(tick);
            let (_, next, _) = sample(tick + 1);
            assert!(
                (held.x - next.x).abs() <= 2. && (held.y - next.y).abs() <= 3.,
                "pencil tip changed too far at beat {tick}"
            );
        }
        for (tick, row) in [(17, -12.), (22, -9.), (27, -6.)] {
            let (_, p, _) = sample(tick);
            assert_eq!((p.x, p.y + 1.), (7., row));
        }
    }

    #[test]
    fn ownership_and_neutral_boundaries() {
        for id in 0..78 {
            assert_eq!(frame(id, 1., 4.).is_some(), IDS.contains(&id));
        }
        for id in IDS {
            for t in [0., 0.05, 3.9, 4., 5.] {
                let f = frame(id, t, 4.).unwrap();
                assert_eq!(f.body.body_x, 0., "{id} at {t}");
                assert_eq!(f.body.bob, 0.);
                assert_eq!(f.body.hands[0].x, -8.);
                assert_eq!(f.body.hands[1].y, -8.);
            }
        }
    }
    #[test]
    fn props_mirror_and_respect_floor() {
        let w = 280;
        let h = 240;
        for id in IDS {
            for q in 0..12 {
                let t = (q as f64 + 0.5) / 3.;
                let mut a = Canvas::new(w, h);
                let mut b = Canvas::new(w, h);
                draw(&mut a, id, t, 1., 4.);
                draw(&mut b, id, t, -1., 4.);
                draw_foreground(&mut a, id, t, 1., 4.);
                draw_foreground(&mut b, id, t, -1., 4.);
                for y in 0..h {
                    for x in 0..w {
                        assert_eq!(
                            a.pixels[y * w + x],
                            b.pixels[y * w + w - 1 - x],
                            "mirror id={id} q={q} x={x} y={y}"
                        );
                        if a.pixels[y * w + x] != 0 {
                            assert!((y as f64) < FEET_Y, "below feet id={id} q={q} y={y}");
                            assert!(
                                (x as f64) >= FEET_X - 28. * UNIT
                                    && (x as f64) < FEET_X + 28. * UNIT
                            );
                            assert!((y as f64) >= FEET_Y - 43. * UNIT);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn pixel_orbit_follows_a_wrist_then_releases() {
        use crate::render::{FEET_X, FEET_Y, UNIT};
        for facing in [-1., 1.] {
            for (phase, hand) in [(4, 1), (6, 0)] {
                let t = (f64::from(phase) + 0.5) / 3.;
                let pose = frame(39, t, 4.).unwrap();
                let grip = palm(&pose, hand);
                let x = if hand == 1 { grip.x + 2. } else { grip.x - 2. };
                let x = if facing >= 0. { x } else { -x - 2. };
                let x = (FEET_X + (x + 0.5) * UNIT) as usize;
                let y = (FEET_Y + (grip.y - 0.5) * UNIT) as usize;
                let mut guide = Canvas::new(280, 240);
                draw(&mut guide, 39, t, facing, 4.);
                assert_eq!(guide.pixels[y * guide.width + x] & 0x00FFFFFF, GREEN);
            }
            let neutral = frame(39, 0., 4.).unwrap();
            let finish = frame(39, 3.5, 4.).unwrap();
            assert_eq!(finish.body.hands, neutral.body.hands);
        }
    }

    #[test]
    fn orbit_handoff_crosses_three_cels_before_the_opposite_paw_catches() {
        for facing in [-1., 1.] {
            let stamps: Vec<_> = (19..=23)
                .map(|tick| {
                    let mut c = Canvas::new(280, 240);
                    draw(&mut c, 39, f64::from(tick) / 12., facing, 3.8);
                    let i = c.pixels.iter().position(|&p| p == 0xFF63C493).unwrap();
                    let count = c.pixels.iter().filter(|&&p| p == 0xFF63C493).count();
                    assert_eq!(count, 100, "one bright 2×2 logical pixel, not a duplicate");
                    ((i % c.width) as i32, (i / c.width) as i32)
                })
                .collect();
            assert_eq!(stamps[0], if facing > 0. { (175, 121) } else { (95, 121) });
            assert_eq!(stamps[4], if facing > 0. { (85, 136) } else { (185, 136) });
            assert!(stamps[2].1 < stamps[0].1 && stamps[2].1 < stamps[4].1);
            assert!(stamps.windows(2).all(|p| {
                let dx = p[0].0 - p[1].0;
                dx.signum() == if facing > 0. { 1 } else { -1 } && dx.abs() <= 25
            }));
        }
    }

    #[test]
    fn first_cube_placement_keeps_the_paw_above_the_support() {
        use crate::{
            activities::CATALOG,
            engine::{Pet, Skin, State},
            render::Renderer,
        };
        const FIRST_PLACE: f64 = 1.125;
        const BODY: u32 = 0xFF609BD5;
        let spec = &CATALOG[21];
        assert_eq!(spec.slug, "building-colorful-blocks");
        let mut renderer = Renderer::new().unwrap();
        let mut pet = Pet::new(7, Skin::Claude, Vec2::default());
        pet.body_color = BODY & 0xFFFFFF;
        pet.state = State::Activity;
        pet.activity = Some(spec.id);
        pet.time = FIRST_PLACE;
        pet.state_time = FIRST_PLACE;
        for facing in [-1., 1.] {
            pet.facing = facing;
            let sprite = renderer.frame(&pet, false);
            let w = sprite.width;
            let floor = FEET_Y as usize;
            assert!(
                sprite.pixels[floor * w..].iter().all(|&p| p == 0),
                "the first placement palm sinks below the feet: facing {facing}"
            );

            let mut prop = Canvas::new(w, sprite.height);
            draw(&mut prop, 21, FIRST_PLACE, facing, spec.duration);
            let right_cube_x = (FEET_X + 14. * UNIT) as usize;
            let cube_x = if facing > 0. {
                right_cube_x
            } else {
                w - 1 - right_cube_x
            };
            let support = (floor - 1) * w + cube_x;
            assert_ne!(prop.pixels[support], 0, "the cube stands on the support");
            assert_eq!(sprite.pixels[support], prop.pixels[support]);
            assert!(
                (1..floor).any(|y| (1..w - 1).any(|x| {
                    let i = y * w + x;
                    prop.pixels[i] != 0
                        && sprite.pixels[i] == prop.pixels[i]
                        && [i - 1, i + 1, i - w, i + w]
                            .into_iter()
                            .any(|j| sprite.pixels[j] == BODY)
                })),
                "the visible palm must still touch the cube: facing {facing}"
            );
        }
    }

    #[test]
    fn celebration_releases_weight_to_both_pairs_before_the_bow() {
        let prep = frame(35, 0.5, 4.).unwrap();
        assert_eq!(prep.body.bob, 2.);
        assert_eq!(prep.body.lifted_pair, None);
        let turn = [1.17, 1.5, 2.17].map(|t| frame(35, t, 4.).unwrap().body.lifted_pair);
        assert_eq!(turn, [Some(0), Some(1), Some(0)]);
        let bow = frame(35, 2.9, 4.).unwrap();
        assert_eq!(bow.body.lifted_pair, None);
        assert!(bow.body.bob > 0.);
    }

    #[test]
    fn bar_grips_share_the_same_support_height() {
        for p in [0.16, 0.24, 0.41, 0.50, 0.63, 0.77, 0.87] {
            let f = frame(44, p * 4., 4.).unwrap();
            let grip_y = crate::pack_actions::wave41::height(p) - 1.;
            assert_eq!(palm(&f, 0).y, grip_y);
            assert_eq!(palm(&f, 1).y, grip_y);
            assert_eq!(f.body.lifted_pair, None);
        }
    }
    #[test]
    fn every_scene_changes_objects_then_cleans_up() {
        for id in IDS {
            let mut a = Canvas::new(280, 240);
            let mut e = Canvas::new(280, 240);
            // All sampled action stages have full opacity, so a mere entry fade
            // cannot satisfy the test. At least one object state must change.
            draw(&mut a, id, 1.0, 1., 4.);
            draw_foreground(&mut a, id, 1.0, 1., 4.);
            let mut changed = false;
            for t in [1.4, 1.8, 2.2, 2.6] {
                let mut b = Canvas::new(280, 240);
                draw(&mut b, id, t, 1., 4.);
                draw_foreground(&mut b, id, t, 1., 4.);
                changed |= a.pixels != b.pixels;
            }
            draw(&mut e, id, 3.95, 1., 4.);
            draw_foreground(&mut e, id, 3.95, 1., 4.);
            assert!(changed, "static object action {id}");
            assert!(e.pixels.iter().all(|v| *v == 0));
        }
    }

    fn staged_props(id: usize, q: usize) -> Canvas {
        let mut c = Canvas::new(280, 240);
        draw(&mut c, id, (q as f64 + 0.5) / 3., 1., 4.);
        c
    }

    fn staged_cell(c: &Canvas, x: f64, y: f64) -> u32 {
        use crate::render::{FEET_X, FEET_Y, UNIT};
        let col = (FEET_X + (x + 0.5) * UNIT) as usize;
        let row = (FEET_Y + (y + 0.5) * UNIT) as usize;
        c.pixels[row * c.width + col] & 0x00FFFFFF
    }

    #[test]
    fn dashboard_click_precedes_the_larger_bars() {
        let touch = frame(65, 6.5 / 3., 4.).unwrap();
        let r = palm(&touch, 1);
        let selected = staged_props(65, 6);
        assert_eq!(staged_cell(&selected, r.x + 1., r.y), GOLD);
        assert_ne!(staged_cell(&selected, 13., -7.), GREEN);
        assert_eq!(staged_cell(&staged_props(65, 7), 13., -7.), GREEN);
    }

    #[test]
    fn code_gesture_happens_before_the_first_line() {
        let draft = frame(66, 3.5 / 3., 4.).unwrap();
        assert!(palm(&draft, 1).y < -10.);
        assert_ne!(staged_cell(&staged_props(66, 3), 0., -24.), BLUE);
        assert_eq!(staged_cell(&staged_props(66, 4), 0., -24.), BLUE);
        assert_eq!(staged_cell(&staged_props(66, 6), 0., -22.), GREEN);
    }

    #[test]
    fn map_pins_appear_at_the_reaching_paw_one_at_a_time() {
        for ((x, y), q) in LOCATION_PINS.into_iter().zip([3, 5, 7]) {
            let hit = frame(68, (q as f64 + 0.5) / 3., 4.).unwrap();
            assert_eq!(palm(&hit, 1), Vec2::new(x - 1., y));
            assert_ne!(staged_cell(&staged_props(68, q - 1), x - 1., y - 2.), PINK);
            assert_eq!(staged_cell(&staged_props(68, q), x - 1., y - 2.), PINK);
        }
    }

    #[test]
    fn upward_chart_ends_at_the_acting_paw_before_its_release() {
        for (i, (x, y)) in TREND_MARKS.into_iter().enumerate() {
            let q = i + 2;
            let hit = frame(69, (q as f64 + 0.5) / 3., 4.).unwrap();
            assert_eq!(palm(&hit, 1), Vec2::new(x - 1., y + 1.));
            let color = staged_cell(&staged_props(69, q), x, y);
            assert_ne!(color, 0, "phase {q} missed its mark");
        }
        // The head's top stroke must touch the end of the shaft; otherwise
        // it briefly reads as a floating corner rather than one arrow.
        let finish = staged_props(69, 8);
        assert_eq!(staged_cell(&finish, 20., -17.), GREEN);
        assert_eq!(staged_cell(&finish, 20., -16.), GREEN);
        let a = palm(&frame(69, 7.5 / 3., 4.).unwrap(), 1);
        let b = palm(&frame(69, 9.5 / 3., 4.).unwrap(), 1);
        assert!(a.x > b.x && a.y < b.y);
    }

    #[test]
    fn pixel_game_leaves_the_pressed_thumb_in_front_of_the_controller() {
        use crate::render::{FEET_X, FEET_Y, UNIT};
        for facing in [1.0, -1.0] {
            for (t, grip) in [(1.5, -5.0), (2.0, 3.0)] {
                let mut held = Canvas::new(280, 240);
                let mut pressed = Canvas::new(280, 240);
                draw_foreground(&mut pressed, 8, t, facing, 3.9);
                draw_foreground(&mut held, 8, t - 1. / 12., facing, 3.9);
                let x = if facing < 0.0 { -grip - 1. } else { grip };
                let x = (FEET_X + (x + 0.5) * UNIT) as usize;
                let y = (FEET_Y - 3.5 * UNIT) as usize;
                assert_eq!(pressed.pixels[y * pressed.width + x], 0);
                assert_ne!(held.pixels[y * held.width + x], 0);
            }
        }
    }

    #[test]
    fn tiny_garden_finishes_pouring_before_the_sprouts() {
        let spec = &crate::activities::CATALOG[9];
        assert_eq!(spec.slug, "artboard-25cla3");
        for facing in [1.0, -1.0] {
            let prop = |q| {
                let mut c = Canvas::new(280, 240);
                draw(
                    &mut c,
                    9,
                    (f64::from(q) * 4. + 1.) / 12.,
                    facing,
                    spec.duration,
                );
                c
            };
            let contains = |c: &Canvas, rgb| c.pixels.iter().any(|px| px & 0x00FFFFFF == rgb);
            let pouring = prop(5);
            let upright = prop(6);
            let sprouting = prop(7);
            let canopy = prop(9);
            assert!(contains(&pouring, GOLD) && contains(&pouring, BLUE));
            assert!(
                contains(&upright, GOLD),
                "the can stays in the paw after the last drop"
            );
            assert!(!contains(&upright, BLUE), "no drops from the upright can");
            assert!(
                !contains(&pouring, GREEN),
                "foliage does not cover the pouring grip"
            );
            assert!(
                !contains(&sprouting, GOLD),
                "withdraw the can before the tall growth"
            );
            let plants = |c: &Canvas| {
                c.pixels
                    .iter()
                    .filter(|&&px| {
                        let green = (px >> 8) & 255;
                        green > ((px >> 16) & 255) && green > (px & 255)
                    })
                    .count()
            };
            assert!(plants(&upright) > 0 && plants(&upright) < plants(&sprouting));
            assert!(plants(&sprouting) < plants(&canopy));
            use crate::render::{FEET_X, FEET_Y, UNIT};
            let x = if facing >= 0. { 10.5 } else { -10.5 };
            let x = (FEET_X + x * UNIT) as usize;
            let y = (FEET_Y - 1.5 * UNIT) as usize;
            assert_eq!(
                upright.pixels[y * upright.width + x] & 0x00FFFFFF,
                GREEN,
                "first stem must connect to soil"
            );
            for (q, c) in [(5, &pouring), (6, &upright)] {
                let f = frame(9, (f64::from(q) * 4. + 1.) / 12., spec.duration).unwrap();
                let at = palm(&f, 1);
                let grip = if facing >= 0.0 { at.x + 1. } else { -at.x - 2. };
                let x = (FEET_X + (grip + 0.5) * UNIT) as usize;
                let y = (FEET_Y + (at.y + 0.5) * UNIT) as usize;
                assert_eq!(
                    c.pixels[y * c.width + x] & 0x00FFFFFF,
                    GOLD,
                    "can must remain at authored palm, phase {q}"
                );
                if q == 6 {
                    let mut last = Canvas::new(280, 240);
                    draw(&mut last, 9, 27. / 12., facing, spec.duration);
                    let alpha = last.pixels[y * last.width + x] >> 24;
                    assert!((1..255).contains(&alpha), "can fades as the paw withdraws");
                }
            }
        }
    }

    #[test]
    fn cleanup_preserves_completed_tower_and_map_marks() {
        // Their geometry stays complete while alpha steps down; only the body
        // releases its reach. No early reset to one cube or an unmarked map.
        for id in [21, 68] {
            let mut a = Canvas::new(280, 240);
            let mut b = Canvas::new(280, 240);
            draw(&mut a, id, 3.1, 1., 4.);
            draw(&mut b, id, 3.5, 1., 4.);
            for (a, b) in a.pixels.iter().zip(&b.pixels) {
                assert_eq!(*a != 0, *b != 0, "cleanup geometry reset id={id}");
            }
        }
    }
}
