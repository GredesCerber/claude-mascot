//! One copy of the program, and a second start that shows the pets of the
//! first. The icon in the tray is in `tray_icon`.
use super::tray_icon::TrayIcon;
use crate::menu::MenuState;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    Command(u16),
    ShowPets,
    Quit,
}

/// Held for the lifetime of the program.
pub struct InstanceGuard {
    _lock: File,
}

const SHOW: &[u8; 4] = b"show";
const QUIT: &[u8; 4] = b"quit";
/// The copy that the user has started, not one of a test.
const USUAL: &str = "Local\\ClaudeMascotRust-v1";

/// A folder that only this user can write to.
fn folder() -> Result<PathBuf, String> {
    let failed = |e: std::io::Error| format!("Could not use the folder for running programs: {e}");
    // SAFETY: no arguments, always succeeds.
    let user = unsafe { libc::getuid() };
    let given = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let folder = match given.filter(|path| path.is_absolute() && path.is_dir()) {
        Some(path) => path,
        None => {
            let own = std::env::temp_dir().join(format!("claude-mascot-{user}"));
            match std::fs::DirBuilder::new().mode(0o700).create(&own) {
                Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(failed(e)),
                _ => own,
            }
        }
    };
    // Somebody else may have made a folder of that name in /tmp.
    let facts = std::fs::symlink_metadata(&folder).map_err(failed)?;
    if !facts.is_dir() || facts.uid() != user || facts.mode() & 0o022 != 0 {
        return Err("The folder for running programs belongs to somebody else".into());
    }
    Ok(folder)
}

/// Only letters, digits and dashes make it into the name of a file.
fn files(folder: &Path, instance: &str) -> [PathBuf; 2] {
    let name: String = instance
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    ["lock", "sock"].map(|end| folder.join(format!("{name}.{end}")))
}

fn lock(path: &Path) -> Result<Option<InstanceGuard>, String> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(|e| format!("Could not find out whether the program already runs: {e}"))?;
    // SAFETY: the descriptor belongs to `file`, which outlives the call.
    let free = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
    Ok(free.then_some(InstanceGuard { _lock: file }))
}

/// Become the only running copy. If there is one already, return `None` and, if
/// `ask` is set, let it show its pets. The other copy may be starting up or just
/// closing, so both are tried until `patience` runs out.
pub fn acquire_or_show(
    instance: &str,
    patience: Duration,
    ask: bool,
) -> Result<Option<InstanceGuard>, String> {
    let [lock_file, socket] = files(&folder()?, instance);
    let start = Instant::now();
    loop {
        if let Some(guard) = lock(&lock_file)? {
            return Ok(Some(guard));
        }
        let told = || UnixStream::connect(&socket).and_then(|mut s| s.write_all(SHOW));
        if ask && told().is_ok() || start.elapsed() >= patience {
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Before the program is removed: let the pets go home, and wait for it.
pub(super) fn quit_running() {
    let Ok([lock_file, socket]) = folder().map(|folder| files(&folder, USUAL)) else {
        return;
    };
    if UnixStream::connect(&socket)
        .and_then(|mut s| s.write_all(QUIT))
        .is_err()
    {
        return;
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) && !matches!(lock(&lock_file), Ok(Some(_))) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub struct TrayHost {
    door: Option<UnixListener>,
    icon: Option<TrayIcon>,
}

impl TrayHost {
    pub fn new(instance: &str, tooltip: &str) -> Result<Self, String> {
        let [_, socket] = files(&folder()?, instance);
        // What a copy left behind that did not end well. This one has the lock.
        let _ = std::fs::remove_file(&socket);
        let door = UnixListener::bind(&socket)
            .and_then(|door| door.set_nonblocking(true).map(|()| door))
            .ok();
        // One for the program, none for its tests.
        let icon = (instance == USUAL)
            .then(|| TrayIcon::new(tooltip))
            .flatten();
        Ok(Self { door, icon })
    }

    pub fn take_events(&self) -> Vec<TrayEvent> {
        let mut events: Vec<_> = self.icon.iter().flat_map(TrayIcon::take_events).collect();
        while let Some(Ok((mut guest, _))) = self.door.as_ref().map(UnixListener::accept) {
            let mut word = [0; SHOW.len()];
            let _ = guest.set_read_timeout(Some(Duration::from_millis(20)));
            if guest.read_exact(&mut word).is_ok() {
                match &word {
                    SHOW => events.push(TrayEvent::ShowPets),
                    QUIT => events.push(TrayEvent::Quit),
                    _ => {}
                }
            }
            if events.len() >= 8 {
                break;
            }
        }
        events
    }

    pub fn set_menu_state(&self, menu: MenuState) {
        if let Some(icon) = &self.icon {
            icon.set_menu_state(menu);
        }
    }

    pub fn set_tooltip(&self, text: &str) {
        if let Some(icon) = &self.icon {
            icon.set_tooltip(text);
        }
    }

    pub fn announce(&self, title: &str, message: &str) {
        // Perhaps nobody reads it any more: `eprintln!` would panic then.
        let _ = writeln!(std::io::stderr(), "{title}. {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_shows_the_pets_of_the_first() {
        let name = format!("Local\\test-{}", std::process::id());
        let short = Duration::from_millis(10);
        let first = acquire_or_show(&name, short, true).unwrap().unwrap();
        let host = TrayHost::new(&name, "").unwrap();
        assert!(host.take_events().is_empty());
        assert!(acquire_or_show(&name, short, false).unwrap().is_none());
        assert!(host.take_events().is_empty(), "nobody has asked");
        assert!(acquire_or_show(&name, short, true).unwrap().is_none());
        assert_eq!(host.take_events(), [TrayEvent::ShowPets]);
        drop(first);
        assert!(acquire_or_show(&name, short, true).unwrap().is_some());
        for file in files(&folder().unwrap(), &name) {
            let _ = std::fs::remove_file(file);
        }
    }

    /// In a program of its own: this test, started once more.
    #[test]
    fn a_notice_that_nobody_reads_does_no_harm() {
        const AGAIN: &str = "MASCOT_TEST_OF_NOTICES";
        if std::env::var_os(AGAIN).is_some() {
            let (door, icon) = (None, None);
            return TrayHost { door, icon }.announce("Title", "message");
        }
        let nobody = std::io::pipe().unwrap().1;
        let done = std::process::Command::new(std::env::current_exe().unwrap())
            .env(AGAIN, "1")
            .args(["--exact", "--nocapture"])
            .arg("linux::tray::tests::a_notice_that_nobody_reads_does_no_harm")
            .stderr(nobody)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
    }

    #[test]
    fn names_stay_in_their_folder() {
        let [lock, _] = files(Path::new("/run/user/1"), "Local\\../../etc/x-1");
        assert_eq!(lock, Path::new("/run/user/1/Localetcx-1.lock"));
    }
}
