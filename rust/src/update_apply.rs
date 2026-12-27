//! Minimal Windows-side updater helper. The old executable never replaces itself:
//! it copies this helper to the private staging directory, starts it, and exits.
#![cfg(windows)]

use crate::update::{AssetKind, StagedUpdate};
#[path = "update_msi.rs"]
mod msi;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, GetLastError, ERROR_INVALID_PARAMETER, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, SYNCHRONIZE,
    },
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
};

const WAIT_LIMIT: Duration = Duration::from_secs(30);
const COPY_BUFFER: usize = 64 * 1024;
const MAX_PLAN_SIZE: u64 = 64 * 1024;
const MAX_EXECUTABLE_SIZE: u64 = 64 * 1024 * 1024;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApplyPlan {
    #[serde(default)]
    pub kind: AssetKind,
    pub executable_sha256: Option<String>,
    pub target: PathBuf,
    pub staged: PathBuf,
    pub sha256: String,
    pub version: String,
    pub parent_pid: u32,
    pub restart_args: Vec<String>,
}

/// Every copy on Windows can be replaced; whether by an EXE or an MSI is another
/// question.
pub fn possible() -> Result<(), String> {
    Ok(())
}

/// Start a copied helper, then let the caller close its windows and exit.
pub fn schedule(
    staged: &StagedUpdate,
    target: &Path,
    restart_args: &[String],
) -> Result<(), String> {
    validate_update_version(&staged.version)?;
    validate_digest(&staged.sha256)?;
    let stage_file = fs::canonicalize(&staged.executable)
        .map_err(|e| format!("Cannot resolve staged update: {e}"))?;
    let stage_dir = stage_file
        .parent()
        .ok_or("Staged update has no parent directory")?
        .to_path_buf();
    let target = absolute_existing_file(target)?;
    ensure_disjoint(&stage_dir, &stage_file, &target)?;
    let running = fs::canonicalize(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| format!("Cannot resolve current executable: {e}"))?;
    if !same_path(&running, &target) {
        return Err("Update target must be the currently running executable".into());
    }

    verify_payload(
        &stage_file,
        &staged.sha256,
        staged.kind,
        &staged.version,
        staged.executable_sha256.as_deref(),
    )?;
    if staged.kind == AssetKind::Msi {
        msi::validate_target(&target)?;
    } else {
        refuse_msi_target(&target)?;
    }

    let helper = stage_dir.join("updater.exe");
    copy_create_new(
        &std::env::current_exe().map_err(|e| e.to_string())?,
        &helper,
        MAX_EXECUTABLE_SIZE,
    )?;
    let plan = ApplyPlan {
        kind: staged.kind,
        executable_sha256: staged.executable_sha256.clone(),
        target,
        staged: stage_file,
        sha256: staged.sha256.to_ascii_lowercase(),
        version: staged.version.clone(),
        parent_pid: std::process::id(),
        restart_args: restart_args.to_vec(),
    };
    let plan_path = unique_path(&stage_dir, "update-plan", "json");
    if let Err(e) = write_plan_create_new(&plan_path, &plan) {
        let _ = fs::remove_file(&helper);
        return Err(e);
    }

    let system = msi::system_directory()?;
    let mut command = Command::new(&helper);
    command
        .arg("--apply-update")
        .arg(&plan_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir(system);
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            let _ = fs::remove_file(&plan_path);
            let _ = fs::remove_file(&helper);
            return Err(format!("Cannot start update helper: {e}"));
        }
    };
    let ready = stage_dir.join("update-ready");
    let started = Instant::now();
    loop {
        if fs::read(&ready).is_ok_and(|b| b == std::process::id().to_le_bytes()) {
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(_)) => {
                return Err(
                    "Update helper failed before confirming readiness; current app remains running"
                        .into(),
                )
            }
            Ok(None) => {}
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Cannot inspect update helper: {error}"));
            }
        }
        if started.elapsed() >= Duration::from_secs(5) {
            // Parent is still alive, so installation cannot have started yet.
            // Do not leave a late helper waiting to install on a later quit.
            let _ = child.kill();
            let _ = child.wait();
            return Err(
                "Update helper did not confirm readiness; current app remains running".into(),
            );
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Validate and apply a plan. Called by the copied helper before normal startup.
pub fn apply(plan_path: &Path) -> Result<(), String> {
    let result = apply_inner(plan_path);
    if let Err(error) = &result {
        if let Ok(helper) = std::env::current_exe() {
            if let Some(stage_dir) = helper.parent() {
                let log = stage_dir.join("update-error.log");
                if let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(log) {
                    let _ = writeln!(file, "{error}");
                    let _ = file.sync_all();
                }
            }
        }
    }
    result
}

fn apply_inner(plan_path: &Path) -> Result<(), String> {
    let helper = fs::canonicalize(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| format!("Cannot resolve update helper: {e}"))?;
    let plan_path =
        fs::canonicalize(plan_path).map_err(|e| format!("Cannot resolve update plan: {e}"))?;
    let stage_dir = helper
        .parent()
        .ok_or("Update helper has no parent directory")?
        .to_path_buf();
    let plan_len = fs::metadata(&plan_path)
        .map_err(|e| format!("Cannot inspect update plan: {e}"))?
        .len();
    if plan_len > MAX_PLAN_SIZE {
        return Err("Update plan exceeds 64 KiB".into());
    }
    let mut plan_file =
        File::open(&plan_path).map_err(|e| format!("Cannot read update plan: {e}"))?;
    let mut plan_bytes = Vec::with_capacity(plan_len as usize);
    std::io::Read::by_ref(&mut plan_file)
        .take(MAX_PLAN_SIZE + 1)
        .read_to_end(&mut plan_bytes)
        .map_err(|e| format!("Cannot read update plan: {e}"))?;
    if plan_bytes.len() as u64 > MAX_PLAN_SIZE {
        return Err("Update plan exceeds 64 KiB".into());
    }
    let plan: ApplyPlan =
        serde_json::from_slice(&plan_bytes).map_err(|e| format!("Invalid update plan: {e}"))?;
    validate_digest(&plan.sha256)?;
    validate_update_version(&plan.version)?;
    if plan.version.trim().is_empty() || plan.version.len() > 128 {
        return Err("Update version metadata is invalid".into());
    }
    let target = absolute_existing_file(&plan.target)?;
    if plan.kind == AssetKind::Msi {
        msi::validate_target(&target)?;
    } else {
        refuse_msi_target(&target)?;
    }
    let staged =
        fs::canonicalize(&plan.staged).map_err(|e| format!("Cannot resolve staged update: {e}"))?;
    validate_layout(&helper, &plan_path, &stage_dir, &staged, &target)?;
    use std::os::windows::fs::OpenOptionsExt;
    let _msi_lock = if plan.kind == AssetKind::Msi {
        Some(
            OpenOptions::new()
                .read(true)
                .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
                .open(&staged)
                .map_err(|e| format!("Cannot lock staged MSI: {e}"))?,
        )
    } else {
        None
    };
    verify_payload(
        &staged,
        &plan.sha256,
        plan.kind,
        &plan.version,
        plan.executable_sha256.as_deref(),
    )?;

    // Whatever can fail does so before the word is given: after it the old
    // program quits, and nobody else would start it again.
    let parent = Parent::open(plan.parent_pid, &target)?;
    let old_sha256 = hash_file(&target)?;
    let ready_path = stage_dir.join("update-ready");
    let mut ready = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(ready_path)
        .map_err(|e| e.to_string())?;
    ready
        .write_all(&plan.parent_pid.to_le_bytes())
        .and_then(|_| ready.sync_all())
        .map_err(|e| e.to_string())?;
    if let Err(error) = parent.wait_for_exit() {
        if plan.kind == AssetKind::Msi {
            msi::note_result(&target, &plan.version, Some(&error));
        }
        return Err(error);
    }
    if plan.kind == AssetKind::Msi {
        return msi::install_and_restart(&plan, &staged, &target, &old_sha256);
    }
    // Two copies of the program may each have begun an update. The slower one
    // must not put its version, perhaps an older one, over that of the other.
    if !hash_file(&target).is_ok_and(|hash| hash == old_sha256) {
        // The other one may be between its two renames just now.
        for _ in 0..20 {
            if launch(&target, &plan.restart_args).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        return Err("The program has been replaced meanwhile".into());
    }
    let replacement = match replace_transaction(&staged, &target, &plan.sha256) {
        Ok(replacement) => replacement,
        Err(error) => {
            let resumed = if hash_file(&target).is_ok_and(|hash| hash == old_sha256) {
                launch(&target, &plan.restart_args)
                    .map_err(|e| format!("; could not relaunch previous executable: {e}"))
            } else {
                Err("; previous executable is unavailable at its original path".into())
            };
            return match resumed {
                Ok(()) => Err(format!("{error}; previous executable restarted")),
                Err(resume_error) => Err(format!("{error}{resume_error}")),
            };
        }
    };
    match start_updated(&target, &plan.restart_args) {
        Ok(()) => Ok(()),
        Err(start_error) => match rollback(&target, &replacement.backup, &plan.sha256) {
            Ok(()) => {
                let _ = launch(&target, &plan.restart_args);
                Err(format!("Cannot start updated app ({start_error}); restored previous executable"))
            }
            Err(rollback_error) => Err(format!(
                "Cannot start updated app ({start_error}); rollback failed ({rollback_error}); previous executable remains at {}",
                replacement.backup.display()
            )),
        },
    }
}

struct Replacement {
    backup: PathBuf,
}

fn validate_update_version(version: &str) -> Result<(), String> {
    let next = semver::Version::parse(version).map_err(|_| "Invalid update version")?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|_| "Invalid application version")?;
    if next <= current || !next.pre.is_empty() || !next.build.is_empty() {
        return Err("Update helper accepts only newer stable versions".into());
    }
    Ok(())
}

/// The version whose installation has failed last. It is worth a question
/// before the pets are sent away for it once more.
pub fn failed_version(result: Option<&serde_json::Value>) -> Option<&str> {
    result
        .filter(|r| r["ok"].as_bool() != Some(true))
        .and_then(|r| r["version"].as_str())
        // It runs: Windows has finished the installation at a restart.
        .filter(|version| *version != env!("CARGO_PKG_VERSION"))
}

pub fn last_msi_result() -> Option<serde_json::Value> {
    use std::io::Read;
    let exe = std::env::current_exe().ok()?;
    let file = File::open(exe.parent()?.join("update-result.json")).ok()?;
    let mut bytes = Vec::new();
    file.take(16385).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 16384 {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

/// Copy beside the target, keep a copy of the old file, then put the new one in
/// its place in one step: at no moment is there no program at `target`. Only
/// if that is refused, as for a file that runs in another session, are the two
/// renamed one after the other.
fn replace_transaction(
    staged: &Path,
    target: &Path,
    expected_sha256: &str,
) -> Result<Replacement, String> {
    replace_in_steps(staged, target, expected_sha256, &mut || {})
}

/// `pause` runs between the steps, where a power cut would hit.
fn replace_in_steps(
    staged: &Path,
    target: &Path,
    expected_sha256: &str,
    pause: &mut dyn FnMut(),
) -> Result<Replacement, String> {
    let parent = target
        .parent()
        .ok_or("Target executable has no parent directory")?;
    let temp = unique_path(parent, "mascot-new", "exe");
    copy_create_new(staged, &temp, MAX_EXECUTABLE_SIZE)?;
    pause();
    if let Err(error) = verify_staged(&temp, expected_sha256) {
        let _ = fs::remove_file(&temp);
        return Err(format!("Copied update failed verification: {error}"));
    }

    let mut backup = unique_path(parent, "mascot-backup", "exe");
    let kept = copy_create_new(target, &backup, MAX_EXECUTABLE_SIZE).and_then(|()| {
        if hash_file(&backup)? == hash_file(target)? {
            Ok(())
        } else {
            Err("the copy differs".into())
        }
    });
    pause();
    if let Err(e) = kept {
        let _ = fs::remove_file(&temp);
        let _ = fs::remove_file(&backup);
        return Err(format!("Cannot preserve current executable: {e}"));
    }
    if let Err(refused) = move_over(&temp, target) {
        // Something may still hold the copy, a virus scanner for one: another
        // name, then.
        let _ = fs::remove_file(&backup);
        backup = unique_path(parent, "mascot-backup", "exe");
        if let Err(error) = swap(&temp, target, &backup, pause) {
            let _ = fs::remove_file(&temp);
            return Err(format!("{error} (in one step: {refused})"));
        }
    }
    pause();
    Ok(Replacement { backup })
}

/// A running file can be renamed, but not replaced.
fn swap(temp: &Path, target: &Path, backup: &Path, pause: &mut dyn FnMut()) -> Result<(), String> {
    move_no_replace(target, backup)
        .map_err(|e| format!("Cannot preserve current executable: {e}"))?;
    pause();
    let Err(error) = move_no_replace(temp, target) else {
        return Ok(());
    };
    Err(match move_no_replace(backup, target) {
        Ok(()) => format!("Cannot install staged executable ({error}); previous executable restored"),
        Err(e) => format!("Cannot install staged executable ({error}); automatic rollback failed ({e}); previous executable remains at {}", backup.display()),
    })
}

fn rollback(target: &Path, backup: &Path, installed_sha256: &str) -> Result<(), String> {
    if hash_file(target)? != installed_sha256.to_ascii_lowercase() {
        return Err("target changed after replacement; refusing to remove it".into());
    }
    if move_over(backup, target).is_ok() {
        return Ok(());
    }
    // It still runs, or cannot be replaced for another reason. There has to be a
    // program under this name, also if the backup cannot come back.
    let failed = unique_path(
        target.parent().ok_or("The program has no folder")?,
        "mascot-failed",
        "exe",
    );
    swap(backup, target, &failed, &mut || {})?;
    let _ = fs::remove_file(&failed);
    Ok(())
}

/// The program that waits for the update to begin. Holding it open also keeps
/// Windows from giving its number to another one.
struct Parent(Option<OwnedHandle>);

impl Parent {
    fn open(pid: u32, target: &Path) -> Result<Self, String> {
        if pid == 0 {
            return Err("Update plan has an invalid parent process ID".into());
        }
        let handle =
            unsafe { OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            let error = unsafe { GetLastError() };
            if error == ERROR_INVALID_PARAMETER {
                return Ok(Self(None)); // It has already quit.
            }
            return Err(format!("Cannot inspect update parent process ({error})"));
        }
        let parent = Self(Some(OwnedHandle(handle)));
        // One that has quit has no image, but stays while others hold it.
        if unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0 {
            return Ok(parent);
        }
        if !same_path(&process_image(handle)?, target) {
            return Err("Update parent PID belongs to a different executable".into());
        }
        Ok(parent)
    }

    fn wait_for_exit(self) -> Result<(), String> {
        let Some(OwnedHandle(handle)) = &self.0 else {
            return Ok(());
        };
        match unsafe { WaitForSingleObject(*handle, WAIT_LIMIT.as_millis() as u32) } {
            WAIT_OBJECT_0 => Ok(()),
            WAIT_TIMEOUT => Err("Timed out waiting for the old application to exit".into()),
            other => Err(format!("Waiting for the old application failed ({other})")),
        }
    }
}

struct OwnedHandle(HANDLE);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseHandle(self.0) };
        }
    }
}

fn process_image(process: HANDLE) -> Result<PathBuf, String> {
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len) } == 0 {
        return Err(format!(
            "Cannot read update parent image path ({})",
            unsafe { GetLastError() }
        ));
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
    fs::canonicalize(path).map_err(|e| format!("Cannot resolve update parent image path: {e}"))
}

/// Start the new version and see that it does not end with an error at once.
fn start_updated(target: &Path, args: &[String]) -> Result<(), String> {
    let mut app = spawn(target, args)?;
    let started = Instant::now();
    while started.elapsed() < WAIT_LIMIT {
        match app.try_wait() {
            Ok(Some(status)) if !status.success() => return Err(format!("it ended with {status}")),
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            // Quit by the user, or nothing is known about it.
            _ => break,
        }
    }
    Ok(())
}

fn launch(target: &Path, args: &[String]) -> Result<(), String> {
    spawn(target, args).map(drop)
}

fn spawn(target: &Path, args: &[String]) -> Result<Child, String> {
    let mut command = Command::new(target);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // The helper runs from its own folder, which is to be deleted later.
    if let Some(home) = target.parent() {
        command.current_dir(msi::installer_argument(home));
    }
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
        .spawn()
        .map_err(|e| format!("process launch failed: {e}"))
}

fn absolute_existing_file(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err("Executable path must be absolute".into());
    }
    let resolved =
        fs::canonicalize(path).map_err(|e| format!("Cannot resolve executable path: {e}"))?;
    if !resolved.is_file()
        || !resolved
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    {
        return Err("Executable target must be an existing .exe file".into());
    }
    Ok(resolved)
}

fn ensure_disjoint(stage_dir: &Path, staged: &Path, target: &Path) -> Result<(), String> {
    if same_path(stage_dir, target)
        || same_path(staged, target)
        || same_path(&stage_dir.join("updater.exe"), target)
    {
        return Err("Update target must be separate from the staging files".into());
    }
    Ok(())
}

fn refuse_msi_target(target: &Path) -> Result<(), String> {
    let marker = target
        .parent()
        .ok_or("Executable target has no parent directory")?
        .join("install-mode-msi.marker");
    if marker.is_file() {
        Err("Update target is owned by Windows Installer".into())
    } else {
        Ok(())
    }
}

fn validate_layout(
    helper: &Path,
    plan: &Path,
    stage_dir: &Path,
    staged: &Path,
    target: &Path,
) -> Result<(), String> {
    if !same_path(
        plan.parent().ok_or("Update plan has no parent directory")?,
        stage_dir,
    ) {
        return Err("Update plan must be inside the helper's staging directory".into());
    }
    if !same_path(helper, &stage_dir.join("updater.exe")) {
        return Err("Update helper must be updater.exe in the staging directory".into());
    }
    if !same_path(
        staged
            .parent()
            .ok_or("Staged update has no parent directory")?,
        stage_dir,
    ) {
        return Err("Staged update must be in the helper's staging directory".into());
    }
    ensure_disjoint(stage_dir, staged, target)
}

fn same_path(a: &Path, b: &Path) -> bool {
    let left = fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let right = fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    left.to_string_lossy()
        .eq_ignore_ascii_case(&right.to_string_lossy())
}

fn validate_digest(digest: &str) -> Result<(), String> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Update SHA-256 must be 64 hexadecimal characters".into());
    }
    Ok(())
}

fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; COPY_BUFFER];
    loop {
        let count = file.read(&mut buf).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        hasher.update(&buf[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn verify_pe(path: &Path) -> Result<(), String> {
    use std::io::{Seek, SeekFrom};
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let file_len = file.metadata().map_err(|e| e.to_string())?.len();
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos)
        .map_err(|_| "Staged file is not a valid Windows executable".to_string())?;
    if &dos[..2] != b"MZ" {
        return Err("Staged file is not a Windows PE executable".into());
    }
    let pe_offset = u32::from_le_bytes(dos[60..64].try_into().unwrap()) as u64;
    if pe_offset < 64 || pe_offset.checked_add(24).is_none_or(|end| end > file_len) {
        return Err("Staged file has an invalid PE header offset".into());
    }
    file.seek(SeekFrom::Start(pe_offset))
        .map_err(|e| e.to_string())?;
    let mut coff = [0u8; 6];
    file.read_exact(&mut coff)
        .map_err(|_| "Staged file has a truncated PE header".to_string())?;
    if &coff[..4] != b"PE\0\0" {
        return Err("Staged file has an invalid PE signature".into());
    }
    if u16::from_le_bytes([coff[4], coff[5]]) != 0x8664 {
        return Err("Staged executable must target Windows x64".into());
    }
    Ok(())
}

fn verify_staged(path: &Path, expected_sha256: &str) -> Result<(), String> {
    verify_payload(path, expected_sha256, AssetKind::Executable, "", None)
}

fn verify_payload(
    path: &Path,
    expected_sha256: &str,
    kind: AssetKind,
    version: &str,
    executable_digest: Option<&str>,
) -> Result<(), String> {
    validate_digest(expected_sha256)?;
    let size = fs::metadata(path)
        .map_err(|e| format!("Cannot inspect staged update: {e}"))?
        .len();
    if size == 0 || size > MAX_EXECUTABLE_SIZE {
        return Err("Staged executable size must be between 1 byte and 64 MiB".into());
    }
    if hash_file(path)? != expected_sha256.to_ascii_lowercase() {
        return Err("Staged update SHA-256 does not match its plan".into());
    }
    if kind == AssetKind::Msi {
        validate_digest(executable_digest.ok_or("MSI update is missing its executable digest")?)?;
        msi::validate_package(path, version)
    } else {
        verify_pe(path)
    }
}

fn unique_path(dir: &Path, prefix: &str, suffix: &str) -> PathBuf {
    loop {
        let n = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let name = format!("{prefix}-{}-{n}.{suffix}", std::process::id());
        let candidate = dir.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
}

fn copy_create_new(source: &Path, destination: &Path, max_bytes: u64) -> Result<(), String> {
    let mut input =
        File::open(source).map_err(|e| format!("Cannot open {}: {e}", source.display()))?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| {
            format!(
                "Cannot create {} without overwriting: {e}",
                destination.display()
            )
        })?;
    let result = (|| {
        let mut buf = [0u8; COPY_BUFFER];
        let mut copied = 0u64;
        loop {
            let count = input.read(&mut buf).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            copied = copied
                .checked_add(count as u64)
                .ok_or_else(|| "File size overflow while copying".to_string())?;
            if copied > max_bytes {
                return Err(format!("File exceeds {max_bytes} byte copy limit"));
            }
            output.write_all(&buf[..count]).map_err(|e| e.to_string())?;
        }
        output.sync_all().map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result.map_err(|e| format!("Cannot copy staged executable: {e}"))
}

fn write_plan_create_new(path: &Path, plan: &ApplyPlan) -> Result<(), String> {
    let data = serde_json::to_vec(plan).map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&data)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Cannot write update plan: {e}"))
}

fn move_no_replace(from: &Path, to: &Path) -> Result<(), String> {
    move_file(from, to, MOVEFILE_WRITE_THROUGH)
}

/// Puts `from` in the place of `to`, a file on the same volume, in one step.
fn move_over(from: &Path, to: &Path) -> Result<(), String> {
    // Windows replaces no file that is marked read-only.
    let old = fs::metadata(to).map_err(|e| e.to_string())?.permissions();
    if old.readonly() {
        let mut open = old.clone();
        #[allow(clippy::permissions_set_readonly_false)] // Windows: one attribute.
        open.set_readonly(false);
        fs::set_permissions(to, open).map_err(|e| e.to_string())?;
    }
    let done = move_file(from, to, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH);
    if done.is_err() && old.readonly() {
        let _ = fs::set_permissions(to, old);
    }
    done
}

fn move_file(from: &Path, to: &Path, how: u32) -> Result<(), String> {
    let from_w = wide(from.as_os_str());
    let to_w = wide(to.as_os_str());
    // SAFETY: both nul-terminated UTF-16 buffers remain alive for the call.
    if unsafe { MoveFileExW(from_w.as_ptr(), to_w.as_ptr(), how) } == 0 {
        return Err(format!(
            "{} -> {} failed ({})",
            from.display(),
            to.display(),
            unsafe { GetLastError() }
        ));
    }
    Ok(())
}

fn wide(value: &OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    value.encode_wide().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(1);

    #[test]
    fn a_failed_version_is_remembered() {
        let result = |ok: bool| serde_json::json!({"ok": ok, "version": "1.2.3"});
        assert_eq!(failed_version(Some(&result(false))), Some("1.2.3"));
        assert_eq!(failed_version(Some(&result(true))), None);
        assert_eq!(failed_version(None), None);
        let own = serde_json::json!({"ok": false, "version": env!("CARGO_PKG_VERSION")});
        assert_eq!(failed_version(Some(&own)), None);
        // As written by earlier versions, or damaged.
        let odd = serde_json::json!({"ok": false, "error": "x"});
        assert_eq!(failed_version(Some(&odd)), None);
    }

    #[test]
    fn helper_refuses_same_old_or_prerelease_versions() {
        assert!(validate_update_version(env!("CARGO_PKG_VERSION")).is_err());
        assert!(validate_update_version("0.0.1").is_err());
        assert!(validate_update_version("99.0.0-beta.1").is_err());
        assert!(validate_update_version("99.0.0").is_ok());
    }

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "mascot-update-test-{}-{}",
                std::process::id(),
                NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .unwrap();
            f.write_all(bytes).unwrap();
            f.sync_all().unwrap();
            path
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn digest_shape_and_pe_are_checked() {
        assert!(validate_digest(&"a".repeat(64)).is_ok());
        assert!(validate_digest("not-a-hash").is_err());
        let f = Fixture::new();
        let pe = f.file("test.exe", &minimal_pe());
        assert!(verify_pe(&pe).is_ok());
        let not_pe = f.file("not.exe", b"not an executable");
        assert!(verify_pe(&not_pe).is_err());
        let mut x86 = minimal_pe();
        x86[68..70].copy_from_slice(&0x014cu16.to_le_bytes());
        let x86 = f.file("x86.exe", &x86);
        assert!(verify_pe(&x86).is_err());
        let correct_hash = hash_file(&pe).unwrap();
        assert!(verify_staged(&pe, &correct_hash).is_ok());
        assert!(verify_staged(&pe, &"0".repeat(64)).is_err());
    }

    #[test]
    fn install_keeps_old_executable_as_unique_backup() {
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        let before_hash = hash_file(&stage).unwrap();
        let installed = replace_transaction(&stage, &target, &before_hash).unwrap();
        assert_eq!(hash_file(&target).unwrap(), before_hash);
        assert_eq!(fs::read(&installed.backup).unwrap(), b"old executable");
        assert!(installed.backup.exists());
    }

    #[test]
    fn a_program_is_in_place_at_every_step() {
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        let new = hash_file(&stage).unwrap();
        let mut steps = 0;
        let done = replace_in_steps(&stage, &target, &new, &mut || {
            steps += 1;
            assert!(target.is_file(), "no program after step {steps}");
        })
        .unwrap();
        assert_eq!(steps, 3);
        assert_eq!(hash_file(&target).unwrap(), new);
        assert_eq!(fs::read(done.backup).unwrap(), b"old executable");
    }

    #[test]
    fn a_target_in_use_is_left_as_it_was() {
        use std::os::windows::fs::OpenOptionsExt;
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        let new = hash_file(&stage).unwrap();
        let held = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&target)
            .unwrap();
        assert!(replace_transaction(&stage, &target, &new).is_err());
        drop(held);
        assert_eq!(fs::read(&target).unwrap(), b"old executable");
        // Neither the new file nor the spare copy stays behind.
        assert_eq!(fs::read_dir(&f.0).unwrap().count(), 2);
    }

    #[test]
    fn a_program_that_still_runs_elsewhere_can_be_replaced() {
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.0.join("app.exe");
        fs::copy(msi::system_directory().unwrap().join("PING.EXE"), &target).unwrap();
        let old = hash_file(&target).unwrap();
        let mut other = Command::new(&target)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let new = hash_file(&stage).unwrap();
        let done = replace_transaction(&stage, &target, &new);
        other.kill().unwrap();
        other.wait().unwrap();
        assert_eq!(hash_file(&target).unwrap(), new);
        assert_eq!(hash_file(&done.unwrap().backup).unwrap(), old);
    }

    #[test]
    fn a_new_version_that_ends_with_an_error_has_not_started() {
        let shell = msi::system_directory().unwrap().join("cmd.exe");
        let run = |command: &str| {
            let args = ["/d", "/c", command].map(String::from);
            start_updated(&shell, &args)
        };
        assert!(run("exit 3").is_err());
        assert!(run("exit 0").is_ok(), "quit by the user, for one");
    }

    #[test]
    fn a_rollback_without_a_backup_leaves_the_program() {
        let f = Fixture::new();
        let target = f.file("app.exe", b"new");
        let installed = hash_file(&target).unwrap();
        assert!(rollback(&target, &f.0.join("missing.exe"), &installed).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"new");
    }

    #[test]
    fn a_rollback_works_while_the_new_version_still_runs() {
        let f = Fixture::new();
        let target = f.0.join("app.exe");
        fs::copy(msi::system_directory().unwrap().join("PING.EXE"), &target).unwrap();
        let installed = hash_file(&target).unwrap();
        let backup = f.file("backup.exe", b"old");
        let mut other = Command::new(&target)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let done = rollback(&target, &backup, &installed);
        other.kill().unwrap();
        other.wait().unwrap();
        done.unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"old");
    }

    /// The helper is a copy of this test program that runs this very test.
    #[test]
    fn a_slow_helper_leaves_a_newer_program_alone() {
        const TEST: &str = "update_apply::tests::a_slow_helper_leaves_a_newer_program_alone";
        let exe = std::env::current_exe().unwrap();
        if exe.ends_with("updater.exe") {
            assert!(apply_inner(&exe.with_file_name("plan.json")).is_err());
            return;
        }
        let f = Fixture::new();
        let stage = f.0.join("stage");
        fs::create_dir(&stage).unwrap();
        let helper = stage.join("updater.exe");
        fs::copy(&exe, &helper).unwrap();
        let target = f.0.join("app.exe");
        fs::copy(msi::system_directory().unwrap().join("PING.EXE"), &target).unwrap();
        // One that starts: else the rollback would hide what has happened.
        let staged = stage.join("new.exe");
        fs::copy(msi::system_directory().unwrap().join("cmd.exe"), &staged).unwrap();
        let mut parent = Command::new(&target)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let plan = ApplyPlan {
            kind: AssetKind::Executable,
            executable_sha256: None,
            target: target.clone(),
            sha256: hash_file(&staged).unwrap(),
            staged,
            version: "99.0.0".into(),
            parent_pid: parent.id(),
            restart_args: ["/d", "/c", "exit 0"].map(String::from).to_vec(),
        };
        write_plan_create_new(&stage.join("plan.json"), &plan).unwrap();
        let mut slow = Command::new(&helper)
            .args([TEST, "--exact"])
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(20);
        while !stage.join("update-ready").exists() && Instant::now() < until {
            thread::sleep(Duration::from_millis(20));
        }
        // Meanwhile another helper has put a newer version there.
        fs::rename(&target, f.0.join("aside.exe")).unwrap();
        fs::write(&target, b"newer").unwrap();
        parent.kill().unwrap();
        parent.wait().unwrap();
        assert!(slow.wait().unwrap().success());
        assert_eq!(fs::read(&target).unwrap(), b"newer");
    }

    #[test]
    fn rename_never_overwrites_existing_destination() {
        let f = Fixture::new();
        let source = f.file("source.bin", b"new");
        let destination = f.file("existing.bin", b"user data");
        assert!(move_no_replace(&source, &destination).is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"user data");
        assert_eq!(fs::read(&source).unwrap(), b"new");
    }

    #[test]
    fn a_read_only_program_can_be_replaced() {
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        let mut mode = fs::metadata(&target).unwrap().permissions();
        mode.set_readonly(true);
        fs::set_permissions(&target, mode).unwrap();
        let new = hash_file(&stage).unwrap();
        replace_transaction(&stage, &target, &new).unwrap();
        assert_eq!(hash_file(&target).unwrap(), new);
    }

    #[test]
    fn a_parent_that_has_quit_is_no_obstacle() {
        let f = Fixture::new();
        let target = f.file("app.exe", b"old executable");
        // The child stays known to Windows for as long as it is held here.
        let mut quit = Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        quit.wait().unwrap();
        let parent = Parent::open(quit.id(), &target).unwrap();
        parent.wait_for_exit().unwrap();
        // One that runs has to be the program that is to be replaced.
        assert!(Parent::open(std::process::id(), &target).is_err());
        assert!(Parent::open(std::process::id(), &std::env::current_exe().unwrap()).is_ok());
    }

    #[test]
    fn staging_and_target_paths_must_be_separate() {
        let f = Fixture::new();
        let stage_dir = f.0.join("stage");
        fs::create_dir(&stage_dir).unwrap();
        let staged = f.file("stage/staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        assert!(ensure_disjoint(&stage_dir, &staged, &target).is_ok());
        assert!(ensure_disjoint(&stage_dir, &staged, &staged).is_err());
        let helper = f.file("stage/updater.exe", b"helper");
        let in_stage_plan = f.file("stage/plan.json", b"{}");
        assert!(validate_layout(&helper, &in_stage_plan, &stage_dir, &staged, &target).is_ok());
        let outside_plan = f.file("outside-plan.json", b"{}");
        assert!(validate_layout(&helper, &outside_plan, &stage_dir, &staged, &target).is_err());
        let outside_helper = f.file("other-updater.exe", b"helper");
        assert!(validate_layout(
            &outside_helper,
            &in_stage_plan,
            &stage_dir,
            &staged,
            &target
        )
        .is_err());
    }

    #[test]
    fn apply_refuses_msi_owned_target() {
        let f = Fixture::new();
        let target = f.file("app.exe", b"installer-owned executable");
        assert!(refuse_msi_target(&target).is_ok());
        f.file("install-mode-msi.marker", b"Managed by Windows Installer.");
        assert!(refuse_msi_target(&target)
            .unwrap_err()
            .contains("owned by Windows Installer"));
        assert_eq!(fs::read(target).unwrap(), b"installer-owned executable");
    }

    #[test]
    fn rollback_restores_previous_executable() {
        let f = Fixture::new();
        let stage = f.file("staged.exe", &minimal_pe());
        let target = f.file("app.exe", b"old executable");
        let staged_hash = hash_file(&stage).unwrap();
        let installed = replace_transaction(&stage, &target, &staged_hash).unwrap();
        rollback(&target, &installed.backup, &staged_hash).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"old executable");
        assert!(!installed.backup.exists());
    }

    fn minimal_pe() -> Vec<u8> {
        let mut b = vec![0u8; 88];
        b[..2].copy_from_slice(b"MZ");
        b[60..64].copy_from_slice(&64u32.to_le_bytes());
        b[64..68].copy_from_slice(b"PE\0\0");
        b[68..70].copy_from_slice(&0x8664u16.to_le_bytes());
        b
    }
}
