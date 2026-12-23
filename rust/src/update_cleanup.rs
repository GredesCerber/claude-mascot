//! Clears away what finished updates leave behind.
//!
//! Every update prepares itself in a folder of its own, and the helper that
//! runs from there cannot delete itself. So a later start of the program does
//! it, and is strict about what is its own: the folder has the name that only
//! the updater gives, it is no link, it is a day old, nobody uses it, and
//! everything in it is a plain file with a known name. One unknown entry, and
//! the folder stays as it is. Files go one by one and the folder only once it
//! is empty: nothing here deletes a tree.
#![cfg(windows)]

use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Younger ones may still be at work.
const REST: Duration = Duration::from_secs(24 * 60 * 60);
/// The package of the last one that worked. Windows Installer remembers where
/// it was, and asks for it to repair the program.
const PACKAGE: &str = "new.msi";
/// The logs of so many last updates stay, to look up what went wrong.
const LOGS_KEPT: usize = 2;
const LOGS: [&str; 2] = ["installer.log", "update-error.log"];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tidied {
    pub folders: usize,
    pub files: usize,
}

struct Stage {
    dir: PathBuf,
    files: Vec<PathBuf>,
    changed: SystemTime,
}

/// `in_use` tells whether a process with this id lives.
pub fn tidy(updates: &Path, now: SystemTime, in_use: &dyn Fn(u32) -> bool) -> Tidied {
    let mut done = Tidied::default();
    if !fs::symlink_metadata(updates).is_ok_and(|m| m.is_dir() && !is_link(&m)) {
        return done;
    }
    let Ok(entries) = fs::read_dir(updates) else {
        return done;
    };
    let mut stages: Vec<Stage> = entries
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .and_then(owner)
                .is_some_and(|pid| !in_use(pid))
        })
        .filter_map(|e| Stage::read(e.path()))
        .collect();
    stages.sort_by_key(|stage| std::cmp::Reverse(stage.changed));
    let source = stages.iter().position(Stage::has_worked);
    let mut with_logs = 0;
    for (i, stage) in stages.iter().enumerate() {
        with_logs += usize::from(LOGS.iter().any(|log| stage.has(log)));
        // A time in the future is no age.
        if now
            .duration_since(stage.changed)
            .is_ok_and(|rest| rest >= REST)
        {
            let keep = |file: &str| {
                with_logs <= LOGS_KEPT && LOGS.contains(&file)
                    || source == Some(i) && file == PACKAGE
            };
            stage.clear(&keep, &mut done);
        }
    }
    done
}

impl Stage {
    /// `None` if anything about the folder is not as the updater leaves it.
    fn read(dir: PathBuf) -> Option<Self> {
        let meta = fs::symlink_metadata(&dir).ok()?;
        if !meta.is_dir() || is_link(&meta) {
            return None;
        }
        let mut files = Vec::new();
        let mut changed = None;
        for entry in fs::read_dir(&dir).ok()? {
            let entry = entry.ok()?;
            let meta = fs::symlink_metadata(entry.path()).ok()?;
            if !meta.is_file() || is_link(&meta) || !entry.file_name().to_str().is_some_and(known) {
                return None;
            }
            changed = changed.max(Some(meta.modified().ok()?));
            files.push(entry.path());
        }
        // Whoever runs from here holds the helper, and the helper the package.
        files.sort_by_key(|f| match name(f) {
            "updater.exe" => 0,
            "new.msi" | "new.exe" => 1,
            _ => 2,
        });
        Some(Self {
            changed: changed.or(meta.modified().ok())?,
            dir,
            files,
        })
    }

    fn has(&self, file: &str) -> bool {
        self.files.iter().any(|f| name(f) == file)
    }

    fn has_worked(&self) -> bool {
        self.has(PACKAGE) && self.has("installer.log") && !self.has("update-error.log")
    }

    fn clear(&self, keep: &dyn Fn(&str) -> bool, done: &mut Tidied) {
        for file in &self.files {
            if keep(name(file)) {
                continue;
            }
            if fs::remove_file(file).is_err() {
                return;
            }
            done.files += 1;
        }
        // Fails while something is kept in it, as it should.
        done.folders += usize::from(fs::remove_dir(&self.dir).is_ok());
    }
}

fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
}

/// The process that made a folder called `<process id>-<count>`.
fn owner(folder: &str) -> Option<u32> {
    let (pid, count) = folder.split_once('-')?;
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (number(pid) && number(count) && count.len() <= 20).then_some(())?;
    pid.parse().ok()
}

fn known(file: &str) -> bool {
    matches!(file, "updater.exe" | "new.exe" | "new.msi" | "update-ready")
        || LOGS.contains(&file)
        || file
            .strip_prefix("update-plan-")
            .and_then(|f| f.strip_suffix(".json"))
            .is_some_and(|f| owner(f).is_some())
}

/// A symbolic link, a junction or anything else that leads elsewhere.
fn is_link(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & REPARSE_POINT != 0
}

/// Tidies the folder of this user, on a thread of its own and not at once: a
/// start has better things to do.
pub fn tidy_later() {
    let Some(updates) = crate::update::staging_base() else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("mascot-update-tidy".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(60));
            tidy(&updates, SystemTime::now(), &lives);
        });
}

/// Also true if that cannot be told.
fn lives(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::System::Threading::*;
    if pid == std::process::id() {
        return true;
    }
    // SAFETY: the handle is closed below and nothing else is passed.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return GetLastError() != ERROR_INVALID_PARAMETER;
        }
        CloseHandle(process);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    const ALL: [&str; 6] = [
        "updater.exe",
        "new.msi",
        "update-plan-41-1.json",
        "update-ready",
        "installer.log",
        "update-error.log",
    ];

    struct Desk(PathBuf);
    impl Desk {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("mascot-tidy-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("updates")).unwrap();
            Self(dir)
        }
        fn updates(&self) -> PathBuf {
            self.0.join("updates")
        }
        /// A folder that was last touched so many days ago.
        fn stage(&self, folder: &str, files: &[&str], days: u32) -> PathBuf {
            let dir = self.updates().join(folder);
            fs::create_dir_all(&dir).unwrap();
            for f in files {
                let file = fs::File::create(dir.join(f)).unwrap();
                file.set_modified(SystemTime::now() - DAY * days).unwrap();
            }
            dir
        }
        /// Two newer updates, so that the logs of older ones are not kept.
        fn newer(&self) {
            self.stage("1-0", &["update-error.log"], 2);
            self.stage("2-0", &["update-error.log"], 2);
        }
        fn tidy(&self) -> Tidied {
            tidy(&self.updates(), SystemTime::now(), &|_| false)
        }
    }
    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn count(dir: &Path) -> usize {
        fs::read_dir(dir).map_or(0, |d| d.count())
    }

    #[test]
    fn finished_updates_go_and_the_last_logs_stay() {
        let desk = Desk::new("finished");
        let old = desk.stage("14156-0", &ALL, 30);
        let bare = desk.stage("8784-0", &["new.msi"], 20);
        let empty = desk.stage("77-3", &[], 20);
        let last = desk.stage("49340-0", &ALL, 2);
        let before = desk.stage("6628-0", &ALL, 3);
        // An empty folder has no older time than now.
        let later = SystemTime::now() + DAY * 2;
        tidy(&desk.updates(), later, &|_| false);
        assert!(!old.exists() && !bare.exists() && !empty.exists());
        for kept in [last, before] {
            assert_eq!(count(&kept), 2);
            assert!(LOGS.iter().all(|log| kept.join(log).exists()));
        }
        assert_eq!(tidy(&desk.updates(), later, &|_| false).files, 0);
    }

    #[test]
    fn the_package_windows_installer_remembers_stays() {
        let desk = Desk::new("package");
        let worked = ["updater.exe", "new.msi", "update-ready", "installer.log"];
        let source = desk.stage("71-0", &worked, 9);
        let older = desk.stage("72-0", &worked, 12);
        // Failed ones came after it, as many as logs are kept of.
        for folder in ["73-0", "74-0"] {
            desk.stage(folder, &ALL, 3);
        }
        desk.tidy();
        assert!(!older.exists());
        assert_eq!(count(&source), 1);
        assert!(source.join("new.msi").exists());
        for folder in ["73-0", "74-0"] {
            assert_eq!(count(&desk.updates().join(folder)), LOGS.len());
        }
    }

    #[test]
    fn a_fresh_or_a_used_one_stays() {
        let desk = Desk::new("fresh");
        desk.newer();
        let fresh = desk.stage("31-0", &ALL, 0);
        let used = desk.stage("32-0", &ALL, 9);
        tidy(&desk.updates(), SystemTime::now(), &|pid| pid == 32);
        assert_eq!((count(&fresh), count(&used)), (ALL.len(), ALL.len()));
        assert!(lives(std::process::id()));
    }

    #[test]
    fn anything_unknown_protects_the_whole_folder() {
        let desk = Desk::new("unknown");
        desk.newer();
        let mut files = ALL.to_vec();
        files.push("my notes.txt");
        let foreign = desk.stage("41-0", &files, 9);
        let nested = desk.stage("42-0", &ALL, 9);
        fs::create_dir(nested.join("folder")).unwrap();
        let names = ["41", "a-1", "41-0-1", "-1", "41-", "+4-1", "99999999999-1"];
        for name in names {
            desk.stage(name, &ALL, 9);
        }
        let near = desk.updates().join("43-0");
        fs::write(&near, "a file").unwrap();
        assert_eq!(desk.tidy(), Tidied::default());
        assert_eq!(count(&foreign), files.len());
        assert_eq!(count(&nested), ALL.len() + 1);
        assert!(near.exists());
        for name in names {
            assert_eq!(count(&desk.updates().join(name)), ALL.len(), "{name}");
        }
    }

    #[test]
    fn a_held_file_stops_it() {
        let desk = Desk::new("held");
        desk.newer();
        let dir = desk.stage("51-0", &ALL, 9);
        // As Windows holds a running program, and the helper its package.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(dir.join("updater.exe"))
            .unwrap();
        assert_eq!(desk.tidy(), Tidied::default());
        assert_eq!(count(&dir), ALL.len());
        drop(held);
        assert_eq!(desk.tidy().folders, 1);
    }

    #[test]
    fn links_lead_nowhere() {
        let desk = Desk::new("links");
        desk.newer();
        let outside = desk.0.join("outside");
        let link = |at: PathBuf| {
            let made = std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .arg(at)
                .arg(&outside)
                .output()
                .unwrap();
            assert!(made.status.success());
        };
        fs::create_dir(&outside).unwrap();
        for f in ALL {
            let file = fs::File::create(outside.join(f)).unwrap();
            file.set_modified(SystemTime::now() - DAY * 9).unwrap();
        }
        // In place of a folder, and inside of one.
        link(desk.updates().join("61-0"));
        let holder = desk.stage("62-0", &ALL, 9);
        link(holder.join("new.exe"));
        assert_eq!(desk.tidy(), Tidied::default());
        // In place of the whole place.
        let far = desk.0.join("far");
        fs::create_dir(outside.join("63-0")).unwrap();
        fs::write(outside.join("63-0").join("new.msi"), "").unwrap();
        link(far.clone());
        let later = SystemTime::now() + DAY * 9;
        assert_eq!(tidy(&far, later, &|_| false), Tidied::default());
        assert_eq!(count(&outside), ALL.len() + 1);
        for at in [far, desk.updates().join("61-0"), holder.join("new.exe")] {
            fs::remove_dir(at).unwrap();
        }
    }
}
