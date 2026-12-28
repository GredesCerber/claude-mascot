//! Putting a new version in place of the running one.
//!
//! The new file is written into the folder of the old one, checked there, run
//! once to ask for its version, and then takes the old name in one step. So
//! there is always a whole program under that name. The old one stays beside it
//! as `claude-mascot.previous`.
use crate::update::{AssetKind, StagedUpdate, MAX_EXECUTABLE_SIZE};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub(super) const NEW: &str = ".claude-mascot.new";
pub(super) const PREVIOUS: &str = "claude-mascot.previous";
/// There while a new version has not yet run for a while: "0" before its first
/// start, "1" after it.
pub(super) const TRIAL: &str = ".claude-mascot.trial";
/// The version that did not work here. It is offered, but not taken unasked.
pub(super) const FAILED: &str = ".claude-mascot.failed";

/// Where the program lies. Once its file has been replaced, the system only
/// knows a path that does not exist.
pub fn program() -> Result<PathBuf, String> {
    static PROGRAM: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| std::env::current_exe().map_err(|e| e.to_string()))
        .clone()
}

/// At the very start of the pets. If the new version has been started before
/// and did not get far, the old one comes back and starts instead. The file that
/// it returns is held for as long as this copy runs: another start meanwhile is
/// no second try.
pub fn begin() -> Option<File> {
    let program = program().ok()?;
    let trial = program.with_file_name(TRIAL);
    // What others may have put there or changed is none of this program's.
    // SAFETY: no arguments, always succeeds.
    let user = unsafe { libc::geteuid() };
    let own = |path: &Path| owned_by(path, user).is_ok();
    // The mark is written as the system does by default, on many with rights for
    // the group. It chooses only between two programs of the user's own.
    let marked = fs::symlink_metadata(&trial)
        .is_ok_and(|m| m.is_file() && m.uid() == user && m.mode() & 0o002 == 0);
    if !own(&program) || !marked {
        return None;
    }
    // Some file systems lock only what may be written.
    let held = File::options().read(true).write(true).open(&trial).ok()?;
    if matches!(held.try_lock(), Err(fs::TryLockError::WouldBlock)) {
        return None;
    }
    match fs::read_to_string(&trial).as_deref() {
        Ok("0") => {
            let _ = fs::write(&trial, "1");
        }
        Ok(_) if own(&program.with_file_name(PREVIOUS)) => {
            let _ = fs::remove_file(&trial);
            note_failure(&program, env!("CARGO_PKG_VERSION"));
            if put_back(&program).is_ok() {
                // Does not return if it works.
                let _ = Command::new(&program)
                    .args(std::env::args_os().skip(1))
                    .exec();
            }
        }
        _ => {}
    }
    Some(held)
}

/// This start was none: another copy runs already.
pub fn not_tried(trial: Option<File>) {
    if let Some(mut trial) = trial {
        // Instead of the "1" of `begin`. If the file is gone, nobody reads it.
        let _ = trial.write_all(b"0");
    }
}

/// The pets have lived for a while: a new version has passed its trial.
pub fn settled() {
    let Ok(program) = program() else { return };
    if fs::remove_file(program.with_file_name(TRIAL)).is_ok() {
        let _ = fs::remove_file(program.with_file_name(FAILED));
    }
}

fn note_failure(program: &Path, version: &str) {
    let _ = fs::write(program.with_file_name(FAILED), version);
}

/// Only a copy that belongs to the user, in a folder that belongs to the user,
/// replaces itself. One that a package or an administrator has installed is not
/// touched.
pub fn possible() -> Result<(), String> {
    if !cfg!(target_arch = "x86_64") {
        return Err("There are no ready versions for this processor".into());
    }
    let program = program()?;
    let same = |a: &fs::Metadata, b: &fs::Metadata| (a.dev(), a.ino()) == (b.dev(), b.ino());
    let replaced = !matches!(
        (fs::metadata("/proc/self/exe"), fs::metadata(&program)),
        (Ok(running), Ok(there)) if same(&running, &there)
    );
    if replaced {
        return Err("There is another version on the disk already. Start the pets again".into());
    }
    // SAFETY: no arguments, always succeeds.
    owned_by(&program, unsafe { libc::geteuid() })
}

fn owned_by(program: &Path, user: u32) -> Result<(), String> {
    if user == 0 {
        return Err("The program does not update itself as root".into());
    }
    let folder = program.parent().ok_or("The program has no folder")?;
    let own = |path: &Path, kind: fn(&fs::Metadata) -> bool| {
        fs::symlink_metadata(path)
            .is_ok_and(|m| kind(&m) && m.uid() == user && m.mode() & 0o022 == 0)
    };
    // A folder that others may write to is fine for nobody.
    if own(folder, fs::Metadata::is_dir) && own(program, fs::Metadata::is_file) {
        Ok(())
    } else {
        Err("This copy was not installed by you alone, so it does not replace itself".into())
    }
}

/// Write the new version beside the running one and check it there.
pub(crate) fn stage(bytes: &[u8], sha256: &str, version: &str) -> Result<PathBuf, String> {
    let program = program()?;
    let folder = program.parent().ok_or("The program has no folder")?;
    stage_in(folder, bytes, sha256, version)
}

fn stage_in(folder: &Path, bytes: &[u8], sha256: &str, version: &str) -> Result<PathBuf, String> {
    if !is_program(bytes) {
        return Err("The download is no program for this computer".into());
    }
    let staged = folder.join(NEW);
    // What an earlier try has left; the name belongs to this program.
    let _ = fs::remove_file(&staged);
    let checked = write(&staged, bytes)
        .and_then(|()| verify(&staged, sha256))
        .and_then(|()| introduce(&staged, version).inspect_err(|_| note_failure(&staged, version)));
    match checked {
        Ok(()) => Ok(staged),
        Err(error) => {
            let _ = fs::remove_file(&staged);
            Err(error)
        }
    }
}

/// An ELF file of 64 bits for x86-64.
fn is_program(bytes: &[u8]) -> bool {
    bytes.len() > 64 && bytes.starts_with(b"\x7fELF\x02\x01") && bytes[18..20] == [0x3e, 0]
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("Could not write the new version: {e}");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o755)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(failed)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(failed)
}

/// Read again from the disk: that is what is going to run.
fn verify(path: &Path, sha256: &str) -> Result<(), String> {
    let mut bytes = Vec::new();
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .and_then(|file| file.take(MAX_EXECUTABLE_SIZE + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("Could not read the new version: {e}"))?;
    if format!("{:x}", Sha256::digest(&bytes)).eq_ignore_ascii_case(sha256) {
        Ok(())
    } else {
        Err("The new version is not what GitHub has announced (SHA-256)".into())
    }
}

/// It has to start on this system and to be what it says.
fn introduce(path: &Path, version: &str) -> Result<(), String> {
    let mut child = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("The new version does not start here: {e}"))?;
    let started = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if started.elapsed() < Duration::from_secs(10) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let mut said = String::new();
    if let Some(out) = child.stdout.take() {
        let _ = out.take(200).read_to_string(&mut said);
    }
    if ended && said.trim() == format!("claude-mascot {version}") {
        Ok(())
    } else {
        Err("The new version does not work on this system".into())
    }
}

/// Take the place of the running program and start again. On `Ok` the caller
/// has to end at once.
pub fn schedule(staged: &StagedUpdate, target: &Path, args: &[String]) -> Result<(), String> {
    possible()?;
    if staged.kind != AssetKind::Linux {
        return Err("Update package type does not match this installation".into());
    }
    if program()? != target {
        return Err("Only the running program is replaced".into());
    }
    verify(&staged.executable, &staged.sha256)?;
    let trial = target.with_file_name(TRIAL);
    fs::write(&trial, "0").map_err(|e| format!("Could not write beside the program: {e}"))?;
    if let Err(error) = replace(&staged.executable, target) {
        let _ = fs::remove_file(&trial);
        return Err(error);
    }
    let started = Command::new(target)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|e| e.to_string())
        .and_then(|mut child| {
            // It waits for this copy to end. If it is gone before that, it
            // could not even begin.
            let since = Instant::now();
            while since.elapsed() < Duration::from_millis(600) {
                match child.try_wait() {
                    Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                    Ok(Some(status)) => return Err(format!("it ended at once ({status})")),
                    Err(error) => return Err(error.to_string()),
                }
            }
            Ok(())
        });
    started.map_err(|error| {
        let back = put_back(target);
        let _ = fs::remove_file(&trial);
        note_failure(target, &staged.version);
        format!(
            "The new version did not start: {error}. {}",
            back.map_or_else(|e| e, |()| "The old one is back in its place".into())
        )
    })
}

fn replace(new: &Path, target: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("Could not put the new version in place: {e}");
    let folder = target.parent().ok_or("The program has no folder")?;
    let previous = folder.join(PREVIOUS);
    // A second name for the old file first, so that no moment is without one.
    let _ = fs::remove_file(&previous);
    fs::hard_link(target, &previous)
        .or_else(|_| fs::copy(target, &previous).map(drop))
        .map_err(failed)?;
    fs::rename(new, target).map_err(failed)?;
    // The names go to the disk as well, or a power cut could undo them. Not
    // every file system can do that, and the new version is in place anyway.
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}

fn put_back(target: &Path) -> Result<(), String> {
    let previous = target.with_file_name(PREVIOUS);
    fs::rename(previous, target).map_err(|e| format!("Could not bring the old one back: {e}"))
}

/// An update that did not work, in the form in which an MSI on Windows leaves
/// its result.
pub fn last_msi_result() -> Option<serde_json::Value> {
    let version = fs::read_to_string(program().ok()?.with_file_name(FAILED)).ok()?;
    let version = semver::Version::parse(version.trim()).ok()?;
    Some(serde_json::json!({ "ok": false, "version": version.to_string() }))
}

pub fn failed_version(result: Option<&serde_json::Value>) -> Option<&str> {
    result?["version"].as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("mascot-update-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The test itself is a program for this computer, but not this one.
    fn some_program() -> Vec<u8> {
        fs::read("/bin/true").unwrap()
    }

    #[test]
    fn nothing_wrong_is_left_beside_the_program() {
        let folder = Folder::new("stage");
        let program = some_program();
        let hash = format!("{:x}", Sha256::digest(&program));
        let refused = |bytes: &[u8], hash: &str| {
            let error = stage_in(&folder.0, bytes, hash, "9.9.9").unwrap_err();
            assert!(!folder.0.join(NEW).exists(), "{error}");
            error
        };
        assert!(refused(b"MZ, a program for Windows", &hash).contains("no program"));
        assert!(refused(&program, &"0".repeat(64)).contains("SHA-256"));
        // It starts, but it is no mascot of this version.
        assert!(!folder.0.join(FAILED).exists());
        assert!(refused(&program, &hash).contains("does not work"));
        // This one is not tried again unasked.
        let failed = fs::read_to_string(folder.0.join(FAILED)).unwrap();
        assert_eq!(failed, "9.9.9");
    }

    #[test]
    fn a_link_in_place_of_the_new_file_is_not_followed() {
        let folder = Folder::new("link");
        let elsewhere = folder.0.join("elsewhere");
        fs::write(&elsewhere, "mine").unwrap();
        let new = folder.0.join(NEW);
        std::os::unix::fs::symlink(&elsewhere, &new).unwrap();
        assert!(write(&new, b"new").is_err());
        assert_eq!(fs::read(&elsewhere).unwrap(), b"mine");
        assert!(verify(&new, "").is_err());
    }

    #[test]
    fn the_old_version_stays_and_can_come_back() {
        let folder = Folder::new("replace");
        let (target, new) = (folder.0.join("claude-mascot"), folder.0.join(NEW));
        for (old, fresh) in [("one", "two"), ("two", "three")] {
            fs::write(&target, old).unwrap();
            fs::write(&new, fresh).unwrap();
            replace(&new, &target).unwrap();
            assert_eq!(fs::read_to_string(&target).unwrap(), fresh);
            assert_eq!(
                fs::read_to_string(folder.0.join(PREVIOUS)).unwrap(),
                old,
                "the one before"
            );
            assert!(!new.exists());
        }
        put_back(&target).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "two");
    }

    #[test]
    fn only_a_copy_of_ones_own_is_replaced() {
        let folder = Folder::new("owner");
        let program = folder.0.join("claude-mascot");
        fs::write(&program, "x").unwrap();
        let me = fs::metadata(&program).unwrap().uid();
        let user = if me == 0 { 1000 } else { me };
        if me != 0 {
            assert!(owned_by(&program, me).is_ok());
            // Others could exchange the file.
            fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o777)).unwrap();
            assert!(owned_by(&program, me).is_err());
        }
        assert!(owned_by(&program, 0).is_err(), "never as root");
        assert!(owned_by(Path::new("/bin/true"), user).is_err());
        assert!(owned_by(&folder.0.join("missing"), user).is_err());
    }
}
