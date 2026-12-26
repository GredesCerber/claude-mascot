# Rust port architecture (0.10.0)

The Python application at the repository root is preserved. Rust is Windows-first
and Claude-only. Tagilla, weapons, atlas decoding and crack overlays were removed in 0.4.0.

| Module | Responsibility |
| --- | --- |
| lib.rs | Physical-pixel coordinates, rectangles, world/window snapshots |
| engine.rs | Deterministic physics, support tracking, mood, commands and timed activities |
| engine_exploration.rs | Ownership, cancellation and bounded progression of approach/crouch/flight/climb routes |
| engine_impact.rs | Bounded knock-back rotation, bounce budgets, manual interruption and dizzy recovery |
| exploration*.rs | Pure geometry for varied jump targets, edge approaches and voluntary descent |
| contacts.rs | Body contacts, swept crossings, scaled masses and impact impulses |
| behavior.rs | Personal space, safe jump-over avoidance and context decisions |
| stage.rs | Room for scenes: who may start one where, who steps off it, who answers it |
| preferences/ | The settings window. `pages.rs` and `spec.rs` describe a page as a list of controls, `controls.rs` changes the native ones where the list differs, `paint.rs` draws them, `commands.rs` hands input on to `acts.rs`, which turns it into the events of `model.rs`. `linux/preferences` shows the same pages and rules in a window that the program paints itself |
| palette.rs | User-selected body colors with consistent shading and readable eyes |
| social.rs | Fixed-capacity pair coordinator, stable IDs, 10 Hz selection, smooth timelines and cancellation |
| social_hands.rs, social_toys.rs, social_jury.rs, social_train.rs | Parts of the coordinator that answer the user's hand: towers by hand; catches, ninepins, visits, sleepers, marks for a throw; and the train |
| activities.rs | Catalog of scenes: stable IDs, slugs, titles, durations, and which entry was merged into which scene |
| rig/ | The animated body: a pose per state, hand-offs, springs, scenes, games, and the drawer |
| dialogue.rs / activity_dialogue.rs | Contextual phrase banks, the moment of every line of a scene (`MOMENTS`), independent speech RNG, recent-line history and chatter cooldowns |
| render.rs | Canvas, composition of a frame, body rotation, bubbles, transparent BGRA and PNG previews |
| letters.rs | The usual letters of speech, drawn once per size; the parsed font (over 10 MB) is not kept |
| platform.rs | Win32 windows, DPI, alpha hit testing, bounded message pump, capture, menus |
| menu.rs | What the menus of a pet and of the tray contain, as plain data, and the named command numbers shared with the settings window |
| native_menu.rs | Shows that data as a native popup menu with own painting; plain with high contrast |
| gdi.rs, visual_styles.rs | Shared GDI drawing; version 6 of the common controls without a manifest |
| presence.rs | Do not disturb: whether the pets are here and when they return |
| typing.rs, engine_typing.rs | The zone around the text caret (geometry only, own worker) and how pets keep clear of it |
| tray.rs | Notification-area icon on a hidden window of its own; a second start asks the running copy to show its pets |
| desktop.rs | Dedicated UIA worker, bounded cached desktop-icon geometry, stale-cache expiry |
| main.rs | Fixed-step simulation, frame deadlines, input routing, visibility and lifecycle |
| timing.rs | FPS pacing and rolling drag velocity |
| settings.rs | Versioned JSON and legacy character migration |
| media.rs | Background best-effort playback monitoring: the window of a video, and whether music plays |
| update*.rs | Portable staging, digest checks, rollback and MSI ownership safeguards |
| update_msi.rs | Read-only product inspection, per-user Windows Installer upgrade, installed digest verification and restart |

Each physics step advances pets, resolves contacts, updates free behavior, then
advances social scenes, using bounded storage and stable IDs. Owned scenes
exclude free steering; removed IDs release their context slots.

The engine consumes a World snapshot and never draws, creates windows, moves
the real cursor or sends input to other applications. Pet.pos is between its
feet. Surfaces follow native IDs across enumeration reordering; losing support
causes a fall. Window snapshots reuse vector capacity. Removing combat also
removes the host's per-physics-step cloning of all pets for pairwise interactions.

Physics advances at 240 Hz independently of the selected 30..240 render FPS.
Sprite poses and prop timelines share a stepped 12 Hz rendering clock.
World position, velocity, contacts and input keep their physics rate.
Each message pump processes at most 256 messages; consecutive captured moves
coalesce without crossing button/command boundaries. Visibility calls occur only
on changes. Render deadlines are checked after input. These safeguards preserve
the 0.3.1 drag performance fix.

Most frames look like the one before. `Renderer::repaint` compares the picture at
its logical size and enlarges only the part that differs, and
`NativeHost::present_changed` hands only that part to Windows, or nothing. Moving
a layered window costs about twenty times as much as painting in it (2 ms),
whatever its size and however it is done. So a pet window has an empty border of 64 px on each side: the pet moves
inside it, and when the border is used up the window goes along, just as far as the
pet does. It must not go back to the middle: Windows does not show a new place and
a new picture of a window at the same moment, so for one frame the pet would be
seen a border away (0.20.1 did that).

A pet that walks (20 to 350 px/s) has a second, click-through window, and the two
take turns (`Relay`): the second one goes ahead while it is empty, both show the pet,
the first one is emptied and follows, both show it, the second one is emptied. Each
step lasts two pictures of the monitor, so whatever is on the screen shows the pet
in its place. That takes two moves for about 70 px instead of one for every pixel.
No turn begins while the pet is held or has half-transparent pixels, which would be
darker for a moment. Nothing may take the rectangle of a window for that of the pet. `cargo run --release --example
paint_cost` measures the load.

Laptop is one timed state: open 0..1 s, type 1..9 s, close 9..10 s.
Stretch and LookAround last 2.5 and 2 seconds. The renderer derives poses and
props from state/time; props have no separate window or image decoder.
Airborne pose commands wait for landing. Drag, jump, replacement commands and
missing support interrupt activities. Seeded idle choices require support and
no active chase or drag. Bubbles are cosmetic and do not observe actual typing.

Social pairs reserve at most two pets on the same physical support; independent
pair slots and cooldowns prevent one pet from joining two scenes. The coordinator
borrows pets through a fixed array of up to eight references. Active timers and
cancellation advance each physics step; only new pair selection runs at 10 Hz.
The host also validates ownership after input/removal without advancing time.
Gaze is a bounded, smoothed world direction; the renderer mirrors it into local
face coordinates. The laptop shows its rear lid to the viewer.

Tag, leapfrog and group towers send bounded intents through normal physics.
Towers reserve all eligible members of one support after checking whole-group
height and trajectories; upper members dismount in order. Manual commands
clear ownership before new input takes effect.
Responsive behavior compares bounded window metadata at 10 Hz, rebaselines
while disabled, and gives manual commands priority. Nearby cursor interest is
short-lived and independent of the user's persistent chase setting.
Desktop UIA reads run off the presentation thread, cache at most 128 icons,
expire after three seconds, and expose no names or paths. Icon surfaces are
below real windows in the world snapshot. Leap strength adapts to the requested
height while reserving headroom for the scaled body.

Activities are drawn by code in `rig/scenes/`; the app loads no image files for them.
All of them pose the same body, so proportions, palette and eyes never vary.
Catalog activities use one Activity state plus an ID,
so the state machine does not need a branch per scene. Preset start scenes
can be selected with --activity SLUG; --pets 1..8 starts additional Claudes.

Legacy Tagilla settings resolve to Claude. The retired custom_atlas key is
ignored on read and omitted on write. Unknown character names still fail.

## Verification boundaries

Engine tests cover support loss, taskbar changes, monitor seams, offscreen
release, bounded motion, climbing, chase, mood and timed activities.
Renderer tests compare action phases, speech scaling and premultiplied alpha.
Native tests cover menu commands, message budgeting, coalescing and handle cleanup.
PNG previews and bounded smoke traces complement these checks.

The installed MSI lifecycle (install, upgrade, uninstall) is checked by the
`rust-msi-gate.yml` workflow. Physical mixed-DPI testing and a published updater
cycle still need separate acceptance. Older reports are in the
[archive](archive/README.md); they describe their named versions only.

## What the computer does

The host fills `World::computer` for the pets, in one place for every new snapshot
(`fill_computer` in main.rs). `--desktop-probe` prints it.

- `music`: from the Windows media sessions, on the worker that already looks for
  videos. A session counts if it plays in a music app (`is_music` in media.rs: "music"
  in the id of the app, or a short list of names) and is no video. It must play in two
  polls in a row (1.5 s apart) and is off at the first poll without it. Browsers never
  count: they say "music" of every video. Read: the playback state and type and the id
  of the app. Never titles, artists, albums or thumbnails. Linux has no media sessions
  yet: always false.
- `playing`: any session plays, a browser too. Keeps the pets awake and tells that the user is not away.
- `battery`: percent and whether the charger is in, asked at most every 5 s
  (`GetSystemPowerStatus`; on Linux `/sys/class/power_supply` on a thread of its
  own, without the batteries of mice and headsets). None without a battery or when it is unknown.
- `hour`: 1 to 12 in the first 20 s of a full local hour, told in every pass.
