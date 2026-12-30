<div align="center">

# Claude Mascot

**A little pixel company for your Windows desktop.**

Your Claudes rummage in the recycle bin, peep into your folders, ride on your
windows, play together, and sometimes build a tower.

![Four Claudes wave, stretch, dance and look around, then build a tower](docs/images/claude-hero.gif)

[![CI](https://github.com/GredesCerber/claude-mascot/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/GredesCerber/claude-mascot/actions/workflows/rust.yml)
[![Latest release](https://img.shields.io/github/v/release/GredesCerber/claude-mascot?label=release)](https://github.com/GredesCerber/claude-mascot/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/GredesCerber/claude-mascot/total)](https://github.com/GredesCerber/claude-mascot/releases)
![Windows 10/11 x64](https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4)
![Rust](https://img.shields.io/badge/Rust-native-B7410E)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[**Download for Windows**](https://github.com/GredesCerber/claude-mascot/releases/latest) ·
[Linux, for trying out](#linux-for-trying-out) ·
[Report a bug](https://github.com/GredesCerber/claude-mascot/issues) ·
[Build from source](rust/README.md) ·
**English** | [Русский](README.ru.md)

*The animation above runs scripted commands through the app's real simulation and renderer; no frame is assembled by hand.*

</div>

## Your desktop is their playground

| The recycle bin | Your folders | Your mouse |
| :---: | :---: | :---: |
| ![Claude jumps into the recycle bin and rummages in the paper](docs/images/claude-bin.gif) | ![Claude dives into a folder and gets stuck with its legs in the air](docs/images/claude-folder.gif) | ![Claude pokes a mouse pointer that lies still with a stick](docs/images/claude-mouse.gif) |
| Rummages, or comes to look when you throw something away. | Lifts the cover, pulls something out, gets stuck, or hides. | Leave it alone for a while, and somebody comes to poke it. |

**Drag a window** with a Claude on top, and it surfs. Shake it, and it gets dizzy.

![The user drags a window to and fro, and the Claude on top of it surfs](docs/images/claude-surf.gif)

**Build towers** by hand, up to four at once. They compare whose is higher, and one good throw
knocks over the whole row.

![A thrown Claude knocks over three towers in a row, and the friends hold up marks for it](docs/images/claude-domino.gif)

They know where things are and what kind of thing an icon is, never its name or what is in it.
Of the recycle bin they see only how many things are in it. They open, move and delete nothing.
The program does not see which keys you press in other programs, and it looks at the title of a
window only to notice that it has changed.

## Meet the company

Keep one Claude or a whole crew of up to eight, each with its own name and color.
Your lineup, palette, and settings survive restarts and updates, and you can save
several lineups and switch between them.

![Eight colorful Claudes waving, typing, dancing, stretching, and resting](docs/images/claude-company.png)

| Time to work | Time to stack up |
| :---: | :---: |
| ![Claude typing on a laptop](docs/images/claude-laptop.png) | ![Four Claudes of different colors forming a tower](docs/images/claude-tower.png) |
| Claude opens a laptop, types for a bit, then puts it away. | The pets jump up one at a time, then climb back down. |

| Flag in the wind | Confetti | Barbell |
| :---: | :---: | :---: |
| ![Claude with a flag, then blown up the pole by the wind](docs/images/claude-flag.gif) | ![Claude with a party popper and a heap of confetti](docs/images/claude-confetti.gif) | ![Claude struggling with a barbell and lifting it](docs/images/claude-workout.gif) |

## What they do

- **Live on your desktop.** Wander, rest, nap, dance, stretch, or pick from
  41 animated activities, each with its own start, action and ending.
- **Notice you.** Watch the nearby cursor and wave back when you wiggle the mouse.
  Now and then they chase the cursor for one to three short runs, then rest.
- **Play on your icons.** They jump into the recycle bin, climb into folders and knock on programs.
  Move an icon from under a pet, and it wonders, falls and goes after it.
- **Notice your computer.** They dance when a song plays, are a cuckoo clock at the full hour, get
  tired with the battery, and are glad when you come back.
- **Play with your windows.** Open a folder and a pet leafs through its own papers. They read
  along, knock on the pane, polish it, do chin-ups on the edge, type along when you type, and miss a window you close.
- **Explore windows.** Pick landing spots, crouch before jumping, climb along
  window edges, and hop back down. Let go of a pet beside an edge, and it holds on and climbs up. Throw one against
  the side of a window, and it sticks to it and slides down.
- **Play together.** Twelve kinds of social play: greetings, high-fives, dancing,
  sharing a laptop, tag, a train, snowballs, presents, leapfrog for 2–10 jumps, towers of 2–8 pets
  and more. You can stack a tower by hand, and friends catch a pet that you throw.
- **Celebrate.** Ask for fireworks at any time. On nine holidays, from New Year to Halloween,
  they put on hats, three kinds for each. At midnight on 31 December they count down and light
  rockets and sparklers.
- **Bounce around.** Bump into each other, pass on momentum, and bounce off walls
  or the ceiling. A taskbar popping up beneath a pet gives it a gentle bounce.
- **Tell you why they can't play.** If the ceiling is too low, space is tight, or
  friends are busy, the pet says so.

![Claudes waving, sleeping, dancing, and climbing a window edge](docs/images/claude-moments.png)

**Holiday hats.** Valentine's Day, Women's Day, April Fools' Day, Space Flight Day, Earth Day,
Children's Day, Teachers' Day and Halloween, a column for each. On New Year there are others.

![Claudes in holiday hats: hearts, flowers, a jester's cap, a rocket, a globe, a propeller cap, books, a pumpkin and more](docs/images/claude-holidays.png)

**Climb a window.** The pet walks to the edge, climbs it and stands on top.

![A Claude walks to a window, climbs its edge and stands on top](docs/images/claude-climb.gif)

**Catch the cursor.** The pet chases the pointer, grabs it and hangs on until you shake it off.

![A Claude chases the cursor, hangs from it by its hands and gets shaken off](docs/images/claude-cursor.gif)

## Install and run

No account, subscription or API key is needed: there is no AI inside, the pets live by the
program's own rules. It goes online only to look for its own updates on GitHub, and you can
switch that off. Python, Rust or a separate runtime are not needed either.

### Windows 10/11

1. Open the [latest release](https://github.com/GredesCerber/claude-mascot/releases/latest).
2. Under **Assets**, download **`claude-mascot-<version>-x64.msi`** and open it. It needs no
   administrator rights.
3. Launch **Claude Mascot Rust** from the Start menu.

**Windows may warn you** about an unknown app, because the files are not signed. To go on,
choose **More info**, then **Run anyway**. If you want to be sure first, compare the checksum
of the file (`Get-FileHash <file>` in PowerShell) with its line in **SHA256SUMS** of the same
release: if they match, it is the file published here. Capital or small letters do not matter.

The program starts in English. For Russian, right-click a pet and choose
**Settings… → Program → Language**.

Uninstall from Windows Settings or with the Start menu shortcut. Launch at startup is off by
default.

**Or with one line.** Open cmd or PowerShell from the Start menu and paste:

```powershell
powershell -c "irm https://raw.githubusercontent.com/GredesCerber/claude-mascot/main/rust/install-windows.ps1 | iex"
```

It downloads the installer of the newest release, checks its SHA-256, installs it and starts
the pet. [The script](rust/install-windows.ps1) is short, have a look first if you like.

**Portable option:** download `claude-mascot-windows-x64.zip`, extract it, and run
`claude-mascot.exe`.

### Linux, for trying out

For x86-64, no root needed. The pets live on an X11 desktop; on Wayland they go through its
XWayland layer and can do less, for example they do not climb windows. This was tested only
automatically, on a simulated X11 screen, not on a real Linux desktop, so expect rough edges.
[What works and what does not](rust/docs/linux.md).

```sh
curl -fsSL https://github.com/GredesCerber/claude-mascot/releases/latest/download/install-linux.sh | sh
```

Start **Claude Mascot** from the menu of your desktop. `claude-mascot --uninstall` removes it.

### Updates

The app looks for new releases of this repository and asks before it installs one. Say yes, and
it downloads the file, compares its checksum with the one GitHub gives, installs it and
restarts; your settings stay. **Update at once, without asking** in the settings skips the
question. The portable edition always asks; it replaces its own `.exe` and puts the old one back
if that fails.

The checksum proves that the file is the one published here, not who published it: the files are
not signed. See [how updates work](rust/docs/updates.md) (in Russian) and
[what was checked](rust/docs/security-review.md).

## Controls

| Action | What happens |
| --- | --- |
| Left-click | Pet your Claude |
| Hold the left button and drag | Pick up and move the pet |
| Let go beside the edge of a window | It holds on and climbs up |
| Release quickly while moving | Throw the pet |
| Double-click | Jump |
| Right-click a pet | Its menu: scenes, games, name and color, do not disturb, settings |
| Click the tray icon | A menu for all of them, with the settings; works also while they are hidden |
| Wiggle the cursor near a pet | The pet may wave back |

![The cursor picks up a Claude, throws it, and the pet bounces off the screen edge and lands](docs/images/claude-throw.gif)

## Make it yours

| A pet's menu | Settings |
| :---: | :---: |
| ![Menu of a pet with its picture, name and mood](docs/images/menu-pet.png) | ![Settings window: pets, their names and colors](docs/images/settings-pets.png) |

**Do not disturb** in every menu hides the pets for half an hour, an hour, until
tomorrow or until you bring them back. They return by themselves, also after a restart.

**Settings…** is in the menu of every pet and of the tray icon. It opens a window with five sections:

- **Pets:** name and color of each one, size of all from 75% to 300%, saved companies.
- **Activities:** give a pet a command, start a game for several, or play any of the
  41 scenes from a gallery with live previews and search.
- **Character:** how often pets wander, play, climb, chase the mouse, talk and perform.
  Four cards set everything at once, from *Only when I ask* to *Chaos*.
- **Desktop:** pets keep clear of the place where you type, hide while a game or a film
  fills the screen, may play on icons and, as an experiment, sit on buttons and
  fields inside windows. The program knows where things are and what kind
  of thing an icon is, never the text, the names of files or what is in them.
- **Program:** language (English by default, Russian available), start with Windows,
  30 to 240 frames per second, updates.

Preferences are stored in `%LOCALAPPDATA%\claude-mascot-rust\settings.json`, on Linux in
`~/.config/claude-mascot-rust/settings.json`.

## What I built on top of the original

This project started from [kerimovernes/claude-mascot](https://github.com/kerimovernes/claude-mascot),
a Python desktop pet (10 commits, all dated 2026-10-19). Everything after that, from
2026-11-04 on, was done in this repository under my direction. Figures are as of v0.25.0 (2026-12-30).

| | Original (Python) | This repository |
| --- | --- | --- |
| Stack | Python + PyQt6, about 2.5k lines | Native Rust on Win32 and X11, ~93k lines plus ~14k lines of tests |
| Platforms | Linux (KDE) and Windows | Windows 10/11 x64, Linux x86-64 for trying out; the Python version is kept |
| Pets | Claude and a second character | Up to 8 Claudes with names, colors and saved lineups |
| Behavior | Walk, sleep, climb windows, peek at videos, catch the cursor | Physics with collisions and throws, window exploration, play with the user's windows and desktop icons, 41 activities, 12 kinds of social play |
| Interface | Right-click menu | Menus with do not disturb, settings window, animation gallery with search, English and Russian |
| Delivery | Install script that sets up Python | MSI, portable ZIP and one file for Linux, 46 published releases, in-app updates with digest checks |
| Quality | No tests or CI | 873 tests, CI on Windows and Linux, there also on a virtual desktop |

**Main pieces of work**

- **Native rewrite.** A Windows app in Rust with no runtime to install: layered Win32
  windows, DPI awareness, tray menu, a bounded message pump and frame pacing
  ([architecture](rust/docs/architecture.md)).
- **Deterministic simulation.** The engine works on a snapshot of the desktop and never
  draws or touches other apps. Physics runs at 240 Hz independently of the 30–240 FPS
  render rate, so behavior can be tested headless, including in CI on Linux
  ([behavior model](rust/docs/behavior-model.md)).
- **Social play and physics.** Contacts, impulses, bounces and dizzy recovery; pair
  scheduling for up to eight pets; towers and leapfrog that run through the same
  coordinator as everything else ([social play](rust/docs/social-play.md)).
- **41 authored animations.** Every scene is drawn in code on one animated body and has
  its own start, action and ending. They were merged from the 78 scenes of 0.17.
- **Release pipeline.** Tag-driven GitHub Actions build the EXE, MSI and ZIP, publish
  SHA256SUMS and verify asset digests. The app installs updates itself: the portable EXE
  is replaced with rollback on failure, MSI upgrades go through Windows Installer and
  keep settings ([updates, in Russian](rust/docs/updates.md), [MSI](rust/docs/msi.md)).
- **Tests as the safety net.** Regression scenarios for motion, contacts and social
  scenes, an internal security review of the updates by AI agents
  ([what they found and what remains](rust/docs/security-review.md)),
  and images for this README exported by the renderer itself.

**Timeline.** First Rust build 2026-11-04 · own release and update channel v0.7.1
on 2026-11-09 · settings and gallery search v0.12.0 on 2026-11-11 · authored timelines
for all 78 activities v0.14.0 on 2026-11-17 · full gallery redraw v0.15.0 on 2026-12-17 ·
all movement, scenes and games redrawn v0.18.0, new menus and settings v0.19.0 on 2026-12-23 ·
reviewed updates v0.20.0, a tenth of the processor load v0.20.1, towers by hand, winter games
and a first version for Linux v0.21.0 on 2026-12-24 · play with windows v0.22.0 on 2026-12-25 ·
play on the desktop icons v0.23.0, several towers and dominoes v0.24.0 on 2026-12-26 ·
hats for eight more holidays v0.25.0 on 2026-12-30.
See all [releases](https://github.com/GredesCerber/claude-mascot/releases).

**How it was built.** AI-assisted development: I set the goals, planned the features,
tested the builds and published the releases, while AI coding agents (OpenAI Codex and
Claude Code) wrote much of the code. Their commits are visible in the history.

## Development

**The project is finished.** Faults still get fixed, so [bug reports](https://github.com/GredesCerber/claude-mascot/issues)
are welcome; new scenes and games are not planned.

The Windows source lives in [`rust/`](rust/README.md). The Claudes are drawn in code:
pixel poses and props share one visual style, while movement and physics stay smooth.

```powershell
cd rust
cargo test --locked
cargo run --release -- --pets 4
```

[Build and verification](rust/README.md#build-and-verification) ·
[Architecture](rust/docs/architecture.md) ·
[Behavior and collisions](rust/docs/behavior-model.md) ·
[Social play](rust/docs/social-play.md) ·
[Regenerating README images](docs/images/README.md) ·
[Contributing](CONTRIBUTING.md)

## Credits and license

The original Python/Linux implementation by kerimovernes is preserved at the repository
root; see [LEGACY-PYTHON.md](LEGACY-PYTHON.md). Credits and asset provenance are in
[ATTRIBUTION.md](ATTRIBUTION.md).

The code and documentation I added are released under the [MIT License](LICENSE). The
original Python files and the Claude character are not covered; see the license file
for details.

This is an independent community project. It is not an official Anthropic product,
and Claude is a trademark of Anthropic.
