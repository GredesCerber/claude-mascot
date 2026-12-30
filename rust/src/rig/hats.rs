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

mod art;

type Colors<'a> = &'a [(u8, u32)];

/// Seconds to put it on or take it off.
const CHANGE: f64 = 0.24;

fn hat(holiday: Holiday, id: u64) -> art::Look {
    art::looks(holiday)[(id % 3) as usize]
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
        Holiday::ALL
            .into_iter()
            .flat_map(|holiday| (1..=3).map(move |id| (holiday, id)))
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
                    // The three hats of a holiday share the frames.
                    for n in (id..24 + id).step_by(3) {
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
