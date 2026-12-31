//! `--install` and `--uninstall`: the program puts itself into the home folder
//! of the user, with an entry in the menu of the desktop. No root, no script
//! that has to know where things go.
use super::update_apply::{FAILED, NEW, PREVIOUS, TRIAL};
use crate::settings;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{symlink, DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const PROGRAM: &str = "claude-mascot";
const ICON: &[u8] = include_bytes!("../../assets/claude-icon.png");

/// Where everything goes.
struct Places {
    folder: PathBuf,
    entry: PathBuf,
    /// So that `claude-mascot` works in a terminal.
    link: PathBuf,
}

impl Places {
    fn of_user() -> Result<Self, String> {
        // SAFETY: no arguments, always succeeds.
        if unsafe { libc::geteuid() } == 0 {
            return Err("Do not install the pets as root: they live in your home folder".into());
        }
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())
            .ok_or("There is no home folder")?;
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|data| data.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"));
        Ok(Self::under(&data, &home))
    }

    fn under(data: &Path, home: &Path) -> Self {
        Self {
            folder: data.join(PROGRAM),
            entry: data.join("applications/claude-mascot.desktop"),
            link: home.join(".local/bin").join(PROGRAM),
        }
    }

    fn program(&self) -> PathBuf {
        self.folder.join(PROGRAM)
    }

    fn icon(&self) -> PathBuf {
        self.folder.join("claude-mascot.png")
    }

    fn put(&self, source: &Path) -> Result<(), String> {
        let failed = |what: &Path| {
            let what = what.display().to_string();
            move |e: std::io::Error| format!("Could not write {what}: {e}")
        };
        let program = self.program();
        let entry = entry(&program, &self.icon())?;
        for parent in [&self.folder, &self.entry, &self.link].map(|path| path.parent()) {
            let parent = parent.ok_or("There is no home folder")?;
            fs::create_dir_all(parent).map_err(failed(parent))?;
        }
        match fs::DirBuilder::new().mode(0o755).create(&self.folder) {
            Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => {
                return Err(failed(&self.folder)(e));
            }
            _ => {}
        }
        // Not through a link to somewhere else.
        let facts = fs::symlink_metadata(&self.folder).map_err(failed(&self.folder))?;
        if !facts.is_dir() {
            return Err(format!("{} is no folder", self.folder.display()));
        }
        // Many systems let the group write by default. Then the program would
        // not replace itself, see `update_apply::possible`.
        let mode = facts.permissions().mode() & 0o7755;
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(mode))
            .map_err(failed(&self.folder))?;
        if fs::canonicalize(source).ok() != fs::canonicalize(&program).ok() {
            let bytes = fs::read(source).map_err(|e| e.to_string())?;
            write_whole(&program, &bytes, 0o755).map_err(failed(&program))?;
            let trial = self.folder.join(TRIAL);
            match fs::remove_file(&trial) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("Could not remove {}: {e}", trial.display()));
                }
                _ => {}
            }
        }
        write_whole(&self.icon(), ICON, 0o644).map_err(failed(&self.icon()))?;
        write_whole(&self.entry, entry.as_bytes(), 0o644).map_err(failed(&self.entry))?;
        // A link that leads nowhere is still somebody's.
        if fs::symlink_metadata(&self.link).is_err() || self.link_is_ours() {
            let _ = fs::remove_file(&self.link);
            symlink(&program, &self.link).map_err(failed(&self.link))?;
        }
        Ok(())
    }

    fn link_is_ours(&self) -> bool {
        fs::read_link(&self.link).is_ok_and(|to| to == self.program())
    }

    /// Only what `put` and updates have written; a folder with anything else in
    /// it stays.
    fn clear(&self) -> Result<(), String> {
        // Not through a link to somewhere else, no more than `put`.
        match fs::symlink_metadata(&self.folder) {
            Ok(facts) if !facts.is_dir() => {
                return Err(format!("{} is no folder", self.folder.display()));
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("Could not look at {}: {e}", self.folder.display()));
            }
            _ => {}
        }
        let mut files = vec![
            self.folder.join(NEW),
            self.folder.join(PREVIOUS),
            self.folder.join(TRIAL),
            self.folder.join(FAILED),
            self.icon(),
            self.entry.clone(),
            self.program(),
        ];
        if self.link_is_ours() {
            files.insert(0, self.link.clone());
        }
        for file in files {
            match fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("Could not remove {}: {e}", file.display()));
                }
                _ => {}
            }
        }
        let _ = fs::remove_dir(&self.folder);
        Ok(())
    }
}

/// All of it or nothing: written beside its place and then renamed.
fn write_whole(path: &Path, bytes: &[u8], mode: u32) -> std::io::Result<()> {
    let part = path.with_extension(format!("part-{}", std::process::id()));
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&part)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&part, path));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written
}

fn entry(program: &Path, icon: &Path) -> Result<String, String> {
    let odd = "The path of the home folder is not readable";
    let program = settings::desktop_path(program.to_str().ok_or(odd)?)?;
    let icon = icon
        .to_str()
        .filter(|i| !i.contains(['\n', '\\']))
        .ok_or(odd)?;
    Ok(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Claude Mascot\n\
         Comment=Pixel pets that live on your desktop\n\
         Comment[ru]=Пиксельные питомцы на рабочем столе\n\
         Exec={program}\n\
         Icon={icon}\n\
         Terminal=false\n\
         Categories=Game;Amusement;\n\
         Actions=uninstall;\n\
         \n\
         [Desktop Action uninstall]\n\
         Name=Uninstall\n\
         Name[ru]=Удалить\n\
         Exec={program} --uninstall --ask\n"
    ))
}

pub fn install(autostart: bool) -> Result<(), String> {
    let places = Places::of_user()?;
    let source = std::env::current_exe().map_err(|e| e.to_string())?;
    // A running copy goes on with the old file until it ends.
    places.put(&source)?;
    if autostart {
        settings::set_autostart_of(&places.program(), true)?;
    }
    // Perhaps nobody reads it: `println!` would panic then, though all is done.
    let _ = writeln!(
        std::io::stdout(),
        "Installed: {}\nStart it from the menu of your desktop: Claude Mascot",
        places.program().display()
    );
    Ok(())
}

/// From the menu of the desktop a click is quickly made.
pub fn ask_and_uninstall() -> Result<(), String> {
    let question = crate::language::text(
        "Remove Claude Mascot? Your settings stay.",
        "Удалить Claude Mascot? Настройки останутся.",
    );
    if super::platform::message("Claude Mascot", question, true) {
        uninstall(false)
    } else {
        Ok(())
    }
}

pub fn uninstall(with_settings: bool) -> Result<(), String> {
    let places = Places::of_user()?;
    super::tray::quit_running();
    if settings::autostart_is_of(&places.program()) {
        settings::set_autostart_of(&places.program(), false)?;
    }
    places.clear()?;
    if with_settings {
        let settings = settings::config_path();
        let _ = fs::remove_file(&settings);
        let _ = fs::remove_file(settings.with_file_name("last-error.log"));
    }
    // Perhaps nobody reads it: `println!` would panic then, and that would bring
    // `last-error.log` back.
    let _ = writeln!(std::io::stdout(), "The pets have moved out.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_moves_in_and_out_without_a_trace() {
        let home = std::env::temp_dir().join(format!("mascot home {}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let data = home.join("data");
        fs::create_dir_all(&data).unwrap();
        let source = home.join("download");
        fs::write(&source, "program").unwrap();
        let places = Places::under(&data, &home);
        // Twice: the second time over the first.
        for _ in 0..2 {
            places.put(&source).unwrap();
        }
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(fs::read(places.program()).unwrap(), b"program");
        assert_eq!(mode(&places.program()) & 0o711, 0o711);
        assert_eq!(mode(&places.folder), 0o755);
        assert!(places.link_is_ours());
        let entry = fs::read_to_string(&places.entry).unwrap();
        let program = places.program().display().to_string();
        assert!(entry.contains(&format!("Exec=\"{program}\"\n")), "{entry}");
        assert!(entry.contains(&format!("Exec=\"{program}\" --uninstall --ask\n")));

        let trial = places.folder.join(TRIAL);
        fs::write(&trial, "1").unwrap();
        fs::write(places.folder.join(PREVIOUS), b"old").unwrap();
        places.put(&places.program()).unwrap();
        assert!(trial.exists());
        fs::write(&source, "fresh").unwrap();
        places.put(&source).unwrap();
        assert_eq!(fs::read(places.program()).unwrap(), b"fresh");
        assert!(!trial.exists());

        // Something of the user's own in the folder is not ours to delete.
        let own = places.folder.join("notes.txt");
        fs::write(&own, "mine").unwrap();
        places.clear().unwrap();
        assert!(own.exists() && !places.program().exists());
        assert!(!places.entry.exists() && fs::read_link(&places.link).is_err());
        fs::remove_file(&own).unwrap();
        places.clear().unwrap();
        assert!(!places.folder.exists());

        // Nor is another program of that name.
        fs::write(&places.link, "another").unwrap();
        places.put(&source).unwrap();
        places.clear().unwrap();
        assert_eq!(fs::read(&places.link).unwrap(), b"another");
        fs::remove_file(&places.link).unwrap();
        symlink("/nowhere/claude-mascot", &places.link).unwrap();
        places.put(&source).unwrap();
        places.clear().unwrap();
        assert!(fs::read_link(&places.link).is_ok());

        // A link instead of the folder: what it leads to stays as it is.
        let private = home.join("private");
        fs::create_dir(&private).unwrap();
        fs::set_permissions(&private, fs::Permissions::from_mode(0o700)).unwrap();
        symlink(&private, &places.folder).unwrap();
        assert!(places.put(&source).is_err());
        assert_eq!(mode(&private), 0o700);
        let own = private.join(PROGRAM);
        fs::write(&own, "mine").unwrap();
        assert!(places.clear().is_err());
        assert_eq!(fs::read(&own).unwrap(), b"mine");
        fs::remove_dir_all(&home).unwrap();
    }
}
