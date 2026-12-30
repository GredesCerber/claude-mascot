//! Holiday hats: what pets wear on their heads around New Year and on other
//! holidays. The host says when (`Pet::holiday`); here is which one, how it
//! sits, and when it is off.
use super::draw::{px, Body, Brush};
use super::keys::{part, Ease};
use super::scenes::Stage;
use super::Pose;
use crate::activities::Answer;
use crate::engine::{Pet, State};
use crate::holidays::Holiday;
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
const HEARTS: [&str; 8] = [
    "RR.RR.....PP.PP.",
    "RRRRR.....PPPPP.",
    "RHRRR.....PWPPP.",
    ".RRR.......PPP..",
    "..R.........P...",
    "..SS.......SS...",
    "...SS.....SS....",
    "..BBBBBBBBBBBB..",
];
const HEARTS_INK: Colors<'static> = &[
    (b'R', 0xE5394B),
    (b'H', 0xFF9AA5),
    (b'P', 0xF27BA5),
    (b'W', 0xFFD3E2),
    (b'S', 0xB9C2CE),
    (b'B', 0xC42B45),
];
const WREATH: [&str; 8] = [
    "................",
    "...PP......PP...",
    "..PYYP.TT.PYYP..",
    ".WWPPGTYYTGPPWW.",
    "WYYWGGTYYTGGWYYW",
    "WYYWGGGTTGGGWYYW",
    ".WWGDGGGGGGDGWW.",
    "..GGGDGGGGDGGG..",
];
const WREATH_INK: Colors<'static> = &[
    (b'P', 0xF27BA5),
    (b'Y', 0xFFD257),
    (b'T', 0xE5484D),
    (b'W', 0xFFFFFF),
    (b'G', 0x4FA65F),
    (b'D', 0x357D45),
];
const JESTER: [&str; 8] = [
    "YY............YY",
    "YY.RR......BB.YY",
    ".RRRRR....BBBBB.",
    ".RRRRRR..BBBBBB.",
    "...RRRRRBBBBBB..",
    "....RRRRBBBBB...",
    "..YYYYYYYYYYYY..",
    "..GGGGGGGGGGGG..",
];
const JESTER_INK: Colors<'static> = &[
    (b'R', 0xD8343E),
    (b'B', 0x3D6FD1),
    (b'Y', 0xFFD257),
    (b'G', 0xD9A22E),
];
const ANTENNAE: [&str; 8] = [
    ".Y..........Y...",
    "YYY........YYY..",
    ".Y..........Y...",
    ".S..........S...",
    "..S........S....",
    "..SS......SS....",
    "..BBBBBBBBBBBB..",
    "..DDDDDDDDDDDD..",
];
const ANTENNAE_INK: Colors<'static> = &[
    (b'Y', 0xFFD257),
    (b'S', 0xB9C2CE),
    (b'B', 0x5B63C9),
    (b'D', 0x41479B),
];
const SPROUT: [&str; 8] = [
    "..GGG......LLL..",
    ".GGGGG....LLLLL.",
    ".GGLGGG..LLLGLL.",
    "..GGLGG..LLGLL..",
    "....GGLGGGLL....",
    ".......GG.......",
    ".......GG.......",
    "......BBBB......",
];
const SPROUT_INK: Colors<'static> = &[(b'G', 0x4FA65F), (b'L', 0x7CC76B), (b'B', 0x7A5234)];
const PROPELLER: [&str; 8] = [
    "..RRRRR.YYYYY...",
    ".......SS.......",
    ".......SS.......",
    "....RRYYYYBB....",
    "...RRRYYYYBBB...",
    "..RRRRYYYYBBBB..",
    "..RRRRYYYYBBBB..",
    "..DDDDDDDDDDDDD.",
];
const PROPELLER_INK: Colors<'static> = &[
    (b'R', 0xE5484D),
    (b'Y', 0xFFD257),
    (b'B', 0x3D8BD8),
    (b'S', 0xB9C2CE),
    (b'D', 0x2B5F9E),
];
const GRADUATE: [&str; 8] = [
    ".......YY.......",
    "....NNNNNNNN....",
    ".NNNNNNNNNNNNNN.",
    "....NNNNNNNN.Y..",
    "...MMMMMMMMMMY..",
    "...MMMMMMMMMMY..",
    "...MMMMMMMMMYYY.",
    "...MMMMMMMMMYYY.",
];
const GRADUATE_INK: Colors<'static> = &[(b'N', 0x34405E), (b'M', 0x26304A), (b'Y', 0xFFD257)];
const WITCH: [&str; 8] = [
    ".....VV.........",
    "....VVVV........",
    ".....VVVV.......",
    ".....VVVVVV.....",
    "....VVVVVVVV....",
    "....OOOYYOOO....",
    "...VVVVVVVVVV...",
    "VVVVVVVVVVVVVVVV",
];
const WITCH_INK: Colors<'static> = &[(b'V', 0x5B3F8C), (b'O', 0xF08A24), (b'Y', 0xFFD257)];
const PUMPKIN: [&str; 8] = [
    ".......GG.......",
    "......GG........",
    "...OOOOOOOOOO...",
    "..OODOODDOODOO..",
    ".OOODOODDOODOOO.",
    ".OOODOODDOODOOO.",
    ".OOODOODDOODOOO.",
    "..OODOODDOODOO..",
];
const PUMPKIN_INK: Colors<'static> = &[(b'G', 0x4FA65F), (b'O', 0xF08A24), (b'D', 0xC96A14)];

/// Seconds to put it on or take it off.
const CHANGE: f64 = 0.24;

fn hat(holiday: Holiday, id: u64) -> (&'static [&'static str; 8], Colors<'static>) {
    match holiday {
        Holiday::NewYear => match id % 3 {
            1 => (&SANTA, SANTA_INK),
            2 => (&BOBBLE, BOBBLE_INK),
            _ => (&ANTLERS, ANTLERS_INK),
        },
        Holiday::Valentine => (&HEARTS, HEARTS_INK),
        Holiday::WomensDay => (&WREATH, WREATH_INK),
        Holiday::AprilFools => (&JESTER, JESTER_INK),
        Holiday::SpaceFlight => (&ANTENNAE, ANTENNAE_INK),
        Holiday::EarthDay => (&SPROUT, SPROUT_INK),
        Holiday::ChildrensDay => (&PROPELLER, PROPELLER_INK),
        Holiday::TeachersDay => (&GRADUATE, GRADUATE_INK),
        Holiday::Halloween if id % 2 == 1 => (&WITCH, WITCH_INK),
        Holiday::Halloween => (&PUMPKIN, PUMPKIN_INK),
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
    p.holiday.is_some() && p.state != State::Activity && !carries && !needs_head(p)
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

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hat {
    /// Whether it is on, and since when. None: nobody has looked yet.
    on: Option<(bool, f64)>,
    /// What it was put on for: it comes off after the holiday is over.
    last: Option<Holiday>,
}

impl Hat {
    /// After every step of the simulation.
    pub fn follow(&mut self, p: &Pet) {
        let on = wears(p);
        match self.on {
            None => self.on = Some((on, p.time - CHANGE)),
            Some((was, _)) if was != on => self.on = Some((on, p.time)),
            _ => {}
        }
        self.last = p.holiday.or(self.last);
    }

    /// 0 to 1, a little more on the way.
    fn size(self, p: &Pet) -> f64 {
        let Some((on, since)) = self.on else {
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
    let Some(holiday) = p.holiday.or(p.rig.hat.last) else {
        return;
    };
    if size < 0.1 || pose.hidden > 0.5 {
        return;
    }
    let (rows, colors) = hat(holiday, p.id);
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

    /// Every hat there is: the holiday and a pet that wears it.
    fn all() -> impl Iterator<Item = (Holiday, u64)> {
        Holiday::ALL.into_iter().flat_map(|holiday| {
            let hats = match holiday {
                Holiday::NewYear => 3,
                Holiday::Halloween => 2,
                _ => 1,
            };
            (1..=hats).map(move |id| (holiday, id))
        })
    }

    #[test]
    fn every_hat_is_drawn_in_its_own_colors() {
        for (holiday, id) in all() {
            let (rows, colors) = hat(holiday, id);
            for row in rows {
                assert_eq!(row.len(), 16, "{holiday:?} {row}");
                for cell in row.bytes().filter(|&cell| cell != b'.') {
                    let known = colors.iter().any(|&(key, _)| key == cell);
                    assert!(known, "{holiday:?} {row}");
                }
            }
        }
    }

    #[test]
    fn hats_are_seen_on_holidays_only_and_stay_in_the_window() {
        let mut renderer = Renderer::new().unwrap();
        for (holiday, id) in all() {
            for state in STATES {
                for facing in [1.0, -1.0] {
                    for n in 0..24 {
                        let mut p = Pet::new(id, Skin::Claude, Vec2::default());
                        p.state = state;
                        p.facing = facing;
                        p.time = f64::from(n) / 12.0;
                        p.state_time = p.time;
                        let bare = renderer.frame(&p, false).pixels.clone();
                        p.holiday = Some(holiday);
                        let worn = renderer.frame(&p, false).pixels.clone();
                        let new = bare.iter().zip(&worn).filter(|(a, b)| a != b).count();
                        assert!(new > 120, "{holiday:?} {id} {state:?} {n}: {new} pixels");
                        for (i, v) in worn.iter().enumerate() {
                            let (x, y) = (i % WIDTH, i / WIDTH);
                            let edge = x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1;
                            assert!(!edge || *v == 0, "{holiday:?} {id} {state:?} {n}: {x},{y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_hat_comes_off_softly_when_the_holiday_is_over() {
        let mut renderer = Renderer::new().unwrap();
        let mut seen = |p: &Pet| {
            let mut bare = p.clone();
            bare.rig.hat = Hat::default();
            bare.holiday = None;
            let bare = renderer.frame(&bare, false).pixels.clone();
            let worn = &renderer.frame(p, false).pixels;
            bare.iter().zip(worn).filter(|(a, b)| a != b).count()
        };
        let mut p = Pet::new(2, Skin::Claude, Vec2::default());
        p.holiday = Some(Holiday::Halloween);
        p.rig.hat.follow(&p.clone());
        let whole = seen(&p);
        p.holiday = None;
        p.rig.hat.follow(&p.clone());
        p.time += CHANGE * 0.7;
        let half = seen(&p);
        assert!(half > 0 && half < whole, "{half} of {whole}");
        p.time += CHANGE;
        assert_eq!(seen(&p), 0);
    }

    #[test]
    fn nobody_wears_a_hat_in_the_recycle_bin() {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.holiday = Some(Holiday::NewYear);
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
        p.holiday = Some(Holiday::NewYear);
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
