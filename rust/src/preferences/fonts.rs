//! The letters of the window, as Windows draws them.
use super::*;

pub(super) type Face = HFONT;

/// Fonts of one monitor scale.
pub(super) struct Fonts {
    pub scale: f64,
    pub text: HFONT,
    pub strong: HFONT,
    pub small: HFONT,
    pub section: HFONT,
    pub title: HFONT,
}
impl Fonts {
    pub fn new(scale: f64) -> Self {
        Self {
            scale,
            text: font(15.0 * scale, FW_NORMAL),
            strong: font(15.0 * scale, FW_SEMIBOLD),
            small: font(13.0 * scale, FW_NORMAL),
            section: font(14.0 * scale, FW_SEMIBOLD),
            title: font(22.0 * scale, FW_SEMIBOLD),
        }
    }
    pub fn px(&self, value: i32) -> i32 {
        (f64::from(value) * self.scale).round() as i32
    }
    pub fn ink(&self, ink: Ink) -> Face {
        match ink {
            Ink::Title => self.title,
            Ink::Section => self.section,
            Ink::Text => self.text,
            Ink::Quiet => self.small,
        }
    }
    pub fn width(&self, font: Face, text: &str) -> i32 {
        text_width(font, &units(text))
    }
    /// Of a text that breaks into lines.
    pub fn height(&self, font: Face, text: &str, width: i32) -> i32 {
        text_height(font, &units(text), width)
    }
}
impl Drop for Fonts {
    fn drop(&mut self) {
        for font in [self.text, self.strong, self.small, self.section, self.title] {
            // SAFETY: created by `new`; the controls have got other fonts or are gone.
            unsafe {
                DeleteObject(font);
            }
        }
    }
}
pub(super) fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}
