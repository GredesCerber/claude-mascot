//! The letters of the window, drawn by the program itself.
use super::*;
use crate::letters::{width as advance, Letters};
use crate::render::{draw_text, Canvas};
use std::cell::RefCell;

/// A size in pixels, and whether it is bold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Face {
    size: f32,
    strong: bool,
}

/// Fonts of one desktop scale.
pub(super) struct Fonts {
    pub scale: f64,
    pub text: Face,
    pub strong: Face,
    pub small: Face,
    pub section: Face,
    pub title: Face,
    letters: RefCell<[Letters; 2]>,
}

/// Where a line begins in its place.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Align {
    Left,
    Center,
}

impl Fonts {
    pub fn new(scale: f64) -> Self {
        let face = |size: f64, strong| Face {
            size: (size * scale).round() as f32,
            strong,
        };
        Self {
            scale,
            text: face(14.0, false),
            strong: face(14.0, true),
            small: face(12.0, false),
            section: face(13.0, true),
            title: face(21.0, true),
            letters: RefCell::new([Letters::default(), Letters::strong()]),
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
    pub fn width(&self, face: Face, text: &str) -> i32 {
        self.exact(face, text).ceil() as i32
    }
    pub fn exact(&self, face: Face, text: &str) -> f64 {
        let letters = &mut self.letters.borrow_mut()[usize::from(face.strong)];
        letters.of(text, face.size).map_or(
            0.6 * f64::from(face.size) * text.chars().count() as f64,
            |known| advance(known, text),
        )
    }
    fn line(face: Face) -> i32 {
        (face.size * 1.36).round() as i32
    }
    /// Of a text that breaks into lines.
    pub fn height(&self, face: Face, text: &str, width: i32) -> i32 {
        self.lines(face, text, width).len() as i32 * Self::line(face)
    }
    /// Broken between words; a longer word goes over the edge.
    fn lines(&self, face: Face, text: &str, width: i32) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for paragraph in text.lines() {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let longer = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && self.width(face, &longer) > width {
                    out.push(std::mem::replace(&mut line, word.into()));
                } else {
                    line = longer;
                }
            }
            out.push(line);
        }
        out
    }
    /// The beginning of a text that has to stay in one line.
    fn fitted(&self, face: Face, text: &str, width: i32) -> String {
        if self.width(face, text) <= width {
            return text.into();
        }
        let mut short: String = text.into();
        while short.pop().is_some() {
            let shown = format!("{}…", short.trim_end());
            if self.width(face, &shown) <= width {
                return shown;
            }
        }
        String::new()
    }

    /// One line in the middle of the height of its place.
    pub fn say(
        &self,
        canvas: &mut Canvas,
        face: Face,
        text: &str,
        [x, y, w, h]: [i32; 4],
        align: Align,
        rgb: u32,
    ) {
        let text = self.fitted(face, text, w);
        self.put(
            canvas,
            face,
            &text,
            [x, y + (h - Self::line(face)) / 2, w],
            align,
            rgb,
        );
    }

    /// As many lines as it takes, from the top.
    pub fn tell(&self, canvas: &mut Canvas, face: Face, text: &str, [x, y, w]: [i32; 3], rgb: u32) {
        for (n, line) in (0..).zip(self.lines(face, text, w)) {
            let y = y + n * Self::line(face);
            self.put(canvas, face, &line, [x, y, w], Align::Left, rgb);
        }
    }

    fn put(
        &self,
        canvas: &mut Canvas,
        face: Face,
        text: &str,
        [x, y, w]: [i32; 3],
        align: Align,
        rgb: u32,
    ) {
        let left = match align {
            Align::Left => x,
            Align::Center => x + (w - self.width(face, text)) / 2,
        };
        let base = f64::from(y) + f64::from(face.size) * 1.04;
        let letters = &mut self.letters.borrow_mut()[usize::from(face.strong)];
        draw_text(
            canvas,
            letters,
            text,
            (left.into(), base),
            face.size,
            0xFF00_0000 | rgb,
        );
    }
}
