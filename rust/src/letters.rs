//! The letters of what the pets say, as pictures.
//!
//! The parsed system font takes tens of megabytes: it has thousands of signs.
//! The pets need a hundred or two of them, so all usual letters are drawn in
//! the sizes at hand and the font is let go. It is read again, which takes as
//! long as several frames, only for another size or an unusual sign.
use fontdue::{Font, FontSettings, Metrics};
use std::collections::BTreeMap;

/// Letters of one size, with their coverage.
pub(crate) type Alphabet = BTreeMap<char, (Metrics, Vec<u8>)>;

/// More sizes than a company has at once; after a change of the size setting
/// the old ones go away.
const SIZES: usize = 8;

#[derive(Default)]
pub(crate) struct Letters {
    /// By the bits of the size, which is never negative.
    sizes: BTreeMap<u32, Alphabet>,
}
impl Letters {
    /// Reads the font once for all these sizes, so that the first word does
    /// not hold up a frame.
    pub fn prepare(&mut self, sizes: &[f32]) {
        let known = |size: &f32| self.sizes.contains_key(&size.to_bits());
        if !sizes.iter().all(known) {
            self.draw("", sizes);
        }
    }
    /// An alphabet with everything that `text` needs, or `None` without a font.
    pub fn of(&mut self, text: &str, size: f32) -> Option<&Alphabet> {
        let missing = |known: &Alphabet| text.chars().any(|c| !known.contains_key(&c));
        if self.sizes.get(&size.to_bits()).is_none_or(missing) {
            self.draw(text, &[size]);
        }
        self.sizes.get(&size.to_bits())
    }
    fn draw(&mut self, text: &str, sizes: &[f32]) {
        let Some(font) = font() else {
            return;
        };
        for &size in sizes {
            let key = size.to_bits();
            if self.sizes.len() >= SIZES && !self.sizes.contains_key(&key) {
                self.sizes.clear();
            }
            let known = self.sizes.entry(key).or_default();
            for c in usual().chain(text.chars()) {
                known.entry(c).or_insert_with(|| font.rasterize(c, size));
            }
        }
    }
}

/// What the phrases in both languages are made of.
fn usual() -> impl Iterator<Item = char> {
    (' '..='~').chain('А'..='я').chain("Ёё«»—–…’№".chars())
}

fn font() -> Option<Font> {
    [
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    .iter()
    .find_map(|path| {
        let settings = FontSettings {
            // Ligatures: single letters do not use them.
            load_substitutions: false,
            ..FontSettings::default()
        };
        Font::from_bytes(std::fs::read(path).ok()?, settings).ok()
    })
}

pub(crate) fn width(letters: &Alphabet, text: &str) -> f64 {
    text.chars()
        .filter_map(|c| Some(letters.get(&c)?.0.advance_width as f64))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same pictures and widths as from the font itself.
    #[test]
    fn letters_are_those_of_the_font() {
        let Some(font) = font() else {
            return;
        };
        let mut letters = Letters::default();
        // The last sign is not among the usual ones.
        for (text, size) in [("Привет, z z Z!", 24.0), ("Hi", 13.0), ("Ω Привет", 24.0)]
        {
            let known = letters.of(text, size).unwrap();
            for c in text.chars() {
                assert_eq!(known[&c], font.rasterize(c, size), "{c} at {size}");
            }
            let sum: f64 = text
                .chars()
                .map(|c| font.metrics(c, size).advance_width as f64)
                .sum();
            assert_eq!(width(known, text), sum);
        }
    }

    /// Every sign of the phrases is a usual one: none reads the font again.
    #[test]
    fn phrases_use_usual_letters() {
        let sources = [
            include_str!("dialogue.rs"),
            include_str!("activity_dialogue.rs"),
        ];
        for c in sources.iter().flat_map(|text| text.chars()) {
            assert!(c.is_ascii() || usual().any(|known| known == c), "{c:?}");
        }
    }

    #[test]
    fn old_sizes_do_not_pile_up() {
        let mut letters = Letters::default();
        for step in 0..3 * SIZES {
            letters.of("z", 13.0 + step as f32);
            assert!(letters.sizes.len() <= SIZES);
        }
    }
}
