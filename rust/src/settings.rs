//! User preferences only. Loading never executes skin files or starts external programs.
use crate::engine::Skin;
use crate::timing::{valid_fps, DEFAULT_FPS};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn valid_scale(scale: f64) -> bool {
    scale.is_finite() && (0.75..=3.0).contains(&scale)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PetAppearance {
    pub id: u64,
    pub color: u32,
}

/// Relative automatic behavior rates. 50 preserves the normal rate, 0 disables it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Frequencies {
    pub wandering: u8,
    pub social: u8,
    pub exploration: u8,
    pub cursor: u8,
    pub speech: u8,
}
impl Default for Frequencies {
    fn default() -> Self {
        Self::uniform(50)
    }
}
impl Frequencies {
    pub const fn uniform(value: u8) -> Self {
        Self {
            wandering: value,
            social: value,
            exploration: value,
            cursor: value,
            speech: value,
        }
    }
    pub fn valid(self) -> bool {
        [
            self.wandering,
            self.social,
            self.exploration,
            self.cursor,
            self.speech,
        ]
        .into_iter()
        .all(|v| v <= 100)
    }
}

/// How long the pets keep out of the user's way.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DoNotDisturb {
    /// Until the user brings them back.
    OpenEnd,
    /// Until this moment, in seconds since the Unix epoch (UTC).
    Until(u64),
}
impl DoNotDisturb {
    /// No choice lasts longer: "tomorrow" is at most a day and three hours away,
    /// plus the hour of a clock change. A later deadline comes from a clock that
    /// was wrong when it was set, and must not keep the pets away for years.
    pub const LONGEST: u64 = 28 * 60 * 60;

    pub fn active(self, now: u64) -> bool {
        match self {
            Self::OpenEnd => true,
            Self::Until(end) => end > now && end - now <= Self::LONGEST,
        }
    }
}

/// Seconds since the Unix epoch by the wall clock.
pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompanySet {
    pub name: String,
    pub pets: Vec<PetAppearance>,
    #[serde(default)]
    pub names: std::collections::BTreeMap<u64, String>,
}

/// Release channel shared by native Windows builds and portable simulation.
pub const DEFAULT_UPDATE_REPOSITORY: &str = match option_env!("MASCOT_UPDATE_REPO") {
    Some(repository) => repository,
    None => "GredesCerber/claude-mascot",
};

/// The full hour of the clock, 1 to 12, in its first 20 seconds.
pub fn full_hour(seconds_since_midnight: f64) -> Option<u8> {
    if !(0.0..86_400.0).contains(&seconds_since_midnight) || seconds_since_midnight % 3600.0 >= 20.0
    {
        return None;
    }
    let hour = (seconds_since_midnight / 3600.0) as u8;
    Some((hour + 11) % 12 + 1)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: crate::language::Language,
    pub version: u32,
    pub skin: Skin,
    pub scale: f64,
    pub target_fps: u32,
    pub hide_fullscreen: bool,
    pub show_bubbles: bool,
    /// Legacy indicator preference, preserved when rewriting older profiles.
    pub show_mood: bool,
    pub social_enabled: bool,
    pub auto_activities: bool,
    pub auto_reactions: bool,
    pub desktop_perches: bool,
    pub ui_perches: bool,
    /// Free space between visible body edges, in scale-1 pixels.
    pub personal_space_min: f64,
    pub personal_space_max: f64,
    pub body_color: u32,
    pub pet_appearances: Vec<PetAppearance>,
    pub pet_names: std::collections::BTreeMap<u64, String>,
    pub company_sets: Vec<CompanySet>,
    /// Frequency of optional activities, from quiet (0) to lively (100).
    pub activity_intensity: u8,
    pub frequencies: Frequencies,
    /// Suppresses new automatic play without replacing personal presets.
    pub quiet_mode: bool,
    /// Do not disturb. `None`, or a deadline that has passed: the pets are here.
    pub dnd: Option<DoNotDisturb>,
    /// Up to 0.18.0 a pause that froze the pets. `load` turns it into `dnd`, so
    /// it is always false here; it is still written for older versions.
    pub paused: bool,
    /// This profile was saved with that pause: the user has to hear what became
    /// of it.
    #[serde(skip)]
    pub was_paused: bool,
    /// Keep the pets clear of the place where the user types.
    pub avoid_typing: bool,
    /// What pets wear on holidays, see `Holiday`. The name is from the time when
    /// New Year was the only one.
    pub winter_hats: bool,
    pub auto_updates: bool,
    /// Download/install without a prompt only after explicit opt-in.
    #[serde(default)]
    pub auto_install_updates: bool,
    pub update_repo: String,
}
/// The days when pets wear New Year hats and throw snowballs of their own accord: from
/// 15 December to 14 January.
pub fn is_winter(month: u16, day: u16) -> bool {
    month == 12 && day >= 15 || month == 1 && day <= 14
}
/// The last ten seconds of the year: how many are left, by the date and the
/// seconds since midnight for the user.
pub fn year_ends_in(today: (u16, u16), seconds: f64) -> Option<f64> {
    let left = 24.0 * 60.0 * 60.0 - seconds;
    (today == (12, 31) && left > 0.0 && left <= 10.0).then_some(left)
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: crate::language::Language::English,
            version: 1,
            skin: Skin::Claude,
            scale: 1.0,
            target_fps: DEFAULT_FPS,
            hide_fullscreen: true,
            show_bubbles: true,
            show_mood: true,
            social_enabled: true,
            auto_activities: true,
            auto_reactions: true,
            desktop_perches: true,
            ui_perches: false,
            personal_space_min: 24.0,
            personal_space_max: 96.0,
            body_color: crate::palette::DEFAULT_BODY_COLOR,
            pet_appearances: Vec::new(),
            pet_names: Default::default(),
            company_sets: Vec::new(),
            activity_intensity: 50,
            frequencies: Frequencies::default(),
            quiet_mode: false,
            dnd: None,
            paused: false,
            was_paused: false,
            avoid_typing: true,
            winter_hats: true,
            auto_updates: true,
            auto_install_updates: false,
            update_repo: DEFAULT_UPDATE_REPOSITORY.into(),
        }
    }
}
impl Settings {
    pub fn effective_frequencies(&self) -> Frequencies {
        if self.quiet_mode {
            Frequencies::uniform(0)
        } else {
            self.frequencies
        }
    }

    pub fn do_not_disturb(&self, now: u64) -> bool {
        self.dnd.is_some_and(|dnd| dnd.active(now))
    }

    /// Apply an overlay only at runtime. The saved controls retain their values.
    pub fn apply_behavior(&self, pet: &mut crate::engine::Pet) {
        pet.quiet_mode = self.quiet_mode;
        pet.activity_intensity = if self.quiet_mode {
            0
        } else {
            self.activity_intensity
        };
        pet.frequencies = self.effective_frequencies();
        pet.auto_activities = !self.quiet_mode && self.auto_activities;
        pet.auto_reactions = !self.quiet_mode && self.auto_reactions;
    }

    pub fn startup_pets(&self, count_override: Option<usize>) -> Vec<PetAppearance> {
        let mut pets = self.pet_appearances.clone();
        if pets.is_empty() {
            pets.push(PetAppearance {
                id: 1,
                color: self.body_color,
            });
        }
        if let Some(count) = count_override {
            let count = count.clamp(1, 8);
            pets.truncate(count);
            let mut next = pets
                .iter()
                .map(|p| p.id)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            while pets.len() < count {
                pets.push(PetAppearance {
                    id: next,
                    color: self.body_color,
                });
                next += 1;
            }
        }
        pets
    }
    pub fn remember_pets(&mut self, pets: impl IntoIterator<Item = (u64, u32)>) {
        self.pet_appearances = pets
            .into_iter()
            .take(8)
            .map(|(id, color)| PetAppearance { id, color })
            .collect();
        self.pet_names
            .retain(|id, _| self.pet_appearances.iter().any(|p| p.id == *id));
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("Cannot read settings: {e}")),
        };
        use std::io::Read;
        let mut s = String::new();
        file.take(65537)
            .read_to_string(&mut s)
            .map_err(|e| format!("Cannot read settings: {e}"))?;
        if s.len() > 65536 {
            return Err("Settings file exceeds 64 KiB".into());
        }
        let mut value: Self = serde_json::from_str(&s)
            .map_err(|e| format!("Invalid settings in {}: {e}", path.display()))?;
        if value.version != 1 {
            return Err(format!("Unsupported settings version {}", value.version));
        }
        if !valid_scale(value.scale) {
            return Err("Scale must be finite and between 0.75 and 3.0".into());
        }
        if !valid_fps(value.target_fps) {
            return Err("FPS must be an integer from 30 to 240".into());
        }
        if !valid_personal_space(value.personal_space_min, value.personal_space_max) {
            return Err("Personal space must be 8..256 minimum, up to 512 maximum, with a range of at least 8 pixels".into());
        }
        if value.body_color > 0xFFFFFF
            || value.activity_intensity > 100
            || !value.frequencies.valid()
        {
            return Err("Color must be a 24-bit RGB value; intensity must be 0..100".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        if value.pet_appearances.len() > 8
            || value.pet_appearances.iter().any(|p| {
                p.id == 0 || p.id >= u64::MAX - 8 || p.color > 0xFFFFFF || !ids.insert(p.id)
            })
        {
            return Err(
                "Saved pets must have unique positive ids and valid RGB colors (up to eight pets)"
                    .into(),
            );
        }
        fn valid_name(name: &str) -> bool {
            !name.trim().is_empty()
                && name.chars().count() <= 64
                && !name.chars().any(char::is_control)
        }
        let valid_pets = |pets: &[PetAppearance]| {
            let mut seen = std::collections::BTreeSet::new();
            !pets.is_empty()
                && pets.len() <= 8
                && pets.iter().all(|p| {
                    p.id > 0 && p.id < u64::MAX - 8 && p.color <= 0xFFFFFF && seen.insert(p.id)
                })
        };
        if value.pet_names.len() > 8
            || value
                .pet_names
                .iter()
                .any(|(id, n)| !ids.contains(id) || !valid_name(n))
            || value.company_sets.len() > 8
            || value.company_sets.iter().any(|set| {
                !valid_name(&set.name)
                    || !valid_pets(&set.pets)
                    || set.names.len() > 8
                    || set
                        .names
                        .iter()
                        .any(|(id, n)| !set.pets.iter().any(|p| p.id == *id) || !valid_name(n))
            })
        {
            return Err("Invalid pet names or saved companies".into());
        }
        // Pre-0.7.1 builds saved the upstream channel even in our Windows port.
        // Move that known legacy default to this build's channel, preserving
        // explicitly configured third-party channels and the opt-out setting.
        if value
            .update_repo
            .eq_ignore_ascii_case("kerimovernes/claude-mascot")
        {
            value.update_repo = DEFAULT_UPDATE_REPOSITORY.into();
        }
        if std::mem::take(&mut value.paused) {
            value.dnd = Some(DoNotDisturb::OpenEnd);
            value.was_paused = true;
        }
        Ok(value)
    }
    /// The repository updates come from, if it is not the one of this build.
    pub fn foreign_update_channel(&self) -> Option<&str> {
        let own = self
            .update_repo
            .eq_ignore_ascii_case(DEFAULT_UPDATE_REPOSITORY);
        (!own).then_some(self.update_repo.as_str())
    }

    /// Whether an update installs without a question. Only from the channel
    /// this build was made for: the settings file alone must not be able to
    /// name another source and agree to it.
    pub fn installs_updates_silently(&self, msi: bool) -> bool {
        msi && self.auto_updates
            && self.auto_install_updates
            && self.foreign_update_channel().is_none()
    }

    /// All of it or nothing: a file that is there stays as it is if this fails.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        use std::io::Write;
        let written = std::fs::File::create(&temp)
            .and_then(|mut file| file.write_all(&bytes).and_then(|_| file.sync_all()))
            .and_then(|_| patiently(|| replace(&temp, path)));
        if written.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        written.map_err(|e| e.to_string())
    }
}

/// Another program, such as a virus scanner or a backup, may hold a file for a moment.
fn patiently(mut attempt: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    for _ in 0..4 {
        if attempt().is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    attempt()
}

#[cfg(windows)]
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let from = wide(from.as_os_str());
    let to = wide(to.as_os_str());
    // SAFETY: nul-terminated paths live through the call; no borrowed handles.
    if unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(not(windows))]
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}

pub fn valid_personal_space(min: f64, max: f64) -> bool {
    min.is_finite()
        && max.is_finite()
        && (8.0..=256.0).contains(&min)
        && max <= 512.0
        && max >= min + 8.0
}
pub fn config_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir)
        .join("claude-mascot-rust/settings.json")
}
/// The file that makes a Linux desktop start the program after signing in.
#[cfg(target_os = "linux")]
fn autostart_file() -> Option<PathBuf> {
    let folder = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(folder.join("autostart/claude-mascot.desktop"))
}

#[cfg(target_os = "linux")]
pub fn autostart_enabled() -> bool {
    autostart_file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .is_some_and(|entry| starts_by_itself(&entry))
}

/// Desktops switch an entry off with a line in it instead of removing it.
#[cfg(any(target_os = "linux", test))]
fn starts_by_itself(entry: &str) -> bool {
    !entry
        .lines()
        .map(|line| line.replace(' ', "").to_ascii_lowercase())
        .any(|line| line == "hidden=true" || line == "x-gnome-autostart-enabled=false")
}

#[cfg(target_os = "linux")]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    set_autostart_of(&crate::update_apply::program()?, enabled)
}

/// Whether it is this copy that starts after signing in.
#[cfg(target_os = "linux")]
pub(crate) fn autostart_is_of(program: &Path) -> bool {
    let entry = autostart_file().and_then(|file| std::fs::read_to_string(file).ok());
    let path = program.to_str().and_then(|path| desktop_path(path).ok());
    entry.zip(path).is_some_and(|(entry, path)| {
        entry
            .lines()
            .any(|line| line.starts_with(&format!("Exec={path}")))
    })
}

#[cfg(target_os = "linux")]
pub(crate) fn set_autostart_of(program: &Path, enabled: bool) -> Result<(), String> {
    let file = autostart_file().ok_or("There is no home folder")?;
    if !enabled {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let entry = autostart_entry(program.to_str().ok_or("The path is not readable")?)?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, entry).map_err(|e| e.to_string())
}

/// The program may have moved since autostart was switched on. Another copy
/// that is still there keeps its entry: the user has chosen that one.
#[cfg(target_os = "linux")]
pub fn refresh_autostart() -> Result<(), String> {
    match autostart_file().filter(|_| autostart_enabled()) {
        Some(file) => refresh_entry(&file, &crate::update_apply::program()?),
        None => Ok(()),
    }
}

#[cfg(target_os = "linux")]
fn refresh_entry(file: &Path, program: &Path) -> Result<(), String> {
    let old = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let another = entry_program(&old).filter(|was| Path::new(was) != program);
    if another.is_some_and(|was| !matches!(Path::new(&was).try_exists(), Ok(false))) {
        return Ok(());
    }
    let program = program.to_str().ok_or("The path is not readable")?;
    match refreshed_entry(&old, program)? {
        Some(new) => std::fs::write(file, new).map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// The program that an entry starts, as `desktop_path` has written it.
#[cfg(any(target_os = "linux", test))]
fn entry_program(entry: &str) -> Option<String> {
    let line = entry
        .lines()
        .find_map(|line| line.strip_prefix("Exec=\""))?;
    let args = behind_the_quote(line)?;
    let quoted = line[..line.len() - args.len()].strip_suffix('"')?;
    // Once for the file and once for the command.
    let plain = |text: &str| {
        let mut signs = text.chars();
        std::iter::from_fn(|| match signs.next()? {
            '\\' => signs.next(),
            c => Some(c),
        })
        .collect::<String>()
    };
    Some(plain(&plain(quoted)))
}

/// The entry with `program` in it, if that is not so already. What stands
/// behind the program belongs to the user, and so does a line of another form.
#[cfg(any(target_os = "linux", test))]
fn refreshed_entry(old: &str, program: &str) -> Result<Option<String>, String> {
    let program = desktop_path(program)?;
    let Some(was) = old.lines().find(|line| line.starts_with("Exec=")) else {
        return Ok(None);
    };
    let Some(args) = was.strip_prefix("Exec=\"").and_then(behind_the_quote) else {
        return Ok(None);
    };
    let args = if args.trim().is_empty() {
        " --autostart"
    } else {
        args
    };
    let is = format!("Exec={program}{args}");
    Ok((was != is).then(|| old.replacen(was, &is, 1)))
}

/// What follows the quoted program of an `Exec` line. A quote in its name has
/// two backslashes before it, a backslash is written as four (`desktop_path`).
#[cfg(any(target_os = "linux", test))]
fn behind_the_quote(line: &str) -> Option<&str> {
    let mut slashes = 0;
    for (at, c) in line.char_indices() {
        match c {
            '\\' => slashes += 1,
            '"' if slashes % 4 == 0 => return Some(&line[at + 1..]),
            _ => slashes = 0,
        }
    }
    None
}

#[cfg(any(target_os = "linux", test))]
fn autostart_entry(program: &str) -> Result<String, String> {
    let program = desktop_path(program)?;
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Claude Mascot\nExec={program} --autostart\nTerminal=false\n"
    ))
}

/// A program as the `Exec` line of a desktop entry wants it: in quotes, with
/// signs that mean something there written so that they do not.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn desktop_path(program: &str) -> Result<String, String> {
    if program.contains(['\n', '\r', '=', '%']) {
        return Err("Desktops cannot start a program from a folder with such a name".into());
    }
    let mut path = String::from("\"");
    for c in program.chars() {
        match c {
            // Once for the command and once for the file.
            '"' | '`' | '$' => path.extend(['\\', '\\', c]),
            '\\' => path.push_str("\\\\\\\\"),
            _ => path.push(c),
        }
    }
    path.push('"');
    Ok(path)
}

#[cfg(windows)]
fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.encode_wide().chain(Some(0)).collect()
}

#[cfg(windows)]
pub fn autostart_enabled() -> bool {
    use windows_sys::Win32::System::Registry::*;
    let key = wide(std::ffi::OsStr::new(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
    ));
    let name = wide(std::ffi::OsStr::new("ClaudeMascotRust"));
    let mut size = 0;
    // SAFETY: query only; all pointers refer to live buffers, data buffer is null by design.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        ) == 0
    }
}
#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    let sub = wide(std::ffi::OsStr::new(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
    ));
    let name = wide(std::ffi::OsStr::new("ClaudeMascotRust"));
    let mut key = std::ptr::null_mut();
    // SAFETY: opens only this user's Run key; the handle is closed on all later paths.
    let code = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if code != 0 {
        return Err(format!("Cannot open startup settings ({code})"));
    }
    let result = if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string());
        match exe {
            Ok(exe) => {
                let value = wide(std::ffi::OsStr::new(&autostart_value(&exe)));
                unsafe {
                    RegSetValueExW(
                        key,
                        name.as_ptr(),
                        0,
                        REG_SZ,
                        value.as_ptr() as *const u8,
                        (value.len() * 2) as u32,
                    )
                }
            }
            Err(e) => {
                unsafe { RegCloseKey(key) };
                return Err(e);
            }
        }
    } else {
        unsafe { RegDeleteValueW(key, name.as_ptr()) }
    };
    unsafe { RegCloseKey(key) };
    if result != 0 && !(result == 2 && !enabled) {
        return Err(format!("Cannot update startup entry ({result})"));
    }
    Ok(())
}

/// Up to 0.18 the entry had no option. Give an entry of this very program its
/// present form, so that a start by Windows can be told from one by the user.
#[cfg(windows)]
pub fn refresh_autostart() -> Result<(), String> {
    match own_autostart()? {
        Some(value) if value != autostart_value(&current_exe()?) => set_autostart(true),
        _ => Ok(()),
    }
}

#[cfg(windows)]
fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn clear_own_autostart() -> Result<(), String> {
    if own_autostart()?.is_some() {
        set_autostart(false)?;
    }
    Ok(())
}

/// The startup entry, if it starts this very program.
#[cfg(windows)]
fn own_autostart() -> Result<Option<String>, String> {
    use windows_sys::Win32::System::Registry::*;

    const MAX_AUTOSTART_BYTES: usize = 32 * 1024;
    const ERROR_FILE_NOT_FOUND: u32 = 2;
    const ERROR_PATH_NOT_FOUND: u32 = 3;
    const ERROR_MORE_DATA: u32 = 234;

    let sub = wide(std::ffi::OsStr::new(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
    ));
    let name = wide(std::ffi::OsStr::new("ClaudeMascotRust"));
    let mut value_type = 0u32;
    let mut size = MAX_AUTOSTART_BYTES as u32;
    let mut buffer = vec![0u16; MAX_AUTOSTART_BYTES / 2];
    // SAFETY: buffer is writable and size is its byte capacity; the names outlive the call.
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            &mut value_type,
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if matches!(
        code,
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_MORE_DATA
    ) {
        return Ok(None);
    }
    if code != 0 {
        return Err(format!("Cannot read startup settings ({code})"));
    }
    let units = size as usize / 2;
    if value_type != REG_SZ
        || !size.is_multiple_of(2)
        || units == 0
        || units > buffer.len()
        || buffer[units - 1] != 0
    {
        return Ok(None);
    }
    let Ok(value) = String::from_utf16(&buffer[..units - 1]) else {
        return Ok(None);
    };
    Ok(matches_own_autostart_value(&value, &current_exe()?).then_some(value))
}

/// Tells the program that Windows started it, not the user.
pub const AUTOSTART_OPTION: &str = "--autostart";

#[cfg(any(windows, test))]
fn autostart_value(executable: &Path) -> String {
    format!("\"{}\" {AUTOSTART_OPTION}", executable.display())
}

#[cfg(any(windows, test))]
fn matches_own_autostart_value(value: &str, executable: &Path) -> bool {
    let expected = autostart_value(executable).to_lowercase();
    let value = value.to_lowercase();
    // Up to 0.18 without the option.
    value == expected || Some(value.as_str()) == expected.strip_suffix(" --autostart")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_full_hour_is_told_for_its_first_seconds() {
        use super::full_hour;
        let at = |h: u32, s: f64| full_hour(f64::from(h) * 3600.0 + s);
        assert_eq!(at(0, 0.0), Some(12));
        assert_eq!(at(12, 0.0), Some(12));
        assert_eq!(at(13, 0.0), Some(1));
        assert_eq!(at(23, 19.9), Some(11));
        assert_eq!(at(9, 20.0), None);
        assert_eq!(at(9, -0.1), None);
        assert_eq!(at(24, 0.0), None);
        assert_eq!(full_hour(f64::NAN), None);
    }

    #[test]
    fn automatic_install_requires_opt_in_for_new_and_existing_users() {
        assert!(!super::Settings::default().auto_install_updates);
        let legacy: super::Settings = serde_json::from_str(r#"{"auto_updates":true}"#).unwrap();
        assert!(!legacy.auto_install_updates);
        let enabled: super::Settings =
            serde_json::from_str(r#"{"auto_updates":true,"auto_install_updates":true}"#).unwrap();
        assert!(enabled.auto_install_updates);
        let saved = serde_json::to_string(&enabled).unwrap();
        assert!(
            serde_json::from_str::<super::Settings>(&saved)
                .unwrap()
                .auto_install_updates
        );
    }
    use super::*;
    #[test]
    fn backwards_compatible_defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.scale, 1.0);
        assert_eq!(s.target_fps, DEFAULT_FPS);
        assert!(s.hide_fullscreen);
        assert!(!s.paused);
        assert!(s.social_enabled);
        assert!(s.auto_activities);
        assert!(s.auto_reactions);
        assert!(s.desktop_perches);
        assert_eq!((s.personal_space_min, s.personal_space_max), (24.0, 96.0));
        assert_eq!(s.update_repo, DEFAULT_UPDATE_REPOSITORY);
    }
    #[test]
    fn startup_defaults_to_play_and_a_saved_pause_becomes_do_not_disturb() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "mascot-startup-play-{}-{timestamp}",
            std::process::id()
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("settings.json");

        assert_eq!(Settings::load(&path).unwrap().dnd, None);
        assert!(!path.exists(), "loading defaults must not create a profile");

        for (source, dnd) in [
            (r#"{"target_fps":240}"#, None),
            (r#"{"target_fps":240,"paused":false}"#, None),
            (
                r#"{"target_fps":240,"paused":true}"#,
                Some(DoNotDisturb::OpenEnd),
            ),
        ] {
            std::fs::write(&path, source).unwrap();
            let settings = Settings::load(&path).unwrap();
            assert_eq!(settings.target_fps, 240);
            assert_eq!(settings.dnd, dnd, "{source}");
            assert!(!settings.paused, "{source}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), source);

            // A subsequent normal startup save must not bring the pets back,
            // and an older version must not find them frozen.
            settings.save(&path).unwrap();
            let saved: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(saved["paused"], serde_json::json!(false));
            assert_eq!(Settings::load(&path).unwrap().dnd, dnd);
        }

        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn do_not_disturb_ends_at_its_deadline_and_ignores_impossible_ones() {
        let now = 1_800_000_000;
        assert!(DoNotDisturb::OpenEnd.active(now));
        for (end, active) in [
            (0, false),
            (now - 1, false),
            (now, false),
            (now + 1, true),
            (now + 28 * 3600, true),
            (now + 28 * 3600 + 1, false),
            (u64::MAX, false),
        ] {
            assert_eq!(DoNotDisturb::Until(end).active(now), active, "{end}");
        }
        assert!(!Settings::default().do_not_disturb(now));
    }

    #[test]
    fn retired_mood_bar_setting_survives_a_config_round_trip() {
        for enabled in [false, true] {
            let old_json = format!(r#"{{"show_mood":{enabled},"show_bubbles":false}}"#);
            let loaded: Settings = serde_json::from_str(&old_json).unwrap();
            let saved = serde_json::to_value(&loaded).unwrap();
            assert_eq!(saved["show_mood"], serde_json::json!(enabled));
            assert_eq!(saved["show_bubbles"], serde_json::json!(false));
        }
    }
    #[test]
    fn legacy_update_channel_migrates_without_resetting_preferences() {
        let path = std::env::temp_dir().join(format!(
            "mascot-channel-migration-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &path,
            r#"{"update_repo":"kerimovernes/claude-mascot","auto_updates":false,"target_fps":120,"body_color":1122867}"#,
        )
        .unwrap();
        let migrated = Settings::load(&path).unwrap();
        assert_eq!(migrated.update_repo, DEFAULT_UPDATE_REPOSITORY);
        assert!(!migrated.auto_updates);
        assert_eq!(migrated.target_fps, 120);
        assert_eq!(migrated.body_color, 0x112233);
        migrated.save(&path).unwrap();
        assert_eq!(
            Settings::load(&path).unwrap().update_repo,
            migrated.update_repo
        );
        std::fs::write(&path, r#"{"update_repo":"someone/custom-mascot"}"#).unwrap();
        assert_eq!(
            Settings::load(&path).unwrap().update_repo,
            "someone/custom-mascot"
        );
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn another_update_channel_never_installs_without_a_question() {
        let mut s: super::Settings =
            serde_json::from_str(r#"{"auto_updates":true,"auto_install_updates":true}"#).unwrap();
        assert!(s.installs_updates_silently(true));
        assert!(!s.installs_updates_silently(false));
        assert_eq!(s.foreign_update_channel(), None);
        s.update_repo = "someone/custom-mascot".into();
        assert!(!s.installs_updates_silently(true));
        assert_eq!(s.foreign_update_channel(), Some("someone/custom-mascot"));
    }
    #[test]
    fn spacing_range_rejects_nonfinite_reversed_and_unbounded_values() {
        for (min, max) in [
            (0.0, 96.0),
            (48.0, 24.0),
            (24.0, 28.0),
            (24.0, 1000.0),
            (f64::NAN, 96.0),
            (24.0, f64::INFINITY),
        ] {
            assert!(!valid_personal_space(min, max));
        }
        assert!(valid_personal_space(12.0, 48.0));
        assert!(valid_personal_space(24.0, 96.0));
        assert!(valid_personal_space(48.0, 144.0));
    }
    #[test]
    fn autostart_match_requires_exact_quoted_executable_path() {
        let executable = Path::new(r"C:\Program Files\Claude Mascot\claude-mascot.exe");
        assert!(matches_own_autostart_value(
            r#""C:\Program Files\Claude Mascot\claude-mascot.exe""#,
            executable
        ));
        assert!(matches_own_autostart_value(
            r#""c:\program files\claude mascot\CLAUDE-MASCOT.EXE""#,
            executable
        ));
        assert!(!matches_own_autostart_value(
            r#"C:\Program Files\Claude Mascot\claude-mascot.exe"#,
            executable
        ));
        assert!(!matches_own_autostart_value(
            r#""C:\Other\claude-mascot.exe""#,
            executable
        ));
        // Written by this version, so that the program knows who started it.
        assert_eq!(
            autostart_value(executable),
            r#""C:\Program Files\Claude Mascot\claude-mascot.exe" --autostart"#
        );
        assert!(matches_own_autostart_value(
            &autostart_value(executable),
            executable
        ));
        for foreign in [
            r#""C:\Program Files\Claude Mascot\claude-mascot.exe" --pets 3"#,
            r#""C:\Program Files\Claude Mascot\claude-mascot.exe" --autostart --pets 3"#,
            r#""C:\Other\claude-mascot.exe" --autostart"#,
        ] {
            assert!(!matches_own_autostart_value(foreign, executable));
        }
    }

    #[test]
    fn slider_sizes_round_trip_and_invalid_scales_are_rejected() {
        let path = std::env::temp_dir().join(format!("mascot-size-{}.json", std::process::id()));
        for scale in [0.75, 1.15, 2.0, 2.95, 3.0] {
            let settings = Settings {
                scale,
                ..Settings::default()
            };
            settings.save(&path).unwrap();
            assert_eq!(Settings::load(&path).unwrap().scale, scale);
        }
        for scale in [0.74, 3.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(!valid_scale(scale));
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn a_failed_save_leaves_nothing_behind() {
        let folder = std::env::temp_dir().join(format!("mascot-unsaved-{}", std::process::id()));
        // A folder with something in it is in the place of the file.
        let path = folder.join("settings.json");
        std::fs::create_dir_all(path.join("something")).unwrap();
        assert!(Settings::default().save(&path).is_err());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn a_file_that_is_held_for_a_moment_is_tried_again() {
        let held = || Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        let mut tries = 0;
        let mut until = |free: u32| {
            tries = 0;
            let done = super::patiently(|| {
                tries += 1;
                if tries < free {
                    held()
                } else {
                    Ok(())
                }
            });
            (done.is_ok(), tries)
        };
        assert_eq!(until(1), (true, 1));
        assert_eq!(until(3), (true, 3));
        assert_eq!(until(u32::MAX), (false, 5));
    }
    #[test]
    fn round_trip_and_replace() {
        let p =
            std::env::temp_dir().join(format!("mascot-settings-test-{}.json", std::process::id()));
        let mut s = Settings::default();
        s.save(&p).unwrap();
        s.skin = Skin::Claude;
        s.scale = 1.5;
        s.target_fps = 144;
        s.language = crate::language::Language::Russian;
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p).unwrap().skin, Skin::Claude);
        assert_eq!(Settings::load(&p).unwrap().target_fps, 144);
        s.social_enabled = false;
        s.auto_activities = false;
        s.auto_reactions = false;
        s.desktop_perches = false;
        s.personal_space_min = 32.0;
        s.personal_space_max = 112.0;
        s.save(&p).unwrap();
        let toggled = Settings::load(&p).unwrap();
        assert_eq!(toggled.language, crate::language::Language::Russian);
        assert!(!toggled.social_enabled);
        assert!(!toggled.auto_activities);
        assert!(!toggled.auto_reactions);
        assert!(!toggled.desktop_perches);
        assert_eq!(
            (toggled.personal_space_min, toggled.personal_space_max),
            (32.0, 112.0)
        );
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn legacy_other_character_and_atlas_migrate_to_claude() {
        let path = std::env::temp_dir().join(format!(
            "mascot-legacy-settings-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &path,
            r#"{"skin":"Tagilla","custom_atlas":"C:/missing/atlas","target_fps":120}"#,
        )
        .unwrap();
        let migrated = Settings::load(&path).unwrap();
        assert_eq!(migrated.skin, Skin::Claude);
        assert_eq!(migrated.language, crate::language::Language::English);
        assert_eq!(migrated.startup_pets(None).len(), 1);
        assert_eq!(migrated.target_fps, 120);
        migrated.save(&path).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(!saved.contains("Tagilla"));
        assert!(!saved.contains("custom_atlas"));
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod pet_appearance_tests {
    use super::*;
    #[test]
    fn rejects_invalid_or_duplicate_saved_pets() {
        let path =
            std::env::temp_dir().join(format!("mascot-roster-invalid-{}.json", std::process::id()));
        for pets in [
            vec![(1, 0x123456), (1, 0xABCDEF)],
            vec![(0, 0)],
            vec![(1, 0x1000000)],
            (1..=9).map(|id| (id, 0x123456)).collect(),
        ] {
            let settings = Settings {
                pet_appearances: pets
                    .into_iter()
                    .map(|(id, color)| PetAppearance { id, color })
                    .collect(),
                ..Settings::default()
            };
            settings.save(&path).unwrap();
            assert!(Settings::load(&path).is_err());
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn roster_preserves_identity_color_and_count_through_save_reload() {
        let path = std::env::temp_dir().join(format!("mascot-roster-{}.json", std::process::id()));
        let mut settings = Settings::default();
        settings.remember_pets([(1, 0x123456), (3, 0x654321), (7, 0xABCDEF), (12, 0xD97757)]);
        settings.save(&path).unwrap();
        let loaded = Settings::load(&path).unwrap();
        assert_eq!(loaded.startup_pets(None), settings.pet_appearances);
        assert_eq!(loaded.startup_pets(Some(2)).len(), 2);
        assert_eq!(loaded.startup_pets(Some(6))[3].id, 12);
        assert_eq!(loaded.startup_pets(Some(6))[4].id, 13);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn old_settings_use_legacy_color_and_new_pets_use_distinct_presets() {
        let settings = Settings {
            body_color: 0x123456,
            ..Settings::default()
        };
        assert_eq!(
            settings.startup_pets(None),
            vec![PetAppearance {
                id: 1,
                color: 0x123456
            }]
        );
        let colors: std::collections::BTreeSet<_> =
            (0..8).map(crate::palette::distinct_color).collect();
        assert_eq!(colors.len(), 8);
    }
}

#[cfg(test)]
mod frequency_tests {
    use super::*;
    #[test]
    fn pacing_quiet_mode_keeps_legacy_defaults_and_restores_custom_preferences() {
        let mut settings: Settings = serde_json::from_str(
            r#"{"activity_intensity":75,"frequencies":{"wandering":25,"social":100},"auto_activities":false}"#
        ).unwrap();
        assert!(!settings.quiet_mode);
        let saved = settings.frequencies;
        settings.quiet_mode = true;
        let mut restored: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert!(restored.quiet_mode);
        assert_eq!(restored.frequencies, saved);
        assert_eq!(restored.effective_frequencies(), Frequencies::uniform(0));
        let mut p = crate::engine::Pet::new(1, Skin::Claude, crate::Vec2::default());
        restored.apply_behavior(&mut p);
        assert_eq!(p.activity_intensity, 0);
        assert!(!p.auto_activities && !p.auto_reactions);
        restored.quiet_mode = false;
        restored.apply_behavior(&mut p);
        assert_eq!(p.activity_intensity, 75);
        assert_eq!(p.frequencies, saved);
        assert!(!p.auto_activities && p.auto_reactions);
    }

    #[test]
    fn pacing_quiet_mode_stops_new_bursts_but_allows_requested_games_and_gestures() {
        use crate::engine::{Command, Pet, State};
        use crate::social::{SocialCoordinator, SocialKind};
        use crate::{Rect, Vec2, WindowInfo, World};

        let settings = Settings {
            quiet_mode: true,
            activity_intensity: 100,
            frequencies: Frequencies::uniform(100),
            ..Settings::default()
        };
        let world = World {
            cursor: Vec2::new(850., 1020.),
            video_window: Some(87),
            windows: vec![WindowInfo {
                id: 87,
                rect: Rect::new(100., 400., 800., 180.),
                title: String::new(),
                active: true,
                fullscreen: false,
                is_file_manager: false,
                is_desktop_icon: false,
            }],
            ..World::default()
        };
        let mut pets = [1, 2].map(|id| {
            let mut p = Pet::new(id, Skin::Claude, Vec2::new(190. + 110. * id as f64, 1040.));
            p.state = State::Idle;
            settings.apply_behavior(&mut p);
            p
        });
        let mut social = SocialCoordinator::new();
        social.frequency = settings.effective_frequencies().social;
        for _ in 0..3600 {
            for p in &mut pets {
                p.update(1. / 60., &world);
                assert_eq!(p.state, State::Idle);
                assert!(p.social.is_none() && p.social_motion.is_none());
            }
            social.update(1. / 60., &mut pets, &world);
        }
        social.request_for(1, Some(SocialKind::Greeting));
        social.update(0., &mut pets, &world);
        assert_eq!(pets[0].social.unwrap().kind, SocialKind::Greeting);
        let p = &mut pets[0];
        p.command(Command::Wave, &world);
        p.update(0.02, &world);
        assert_eq!(p.state, State::Wave);
        p.command(Command::Wander, &world);
        p.pet();
        assert_eq!(p.state, State::Happy);
        p.jump();
        assert_eq!(p.state, State::Jump);
        let p = &mut pets[1];
        p.command(Command::Chase, &world);
        p.update(0.02, &world);
        assert!(p.chase);
        assert_eq!(p.state, State::Chase);
    }

    #[test]
    fn legacy_and_custom_frequencies_round_trip() {
        let legacy: Settings = serde_json::from_str(
            r#"{"activity_intensity":75,"pet_appearances":[{"id":3,"color":1193046}]}"#,
        )
        .unwrap();
        assert_eq!(legacy.frequencies, Frequencies::uniform(50));
        assert!(!legacy.ui_perches);
        assert_eq!(legacy.startup_pets(None)[0].color, 0x123456);
        let custom = Frequencies {
            wandering: 0,
            social: 25,
            exploration: 50,
            cursor: 75,
            speech: 100,
        };
        let settings = Settings {
            frequencies: custom,
            ..legacy
        };
        let restored: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(restored.frequencies, custom);
        assert!(custom.valid());
        assert!(!Frequencies::uniform(101).valid());
    }
}
#[cfg(test)]
mod company_set_tests {
    use super::*;
    #[test]
    fn saves_and_reloads_named_company_with_individual_colors() {
        let path = std::env::temp_dir().join(format!("mascot-company-{}.json", std::process::id()));
        let mut s = Settings::default();
        s.remember_pets([(3, 0x123456), (9, 0xabcdef)]);
        s.pet_names.insert(3, "Первый".into());
        s.company_sets.push(CompanySet {
            name: "Друзья".into(),
            pets: s.pet_appearances.clone(),
            names: s.pet_names.clone(),
        });
        s.save(&path).unwrap();
        let restored = Settings::load(&path).unwrap();
        assert_eq!(restored.company_sets[0].pets, s.pet_appearances);
        assert_eq!(restored.company_sets[0].names.get(&3).unwrap(), "Первый");
        let mut deleted = restored.clone();
        deleted.company_sets.remove(0);
        deleted.save(&path).unwrap();
        let after_delete = Settings::load(&path).unwrap();
        assert!(after_delete.company_sets.is_empty());
        assert_eq!(after_delete.pet_appearances, s.pet_appearances);
        assert_eq!(after_delete.pet_names, s.pet_names);
        s.company_sets[0].pets[1].id = 3;
        s.save(&path).unwrap();
        assert!(Settings::load(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod autostart_entry_tests {
    use super::autostart_entry;

    #[test]
    fn odd_paths_stay_one_word() {
        let line = |path: &str| {
            let entry = autostart_entry(path).unwrap();
            let exec = entry.lines().find(|line| line.starts_with("Exec="));
            exec.unwrap().to_owned()
        };
        assert_eq!(
            line("/home/me/My Apps/mascot"),
            r#"Exec="/home/me/My Apps/mascot" --autostart"#
        );
        assert_eq!(line(r#"/a"b$c\e"#), r#"Exec="/a\\"b\\$c\\\\e" --autostart"#);
        for path in ["/a\nExec=/bin/other", "/a=b", "/50%"] {
            assert!(autostart_entry(path).is_err(), "{path}");
        }
    }

    #[test]
    fn a_new_place_of_the_program_keeps_what_the_user_has_added() {
        use super::refreshed_entry;
        let (here, moved) = (r#"/a"b$c\e/mascot"#, "/home/me/mascot");
        let entry = autostart_entry(here).unwrap();
        assert_eq!(refreshed_entry(&entry, here), Ok(None));
        let expected = autostart_entry(moved).unwrap();
        assert_eq!(refreshed_entry(&entry, moved), Ok(Some(expected.clone())));
        // As the first versions wrote it.
        let bare = entry.replace(" --autostart", "");
        assert_eq!(refreshed_entry(&bare, moved), Ok(Some(expected.clone())));
        let own = |entry: &str| {
            let args = r#" --autostart --config "/home/me/other one.json""#;
            entry.replace(" --autostart", args)
        };
        assert_eq!(refreshed_entry(&own(&entry), here), Ok(None));
        let kept = refreshed_entry(&own(&entry), moved);
        assert_eq!(kept, Ok(Some(own(&expected))));
        // Not a line of this program.
        let wrapped = entry.replace("Exec=", "Exec=env LANG=C ");
        assert_eq!(refreshed_entry(&wrapped, moved), Ok(None));
    }

    #[test]
    fn an_entry_tells_its_program() {
        use super::entry_program;
        for path in ["/a", "/home/me/My Apps/mascot", r#"/a"b$c\e`/\\x\"#] {
            let entry = autostart_entry(path).unwrap();
            assert_eq!(entry_program(&entry).as_deref(), Some(path));
        }
        assert_eq!(
            entry_program("[Desktop Entry]\nExec=/a --autostart\n"),
            None
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn another_copy_takes_the_entry_only_of_a_program_that_is_gone() {
        use super::refresh_entry;
        let folder = std::env::temp_dir().join(format!("mascot-entry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        let [file, chosen, copy] =
            ["entry", "my \"$chosen\\ one", "copy"].map(|name| folder.join(name));
        std::fs::write(&chosen, "").unwrap();
        let entry = |program: &std::path::Path| autostart_entry(program.to_str().unwrap()).unwrap();
        let refreshed = |old: &str, by: &std::path::Path| {
            std::fs::write(&file, old).unwrap();
            refresh_entry(&file, by).unwrap();
            std::fs::read_to_string(&file).unwrap()
        };
        assert_eq!(refreshed(&entry(&chosen), &copy), entry(&chosen));
        // Its own entry gets its present form.
        let bare = entry(&chosen).replace(" --autostart", "");
        assert_eq!(refreshed(&bare, &copy), bare);
        assert_eq!(refreshed(&bare, &chosen), entry(&chosen));
        std::fs::remove_file(&chosen).unwrap();
        assert_eq!(refreshed(&entry(&chosen), &copy), entry(&copy));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_desktop_can_switch_it_off() {
        let entry = autostart_entry("/a").unwrap();
        assert!(super::starts_by_itself(&entry));
        for line in ["Hidden=true", "X-GNOME-Autostart-enabled = false"] {
            assert!(!super::starts_by_itself(&format!("{entry}{line}\n")));
        }
    }
}
