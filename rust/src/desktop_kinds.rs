//! What kind of thing the desktop icons are, from Explorer's own desktop view.
//!
//! Kinds, positions and the number of things in the recycle bin only: no names,
//! paths, targets or contents are read. Every failure means "unknown". Runs on
//! its own detached worker, because Explorer and the bin can be slow to answer.

use crate::{IconFacts, Vec2, WindowInfo};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{Interface, PCWSTR, VARIANT};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IServiceProvider, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::SystemServices::{SFGAO_FOLDER, SFGAO_LINK, SFGAO_STREAM};
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, PERCEIVED_TYPE_APPLICATION};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::Win32::UI::Shell::{
    FOLDERID_RecycleBinFolder, IFolderView, IFolderView2, ILIsEqual, IShellBrowser, IShellFolder2,
    IShellWindows, SHGetDesktopFolder, SHGetKnownFolderIDList, SHQueryRecycleBinW,
    SID_STopLevelBrowser, ShellWindows, SHQUERYRBINFO, SVGIO_ALLVIEW, SWC_DESKTOP,
    SWFO_NEEDDISPATCH,
};

const SPOT_PERIOD: Duration = Duration::from_secs(2);
const SPOT_TTL: Duration = Duration::from_secs(6);
const BIN_PERIOD: Duration = Duration::from_secs(5);
const BIN_TTL: Duration = Duration::from_secs(12);
/// The view lists items in its own order, so look at more than the perch cap.
const MAX_ITEMS: i32 = 512;
/// `System.PerceivedType`: a number for the sort of thing, not its name.
const PERCEIVED_TYPE: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0x28636aa6_953d_11d2_b5d6_00c04fd918d0),
    pid: 9,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Bin,
    Folder,
    Program,
}

/// One item of the desktop view: its kind and a screen point inside its icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    pub kind: Kind,
    pub at: Vec2,
}

#[derive(Default)]
pub(crate) struct Seen {
    spots: Vec<Spot>,
    /// The size of the pictures as the view tells it, and on this screen.
    sizes: [f64; 2],
    spots_at: Option<Instant>,
    bin_items: Option<(u64, Instant)>,
}

impl Seen {
    pub(crate) fn picture(&self, icons: &[WindowInfo]) -> Option<f64> {
        picture(icons, self.sizes)
    }

    pub(crate) fn read(&self, now: Instant) -> (Vec<Spot>, Option<u64>) {
        let fresh = |at: Instant, ttl| now.saturating_duration_since(at) <= ttl;
        let spots = if self.spots_at.is_some_and(|at| fresh(at, SPOT_TTL)) {
            self.spots.clone()
        } else {
            Vec::new()
        };
        let items = self
            .bin_items
            .filter(|&(_, at)| fresh(at, BIN_TTL))
            .map(|(items, _)| items);
        (spots, items)
    }
}

/// How large the pictures are: the view may or may not count in pixels of this
/// screen, and only one of the two suits the cells.
fn picture(icons: &[WindowInfo], sizes: [f64; 2]) -> Option<f64> {
    let cell = icons.iter().find(|w| w.is_desktop_icon)?.rect.w;
    // About as much of a cell as at the usual size of icons.
    let usual = 0.64 * cell;
    sizes
        .into_iter()
        .filter(|size| (0.3 * cell..=cell).contains(size))
        .min_by(|a, b| (a - usual).abs().total_cmp(&(b - usual).abs()))
}

/// Give the ids of `icons` their kinds. A spot that no icon contains is dropped,
/// so every id in the answer is in the list it was matched against.
pub(crate) fn facts(icons: &[WindowInfo], spots: &[Spot], bin_items: Option<u64>) -> IconFacts {
    let mut facts = IconFacts::default();
    let mut taken = Vec::new();
    for spot in spots {
        let from_centre = |w: &WindowInfo| {
            let dx = w.rect.x + w.rect.w / 2.0 - spot.at.x;
            let dy = w.rect.y + w.rect.h / 2.0 - spot.at.y;
            dx * dx + dy * dy
        };
        let Some(id) = icons
            .iter()
            .filter(|w| w.is_desktop_icon && w.rect.contains(spot.at))
            .min_by(|a, b| from_centre(a).total_cmp(&from_centre(b)))
            .map(|w| w.id)
        else {
            continue;
        };
        if taken.contains(&id) {
            continue;
        }
        taken.push(id);
        match spot.kind {
            Kind::Bin => facts.bin = Some(id),
            Kind::Folder => facts.folders.push(id),
            Kind::Program => facts.programs.push(id),
        }
    }
    if facts.bin.is_some() {
        facts.bin_items = bin_items;
    }
    facts
}

/// What a shell item is, from its attribute bits. A link counts as a program:
/// telling what it points at would need its target. A zip file is a "folder"
/// with a stream behind it, and no folder here.
fn kind_of(is_bin: bool, attributes: u32, application: impl FnOnce() -> bool) -> Option<Kind> {
    if is_bin {
        Some(Kind::Bin)
    } else if attributes & SFGAO_LINK.0 != 0 {
        Some(Kind::Program)
    } else if attributes & SFGAO_FOLDER.0 != 0 {
        (attributes & SFGAO_STREAM.0 == 0).then_some(Kind::Folder)
    } else {
        application().then_some(Kind::Program)
    }
}

pub(crate) fn spawn(enabled: Arc<AtomicBool>, stopped: Arc<AtomicBool>, seen: Arc<Mutex<Seen>>) {
    // Detached: a failure to start leaves the kinds unknown.
    let _ = thread::Builder::new()
        .name("claude-desktop-kinds".into())
        .spawn(move || worker_loop(&enabled, &stopped, &seen));
}

fn worker_loop(enabled: &AtomicBool, stopped: &AtomicBool, seen: &Mutex<Seen>) {
    if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
        return;
    }
    let lock = || seen.lock().unwrap_or_else(|e| e.into_inner());
    let mut bin_asked: Option<Instant> = None;
    let mut next = Instant::now();
    while !stopped.load(Ordering::Acquire) {
        if !enabled.load(Ordering::Acquire) {
            *lock() = Seen::default();
            next = Instant::now();
        } else if Instant::now() >= next {
            let (spots, sizes) = unsafe { collect_spots() }.unwrap_or_default();
            let has_bin = spots.iter().any(|s| s.kind == Kind::Bin);
            {
                let mut seen = lock();
                seen.spots = spots;
                seen.sizes = sizes;
                seen.spots_at = Some(Instant::now());
            }
            if has_bin && bin_asked.is_none_or(|at| at.elapsed() >= BIN_PERIOD) {
                bin_asked = Some(Instant::now());
                let items = unsafe { bin_items() };
                lock().bin_items = items.map(|items| (items, Instant::now()));
            }
            next = Instant::now() + SPOT_PERIOD;
        }
        thread::sleep(Duration::from_millis(250));
    }
    unsafe { CoUninitialize() };
}

unsafe fn bin_items() -> Option<u64> {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        i64Size: 0,
        i64NumItems: 0,
    };
    SHQueryRecycleBinW(PCWSTR::null(), &mut info).ok()?;
    let items = info.i64NumItems;
    u64::try_from(items).ok()
}

/// A PIDL that the shell allocated for us.
struct Pidl(*mut ITEMIDLIST);

impl Drop for Pidl {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0 as *const std::ffi::c_void)) }
    }
}

unsafe fn desktop_view() -> windows::core::Result<IFolderView> {
    let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
    let desktop = VARIANT::from(0i32); // CSIDL_DESKTOP
    let empty = VARIANT::default();
    let mut hwnd = 0i32;
    let dispatch =
        shell.FindWindowSW(&desktop, &empty, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
    let browser: IShellBrowser = dispatch
        .cast::<IServiceProvider>()?
        .QueryService(&SID_STopLevelBrowser)?;
    browser.QueryActiveShellView()?.cast()
}

unsafe fn collect_spots() -> Option<(Vec<Spot>, [f64; 2])> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;

    let list_view = crate::desktop::find_list_view()?;
    let view = desktop_view().ok()?;
    // Items of the desktop view are children of the desktop folder, so our own
    // copy of that folder can answer for them.
    let folder: IShellFolder2 = SHGetDesktopFolder().ok()?.cast().ok()?;
    let bin = SHGetKnownFolderIDList(&FOLDERID_RecycleBinFolder, 0, None)
        .ok()
        .map(Pidl);
    // Aim at the middle of the picture: the reported position is its corner.
    let mut size = 0i32;
    if let Ok(view) = view.cast::<IFolderView2>() {
        let mut mode = Default::default();
        let _ = view.GetViewModeAndIconSize(&mut mode, &mut size);
    }
    let inside = if (16..=256).contains(&size) {
        size / 2
    } else {
        16
    };

    let count = view.ItemCount(SVGIO_ALLVIEW).ok()?.min(MAX_ITEMS);
    let mut spots = Vec::new();
    for index in 0..count {
        let Ok(item) = view.Item(index) else {
            continue;
        };
        if item.is_null() {
            continue;
        }
        let item = Pidl(item);
        let child = item.0 as *const ITEMIDLIST;
        let is_bin = bin
            .as_ref()
            .is_some_and(|bin| ILIsEqual(bin.0, child).as_bool());
        let mut attributes = SFGAO_FOLDER.0 | SFGAO_LINK.0 | SFGAO_STREAM.0;
        if folder.GetAttributesOf(&[child], &mut attributes).is_err() {
            continue;
        }
        let application = || {
            folder
                .GetDetailsEx(child, &PERCEIVED_TYPE)
                .ok()
                .and_then(|value| i32::try_from(&value).ok())
                == Some(PERCEIVED_TYPE_APPLICATION.0)
        };
        let Some(kind) = kind_of(is_bin, attributes, application) else {
            continue;
        };
        let Ok(position) = view.GetItemPosition(child) else {
            continue;
        };
        let mut point = POINT {
            x: position.x.saturating_add(inside),
            y: position.y.saturating_add(inside),
        };
        if ClientToScreen(list_view, &mut point) == 0 {
            continue;
        }
        spots.push(Spot {
            kind,
            at: Vec2 {
                x: point.x as f64,
                y: point.y as f64,
            },
        });
    }
    let size = f64::from(size.max(0));
    let zoom = f64::from(GetDpiForWindow(list_view).max(96)) / 96.0;
    Some((spots, [size, size * zoom]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rect;

    fn icon(id: usize, x: f64) -> WindowInfo {
        WindowInfo {
            id,
            rect: Rect::new(x, 0.0, 75.0, 80.0),
            title: String::new(),
            active: false,
            fullscreen: false,
            is_file_manager: false,
            is_desktop_icon: true,
        }
    }

    fn spot(kind: Kind, x: f64) -> Spot {
        Spot {
            kind,
            at: Vec2 { x, y: 30.0 },
        }
    }

    #[test]
    fn spots_give_their_kind_to_the_icon_under_them() {
        let icons = [icon(1, 0.0), icon(2, 100.0), icon(3, 200.0)];
        let spots = [
            spot(Kind::Program, 237.0),
            spot(Kind::Bin, 37.0),
            spot(Kind::Folder, 137.0),
        ];
        assert_eq!(
            facts(&icons, &spots, Some(4)),
            IconFacts {
                bin: Some(1),
                bin_items: Some(4),
                folders: vec![2],
                programs: vec![3],
                picture: None,
            }
        );
    }

    #[test]
    fn spots_without_an_icon_are_dropped_and_ids_are_not_given_twice() {
        let icons = [icon(2, 100.0)];
        let spots = [
            spot(Kind::Bin, 37.0),
            spot(Kind::Folder, 137.0),
            spot(Kind::Program, 140.0),
        ];
        let got = facts(&icons, &spots, Some(4));
        assert_eq!((got.bin, got.bin_items), (None, None));
        assert_eq!(got.folders, [2]);
        assert!(got.programs.is_empty());
    }

    #[test]
    fn pictures_are_as_large_as_fits_into_the_cells() {
        let cell = |w: f64| {
            let mut icon = icon(1, 0.0);
            icon.rect.w = w;
            [icon]
        };
        // 100 %, 150 % told in points, and 150 % told in pixels.
        assert_eq!(picture(&cell(75.0), [48.0, 48.0]), Some(48.0));
        assert_eq!(picture(&cell(112.0), [48.0, 72.0]), Some(72.0));
        assert_eq!(picture(&cell(112.0), [72.0, 108.0]), Some(72.0));
        // 200 %, both ways.
        assert_eq!(picture(&cell(150.0), [48.0, 96.0]), Some(96.0));
        assert_eq!(picture(&cell(150.0), [96.0, 192.0]), Some(96.0));
        assert_eq!(picture(&cell(75.0), [0.0, 0.0]), None);
        assert_eq!(picture(&[], [48.0, 48.0]), None);
    }

    #[test]
    fn old_answers_are_unknown() {
        let now = Instant::now();
        let mut seen = Seen {
            spots: vec![spot(Kind::Bin, 0.0)],
            sizes: [48.0; 2],
            spots_at: Some(now),
            bin_items: Some((3, now)),
        };
        assert_eq!(seen.read(now).0.len(), 1);
        assert_eq!(seen.read(now).1, Some(3));
        let later = now + BIN_TTL + Duration::from_millis(1);
        assert_eq!(seen.read(later), (Vec::new(), None));
        seen.spots_at = None;
        assert!(seen.read(now).0.is_empty());
    }

    #[test]
    fn attributes_tell_folders_links_and_zip_files_apart() {
        let folder = SFGAO_FOLDER.0;
        let zip = folder | SFGAO_STREAM.0;
        assert_eq!(kind_of(true, folder, || false), Some(Kind::Bin));
        assert_eq!(kind_of(false, folder, || false), Some(Kind::Folder));
        assert_eq!(kind_of(false, zip, || false), None);
        assert_eq!(kind_of(false, SFGAO_LINK.0, || false), Some(Kind::Program));
        assert_eq!(kind_of(false, SFGAO_STREAM.0, || true), Some(Kind::Program));
        assert_eq!(kind_of(false, SFGAO_STREAM.0, || false), None);
    }
}
