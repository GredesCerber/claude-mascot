//! What stands on a page, as a list. Nothing here touches a window: the list is
//! made anew after every change and `controls` brings the window into line.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    Plain,
    /// The one thing the page is about.
    Primary,
    /// Only an outline: does something that is seldom wanted.
    Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ink {
    Title,
    Section,
    Text,
    Quiet,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Label(Ink),
    /// A section in the bar at the left.
    Nav(usize),
    /// "Do not disturb" below them.
    Rest,
    /// A whole row with a switch at its end.
    Toggle,
    /// One of the words in a dark well.
    Segment,
    /// A pet in its color.
    Card(u32),
    /// One of the characters.
    Preset(usize),
    Swatch(u32),
    Button(Look),
    Invite,
    Slider,
    Edit,
    Gallery,
}
impl Kind {
    pub fn class(self) -> &'static str {
        match self {
            Self::Label(_) => "STATIC",
            Self::Slider => "msctls_trackbar32",
            Self::Edit => "EDIT",
            Self::Gallery => "",
            _ => "BUTTON",
        }
    }
    pub fn style(self) -> u32 {
        const SS_NOPREFIX: u32 = 0x80;
        match self {
            Self::Label(_) => SS_NOPREFIX,
            Self::Slider => TBS_HORZ | TBS_BOTH | TBS_NOTICKS | WS_TABSTOP,
            Self::Edit => WS_TABSTOP | ES_AUTOHSCROLL as u32,
            Self::Gallery => WS_TABSTOP,
            Self::Toggle => (BS_AUTOCHECKBOX | BS_MULTILINE) as u32 | WS_TABSTOP,
            // The tab stop of a group is set where the choice is.
            _ if self.is_choice() => BS_AUTORADIOBUTTON as u32,
            _ => (BS_PUSHBUTTON | BS_MULTILINE) as u32 | WS_TABSTOP,
        }
    }
    /// One of several, of which one is on. Windows moves between them with the
    /// arrow keys and stops at the group only once with Tab.
    pub fn is_choice(self) -> bool {
        matches!(
            self,
            Self::Nav(_) | Self::Segment | Self::Card(_) | Self::Preset(_) | Self::Swatch(_)
        )
    }
    pub fn is_button(self) -> bool {
        self.class() == "BUTTON"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spec {
    pub id: i32,
    pub kind: Kind,
    pub text: String,
    /// The second, quieter line. For an edit the hint while it is empty.
    pub note: String,
    /// In pixels from the top left corner of the page.
    pub place: [i32; 4],
    pub on: bool,
    pub enabled: bool,
    /// First of a group, or a control of its own.
    pub first: bool,
}
impl Spec {
    pub fn bottom(&self) -> i32 {
        self.place[1] + self.place[3]
    }
}

/// What the page itself paints under its controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plate {
    Row,
    /// The dark ground of segments.
    Well,
    /// The ground of an edit, with the line below it.
    Field {
        accent: bool,
    },
}

#[derive(Debug, Default)]
pub(super) struct Page {
    pub specs: Vec<Spec>,
    pub plates: Vec<(Plate, [i32; 4])>,
    pub height: i32,
}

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
    pub fn ink(&self, ink: Ink) -> HFONT {
        match ink {
            Ink::Title => self.title,
            Ink::Section => self.section,
            Ink::Text => self.text,
            Ink::Quiet => self.small,
        }
    }
    pub fn width(&self, font: HFONT, text: &str) -> i32 {
        text_width(font, &units(text))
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

pub(super) const MARGIN: i32 = 28;
const ROW_PAD: i32 = 16;
const BUTTON_H: i32 = 38;
const SWITCH_W: i32 = 44;

/// Writes a page from top to bottom.
pub(super) struct Writer<'a> {
    pub fonts: &'a Fonts,
    pub page: Page,
    left: i32,
    right: i32,
    y: i32,
    next_label: i32,
}
impl<'a> Writer<'a> {
    /// `width` is that of the visible page.
    pub fn new(fonts: &'a Fonts, width: i32) -> Self {
        let margin = fonts.px(MARGIN);
        Self {
            fonts,
            page: Page::default(),
            left: margin,
            right: (width - margin).max(margin + fonts.px(200)),
            y: fonts.px(22),
            next_label: ID_LABELS,
        }
    }
    pub fn finish(mut self) -> Page {
        self.page.height = self.y + self.fonts.px(22);
        self.page
    }
    fn px(&self, value: i32) -> i32 {
        self.fonts.px(value)
    }

    fn put(&mut self, id: i32, kind: Kind, text: &str, place: [i32; 4]) -> &mut Spec {
        self.page.specs.push(Spec {
            id,
            kind,
            text: text.into(),
            note: String::new(),
            place,
            on: false,
            enabled: true,
            first: true,
        });
        self.page.specs.last_mut().unwrap()
    }
    /// Text that breaks into lines; returns the height.
    fn label(&mut self, ink: Ink, text: &str, x: i32, y: i32, width: i32) -> i32 {
        let height = text_height(self.fonts.ink(ink), &units(text), width);
        let id = self.next_label;
        self.next_label += 1;
        self.put(id, Kind::Label(ink), text, [x, y, width, height]);
        height
    }

    pub fn title(&mut self, title: &str, about: &str) {
        let width = self.right - self.left;
        self.y += self.label(Ink::Title, title, self.left, self.y, width) + self.px(2);
        self.y += self.label_text(about, width) + self.px(14);
    }
    fn label_text(&mut self, about: &str, width: i32) -> i32 {
        if about.is_empty() {
            return 0;
        }
        self.label(Ink::Quiet, about, self.left, self.y, width)
    }
    pub fn section(&mut self, text: &str) {
        self.y += self.px(12);
        let width = self.right - self.left;
        self.y += self.label(Ink::Section, text, self.left, self.y, width) + self.px(8);
    }
    /// A quiet line of its own.
    pub fn remark(&mut self, text: &str) {
        if !text.is_empty() {
            let width = self.right - self.left;
            self.y += self.label_text(text, width) + self.px(8);
        }
    }

    pub fn toggle(&mut self, id: i32, text: &str, note: &str, on: bool) {
        let width = self.right - self.left;
        let inner = width - self.px(2 * ROW_PAD + SWITCH_W + 14);
        let height = self.row_height(text, note, inner).max(self.px(52));
        let spec = self.put(id, Kind::Toggle, text, [0; 4]);
        spec.note = note.into();
        spec.on = on;
        let place = [self.left, self.y, width, height];
        self.page.specs.last_mut().unwrap().place = place;
        self.y += height + self.px(6);
    }
    fn row_height(&self, text: &str, note: &str, width: i32) -> i32 {
        text_height(self.fonts.text, &units(text), width)
            + text_height(self.fonts.small, &units(note), width)
            + self.px(2 * 12)
    }

    /// A row with words at the left and `controls` at the right. If both do not
    /// fit side by side, the controls go below the words.
    pub fn row(&mut self, text: &str, note: &str, controls: Vec<Part>) {
        let pad = self.px(ROW_PAD);
        let width = self.right - self.left;
        let gap = self.px(8);
        let sizes: Vec<_> = controls.iter().map(|part| part.size(self.fonts)).collect();
        let taken =
            sizes.iter().map(|(w, _)| w).sum::<i32>() + gap * (sizes.len() as i32 - 1).max(0);
        let tallest = sizes.iter().map(|&(_, h)| h).max().unwrap_or(0);
        let words = self.fonts.width(self.fonts.text, text);
        let beside = width - 2 * pad - taken - self.px(20);
        let is_beside = beside >= words.min(self.px(240)).max(self.px(90));
        let words_w = if is_beside { beside } else { width - 2 * pad };
        let words_h = self.row_height(text, note, words_w);
        let height = if is_beside {
            words_h.max(tallest + self.px(16)).max(self.px(52))
        } else {
            words_h + tallest
        };
        let place = [self.left, self.y, width, height];
        self.page.plates.push((Plate::Row, place));
        let inner = words_h - self.px(24);
        let top = if is_beside {
            self.y + (height - inner) / 2
        } else {
            self.y + self.px(12)
        };
        let first = self.label(Ink::Text, text, self.left + pad, top, words_w);
        if !note.is_empty() {
            self.label(Ink::Quiet, note, self.left + pad, top + first, words_w);
        }
        let (mut x, middle) = if is_beside {
            (self.right - pad - taken, self.y + height / 2)
        } else {
            (self.left + pad, self.y + words_h - self.px(6) + tallest / 2)
        };
        for (part, (w, h)) in controls.into_iter().zip(sizes) {
            self.part(part, [x, middle - h / 2, w, h]);
            x += w + gap;
        }
        self.y += height + self.px(6);
    }

    /// Controls one after another, in as many lines as they need.
    pub fn flow(&mut self, gap: i32, parts: Vec<Part>) {
        let gap = self.px(gap);
        let (mut x, mut tallest) = (self.left, 0);
        for part in parts {
            let (w, h) = part.size(self.fonts);
            let w = w.min(self.right - self.left);
            if x > self.left && x + w > self.right {
                x = self.left;
                self.y += tallest + gap;
                tallest = 0;
            }
            self.part(part, [x, self.y, w, h]);
            x += w + gap;
            tallest = tallest.max(h);
        }
        self.y += tallest + self.px(8);
    }

    /// A question word and the choice of a pet. Long names break into lines.
    pub fn who(&mut self, word: &str, id: i32, names: &[&str], on: usize) {
        let label = self.fonts.width(self.fonts.text, word) + self.px(12);
        let start = self.left + label;
        let pad = self.px(3);
        let line = self.px(BUTTON_H) - 2 * pad;
        let widest = self.right - start - 2 * pad;
        let text_h = text_height(self.fonts.text, &units(word), label);
        let top = self.y;
        self.label(
            Ink::Text,
            word,
            self.left,
            top + (self.px(BUTTON_H) - text_h) / 2,
            label,
        );
        let plate = self.page.plates.len();
        self.page.plates.push((Plate::Well, [0; 4]));
        let (mut x, mut y, mut end) = (0, top + pad, 0);
        for (i, name) in names.iter().enumerate() {
            let w = segment_width(self.fonts, name).min(widest);
            if x > 0 && x + w > widest {
                x = 0;
                y += line;
            }
            let place = [start + pad + x, y, w, line];
            let spec = self.put(id + i as i32, Kind::Segment, name, place);
            spec.on = i == on;
            spec.first = i == 0;
            x += w;
            end = end.max(x);
        }
        let height = y + line + pad - top;
        self.page.plates[plate].1 = [start, top, end + 2 * pad, height];
        self.y += height + self.px(14);
    }

    /// Cards that share the width, in lines of at most `most`.
    pub fn columns(&mut self, most: i32, narrowest: i32, height: i32, parts: Vec<Part>) {
        let gap = self.px(12);
        let width = self.right - self.left;
        let columns = ((width + gap) / (self.px(narrowest) + gap)).clamp(1, most);
        // Two and two look better than three and one.
        let columns = if columns == 3 && parts.len() == 4 {
            2
        } else {
            columns
        };
        let card = (width - gap * (columns - 1)) / columns;
        let height = self.px(height);
        let lines = (parts.len() as i32 + columns - 1) / columns;
        for (i, part) in (0..).zip(parts) {
            let x = self.left + (i % columns) * (card + gap);
            let y = self.y + (i / columns) * (height + gap);
            self.part(part, [x, y, card, height]);
        }
        self.y += lines * (height + gap) - gap + self.px(8);
    }

    /// A plate with lines of controls, each with a word in front.
    pub fn sheet(&mut self, lines: Vec<(&str, Vec<Part>, Vec<Part>)>) {
        let pad = self.px(ROW_PAD);
        let gap = self.px(10);
        let top = self.y;
        let words = lines
            .iter()
            .map(|(word, ..)| self.fonts.width(self.fonts.text, word))
            .max()
            .unwrap_or(0)
            + self.px(20);
        self.y += pad;
        let plate = self.page.plates.len();
        self.page.plates.push((Plate::Row, [0; 4]));
        for (word, parts, at_end) in lines {
            let text_h = text_height(self.fonts.text, &units(word), words);
            let y = self.y + (self.px(BUTTON_H) - text_h) / 2;
            self.label(Ink::Text, word, self.left + pad, y, words);
            let start = self.left + pad + words;
            let end = self.right - pad;
            let (mut x, mut tallest) = (start, 0);
            let total: i32 = at_end.iter().map(|p| p.size(self.fonts).0 + gap).sum();
            let count = parts.len();
            for (i, part) in parts.into_iter().chain(at_end).enumerate() {
                let (w, h) = part.size(self.fonts);
                if i == count && x + total - gap <= end {
                    x = end + gap - total;
                }
                if x > start && x + w > end {
                    x = start;
                    self.y += tallest + gap;
                    tallest = 0;
                }
                let y = self.y + (self.px(BUTTON_H) - h).max(0) / 2;
                self.part(part, [x, y, w, h]);
                x += w + gap;
                tallest = tallest.max(self.px(BUTTON_H)).max(h);
            }
            self.y += tallest.max(text_h) + gap;
        }
        self.y += pad - gap;
        self.page.plates[plate].1 = [self.left, top, self.right - self.left, self.y - top];
        self.y += self.px(6);
    }

    /// The word "Scenes" with the search and the button for a random one.
    pub fn search(&mut self, title: &str, parts: Vec<Part>) {
        self.y += self.px(12);
        let width = self.fonts.width(self.fonts.section, title) + self.px(2);
        let text_h = text_height(self.fonts.section, &units(title), width);
        let y = self.y + (self.px(BUTTON_H) - text_h) / 2;
        self.label(Ink::Section, title, self.left, y, width);
        let mut x = self.left + width + self.px(18);
        let last = parts.len() - 1;
        for (i, part) in parts.into_iter().enumerate() {
            let (w, h) = part.size(self.fonts);
            if i == last {
                x = x.max(self.right - w);
            }
            self.part(part, [x, self.y, w, h]);
            x += w + self.px(10);
        }
        self.y += self.px(BUTTON_H + 12);
    }

    pub fn gallery(&mut self, id: i32, name: &str, count: usize) {
        let width = self.right - self.left;
        let height = AnimationGallery::height_for(width, self.fonts.scale, count);
        self.put(id, Kind::Gallery, name, [self.left, self.y, width, height]);
        self.y += height;
    }

    fn part(&mut self, part: Part, place: [i32; 4]) {
        let [x, y, w, h] = place;
        match part {
            Part::Control {
                id,
                kind,
                text,
                note,
                on,
                enabled,
                first,
                ..
            } => {
                let spec = self.put(id, kind, &text, place);
                spec.note = note;
                spec.on = on;
                spec.enabled = enabled;
                spec.first = first;
            }
            Part::Word(ink, text) => {
                self.label(ink, &text, x, y, w);
            }
            Part::Number(text, _) => {
                self.label(Ink::Text, &text, x, y, w);
            }
            Part::Segments { id, words, on } => {
                self.page.plates.push((Plate::Well, place));
                let pad = self.px(3);
                let mut x = x + pad;
                for (i, word) in words.iter().enumerate() {
                    let w = segment_width(self.fonts, word);
                    let place = [x, y + pad, w, h - 2 * pad];
                    let spec = self.put(id + i as i32, Kind::Segment, word, place);
                    spec.on = on == Some(i);
                    spec.first = i == 0;
                    x += w;
                }
            }
            Part::Edit {
                id,
                text,
                hint,
                accent,
                ..
            } => {
                self.page.plates.push((Plate::Field { accent }, place));
                let line = text_height(self.fonts.text, &units("Щg"), 1000) + self.px(2);
                let pad = self.px(11);
                let place = [x + pad, y + (h - line) / 2, w - 2 * pad, line];
                self.put(id, Kind::Edit, &text, place).note = hint;
            }
        }
    }
}

fn segment_width(fonts: &Fonts, word: &str) -> i32 {
    // Bold is wider, and the word must not move when it is chosen.
    fonts.width(fonts.section, word) + fonts.px(24)
}

/// Something to put into a row.
pub(super) enum Part {
    Control {
        id: i32,
        kind: Kind,
        text: String,
        note: String,
        on: bool,
        enabled: bool,
        first: bool,
        /// Zero: as wide as its words.
        size: (i32, i32),
    },
    Word(Ink, String),
    /// A number in a place that stays as wide as this one needs.
    Number(String, &'static str),
    Segments {
        id: i32,
        words: Vec<String>,
        on: Option<usize>,
    },
    Edit {
        id: i32,
        text: String,
        hint: String,
        width: i32,
        accent: bool,
    },
}
impl Part {
    pub fn new(id: i32, kind: Kind, text: &str) -> Self {
        Self::Control {
            id,
            kind,
            text: text.into(),
            note: String::new(),
            on: false,
            enabled: true,
            first: true,
            size: (0, BUTTON_H),
        }
    }
    pub fn button(id: i32, look: Look, text: &str) -> Self {
        Self::new(id, Kind::Button(look), text)
    }
    pub fn segments(id: i32, words: &[&str], on: Option<usize>) -> Self {
        Self::Segments {
            id,
            words: words.iter().map(|word| (*word).into()).collect(),
            on,
        }
    }
    pub fn sized(mut self, width: i32, height: i32) -> Self {
        if let Self::Control { size, .. } = &mut self {
            *size = (width, height);
        }
        self
    }
    pub fn noted(mut self, text: &str) -> Self {
        if let Self::Control { note, .. } = &mut self {
            *note = text.into();
        }
        self
    }
    pub fn enabled_if(mut self, condition: bool) -> Self {
        if let Self::Control { enabled, .. } = &mut self {
            *enabled = condition;
        }
        self
    }
    /// A member of the group that the last `first` began.
    pub fn chosen_if(mut self, condition: bool, begins: bool) -> Self {
        if let Self::Control { on, first, .. } = &mut self {
            *on = condition;
            *first = begins;
        }
        self
    }
    fn size(&self, fonts: &Fonts) -> (i32, i32) {
        match self {
            Self::Control {
                kind, text, size, ..
            } => {
                let (width, height) = (fonts.px(size.0), fonts.px(size.1));
                let font = match kind {
                    Kind::Button(Look::Primary) => fonts.strong,
                    _ => fonts.text,
                };
                if width > 0 {
                    (width, height)
                } else {
                    (fonts.width(font, text) + fonts.px(30), height)
                }
            }
            Self::Word(ink, text) => {
                let font = fonts.ink(*ink);
                let width = fonts.width(font, text) + fonts.px(2);
                (width, text_height(font, &units(text), width))
            }
            Self::Number(_, widest) => {
                let width = fonts.width(fonts.text, widest) + fonts.px(2);
                (width, text_height(fonts.text, &units(widest), width))
            }
            Self::Segments { words, .. } => (
                words
                    .iter()
                    .map(|word| segment_width(fonts, word))
                    .sum::<i32>()
                    + fonts.px(6),
                fonts.px(BUTTON_H),
            ),
            Self::Edit { width, .. } => (fonts.px(*width), fonts.px(BUTTON_H)),
        }
    }
}
