//! The letters of what the pets say, as pictures.
//!
//! The parsed system font takes tens of megabytes: it has thousands of signs.
//! The pets need a hundred or two of them, so all usual letters are drawn in
//! the sizes at hand and the font is let go. It is read again, which takes as
//! long as several frames, only for another size or an unusual sign.
use fontdue::{Font, FontSettings, Metrics};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// Letters of one size, with their coverage.
pub(crate) type Alphabet = BTreeMap<char, (Metrics, Vec<u8>)>;

/// More sizes than a company has at once; after a change of the size setting
/// the old ones go away.
const SIZES: usize = 8;

/// While the size is being changed in the settings, each step needs letters.
const KEEP: Duration = Duration::from_secs(5);

/// A font that cannot be read is not looked for at every frame.
const RETRY: Duration = Duration::from_secs(60);

#[derive(Default)]
enum Source {
    #[default]
    Unread,
    Read(Box<Font>, Instant),
    Missing(Instant),
}

#[derive(Default)]
pub(crate) struct Letters {
    /// By the bits of the size, which is never negative.
    sizes: BTreeMap<u32, Alphabet>,
    source: Source,
    strong: bool,
}
impl Letters {
    /// The same letters, but bold.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn strong() -> Self {
        Self {
            strong: true,
            ..Self::default()
        }
    }
    /// Call it before every picture: the letters for all these sizes are there
    /// before the first word, and a font that is not needed any more goes away.
    pub fn prepare(&mut self, sizes: &[f32]) {
        self.let_go(Instant::now());
        let known = |size: &f32| self.sizes.contains_key(&size.to_bits());
        if !sizes.iter().all(known) {
            self.draw("", sizes);
        }
    }
    fn let_go(&mut self, now: Instant) {
        let over = match &self.source {
            Source::Unread => false,
            Source::Read(_, used) => now.saturating_duration_since(*used) >= KEEP,
            Source::Missing(tried) => now.saturating_duration_since(*tried) >= RETRY,
        };
        if over {
            self.source = Source::Unread;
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
        let now = Instant::now();
        if matches!(self.source, Source::Unread) {
            self.source = match font(self.strong) {
                Some(font) => Source::Read(Box::new(font), now),
                None => Source::Missing(now),
            };
        }
        let Source::Read(font, used) = &mut self.source else {
            return;
        };
        *used = now;
        for &size in sizes {
            let known = self.sizes.entry(size.to_bits()).or_default();
            for c in usual().chain(text.chars()) {
                known.entry(c).or_insert_with(|| font.rasterize(c, size));
            }
        }
        if self.sizes.len() > SIZES {
            self.sizes
                .retain(|key, _| sizes.iter().any(|size| size.to_bits() == *key));
        }
    }
}

/// What the phrases in both languages are made of.
fn usual() -> impl Iterator<Item = char> {
    (' '..='~').chain('А'..='я').chain("Ёё«»—–…’№".chars())
}

/// The one that the desktop itself uses for letters without serifs.
#[cfg(target_os = "linux")]
fn system_font(like: &str) -> Option<String> {
    let answer = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", like])
        .output()
        .ok()?;
    String::from_utf8(answer.stdout).ok()
}

#[cfg(not(target_os = "linux"))]
fn system_font(_like: &str) -> Option<String> {
    None
}

fn font(strong: bool) -> Option<Font> {
    let read = |path: &str| {
        let settings = FontSettings {
            // Ligatures: single letters do not use them.
            load_substitutions: false,
            ..FontSettings::default()
        };
        Font::from_bytes(std::fs::read(path).ok()?, settings).ok()
    };
    let bold = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ];
    let usual = [
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/liberation-sans-fonts/LiberationSans-Regular.ttf",
    ];
    // Without bold ones the usual ones have to do.
    let mut paths = bold.iter().filter(|_| strong);
    paths
        .find_map(|path| read(path))
        .or_else(|| read(&system_font("sans:bold:lang=ru").filter(|_| strong)?))
        .or_else(|| usual.iter().find_map(|path| read(path)))
        .or_else(|| read(&system_font("sans:lang=ru")?))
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
        let Some(font) = font(false) else {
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
            let sizes = [15.0, 16.0 + step as f32];
            letters.prepare(&sizes);
            assert!(letters.sizes.len() <= SIZES);
            // Never one of those that are needed now.
            let known = |size: &f32| letters.sizes.contains_key(&size.to_bits());
            assert!(sizes.iter().all(known) || font(false).is_none());
        }
    }

    #[test]
    fn the_font_is_kept_for_a_moment_only() {
        let mut letters = Letters::default();
        letters.prepare(&[15.0]);
        let Source::Read(_, used) = letters.source else {
            return;
        };
        letters.let_go(used + KEEP / 2);
        assert!(matches!(letters.source, Source::Read(..)));
        letters.let_go(used + KEEP);
        assert!(matches!(letters.source, Source::Unread));
        assert!(letters.of("z", 15.0).is_some());
        assert!(matches!(letters.source, Source::Unread), "read for nothing");
    }

    #[test]
    fn a_missing_font_is_not_looked_for_at_every_frame() {
        let tried = Instant::now();
        let mut letters = Letters {
            source: Source::Missing(tried),
            ..Letters::default()
        };
        assert!(letters.of("z", 15.0).is_none());
        letters.let_go(tried + RETRY / 2);
        assert!(matches!(letters.source, Source::Missing(_)));
        letters.let_go(tried + RETRY);
        assert!(matches!(letters.source, Source::Unread));
    }
}
