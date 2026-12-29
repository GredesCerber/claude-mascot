# Claude Mascot Rust

Windows-first native Rust port maintained at [GredesCerber/claude-mascot](https://github.com/GredesCerber/claude-mascot).
Version 0.14.0 adds individually authored action timelines for all 75 source concepts plus flag, confetti and dumbbell scenes; the catalog now has 78 entries. Props share hand geometry and preserve the canonical Claude palette.

Version 0.13.3 reuses free display-name numbers, groups automatic cursor pursuits into 1–3 short runs followed by rest, and fixes frame-rate-dependent pointer motion and directional shake-off throws.

Version 0.13.2 adds a live 75–300% size slider and a direct settings entry in the context menu; Windows startup and fullscreen visibility controls are in the preferences window.

Version 0.13.1 frees internal input-field perches when the pointer enters, avoids occupied palette colors for new friends, and applies saved frequencies immediately at spawn.

Version 0.13.0 adds individual automatic-behavior frequencies and presets,
named pets and saved companies, safe return-to-screen placement, explicit
social refusals and approaches, and integrated five-pet regression scenarios.
Optional experimental UI perches support stable edit fields and separators in
the active window; they are disabled by default, read geometry only, and do not
support chat messages or virtualized rows. Provider-specific live testing remains.

The app keeps **Claude only** and includes
a separate native settings window, recoloring, personal space, collision
impulses, ordinary jump-over avoidance, leapfrog and group towers of up to eight.
It includes varied window/landing selection, deliberate approaches to window edges,
a 0.22-second pixel crouch before exploration jumps, voluntary ledge descent,
desktop-icon perches, adaptive jumps, cursor/Explorer reactions,
41 activities (merged from the 78 of version 0.17) and nine friendly social activities.
Hard hits now produce bounded tumbling, bounces and a short dizzy recovery.
Floating windows can be reached by a hop to their side followed by climbing;
safe routes are chosen randomly rather than by shortest distance. Covered desktop
icons release their occupants under gravity, including after Alt+Tab.
Version 0.7.1 establishes this fork's own release/update channel and migrates
the old upstream update setting while keeping other preferences.
The original [Python/Linux application](https://github.com/kerimovernes/claude-mascot)
is preserved at the repository root. See [attribution](../ATTRIBUTION.md).

Claude was already drawn in code. Its body, face, limbs and laptop are small
pixel rectangles in a premultiplied BGRA buffer presented by Win32 layered
windows. No GIF, external sprite atlas or graphics runtime is needed.
Rendering rate is independent of the 240 Hz physics loop.

## Install and remove

For Linux see [Linux](docs/linux.md). Windows 10/11 x64. No Python or Rust runtime is required.
Use the per-user MSI for shortcuts, upgrades and removal through Windows
Settings or the Start Menu uninstall shortcut. See [MSI packaging](docs/msi.md)
and [publishing to winget](docs/winget.md). `install-windows.ps1` installs that MSI from the
newest release with one line, see [MSI packaging](docs/msi.md#one-line).
MSI installs download verified installer updates, apply them through Windows
Installer and restart the pet. Automatic checking and installation can be disabled
in Settings. Checking is enabled by default; silent installation requires the
switch "Update at once, without asking". Without it, one confirmation installs the
update directly, without opening a release webpage. See [updates](docs/updates.md).

Alternatively, extract the portable ZIP and run `claude-mascot.exe`.
`Install.ps1` copies the portable application to
`%LOCALAPPDATA%\claude-mascot-rust` and creates shortcuts.
Autostart is off by default; use Settings… → Program or `Install.ps1 -Autostart` to enable it.
`Uninstall.ps1` removes the portable installation and its own startup entry.
Settings are preserved unless `-RemoveSettings` is supplied.
The built-in updater serves portable copies too; see [updates](docs/updates.md).
Keep a portable copy in a folder of its own.

## Controls

Click to pet, drag with the left button to carry, release quickly to throw,
double-click to jump. Right-click a pet for its menu, click the tray icon for the menu of
all pets. Choose **Settings…** for the modeless control window, or launch with `--settings`.
Every change applies immediately. Closing the window leaves the pets running.

| Menu of a pet | Actions |
| --- | --- |
| Pet, Show a scene | A stroke; a random scene, none of the last few |
| What to do | Dance, wave, jump, walk, sit, sleep, climb a window, chase the mouse, laptop, stretch, look around, play with a window, fireworks |
| What to do → All scenes | All 41 scenes by group |
| Play together | Group tower, high five, tag, leapfrog, dance, shared laptop, comfort, rough play, snowballs, presents, a train, greeting, or their own choice |
| Do not disturb | Hide all pets for 30 minutes, an hour, until 8:00 of the next morning, or until you bring them back |
| Name and color…, Call another pet, Remove this pet | Up to eight pets; the last one stays |

The tray menu has *Do not disturb*, *Bring everyone back on screen*, *Build a tower* and
*Call another pet*. While the pets rest, *Bring the pets back* comes first and the tooltip
tells until when. A deadline survives a restart; starting the program by hand, a second
start while it runs, and any command for a pet end the rest. Update offers wait for it.

The window has five sections: Pets, Activities, Character, Desktop and Program. Ctrl+Tab
goes through them, Ctrl+F searches the scenes. The controls are those of Windows, so the
keyboard and screen readers work; a high-contrast theme replaces the program's colors.

**Keep clear of the place where I type** (Desktop, on by default) reads the rectangle of
the text caret, never text, keys or window titles, and only while there is input. Pets that
cover it take one walk to the side. Programs that do not report a caret change nothing.

Laptop opens for 1 second, types for 8 seconds and closes for 1 second.
Stretch lasts 2.5 seconds; look around lasts 2 seconds. These activities can
occasionally start while idle, or be selected from the menu.
An airborne command waits for landing. Dragging, jumping, a replacement command
or losing support interrupts the sequence and removes its prop.

Chase includes running, hopping and hanging from the cursor. Shake the cursor,
disable chase or choose Jump to release. The pet never moves the actual cursor.
It rebounds from screen walls and occasionally hops onto reachable window tops.
With user reactions enabled, nearby cursor movement can invite a short chase;
this ends automatically and never attaches the pet to the cursor. Explorer focus
or folder navigation can draw a brief glance and greeting. Desktop icon perches
use cached public UI Automation geometry; labels and paths are not collected.
Both features have switches of their own in the settings window. High jumps respect monitor headroom.
Explicit Sit or Sleep suppresses autonomous exploration; choose Wander to resume.
A pet told to sleep also wakes when you come back after a minute or more.
Rough throws reduce session-only satisfaction; petting helps it recover faster.

Friendly scenes require two available pets close together on the same floor or
window top. Each pet belongs to at most one pair. Drag, a new command, jumping,
loss of support or removal of either pet interrupts the scene. Pair selection
uses a 10 Hz scheduler and fixed-size storage; active poses advance with physics.
No full pet objects are cloned each step. Games and random scenes can be set to
*Never* under Character. Manual activities remain available then. Nearby gaze relaxes to neutral
when the cursor moves away, and does not override closed/blinking eyes.
Tag and leapfrog require a sufficiently wide shared runway. A tower gathers all
available pets on one support (up to eight), forms through real jumps, then
dismounts from the top down. Low ceilings or unsafe routes prevent the entire
group from starting. Busy, sleeping or manually controlled pets remain excluded.
See [social play](docs/social-play.md) and [desktop perches](docs/desktop-perches.md).

The default edge-to-edge settling range is 24–96 pixels at scale 1. Greeting,
dancing and comfort work from a distance; they do not pull pets into contact.
Safe ordinary encounters can trigger a jump over a friend. Strong throws use
body contacts and pass part of their velocity to the other pet. See
[behavior and contact](docs/behavior-model.md). Custom spacing is saved with
`--spacing 32:112`; the Desktop section also offers three presets.

Each live pet can be recolored independently. Presets and a system color picker
derive matching limb/shadow/highlight colors while preserving Claude's geometry.
The last selected color is saved as the default for new pets and future sessions.

Speech varies by event and activity: 300 scene lines (four per catalog entry)
plus 221 options for 44 reactions and social roles. Recent choices are remembered
to avoid immediate repeats; repeated clicks and ambient chatter have cooldowns.
Speech randomness is separate from physics and is reseeded for each native session.
Nearby friends take speaking turns so their bubbles do not overlap.

Each activity is a timed cosmetic scene with an entry, an action and an exit,
written as code in `src/rig/scenes/`. Every scene poses the same Claude: one body,
palette and pair of eyes for all of them. See [activities](docs/activity-pack.md).
The [visual style contract](docs/visual-style.md) defines the shared character.

Frame presets are 30, 60, 120, 144 and 240 FPS (default 60).
`claude-mascot.exe --fps 90` saves a custom limit from 30 to 240.
Actual frame rate depends on desktop load and hardware.

## Settings and migration

English is the default. Open **Settings → Program → Language** to switch to
**Русский** or back to **English**. The change takes effect immediately and is
saved. Gallery search understands both languages.

Installed copies and downloaded executables share the same per-user preferences.
Up to 0.18 there was a pause that froze the pets in view; a profile saved with it
opens as *Do not disturb* without an end, and a notification says how to end it.

Preferences: `%LOCALAPPDATA%\claude-mascot-rust\settings.json`,
separate from Python. Legacy pet selections now load as Claude.
The old custom-atlas field is ignored and omitted on the next save.
Other preferences, including FPS and scale, are retained.
The Rust port no longer includes character switching, combat or atlas loading.

## Build and verification

MSVC needs Visual Studio C++ Build Tools and the Windows SDK. The Rust version is
pinned in the repository's `rust-toolchain.toml`; rustup installs it on first use.
The verified Windows GNU alternative is:

```powershell
rustup toolchain install 1.100.1-x86_64-pc-windows-gnu --profile minimal
cargo +1.100.1-x86_64-pc-windows-gnu fmt --check
cargo +1.100.1-x86_64-pc-windows-gnu test --all-targets --locked
cargo +1.100.1-x86_64-pc-windows-gnu clippy --all-targets --locked -- -D warnings
cargo +1.100.1-x86_64-pc-windows-gnu build --release --locked
.\tools\Set-ExecutableIcon.ps1 -InputExe target/release/claude-mascot.exe -IconPath assets/claude-icon.ico
.\Build-Msi.ps1
```

`Build.ps1 -Package` uses the default Cargo toolchain to check, build,
embed the icon and package a portable ZIP. Executable QA arguments:

```powershell
.\target\release\claude-mascot.exe --preview .\previews
.\target\release\claude-mascot.exe --headless
.\target\release\claude-mascot.exe --pets 4
.\target\release\claude-mascot.exe --pets 8 --activity lifting-heavy-barbell
.\target\release\claude-mascot.exe --smoke-test 5 --trace .\smoke.json
```

### Display report

To check a mixed-DPI or multi-monitor setup, run this in PowerShell against the
installed app and paste the clipboard into an issue (releases after 0.17.0; it
takes a few seconds):

```powershell
& "$env:LOCALAPPDATA\claude-mascot-rust\claude-mascot.exe" --desktop-probe | Out-String | Set-Clipboard
```

The JSON lists the Windows build, DPI awareness, each monitor's rectangle, work
area, DPI and orientation, and the seams between monitors. The placement checks move
a transparent pet window to every monitor and across every seam, then compare the
requested place with the bounds and monitor the desktop compositor reports. They
cover window placement only: whether a pet looks sharp, walks across a seam without
a jump and stands on each taskbar still needs a look. The report also lists desktop
icon rectangles. It contains no names, titles or paths. Keep the pipe: the release
executable has no console, and PowerShell only waits for it when piped.

See [architecture](docs/architecture.md). Older plans and verification records
are kept in [docs/archive](docs/archive/README.md).
Runtime speech banks and their cooldowns are implemented in `dialogue.rs`.

This port does not provide complete Python parity. On Linux it is new, see
[Linux](docs/linux.md); windows on KDE Wayland are known to the Python version only; window route planning and media peek remain simplified.
Mixed-DPI hardware coverage, a complete clean-install/uninstall MSI cycle and a
published portable updater cycle remain separate acceptance checks. An installed
MSI upgrade from 0.7.1 to 0.8.0 was verified on the development machine.
