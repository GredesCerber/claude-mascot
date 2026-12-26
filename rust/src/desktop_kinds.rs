//! What kind of thing the desktop icons are, from Explorer's own desktop view.
//!
//! Kinds, positions, the outlines of the bin and the folders and the number of
//! things in the recycle bin only: no names, paths, targets or contents are read. Every failure means "unknown". Runs on
//! its own detached worker, because Explorer and the bin can be slow to answer.

use crate::{IconFacts, IconOutline, Rect, Vec2, WindowInfo};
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
    IShellItemImageFactory, IShellWindows, SHCreateItemFromIDList, SHGetDesktopFolder,
    SHGetKnownFolderIDList, SHQueryRecycleBinW, SID_STopLevelBrowser, ShellWindows, SHQUERYRBINFO,
    SIIGBF_ICONONLY, SIIGBF_INCACHEONLY, SVGIO_ALLVIEW, SWC_DESKTOP, SWFO_NEEDDISPATCH,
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
    /// The upper left corner of its picture, and what there is to see in it.
    pub corner: Vec2,
    pub outline: Option<Outline>,
}

/// The visible thing in a picture, in parts of the size of that: where its edge
/// to stand on is, its lower end and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline {
    pub edge: f64,
    pub bottom: f64,
    pub wide: f64,
}

/// From the opacity of the pixels, row by row. The edge is the first row about
/// as wide as the widest one: the rim of a bin below the paper that sticks out,
/// the front of a folder below its tab. None if that looks like neither.
fn outline(side: usize, alpha: impl Fn(usize, usize) -> u8) -> Option<Outline> {
    let row = |y: usize| {
        let mut seen = (0..side).filter(|&x| alpha(x, y) >= 128);
        let first = seen.next()?;
        Some(seen.next_back().unwrap_or(first) - first + 1)
    };
    let rows: Vec<_> = (0..side).map(|y| row(y).unwrap_or(0)).collect();
    let widest = *rows.iter().max()?;
    let edge = rows
        .iter()
        .position(|&w| w > 0 && w as f64 >= 0.94 * widest as f64)?;
    let bottom = rows.iter().rposition(|&w| w > 0)? + 1;
    let part = |n: usize| n as f64 / side as f64;
    let found = Outline {
        edge: part(edge),
        bottom: part(bottom),
        wide: part(widest),
    };
    let fits = found.wide >= 0.35 && found.edge <= 0.5 && found.bottom - found.edge >= 0.25;
    fits.then_some(found)
}

#[derive(Default)]
pub(crate) struct Seen {
    spots: Vec<Spot>,
    /// The size of the pictures as the view tells it, and on this screen.
    sizes: [f64; 2],
    spots_at: Option<Instant>,
    bin_items: Option<(u64, Instant)>,
    /// The outlines found last, each with the cell it was found for.
    edges: Vec<(Rect, f64, IconOutline)>,
}

impl Seen {
    /// Lets the rectangles of the bin and the folders begin at their visible
    /// edge. What has been found stays until the icon moves or goes, so nobody
    /// on it is shaken when Explorer does not answer for a while.
    pub(crate) fn settle(&mut self, icons: &mut [WindowInfo]) -> Vec<IconOutline> {
        if let Some(picture) = self.picture(icons) {
            for (id, edge, outline) in edges(icons, &self.spots, picture) {
                let Some(w) = icons.iter().find(|w| w.id == id) else {
                    continue;
                };
                self.edges.retain(|known| known.2.id != id);
                self.edges.push((w.rect, edge, outline));
            }
        }
        // After a sort something else can lie in the old cell of the bin before
        // the view has told its kinds again: that gives the edge back.
        if !self.spots.is_empty() {
            let with_edge: Vec<_> = self
                .spots
                .iter()
                .filter(|spot| spot.kind != Kind::Program)
                .filter_map(|spot| icon_at(icons, spot.at).map(|w| w.id))
                .collect();
            self.edges.retain(|known| with_edge.contains(&known.2.id));
        }
        self.edges.retain(|(cell, _, outline)| {
            icons.iter().any(|w| w.id == outline.id && w.rect == *cell)
        });
        for (cell, edge, outline) in &self.edges {
            if let Some(w) = icons.iter_mut().find(|w| w.id == outline.id) {
                w.rect.y = *edge;
                w.rect.h = cell.bottom() - edge;
            }
        }
        self.edges.iter().map(|known| known.2).collect()
    }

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

/// Where the visible edges of the icons with an outline are on the screen.
fn edges(icons: &[WindowInfo], spots: &[Spot], picture: f64) -> Vec<(usize, f64, IconOutline)> {
    let mut found = Vec::new();
    for spot in spots {
        let (Some(outline), Some(w)) = (spot.outline, icon_at(icons, spot.at)) else {
            continue;
        };
        // The picture begins a pixel (at 100 %) below the top of the cell. The
        // place that the view tells is a little off and only shows whether the
        // cell is whole and not cut off by the edge of the screen.
        let top = w.rect.y + picture / 48.0;
        let whole = (top - spot.corner.y).abs() <= 0.15 * picture;
        let edge = (top + outline.edge * picture).round();
        if whole
            && edge < w.rect.bottom() - 10.0
            && !found.iter().any(|f: &(usize, _, _)| f.0 == w.id)
        {
            let outline = IconOutline {
                id: w.id,
                wide: outline.wide * picture,
                tall: (outline.bottom - outline.edge) * picture,
            };
            found.push((w.id, edge, outline));
        }
    }
    found
}

/// The icon with this point in it, of several the one whose middle is nearest.
fn icon_at(icons: &[WindowInfo], at: Vec2) -> Option<&WindowInfo> {
    let from_centre = |w: &WindowInfo| {
        let dx = w.rect.x + w.rect.w / 2.0 - at.x;
        let dy = w.rect.y + w.rect.h / 2.0 - at.y;
        dx * dx + dy * dy
    };
    icons
        .iter()
        .filter(|w| w.is_desktop_icon && w.rect.contains(at))
        .min_by(|a, b| from_centre(a).total_cmp(&from_centre(b)))
}

/// Give the ids of `icons` their kinds. A spot that no icon contains is dropped,
/// so every id in the answer is in the list it was matched against.
pub(crate) fn facts(icons: &[WindowInfo], spots: &[Spot], bin_items: Option<u64>) -> IconFacts {
    let mut facts = IconFacts::default();
    let mut taken = Vec::new();
    for spot in spots {
        let Some(id) = icon_at(icons, spot.at).map(|w| w.id) else {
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
    let mut outlines = Outlines::default();
    let mut next = Instant::now();
    while !stopped.load(Ordering::Acquire) {
        if !enabled.load(Ordering::Acquire) {
            *lock() = Seen::default();
            next = Instant::now();
        } else if Instant::now() >= next {
            let (spots, sizes) = unsafe { collect_spots(&mut outlines) }.unwrap_or_default();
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

unsafe fn collect_spots(outlines: &mut Outlines) -> Option<(Vec<Spot>, [f64; 2])> {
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

    let zoom = f64::from(GetDpiForWindow(list_view).max(96)) / 96.0;
    let side = ((f64::from(size.max(0)) * zoom) as i32).clamp(32, 256);
    outlines.next_round();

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
        let mut corner = POINT {
            x: position.x,
            y: position.y,
        };
        if ClientToScreen(list_view, &mut corner) == 0 {
            continue;
        }
        let outline = match kind {
            Kind::Program => None,
            _ => outlines.of((is_bin, corner.x, corner.y), || {
                picture_outline(child, side)
            }),
        };
        let corner = Vec2::new(f64::from(corner.x), f64::from(corner.y));
        spots.push(Spot {
            kind,
            at: Vec2::new(corner.x + f64::from(inside), corner.y + f64::from(inside)),
            corner,
            outline,
        });
    }
    let size = f64::from(size.max(0));
    Some((spots, [size, size * zoom]))
}

/// Outlines by the kind and place of the icon, so that a picture is looked at
/// only now and then: a moved icon at once, any other once a minute.
#[derive(Default)]
struct Outlines {
    known: Vec<(Place, Instant, Option<Outline>)>,
    looks: usize,
}

type Place = (bool, i32, i32);
const OUTLINE_TTL: Duration = Duration::from_secs(60);
/// Pictures in one round.
const OUTLINE_LOOKS: usize = 6;

impl Outlines {
    fn next_round(&mut self) {
        self.looks = OUTLINE_LOOKS;
        // Of places where nothing has been for long nobody asks any more.
        self.known.retain(|k| k.1.elapsed() < 2 * OUTLINE_TTL);
    }

    fn of(&mut self, place: Place, look: impl FnOnce() -> Option<Outline>) -> Option<Outline> {
        let known = self.known.iter().position(|k| k.0 == place);
        if let Some(k) = known.map(|i| &self.known[i]) {
            if self.looks == 0 || k.1.elapsed() < OUTLINE_TTL {
                return k.2;
            }
        }
        if self.looks == 0 {
            return None;
        }
        self.looks -= 1;
        let found = look();
        if let Some(i) = known {
            self.known.swap_remove(i);
        }
        self.known.push((place, Instant::now(), found));
        found
    }
}

struct Bitmap(windows::Win32::Graphics::Gdi::HBITMAP);

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::DeleteObject(self.0);
        }
    }
}

/// The outline in the picture that Explorer shows for an item. That comes from
/// its cache, nothing is opened to make it, and only the opacity is looked at.
unsafe fn picture_outline(item: *const ITEMIDLIST, side: i32) -> Option<Outline> {
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS,
    };
    // An item of the desktop has its whole path from the desktop.
    let factory: IShellItemImageFactory = SHCreateItemFromIDList(item).ok()?;
    let size = SIZE { cx: side, cy: side };
    let bitmap = factory
        .GetImage(size, SIIGBF_INCACHEONLY)
        .or_else(|_| factory.GetImage(size, SIIGBF_ICONONLY))
        .ok()
        .map(Bitmap)?;
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let n = side as usize;
    let mut pixels = vec![0u32; n * n];
    let screen = GetDC(None);
    let lines = GetDIBits(
        screen,
        bitmap.0,
        0,
        side as u32,
        Some(pixels.as_mut_ptr().cast()),
        &mut info,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, screen);
    if lines != side {
        return None;
    }
    outline(n, |x, y| (pixels[y * n + x] >> 24) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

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
            corner: Vec2::new(x - 24.0, 2.0),
            outline: None,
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
                outlines: Vec::new(),
            }
        );
    }

    /// The bin of Windows 11 at 200 %, with paper that sticks out and without,
    /// and a folder with a tab. A round thing and an empty picture have no edge.
    #[test]
    fn the_edge_is_the_rim_of_the_bin_and_the_front_of_the_folder() {
        let rows = |of: &dyn Fn(usize) -> (usize, usize)| {
            let of: Vec<_> = (0..96).map(of).collect();
            outline(96, move |x, y| {
                if (of[y].0..of[y].1).contains(&x) {
                    255
                } else {
                    40
                }
            })
        };
        let bin = |paper: usize| {
            rows(&|y| match y {
                _ if (paper..12).contains(&y) => (19, 76),
                12..=20 => (13, 84),
                21..=89 => (13 + (y - 21) / 7, 84 - (y - 21) / 7),
                _ => (0, 0),
            })
        };
        let full = bin(2).unwrap();
        assert_eq!((full.edge * 96.0).round(), 12.0);
        assert_eq!((full.bottom * 96.0).round(), 90.0);
        assert_eq!((full.wide * 96.0).round(), 71.0);
        assert_eq!(bin(6), Some(full));
        let folder = rows(&|y| match y {
            21..=28 => (16, 38),
            29..=70 => (16, 80),
            _ => (0, 0),
        });
        assert_eq!((folder.unwrap().edge * 96.0).round(), 29.0);
        assert_eq!(rows(&|_| (0, 0)), None);
        assert_eq!(rows(&|y| if y > 70 { (10, 80) } else { (0, 0) }), None);
    }

    #[test]
    fn the_edge_stays_until_the_icon_moves() {
        let cells = [icon(1, 0.0), icon(2, 100.0)];
        let mut bin = spot(Kind::Bin, 37.0);
        bin.outline = Some(Outline {
            edge: 0.125,
            bottom: 0.9375,
            wide: 0.75,
        });
        let mut seen = Seen {
            spots: vec![bin, spot(Kind::Folder, 137.0)],
            sizes: [48.0; 2],
            ..Seen::default()
        };
        let mut icons = cells.clone();
        let outlines = seen.settle(&mut icons);
        let wanted = IconOutline {
            id: 1,
            wide: 36.0,
            tall: 39.0,
        };
        assert_eq!(outlines, [wanted]);
        assert_eq!(icons[0].rect, Rect::new(0.0, 7.0, 75.0, 73.0));
        assert_eq!(icons[1].rect, cells[1].rect);
        // Explorer does not answer.
        seen.spots.clear();
        let mut icons = cells.clone();
        assert_eq!(seen.settle(&mut icons), [wanted]);
        assert_eq!(icons[0].rect.y, 7.0);
        // A picture that cannot be read now changes nothing, another kind of
        // thing in the same cell does.
        seen.spots = vec![spot(Kind::Bin, 37.0)];
        assert_eq!(seen.settle(&mut cells.clone()), [wanted]);
        for other in [spot(Kind::Program, 37.0), spot(Kind::Folder, 137.0)] {
            seen.spots = vec![bin];
            assert_eq!(seen.settle(&mut cells.clone()), [wanted]);
            seen.spots = vec![other];
            assert!(seen.settle(&mut cells.clone()).is_empty());
        }
        seen.spots = vec![bin];
        assert_eq!(seen.settle(&mut cells.clone()), [wanted]);
        // Half of the cell is above the screen.
        let mut cut = cells.clone();
        cut[0].rect = Rect::new(0.0, 20.0, 75.0, 60.0);
        let mut other = Seen {
            spots: vec![bin],
            sizes: [48.0; 2],
            ..Seen::default()
        };
        assert!(other.settle(&mut cut).is_empty());
        // At another place it is looked at again.
        let mut icons = cells.clone();
        icons[0].rect.x += 300.0;
        assert!(seen.settle(&mut icons).is_empty());
        assert_eq!(icons[0].rect.y, 0.0);
    }

    #[test]
    fn a_picture_is_looked_at_once_for_each_place() {
        let mut known = Outlines::default();
        let mut looks = 0;
        for round in 0..3 {
            known.next_round();
            for x in 0..2 * OUTLINE_LOOKS as i32 {
                known.of((false, x, 0), || {
                    looks += 1;
                    None
                });
            }
            assert_eq!(looks, OUTLINE_LOOKS * (round + 1).min(2));
        }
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
            ..Seen::default()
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
