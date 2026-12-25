//! Winter hats: what pets wear on their heads around New Year. The host says
//! when (`Pet::winter`); here is which one, how it sits, and when it is off.
use super::draw::{px, Body, Brush};
use super::keys::{part, Ease};
use super::scenes::Stage;
use super::Pose;
use crate::activities::Answer;
use crate::engine::{Pet, State};
use crate::palette::Palette;
use crate::social::SocialKind;
use crate::Vec2;

type Colors<'a> = &'a [(u8, u32)];

/// The hats, from the crown down to the brim. A pet that looks to the right.
const SANTA: [&str; 8] = [
    ".....RRRR.......",
    "WWW.RRRRRR......",
    "WWWRRRRRRRR.....",
    "WWW.DRRRRRRR....",
    ".....DRRRRRRR...",
    "....DDRRRRRRR...",
    ".WWWWWWWWWWWWWW.",
    ".SWWWWWWWWWWWWS.",
];
const SANTA_INK: Colors<'static> = &[
    (b'R', 0xD8343E),
    (b'D', 0xA82330),
    (b'W', 0xFFFFFF),
    (b'S', 0xD5DEEA),
];
const BOBBLE: [&str; 8] = [
    "......WWWW......",
    "......WWWS......",
    "....BBBBBBBB....",
    "...BBBBBBBBBB...",
    "..YYYYYYYYYYYY..",
    "..BBBBBBBBBBBD..",
    ".LDLDLDLDLDLDLD.",
    ".LDLDLDLDLDLDLD.",
];
const BOBBLE_INK: Colors<'static> = &[
    (b'B', 0x3B9A5C),
    (b'D', 0x2B7344),
    (b'L', 0x74C58D),
    (b'Y', 0xE5484D),
    (b'W', 0xFFFFFF),
    (b'S', 0xD5DEEA),
];
const ANTLERS: [&str; 8] = [
    "A..A........A..A",
    "AA.A........A.AA",
    ".AAA........AAA.",
    "..AA........AA..",
    "..DAA......AAD..",
    "...DA......AD...",
    "..RRRRRRRRRRRR..",
    "..CCCCCCCCCCCC..",
];
const ANTLERS_INK: Colors<'static> = &[
    (b'A', 0x9A6A43),
    (b'D', 0x74492A),
    (b'R', 0xD8343E),
    (b'C', 0xA82330),
];

/// Seconds to put it on or take it off.
const CHANGE: f64 = 0.24;

fn hat(id: u64) -> (&'static [&'static str; 8], Colors<'static>) {
    match id % 3 {
        1 => (&SANTA, SANTA_INK),
        2 => (&BOBBLE, BOBBLE_INK),
        _ => (&ANTLERS, ANTLERS_INK),
    }
}

/// Whether the hat is on the head now. A scene has props of its own there, and
/// in a tower somebody stands on it.
fn wears(p: &Pet) -> bool {
    let carries = p.social.is_some_and(|s| s.kind == SocialKind::Tower)
        && p.rig
            .play
            .stack()
            .is_none_or(|stack| stack.level + 1 < stack.len);
    p.winter && p.state != State::Activity && !carries && !needs_head(p)
}

/// Ideas that put something else on the head, or the head into something.
fn needs_head(p: &Pet) -> bool {
    let idea = p.watch.filter(|_| p.state == State::Watch).map(|w| w.1);
    matches!(
        idea,
        Some(
            Answer::Dive
                | Answer::Bin(_)
                | Answer::Flap(_)
                | Answer::Cuckoo(_)
                | Answer::Listen(0 | 1)
                | Answer::Charged
                | Answer::Hide(_)
        )
    )
}

/// Whether it is on, and since when. None: nobody has looked yet.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hat(Option<(bool, f64)>);

impl Hat {
    /// After every step of the simulation.
    pub fn follow(&mut self, p: &Pet) {
        let on = wears(p);
        match self.0 {
            None => self.0 = Some((on, p.time - CHANGE)),
            Some((was, _)) if was != on => self.0 = Some((on, p.time)),
            _ => {}
        }
    }

    /// 0 to 1, a little more on the way.
    fn size(self, p: &Pet) -> f64 {
        let Some((on, since)) = self.0 else {
            return f64::from(wears(p));
        };
        let u = part(p.time, since, since + CHANGE);
        if on {
            Ease::Over.at(u)
        } else {
            1.0 - Ease::In.at(u)
        }
    }
}

pub(super) fn draw(b: &mut Brush<'_>, body: &Body, pose: &Pose, p: &Pet) {
    let size = p.rig.hat.size(p);
    if size < 0.1 || pose.hidden > 0.5 {
        return;
    }
    let (rows, colors) = hat(p.id);
    let mut stage = Stage {
        brush: b,
        body,
        pose,
        t: p.time,
        palette: &Palette::from_rgb(p.body_color),
    };
    let aside = f64::from(body.slide(body.top));
    // The crown hangs back when the head goes forward.
    let lag = (pose.lean * 0.6).clamp(-0.2, 0.2);
    let rows = &rows[px((1.0 - size.min(1.0)) * 7.0).clamp(0, 6) as usize..];
    stage.worn(rows, colors, Vec2::new(aside, 0.0), lag, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Skin;
    use crate::render::{Renderer, HEIGHT, WIDTH};

    const STATES: [State; 9] = [
        State::Idle,
        State::Walk,
        State::Run,
        State::Sit,
        State::Sleep,
        State::Jump,
        State::Thrown,
        State::Climb,
        State::Dizzy,
    ];

    #[test]
    fn hats_are_seen_in_winter_only_and_stay_in_the_window() {
        let mut renderer = Renderer::new().unwrap();
        for id in 1..=3 {
            for state in STATES {
                for facing in [1.0, -1.0] {
                    for n in 0..24 {
                        let mut p = Pet::new(id, Skin::Claude, Vec2::default());
                        p.state = state;
                        p.facing = facing;
                        p.time = f64::from(n) / 12.0;
                        p.state_time = p.time;
                        let bare = renderer.frame(&p, false).pixels.clone();
                        p.winter = true;
                        let worn = renderer.frame(&p, false).pixels.clone();
                        let new = bare.iter().zip(&worn).filter(|(a, b)| a != b).count();
                        assert!(new > 120, "{id} {state:?} {n}: {new} pixels");
                        for (i, v) in worn.iter().enumerate() {
                            let (x, y) = (i % WIDTH, i / WIDTH);
                            let edge = x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1;
                            assert!(!edge || *v == 0, "{id} {state:?} {n}: {x},{y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nobody_wears_a_hat_in_the_recycle_bin() {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.winter = true;
        p.state = State::Watch;
        for (answer, worn) in [
            (Answer::Bin(0), false),
            (Answer::Flap(2), false),
            (Answer::Hide(0), false),
            (Answer::Knock, true),
        ] {
            p.watch = Some((1, answer));
            assert_eq!(wears(&p), worn, "{answer:?}");
        }
    }

    #[test]
    fn a_scene_takes_the_hat_off_softly() {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.winter = true;
        let mut hat = Hat::default();
        hat.follow(&p);
        assert_eq!(hat.size(&p), 1.0);
        p.state = State::Activity;
        hat.follow(&p);
        let mut last = 1.0;
        for _ in 0..15 {
            p.time += 1.0 / 60.0;
            hat.follow(&p);
            let size = hat.size(&p);
            assert!(size <= last && last - size < 0.35, "{last} {size}");
            last = size;
        }
        assert_eq!(last, 0.0);
    }
}
