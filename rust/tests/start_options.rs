//! The program itself, started with a settings folder of its own.
use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("mascot-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(program: &Path, home: &Path) -> Command {
    let mut command = Command::new(program);
    for name in ["HOME", "LOCALAPPDATA", "XDG_CONFIG_HOME"] {
        command.env(name, home);
    }
    command
}

const PROGRAM: &str = env!("CARGO_BIN_EXE_claude-mascot");

/// An output that nobody reads.
fn nobody() -> std::io::PipeWriter {
    std::io::pipe().unwrap().1
}

/// Nobody reads what the program prints: the standard library panics then.
#[test]
fn a_panic_leaves_its_message_and_place() {
    let folder = Folder::new("panic");
    let status = start(Path::new(PROGRAM), &folder.0)
        .arg("--version")
        .stdout(nobody())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!status.success());
    let log = folder.0.join("claude-mascot-rust/last-error.log");
    let said = std::fs::read_to_string(log).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let head = format!("Claude Mascot {version} panicked at std/src/io/stdio.rs:");
    assert!(said.starts_with(&head), "{said}");
    assert!(said.contains("\nfailed printing to stdout"), "{said}");
}

/// Without a plan file this option ends with an error, on Windows without a
/// window that waits for a click.
#[test]
fn an_error_that_nobody_reads_is_still_in_the_file() {
    let folder = Folder::new("unread");
    let status = start(Path::new(PROGRAM), &folder.0)
        .arg("--apply-update")
        .stderr(nobody())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1), "an error, no crash");
    let log = folder.0.join("claude-mascot-rust/last-error.log");
    let said = std::fs::read_to_string(log).unwrap();
    assert!(said.contains("--apply-update"), "{said}");
}

/// Started from a menu it shows the error, or says it once more without a screen.
#[cfg(target_os = "linux")]
#[test]
fn a_start_without_a_screen_that_nobody_reads_is_an_error() {
    let folder = Folder::new("no-screen");
    let status = start(Path::new(PROGRAM), &folder.0)
        .env("XDG_RUNTIME_DIR", &folder.0)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stderr(nobody())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1), "an error, no crash");
}

/// Not for root: the program refuses to be installed or removed by root.
#[cfg(target_os = "linux")]
#[test]
fn an_installation_that_nobody_reads_is_done() {
    let folder = Folder::new("installation");
    let status = start(Path::new(PROGRAM), &folder.0)
        // Never the program or the pets of the user who runs this test.
        .env("XDG_DATA_HOME", folder.0.join("data"))
        .env("XDG_RUNTIME_DIR", &folder.0)
        .arg("--install")
        .stdout(nobody())
        .status()
        .unwrap();
    assert!(status.success());
    assert!(folder.0.join("data/claude-mascot/claude-mascot").is_file());
    let log = folder.0.join("claude-mascot-rust/last-error.log");
    assert!(!log.exists());
}

/// Not for root: the program refuses to be installed or removed by root.
#[cfg(target_os = "linux")]
#[test]
fn a_removal_that_nobody_reads_leaves_no_file() {
    let folder = Folder::new("removal");
    let settings = folder.0.join("claude-mascot-rust");
    std::fs::create_dir(&settings).unwrap();
    for name in ["settings.json", "last-error.log"] {
        std::fs::write(settings.join(name), "{}").unwrap();
    }
    let status = start(Path::new(PROGRAM), &folder.0)
        // Never the program or the pets of the user who runs this test.
        .env("XDG_DATA_HOME", folder.0.join("data"))
        .env("XDG_RUNTIME_DIR", &folder.0)
        .args(["--uninstall", "--remove-settings"])
        .stdout(nobody())
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(std::fs::read_dir(&settings).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_may_have_any_name() {
    use std::os::unix::ffi::OsStrExt;
    let folder = Folder::new("names");
    let named = |name: &[u8]| folder.0.join(std::ffi::OsStr::from_bytes(name));
    let trace = named(b"trace-\xfe.json");
    let done = start(Path::new(PROGRAM), &folder.0)
        .arg("--config")
        .arg(named(b"profile-\xff.json"))
        .args(["--headless", "--trace"])
        .arg(&trace)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
    assert!(trace.is_file());
    let odd = start(Path::new(PROGRAM), &folder.0)
        .arg(named(b"--\xff").file_name().unwrap())
        .output()
        .unwrap();
    assert_eq!(odd.status.code(), Some(1), "an error, no crash");
}

/// Two starts of a new version end before there is a pet.
#[cfg(target_os = "linux")]
#[test]
fn a_new_version_that_finds_no_screen_gives_way_to_the_old_one() {
    let folder = Folder::new("trial");
    let beside = |name: &str| folder.0.join(name);
    let program = beside("claude-mascot");
    std::fs::copy(PROGRAM, &program).unwrap();
    std::fs::copy("/bin/true", beside("claude-mascot.previous")).unwrap();
    std::fs::write(beside(".claude-mascot.trial"), "0").unwrap();
    let run = || {
        start(&program, &folder.0)
            .args(["--pets", "1"])
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .status()
            .unwrap()
    };
    assert!(!run().success());
    assert!(run().success(), "the old one has started");
    assert_eq!(
        std::fs::read(&program).unwrap(),
        std::fs::read("/bin/true").unwrap()
    );
    assert!(!beside(".claude-mascot.trial").exists());
}

/// Files that others may have put there or changed are not taken for the old
/// version.
#[cfg(target_os = "linux")]
#[test]
fn only_files_of_ones_own_come_back() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode: u32| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    // The folder, the program, the mark of the trial, the old version.
    for (case, modes) in [
        [0o777, 0o755, 0o644, 0o755],
        [0o755, 0o755, 0o666, 0o755],
        [0o755, 0o755, 0o644, 0o777],
        // The mark as Ubuntu lets it be written: this one is the user's own.
        [0o755, 0o755, 0o664, 0o755],
    ]
    .into_iter()
    .enumerate()
    {
        let folder = Folder::new(&format!("own-{case}"));
        let beside = |name: &str| folder.0.join(name);
        let program = beside("claude-mascot");
        std::fs::copy(PROGRAM, &program).unwrap();
        std::fs::copy("/bin/true", beside("claude-mascot.previous")).unwrap();
        std::fs::write(beside(".claude-mascot.trial"), "1").unwrap();
        mode(&program, modes[1]);
        mode(&beside(".claude-mascot.trial"), modes[2]);
        mode(&beside("claude-mascot.previous"), modes[3]);
        mode(&folder.0, modes[0]);
        let own = modes[2] == 0o664;
        let before = std::fs::metadata(&program).unwrap().len();
        let status = start(&program, &folder.0)
            .args(["--pets", "1"])
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .status()
            .unwrap();
        assert_eq!(status.success(), own, "case {case}: what has started");
        let same = std::fs::metadata(&program).unwrap().len() == before;
        assert_eq!(same, !own, "case {case}");
        assert_eq!(beside("claude-mascot.previous").exists(), !own);
    }
}

/// Asks for a game and for another setting, so that the settings are saved.
#[cfg(windows)]
#[test]
fn a_game_on_request_changes_no_setting() {
    use claude_mascot::{menu::command, settings::Settings};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetWindowThreadProcessId, PostMessageW, WM_COMMAND,
    };
    let folder = Folder::new("asked");
    let config = folder.0.join("settings.json");
    let mut settings = Settings {
        social_enabled: false,
        ..Settings::default()
    };
    settings.frequencies.social = 75;
    settings.save(&config).unwrap();
    let mut child = start(Path::new(PROGRAM), &folder.0)
        .args(["--smoke-test", "6", "--pets", "2", "--config"])
        .arg(&config)
        .spawn()
        .unwrap();
    let title: Vec<u16> = "Claude Mascot Rust\0".encode_utf16().collect();
    let mut asked = false;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        let mut window = null_mut();
        while !asked {
            // SAFETY: the title ends with a zero; menu commands go to the child only.
            unsafe {
                window = FindWindowExW(null_mut(), window, null(), title.as_ptr());
                if window.is_null() {
                    break;
                }
                let mut process = 0;
                GetWindowThreadProcessId(window, &mut process);
                if process == child.id() {
                    for id in [command::PLAY_TOWER, command::TOGGLE_BUBBLES] {
                        assert_ne!(PostMessageW(window, WM_COMMAND, id.into(), 0), 0);
                    }
                    asked = true;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(status.success());
    let saved = Settings::load(&config).unwrap();
    assert!(
        asked && !saved.show_bubbles,
        "it has not heard the commands"
    );
    assert!(!saved.social_enabled);
    assert_eq!(saved.frequencies.social, 75);
}
