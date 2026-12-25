//! From the keys of a keyboard to letters. The X server tells what stands on
//! every key, for each layout that the user has switched on.
use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt as _;

/// Names of keys that are no letters, as X calls them.
pub mod named {
    pub const BACKSPACE: u32 = 0xff08;
    pub const TAB: u32 = 0xff09;
    pub const BACK_TAB: u32 = 0xfe20;
    pub const ENTER: u32 = 0xff0d;
    pub const ESCAPE: u32 = 0xff1b;
    pub const HOME: u32 = 0xff50;
    pub const LEFT: u32 = 0xff51;
    pub const UP: u32 = 0xff52;
    pub const RIGHT: u32 = 0xff53;
    pub const DOWN: u32 = 0xff54;
    pub const PAGE_UP: u32 = 0xff55;
    pub const PAGE_DOWN: u32 = 0xff56;
    pub const END: u32 = 0xff57;
    pub const KEYPAD_ENTER: u32 = 0xff8d;
    pub const DELETE: u32 = 0xffff;
}

const SHIFT: u16 = 1;
const CAPS: u16 = 1 << 1;
const CONTROL: u16 = 1 << 2;
const ALT: u16 = 1 << 3;
const NUM: u16 = 1 << 4;

#[derive(Default)]
pub struct Keyboard {
    first: u8,
    /// How many names every key has: two for a layout, one of them with Shift.
    wide: usize,
    names: Vec<u32>,
}

/// A key as it was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub name: u32,
    /// The Latin letter on it, whichever layout is in use: for Ctrl+F.
    pub latin: u32,
    pub letter: Option<char>,
    pub shift: bool,
    pub control: bool,
}

impl Keyboard {
    pub fn read(conn: &impl Connection) -> Option<Self> {
        let setup = conn.setup();
        let (first, last) = (setup.min_keycode, setup.max_keycode);
        let reply = conn
            .get_keyboard_mapping(first, last - first + 1)
            .ok()?
            .reply()
            .ok()?;
        Some(Self {
            first,
            wide: reply.keysyms_per_keycode.into(),
            names: reply.keysyms,
        })
    }

    pub fn key(&self, code: u8, state: u16) -> Key {
        let start = usize::from(code.saturating_sub(self.first)) * self.wide;
        let names = self.names.get(start..start + self.wide).unwrap_or(&[]);
        let at = |n: usize| names.get(n).copied().unwrap_or(0);
        // The layout in use stands in these two bits. The usual list has room
        // for two of them.
        let layout = usize::from(state >> 13 & 3).min(1) * 2;
        let layout = if at(layout) == 0 { 0 } else { layout };
        let (plain, shifted) = (at(layout), at(layout + 1));
        let shift = state & SHIFT != 0;
        let keypad = (0xff80..=0xffb9).contains(&shifted);
        let name = if (if keypad { state & NUM != 0 } else { shift }) && shifted != 0 {
            shifted
        } else {
            plain
        };
        let control = state & CONTROL != 0;
        let letter = letter(name)
            .filter(|_| !control && state & ALT == 0)
            .map(|c| cased(c, shift && shifted == 0, state & CAPS != 0));
        Key {
            name,
            latin: [at(0), at(2)]
                .into_iter()
                .find(|name| (0x61..=0x7a).contains(name))
                .unwrap_or(0),
            letter,
            shift,
            control,
        }
    }
}

/// Some keys only name the small letter; and Caps Lock turns both around.
fn cased(c: char, up: bool, caps: bool) -> char {
    let one = |mut all: std::char::ToUppercase| all.next().unwrap_or(c);
    if c.is_lowercase() && up != caps {
        one(c.to_uppercase())
    } else if c.is_uppercase() && caps {
        c.to_lowercase().next().unwrap_or(c)
    } else {
        c
    }
}

/// The letter that a name of X stands for.
fn letter(name: u32) -> Option<char> {
    /// 0x6c0 to 0x6df, in the order of an old Russian code page.
    const CYRILLIC: &str = "юабцдефгхийклмнопярстужвьызшэщчъ";
    const OTHERS: [(u32, char); 12] = [
        (0x6a3, 'ё'),
        (0x6a4, 'є'),
        (0x6a6, 'і'),
        (0x6a7, 'ї'),
        (0x6ad, 'ґ'),
        (0x6ae, 'ў'),
        (0x6b3, 'Ё'),
        (0x6b4, 'Є'),
        (0x6b6, 'І'),
        (0x6b7, 'Ї'),
        (0x6bd, 'Ґ'),
        (0x6be, 'Ў'),
    ];
    match name {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(name),
        0x6b0 => Some('№'),
        0x6c0..=0x6ff => {
            let small = CYRILLIC.chars().nth((name & 0x1f) as usize)?;
            if name < 0x6e0 {
                Some(small)
            } else {
                small.to_uppercase().next()
            }
        }
        0xffaa..=0xffb9 => char::from_u32(name - 0xff80),
        // All other letters carry their number in Unicode.
        0x0100_0100..=0x0110_ffff => char::from_u32(name - 0x0100_0000),
        _ => OTHERS.iter().find(|(n, _)| *n == name).map(|&(_, c)| c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key with "a A ф Ф", one with "7 Home" of the keypad, Enter.
    fn keyboard() -> Keyboard {
        Keyboard {
            first: 8,
            wide: 4,
            names: vec![
                0x61,
                0x41,
                0x6c6,
                0x6e6,
                named::HOME,
                0xffb7,
                0,
                0,
                named::ENTER,
                0,
                0,
                0,
                0x0100_04d9,
                0,
                0,
                0,
            ],
        }
    }

    #[test]
    fn letters_follow_layout_shift_and_caps() {
        const RUSSIAN: u16 = 1 << 13;
        let typed = |code, state| keyboard().key(code, state).letter;
        for (state, letter) in [
            (0, 'a'),
            (SHIFT, 'A'),
            (CAPS, 'A'),
            (CAPS | SHIFT, 'a'),
            (RUSSIAN, 'ф'),
            (RUSSIAN | SHIFT, 'Ф'),
            (RUSSIAN | CAPS, 'Ф'),
        ] {
            assert_eq!(typed(8, state), Some(letter), "{state:#b}");
        }
        assert_eq!(typed(8, CONTROL), None);
        assert_eq!(keyboard().key(8, RUSSIAN | CONTROL).latin, 0x61);
        // Russian may also be the first of the two.
        let mut turned = keyboard();
        turned.names[..4].rotate_left(2);
        assert_eq!(turned.key(8, CONTROL).latin, 0x61);
        assert_eq!(typed(9, NUM), Some('7'));
        assert_eq!(keyboard().key(9, 0).name, named::HOME);
        assert_eq!(keyboard().key(10, RUSSIAN).name, named::ENTER);
        assert_eq!(typed(11, 0), Some('ә'));
        assert_eq!(typed(11, SHIFT), Some('Ә'));
        assert_eq!(typed(200, 0), None);
    }

    #[test]
    fn the_whole_russian_alphabet_is_there() {
        let all: Vec<_> = (0x6a0..=0x6ff).filter_map(letter).collect();
        for c in ('а'..='я').chain('А'..='Я').chain("ёЁ".chars()) {
            assert!(all.contains(&c), "{c}");
        }
    }
}
