//! The parts of the program that differ on Linux, with the names and the
//! functions of the Windows modules they stand in for: see `lib.rs`. The loop
//! in `main.rs` is the same for both.
pub mod desktop;
pub mod install;
pub mod media;
pub mod platform;
mod popup;
pub mod preferences;
pub mod tray;
mod tray_icon;
pub mod ui_perches;
pub mod update_apply;
pub mod update_cleanup;
mod x11;
