pub mod activities;
pub mod activity_dialogue;
#[cfg(windows)]
pub(crate) mod animation_gallery;
pub mod behavior;
pub mod company;
pub mod contacts;
#[cfg(windows)]
pub mod desktop;
#[cfg(windows)]
mod desktop_kinds;
pub mod dialogue;
pub mod displays;
pub mod engine;
pub(crate) mod exploration;
pub(crate) mod exploration_climb;
pub(crate) mod exploration_descent;
#[cfg(windows)]
mod gdi;
pub mod holidays;
pub mod language;
pub(crate) mod leapfrog;
mod letters;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{
    desktop, install, media, platform, preferences, tray, ui_perches, update_apply, update_cleanup,
};
#[cfg(windows)]
pub mod media;
pub mod menu;
#[cfg(windows)]
mod native_menu;
pub mod palette;
#[cfg(any(windows, target_os = "linux"))]
mod picture;
#[cfg(windows)]
pub mod platform;
#[cfg(windows)]
pub mod preferences;
pub mod presence;
pub mod render;
pub(crate) mod rig;
pub mod settings;
pub mod social;
mod stage;
#[cfg(windows)]
pub mod system_libraries;
pub mod timing;
#[cfg(windows)]
pub mod tray;
pub mod typing;
#[cfg(any(windows, target_os = "linux"))]
pub mod update;
#[cfg(windows)]
pub mod update_apply;
#[cfg(windows)]
pub mod update_cleanup;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}
impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(self) -> f64 {
        self.y + self.h
    }
    pub fn contains(self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.right() && p.y >= self.y && p.y < self.bottom()
    }
    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.w.is_finite()
            && self.h.is_finite()
            && self.w > 0.0
            && self.h > 0.0
            && self.right().is_finite()
            && self.bottom().is_finite()
    }
}

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub id: usize,
    pub rect: Rect,
    pub title: String,
    pub active: bool,
    pub fullscreen: bool,
    /// True only for a native file-manager window identified by its class.
    pub is_file_manager: bool,
    /// Desktop shortcut/icon geometry supplied by the platform snapshot.
    pub is_desktop_icon: bool,
}

/// What kind of thing some desktop icons are, by `WindowInfo::id`. Kinds and a
/// number only: nobody reads names, paths or contents.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IconFacts {
    /// The recycle bin, if it lies on the desktop.
    pub bin: Option<usize>,
    /// How many things are in it. None: nobody knows.
    pub bin_items: Option<u64>,
    pub folders: Vec<usize>,
    /// Programs and shortcuts to them.
    pub programs: Vec<usize>,
    /// How large the pictures are, in desktop pixels. None: nobody knows.
    pub picture: Option<f64>,
    /// What there is to see of the bin and the folders. The rectangles of these
    /// begin at the edge to stand on, not at the top of the cell.
    pub outlines: Vec<IconOutline>,
}

/// The visible thing in the picture of an icon, in desktop pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconOutline {
    pub id: usize,
    pub wide: f64,
    /// From the edge to stand on down to its lower end.
    pub tall: f64,
}

/// What the computer itself is doing. Facts only: no titles, no names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Computer {
    /// Music plays, in a music app.
    pub music: bool,
    /// Anything plays, a video in a browser too.
    pub playing: bool,
    /// None: it has no battery, or nobody knows.
    pub battery: Option<Battery>,
    /// The full hour, 1 to 12, in the first seconds of it.
    pub hour: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    /// The charger is in.
    pub charging: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiSurface {
    pub owner: usize,
    pub id: u64,
    pub rect: Rect,
}

#[derive(Clone, Debug)]
pub struct World {
    /// Visible foreign windows, bottom to top in stacking order.
    pub windows: Vec<WindowInfo>,
    /// Monotonic time of native window enumeration, not a physics/render tick.
    pub windows_sampled_at: Option<std::time::Instant>,
    pub ui_surfaces: Vec<UiSurface>,
    pub work_areas: Vec<Rect>,
    pub cursor: Vec2,
    pub idle_seconds: f64,
    /// Populated only by a media provider, never inferred as actual playback from a title.
    pub video_window: Option<usize>,
    /// Where the user types right now, if the pets should keep clear of it.
    pub typing: Option<Rect>,
    pub icons: IconFacts,
    pub computer: Computer,
}
impl Default for World {
    fn default() -> Self {
        Self {
            windows: vec![],
            windows_sampled_at: None,
            ui_surfaces: vec![],
            work_areas: vec![Rect::new(0.0, 0.0, 1920.0, 1040.0)],
            cursor: Vec2::default(),
            idle_seconds: 0.0,
            video_window: None,
            typing: None,
            icons: IconFacts::default(),
            computer: Computer::default(),
        }
    }
}
impl World {
    pub fn area_at(&self, p: Vec2) -> Rect {
        self.work_areas
            .iter()
            .copied()
            .filter(|a| a.is_valid())
            .find(|a| a.contains(p))
            .or_else(|| {
                self.work_areas
                    .iter()
                    .copied()
                    .filter(|a| a.is_valid())
                    .min_by(|a, b| {
                        let distance = |r: Rect| {
                            let dx = p.x - p.x.clamp(r.x, r.right());
                            let dy = p.y - p.y.clamp(r.y, r.bottom());
                            dx * dx + dy * dy
                        };
                        distance(*a).total_cmp(&distance(*b))
                    })
            })
            .unwrap_or(Rect::new(0.0, 0.0, 1920.0, 1040.0))
    }
    pub fn fullscreen_active(&self) -> bool {
        self.windows.iter().any(|w| w.active && w.fullscreen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_monitor_ignores_invalid_geometry() {
        let w = World {
            work_areas: vec![
                Rect::new(0.0, 0.0, -10.0, 10.0),
                Rect::new(f64::NAN, 0.0, 10.0, 10.0),
                Rect::new(-1920.0, 0.0, 1920.0, 1040.0),
            ],
            ..World::default()
        };
        assert_eq!(w.area_at(Vec2::new(-100.0, 200.0)).x, -1920.0);
        assert_eq!(w.area_at(Vec2::new(100.0, 200.0)).x, -1920.0);
    }
}

#[cfg(windows)]
pub mod ui_perches;
#[cfg(windows)]
mod visual_styles;
