//! Colors and icons of the window, the same on every system.
use super::*;

/// RGB values of everything that is painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Colors {
    pub page: u32,
    pub bar: u32,
    pub plate: u32,
    pub raised: u32,
    pub well: u32,
    pub line: u32,
    pub text: u32,
    pub quiet: u32,
    pub gray: u32,
    pub section: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub off: u32,
    pub knob: u32,
    pub knob_on: u32,
    /// The user's own theme: every surface needs an outline.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub contrast: bool,
}
impl Colors {
    /// Those of the program.
    pub const OWN: Self = Self {
        page: 0x252220,
        bar: 0x211E1C,
        plate: 0x302B27,
        raised: 0x3A322D,
        well: 0x1D1A18,
        line: 0x4D443D,
        text: 0xF3EDE2,
        quiet: 0xA59D94,
        gray: 0x7F766D,
        section: 0xE8957A,
        accent: 0xD97757,
        on_accent: 0x211A16,
        off: 0x554B43,
        knob: 0xCFC5B8,
        knob_on: 0xFFFFFF,
        contrast: false,
    };
}

/// Icons of 16 by 16 squares, drawn as rectangles: x, y, width, height.
pub(super) const ICONS: [&[[i32; 4]]; PAGE_COUNT] = [
    &[
        [3, 4, 10, 7],
        [1, 6, 2, 3],
        [13, 6, 2, 3],
        [4, 11, 2, 3],
        [10, 11, 2, 3],
    ],
    &[[4, 2, 3, 13], [7, 4, 2, 9], [9, 6, 2, 5]],
    &[
        [7, 1, 2, 4],
        [4, 5, 8, 2],
        [2, 7, 12, 2],
        [4, 9, 8, 2],
        [3, 11, 3, 4],
        [10, 11, 3, 4],
    ],
    &[
        [1, 2, 14, 2],
        [1, 9, 14, 2],
        [1, 4, 2, 5],
        [13, 4, 2, 5],
        [6, 12, 4, 2],
    ],
    &[
        [2, 3, 8, 2],
        [11, 1, 2, 6],
        [2, 10, 3, 2],
        [6, 8, 2, 6],
        [9, 10, 5, 2],
    ],
];
