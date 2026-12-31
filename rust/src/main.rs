#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings, SpacingPolicy},
    engine::{Pet, Skin},
    render::{Renderer, FEET_X, FEET_Y, HEIGHT, WIDTH},
    settings::{config_path, Settings},
    Vec2, World,
};
use std::{io::Write, path::PathBuf};

#[cfg(any(windows, test))]
const MSI_INSTALL_MARKER: &str = "install-mode-msi.marker";
#[cfg(windows)]
fn msi_update_message() -> &'static str {
    claude_mascot::language::text(
    "This copy was installed with an MSI. Use Windows Installer to update it with a new package.",
    "Это MSI-установка. Обновляйте её новым установочным пакетом через Windows Installer.",
)
}

#[cfg(any(windows, target_os = "linux"))]
enum UpdateChoice {
    DownloadExe,
    DownloadMsi,
}

#[cfg(any(windows, target_os = "linux"))]
fn update_choice(
    msi_mode: bool,
    repository: &str,
    release: &claude_mascot::update::ReleaseInfo,
) -> Result<UpdateChoice, String> {
    let kind = claude_mascot::update::AssetKind::of_this_program(msi_mode);
    if release.kind != kind {
        return Err("Update package does not match installation mode".into());
    }
    if !msi_mode {
        return Ok(UpdateChoice::DownloadExe);
    }
    let mut parts = repository.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err("Repository must be an owner/name pair".into());
    };
    let valid_component = |part: &str| {
        !part.is_empty()
            && part.len() <= 100
            && !part.starts_with('.')
            && !part.ends_with('.')
            && !part.contains("..")
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    if !valid_component(owner) || !valid_component(name) {
        return Err("Repository contains invalid owner or name characters".into());
    }
    let version = semver::Version::parse(&release.version)
        .map_err(|_| "Release version is invalid".to_string())?;
    if release.tag != format!("v{version}") && release.tag != format!("rust-v{version}") {
        return Err("Release tag does not match its parsed version".into());
    }
    Ok(UpdateChoice::DownloadMsi)
}

#[cfg(any(windows, test))]
fn has_msi_marker(executable: &std::path::Path) -> bool {
    executable
        .parent()
        .is_some_and(|directory| directory.join(MSI_INSTALL_MARKER).is_file())
}

#[cfg(windows)]
fn running_from_msi() -> bool {
    std::env::current_exe()
        .ok()
        .is_some_and(|executable| has_msi_marker(&executable))
}

struct Options {
    check_updates: bool,
    skip_update_check: bool,
    autostart: bool,
    inspect: bool,
    preview: Option<PathBuf>,
    headless: bool,
    desktop_probe: bool,
    seconds: Option<f64>,
    config: PathBuf,
    trace: Option<PathBuf>,
    skin: Option<Skin>,
    fps: Option<u32>,
    spacing: Option<(f64, f64)>,
    pets: usize,
    pets_explicit: bool,
    activity: Option<claude_mascot::activities::ActivityId>,
    open_settings: bool,
}
fn options() -> Result<Options, String> {
    let mut o = Options {
        check_updates: false,
        skip_update_check: false,
        autostart: false,
        inspect: false,
        preview: None,
        headless: false,
        desktop_probe: false,
        seconds: None,
        config: config_path(),
        trace: None,
        skin: None,
        fps: None,
        spacing: None,
        pets: 1,
        pets_explicit: false,
        activity: None,
        open_settings: false,
    };
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        // Only a file may have a name that is no text.
        let mut text = || args.next().and_then(|value| value.into_string().ok());
        match a.to_string_lossy().as_ref() {
            "--help" | "-h" => {
                println!("Claude Mascot Rust\n  --skin claude\n  --pets 1..8           Start with several Claudes\n  --activity SLUG       Start a catalog scene after landing\n  --fps 30..240         Set and persist target frame rate\n  --spacing MIN:MAX    Set and persist free edge distance (e.g. 24:96)\n  --config FILE\n  --preview DIRECTORY   Export Claude animation states as PNGs\n  --headless            Run deterministic simulation checks without a window\n  --smoke-test SECONDS  Open native pet, then exit automatically\n  --desktop-probe       Report desktop icons, displays and placement checks (JSON)\n  --trace FILE          Write smoke-test metrics as JSON");
                std::process::exit(0)
            }
            "--version" => {
                println!("claude-mascot {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0)
            }
            "--preview" => {
                o.preview = Some(args.next().ok_or("--preview needs a directory")?.into())
            }
            "--headless" => o.headless = true,
            "--desktop-probe" => o.desktop_probe = true,
            "--settings" => o.open_settings = true,
            "--pets" => {
                o.pets_explicit = true;
                o.pets = text()
                    .ok_or("--pets needs a number")?
                    .parse()
                    .map_err(|_| "Pets must be an integer from 1 to 8")?;
                if !(1..=8).contains(&o.pets) {
                    return Err("Pets must be an integer from 1 to 8".into());
                }
            }
            "--activity" => {
                let slug = text().ok_or("--activity needs a scene slug")?;
                o.activity = Some(
                    claude_mascot::activities::ActivityId::from_slug(&slug)
                        .ok_or("Unknown activity slug")?,
                );
            }
            "--check-updates" => o.check_updates = true,
            "--skip-update-check" => o.skip_update_check = true,
            claude_mascot::settings::AUTOSTART_OPTION => o.autostart = true,
            "--inspect-window" => o.inspect = true,
            "--smoke-test" => {
                let n: f64 = text()
                    .ok_or("--smoke-test needs seconds")?
                    .parse()
                    .map_err(|_| "Invalid duration")?;
                if !n.is_finite() || !(0.1..=3600.0).contains(&n) {
                    return Err("Duration must be 0.1..3600 seconds".into());
                }
                o.seconds = Some(n)
            }
            "--config" => o.config = args.next().ok_or("--config needs a file")?.into(),
            "--trace" => o.trace = Some(args.next().ok_or("--trace needs a file")?.into()),
            "--skin" => {
                o.skin = Some(match text().as_deref() {
                    Some("claude") => Skin::Claude,
                    _ => return Err("Only Claude is available".into()),
                })
            }
            "--fps" => {
                let fps: u32 = text()
                    .ok_or("--fps needs an integer")?
                    .parse()
                    .map_err(|_| "FPS must be an integer from 30 to 240")?;
                if !claude_mascot::timing::valid_fps(fps) {
                    return Err("FPS must be an integer from 30 to 240".into());
                }
                o.fps = Some(fps);
            }
            "--spacing" => {
                let value = text().ok_or("--spacing needs MIN:MAX (for example 24:96)")?;
                let (min, max) = value.split_once(':').ok_or("--spacing needs MIN:MAX")?;
                let min = min.parse().map_err(|_| "Invalid minimum spacing")?;
                let max = max.parse().map_err(|_| "Invalid maximum spacing")?;
                if !claude_mascot::settings::valid_personal_space(min, max) {
                    return Err("Spacing needs 8..256 minimum, up to 512 maximum, and a range of at least 8".into());
                }
                o.spacing = Some((min, max));
            }
            a => return Err(format!("Unknown option {a}")),
        }
    }
    Ok(o)
}
/// What the program ended with is kept beside the settings.
fn last_error_file() -> PathBuf {
    config_path().with_file_name("last-error.log")
}
/// What comes first is the reason, and what follows from it is not written. A
/// second thread waits here, so that it cannot end the program too early.
fn write_last_error(text: &str) {
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        let path = last_error_file();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, text);
    });
}
/// The installed program has no console, and a panic ends it at once: the file
/// is the only trace.
fn record_panics() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let place = panic.location().map_or("an unknown place".into(), |at| {
            format!("{}:{}:{}", source_name(at.file()), at.line(), at.column())
        });
        let message = panic.payload_as_str().unwrap_or("no message");
        write_last_error(&format!(
            "Claude Mascot {} panicked at {place}:\n{message}\n",
            env!("CARGO_PKG_VERSION")
        ));
        usual(panic);
    }));
}
/// A source file from the name of its package on. Libraries come with their full
/// path on the computer that built the program.
fn source_name(file: &str) -> String {
    let parts: Vec<_> = file.split(['/', '\\']).collect();
    let from = match parts.iter().rposition(|part| *part == "src") {
        Some(source) => source.saturating_sub(1),
        None => parts.len() - 1,
    };
    parts[from..].join("/")
}
fn main() {
    #[cfg(windows)]
    claude_mascot::system_libraries::only();
    record_panics();
    if let Err(e) = run() {
        write_last_error(&e);
        // Perhaps nobody reads it any more: `eprintln!` would panic then.
        let _ = writeln!(std::io::stderr(), "{e}");
        #[cfg(windows)]
        if !std::env::args_os()
            .nth(1)
            .is_some_and(|a| a == "--apply-update")
        {
            let text = claude_mascot::localized_format!(
                "{e}\n\nDetails: {}",
                "{e}\n\nПодробности: {}",
                last_error_file().display()
            );
            claude_mascot::platform::error("Claude Mascot Rust", &text);
        }
        // Started from a menu, nobody sees what is written to the terminal.
        #[cfg(target_os = "linux")]
        if std::env::args_os().len() == 1 {
            claude_mascot::platform::message("Claude Mascot", &e, false);
        }
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--uninstall-autostart")
    {
        if std::env::args_os().count() != 2 {
            return Err("--uninstall-autostart accepts no additional arguments".into());
        }
        // Windows Installer calls this before removing our EXE. Do not start
        // the desktop host, acquire the singleton, or perform update checks.
        return match claude_mascot::settings::clear_own_autostart() {
            Ok(()) => Ok(()),
            Err(error) => {
                // An uninstall helper must never block MSI on an error dialog.
                eprintln!("{error}");
                std::process::exit(1);
            }
        };
    }
    #[cfg(windows)]
    let msi_mode = running_from_msi();
    #[cfg(windows)]
    {
        let args = std::env::args_os().skip(1).collect::<Vec<_>>();
        if args.first().is_some_and(|a| a == "--apply-update") {
            if msi_mode {
                return Err(msi_update_message().into());
            }
            if args.len() != 2 {
                return Err("--apply-update requires one plan file".into());
            }
            return claude_mascot::update_apply::apply(std::path::Path::new(&args[1]));
        }
    }
    #[cfg(target_os = "linux")]
    {
        let args = std::env::args_os().skip(1).collect::<Vec<_>>();
        // What is no text is none of these.
        let args = args.iter().map(|a| a.to_str().unwrap_or(""));
        use claude_mascot::install;
        match args.collect::<Vec<_>>()[..] {
            ["--install"] => return install::install(false),
            ["--install", "--autostart"] => return install::install(true),
            ["--uninstall"] => return install::uninstall(false),
            ["--uninstall", "--ask"] => {
                let settings = Settings::load(&config_path()).unwrap_or_default();
                claude_mascot::language::set(settings.language);
                return install::ask_and_uninstall();
            }
            ["--uninstall", "--remove-settings"] => return install::uninstall(true),
            _ => {}
        }
    }
    #[cfg(target_os = "linux")]
    let _ = claude_mascot::update_apply::program();
    let o = options()?;
    #[cfg(windows)]
    if o.desktop_probe {
        platform_probe(&o)?;
        return Ok(());
    }
    if let Some(dir) = &o.preview {
        return preview(dir);
    }
    if o.headless {
        return headless(&o);
    }
    #[cfg(windows)]
    if o.check_updates {
        return check_updates(&o, msi_mode);
    }
    #[cfg(target_os = "linux")]
    if o.check_updates {
        return check_updates(&o, false);
    }
    #[cfg(windows)]
    {
        native::run(o, msi_mode)
    }
    #[cfg(target_os = "linux")]
    {
        native::run(o, false)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err(
            "The pets live on Windows and Linux. Use --headless or --preview on other platforms."
                .into(),
        )
    }
}

#[cfg(test)]
mod panic_tests {
    use super::{record_panics, source_name};

    /// In a program of its own: this test, started once more.
    #[test]
    fn the_first_panic_is_the_reason() {
        const HOME: &str = "MASCOT_TEST_OF_PANICS";
        extern "system" fn called_by_the_system() {
            panic!("the reason");
        }
        if std::env::var_os(HOME).is_some() {
            record_panics();
            // The panic cannot leave it, and that is a second one.
            called_by_the_system();
        }
        let home = std::env::temp_dir().join(format!("mascot-panics-{}", std::process::id()));
        let mut again = std::process::Command::new(std::env::current_exe().unwrap());
        for name in ["LOCALAPPDATA", HOME] {
            again.env(name, &home);
        }
        let name = "panic_tests::the_first_panic_is_the_reason";
        let done = again.args(["--exact", name]).output().unwrap();
        let log = std::fs::read_to_string(home.join("claude-mascot-rust/last-error.log"));
        let _ = std::fs::remove_dir_all(&home);
        assert!(!done.status.success());
        let said = log.unwrap();
        assert!(said.ends_with(":\nthe reason\n"), "{said}");
    }

    #[test]
    fn a_source_file_goes_without_the_folders_of_the_builder() {
        for (file, name) in [
            ("src/linux/tray.rs", "src/linux/tray.rs"),
            (r"src\platform.rs", "src/platform.rs"),
            (
                "/rustc/20ddd/library/core/src/option.rs",
                "core/src/option.rs",
            ),
            (
                r"C:\Users\Name\.cargo\registry\src\index.crates.io-1\png-0.17.16\src\decoder\mod.rs",
                "png-0.17.16/src/decoder/mod.rs",
            ),
            ("/home/name/work/generated.rs", "generated.rs"),
        ] {
            assert_eq!(source_name(file), name);
        }
    }
}

#[cfg(test)]
mod msi_marker_tests {
    use super::*;

    #[test]
    fn detects_marker_adjacent_to_executable_only() {
        let directory = std::env::temp_dir().join(format!(
            "claude-mascot-msi-marker-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let executable = directory.join("claude-mascot.exe");
        assert!(!has_msi_marker(&executable));
        std::fs::write(directory.join(MSI_INSTALL_MARKER), "msi").unwrap();
        assert!(has_msi_marker(&executable));
        std::fs::remove_file(directory.join(MSI_INSTALL_MARKER)).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
#[cfg(any(windows, target_os = "linux"))]
fn check_updates(o: &Options, msi_mode: bool) -> Result<(), String> {
    use claude_mascot::update::{UpdateEvent, UpdateService};
    let s = Settings::load(&o.config)?;
    let service = UpdateService::new_for_kind(
        s.update_repo.clone(),
        false,
        claude_mascot::update::AssetKind::of_this_program(msi_mode),
    );
    service.request_check();
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(45) {
        for event in service.poll() {
            match event {
                UpdateEvent::Checked { release, .. } => {
                    let result = serde_json::json!({"current":env!("CARGO_PKG_VERSION"),"repository":s.update_repo,"available":release.map(|r|r.version),"install_mode":if msi_mode {"msi"} else {"portable"}});
                    println!("{result}");
                    if let Some(p) = &o.trace {
                        std::fs::write(p, serde_json::to_vec_pretty(&result).unwrap())
                            .map_err(|e| e.to_string())?;
                    }
                    return Ok(());
                }
                UpdateEvent::Error { message, .. } => return Err(message),
                _ => {}
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    Err("Update check timed out".into())
}
/// What the computer does, into a fresh picture of the desktop. The media
/// monitor also says there which window plays a video.
#[cfg(any(windows, target_os = "linux"))]
fn fill_computer(world: &mut World, media: &claude_mascot::media::MediaMonitor) {
    media.apply(world);
    world.computer.battery = claude_mascot::platform::battery();
    world.computer.hour = full_hour_now();
}

#[cfg(any(windows, target_os = "linux"))]
fn full_hour_now() -> Option<u8> {
    let now = claude_mascot::settings::unix_now();
    claude_mascot::settings::full_hour(claude_mascot::platform::local_seconds(now) as f64)
}

#[cfg(windows)]
fn platform_probe(o: &Options) -> Result<(), String> {
    claude_mascot::platform::initialize()?;
    let monitor = claude_mascot::desktop::DesktopMonitor::new();
    // Music counts after two polls: they fit into the wait for the icons.
    let media = claude_mascot::media::MediaMonitor::new();
    std::thread::sleep(std::time::Duration::from_millis(3000));
    let (icons, kinds, unmatched) = monitor.kinds_report();
    let (windows, build, revision) = claude_mascot::platform::windows_version();
    let monitors = claude_mascot::platform::monitors();
    let mut world = World::default();
    fill_computer(&mut world, &media);
    let computer = world.computer;
    let result = serde_json::json!({
        "computer":{
            "music":computer.music,
            "playing":computer.playing,
            "battery":computer.battery.map(|b|serde_json::json!({"percent":b.percent,"charging":b.charging})),
            "hour":computer.hour
        },
        "displays":{
            "windows":{"version":windows,"build":build,"revision":revision},
            "dpi_awareness":claude_mascot::platform::dpi_awareness(),
            "monitors":monitors.iter().enumerate().map(|(index,m)|serde_json::json!({
                "index":index,"primary":m.primary,"full":rect_json(m.full),"work":rect_json(m.work),
                "dpi":m.dpi,"scale_percent":m.scale_percent(),"orientation":m.orientation()
            })).collect::<Vec<_>>()
        },
        "seams":claude_mascot::displays::seams(&monitors).iter().map(|s|serde_json::json!({
            "monitors":[s.first,s.second],"axis":s.axis.name(),"edge":s.edge,
            "span":[s.span_start,s.span_end],"floor_step":s.floor_step
        })).collect::<Vec<_>>(),
        "placement_checks":placement_checks(&monitors),
        "version":env!("CARGO_PKG_VERSION"),
        "icon_count":icons.len(),
        "icon_kinds":{
            "bin":usize::from(kinds.bin.is_some()),"bin_items":kinds.bin_items,
            "picture":kinds.picture,"folders":kinds.folders.len(),"programs":kinds.programs.len(),"unmatched":unmatched,
            "outlines":kinds.outlines.iter().map(|o|[o.wide,o.tall]).collect::<Vec<_>>()
        },
        "rectangles":icons.iter().map(|icon|{
            let mut rect=rect_json(icon.rect);
            // The kind of thing it is, never its name.
            rect["kind"]=if kinds.bin==Some(icon.id) {"bin"}
                else if kinds.folders.contains(&icon.id) {"folder"}
                else if kinds.programs.contains(&icon.id) {"program"}
                else {"other"}.into();
            rect
        }).collect::<Vec<_>>()
    });
    let bytes = serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?;
    if let Some(path) = &o.trace {
        std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    }
    println!("{}", String::from_utf8_lossy(&bytes));
    Ok(())
}

#[cfg(windows)]
fn rect_json(r: claude_mascot::Rect) -> serde_json::Value {
    serde_json::json!({"x":r.x,"y":r.y,"w":r.w,"h":r.h})
}

/// Move one transparent pet window through every test point, as a pet would
/// travel, and compare what the desktop compositor reports with what was asked.
#[cfg(windows)]
fn placement_checks(monitors: &[claude_mascot::displays::Monitor]) -> Vec<serde_json::Value> {
    use claude_mascot::displays::{placement_matches, placements, Target};
    use claude_mascot::platform::{placed_window, NativeHost};
    use claude_mascot::render::{HEIGHT, WIDTH};
    let blank = vec![0u32; WIDTH * HEIGHT];
    let mut host = match NativeHost::new("Claude Mascot Rust", WIDTH as i32, HEIGHT as i32) {
        Ok(host) => host,
        Err(e) => return vec![serde_json::json!({"pass":false,"error":e})],
    };
    host.set_visible(true);
    placements(monitors, WIDTH as f64, HEIGHT as f64)
        .into_iter()
        .map(|p| {
            let placed = host
                .present(&blank, p.expected.x as i32, p.expected.y as i32)
                .and_then(|()| {
                    NativeHost::pump();
                    placed_window(&host)
                });
            let (mut check, monitor) = match p.target {
                Target::Monitor(monitor) => (serde_json::json!({"monitor":monitor}), monitor),
                Target::Seam { seam, mostly_on } => (
                    serde_json::json!({"seam":seam,"mostly_on":mostly_on}),
                    mostly_on,
                ),
            };
            check["expected"] = rect_json(p.expected);
            check["pass"] = placed
                .as_ref()
                .is_ok_and(|w| {
                    placement_matches(p.expected, w.frame) && w.monitor == monitors[monitor].full
                })
                .into();
            match placed {
                Ok(w) => {
                    check["actual"] = rect_json(w.frame);
                    check["actual_monitor"] =
                        monitors.iter().position(|m| m.full == w.monitor).into();
                    check["window_dpi"] = w.dpi.into();
                }
                Err(e) => check["error"] = e.into(),
            }
            check
        })
        .collect()
}

fn preview(dir: &std::path::Path) -> Result<(), String> {
    use claude_mascot::engine::State;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let events: Vec<_> = claude_mascot::dialogue::ALL_EVENTS
        .iter()
        .map(|event| serde_json::json!({"event":format!("{event:?}"),"phrases":event.lines()}))
        .collect();
    std::fs::write(
        dir.join("dialogue.json"),
        serde_json::to_vec_pretty(&events).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let catalog: Vec<_> = claude_mascot::activities::visible().map(|scene|
        serde_json::json!({"id":scene.id.0,"source":format!("{}.svg",scene.slug),
            "title":scene.title(),"category":scene.group.label(),
            "duration_seconds":scene.duration,"phrase":scene.caption(),"phrases":claude_mascot::activity_dialogue::lines()[scene.id.index()],"menu_command":claude_mascot::menu::command::scene(scene.id)})
    ).collect();
    std::fs::write(
        dir.join("catalog.json"),
        serde_json::to_vec_pretty(&catalog).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut r = Renderer::new()?;
    let states = [
        State::Idle,
        State::Walk,
        State::Run,
        State::Approach,
        State::Crouch,
        State::Chase,
        State::Sit,
        State::Sleep,
        State::Happy,
        State::Jump,
        State::Thrown,
        State::Hold,
        State::Dance,
        State::Wave,
        State::Climb,
        State::Laptop,
        State::Stretch,
        State::LookAround,
    ];
    for skin in [Skin::Claude] {
        for state in states {
            let mut p = Pet::new(1, skin, Vec2::default());
            p.state = state;
            p.time = 0.5;
            p.state_time = 0.5;
            p.bubble = Some(
                claude_mascot::language::text(
                    "Hi! What are we coding today?",
                    "Привет! Что кодим сегодня?",
                )
                .into(),
            );
            p.bubble_time = 3.0;
            if state == State::Thrown {
                p.vel = Vec2::new(650.0, -180.0);
            }
            if state == State::Happy {
                p.hearts = 1.0;
            }
            r.frame(&p, true)
                .save_png(&dir.join(format!("{:?}-{:?}.png", skin, state)))?;
        }
    }
    for skin in [Skin::Claude] {
        for satisfaction in [10.0, 50.0, 95.0] {
            let mut p = Pet::new(1, skin, Vec2::default());
            p.satisfaction = satisfaction;
            r.frame(&p, false)
                .save_png(&dir.join(format!("{skin:?}-Mood-{}.png", satisfaction as u8)))?;
        }
    }
    for (state, phases) in [
        (State::Laptop, &[0.0, 0.5, 1.5, 3.0, 9.5][..]),
        (State::Stretch, &[0.2, 1.2, 2.3][..]),
        (State::LookAround, &[0.2, 0.8, 1.8][..]),
    ] {
        for &phase in phases {
            let mut p = Pet::new(1, Skin::Claude, Vec2::default());
            p.state = state;
            p.time = phase;
            p.state_time = phase;
            r.frame(&p, false)
                .save_png(&dir.join(format!("Claude-{state:?}-{phase:.1}.png")))?;
        }
    }
    for scene in claude_mascot::activities::visible() {
        for phase in [0.4, scene.duration * 0.5, scene.duration * 0.92] {
            let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
            pet.state = State::Activity;
            pet.activity = Some(scene.id);
            pet.time = phase;
            pet.state_time = phase;
            r.frame(&pet, false)
                .save_png(&dir.join(format!("Scene-{}-{phase:.1}.png", scene.slug)))?;
        }
    }
    use claude_mascot::social::{SocialActivity, SocialKind, SocialRole};
    for kind in [
        SocialKind::Greeting,
        SocialKind::HighFive,
        SocialKind::DanceTogether,
        SocialKind::ShareLaptop,
        SocialKind::Comfort,
        SocialKind::Snowballs,
        SocialKind::Present,
    ] {
        for phase in [0.4, 1.2, 2.0] {
            let mut pair = claude_mascot::render::Canvas::new(WIDTH + 90, HEIGHT);
            for (index, role) in [SocialRole::Initiator, SocialRole::Partner]
                .into_iter()
                .enumerate()
            {
                let mut pet = Pet::new(index as u64 + 1, Skin::Claude, Vec2::default());
                pet.state = if kind == SocialKind::ShareLaptop && index == 0 {
                    State::Laptop
                } else {
                    State::Social
                };
                pet.social = Some(SocialActivity {
                    kind,
                    role,
                    partner_id: 2 - index as u64,
                    elapsed: phase,
                    partner_offset: Vec2::new(if index == 0 { 90.0 } else { -90.0 }, 0.0),
                });
                pet.facing = if index == 0 { 1.0 } else { -1.0 };
                pet.time = phase;
                pet.state_time = phase;
                let frame = r.frame(&pet, false);
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let pixel = frame.pixels[y * WIDTH + x];
                        if pixel >> 24 != 0 {
                            pair.pixels[y * pair.width + x + index * 90] = pixel;
                        }
                    }
                }
            }
            pair.save_png(&dir.join(format!("Pair-{kind:?}-{phase:.1}.png")))?;
        }
    }
    for &(_, _, color) in claude_mascot::palette::PRESETS {
        let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
        pet.state = State::Idle;
        pet.body_color = color;
        r.frame(&pet, false)
            .save_png(&dir.join(format!("Palette-{color:06X}.png")))?;
    }
    preview_social_play(dir)?;
    preview_group_tower(dir)?;
    Ok(())
}

fn preview_group_tower(dir: &std::path::Path) -> Result<(), String> {
    use claude_mascot::{
        engine::State,
        social::{SocialCoordinator, SocialKind, SocialMotion},
        Rect,
    };
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, 1800.0, 1000.0)],
        ..World::default()
    };
    let mut pets: Vec<_> = (0..8)
        .map(|i| {
            let mut pet = Pet::new(
                i + 1,
                Skin::Claude,
                Vec2::new(450.0 + i as f64 * 112.0, 1000.0),
            );
            pet.state = State::Idle;
            pet.auto_activities = false;
            pet.auto_reactions = false;
            pet.body_color = claude_mascot::palette::PRESETS[i as usize].2;
            pet
        })
        .collect();
    let mut social = SocialCoordinator::new();
    social.request_for(1, Some(SocialKind::Tower));
    social.update(0.0, pets.iter_mut(), &world);
    let mut renderer = Renderer::new()?;
    let mut snapshots = Vec::new();
    let mut last_perched = usize::MAX;
    let mut max_perched = 0;
    let mut seen_completed = false;
    for step in 0..=7200 {
        if step > 0 {
            for pet in &mut pets {
                pet.update(1.0 / 240.0, &world);
            }
            social.update(1.0 / 240.0, pets.iter_mut(), &world);
        }
        let perched = pets
            .iter()
            .filter(|p| matches!(p.social_motion, Some(SocialMotion::Perch { .. })))
            .count();
        max_perched = max_perched.max(perched);
        let completed_now = social.stats.completed > 0 && !seen_completed;
        let capture = perched != last_perched || completed_now || step == 7200;
        if capture {
            last_perched = perched;
            seen_completed |= completed_now;
            let mut scene = claude_mascot::render::Canvas::new(1800, 1060);
            scene.rect(0.0, 1000.0, 1800.0, 1.0, 0xFF68706B);
            for pet in &pets {
                let frame = renderer.frame(pet, true);
                let ox = (pet.pos.x - FEET_X).round() as i32;
                let oy = (pet.pos.y - FEET_Y).round() as i32;
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let color = frame.pixels[y * WIDTH + x];
                        let a = color >> 24;
                        if a == 0 {
                            continue;
                        }
                        let channel = |shift: u32| (((color >> shift) & 255u32) * 255 / a).min(255);
                        scene.pixel(
                            ox + x as i32,
                            oy + y as i32,
                            (a << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0),
                        );
                    }
                }
            }
            let file = format!("Group-Tower-8-{step:04}-{perched}-perched.png");
            scene.save_png(&dir.join(&file))?;
            snapshots.push(serde_json::json!({"step":step,"perched":perched,"file":file,"completed":social.stats.completed,"cancelled":social.stats.cancelled,"positions":pets.iter().map(|p|serde_json::json!({"id":p.id,"x":p.pos.x,"y":p.pos.y})).collect::<Vec<_>>() }));
        }
        if seen_completed && pets.iter().all(|p| p.pos.y >= 999.0 && p.social.is_none()) {
            break;
        }
    }
    std::fs::write(
        dir.join("group-tower.json"),
        serde_json::to_vec_pretty(&snapshots).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    if max_perched != 7 || !seen_completed {
        return Err(format!(
            "Eight-pet tower preview did not complete: {max_perched} levels, {} cancellations",
            social.stats.cancelled
        ));
    }
    Ok(())
}

fn preview_social_play(dir: &std::path::Path) -> Result<(), String> {
    use claude_mascot::{
        engine::State,
        social::{SocialCoordinator, SocialKind},
        Rect,
    };
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, 1000.0, 700.0)],
        ..World::default()
    };
    let mut renderer = Renderer::new()?;
    for kind in [SocialKind::Tag, SocialKind::Tower, SocialKind::Leapfrog] {
        let mut pets: Vec<_> = [300.0, 380.0]
            .into_iter()
            .enumerate()
            .map(|(i, x)| {
                let mut pet = Pet::new(i as u64 + 1, Skin::Claude, Vec2::new(x, 700.0));
                pet.state = State::Idle;
                pet.auto_activities = false;
                pet.auto_reactions = false;
                pet
            })
            .collect();
        let mut social = SocialCoordinator::new();
        social.request_for(1, Some(kind));
        social.update(0.0, pets.iter_mut(), &world);
        for step in 1..=2640 {
            for pet in &mut pets {
                pet.update(1.0 / 240.0, &world);
            }
            social.update(1.0 / 240.0, pets.iter_mut(), &world);
            if ![24, 144, 288, 720, 1440, 1680, 2400, 2640].contains(&step) {
                continue;
            }
            let mut scene = claude_mascot::render::Canvas::new(1100, 400);
            scene.rect(0.0, 300.0, 1100.0, 1.0, 0xFF68706B);
            for pet in &pets {
                let frame = renderer.frame(pet, true);
                let ox = (pet.pos.x + 50.0 - FEET_X).round() as i32;
                let oy = (pet.pos.y - 400.0 - FEET_Y).round() as i32;
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let color = frame.pixels[y * WIDTH + x];
                        let a = color >> 24;
                        if a == 0 {
                            continue;
                        }
                        let channel = |shift: u32| (((color >> shift) & 255u32) * 255 / a).min(255);
                        scene.pixel(
                            ox + x as i32,
                            oy + y as i32,
                            (a << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0),
                        );
                    }
                }
            }
            scene.save_png(&dir.join(format!("Play-{kind:?}-{:04}.png", step)))?;
        }
    }
    Ok(())
}

fn headless(o: &Options) -> Result<(), String> {
    let world = World::default();
    let mut pets: Vec<_> = (0..o.pets.max(2))
        .map(|i| {
            Pet::new(
                i as u64 + 1,
                Skin::Claude,
                Vec2::new(400.0 + i as f64 * 70.0, 50.0),
            )
        })
        .collect();
    let mut social = claude_mascot::social::SocialCoordinator::new();
    let (min, max) = o.spacing.unwrap_or((24.0, 96.0));
    let mut behavior = BehaviorCoordinator::new(behavior_settings(min, max));
    let mut contacts = claude_mascot::contacts::ContactCoordinator::new();
    for _ in 0..36000 {
        for p in &mut pets {
            p.update(1.0 / 60.0, &world);
            if !p.pos.x.is_finite()
                || !p.pos.y.is_finite()
                || !p.vel.x.is_finite()
                || !p.vel.y.is_finite()
                || !p.gaze.x.is_finite()
                || !p.gaze.y.is_finite()
                || !p.satisfaction.is_finite()
                || !(0.0..=100.0).contains(&p.satisfaction)
            {
                return Err("Nonfinite simulation state".into());
            }
        }
        contacts.update(1.0 / 60.0, pets.iter_mut(), &world);
        behavior.update(1.0 / 60.0, pets.iter_mut(), &world);
        social.update(1.0 / 60.0, pets.iter_mut(), &world);
    }
    let result = serde_json::json!({"headless_steps":36000,"simulated_seconds":600,"pets":pets.len(),"finite":true,"social_started":social.stats.started,"social_completed":social.stats.completed,"social_cancelled":social.stats.cancelled,"behavior_decisions":behavior.decision_count,"spacing_actions":behavior.steering_count});
    println!("{result}");
    if let Some(path) = &o.trace {
        std::fs::write(path, serde_json::to_vec_pretty(&result).unwrap())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn behavior_settings(min: f64, max: f64) -> BehaviorSettings {
    BehaviorSettings {
        spacing: SpacingPolicy {
            min_free_gap_px: min,
            max_free_gap_px: max,
        },
        ..BehaviorSettings::default()
    }
}

#[cfg(any(windows, target_os = "linux"))]
mod native {
    use super::*;
    use claude_mascot::update::{UpdateEvent, UpdateService};
    use claude_mascot::{
        engine::Command,
        holidays::Holiday,
        menu::{command as cmd, MenuState},
        platform::{self, InputEvent, NativeHost},
        preferences::UpdateStatus,
        presence::{self, Presence, Rest},
        settings,
        tray::{self, TrayEvent, TrayHost},
    };
    use std::time::{Duration, Instant};
    fn update_dialog(text: &str, question: bool) -> bool {
        let title =
            claude_mascot::language::text("Claude Mascot · Updates", "Claude Mascot — обновления");
        platform::message(title, text, question)
    }
    /// The pets can live without the file: what was changed counts until they
    /// quit, and the next change tries again. Told once, not at every step of a slider.
    fn keep_settings(
        settings: &Settings,
        path: &std::path::Path,
        tray: &TrayHost,
        told: &mut bool,
    ) {
        match settings.save(path) {
            Ok(()) => *told = false,
            Err(error) => {
                if !std::mem::replace(told, true) {
                    tray.announce(
                        claude_mascot::language::text(
                            "The settings could not be saved",
                            "Не удалось сохранить настройки",
                        ),
                        &claude_mascot::localized_format!(
                            "Changes last until you quit. {error}",
                            "Изменения действуют до выхода. {error}"
                        ),
                    );
                }
            }
        }
    }
    struct Drag {
        offset: Vec2,
        start: Vec2,
        samples: claude_mascot::timing::DragVelocity,
        moved: bool,
    }
    fn finish_pointer_drag(
        drag: &mut Option<Drag>,
        pet: &mut Pet,
        release: Option<(Instant, Vec2)>,
    ) {
        match (drag.take(), release) {
            (Some(mut d), Some((now, p))) if d.moved => {
                // Sample the actual endpoint (and any pause before release).
                let v = d.samples.push(now, p);
                pet.drag_from_pointer(Vec2::new(p.x + d.offset.x, p.y + d.offset.y), p, v);
                pet.release_from_pointer(v);
            }
            (Some(_), Some(_)) => pet.pet(),
            (_, None) if pet.dragging => pet.release(Vec2::default()),
            _ => {}
        }
    }

    struct Entry {
        pet: Pet,
        host: NativeHost,
        picture: claude_mascot::render::Shown,
        drag: Option<Drag>,
    }
    fn panel_state(
        settings: &Settings,
        entries: &[Entry],
        selected: u64,
        autostart: bool,
        update: &UpdateStatus,
    ) -> claude_mascot::preferences::PreferencesState {
        claude_mascot::preferences::PreferencesState {
            selected_pet_id: entries
                .iter()
                .find(|e| e.pet.id == selected)
                .unwrap_or(&entries[0])
                .pet
                .id,
            pet_ids: entries.iter().map(|e| e.pet.id).collect(),
            pet_names: entries
                .iter()
                .map(|e| pet_name(settings, e.pet.id))
                .collect(),
            pet_colors: entries.iter().map(|e| e.pet.body_color).collect(),
            company_names: settings
                .company_sets
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            fps: settings.target_fps,
            scale: settings.scale,
            intensity: settings.activity_intensity,
            quiet_mode: settings.quiet_mode,
            frequencies: settings.frequencies,
            min_gap: settings.personal_space_min,
            max_gap: settings.personal_space_max,
            show_bubbles: settings.show_bubbles,
            auto_reactions: settings.auto_reactions,
            auto_activities: settings.auto_activities,
            social_enabled: settings.social_enabled,
            desktop_perches: settings.desktop_perches,
            ui_perches: settings.ui_perches,
            avoid_typing: settings.avoid_typing,
            winter_hats: settings.winter_hats,
            resting: resting(settings),
            hide_fullscreen: settings.hide_fullscreen,
            autostart,
            auto_updates: settings.auto_updates,
            auto_install_updates: settings.auto_install_updates,
            update: update.clone(),
        }
    }
    fn latest_now() -> UpdateStatus {
        let seconds = platform::local_seconds(settings::unix_now()) as u32;
        UpdateStatus::Latest {
            hour: seconds / 3600,
            minute: seconds / 60 % 60,
        }
    }
    fn pet_name(settings: &Settings, id: u64) -> String {
        settings
            .pet_names
            .get(&id)
            .cloned()
            .unwrap_or_else(|| claude_mascot::localized_format!("Claude #{}", "Клод №{}", id))
    }
    /// "until 14:30" while the pets rest.
    fn resting(settings: &Settings) -> Option<String> {
        let now = settings::unix_now();
        settings
            .dnd
            .filter(|dnd| dnd.active(now))
            .map(|dnd| presence::end_text(dnd, now, platform::local_seconds))
    }
    fn menu_state(settings: &Settings, pet: &Pet, pets: usize) -> MenuState {
        MenuState {
            name: pet_name(settings, pet.id),
            satisfaction: pet.satisfaction.clamp(0.0, 100.0).round() as u8,
            body_color: pet.body_color,
            chase: pet.chase,
            pets,
            resting: resting(settings),
        }
    }
    fn tray_tooltip(settings: &Settings) -> String {
        match resting(settings) {
            Some(end) => {
                claude_mascot::localized_format!("Claude · hidden {end}", "Клод · спрятался {end}")
            }
            None => claude_mascot::language::text(
                "Claude · Desktop pet",
                "Клод — питомец рабочего стола",
            )
            .into(),
        }
    }
    fn presence_of(settings: &Settings, world: &World) -> Presence {
        Presence::new(
            settings.do_not_disturb(settings::unix_now()),
            settings.hide_fullscreen && world.fullscreen_active(),
        )
    }
    fn host(settings: &Settings) -> Result<NativeHost, String> {
        NativeHost::new(
            "Claude Mascot Rust",
            (WIDTH as f64 * settings.scale).round() as i32,
            (HEIGHT as f64 * settings.scale).round() as i32,
        )?
        .with_room()
    }
    fn spawn(mut pet: Pet, settings: &Settings) -> Result<Entry, String> {
        static SESSION_SPEECH: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        let speech_seed = SESSION_SPEECH.get_or_init(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64)
        });
        pet.reseed_speech(*speech_seed ^ pet.id);
        pet.body_color = settings
            .pet_appearances
            .iter()
            .find(|p| p.id == pet.id)
            .map_or(settings.body_color, |p| p.color);
        settings.apply_behavior(&mut pet);
        Ok(Entry {
            pet,
            host: host(settings)?,
            picture: Default::default(),
            drag: None,
        })
    }
    /// What an update replaces.
    fn program_file() -> Result<std::path::PathBuf, String> {
        #[cfg(target_os = "linux")]
        return claude_mascot::update_apply::program();
        #[cfg(windows)]
        std::env::current_exe().map_err(|e| e.to_string())
    }
    pub fn run(o: Options, msi_mode: bool) -> Result<(), String> {
        // Before anything that a new version could fail at.
        #[cfg(target_os = "linux")]
        let trial = claude_mascot::update_apply::begin();
        platform::initialize()?;
        let instance_name = if o.seconds.is_some() {
            format!("Local\\ClaudeMascotRust-Smoke-{}", std::process::id())
        } else {
            "Local\\ClaudeMascotRust-v1".to_owned()
        };
        // A second start is a request to see the pets of the running copy.
        let by_hand = !o.autostart && !o.skip_update_check;
        let patience = Duration::from_secs(2);
        let Some(_instance) = tray::acquire_or_show(&instance_name, patience, by_hand)? else {
            #[cfg(target_os = "linux")]
            claude_mascot::update_apply::not_tried(trial);
            return Ok(());
        };
        #[cfg(target_os = "linux")]
        let mut on_trial = true;
        let mut settings = Settings::load(&o.config)?;
        claude_mascot::language::set(settings.language);
        // The start goes on without the file: the save further down says so, and
        // there is no tray icon yet to say it with.
        if let Some(fps) = o.fps {
            settings.target_fps = fps;
            let _ = settings.save(&o.config);
        }
        if let Some((min, max)) = o.spacing {
            settings.personal_space_min = min;
            settings.personal_space_max = max;
            let _ = settings.save(&o.config);
        }
        if let Some(s) = o.skin {
            settings.skin = s;
        }
        // Somebody who starts the program wants to see the pets. Windows and the
        // updater start it without being asked for them.
        let was_paused = settings.was_paused && o.seconds.is_none() && o.activity.is_none();
        if by_hand && !was_paused || !settings.do_not_disturb(settings::unix_now()) {
            settings.dnd = None;
        }
        let mut renderer = Renderer::new()?;
        renderer.in_window = true;
        let desktop = claude_mascot::desktop::DesktopMonitor::new();
        desktop.set_enabled(settings.desktop_perches);
        let ui_perches = claude_mascot::ui_perches::UiPerchMonitor::new();
        ui_perches.set_enabled(settings.ui_perches);
        let typing = claude_mascot::typing::TypingMonitor::new();
        let media = claude_mascot::media::MediaMonitor::new();
        // The only way to a new picture of the desktop: nothing is left out.
        let look = || {
            let mut world = platform::snapshot();
            desktop.apply(&mut world);
            world.ui_surfaces = ui_perches.snapshot(&world);
            fill_computer(&mut world, &media);
            world
        };
        let mut world = look();
        let area = world.area_at(world.cursor);
        // A copy that an administrator has installed is none of ours to replace.
        let may_update = claude_mascot::update_apply::possible().is_ok();
        // An MSI and the one file on Linux need no hands; an EXE asks first.
        let unattended = msi_mode || cfg!(target_os = "linux");
        let updates = UpdateService::new_deferred(
            settings.update_repo.clone(),
            may_update && settings.auto_updates && o.seconds.is_none(),
            claude_mascot::update::AssetKind::of_this_program(msi_mode),
            o.skip_update_check,
        );
        let mut update_in_progress = false;
        let mut update_was_automatic = false;
        let mut pending_update = None;
        let mut declined_update: Option<String> = None;
        let last_result = claude_mascot::update_apply::last_msi_result()
            .filter(|_| msi_mode || cfg!(target_os = "linux"));
        let failed_update =
            claude_mascot::update_apply::failed_version(last_result.as_ref()).map(str::to_owned);
        let mut update_status = match last_result {
            Some(result) if failed_update.is_some() => {
                UpdateStatus::Failed(claude_mascot::language::update_result(Some(&result)))
            }
            _ => UpdateStatus::Unknown,
        };
        // An update found while the user does not want to be disturbed.
        let mut waiting_offer = None;
        let tray = TrayHost::new(&instance_name, &tray_tooltip(&settings))?;
        if was_paused {
            tray.announce(
                claude_mascot::language::text("Your pets are hidden", "Питомцы спрятались"),
                claude_mascot::language::text(
                    "The pause is now called Do not disturb. Click this icon to bring them back.",
                    "Пауза теперь называется «Не мешать». Нажми на этот значок, чтобы вернуть их.",
                ),
            );
        }
        if o.seconds.is_none() {
            // Not worth stopping for: only a start by Windows is told apart by it.
            let _ = settings::refresh_autostart();
            claude_mascot::update_cleanup::tidy_later();
        }
        let roster = settings.startup_pets(o.pets_explicit.then_some(o.pets));
        let mut entries = Vec::with_capacity(roster.len());
        let positions = claude_mascot::company::positions(area, settings.scale, roster.len());
        for (index, saved) in roster.iter().enumerate() {
            let mut entry = spawn(
                Pet::new(saved.id, Skin::Claude, positions[index]),
                &settings,
            )?;
            entry.pet.body_color = saved.color;
            if o.inspect {
                entry.host.expose_for_inspection()?;
            }
            entries.push(entry);
        }
        settings.remember_pets(entries.iter().map(|e| (e.pet.id, e.pet.body_color)));
        let mut save_told = false;
        if o.seconds.is_none() {
            keep_settings(&settings, &o.config, &tray, &mut save_told);
        }
        for entry in &mut entries {
            entry.pet.set_size(settings.scale);
            if let Some(activity) = o.activity {
                entry.pet.command(Command::Activity(activity), &world);
            }
        }
        // A game on request while games of their own are switched off.
        let mut asked_game = false;
        let mut social = claude_mascot::social::SocialCoordinator::new();
        social.enabled = settings.social_enabled;
        social.frequency = settings.effective_frequencies().social;
        let mut behavior = BehaviorCoordinator::new(behavior_settings(
            settings.personal_space_min,
            settings.personal_space_max,
        ));
        let mut preferences: Option<claude_mascot::preferences::PreferencesWindow> = None;
        let mut contacts = claude_mascot::contacts::ContactCoordinator::new();
        let mut selected_pet_id = entries[0].pet.id;
        if msi_mode && o.skip_update_check {
            if let Some(result) = claude_mascot::update_apply::last_msi_result() {
                entries[0].pet.bubble = Some(if result["ok"].as_bool() == Some(true) {
                    claude_mascot::localized_format!(
                        "Updated to {}!",
                        "Обновился до {}!",
                        result["version"]
                            .as_str()
                            .unwrap_or(claude_mascot::language::text(
                                "the latest version",
                                "новой версии"
                            ))
                    )
                } else {
                    claude_mascot::language::text(
                        "Update failed. See Settings for details.",
                        "Обновление не установилось. Подробности в настройках",
                    )
                    .into()
                });
                entries[0].pet.bubble_time = 4.0;
            }
        }
        let mut open_preferences = o.open_settings;
        let mut focus_name = false;
        let mut next_id = entries.iter().map(|e| e.pet.id).max().unwrap_or(0) + 1;
        let start = Instant::now();
        let mut preferences_at = start;
        let mut previous = start;
        let mut world_at = start - Duration::from_secs(1);
        // As if they were here: the first pass then stops the workers of pets
        // that go on resting.
        let mut presence = Presence::Here;
        // Pets that come back may find another desktop than they left.
        let mut look_for_lost = false;
        let mut pacer = claude_mascot::timing::FramePacer::new(start, settings.target_fps);
        let mut autostart = settings::autostart_enabled();
        let mut accumulator = 0.0;
        let mut frames = 0u64;
        let mut presented_frames = 0u64;
        let mut window_updates = 0u64;
        let mut activity_presented_frames = 0u64;
        let mut social_presented_frames = 0u64;
        let mut drag_presented_frames = 0u64;
        let mut dragging_seconds = 0.0;
        let mut last_drag_frame = None::<Instant>;
        let mut max_drag_frame_interval = 0.0f64;
        let mut physics_steps = 0u64;
        let mut snapshots = 0u64;
        let mut cursor_samples = 0u64;
        let mut running = true;
        while running && NativeHost::pump() {
            let now = Instant::now();
            if o.seconds
                .is_some_and(|s| now.duration_since(start).as_secs_f64() >= s)
            {
                break;
            }
            let elapsed = now.duration_since(previous).as_secs_f64().min(0.1);
            previous = now;
            accumulator =
                (accumulator + elapsed).min(claude_mascot::timing::MAX_CATCH_UP.as_secs_f64());
            let previous_presence = presence;
            presence = presence_of(&settings, &world);
            let mut rest_is_over = false;
            if presence != previous_presence {
                // Nobody looks at icons and buttons while the pets rest.
                let looking = presence != Presence::Resting;
                desktop.set_enabled(settings.desktop_perches && looking);
                ui_perches.set_enabled(settings.ui_perches && looking);
                look_for_lost |= previous_presence == Presence::Resting;
                // Or a clock that is set back would hide them again.
                if previous_presence == Presence::Resting {
                    rest_is_over = settings.dnd.take().is_some();
                }
                for e in entries.iter_mut().filter(|_| !presence.here()) {
                    finish_pointer_drag(&mut e.drag, &mut e.pet, None);
                }
            }
            let returned = presence.here() && std::mem::take(&mut look_for_lost);
            let interval = match presence {
                Presence::Here => Duration::from_millis(33),
                Presence::Fullscreen => Duration::from_millis(250),
                Presence::Resting => Duration::from_secs(1),
            };
            if returned || now.duration_since(world_at) >= interval {
                world = look();
                world_at = now;
                snapshots += 1;
            }
            // Windows are enumerated at 30 Hz, but the pointer is read on every
            // pass: Hold and Chase track it, and a 30 Hz cursor made a pet
            // hanging from the pointer move at 30 fps whatever the frame rate.
            if let Some(cursor) = platform::cursor_position() {
                world.cursor = cursor;
                cursor_samples += 1;
            }
            // The first seconds of an hour must not wait for the next picture.
            world.computer.hour = full_hour_now();
            let mut update_events = updates.poll();
            if presence.here() {
                update_events.extend(waiting_offer.take());
            }
            for event in update_events {
                match event {
                    UpdateEvent::Checked {
                        release: Some(release),
                        manual: false,
                    } if presence == Presence::Resting
                        && !(settings.installs_updates_silently(unattended)
                            && failed_update.as_ref() != Some(&release.version)) =>
                    {
                        update_status = UpdateStatus::Available(release.version.clone());
                        waiting_offer = Some(UpdateEvent::Checked {
                            release: Some(release),
                            manual: false,
                        });
                    }
                    UpdateEvent::Checked {
                        release: Some(release),
                        manual,
                    } => {
                        if !update_in_progress {
                            update_status = UpdateStatus::Available(release.version.clone());
                        }
                        if !update_in_progress
                            && (manual || declined_update.as_deref() != Some(&release.version))
                        {
                            match update_choice(msi_mode, &settings.update_repo, &release) {
                                Ok(UpdateChoice::DownloadMsi | UpdateChoice::DownloadExe) => {
                                    let automatic = settings.installs_updates_silently(unattended)
                                        && failed_update.as_ref() != Some(&release.version);
                                    let source = settings
                                        .foreign_update_channel()
                                        .map(|repository| {
                                            claude_mascot::localized_format!(
                                                "\n\nIt comes from another source: {repository}. Go on only if you chose it yourself.",
                                                "\n\nОна из другого источника: {repository}. Соглашайся, только если его выбрал ты."
                                            )
                                        })
                                        .unwrap_or_default();
                                    if automatic || update_dialog(&claude_mascot::localized_format!("Version {} is available. Installed: {}.\n\nDownload, install and restart your pet? Your settings will be kept.{}", "Доступна версия {}. Сейчас установлена {}.\n\nСкачать, установить и перезапустить пета? Настройки сохранятся.{}",release.version,env!("CARGO_PKG_VERSION"),source),true) {
                                        update_in_progress = true;
                                        update_status = UpdateStatus::Downloading(release.version.clone());
                                        update_was_automatic = automatic;
                                        updates.request_download_with_mode(release, !automatic);
                                        entries[0].pet.bubble = Some(claude_mascot::language::text("Downloading update…", "Скачиваю обновление…").into());
                                        entries[0].pet.bubble_time = 3.0;
                                    } else { declined_update=Some(release.version); }
                                }
                                Err(error) => {
                                    update_dialog(&error, false);
                                }
                            }
                        }
                    }
                    UpdateEvent::Checked {
                        release: None,
                        manual,
                    } => {
                        update_status = latest_now();
                        // The settings window says it where the user has clicked.
                        if manual && preferences.as_ref().is_none_or(|panel| !panel.is_visible()) {
                            update_dialog(
                                &claude_mascot::localized_format!(
                                    "Version {} is the latest one.",
                                    "Версия {} последняя.",
                                    env!("CARGO_PKG_VERSION")
                                ),
                                false,
                            );
                        }
                    }
                    UpdateEvent::Downloaded(staged) => {
                        if update_in_progress {
                            if let UpdateStatus::Downloading(version) = &update_status {
                                update_status = UpdateStatus::Ready(version.clone());
                            }
                            pending_update = Some(staged);
                        }
                    }
                    UpdateEvent::Error { message, manual } => {
                        update_in_progress = false;
                        #[cfg(target_os = "linux")]
                        if let Some(result) = claude_mascot::update_apply::last_msi_result() {
                            // It does not work here: not again every few hours.
                            declined_update =
                                claude_mascot::update_apply::failed_version(Some(&result))
                                    .map(str::to_owned);
                        }
                        update_status = UpdateStatus::Failed(message.clone());
                        if manual && preferences.as_ref().is_some_and(|panel| panel.is_visible()) {
                            // The settings window shows it.
                        } else if manual {
                            update_dialog(
                                &claude_mascot::localized_format!(
                                    "Could not update the app:\n{message}",
                                    "Не удалось обновить приложение:\n{message}"
                                ),
                                false,
                            );
                        } else if message != claude_mascot::update::NO_RELEASE {
                            entries[0].pet.bubble = Some(
                                claude_mascot::language::text(
                                    "Update failed. I'll try again later.",
                                    "Обновление не получилось. Попробую позже",
                                )
                                .into(),
                            );
                            entries[0].pet.bubble_time = 3.0;
                        }
                    }
                }
            }
            let mut commands = Vec::new();
            let mut show_pets = false;
            // The tray menu is the menu of the first pet.
            for event in tray.take_events() {
                match event {
                    TrayEvent::Command(id) => commands.push((0, id)),
                    TrayEvent::ShowPets => show_pets = true,
                    TrayEvent::Quit => commands.push((0, cmd::EXIT)),
                }
            }
            for (i, e) in entries.iter_mut().enumerate() {
                for input in e.host.take_events() {
                    match input {
                        InputEvent::Quit => commands.push((i, cmd::REMOVE_PET)),
                        InputEvent::Command(id) => commands.push((i, id)),
                        InputEvent::DoubleClick => {
                            e.drag = None;
                            e.pet.dragging = false;
                            e.pet.jump();
                        }
                        InputEvent::PointerDown(p) => {
                            e.drag = Some(Drag {
                                offset: Vec2::new(e.pet.pos.x - p.x, e.pet.pos.y - p.y),
                                start: p,
                                samples: {
                                    let mut samples =
                                        claude_mascot::timing::DragVelocity::default();
                                    samples.begin(now, p);
                                    samples
                                },
                                moved: false,
                            })
                        }
                        InputEvent::PointerMove(p) => {
                            if let Some(d) = &mut e.drag {
                                d.moved |= (p.x - d.start.x).hypot(p.y - d.start.y) > 4.0;
                                let sample = d.samples.push(now, p);
                                if d.moved {
                                    e.pet.drag_from_pointer(
                                        Vec2::new(p.x + d.offset.x, p.y + d.offset.y),
                                        p,
                                        sample,
                                    );
                                }
                            }
                        }
                        InputEvent::PointerUp(p) => {
                            finish_pointer_drag(&mut e.drag, &mut e.pet, Some((now, p)));
                        }
                        InputEvent::PointerCancel => {
                            finish_pointer_drag(&mut e.drag, &mut e.pet, None);
                        }
                    }
                }
            }
            let mut remove = Vec::new();
            let mut spawn_skins = Vec::new();
            let mut rebuild = false;
            let mut save = rest_is_over;
            let mut language_changed = false;
            let mut distinct_colors = false;
            let mut load_company = None;
            let mut return_all = false;
            let mut return_pet = None;
            if let Some(panel) = preferences.as_mut() {
                use claude_mascot::preferences::PreferencesEvent::*;
                for event in panel.poll() {
                    let selected = entries
                        .iter()
                        .position(|e| e.pet.id == selected_pet_id)
                        .unwrap_or(0);
                    match event {
                        SelectPet(id) => selected_pet_id = id,
                        SetLanguage(language) => {
                            settings.language = language;
                            claude_mascot::language::set(language);
                            language_changed = true;
                            save = true;
                        }
                        SetFps(fps) => {
                            settings.target_fps = fps;
                            pacer = claude_mascot::timing::FramePacer::new(Instant::now(), fps);
                            save = true;
                        }
                        SetScale(scale) => {
                            if settings::valid_scale(scale) && settings.scale != scale {
                                // Resizing invalidates planned group arcs and swept contacts.
                                social.enabled = false;
                                social.update(0.0, entries.iter_mut().map(|e| &mut e.pet), &world);
                                social.enabled = settings.social_enabled;
                                contacts = claude_mascot::contacts::ContactCoordinator::new();
                                settings.scale = scale;
                                rebuild = true;
                                save = true;
                            }
                        }
                        SetIntensity(value) => {
                            settings.activity_intensity = value.min(100);
                            save = true;
                        }
                        SetFrequencies(value) => {
                            if value.valid() {
                                settings.frequencies = value;
                                save = true;
                            }
                        }
                        RenamePet(id, name) => {
                            settings.pet_names.insert(id, name);
                            save = true;
                        }
                        SaveCompany(name) => {
                            let company = settings::CompanySet {
                                name: name.clone(),
                                pets: entries
                                    .iter()
                                    .map(|e| settings::PetAppearance {
                                        id: e.pet.id,
                                        color: e.pet.body_color,
                                    })
                                    .collect(),
                                names: settings.pet_names.clone(),
                            };
                            if let Some(existing) = settings
                                .company_sets
                                .iter_mut()
                                .find(|set| set.name == name)
                            {
                                *existing = company;
                                panel.company_message(claude_mascot::language::text(
                                    "The company is saved anew.",
                                    "Компания обновлена.",
                                ));
                                save = true;
                            } else if settings.company_sets.len() < 8 {
                                settings.company_sets.push(company);
                                panel.company_message(claude_mascot::language::text(
                                    "The company is saved.",
                                    "Компания сохранена.",
                                ));
                                save = true;
                            } else {
                                panel.company_message(claude_mascot::language::text(
                                    "There is room for 8 companies.",
                                    "Помещается 8 компаний.",
                                ));
                            }
                        }
                        LoadCompany(index) => {
                            load_company = settings.company_sets.get(index).cloned();
                            if load_company.is_none() {
                                panel.company_message(claude_mascot::language::text(
                                    "This company is gone.",
                                    "Такой компании больше нет.",
                                ));
                            }
                        }
                        DeleteCompany(index) => {
                            if index < settings.company_sets.len() {
                                settings.company_sets.remove(index);
                                panel.company_message(claude_mascot::language::text(
                                    "The company is deleted.",
                                    "Компания удалена.",
                                ));
                                save = true;
                            } else {
                                panel.company_message(claude_mascot::language::text(
                                    "This company is gone.",
                                    "Такой компании больше нет.",
                                ));
                            }
                        }
                        AddPet => {
                            if entries.len() < 8 {
                                spawn_skins.push(Skin::Claude);
                                save = true;
                            }
                        }
                        RemovePet => {
                            if entries.len() > 1 {
                                remove.push(selected);
                                save = true;
                            }
                        }
                        ReturnPet => return_pet = Some(entries[selected].pet.id),
                        ReturnAll => return_all = true,
                        ToggleUiPerches(value) => {
                            settings.ui_perches = value;
                            ui_perches.set_enabled(value && presence != Presence::Resting);
                            world.ui_surfaces = ui_perches.snapshot(&world);
                            save = true;
                        }
                        SetSpacing(min, max) => {
                            if settings::valid_personal_space(min, max) {
                                settings.personal_space_min = min;
                                settings.personal_space_max = max;
                                save = true;
                            }
                        }
                        ToggleBubbles(value) => {
                            settings.show_bubbles = value;
                            save = true;
                        }
                        ToggleReactions(value) => {
                            settings.auto_reactions = value;
                            save = true;
                        }
                        ToggleActivities(value) => {
                            settings.auto_activities = value;
                            save = true;
                        }
                        ToggleSocial(value) => {
                            settings.social_enabled = value;
                            save = true;
                        }
                        ToggleHideFullscreen(value) => {
                            settings.hide_fullscreen = value;
                            save = true;
                        }
                        ToggleAutostart(value) => {
                            // The pets can live without it.
                            match settings::set_autostart(value) {
                                Ok(()) => autostart = value,
                                Err(error) => {
                                    update_dialog(&error, false);
                                }
                            }
                        }
                        ToggleQuietMode(value) => {
                            settings.quiet_mode = value;
                            save = true;
                        }
                        ToggleAvoidTyping(value) => {
                            settings.avoid_typing = value;
                            save = true;
                        }
                        ToggleAutoUpdates(value) => {
                            settings.auto_updates = value;
                            updates.set_enabled(value && o.seconds.is_none());
                            save = true;
                        }
                        ToggleAutoInstall(value) => {
                            settings.auto_install_updates = value;
                            save = true;
                        }
                        ToggleWinterHats(value) => {
                            settings.winter_hats = value;
                            save = true;
                        }
                        ToggleDesktop(value) => {
                            settings.desktop_perches = value;
                            desktop.set_enabled(value && presence != Presence::Resting);
                            world = look();
                            save = true;
                        }
                        ChooseColor => commands.push((selected, cmd::CHOOSE_COLOR)),
                        RunAction(action) => commands.push((selected, action)),
                        RunForAnyone(action) => {
                            let any = settings::unix_now() as usize ^ frames as usize;
                            commands.push((any % entries.len(), action));
                        }
                    }
                }
            }
            return_all |= commands.iter().any(|&(_, id)| id == cmd::RETURN_ALL);
            // Whoever asks for something wants to see it.
            let wanted = show_pets
                || return_all
                || return_pet.is_some()
                || load_company.is_some()
                || !spawn_skins.is_empty()
                || commands.iter().any(|&(_, id)| cmd::needs_pets(id));
            if wanted && settings.dnd.take().is_some() {
                save = true;
            }
            if return_all || return_pet.is_some() || show_pets || returned {
                let mut lost: Vec<_> = entries
                    .iter_mut()
                    .filter(|e| {
                        return_all
                            || return_pet == Some(e.pet.id)
                            || !claude_mascot::company::within_reach(
                                &world.work_areas,
                                e.pet.pos,
                                settings.scale,
                            )
                    })
                    .collect();
                if !lost.is_empty() {
                    let positions = claude_mascot::company::positions(
                        world.area_at(world.cursor),
                        settings.scale,
                        lost.len(),
                    );
                    for (entry, position) in lost.iter_mut().zip(positions) {
                        entry.drag = None;
                        entry.pet.drag_to(position);
                        entry.pet.release(Vec2::default());
                    }
                    // Rescue is a relocation, not a swept physical impact.
                    contacts = claude_mascot::contacts::ContactCoordinator::new();
                    social = claude_mascot::social::SocialCoordinator::new();
                    social.enabled = settings.social_enabled;
                    social.frequency = settings.effective_frequencies().social;
                    behavior = BehaviorCoordinator::new(behavior_settings(
                        settings.personal_space_min,
                        settings.personal_space_max,
                    ));
                }
            }
            if show_pets {
                for e in entries.iter_mut().filter(|e| e.drag.is_none()) {
                    e.pet.command(Command::Wave, &world);
                }
            }
            let friend_count = entries.len();
            for (i, c) in commands {
                let Some(e) = entries.get_mut(i) else {
                    continue;
                };
                match c {
                    cmd::SETTINGS => {
                        selected_pet_id = e.pet.id;
                        open_preferences = true;
                    }
                    cmd::NAME_AND_COLOR => {
                        selected_pet_id = e.pet.id;
                        open_preferences = true;
                        focus_name = true;
                    }
                    cmd::REST_HALF_HOUR..=cmd::REST_OPEN_END => {
                        let rest = match c {
                            cmd::REST_HALF_HOUR => Rest::HalfHour,
                            cmd::REST_HOUR => Rest::Hour,
                            cmd::REST_TOMORROW => Rest::Tomorrow,
                            _ => Rest::OpenEnd,
                        };
                        settings.dnd =
                            Some(rest.from(settings::unix_now(), platform::local_seconds));
                        save = true;
                    }
                    // Done above, for all pets at once.
                    cmd::RETURN_ALL => {}
                    cmd::ANY_SCENE => {
                        let scene = e.pet.surprise();
                        e.pet.command(Command::Activity(scene), &world);
                    }
                    cmd::DISTINCT_COLORS => {
                        distinct_colors = true;
                        save = true;
                    }
                    cmd::FIRST_COLOR..=cmd::CHOOSE_COLOR => {
                        let color = if c == cmd::CHOOSE_COLOR {
                            e.host.choose_body_color(e.pet.body_color)
                        } else {
                            claude_mascot::palette::PRESETS
                                .iter()
                                .find(|(id, _, _)| *id == c)
                                .map(|(_, _, rgb)| *rgb)
                        };
                        if let Some(color) = color {
                            e.pet.body_color = color;
                            settings.body_color = color;
                            save = true;
                        }
                    }
                    cmd::WALK..=cmd::CHASE => {
                        let command = match c {
                            cmd::WALK => Command::Wander,
                            cmd::SIT => Command::Sit,
                            cmd::SLEEP => Command::Sleep,
                            cmd::CLIMB => Command::Climb,
                            _ => Command::Chase,
                        };
                        e.pet.command(command, &world);
                    }
                    cmd::ADD_PET => {
                        spawn_skins.push(Skin::Claude);
                        save = true;
                    }
                    cmd::REMOVE_PET => {
                        remove.push(i);
                        save = true;
                    }
                    cmd::EXIT => running = false,
                    cmd::BRING_BACK if settings.dnd.is_some() => {
                        settings.dnd = None;
                        save = true;
                    }
                    cmd::TOGGLE_HIDE_FULLSCREEN => {
                        settings.hide_fullscreen = !settings.hide_fullscreen;
                        save = true;
                    }
                    cmd::TOGGLE_AUTOSTART => {
                        // The pets can live without it.
                        match settings::set_autostart(!autostart) {
                            Ok(()) => autostart = !autostart,
                            Err(error) => {
                                update_dialog(&error, false);
                            }
                        }
                    }
                    cmd::TOGGLE_BUBBLES => {
                        settings.show_bubbles = !settings.show_bubbles;
                        save = true;
                    }
                    cmd::TOGGLE_FRIENDS => {
                        settings.social_enabled = !settings.social_enabled;
                        save = true;
                    }
                    cmd::TOGGLE_ACTIVITIES => {
                        settings.auto_activities = !settings.auto_activities;
                        save = true;
                    }
                    cmd::TOGGLE_REACTIONS => {
                        settings.auto_reactions = !settings.auto_reactions;
                        save = true;
                    }
                    cmd::TOGGLE_DESKTOP => {
                        settings.desktop_perches = !settings.desktop_perches;
                        desktop
                            .set_enabled(settings.desktop_perches && presence != Presence::Resting);
                        // Refresh immediately so removed icon supports disappear on the next step.
                        world = look();
                        save = true;
                    }
                    cmd::SPACING_CLOSE..=cmd::SPACING_WIDE => {
                        let (min, max) = match c {
                            cmd::SPACING_CLOSE => (12.0, 48.0),
                            cmd::SPACING_WIDE => (48.0, 144.0),
                            _ => (24.0, 96.0),
                        };
                        settings.personal_space_min = min;
                        settings.personal_space_max = max;
                        save = true;
                    }
                    cmd::JUMP => {
                        e.drag = None;
                        e.pet.dragging = false;
                        e.pet.jump();
                    }
                    cmd::PET => e.pet.pet(),
                    cmd::DANCE => e.pet.command(Command::Dance, &world),
                    cmd::WAVE => e.pet.command(Command::Wave, &world),
                    cmd::LAPTOP => e.pet.command(Command::Laptop, &world),
                    cmd::STRETCH => e.pet.command(Command::Stretch, &world),
                    cmd::LOOK_AROUND => e.pet.command(Command::LookAround, &world),
                    cmd::ICON => {
                        if !e.pet.play_with_icon(&world) {
                            e.pet.play_with_window(&world);
                        }
                    }
                    cmd::WINDOW => e.pet.play_with_window(&world),
                    cmd::FIREWORKS => {
                        e.pet.command(Command::Wander, &world);
                        social.request_fireworks(e.pet.id);
                    }
                    cmd::PLAY_PRESENT | cmd::PLAY_TRAIN..=cmd::PLAY_FIGHT => {
                        use claude_mascot::social::SocialKind;
                        let kind = match c {
                            cmd::PLAY_GREETING => Some(SocialKind::Greeting),
                            cmd::PLAY_HIGH_FIVE => Some(SocialKind::HighFive),
                            cmd::PLAY_DANCE => Some(SocialKind::DanceTogether),
                            cmd::PLAY_LAPTOP => Some(SocialKind::ShareLaptop),
                            cmd::PLAY_COMFORT => Some(SocialKind::Comfort),
                            cmd::PLAY_TAG => Some(SocialKind::Tag),
                            cmd::PLAY_TOWER => Some(SocialKind::Tower),
                            cmd::PLAY_LEAPFROG => Some(SocialKind::Leapfrog),
                            cmd::PLAY_FIGHT => Some(SocialKind::RoughPlay),
                            cmd::PLAY_TRAIN => Some(SocialKind::Train),
                            cmd::PLAY_SNOWBALLS => Some(SocialKind::Snowballs),
                            cmd::PLAY_PRESENT => Some(SocialKind::Present),
                            _ => None,
                        };
                        e.pet.command(Command::Wander, &world);
                        let prompt = if friend_count < 2 {
                            claude_mascot::language::text(
                                "Invite another Claude :)",
                                "позови ещё одного Клода :)",
                            )
                        } else {
                            claude_mascot::language::text("Who's joining me?", "кто со мной?")
                        };
                        e.pet.bubble = Some(prompt.into());
                        e.pet.bubble_time = 2.0;
                        if friend_count > 1 {
                            e.pet
                                .speak(claude_mascot::dialogue::SpeechEvent::SocialInvite, 2.0);
                            social.request_for(e.pet.id, kind);
                            asked_game = !settings.social_enabled;
                        }
                    }
                    cmd::SCALE_SMALL..=cmd::SCALE_LARGE => {
                        settings.scale = match c {
                            cmd::SCALE_SMALL => 0.75,
                            cmd::SCALE_LARGE => 1.5,
                            _ => 1.0,
                        };
                        rebuild = true;
                        save = true;
                    }
                    cmd::FPS_30..=cmd::FPS_240 => {
                        settings.target_fps = match c {
                            cmd::FPS_30 => 30,
                            cmd::FPS_60 => 60,
                            cmd::FPS_120 => 120,
                            cmd::FPS_144 => 144,
                            _ => 240,
                        };
                        pacer.set_fps(now, settings.target_fps);
                        save = true;
                    }
                    cmd::CHECK_UPDATES => {
                        if !update_in_progress {
                            update_status = UpdateStatus::Checking;
                            updates.request_check();
                        }
                    }
                    cmd::TOGGLE_AUTO_UPDATES => {
                        settings.auto_updates = !settings.auto_updates;
                        updates.set_enabled(
                            may_update && settings.auto_updates && o.seconds.is_none(),
                        );
                        save = true;
                    }
                    cmd::TOGGLE_AUTO_INSTALL => {
                        settings.auto_install_updates = !settings.auto_install_updates;
                        save = true;
                    }
                    _ => {
                        if let Some(activity) = cmd::scene_of(c) {
                            e.pet.command(Command::Activity(activity), &world);
                        }
                    }
                }
            }
            if let Some(company) = load_company {
                let area = world.area_at(world.cursor);
                let mut replacement = Vec::with_capacity(company.pets.len());
                let positions =
                    claude_mascot::company::positions(area, settings.scale, company.pets.len());
                for (index, saved) in company.pets.iter().enumerate() {
                    let mut entry = spawn(
                        Pet::new(saved.id, Skin::Claude, positions[index]),
                        &settings,
                    )?;
                    entry.pet.body_color = saved.color;
                    if o.inspect {
                        entry.host.expose_for_inspection()?;
                    }
                    replacement.push(entry);
                }
                entries = replacement;
                selected_pet_id = entries[0].pet.id;
                next_id = entries.iter().map(|e| e.pet.id).max().unwrap_or(0) + 1;
                settings.pet_names = company.names;
                // Loaded identities must not inherit old trajectories or contacts.
                contacts = claude_mascot::contacts::ContactCoordinator::new();
                social = claude_mascot::social::SocialCoordinator::new();
                social.enabled = settings.social_enabled;
                social.frequency = settings.effective_frequencies().social;
                behavior = BehaviorCoordinator::new(behavior_settings(
                    settings.personal_space_min,
                    settings.personal_space_max,
                ));
                if let Some(panel) = preferences.as_mut() {
                    panel.company_message(claude_mascot::language::text(
                        "Here they are.",
                        "Вот они.",
                    ));
                }
                remove.clear();
                spawn_skins.clear();
                save = true;
            }
            remove.sort_unstable();
            remove.dedup();
            for i in remove.into_iter().rev() {
                entries.remove(i);
            }
            if entries.is_empty() {
                break;
            }
            if rebuild {
                for e in &mut entries {
                    e.host.set_size(
                        (WIDTH as f64 * settings.scale).round() as i32,
                        (HEIGHT as f64 * settings.scale).round() as i32,
                    )?;
                }
            }
            for skin in spawn_skins {
                if entries.len() < 8 {
                    let area = world.area_at(world.cursor);
                    let name = claude_mascot::company::available_name(entries.iter().map(|e| {
                        (
                            e.pet.id,
                            settings.pet_names.get(&e.pet.id).map(String::as_str),
                        )
                    }));
                    entries.push(spawn(
                        Pet::new(
                            next_id,
                            skin,
                            claude_mascot::company::spawn_position(
                                area,
                                world.cursor.x,
                                settings.scale,
                            ),
                        ),
                        &settings,
                    )?);
                    let color = claude_mascot::palette::unused_color(
                        entries[..entries.len() - 1]
                            .iter()
                            .map(|e| e.pet.body_color),
                        entries.len() - 1,
                    );
                    entries.last_mut().unwrap().pet.body_color = color;
                    settings.pet_names.insert(next_id, name);
                    selected_pet_id = next_id;
                    next_id += 1;
                    if o.inspect {
                        entries.last().unwrap().host.expose_for_inspection()?;
                    }
                }
            }
            if distinct_colors {
                for (index, entry) in entries.iter_mut().enumerate() {
                    entry.pet.body_color = claude_mascot::palette::distinct_color(index);
                }
            }
            if save {
                settings.remember_pets(entries.iter().map(|e| (e.pet.id, e.pet.body_color)));
                keep_settings(&settings, &o.config, &tray, &mut save_told);
            }
            if language_changed {
                if let Some(panel) = preferences.as_mut() {
                    panel.retranslate();
                }
                for e in &mut entries {
                    e.pet.bubble = None;
                }
            }
            if open_preferences {
                if preferences.is_none() {
                    match claude_mascot::preferences::PreferencesWindow::new() {
                        Ok(panel) => preferences = Some(panel),
                        Err(error) => {
                            update_dialog(&error, false);
                        }
                    }
                }
                if let Some(panel) = preferences.as_mut() {
                    panel.show(panel_state(
                        &settings,
                        &entries,
                        selected_pet_id,
                        autostart,
                        &update_status,
                    ));
                    if std::mem::take(&mut focus_name) {
                        panel.focus_name();
                    }
                }
                open_preferences = false;
            }
            if let Some(panel) = preferences.as_mut() {
                if panel.is_visible()
                    && (save || now.duration_since(preferences_at) >= Duration::from_millis(200))
                {
                    panel.sync(panel_state(
                        &settings,
                        &entries,
                        selected_pet_id,
                        autostart,
                        &update_status,
                    ));
                    preferences_at = now;
                }
            }
            if update_was_automatic && (!settings.auto_updates || !settings.auto_install_updates) {
                pending_update = None;
                update_in_progress = false;
                if let UpdateStatus::Downloading(version) | UpdateStatus::Ready(version) =
                    &update_status
                {
                    update_status = UpdateStatus::Available(version.clone());
                }
            }
            if let Some(staged) = pending_update.as_ref().filter(|_| {
                !entries.iter().any(|e| e.drag.is_some())
                    && !world.fullscreen_active()
                    && preferences.as_ref().is_none_or(|panel| !panel.is_visible())
            }) {
                settings.remember_pets(entries.iter().map(|e| (e.pet.id, e.pet.body_color)));
                // The new version starts with what the file says.
                let started = settings.save(&o.config).and_then(|()| {
                    let config = std::fs::canonicalize(&o.config).map_err(|e| e.to_string())?;
                    let args = vec![
                        "--skip-update-check".into(),
                        "--config".into(),
                        config.to_string_lossy().into_owned(),
                        "--pets".into(),
                        entries.len().to_string(),
                    ];
                    claude_mascot::update_apply::schedule(staged, &program_file()?, &args)
                });
                match started {
                    Ok(()) => return Ok(()),
                    Err(e) => {
                        update_in_progress = false;
                        pending_update = None;
                        update_status = UpdateStatus::Failed(e.clone());
                        update_dialog(
                            &claude_mascot::localized_format!(
                                "Could not start the update: {e}",
                                "Не удалось запустить обновление: {e}"
                            ),
                            false,
                        );
                    }
                }
            }
            // Games of their own may be off. One that was asked for is played.
            social.enabled = settings.social_enabled || asked_game;
            social.frequency = if settings.social_enabled {
                settings.effective_frequencies().social
            } else {
                0
            };
            behavior.set_settings(behavior_settings(
                settings.personal_space_min,
                settings.personal_space_max,
            ));
            let (month, day) = platform::local_date(settings::unix_now());
            let holiday = Holiday::on(month, day).filter(|_| settings.winter_hats);
            for entry in &mut entries {
                settings.apply_behavior(&mut entry.pet);
                entry.pet.set_size(settings.scale);
                entry.pet.holiday = holiday;
            }
            social.update(0.0, entries.iter_mut().map(|entry| &mut entry.pet), &world);
            asked_game &= social.is_busy();
            typing.set_enabled(settings.avoid_typing && presence != Presence::Resting);
            world.typing = typing.zone();
            // The commands above may have sent the pets away or called them back.
            // The next pass does what a change needs; this one only draws it.
            let here = presence_of(&settings, &world).here();
            if here && holiday == Some(Holiday::NewYear) {
                let since = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                let unix = since.as_secs();
                let seconds = platform::local_seconds(unix) as f64
                    + f64::from(since.subsec_millis()) / 1000.0;
                // Told in every pass: pets that were hidden for a moment go on.
                if let Some(left) = settings::year_ends_in(platform::local_date(unix), seconds) {
                    social.new_year(left);
                }
            }
            if !here {
                accumulator = 0.0;
                social.cancel_fireworks();
            } else {
                while accumulator >= 1.0 / claude_mascot::timing::SIMULATION_HZ as f64 {
                    physics_steps += 1;
                    for e in &mut entries {
                        e.pet
                            .update(1.0 / claude_mascot::timing::SIMULATION_HZ as f64, &world);
                    }
                    contacts.update(
                        1.0 / claude_mascot::timing::SIMULATION_HZ as f64,
                        entries.iter_mut().map(|entry| &mut entry.pet),
                        &world,
                    );
                    behavior.update(
                        1.0 / claude_mascot::timing::SIMULATION_HZ as f64,
                        entries.iter_mut().map(|entry| &mut entry.pet),
                        &world,
                    );
                    social.update(
                        1.0 / claude_mascot::timing::SIMULATION_HZ as f64,
                        entries.iter_mut().map(|entry| &mut entry.pet),
                        &world,
                    );
                    accumulator -= 1.0 / claude_mascot::timing::SIMULATION_HZ as f64;
                }
            }
            // Input dispatch can consume time, especially with a high-rate mouse.
            // Test the deadline after handling input rather than using a stale time.
            let render_at = Instant::now();
            let render_due = pacer.due(render_at);
            let dragging = entries
                .iter()
                .any(|e| e.drag.as_ref().is_some_and(|d| d.moved));
            if dragging {
                dragging_seconds += elapsed;
            } else {
                last_drag_frame = None;
            }
            tray.set_menu_state(menu_state(&settings, &entries[0].pet, entries.len()));
            tray.set_tooltip(&tray_tooltip(&settings));
            let pets = entries.len();
            for e in &mut entries {
                e.host.set_menu_state(menu_state(&settings, &e.pet, pets));
                e.host.set_visible(here);
                if !here {
                    e.pet.note_desktop_hidden();
                } else if render_due {
                    let changed = renderer.repaint_fit(
                        &mut e.picture,
                        &e.pet,
                        settings.show_bubbles,
                        settings.scale,
                        e.pet.fit(),
                    );
                    let x = (e.pet.pos.x - FEET_X * settings.scale).round() as i32;
                    let y = (e.pet.pos.y - FEET_Y * settings.scale).round() as i32;
                    if e.host.present_changed(e.picture.pixels(), changed, x, y)? {
                        window_updates += 1;
                    }
                    e.pet.note_desktop_presented(false);
                    presented_frames += 1;
                    if e.pet.state == claude_mascot::engine::State::Activity {
                        activity_presented_frames += 1;
                    }
                    if e.pet.social.is_some() {
                        social_presented_frames += 1;
                    }
                    if e.drag.as_ref().is_some_and(|d| d.moved) {
                        drag_presented_frames += 1;
                        let presented_at = Instant::now();
                        if let Some(previous) = last_drag_frame {
                            max_drag_frame_interval = max_drag_frame_interval
                                .max(presented_at.duration_since(previous).as_secs_f64());
                        }
                        last_drag_frame = Some(presented_at);
                    }
                }
            }
            #[cfg(target_os = "linux")]
            if on_trial && frames > 0 && start.elapsed() >= Duration::from_secs(5) {
                on_trial = false;
                claude_mascot::update_apply::settled();
            }
            if render_due {
                frames += 1;
                pacer.advance(render_at);
            }
            if !here {
                NativeHost::wait(100);
            } else {
                NativeHost::wait_precise(pacer.time_until_due(Instant::now()));
            }
        }
        if let Some(path) = o.trace {
            let result = serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "native_frames": frames,
                "presented_frames": presented_frames,
                "window_updates": window_updates,
                "activity_presented_frames": activity_presented_frames,
                "social_presented_frames": social_presented_frames,
                "drag_presented_frames": drag_presented_frames,
                "dragging_seconds": dragging_seconds,
                "max_drag_frame_interval_ms": max_drag_frame_interval * 1000.0,
                "physics_steps": physics_steps,
                "target_fps": settings.target_fps,
                "world_snapshots": snapshots,
                "cursor_samples": cursor_samples,
                "desktop_icon_count": world.windows.iter().filter(|w| w.is_desktop_icon).count(),
                "desktop_perches": settings.desktop_perches,
                "auto_reactions": settings.auto_reactions,
                "personal_space_min": settings.personal_space_min,
                "personal_space_max": settings.personal_space_max,
                "activity_intensity": settings.activity_intensity,
                "behavior_decisions": behavior.decision_count,
                "spacing_actions": behavior.steering_count,
                "contacts": contacts.contact_count,
                "strong_impacts": contacts.strong_impacts,
                "pet_states": entries.iter().map(|entry|serde_json::json!({"id":entry.pet.id,"state":format!("{:?}",entry.pet.state),"x":entry.pet.pos.x,"y":entry.pet.pos.y,"vx":entry.pet.vel.x,"vy":entry.pet.vel.y})).collect::<Vec<_>>(),
                "elapsed_seconds": start.elapsed().as_secs_f64(),
                "pets": entries.len(),
                "social_started": social.stats.started,
                "social_completed": social.stats.completed,
                "social_cancelled": social.stats.cancelled,
                "exit": "clean"
            });
            std::fs::write(path, serde_json::to_vec_pretty(&result).unwrap())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    #[cfg(test)]
    mod native_pointer_tests {
        use super::*;
        use claude_mascot::engine::State;

        fn pending(moved: bool) -> Option<Drag> {
            Some(Drag {
                offset: Vec2::new(12., 20.),
                start: Vec2::new(100., 100.),
                samples: claude_mascot::timing::DragVelocity::default(),
                moved,
            })
        }

        #[test]
        fn cancelled_press_is_not_a_pet_or_an_animation_change() {
            let mut pet = Pet::new(1, Skin::Claude, Vec2::new(100., 100.));
            pet.state = State::Idle;
            let mut drag = pending(false);
            finish_pointer_drag(&mut drag, &mut pet, None);
            assert!(drag.is_none());
            assert_eq!(pet.state, State::Idle);
            assert_eq!(pet.hearts, 0.);
            finish_pointer_drag(&mut drag, &mut pet, Some((Instant::now(), Vec2::default())));
            assert_eq!(pet.state, State::Idle);
            let mut drag = pending(false);
            finish_pointer_drag(&mut drag, &mut pet, Some((Instant::now(), Vec2::default())));
            assert_eq!(pet.state, State::Happy);
            assert!(pet.hearts > 0.);
        }

        #[test]
        fn capture_loss_drops_at_last_pose_without_throw_or_affection() {
            let mut pet = Pet::new(1, Skin::Claude, Vec2::new(100., 100.));
            let last = Vec2::new(200., 300.);
            pet.drag_from_pointer(last, Vec2::new(188., 265.), Vec2::new(1700., -800.));
            let before = pet.satisfaction;
            let mut drag = pending(true);
            finish_pointer_drag(&mut drag, &mut pet, None);
            assert!(drag.is_none());
            assert!(!pet.dragging);
            assert_eq!(pet.state, State::Fall);
            assert_eq!(pet.pos, last);
            assert_eq!(pet.vel, Vec2::default());
            assert_eq!(pet.satisfaction, before);
            assert_eq!(pet.hearts, 0.);
            pet.update(1. / 60., &World::default());
            assert_eq!(pet.pos.x, last.x);
            assert!(pet.pos.y > last.y);
        }
    }
}

#[cfg(all(test, windows))]
mod update_choice_tests {
    use super::{update_choice, UpdateChoice};
    use claude_mascot::update::ReleaseInfo;

    fn release(tag: &str) -> ReleaseInfo {
        ReleaseInfo {
            kind: claude_mascot::update::AssetKind::Msi,
            executable_sha256: Some("0".repeat(64)),
            version: "1.2.3".into(),
            tag: tag.into(),
            url: "https://github.com/example/mascot/releases/download/v1.2.3/app.exe".into(),
            sha256: "0".repeat(64),
            size: 1,
        }
    }

    #[test]
    fn msi_downloads_installer_and_portable_keeps_exe_update_path() {
        assert!(matches!(
            update_choice(true, "example/mascot", &release("v1.2.3")),
            Ok(UpdateChoice::DownloadMsi)
        ));
        let mut portable = release("v1.2.3");
        portable.kind = claude_mascot::update::AssetKind::Executable;
        assert!(matches!(
            update_choice(false, "example/mascot", &portable),
            Ok(UpdateChoice::DownloadExe)
        ));
    }

    #[test]
    fn msi_release_link_rejects_untrusted_repository_or_tag() {
        assert!(update_choice(true, "example/mascot/attacker", &release("v1.2.3")).is_err());
        assert!(update_choice(true, "example/mascot", &release("v1.2.3/other")).is_err());
    }
}
