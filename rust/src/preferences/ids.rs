//! The numbers of the controls, the same on every system.

pub(super) const ID_SCALE: i32 = 102;
pub(super) const ID_RESET_SCALE: i32 = 106;
pub(super) const ID_HIDE_FULLSCREEN: i32 = 107;
pub(super) const ID_AUTOSTART: i32 = 108;
pub(super) const ID_REACTIONS: i32 = 112;
pub(super) const ID_DESKTOP: i32 = 115;
pub(super) const ID_AUTO_UPDATES: i32 = 117;
pub(super) const ID_AUTO_INSTALL: i32 = 118;
pub(super) const ID_UI_PERCHES: i32 = 119;
pub(super) const ID_DISTINCT_COLORS: i32 = 122;
pub(super) const ID_AVOID_TYPING: i32 = 124;
pub(super) const ID_MIN_GAP: i32 = 125;
pub(super) const ID_MAX_GAP: i32 = 126;
pub(super) const ID_WINTER_HATS: i32 = 127;
pub(super) const ID_GALLERY: i32 = 130;
pub(super) const ID_RANDOM: i32 = 131;
pub(super) const ID_SEARCH: i32 = 132;
// A button with this offset runs the menu command of the same number.
pub(super) const ID_QUICK_BASE: i32 = 140;
pub(super) const ID_ADD_PET: i32 = 2020;
pub(super) const ID_REMOVE_PET: i32 = 2021;
pub(super) const ID_RETURN_ALL: i32 = 2022;
pub(super) const ID_RETURN_PET: i32 = 2023;
pub(super) const ID_NAME_EDIT: i32 = 2024;
pub(super) const ID_SET_NAME: i32 = 2025;
pub(super) const ID_SAVE_SET: i32 = 2026;
pub(super) const ID_CANCEL_SET: i32 = 2027;
pub(super) const ID_NEW_SET: i32 = 2028;
pub(super) const ID_DELETE_SET: i32 = 2029;
pub(super) const ID_KEEP_SET: i32 = 2030;
pub(super) const ID_OWN_COLOR: i32 = 2031;
// Rows of controls: the first number, then one by one.
pub(super) const ID_CARD: i32 = 2100;
pub(super) const ID_SWATCH: i32 = 2110;
pub(super) const ID_LOAD_SET: i32 = 2120;
pub(super) const ID_ASK_DELETE: i32 = 2130;
pub(super) const ID_WHO: i32 = 2140;
pub(super) const ID_PRESET: i32 = 2150;
pub(super) const ID_SPACING: i32 = 2160;
pub(super) const ID_LANGUAGE: i32 = 2170;
pub(super) const ID_SMOOTHNESS: i32 = 2180;
pub(super) const ID_FPS: i32 = 2190;
/// Ten numbers for each habit.
pub(super) const ID_HABIT: i32 = 2200;
pub(super) const ID_NAV_BASE: i32 = 3000;
pub(super) const ID_REST: i32 = 3100;
/// Words that are only read.
pub(super) const ID_LABELS: i32 = 4000;

pub(super) fn quick_id(command: u16) -> i32 {
    ID_QUICK_BASE + i32::from(command)
}
