//! Small pictures of a pet for menus and windows.
use crate::activities::ActivityId;
use crate::engine::{Pet, Skin, State};
use crate::render::Renderer;
use crate::Vec2;
use std::cell::RefCell;

/// A picture of a pet on a background of one color.
pub(crate) struct Picture {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
}

impl Picture {
    /// The pet as it stands there. The renderer draws it from square cells,
    /// `cell` is how many pixels one of them gets.
    pub fn portrait(body_color: u32, background: u32, cell: f64) -> Option<Self> {
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Idle;
        pet.body_color = body_color;
        Self::of(&pet, background, cell)
    }

    /// One moment of a scene, or the pet sitting there without one.
    pub fn moment(scene: Option<(&str, f64)>, background: u32, cell: f64) -> Option<Self> {
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Sit;
        pet.time = 1.0;
        pet.state_time = 1.0;
        if let Some((slug, at)) = scene {
            pet.state = State::Activity;
            pet.activity = Some(ActivityId::from_slug(slug)?);
            pet.time = at;
            pet.state_time = at;
        }
        Self::of(&pet, background, cell)
    }

    /// Cut to the outline of what is drawn.
    fn of(pet: &Pet, background: u32, cell: f64) -> Option<Self> {
        thread_local! {
            static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
        }
        RENDERER.with_borrow_mut(|cached| {
            if cached.is_none() {
                *cached = Renderer::new().ok();
            }
            // Five pixels to a cell at the natural size.
            let frame = cached
                .as_mut()?
                .frame_scaled(pet, false, cell.round().max(1.0) / 5.0);
            let drawn = |x: usize, y: usize| frame.pixels[y * frame.width + x] >> 24 != 0;
            let columns = || (0..frame.width).filter(|&x| (0..frame.height).any(|y| drawn(x, y)));
            let rows = || (0..frame.height).filter(|&y| (0..frame.width).any(|x| drawn(x, y)));
            let (left, right) = (columns().next()?, columns().next_back()?);
            let (top, bottom) = (rows().next()?, rows().next_back()?);
            let mut pixels = Vec::new();
            for y in top..=bottom {
                for x in left..=right {
                    pixels.push(over(frame.pixels[y * frame.width + x], background));
                }
            }
            Some(Self {
                width: (right - left + 1) as i32,
                height: (bottom - top + 1) as i32,
                pixels,
            })
        })
    }
}

/// A premultiplied pixel on an opaque background.
fn over(pixel: u32, background: u32) -> u32 {
    let clear = 255 - (pixel >> 24);
    let channel = |shift: u32| {
        let below = (background >> shift) & 255;
        (((pixel >> shift) & 255) + below * clear / 255).min(255) << shift
    };
    0xFF00_0000 | channel(16) | channel(8) | channel(0)
}
