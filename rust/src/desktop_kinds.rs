//! What kind of thing the desktop icons are, from Explorer's own desktop view.
//!
//! Kinds, positions, the outlines of the pictures and the number of things in
//! the recycle bin only: no names, paths, targets or contents are read. Every
//! failure means "unknown". Runs on two detached workers of its own, because
//! Explorer and the bin can be slow to answer, and pictures slower still.

use crate::{IconFacts, IconOutline, Rect, Vec2, WindowInfo};
use std::hash::{BuildHasher, RandomState};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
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
    FOLDERID_RecycleBinFolder, IFolderView, IFolderView2, ILGetSize, ILIsEqual, IShellBrowser,
    IShellFolder2, IShellItemImageFactory, IShellWindows, SHCreateItemFromIDList,
    SHGetDesktopFolder, SHGetKnownFolderIDList, SHQueryRecycleBinW, SID_STopLevelBrowser,
    ShellWindows, SHQUERYRBINFO, SIIGBF_ICONONLY, SIIGBF_INCACHEONLY, SVGIO_ALLVIEW, SWC_DESKTOP,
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

impl Kind {
    /// A pet climbs into it.
    fn has_rim(self) -> bool {
        self != Self::Program
    }
}

/// One item of the desktop view: its kind, if there is anything to do with it,
/// and a screen point inside its icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    pub kind: Option<Kind>,
    /// Tells the items apart, and nothing else about them.
    pub key: u64,
    pub at: Vec2,
    /// The upper left corner of its picture, and what there is to see in it.
    pub corner: Vec2,
    pub look: Look,
}

/// What is known about a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Look {
    /// Nobody has looked at it yet.
    Due,
    /// There is nothing to stand on, or it cannot be read.
    Nothing,
    Found(Outline),
}

/// The visible thing in a picture, in parts of the size of that: where its edge
/// to stand on is, its lower end and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline {
    pub edge: f64,
    pub bottom: f64,
    pub wide: f64,
}

/// So much of the widest row it takes to stand on: more than the tab of a
/// folder has, and little enough for the top of something round.
const FOOTING: f64 = 0.6;
/// The bin and the folders, where a pet climbs in: the rim below the paper that
/// sticks out, the front below all that looks out of it.
const RIM: f64 = 0.94;

/// From the opacity of the pixels, row by row. The edge is the first row with
/// this part of the widest one. None if there is nothing to stand on.
fn outline(
    (w, h): (usize, usize),
    footing: f64,
    alpha: impl Fn(usize, usize) -> u8,
) -> Option<Outline> {
    let row = |y: usize| {
        let mut seen = (0..w).filter(|&x| alpha(x, y) >= 128);
        let first = seen.next()?;
        Some(seen.next_back().unwrap_or(first) - first + 1)
    };
    let rows: Vec<_> = (0..h).map(|y| row(y).unwrap_or(0)).collect();
    let widest = *rows.iter().max()?;
    let edge = rows
        .iter()
        .position(|&w| w > 0 && w as f64 >= footing * widest as f64)?;
    let bottom = rows.iter().rposition(|&w| w > 0)? + 1;
    let side = w.max(h) as f64;
    // A photo is no square. Explorer draws it a little smaller, with a frame of
    // a shadow, and lets it stand at the lower end of the square.
    let (part, end) = if w == h {
        (1.0 / side, 1.0)
    } else {
        (45.0 / 48.0 / side, 46.0 / 48.0)
    };
    let found = Outline {
        edge: end - (h - edge) as f64 * part,
        bottom: end - (h - bottom) as f64 * part,
        wide: widest as f64 * part,
    };
    let tall = found.bottom - found.edge;
    let fits = if footing == RIM {
        found.wide >= 0.35 && found.edge <= 0.5 && tall >= 0.25
    } else {
        found.wide >= 0.2 && found.edge <= 0.8 && tall >= 0.08
    };
    fits.then_some(found)
}

#[derive(Default)]
pub(crate) struct Seen {
    spots: Vec<Spot>,
    /// The size of the pictures as the view tells it, and on this screen.
    sizes: [f64; 2],
    spots_at: Option<Instant>,
    bin_items: Option<(u64, Instant)>,
    edges: Vec<Edge>,
}

/// The visible edge of an icon, found last for this item in this cell.
struct Edge {
    cell: Rect,
    y: f64,
    key: u64,
    kind: Option<Kind>,
    outline: IconOutline,
}

impl Seen {
    /// Lets the rectangles of the icons begin at their visible edge. What has
    /// been found stays until the icon moves or goes, so nobody on it is shaken
    /// when Explorer does not answer for a while. Returns what there is to see
    /// of the bin and the folders: a pet plays inside those.
    pub(crate) fn settle(&mut self, icons: &mut [WindowInfo]) -> Vec<IconOutline> {
        let there: Vec<_> = self
            .spots
            .iter()
            .filter_map(|spot| Some((*spot, icon_at(icons, spot.at)?.clone())))
            .collect();
        if let Some(picture) = self.picture(icons) {
            for edge in edges(&there, picture) {
                self.edges
                    .retain(|known| known.outline.id != edge.outline.id);
                self.edges.push(edge);
            }
        }
        // After a sort another item can lie in the old cell, or a file has been
        // saved. Until somebody has looked at that the old edge will do.
        if !there.is_empty() {
            self.edges.retain(|known| {
                there.iter().any(|(spot, w)| {
                    w.id == known.outline.id && (spot.key == known.key || spot.look == Look::Due)
                })
            });
        }
        self.edges.retain(|known| {
            icons
                .iter()
                .any(|w| w.id == known.outline.id && w.rect == known.cell)
        });
        for known in &self.edges {
            if let Some(w) = icons.iter_mut().find(|w| w.id == known.outline.id) {
                w.rect.y = known.y;
                w.rect.h = known.cell.bottom() - known.y;
            }
        }
        self.edges
            .iter()
            .filter(|known| known.kind.is_some_and(Kind::has_rim))
            .map(|known| known.outline)
            .collect()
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
fn edges(there: &[(Spot, WindowInfo)], picture: f64) -> Vec<Edge> {
    let mut found: Vec<Edge> = Vec::new();
    for (spot, w) in there {
        let Look::Found(outline) = spot.look else {
            continue;
        };
        // The picture begins a pixel (at 100 %) below the top of the cell. The
        // place that the view tells is a little off and only shows whether the
        // cell is whole and not cut off by the edge of the screen.
        let top = w.rect.y + picture / 48.0;
        let whole = (top - spot.corner.y).abs() <= 0.15 * picture;
        let y = (top + outline.edge * picture).round();
        if whole && y < w.rect.bottom() - 10.0 && !found.iter().any(|edge| edge.outline.id == w.id)
        {
            let outline = IconOutline {
                id: w.id,
                wide: outline.wide * picture,
                tall: (outline.bottom - outline.edge) * picture,
            };
            found.push(Edge {
                cell: w.rect,
                y,
                key: spot.key,
                kind: spot.kind,
                outline,
            });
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
        let (Some(kind), Some(w)) = (spot.kind, icon_at(icons, spot.at)) else {
            continue;
        };
        let id = w.id;
        if taken.contains(&id) {
            continue;
        }
        taken.push(id);
        match kind {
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

pub(crate) fn spawn(
    enabled: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    seen: Arc<Mutex<Seen>>,
) -> [Option<thread::JoinHandle<()>>; 2] {
    let outlines = Arc::new(Mutex::new(Outlines::default()));
    // Detached: a failure to start leaves the kinds or the edges unknown.
    let (pictures, ended, spots) = (outlines.clone(), stopped.clone(), seen.clone());
    let on = enabled.clone();
    let picture_worker = thread::Builder::new()
        .name("claude-desktop-pictures".into())
        .spawn(move || pictures_loop(&on, &ended, &pictures, &spots));
    let kind_worker = thread::Builder::new()
        .name("claude-desktop-kinds".into())
        .spawn(move || worker_loop(&enabled, &stopped, &seen, &outlines));
    [kind_worker.ok(), picture_worker.ok()]
}

/// Looks at one picture after the other. That of a link to a computer that is
/// switched off can take very long: nothing else waits for it.
fn pictures_loop(
    enabled: &AtomicBool,
    stopped: &AtomicBool,
    outlines: &Mutex<Outlines>,
    seen: &Mutex<Seen>,
) {
    if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
        return;
    }
    while !stopped.load(Ordering::Acquire) {
        if !enabled.load(Ordering::Acquire) {
            crate::desktop::rest_while_off(enabled, stopped);
            continue;
        }
        let wanted = locked(outlines).wanted.first().cloned();
        if let Some(wanted) = wanted {
            let began = Instant::now();
            let found = unsafe { picture_outline(&wanted) };
            locked(outlines).looked_at(wanted.key, found, began.elapsed());
            for spot in &mut locked(seen).spots {
                if spot.key == wanted.key {
                    spot.look = found.map_or(Look::Nothing, Look::Found);
                }
            }
            thread::sleep(Duration::from_millis(20));
        } else {
            thread::sleep(Duration::from_millis(200));
        }
    }
    unsafe { CoUninitialize() };
}

fn locked<T>(it: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    it.lock().unwrap_or_else(|e| e.into_inner())
}

fn worker_loop(
    enabled: &AtomicBool,
    stopped: &AtomicBool,
    seen: &Mutex<Seen>,
    outlines: &Mutex<Outlines>,
) {
    if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
        return;
    }
    let lock = || locked(seen);
    let mut bin_asked: Option<Instant> = None;
    let mut next = Instant::now();
    while !stopped.load(Ordering::Acquire) {
        if !enabled.load(Ordering::Acquire) {
            *lock() = Seen::default();
            locked(outlines).wanted.clear();
            next = Instant::now();
            crate::desktop::rest_while_off(enabled, stopped);
            continue;
        }
        if Instant::now() >= next {
            let (spots, sizes) = unsafe { collect_spots(outlines) }.unwrap_or_default();
            let has_bin = spots.iter().any(|s| s.kind == Some(Kind::Bin));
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

unsafe fn collect_spots(outlines: &Mutex<Outlines>) -> Option<(Vec<Spot>, [f64; 2])> {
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
    locked(outlines).next_round();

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
        let kind = kind_of(is_bin, attributes, application);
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
        let rim = kind.is_some_and(Kind::has_rim);
        let wanted = Wanted::new(child, side, if rim { RIM } else { FOOTING });
        let key = wanted.key;
        let look = locked(outlines).of(wanted);
        let corner = Vec2::new(f64::from(corner.x), f64::from(corner.y));
        spots.push(Spot {
            kind,
            key,
            at: Vec2::new(corner.x + f64::from(inside), corner.y + f64::from(inside)),
            corner,
            look,
        });
    }
    let size = f64::from(size.max(0));
    Some((spots, [size, size * zoom]))
}

/// A picture to look at.
#[derive(Clone)]
struct Wanted {
    /// Stands for the item and the size while the program runs, and tells
    /// nothing about them.
    key: u64,
    item: Vec<u8>,
    side: i32,
    footing: f64,
}

impl Wanted {
    unsafe fn new(item: *const ITEMIDLIST, side: i32, footing: f64) -> Self {
        static SEED: OnceLock<RandomState> = OnceLock::new();
        let item =
            std::slice::from_raw_parts(item.cast::<u8>(), ILGetSize(Some(item)) as usize).to_vec();
        Self {
            key: SEED.get_or_init(RandomState::new).hash_one((&item, side)),
            item,
            side,
            footing,
        }
    }
}

struct Known {
    key: u64,
    outline: Option<Outline>,
    /// Then somebody looks again.
    again: Instant,
    asked: Instant,
}

/// Outlines by the item, so that a picture is looked at only now and then.
#[derive(Default)]
struct Outlines {
    known: Vec<Known>,
    /// The first one is being looked at.
    wanted: Vec<Wanted>,
}

const AGAIN: Duration = Duration::from_secs(600);
/// Nothing found: perhaps Explorer has not made the picture yet.
const RETRY: Duration = Duration::from_secs(60);
/// Whatever takes longer than this is not asked for again so soon.
const SLOW: Duration = Duration::from_secs(1);

impl Outlines {
    fn next_round(&mut self) {
        // Items that have gone are forgotten.
        self.known.retain(|k| k.asked.elapsed() < RETRY);
    }

    fn of(&mut self, wanted: Wanted) -> Look {
        let now = Instant::now();
        let known = self.known.iter_mut().find(|k| k.key == wanted.key);
        let (look, due) = known.map_or((Look::Due, true), |k| {
            k.asked = now;
            (k.outline.map_or(Look::Nothing, Look::Found), now >= k.again)
        });
        if due && !self.wanted.iter().any(|w| w.key == wanted.key) {
            // The bin and the folders first: there is more to do there.
            let at = if wanted.footing == RIM {
                self.wanted.len().min(1)
            } else {
                self.wanted.len()
            };
            self.wanted.insert(at, wanted);
        }
        look
    }

    fn looked_at(&mut self, key: u64, outline: Option<Outline>, took: Duration) {
        let now = Instant::now();
        let pause = if outline.is_some() || took > SLOW {
            AGAIN
        } else {
            RETRY
        };
        self.wanted.retain(|w| w.key != key);
        self.known.retain(|k| k.key != key);
        self.known.push(Known {
            key,
            outline,
            again: now + pause,
            asked: now,
        });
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
/// the cache of Explorer, or else it is the icon alone: no file is opened to
/// make a picture of what is in it. Only the opacity is looked at.
unsafe fn picture_outline(wanted: &Wanted) -> Option<Outline> {
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
        DIB_RGB_COLORS,
    };
    // An item of the desktop has its whole path from the desktop.
    let factory: IShellItemImageFactory =
        SHCreateItemFromIDList(wanted.item.as_ptr().cast()).ok()?;
    let side = wanted.side;
    let size = SIZE { cx: side, cy: side };
    let bitmap = factory
        .GetImage(size, SIIGBF_INCACHEONLY)
        .or_else(|_| factory.GetImage(size, SIIGBF_ICONONLY))
        .ok()
        .map(Bitmap)?;
    let mut shape = BITMAP::default();
    let room = std::mem::size_of::<BITMAP>() as i32;
    if GetObjectW(bitmap.0, room, Some((&mut shape as *mut BITMAP).cast())) == 0 {
        return None;
    }
    let (w, h) = (shape.bmWidth, shape.bmHeight.abs());
    if !(1..=512).contains(&w) || !(1..=512).contains(&h) {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = vec![0u32; (w * h) as usize];
    let screen = GetDC(None);
    let lines = GetDIBits(
        screen,
        bitmap.0,
        0,
        h as u32,
        Some(pixels.as_mut_ptr().cast()),
        &mut info,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, screen);
    if lines != h {
        return None;
    }
    // A picture that knows no opacity has none left out.
    let whole = pixels.iter().all(|pixel| pixel >> 24 == 0);
    let (w, h) = (w as usize, h as usize);
    outline((w, h), wanted.footing, |x, y| {
        if whole {
            255
        } else {
            (pixels[y * w + x] >> 24) as u8
        }
    })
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

    /// Each kind is an item of its own.
    fn spot(kind: Kind, x: f64) -> Spot {
        Spot {
            kind: Some(kind),
            key: kind as u64,
            at: Vec2 { x, y: 30.0 },
            corner: Vec2::new(x - 24.0, 2.0),
            look: Look::Due,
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
    /// and a folder with a tab. An empty picture has no edge.
    #[test]
    fn the_edge_is_the_rim_of_the_bin_and_the_front_of_the_folder() {
        let rows = |of: &dyn Fn(usize) -> (usize, usize)| {
            let of: Vec<_> = (0..96).map(of).collect();
            outline((96, 96), RIM, move |x, y| {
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

    /// Rows as wide as those of a shortcut to a folder, of something round, of a
    /// photo in the cache of Explorer.
    #[test]
    fn everything_else_has_an_edge_too() {
        let rows = |size: (usize, usize), of: &dyn Fn(usize) -> usize| {
            let of: Vec<_> = (0..size.1).map(of).collect();
            outline(size, FOOTING, move |x, y| if x < of[y] { 255 } else { 0 })
        };
        let folder = rows((96, 96), &|y| match y {
            14..=22 => 14 + y,
            23..=78 => 84,
            _ => 0,
        });
        assert_eq!((folder.unwrap().edge * 96.0).round(), 23.0);
        let round = |y: usize| {
            let up = (y as f64 + 0.5 - 48.0) / 48.0;
            (96.0 * (1.0 - up * up).sqrt()) as usize
        };
        let edge = rows((96, 96), &round).unwrap().edge * 96.0;
        assert!((5.0..=11.0).contains(&edge), "{edge}");
        // It lies at the lower end of its square: seen on a screen at 100 %, 45
        // px wide and 20 px high above two of shadow.
        let photo = rows((48, 21), &|_| 48).unwrap();
        assert!((photo.edge * 48.0 - 26.3).abs() < 0.1, "{photo:?}");
        assert!((photo.wide * 48.0 - 45.0).abs() < 0.1);
        let upright = rows((21, 48), &|_| 21).unwrap();
        assert!((upright.edge * 48.0 - 1.0).abs() < 0.1, "{upright:?}");
        assert_eq!(rows((96, 96), &|_| 0), None);
    }

    fn found(edge: f64) -> Look {
        Look::Found(Outline {
            edge,
            bottom: 0.9375,
            wide: 0.75,
        })
    }

    fn seen(spots: Vec<Spot>) -> Seen {
        Seen {
            spots,
            sizes: [48.0; 2],
            ..Seen::default()
        }
    }

    #[test]
    fn the_edge_stays_until_the_icon_moves() {
        let cells = [icon(1, 0.0), icon(2, 100.0)];
        let mut bin = spot(Kind::Bin, 37.0);
        bin.look = found(0.125);
        let mut seen = seen(vec![bin, spot(Kind::Folder, 137.0)]);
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
        // Half of the cell is above the screen.
        let mut cut = cells.clone();
        cut[0].rect = Rect::new(0.0, 20.0, 75.0, 60.0);
        assert!(self::seen(vec![bin]).settle(&mut cut).is_empty());
        // At another place it is looked at again.
        let mut icons = cells.clone();
        icons[0].rect.x += 300.0;
        assert!(seen.settle(&mut icons).is_empty());
        assert_eq!(icons[0].rect.y, 0.0);
    }

    /// A pet plays inside the bin and the folders only, and stands on all.
    #[test]
    fn links_and_files_have_an_edge_and_no_inside() {
        let mut link = spot(Kind::Program, 37.0);
        link.look = found(0.25);
        let file = Spot {
            kind: None,
            key: 77,
            look: found(0.5),
            ..spot(Kind::Program, 137.0)
        };
        let mut icons = [icon(1, 0.0), icon(2, 100.0)];
        assert!(facts(&icons, &[file], None).programs.is_empty());
        assert!(seen(vec![link, file]).settle(&mut icons).is_empty());
        assert_eq!(icons.map(|w| w.rect.y), [13.0, 25.0]);
    }

    /// After a sort, or when a file has been saved.
    #[test]
    fn another_item_in_the_cell_has_an_edge_of_its_own() {
        let cell = [icon(1, 0.0)];
        let edge = |seen: &mut Seen| {
            let mut icons = cell.clone();
            seen.settle(&mut icons);
            icons[0].rect.y
        };
        let mut old = spot(Kind::Folder, 37.0);
        old.look = found(0.25);
        let mut seen = seen(vec![old]);
        assert_eq!(edge(&mut seen), 13.0);
        // Its picture cannot be read any more: that changes nothing.
        seen.spots[0].look = Look::Nothing;
        assert_eq!(edge(&mut seen), 13.0);
        // The old edge will do until somebody has looked.
        seen.spots = vec![spot(Kind::Program, 37.0)];
        assert_eq!(edge(&mut seen), 13.0);
        seen.spots[0].look = found(0.125);
        assert_eq!(edge(&mut seen), 7.0);
        seen.spots = vec![spot(Kind::Bin, 37.0)];
        seen.spots[0].look = Look::Nothing;
        assert_eq!(edge(&mut seen), 0.0);
    }

    #[test]
    fn a_picture_is_looked_at_once_and_a_folder_first() {
        let wanted = |key, footing| Wanted {
            key,
            item: Vec::new(),
            side: 48,
            footing,
        };
        let mut outlines = Outlines::default();
        for _ in 0..2 {
            for (key, footing) in [(1, FOOTING), (2, FOOTING), (3, RIM)] {
                assert_eq!(outlines.of(wanted(key, footing)), Look::Due);
            }
        }
        let order: Vec<_> = outlines.wanted.iter().map(|w| w.key).collect();
        assert_eq!(order, [1, 3, 2]);
        outlines.looked_at(1, None, SLOW * 2);
        outlines.looked_at(3, None, Duration::ZERO);
        assert_eq!(outlines.of(wanted(1, FOOTING)), Look::Nothing);
        assert_eq!(outlines.wanted.len(), 1);
        // What was slow has to wait for longer.
        assert!(outlines.known[0].again > outlines.known[1].again);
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
