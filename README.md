<div align="center">

# Claude Mascot Rust

**A little pixel company for your desktop.**

Your Claudes wander around, watch the cursor, pull out their laptops,
play together, and sometimes build a tower.

![Eight colorful Claudes waving, typing, dancing, stretching, and resting](docs/images/claude-company.png)

[**Download for Windows**](https://github.com/GredesCerber/claude-mascot/releases/latest) ·
[Report a bug](https://github.com/GredesCerber/claude-mascot/issues) ·
[Documentation and build instructions](rust/README.md)

Windows 10/11 x64 · Native Rust · Up to 8 pets · No API keys required

</div>

## Meet the company

Keep one Claude or a whole crew, each with its own name and color.
Your lineup, palette, and settings survive restarts and updates.
You can save several lineups in Settings and switch between them.

| Time to work | Time to stack up |
| :---: | :---: |
| ![Claude typing on a laptop](docs/images/claude-laptop.png) | ![Four Claudes of different colors forming a tower](docs/images/claude-tower.png) |
| Claude opens a laptop, types for a bit, then puts it away. | The pets jump up one at a time, then climb back down. |

*These are frames from the app itself. The tower was built by the physics simulation, not assembled from separate poses.*

| Flag wave | Confetti | Two reps |
| :---: | :---: | :---: |
| ![Claude waving a flag](docs/images/claude-flag.gif) | ![Claude stomping and tossing confetti](docs/images/claude-confetti.gif) | ![Claude lifting and lowering a dumbbell](docs/images/claude-workout.gif) |

*The GIFs above were exported from the app’s renderer.*

## What they do

All 75 scenes from the original pack have their own actions and endings. Three
extra scenes add flag waving, confetti stomps, and dumbbell workouts.

- **Live on your desktop.** Wander, rest, nap, dance, stretch, or pick from 78 activities.
- **Notice you.** Watch the nearby cursor and wave back when you wiggle the mouse.
  Sometimes they chase the cursor for one to three short runs, then rest.
- **Explore windows.** Pick different landing spots, crouch before jumping,
  climb along window edges or surfaces, and hop back down.
- **Play together.** High-five, dance, play tag, leapfrog for 2–10 jumps, or build
  towers with 2–8 available pets.
- **Bounce around.** Bump into each other, pass along momentum, and bounce off
  walls or the ceiling. A taskbar popping up beneath a pet gives it a gentle bounce.
- **Tell you why they can’t play.** If the ceiling is too low, space is tight, or
  friends are busy, the pet says so.

![Claudes waving, sleeping, dancing, and climbing a window edge](docs/images/claude-moments.png)

## Install and run

1. Open the [latest release](https://github.com/GredesCerber/claude-mascot/releases/latest).
2. Download and install **`claude-mascot-<version>-x64.msi`**.
3. Launch **Claude Mascot** from the Start menu.

You don’t need Python, Rust, or a separate runtime. Uninstall from Windows
Settings or use the Start menu uninstall shortcut. Launch at startup is off by default.

**Portable option:** Download `claude-mascot-windows-x64.zip`, extract it, and run
`claude-mascot.exe`.

### Updates

The app checks this repository’s releases for new versions. On an MSI install,
confirm **Update now** once and the app downloads and verifies the package,
installs it, and restarts. You can opt in to fully automatic installation in
Settings. Your pets’ colors, names, and lineup are preserved.

The portable edition has its own confirmation flow for replacing the EXE.
See [how updates work](rust/docs/updates.md).

## Controls

| Action | What happens |
| --- | --- |
| Left-click | Pet your Claude |
| Hold the left button and drag | Pick up and move the pet |
| Release quickly while moving | Throw the pet |
| Double-click | Jump |
| Right-click a pet or the tray icon | Open commands and settings |
| Wiggle the cursor from side to side near a pet | The pet may wave back |

Manual commands start an activity on demand. Automatic cursor chases are rare;
a separate command starts a continuous chase.

## Make it yours

Use the size slider to scale the whole crew from 75% to 300% in 5% steps.
Right-click a pet or the tray icon and choose **Open settings…** to open the
separate dark preferences window.

- **Appearance:** Change individual colors, scale, and speech bubbles.
  Assign different palette colors to the whole crew in one click.
- **Pause:** While paused, **Resume** is the first item in the pet and tray menus.
- **Actions:** Give the selected pet a command or start a group activity.
  Group activities need at least two pets.
- **Behavior:** Adjust overall activity and how often pets wander, play, explore,
  chase, and talk. Pick from three presets, from calm to chaotic.
  **Quiet mode** turns off new automatic walks, activities, cursor chases and
  game invitations for all pets. Unlike Pause, it still lets you pet, drag or
  give commands. Switch it off to use your saved rates again.
- **Friends:** Add, remove, or rename pets, save lineups, adjust spacing, and
  bring every pet back on screen.
- **Windows & icons:** Let pets jump onto desktop shortcuts and try
  experimental perches inside windows.
- **System & FPS:** Launch at startup, hide in fullscreen, or set a frame limit
  from 30 to 240 FPS. Physics runs independently of rendering. The interface
  defaults to English. To switch to Russian, choose **Language → Русский** here.
- **Gallery:** Browse 78 animations with live previews in the selected pet’s color.
  Search by name or group and see each scene’s duration. Double-click, press Enter,
  or use the play button to start the selected animation.
- **Updates:** Check for a new version and choose how to install it.

Ctrl+Tab and Ctrl+Shift+Tab switch sections. Ctrl+F opens the gallery search;
**Clear** restores the full list. Esc closes Settings without stopping the pets.
Changes apply immediately. Spacing values accept either a decimal point or comma.
Preferences are stored in `%LOCALAPPDATA%\claude-mascot-rust\settings.json`.

### Experimental perches inside windows

The perch settings let pets land on supported input fields and separators in
the active window. This is off by default and depends on the geometry the
application exposes through Windows UI Automation. The app reads geometry,
not field text.

Chat messages, virtualized lists, and arbitrary panels aren’t supported.
Standard perches on windows and desktop shortcuts work independently.

## Development

Windows source code lives in [`rust/`](rust/README.md). The Claudes are drawn
in code: pixel poses and details share one visual style, while movement and
physics stay smooth. The gallery here comes from the same renderer and
[can be regenerated with one command](docs/images/README.md).

[Build and verification](rust/README.md#build-and-verification) ·
[Architecture](rust/docs/architecture.md) ·
[Behavior and collisions](rust/docs/behavior-model.md) ·
[Social play](rust/docs/social-play.md) ·
[Contributing](CONTRIBUTING.md)

## Project origins

The Windows version grew out of [kerimovernes’s claude-mascot](https://github.com/kerimovernes/claude-mascot).
This is an independent community project, not an official Anthropic product.
The original Python/Linux implementation is preserved. Its instructions are in
[LEGACY-PYTHON.md](LEGACY-PYTHON.md).

See [ATTRIBUTION.md](ATTRIBUTION.md) for credits and asset provenance.
