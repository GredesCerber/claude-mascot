//! The connection to the X server that all windows of the program share. On
//! Wayland that is XWayland: only there may a program say where its windows are.
use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::protocol::shape::ConnectionExt as _;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        CLIPBOARD,
        CLAUDE_MASCOT_PASTE,
        UTF8_STRING,
        WM_DELETE_WINDOW,
        WM_PROTOCOLS,
        RESOURCE_MANAGER,
        _GTK_FRAME_EXTENTS,
        _GTK_THEME_VARIANT,
        _NET_ACTIVE_WINDOW,
        _NET_CLIENT_LIST_STACKING,
        _NET_CURRENT_DESKTOP,
        _NET_FRAME_EXTENTS,
        _NET_WM_DESKTOP,
        _NET_WM_ICON,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_NORMAL,
        _NET_WM_WINDOW_TYPE_NOTIFICATION,
        _NET_WORKAREA,
    }
}

pub(crate) struct X {
    pub conn: RustConnection,
    pub root: Window,
    /// Size of all monitors together.
    pub size: (u16, u16),
    pub atoms: Atoms,
    visual: Visualid,
    colormap: Colormap,
    /// Somebody puts half-transparent windows together. Without that the parts
    /// of a window that are not painted have to be cut off.
    composited: Cell<bool>,
    /// Whoever owns this selection does that.
    compositor: Atom,
}

thread_local! {
    static X: OnceCell<Rc<X>> = const { OnceCell::new() };
}

/// The program has one thread with windows; it connects at the first call.
pub(crate) fn x() -> Result<Rc<X>, String> {
    X.with(|cell| {
        if let Some(x) = cell.get() {
            return Ok(x.clone());
        }
        let x = Rc::new(X::connect()?);
        Ok(cell.get_or_init(|| x).clone())
    })
}

/// On a Wayland desktop other programs and the pointer above them stay unseen.
pub(crate) fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
}

pub(crate) fn said<E: std::fmt::Display>(what: &str) -> impl Fn(E) -> String + '_ {
    move |error| format!("{what}: {error}")
}

impl X {
    fn connect() -> Result<Self, String> {
        let (conn, number) = x11rb::connect(None).map_err(said(
            "No connection to the desktop. The pets need X11, or XWayland on a Wayland desktop",
        ))?;
        let screen = &conn.setup().roots[number];
        let (root, size) = (
            screen.root,
            (screen.width_in_pixels, screen.height_in_pixels),
        );
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|depth| depth.depth == 32)
            .flat_map(|depth| &depth.visuals)
            .find(|visual| visual.class == VisualClass::TRUE_COLOR)
            .map(|visual| visual.visual_id)
            .ok_or("This desktop has no transparent windows (no 32-bit visual)")?;
        let atoms = Atoms::new(&conn)
            .map_err(said("X11"))?
            .reply()
            .map_err(said("X11"))?;
        let colormap = conn.generate_id().map_err(said("X11"))?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, root, visual)
            .map_err(said("X11"))?;
        let manager = conn
            .intern_atom(false, format!("_NET_WM_CM_S{number}").as_bytes())
            .map_err(said("X11"))?
            .reply()
            .map_err(said("X11"))?;
        conn.shape_query_version()
            .map_err(said("X11"))?
            .reply()
            .map_err(said("The SHAPE extension is missing"))?;
        let x = Self {
            composited: Cell::new(true),
            compositor: manager.atom,
            conn,
            root,
            size,
            atoms,
            visual,
            colormap,
        };
        x.look_for_compositor();
        Ok(x)
    }

    pub fn composited(&self) -> bool {
        self.composited.get()
    }

    /// It can come and go while the pets are there.
    pub fn look_for_compositor(&self) {
        let owner = self
            .conn
            .get_selection_owner(self.compositor)
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        if let Some(owner) = owner {
            self.composited.set(owner.owner != x11rb::NONE || wayland());
        }
    }

    /// A window without a frame that no window manager touches. Not shown yet.
    pub fn window(
        &self,
        title: &str,
        size: (u16, u16),
        events: EventMask,
    ) -> Result<(Window, Gcontext), String> {
        self.create(title, size, events, true)
    }

    /// An ordinary window with a frame, a close button and a place among the
    /// others. Not shown yet.
    pub fn managed(
        &self,
        title: &str,
        size: (i32, i32),
        least: (i32, i32),
    ) -> Result<(Window, Gcontext), String> {
        use x11rb::properties::WmSizeHints;
        use x11rb::wrapper::ConnectionExt as _;
        let events = EventMask::EXPOSURE
            | EventMask::STRUCTURE_NOTIFY
            | EventMask::FOCUS_CHANGE
            | EventMask::KEY_PRESS
            | EventMask::BUTTON_PRESS
            | EventMask::BUTTON_RELEASE
            | EventMask::POINTER_MOTION
            | EventMask::LEAVE_WINDOW;
        let wide = |v: i32| u16::try_from(v).unwrap_or(1);
        let made = self.create(title, (wide(size.0), wide(size.1)), events, false)?;
        let (conn, atoms, window) = (&self.conn, &self.atoms, made.0);
        let adorn = || -> Result<(), Box<dyn std::error::Error>> {
            let hints = WmSizeHints {
                min_size: Some(least),
                ..WmSizeHints::default()
            };
            hints.set_normal_hints(conn, window)?;
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms.WM_PROTOCOLS,
                AtomEnum::ATOM,
                &[atoms.WM_DELETE_WINDOW],
            )?;
            // The page is dark, so the frame may be, too.
            conn.change_property8(
                PropMode::REPLACE,
                window,
                atoms._GTK_THEME_VARIANT,
                atoms.UTF8_STRING,
                b"dark",
            )?;
            if let Some(icon) = icon() {
                conn.change_property32(
                    PropMode::REPLACE,
                    window,
                    atoms._NET_WM_ICON,
                    AtomEnum::CARDINAL,
                    &icon,
                )?;
            }
            Ok(())
        };
        adorn().map_err(|e| said("Could not create a window")(e))?;
        Ok(made)
    }

    /// The user has asked for this window.
    pub fn bring_forward(&self, window: Window) {
        let ask =
            ClientMessageEvent::new(32, window, self.atoms._NET_ACTIVE_WINDOW, [1, 0, 0, 0, 0]);
        let to = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        let _ = self.conn.send_event(false, self.root, to, ask);
        let top = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
        let _ = self.conn.configure_window(window, &top);
        let _ = self.conn.flush();
    }

    /// Whether this is the close button of the frame.
    pub fn is_close(&self, message: &ClientMessageEvent) -> bool {
        message.type_ == self.atoms.WM_PROTOCOLS
            && message.format == 32
            && message.data.as_data32()[0] == self.atoms.WM_DELETE_WINDOW
    }

    /// The text comes later, with a `SelectionNotify`.
    pub fn ask_clipboard(&self, window: Window) {
        let atoms = &self.atoms;
        let _ = self.conn.convert_selection(
            window,
            atoms.CLIPBOARD,
            atoms.UTF8_STRING,
            atoms.CLAUDE_MASCOT_PASTE,
            x11rb::CURRENT_TIME,
        );
    }

    pub fn clipboard(&self, answer: &SelectionNotifyEvent) -> String {
        if answer.property != self.atoms.CLAUDE_MASCOT_PASTE {
            return String::new();
        }
        // A name is short; a whole book is not read.
        self.conn
            .get_property(
                true,
                answer.requestor,
                answer.property,
                self.atoms.UTF8_STRING,
                0,
                1024,
            )
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map_or_else(String::new, |reply| {
                String::from_utf8_lossy(&reply.value).into_owned()
            })
    }

    /// What stands in the frame.
    pub fn entitle(&self, window: Window, title: &str) {
        use x11rb::wrapper::ConnectionExt as _;
        for (name, kind) in [
            (self.atoms._NET_WM_NAME, self.atoms.UTF8_STRING),
            // Older tools read this one.
            (AtomEnum::WM_NAME.into(), self.atoms.UTF8_STRING),
        ] {
            let _ =
                self.conn
                    .change_property8(PropMode::REPLACE, window, name, kind, title.as_bytes());
        }
    }

    fn create(
        &self,
        title: &str,
        (width, height): (u16, u16),
        events: EventMask,
        bare: bool,
    ) -> Result<(Window, Gcontext), String> {
        let make = || -> Result<(Window, Gcontext), Box<dyn std::error::Error>> {
            use x11rb::wrapper::ConnectionExt as _;
            let conn = &self.conn;
            let window = conn.generate_id()?;
            let look = CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .override_redirect(u32::from(bare))
                .colormap(self.colormap)
                .event_mask(events);
            conn.create_window(
                32,
                window,
                self.root,
                0,
                0,
                width.max(1),
                height.max(1),
                0,
                WindowClass::INPUT_OUTPUT,
                self.visual,
                &look,
            )?
            .check()?;
            let atoms = &self.atoms;
            self.entitle(window, title);
            conn.change_property8(
                PropMode::REPLACE,
                window,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                b"claude-mascot\0claude-mascot\0",
            )?;
            // Compositors draw no shadow and no animation for notifications.
            let kind = if bare {
                atoms._NET_WM_WINDOW_TYPE_NOTIFICATION
            } else {
                atoms._NET_WM_WINDOW_TYPE_NORMAL
            };
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms._NET_WM_WINDOW_TYPE,
                AtomEnum::ATOM,
                &[kind],
            )?;
            let pen = conn.generate_id()?;
            conn.create_gc(pen, window, &CreateGCAux::new().graphics_exposures(0))?;
            Ok((window, pen))
        };
        make().map_err(|e| said("Could not create a window")(e))
    }

    /// Copy a part of a picture into a window: left, top, right, bottom.
    pub fn paint(
        &self,
        (window, pen): (Window, Gcontext),
        pixels: &[u32],
        width: usize,
        (left, top, right, bottom): (usize, usize, usize, usize),
    ) -> Result<(), String> {
        if left >= right || top >= bottom {
            return Ok(());
        }
        let wide = right - left;
        // Larger pictures go in strips.
        let most = (self.conn.maximum_request_bytes().saturating_sub(64) / (4 * wide)).max(1);
        let little = self.conn.setup().image_byte_order == ImageOrder::LSB_FIRST;
        let mut bytes = Vec::with_capacity(4 * wide * most.min(bottom - top));
        for from in (top..bottom).step_by(most) {
            let to = (from + most).min(bottom);
            bytes.clear();
            for row in from..to {
                for pixel in &pixels[row * width + left..row * width + right] {
                    bytes.extend(if little {
                        pixel.to_le_bytes()
                    } else {
                        pixel.to_be_bytes()
                    });
                }
            }
            self.conn
                .put_image(
                    ImageFormat::Z_PIXMAP,
                    window,
                    pen,
                    wide as u16,
                    (to - from) as u16,
                    left as i16,
                    from as i16,
                    0,
                    32,
                    &bytes,
                )
                .map_err(said("Could not paint"))?;
        }
        Ok(())
    }

    /// A list of numbers that belongs to a window.
    pub fn numbers(&self, window: Window, name: Atom, kind: AtomEnum) -> Vec<u32> {
        self.conn
            .get_property(false, window, name, kind, 0, 4096)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .and_then(|reply| reply.value32().map(Iterator::collect))
            .unwrap_or_default()
    }

    /// How much larger the desktop shows letters than usual.
    pub fn letter_scale(&self) -> f64 {
        let reply = self
            .conn
            .get_property(
                false,
                self.root,
                self.atoms.RESOURCE_MANAGER,
                AtomEnum::STRING,
                0,
                16_384,
            )
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        let text = reply.map_or_else(String::new, |reply| {
            String::from_utf8_lossy(&reply.value).into_owned()
        });
        scale_of(&text)
    }
}

/// The icon of the program in 64 by 64 pixels, as window lists want it: width,
/// height, pixels that are not multiplied by their opacity.
pub(crate) fn icon() -> Option<Vec<u32>> {
    const SIDE: usize = 64;
    let source = include_bytes!("../../assets/claude-icon.png");
    let mut reader = png::Decoder::new(&source[..]).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    if info.color_type != png::ColorType::Rgba || width < SIDE || height < SIDE {
        return None;
    }
    let mut out = vec![SIDE as u32, SIDE as u32];
    for y in 0..SIDE {
        for x in 0..SIDE {
            // It is made of large squares: one pixel of each is enough.
            let at = (y * height / SIDE * width + x * width / SIDE) * 4;
            let [r, g, b, a] = [0, 1, 2, 3].map(|n| u32::from(bytes[at + n]));
            out.push(a << 24 | r << 16 | g << 8 | b);
        }
    }
    Some(out)
}

/// From the resources of the X server: `Xft.dpi: 192` is twice as large.
fn scale_of(resources: &str) -> f64 {
    resources
        .lines()
        .find_map(|line| line.strip_prefix("Xft.dpi:")?.trim().parse::<f64>().ok())
        .filter(|dpi| dpi.is_finite())
        .map_or(1.0, |dpi| (dpi / 96.0).clamp(1.0, 4.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_there() {
        let icon = icon().unwrap();
        assert_eq!((icon[0], icon[1], icon.len()), (64, 64, 64 * 64 + 2));
        assert!(icon[2..].iter().any(|pixel| pixel >> 24 == 255));
    }

    #[test]
    fn letters_grow_with_the_desktop() {
        assert_eq!(scale_of("Xcursor.size:\t24\nXft.dpi:\t192\n"), 2.0);
        assert_eq!(scale_of("Xft.dpi: 96"), 1.0);
        for odd in ["", "Xft.dpi: NaN", "Xft.dpi: x", "Xft.dpi: 10"] {
            assert_eq!(scale_of(odd), 1.0, "{odd}");
        }
    }
}
