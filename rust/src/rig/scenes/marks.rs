//! A friend holds up a card with a mark for the user's throw.
use super::cast::{Act, Mood, Tracks};
use super::paint::Art;
use super::{Scene, Stage};
use crate::rig::draw::px;
use crate::rig::keys::{part, sample, Ease};

use Ease::{Both, In, Over};

const LONG: f64 = 2.8;

/// The figures from 3 to 10.
const FIGURES: [[&str; 7]; 8] = [
    [
        "XXXX.", "....X", "....X", ".XXX.", "....X", "....X", "XXXX.",
    ],
    [
        "X...X", "X...X", "X...X", "XXXXX", "....X", "....X", "....X",
    ],
    [
        "XXXXX", "X....", "XXXX.", "....X", "....X", "X...X", ".XXX.",
    ],
    [
        ".XXX.", "X....", "X....", "XXXX.", "X...X", "X...X", ".XXX.",
    ],
    [
        "XXXXX", "....X", "...X.", "...X.", "..X..", "..X..", "..X..",
    ],
    [
        ".XXX.", "X...X", "X...X", ".XXX.", "X...X", "X...X", ".XXX.",
    ],
    [
        ".XXX.", "X...X", "X...X", ".XXXX", "....X", "....X", ".XXX.",
    ],
    [
        ".X..XXX..",
        "XX.X...X.",
        ".X.X...X.",
        ".X.X...X.",
        ".X.X...X.",
        ".X.X...X.",
        "XXX.XXX..",
    ],
];

const PAPER: u32 = 0xFFFAEC;
const EDGE: u32 = 0xC9BBA0;
const WOOD: u32 = 0x8A5C3C;

const fn scene<const MARK: usize>() -> Scene {
    Scene {
        pose: |t| act(t, MARK).pose(),
        holds: |t| [false, (0.3..2.3).contains(&t)],
        front: |stage| card(stage, MARK),
        ..Scene::BARE
    }
}

static MARKS: [Scene; 8] = [
    scene::<3>(),
    scene::<4>(),
    scene::<5>(),
    scene::<6>(),
    scene::<7>(),
    scene::<8>(),
    scene::<9>(),
    scene::<10>(),
];

pub(super) fn drawing(mark: u8) -> &'static Scene {
    &MARKS[usize::from(mark.clamp(3, 10)) - 3]
}

/// How far the card is up.
fn raised(t: f64) -> f64 {
    let keys = [
        (0.12, 0.0, Both),
        (0.36, 1.0, Over),
        (2.3, 1.0, Both),
        (2.52, 0.0, In),
    ];
    sample(t, &keys)
}

fn act(t: f64, mark: usize) -> Act {
    let tracks = Tracks {
        end: LONG,
        ..Tracks::REST
    };
    let mut act = Act::at(t, &tracks);
    let k = raised(t);
    let shows = Both.at(part(t, 0.4, 0.6)) * (1.0 - Both.at(part(t, 2.1, 2.3)));
    act.up[1] += 21.0 * k + 2.5 * shows * (t * 8.0).sin();
    act.look.x += 4.0 * k;
    act.sq += 0.05 * k * (1.0 - shows);
    match mark {
        8.. => {
            act.hop(&[(0.5, 0.74, 7.0), (0.84, 1.08, 5.0)]);
            act.up[0] += 18.0 * shows + 4.0 * shows * (t * 19.0).sin();
            act.lean += 0.05 * shows * (t * 8.0).sin();
            if (0.4..2.3).contains(&t) {
                act.mood = [Mood::Happy; 2];
            }
        }
        ..=4 => {
            // No. No, no.
            act.look.x += 6.0 * shows * (t * 9.0).sin() - 4.0 * shows;
            act.lean -= 0.05 * shows;
            if (0.4..2.3).contains(&t) {
                act.mood = [Mood::Flat; 2];
            }
        }
        _ => {
            // A nod: not bad.
            let nod = shows * (t * 9.0).sin();
            act.sq += 0.04 * nod;
            act.look.y -= 2.0 * nod;
        }
    }
    act
}

fn card(stage: &mut Stage<'_, '_>, mark: usize) {
    let k = raised(stage.t).min(1.0);
    if k < 0.15 {
        return;
    }
    let palm = stage.palm(1);
    let figure = &FIGURES[mark - 3];
    let wide = 4 * figure[0].len() as i32 + 12;
    let half = (px(f64::from(wide) * k / 2.0)).max(2);
    let tall = px(20.0 * k).max(2) * 2;
    let bottom = palm.y - 8.0 * k;
    let b = &mut *stage.brush;
    b.bar(palm.x - 1.0, bottom - 2.0, 2, px(8.0 * k + 8.0), WOOD);
    let (left, top) = (palm.x - f64::from(half), bottom - f64::from(tall));
    b.bar(left, top, 2 * half, tall, EDGE);
    b.bar(left + 2.0, top + 2.0, 2 * half - 4, tall - 4, PAPER);
    if k > 0.8 {
        let color = match mark {
            9.. => 0x2F9E5B,
            ..=4 => 0xD0423F,
            _ => 0x3A3D46,
        };
        let colors = [(b'X', color)];
        // It reads the same whichever way the friend looks.
        let art = Art::new(figure, &colors).size(2.0, 2.0).sign();
        b.art(palm.x, top + f64::from(tall) / 2.0, &art);
    }
    stage.arm(1);
}
