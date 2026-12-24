//! The look of the window: the same surfaces as on Windows, on a canvas.
use super::*;
use crate::picture::Picture;
use crate::render::Canvas;

pub(super) fn fill(canvas: &mut Canvas, [x, y, w, h]: [i32; 4], rgb: u32) {
    if w > 0 && h > 0 {
        canvas.rect(x.into(), y.into(), w.into(), h.into(), 0xFF00_0000 | rgb);
    }
}

pub(super) fn outline(canvas: &mut Canvas, [x, y, w, h]: [i32; 4], thick: i32, rgb: u32) {
    for side in [
        [x, y, w, thick],
        [x, y + h - thick, w, thick],
        [x, y, thick, h],
        [x + w - thick, y, thick, h],
    ] {
        fill(canvas, side, rgb);
    }
}

fn inset([x, y, w, h]: [i32; 4], by: i32) -> [i32; 4] {
    [x + by, y + by, w - 2 * by, h - 2 * by]
}

fn show(canvas: &mut Canvas, picture: &Picture, left: i32, top: i32) {
    let rows = picture.pixels.chunks_exact(picture.width.max(1) as usize);
    for (y, row) in (top..).zip(rows) {
        for (x, &pixel) in (left..).zip(row) {
            canvas.pixel(x, y, 0xFF00_0000 | pixel);
        }
    }
}

/// How a control stands at this moment.
#[derive(Clone, Copy, Default)]
pub(super) struct Stand {
    pub hot: bool,
    pub focus: bool,
}

pub(super) fn plates(canvas: &mut Canvas, f: &Fonts, page: &Page, (left, up): (i32, i32)) {
    let c = Colors::OWN;
    for &(plate, [x, y, w, h]) in &page.plates {
        let area = [x + left, y - up, w, h];
        match plate {
            Plate::Row => fill(canvas, area, c.plate),
            Plate::Well => fill(canvas, area, c.well),
            Plate::Field { accent } => {
                fill(canvas, area, c.well);
                if accent {
                    let two = f.px(2);
                    fill(canvas, [area[0], area[1] + h - two, w, two], c.accent);
                } else {
                    outline(canvas, area, f.px(1).max(1), c.line);
                }
            }
        }
    }
}

/// What is under a control: a button without a ground of its own needs it.
fn ground(page: &Page, spec: &Spec) -> u32 {
    let c = Colors::OWN;
    let [x, y, ..] = spec.place;
    let below = page
        .plates
        .iter()
        .rev()
        .find(|(_, [px, py, pw, ph])| x >= *px && x < px + pw && y >= *py && y < py + ph);
    match below {
        Some((Plate::Row, _)) => c.plate,
        Some(_) => c.well,
        None => c.page,
    }
}

/// One control. `area` is its place on the canvas.
pub(super) fn control(
    canvas: &mut Canvas,
    f: &Fonts,
    page: &Page,
    spec: &Spec,
    area: [i32; 4],
    stand: Stand,
) {
    let c = Colors::OWN;
    let [x, y, w, h] = area;
    let (on, lit) = (spec.on, stand.hot && spec.enabled);
    let (one, two) = (f.px(1).max(1), f.px(2).max(1));
    match spec.kind {
        Kind::Label(ink) => {
            let rgb = match ink {
                Ink::Section => c.section,
                Ink::Quiet => c.quiet,
                _ => c.text,
            };
            f.tell(canvas, f.ink(ink), &spec.text, [x, y, w], rgb);
        }
        Kind::Nav(icon) => {
            fill(canvas, area, if on || lit { c.raised } else { c.bar });
            if on {
                fill(canvas, [x, y, f.px(3), h], c.accent);
            }
            let size = f.px(18);
            let left = x + f.px(14);
            let top = y + (h - size) / 2;
            let at = |value: i32| value * size / 16;
            for &[ix, iy, iw, ih] in ICONS[icon.min(PAGE_COUNT - 1)] {
                let square = [
                    left + at(ix),
                    top + at(iy),
                    at(ix + iw) - at(ix),
                    at(iy + ih) - at(iy),
                ];
                fill(canvas, square, if on { c.accent } else { c.quiet });
            }
            let words = left + size + f.px(11);
            let face = if on { f.strong } else { f.text };
            let place = [words, y, x + w - words, h];
            f.say(canvas, face, &spec.text, place, Align::Left, c.text);
        }
        Kind::Rest => {
            fill(canvas, area, if lit { c.raised } else { c.plate });
            let (left, wide) = (x + f.px(14), w - f.px(28));
            let top = y + f.px(12);
            f.tell(canvas, f.strong, &spec.text, [left, top, wide], c.text);
            let top = top + f.height(f.strong, &spec.text, wide);
            f.tell(canvas, f.small, &spec.note, [left, top, wide], c.quiet);
        }
        Kind::Toggle => {
            fill(canvas, area, if lit { c.raised } else { c.plate });
            let pad = f.px(16);
            let (sw, sh) = (f.px(44), f.px(24));
            let left = x + w - pad - sw;
            let top = y + (h - sh) / 2;
            fill(
                canvas,
                [left, top, sw, sh],
                if on { c.accent } else { c.off },
            );
            let knob = f.px(18);
            let edge = (sh - knob) / 2;
            let at = if on {
                left + sw - edge - knob
            } else {
                left + edge
            };
            let rgb = if on { c.knob_on } else { c.knob };
            fill(canvas, [at, top + edge, knob, knob], rgb);
            let wide = left - f.px(14) - x - pad;
            let title = f.height(f.text, &spec.text, wide);
            let note = f.height(f.small, &spec.note, wide);
            let top = y + (h - title - note) / 2;
            f.tell(canvas, f.text, &spec.text, [x + pad, top, wide], c.text);
            f.tell(
                canvas,
                f.small,
                &spec.note,
                [x + pad, top + title, wide],
                c.quiet,
            );
        }
        Kind::Segment => {
            let (paper, ink) = if on {
                (c.accent, c.on_accent)
            } else if lit {
                (c.raised, c.text)
            } else {
                (c.well, c.quiet)
            };
            fill(canvas, area, paper);
            let face = if on { f.section } else { f.small };
            f.say(canvas, face, &spec.text, area, Align::Center, ink);
        }
        Kind::Card(color) => {
            let paper = if on || lit { c.raised } else { c.plate };
            fill(canvas, area, paper);
            let words = f.px(34);
            if let Some(picture) = Picture::portrait(color, paper, 4.0 * f.scale) {
                let left = x + (w - picture.width) / 2;
                show(
                    canvas,
                    &picture,
                    left,
                    y + (h - words - picture.height) / 2 + f.px(6),
                );
            }
            let place = [x + f.px(6), y + h - words, w - f.px(12), words];
            f.say(canvas, f.text, &spec.text, place, Align::Center, c.text);
        }
        Kind::Preset(which) => {
            let paper = if on || lit { c.raised } else { c.plate };
            fill(canvas, area, paper);
            let pad = f.px(14);
            let wide = w - 2 * pad;
            let title = f.height(f.strong, &spec.text, wide);
            let note = f.height(f.small, &spec.note, wide);
            let top = h - f.px(12) - title - note;
            let moment = [
                None,
                Some(("sleeping-soundly", 1.5)),
                Some(("in-constant-loop", 2.0)),
                Some(("pixel-confetti-stomp", 1.6)),
            ][which.min(3)];
            let room = top - f.px(12);
            let picture = [3.0, 2.0, 1.0]
                .into_iter()
                .filter_map(|cell| Picture::moment(moment, paper, cell * f.scale))
                .find(|p| p.height <= room && p.width <= wide + pad);
            if let Some(picture) = picture {
                let down = f.px(8) + (room - picture.height).max(0) / 2;
                show(canvas, &picture, x + (w - picture.width) / 2, y + down);
            }
            f.tell(
                canvas,
                f.strong,
                &spec.text,
                [x + pad, y + top, wide],
                c.text,
            );
            let top = y + top + title;
            f.tell(canvas, f.small, &spec.note, [x + pad, top, wide], c.quiet);
        }
        Kind::Swatch(color) => {
            fill(canvas, area, c.plate);
            fill(canvas, inset(area, f.px(4)), color);
            if on || lit {
                outline(canvas, area, two, if on { c.text } else { c.quiet });
            }
        }
        Kind::Invite => {
            fill(canvas, area, if lit { c.plate } else { c.page });
            outline(canvas, area, one, c.line);
            let (long, thick) = (f.px(16), two);
            let (mx, my) = (x + w / 2, y + h / 2 - f.px(12));
            let ink = if spec.enabled { c.quiet } else { c.gray };
            fill(canvas, [mx - long / 2, my - thick / 2, long, thick], ink);
            fill(canvas, [mx - thick / 2, my - long / 2, thick, long], ink);
            let place = [x, my + f.px(14), w, f.px(24)];
            f.say(canvas, f.text, &spec.text, place, Align::Center, ink);
        }
        Kind::Button(look) => {
            let below = ground(page, spec);
            let (paper, ink) = match look {
                _ if !spec.enabled => (below, c.gray),
                Look::Primary => (c.accent, c.on_accent),
                Look::Plain if lit => (c.off, c.text),
                Look::Plain => (c.raised, c.text),
                Look::Outline if lit => (c.raised, c.text),
                Look::Outline => (below, c.text),
            };
            fill(canvas, area, paper);
            if look == Look::Outline || !spec.enabled {
                outline(canvas, area, one, c.line);
            }
            if look == Look::Primary && lit {
                outline(canvas, area, one, c.text);
            }
            let face = if look == Look::Primary {
                f.strong
            } else {
                f.text
            };
            f.say(canvas, face, &spec.text, area, Align::Center, ink);
        }
        Kind::Slider => {
            let thumb = f.px(THUMB);
            let line = [x + thumb / 2, y + h / 2 - f.px(2), w - thumb, f.px(4)];
            fill(canvas, line, c.off);
            // `text` is the name of the slider; the step stands in `note`.
            let step = spec.note.parse().unwrap_or(0);
            let left = x + (w - thumb) * step / SCALE_STEPS;
            fill(canvas, [left, y, thumb, h], c.accent);
            if stand.focus {
                outline(canvas, [left, y, thumb, h], two, c.text);
            }
        }
        Kind::Edit | Kind::Gallery => {}
    }
    if on && matches!(spec.kind, Kind::Card(_) | Kind::Preset(_)) {
        outline(canvas, area, two, c.accent);
    }
    if stand.focus && !matches!(spec.kind, Kind::Slider | Kind::Edit | Kind::Gallery) {
        // Inside the accent line, so that both can be told apart.
        let ring = if on && spec.kind != Kind::Toggle {
            inset(area, two)
        } else {
            area
        };
        let ink = if on && spec.kind == Kind::Segment {
            c.on_accent
        } else {
            c.text
        };
        outline(canvas, ring, two, ink);
    }
}
