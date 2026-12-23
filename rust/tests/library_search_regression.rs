//! A file beside the program that is called like a system library is no part
//! of it. The program lives in Downloads for many.
#![cfg(all(windows, target_env = "msvc"))]
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// Everything that was once loaded from beside the program, and what those
/// load in turn.
const NAMES: [&str; 14] = [
    "bcrypt",
    "bcryptPrimitives",
    "comctl32",
    "comdlg32",
    "dpapi",
    "dwmapi",
    "msasn1",
    "msi",
    "ncrypt",
    "ntasn1",
    "oleacc",
    "uxtheme",
    "version",
    "winhttp",
];

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(name: &str, arguments: &[&str]) -> Output {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetErrorMode(mode: u32) -> u32;
    }
    const FAIL_CRITICAL_ERRORS: u32 = 1;
    // SAFETY: no pointers. Otherwise a bad library opens a dialog and waits.
    unsafe {
        SetErrorMode(FAIL_CRITICAL_ERRORS);
    }
    let folder = std::env::temp_dir().join(format!("mascot-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let folder = Folder(folder);
    let program = folder.0.join("claude-mascot.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_claude-mascot"), &program).unwrap();
    for library in NAMES {
        std::fs::write(folder.0.join(format!("{library}.dll")), "not a library").unwrap();
    }
    Command::new(&program)
        .args(arguments)
        .env("LOCALAPPDATA", &folder.0)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn starts_beside_files_called_like_libraries() {
    let run = run("libraries", &["--help"]);
    assert_eq!(run.status.code(), Some(0), "{:x?}", run.status);
    assert!(String::from_utf8_lossy(&run.stdout).contains("--preview"));
}

#[test]
#[ignore = "asks GitHub"]
fn asks_github_beside_files_called_like_libraries() {
    let folder = std::env::temp_dir().join("mascot-libraries-settings.json");
    std::fs::write(&folder, "{}").unwrap();
    let run = run(
        "libraries-net",
        &["--check-updates", "--config", folder.to_str().unwrap()],
    );
    let _ = std::fs::remove_file(folder);
    let said = String::from_utf8_lossy(&run.stderr).into_owned();
    assert_eq!(run.status.code(), Some(0), "{said}");
}
