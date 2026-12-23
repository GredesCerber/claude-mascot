//! Drawing with GDI, shared by the menus and the settings window.

use crate::activities::ActivityId;
use crate::engine::{Pet, Skin, State};
use crate::platform::wide;
use crate::render::Renderer;
use crate::Vec2;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETHIGHCONTRAST};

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

    /// # Safety
    /// `dc` must be a live device context.
    pub unsafe fn paint(&self, dc: HDC, left: i32, top: i32) {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = self.width;
        info.bmiHeader.biHeight = -self.height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        SetDIBitsToDevice(
            dc,
            left,
            top,
            self.width as u32,
            self.height as u32,
            0,
            0,
            0,
            self.height as u32,
            self.pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        );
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

pub(crate) fn colorref(rgb: u32) -> COLORREF {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// # Safety
/// `dc` must be a live device context.
pub(crate) unsafe fn fill(dc: HDC, rect: RECT, rgb: u32) {
    SetBkColor(dc, colorref(rgb));
    ExtTextOutW(dc, 0, 0, ETO_OPAQUE, &rect, null(), 0, null());
}

/// One line, or as many as fit when `align` has DT_WORDBREAK.
///
/// # Safety
/// `dc` and `font` must be alive.
pub(crate) unsafe fn text(
    dc: HDC,
    font: HFONT,
    rgb: u32,
    text: &[u16],
    mut place: RECT,
    align: DRAW_TEXT_FORMAT,
) {
    // The pointer of an empty slice leads nowhere, and Windows follows it.
    if text.is_empty() {
        return;
    }
    let line = if align & DT_WORDBREAK == 0 {
        DT_SINGLELINE | DT_END_ELLIPSIS
    } else {
        0
    };
    let previous = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, colorref(rgb));
    DrawTextW(
        dc,
        text.as_ptr(),
        text.len() as i32,
        &mut place,
        align | line | DT_NOPREFIX,
    );
    SelectObject(dc, previous);
}

pub(crate) fn text_width(font: HFONT, text: &[u16]) -> i32 {
    if text.is_empty() {
        return 0;
    }
    // SAFETY: the screen context is released again; the font is alive.
    unsafe {
        let dc = GetDC(null_mut());
        let previous = SelectObject(dc, font);
        let mut size: SIZE = zeroed();
        GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size);
        SelectObject(dc, previous);
        ReleaseDC(null_mut(), dc);
        size.cx
    }
}

/// How high the text becomes when it is broken into lines of this width.
pub(crate) fn text_height(font: HFONT, text: &[u16], width: i32) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let mut place = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: 0,
    };
    // SAFETY: as in `text_width`.
    unsafe {
        let dc = GetDC(null_mut());
        let previous = SelectObject(dc, font);
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut place,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
        SelectObject(dc, previous);
        ReleaseDC(null_mut(), dc);
    }
    place.bottom
}

/// The user's font of the system, `height` pixels high. The caller deletes it.
pub(crate) fn font(height: f64, weight: u32) -> HFONT {
    // SAFETY: the face name outlives the call.
    unsafe {
        CreateFontW(
            -(height.round() as i32),
            0,
            0,
            0,
            weight as i32,
            0,
            0,
            0,
            u32::from(DEFAULT_CHARSET),
            u32::from(OUT_DEFAULT_PRECIS),
            u32::from(CLIP_DEFAULT_PRECIS),
            u32::from(CLEARTYPE_QUALITY),
            u32::from(DEFAULT_PITCH),
            wide("Segoe UI").as_ptr(),
        )
    }
}

/// The user chose a theme with high contrast; our colors would defeat it.
pub(crate) fn high_contrast() -> bool {
    #[repr(C)]
    struct HighContrast {
        size: u32,
        flags: u32,
        scheme: *mut u16,
    }
    const HCF_HIGHCONTRASTON: u32 = 1;
    let mut info = HighContrast {
        size: size_of::<HighContrast>() as u32,
        flags: 0,
        scheme: null_mut(),
    };
    // SAFETY: the structure has the layout and size of HIGHCONTRASTW.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            info.size,
            (&mut info as *mut HighContrast).cast(),
            0,
        ) != 0
            && info.flags & HCF_HIGHCONTRASTON != 0
    }
}
