# Status

Updated: 2027-01-01

## Finished (owner, 2026-12-29)

The project is finished. 0.24.3 was to be the last release; on 2026-12-30 the owner asked for one more
thing, hats for other holidays (below), "и все можно закрывать проект". The owner wants projects finished, "а не
просто бесконечного девелопа": from here on only defects are fixed, no new poses, games or scenes.
"Next", "Then" and "Open" in the sections below are history, not a plan.

What is still open:

- winget (#19): https://github.com/microsoft/winget-pkgs/pull/514210 carries 0.17.1, its checks passed on
  2026-12-27 and it waits for the manual review of a moderator. Answer if they ask; done when it is
  merged or refused. Nothing is needed from the owner now.
- The fixes made after 0.25.0 (the next three sections) are in no release yet. A release needs the owner's
  yes; "How to continue" below has the steps.

Nothing is planned for an agent: from here on only new breakage is fixed.

Closed by the owner's decision on 2026-12-30:

- #18 (signature): not planned. The README explains the Windows warning and the checksum.
- #20 (two monitors): the owner uses two monitors with different scaling and it works. A portrait
  monitor was not tested.

## Last defects of the reviews (2027-01-01): not released

- A pet told to sit or sleep on a window does so again on the floor when the window shrinks or slips away
  under it, as it already did when the window closes.
- A sitting pet that a friend pushes over to a monitor with a lower floor falls there and sits again; it
  went down in one step before. One whose monitor is gone goes to the floor that is left as before: with a
  fall there, pets knocked each other over (48 times in 16 runs instead of never). A sleeping pet still
  goes with the floor in one step, since the floor also moves with a taskbar that hides.
- Linux: autostart stays with the copy it was switched on in, also when another copy is started. Only when
  that file is gone the started copy takes the entry over. On Windows it was so already, without the taking over.
- Linux: `--install` ends well when nobody reads its output.
- Run on Linux: `cargo test` (four tests of `start_options` fail there for the root user only and pass for
  an ordinary one), clippy, fmt, `--headless`, two copies of the program on a virtual screen. Not tried with
  real monitors. Windows is left to the workflows.

## Still pets when the displays change (2026-12-31): PR #91 merged, not released

- A pet told to sit on the floor stays on the screen when a monitor is unplugged or the resolution
  changes, and goes on sitting. The same for scenes, poses and the moment of joy, and a game of several pets
  ends when its monitor is gone. Seats on windows are as before. Tests: `display_change_regression.rs`.
- A notice on Linux that nobody reads (`eprintln!` with a closed output) no longer ends the program.
- Run on Linux: `cargo test` (three tests of `start_options` fail there for the root user only and pass for
  an ordinary one), clippy, fmt, `--headless`. Not tried with real monitors. Windows is left to the workflows.

## Defects of the review of 2026-12-31: PR #89 and #90 merged, not released

- #85: `install.ps1` has its BOM again; `rust.yml` checks every `.ps1` file.
- #86: the portable `Uninstall.ps1` asks the tray window to quit, so all pets stay in the settings. The
  MSI gate removes a portable copy with three pets. Portable copies installed earlier keep their old
  `Uninstall.ps1` (an update replaces only the program), and that one can still lose a pet.
- #87: `uninstall.sh` of the Python version leaves the Rust version in the same folder alone.
- #88: a failed write of `settings.json` no longer ends the program, also at a start with `--fps` or
  `--spacing`; `rust/README.md` and the winget text name no old numbers. PR #90: a panic
  leaves its message and its place in the source code in `last-error.log` (version of the program,
  nothing else), and `--uninstall --remove-settings` on Linux removes that file, too, as on Windows.
  The first error or panic of a run stays in the file, also when nobody reads the output.
  Not covered: a crash that is no panic, such as a full stack or a fault inside a system library.
- Run on Linux for PR #89: `cargo test`, clippy, fmt, the new part of the install test, and the program
  on a virtual screen with a folder that cannot be written. The workflows of the pull request were green
  on 469c0fb: the script of #86 ran on Windows there, `install.ps1` of #85 only had its BOM checked.
- Run on Linux for PR #90: `cargo test` (three tests of `start_options` fail there for the root user
  only), clippy, also for the Windows target, fmt, and the release build: a panic by a closed output, and
  the removal. The tests on Windows are left to the workflows.

## Holiday hats: 0.25.0 (2026-12-30)

Hats for eight more holidays beside New Year, three kinds for each (the owner asked for several), all
with a fixed date: no Easter and nothing else that moves. `holidays.rs` has the dates, `rig/hats.rs`
and `rig/hats/art.rs` the drawings; the list is in `rust/docs/social-play.md`, "Holidays". The switch
is now "Holiday hats", its stored key stays `winter_hats`. Snowballs, the countdown and more presents
are still for New Year only.

## Reforge: merged, released as 0.18.0

All animation is redone for the same character, and 78 scenes become 41 (owner,
2026-12-22). Decisions, scene list, design and known weak spots: [reforge.md](reforge.md).

- Drawn and merged: every movement of one pet, four ways over the rim of a window, all 41
  scenes, everything the pets do together, two or three ways each. The 37 merged scenes are
  hidden (`MERGED` in `activities.rs`; their slugs still work) and the old drawing is gone.
- The owner saw GIFs of everything and accepted the look on 2026-12-23.
- Checked: frame reviews of all 41 scenes and all games; the code review is worked off; a long
  random run of the engine (`rig/soak.rs`: 1, 3 and 8 pets, 10 minutes each, windows that come
  and go, throws) found six real faults, all fixed. CI on a2a1094: 1076 tests on Windows and
  Linux, none failed. The app runs, opens a scene by the slug of a merged one, and is not
  slower than 0.17.1 with 8 pets.
- Known: the ignored ten-minute test still reports one flight of 2.6 s in 1.3 million pictures
  (seed 3, 8 pets, a throw that bounces off heads) and one landing 0.09 px over its limit
  (seed 5).
- The working history with prototypes, notes and frame reviews stays on the branch `reforge`; PR #38
  brought the same code to `main` without `reforge-work/`.
- Open: a passenger of a window that is dragged from one monitor to another over a taskbar stays
  behind; decide whether it should ride along.
- Linux builds and tests everything except the Win32 host, so CI on a push is the full check
  when the local machine is short of memory.

## The first minute of a newcomer (PR #81, 2026-12-29)

Another model read both READMEs and the settings as somebody who decides in a minute whether to
install. Ten remarks, each compared with the code; all ten were right in substance, their wording
was changed where the code says otherwise.

- Written in both languages: no account, subscription or API key (1); the warning of Windows about
  unsigned files and what a checksum is (2); the MSI before the one line for a terminal (3); a link to
  Linux on the first screen (4); where `Settings…` is, and that the program starts in English (5);
  Linux in plain words (6); how the portable edition updates (7); what is known of the recycle bin and
  of typing (8); the hint and the error text of "Distance between pets" (9); the row about the edge of
  a window in the Russian table (10).
- Found on the way and corrected: the README named a button "Update now" that does not exist, and the
  Start menu entry is "Claude Mascot Rust".
- The names of the buttons in the Windows warning were compared with a Russian article about it, not
  with the warning itself.

## Linux (started 2026-12-24)

The owner wants the program on Linux, with an installer and updates. `rust/docs/linux.md` has
the design and what is missing.

- Done: the pets on the desktop (PR 57); installer, updates and removal, with a release job.
- First released with 0.21.0, for trying out.
- With 0.22.0: the settings window and the tray icon.
- Then: windows of other programs on KDE Wayland, icons, films, the place where the user types.
- He has not said which desktop he uses. Tried on a virtual X11 screen only.

## Defects found in a review: released as 0.24.2 (2026-12-28)

- PR #77: a review by another model named defects, each was confirmed with a test
  that failed before the fix. Pets: sleep on request never ended by itself, chase did not begin from a
  seat, a walk crossed a new typing zone, a fast swing hit a friend backwards, an icon under a window
  caught a pet again and again. Program: a requested game changed saved settings, clicks could fall
  through a pet between its two windows, file names that are no text, workers that ran while switched
  off, icons across two screens. Updates: no check while they are switched off, a new version that
  ends with an error at once gives way to the old one, a slow helper leaves a newer program alone.
- Left as it is on purpose: a portable program that still runs in another session is replaced in two
  renames (`swap` in update_apply.rs), since Windows refuses the single step. The old file stays beside it.

- Known limits of the watch over a new portable version (30 s): a start that ends in an error message
  is undone only once the message is closed, and ending the new version in the Task Manager within that
  time brings the old one back.

- PR #78, drawing: four more findings of that review, on drawing. The two eyes had another
  width at 29 of the 46 sizes of the slider, now the picture mirrors at all of them; the gallery of
  scenes painted rows that do not show at about 6 % of the scroll places. Not changed: the place at the
  fire is out of reach only below 57 % and the slider begins at 75 (a test guards that); `frame_scaled`
  takes new memory for every picture, but only one card of the Linux gallery uses it while it moves.
- PR #78: more findings of that review (settings windows, Linux, pets together).
  Settings: a half-typed name went to another pet of the same name, a refused name was dropped without
  a word on Ctrl+Tab, exact distances were rounded, the size did not fit on a narrow screen with large
  letters, the slider told a screen reader its steps, no percent. Linux: an unfinished update undid a
  fresh installation, the settings were wider than the monitor, a menu closed under the arrow keys on
  Wayland, a scene out of sight painted the window for ever. Pets: a tower by hand grew past the top
  of the screen, a leap over a friend ended on a third one, a lonely pet kept others from their tower,
  a leap to a button went on with the mouse on it, time without games was caught up at once.
- Changed test: `a_crowd_hardly_shoves` looked at two companies and was lucky (over 48 the mean was
  above its limit before this branch, too). It now takes the middle one of 32, on 1920 and 1280 px.
- With the release itself, Linux: the start takes back an old version only if nobody else can change it,
  and removal does not follow a link in place of the folder of the program. These two were kept out of
  public branches until the fixed version was ready.
- Left as it is on purpose: clicks between the legs of a pet on Linux belong to the pet (tested so).
- Known: a click on another page still drops the words about a refused name (the name is back by then).

## Crowds: PR #80, released as 0.24.3 (2026-12-29)

Some companies of eight shoved ten times as much as the usual one. Counted over 192 companies, two
minutes each (px a minute that standing pets are moved by others; 0.24.2, then now): on 1920 px the mean
was 98 and is 39, the worst 1788 and 198; on 1280 px 157 and 88, the worst 949 and 379.

- Two games of tag, or tag and a train, ran head to head on the spot. Games pass each other now.
- A game that ended on top of somebody flung them apart within a tenth of a second. They part calmly.
- A pet between two friends, or a friend and the edge of the screen, walked on the spot, up to six
  seconds. It stops.
- `static_overlap_resolves_once_without_jitter_or_edge_escape` has two seconds instead of one, since
  they part more slowly.
- Known: one pet in 192 companies still walked on the spot for three seconds, on the stage of a friend
  between two scenes. A game of rough play pushes a friend that stands between the two.

## Towers, dominoes, throws, balance: released as 0.24.0

The owner wanted a larger batch. His order: loose ends first, then play.

- PR #70: up to four towers at the same time (his words: two and more cannot be built).
- PR #71: games of two near the edge of the screen go inwards first; dialogs of other
  programs are windows for the pets (filmed on a Windows runner); towers compare their height and fall
  like dominoes; a throw against the side of a window; arms that stretch out while a pet is carried.
  See `rust/docs/social-play.md` and `rust/docs/behavior-model.md`.
- Music: the pets danced to any YouTube video (owner, 2026-12-26). Since 0.24.1 only music apps count,
  never a browser (`is_music` in media.rs). Not tried yet: a real music app.
- PR #73: load and frequency before the release. Load on a Windows runner, 4 pets: 1.5
  to 4 % of a core and 11 to 16 MB from 0.20.2 to now, no clear rise. A day at the desk was counted
  (`examples/life_report.rs`): fewer comforts, music with pauses, trains and towers more often, new
  plays for a bin or a folder at the top of the screen and for a mouse that lies high.
- Two monitors work (owner, 2026-12-26). Windows 10 and monitors with different scaling: not said.
- Signing and winget (its CLA is his to sign): the owner put both off.

## Play on the desktop icons: released as 0.23.0

The owner asked for real interaction: jump into the recycle bin and rummage, look into the folder
it sits on, many animations. See `rust/docs/behavior-model.md`, "Play on icons". 12 scenes; kinds
of icons from Explorer without names; pets take on the size of the icon (owner: "yes, do that").
Tried with the layout of a real desktop at 200 % (`--desktop-probe` + `examples/icon_day.rs`).
The owner tried it: pets floated over the bin and the folder, and flew along with a moved folder.
Now the visible edge counts, for shortcuts, programs, files and photos too, and nobody rides along
with an icon.

## The computer: released as 0.23.0

Music, the full hour, the battery, a welcome after a break. See `rust/docs/behavior-model.md`, "The
computer". On a real laptop `--desktop-probe` told the battery and the hour rightly; not tried there:
music, since nothing played. Browsers call everything they play music; see the section above. Linux has no music yet.

## Edges of windows and of the screen: released as 0.23.0

The owner's words: let go of near the edge of a window a pet shall hold on to it, and no animations
at the edges of the screen, where not all of them can be seen. `engine_grab.rs`, `engine_sight.rs`;
see `rust/docs/behavior-model.md`, "Let go of beside a window" and "Room for scenes".
Holding on was filmed with a real mouse on the desktop of a Windows runner.

## Windows and mouse: released as 0.23.0

Surfing on a dragged window, dizzy when it is shaken, play with a mouse that lies still, hiding behind
the edge of a window. See `rust/docs/behavior-model.md`, "Windows that move, their edges, and the
mouse". Tried in tests and pictures only, not on a real desktop. Edges count only for windows that
reach down to the floor, such as snapped ones.

## Play with windows: released as 0.22.0

The owner asked for reactions to things on the desktop, often: a look into a folder, chin-ups on
a window, reading what is there, little gags. See `rust/docs/behavior-model.md`, "Play with
windows". Looked at in pictures of the real renderer, not on a real desktop.

## Presents and fireworks: released as 0.22.0

The owner asked to go on. Presents between two pets, fireworks from the menu and at midnight on
31 December. The owner wants no more work on things that only few will see. See `rust/docs/social-play.md`.
Looked at in pictures of the real renderer, not on a real desktop.

## Windows with one line (2026-12-25)

The owner asked for an install line like the one for Linux. `rust/install-windows.ps1`, read from
`main`, so it needs no release. Tested in the MSI gate. Not tried: a window without administrator
rights (the hosted runner has them), where the script also starts the pet.

## Winter hats, snowballs, marks, a train: released as 0.21.0

The owner asked to go on with ideas, animations and play; load comes second. Hats and
snowballs from 15 December to 14 January, cards with marks for a throw, a train of pets. See
`rust/docs/social-play.md`. Looked at in pictures of the real renderer, not on a real desktop.
Where the load goes on a real desktop was measured (branch `perf/measure-load`): nearly all
of it is showing windows of pets that fly, jump or are held; nothing cheap is left there.

## Two windows for a walking pet: released as 0.21.0

Gives back what the fix of the flashes cost: 4 pets, one of them walking, 120 FPS: 24 ->
14 % of a core, 2 MB more memory. Filmed on a real desktop: seen in 1958 of 1958 looks,
no jump. See `Relay` in `platform.rs`. Not tried: Windows 10, two monitors, slow monitors,
order among pets that overlap.

## Play with the user's hand: released as 0.21.0

The owner asked what should happen when one Claude is put on another, and for all of the
ideas: towers by hand, a catch, ninepins, leaning towers, visits to a scene, sleepers that
move together. See `rust/docs/social-play.md`, "The user's hand". Not tried on a real desktop.
Left out: a helper for each scene of its own (blowing out a fire and the like).

## Flashes, speech, memory: released as 0.20.2

The owner approved each merge and the release (2026-12-24).

- **Fault of 0.20.1** (owner, 2026-12-24): a thrown or walking pet was seen elsewhere for one
  frame, whenever its window went back to the middle around it. Now the window goes only as
  far as the pet (`follow` in `platform.rs`, PR #52). Walking pets cost more again: 4 pets
  awake 15 -> 20-28 % of a core, 0.20.0 took over 70 %. Idea to get it back: two windows
  that take turns. Not looked at with a real pet that is thrown.
- PR #50, memory: the letters of speech are kept, not the whole font. 4 pets: 32 -> 14 MB.
- PR #51, speech at its moment (owner, 2026-12-24: "lines do not match the action"): every line of a
  scene has its time in `MOMENTS` (`activity_dialogue.rs`), chosen from pictures of all 41
  scenes; games answer when the clap, the catch or the landing happens. A new scene needs its
  moments, a test asks for them.

## Processor load: released as 0.20.1

The owner asked to think about optimization; 0.20.0 took most of a core with his 4 pets,
120 FPS and 150 %.

- PR #48: only what changes is painted, and a pet moves inside its window (see
  `rust/docs/architecture.md`). Asleep on the real desktop: 66 % -> 7 % of a core at 120
  FPS. Busy, `examples/paint_cost.rs`: about 7.5 %. The pictures are the same pixel for
  pixel (`repaint_regression.rs`, `present_changed_regression.rs`).
- The owner approved the merge and the release (2026-12-24).
- Not looked at: Windows 10, two monitors, a change of the display while it runs.
- What is left at rest: each pet is still rendered at its logical size for every frame.

## Updates, crowds, settings sections: released as 0.20.0

The owner approved the merge and the release (2026-12-24).

- PR #43, updates: the portable EXE is replaced without a gap, folders of finished
  updates are cleaned up, a version that failed silently is asked about, stricter
  release workflow.
- PR #46, the rest of the review: libraries from the Windows folder only, silent
  installation from the own repository only. Findings and what remains:
  `rust/docs/security-review.md`.
- PR #44, crowds: a runner leaps over friends or stops instead of pushing them. Eight
  pets on 1920 px: 368 -> about 16 px of pushing a minute.
- PR #45, settings: a section appears whole. Creating its controls still takes 0.15-0.5 s.
- Not tried: an MSI update by the new helper (the first one is 0.20.0 to 0.20.1),
  Windows 10, a power cut during an update.
- Rules on GitHub since 2026-12-24 (owner's yes): `rust-v*` tags cannot be moved or deleted,
  the history of `main` cannot be rewritten. Still open: immutable releases.

## New controls and room for scenes: released as 0.19.0

The owner approved the mockups, the merge and the release (2026-12-23).

- Menus of a pet and of the tray icon, "Do not disturb" for a time (the old pause became
  an open-ended one), a settings window with five sections, pets that keep clear of the
  text caret (`typing.rs`, `engine_typing.rs`).
- Checked: full CI on 1b51287 (later commits fix review findings and words), two code
  reviews worked off, live runs in which the pets hid and came back on time, pictures of
  every page and menu in both languages. A newcomer was sure of 16 of 18 everyday wishes;
  in the old menu he had to guess at 7.
- Not checked live: the caret in real programs (browsers and VS Code report it through
  MSAA; acceptance: `chrome://accessibility` stays off, VS Code does not offer its screen
  reader mode), a high-contrast theme, a screen reader, two monitors with different scales.
- Known: window procedures of `preferences/` can re-enter while the state is borrowed. No
  failure follows from it today; a `RefCell` guard as in `animation_gallery.rs` would end it.
- `examples/settings_screenshot.rs` and `menu_screenshot.rs` open the real windows on a
  hidden desktop: use them to look at the UI without disturbing anyone.

### Room for scenes and an audience

The owner saw one pet burn while another lifted a barbell in its fire (2026-12-23) and asked
for a safe zone, or for reactions and joint variants. Both are done, see
`rust/docs/behavior-model.md`, "Room for scenes".

Checked: review worked off; full CI on af37452, 1192 tests, none failed; twelve five-minute
runs of a pet alone are identical to `feat/menu`.

Next: pets that play with parts of other windows (sit on them, bring props of their own, grab
an edge when they are carried to it and decide what to do there). They never click or move
anything in other programs. The owner decided: it takes hold when it is let go (2026-12-26).

## Portfolio batch (done except the open issues)

Portfolio push until 2026-12-25 (owner, 2026-12-22): move the open issues as far as
possible and give the README demos and screenshots. 0.17.1 releases this batch
(owner's yes, 2026-12-22; notes: `rust/docs/releases/0.17.1.md`).

## Merged in this batch (2026-12-22)

- #30: a pet hanging from the cursor moved at 30 Hz because the pointer was read only
  with the window snapshot. It is now read every frame, and shake-off throws use pointer
  speed over 33 ms.
- #31: three GIFs (`readme_demos`) and two Settings screenshots (`settings_screenshot`)
  in both READMEs.
- #32: `--desktop-probe` reports monitors, seams and window placement for issue #20.
- #33: `rust/tools/New-WingetManifest.ps1` builds and validates the winget manifest.
- #34: `rust/docs/signing.md` and this file.

## Issues that waited for the owner

- #18 signing: closed as not planned (2026-12-30). The options are in `rust/docs/signing.md`.
- #19 winget: 0.17.1 submitted on 2026-12-22 (owner's yes) as
  https://github.com/microsoft/winget-pkgs/pull/514210 from the fork
  `GredesCerber/winget-pkgs`. The reviewer asked for `MinimumOSVersion: 10.0.10240.0`
  (2026-12-22; the script writes it now) and the CLA, which the owner signed on
  2026-12-27. The line is corrected in the request. Next: answer the moderators. After it is accepted, close #19 or decide on automatic
  updates (needs a token). Before each submission run the "Winget manifest check"
  workflow (PR #36). Do not add `Scope: user`: it would block `winget upgrade`.
- #20 mixed DPI: closed, the owner checked it (2026-12-30).

## Agreements

- Merging: until 2026-12-25 the agent may merge PRs of this batch itself once checks are
  green (owner, 2026-12-22); after that the owner merges or says "да" for each PR. Tags,
  releases, submissions to other repositories and new repositories always need a
  separate "да".
- Settings screenshots are the one exception to "images come from the renderer": they
  capture only the app's own window with sample data.

Optional follow-ups: derive held-prop windows from `contacts()` instead of the
hand-written table; count clipping in `over_premultiplied` blits; the Settings window
shows a light system scrollbar on its dark background.

The owner uploads `docs/images/social-preview.png` in the repository settings (GitHub
has no API for it).

## Releases

- 0.24.3 (2026-12-29, owner's yes): PRs #80 and #81, calmer crowds, first questions of a newcomer. The
  last planned release. MSI gate on `main` before the tag.
- 0.24.2 (2026-12-28, owner's yes): PRs #77 and #78, defects found in a review, two fixes for Linux. MSI
  gate on `main` before the tag.
- 0.24.1 (2026-12-26, owner's yes): PR #75, no dancing to videos in a browser. MSI gate on `main`
  before the tag.
- 0.24.0 (2026-12-26, owner's yes): PRs #70 to #73, several towers, dominoes, throws against windows,
  dialogs, balance. MSI gate on `main` before the tag.
- 0.23.0 (2026-12-26, owner's yes): PRs #65 to #68, play on the desktop icons, music, battery and the full
  hour, moving windows and the mouse, edges. MSI gate on `main` before the tag.
- 0.22.0 (2026-12-25, owner's yes): PRs #60 to #63, play with windows, presents, fireworks, settings window
  and tray icon on Linux, one line to install on Windows. MSI gate on `main` before the tag.
- 0.21.0 (2026-12-24, owner's yes): PRs #54 to #58, towers by hand, a train, snowballs, marks,
  winter hats, cheaper walking, the first version for Linux. MSI gate on `main` before the tag.
- 0.20.2 (2026-12-24, owner's yes): PRs #50 to #52, no more flashes, speech at its moment, half
  the memory. MSI gate on `main` before the tag.
- 0.20.1 (2026-12-24, owner's yes): PR #48, a tenth of the processor load. MSI gate on `main`
  before the tag.
- 0.20.0 (2026-12-24, owner's yes): PRs #43 to #46, reviewed updates, runners that leap,
  settings sections that appear whole. MSI gate on `main` before the tag.
- 0.19.0 (2026-12-23, owner's yes): PR #41, new menus and settings, do not disturb, room for
  scenes. MSI gate on `main` before the tag. winget still waits for the CLA (0.17.1).
- 0.18.1 (2026-12-23, owner's yes): PR #40, a shaken cursor lets go of the pet again.
- 0.18.0 (2026-12-23, owner's yes): PR #38, all animation redrawn. MSI gate on `main` before the
  tag. winget still offers nothing: 0.17.1 waits for the CLA there.
- 0.17.1 (2026-12-22): PR #30 smooth cursor hold and frame-rate independent shake-off,
  PR #32 display report. Tagged only after the MSI gate on `main` passed.
- 0.17.0 (2026-12-21, tag on 4ef05c1): PR #24 animation seams, PR #26 Climb walks to
  the window edge (#25), PR #27 palm-travel smoothing (#16). MSI gate on `main` before
  the tag: clean install, upgrade 0.16.0 -> 0.17.0, uninstall all passed.
- 0.15.1 (tag on 63b4e7e): maintenance, no imported scene data, pinned Rust 1.100.1.
- 0.16.0 (tag on 61d6e37): animation polish from PR #21. MSI gate on `main` before the
  tag: clean install, upgrade 0.15.1 -> 0.16.0, uninstall all passed.

## Done (2026-12-20)

- PR #8 (agent hand-off files), PR #10 (imported scene data and dead fallback removed),
  PR #9 (README EN/RU, hero GIF, LICENSE) merged into `main`. README, GIF, badges,
  images and license verified on the GitHub repo page after the merge.
- Decision (owner, 2026-12-20): outside works were only an inspiration; docs do not
  name them. Git history is not rewritten: the removed data stays in old commits and
  in published release binaries.

- Repo "About" changed (owner's yes, 2026-12-20). Merged branches deleted on GitHub,
  including the unmerged one-off `codex/qa-mascot-msi-0144` / `-0150` branches, whose
  workflow became the permanent `rust-msi-gate.yml` (PR #12, gate run green:
  clean install, 0.14.4 -> 0.15.0 upgrade, uninstall).

## How to continue

1. Start from fresh `main`, one branch per change, PR to `main`; the owner merges.
2. `rust.yml` runs on every PR touching `rust/**`; `rust-msi-gate.yml` runs on PRs
   touching the installer, updater or version, and by hand before a release.
3. Release: bump `version` in `rust/Cargo.toml`, add `rust/docs/releases/<version>.md`,
   merge, run the MSI gate on `main`, then tag `rust-v<version>` (owner's "да" only).

## Animation polish (merged in PR #21, 2026-12-20)

Astra audit: 22 defects in 20 scenes plus a one-pixel face shift in mirrored frames;
58 scenes clean. Fixed in three batches on `feat/animation-polish`, each checked by
frame hashes (only the listed scenes changed), strips viewed by the orchestrator, and
526 tests. Not audited: walk/run/climb cycle seams and the Gallery idle transition.
Left for later: scene 4 lid still passes the mouth for one tick. On this machine 7
`settings::` tests fail with os error 32 in `%TEMP%` (also on `main`); with `TMP`/`TEMP`
pointed elsewhere all pass.

### Plan as run

Advice (Fable, 2026-12-20): ship 0.15.1 first; Astra works as an audit pass, then fix
batches per module (`simple.rs`, `advanced.rs`, gallery modules, `showcase.rs`, base
poses), never one run over everything. Allowed files: `render.rs`, `pack_actions/`,
`showcase.rs` and new tests; no changes to activity IDs, durations, the engine or docs.
Invariant tests come first (sprite inside the canvas, mirror equality except lettering,
first/last frame equals neutral, bounded palm jump per 12 Hz tick). Review: hash every
`activity_frames` frame before and after; scenes outside a batch must stay byte-identical.

## Decisions (2026-12-20)

- Old `rust/docs/verification*.md`, `changes-0.*.md`, `animation-review-*.md`,
  `PR-DRAFT.md`, `handoffs/` and `planning/` moved to `rust/docs/archive/` with their
  structure kept. `PLAN-RU.md` is archived; the roadmap moves to GitHub issues.
  Published release notes are not edited.
- README images were stale (rendered 2026-11-15, before the arm redraws) and were
  regenerated from the current renderer; the export is deterministic.

## Facts found (2026-12-19)

- GitHub reports the repo as **not a fork** (`fork: false`, no parent): there is no fork
  network to leave. The link to the original exists only in README / ATTRIBUTION.md.
- **No issues** exist (open or closed) in this repo or in the original. Nothing to triage.
- Original: 10 commits by kerimovernes on 2026-10-19 (ending d89e93b), Python/PyQt6,
  ~2.5k lines, two characters (Claude and Tagilla), no tests, CI or releases.
- On top: 184 commits (2026-11-04 .. 2026-12-17), native Rust Windows rewrite, 28
  `rust-v*` releases (0.7.1 .. 0.15.0), MSI + verified updater, 78 activities,
  settings UI and Gallery, EN/RU UI, 524 `#[test]`, ~42k lines in `rust/src`.
  CI on `main` and release 0.15.0: green.
- Root `CLAUDE.md` described the legacy Python version and was stale for the Rust app.
- No pinned Rust toolchain (CI used `stable`, releases 1.99.1); pinned to 1.100.1 in
  `rust-toolchain.toml` on 2026-12-20.
- Release assets: about 250 downloads in total, 0 stars (2026-12-19).

## Plan (approved 2026-12-19)

**Goal:** a visitor understands in 10 seconds what this is, sees it move, can install it,
and sees clearly which work is mine versus the original.

**In v1:**
1. Agent hand-off files: `AGENTS.md` (rules for the Rust project, written from the
   current code and CONTRIBUTING), `CLAUDE.md` → `@AGENTS.md`; the Python-era notes from
   the old `CLAUDE.md` move unchanged to `docs/legacy-python-agent-notes.md` (git mv,
   history kept) and `LEGACY-PYTHON.md` links to them, so nothing is lost.
   `docs/STATUS.md` (this file).
2. Hero GIF: a separate example `rust/examples/readme_hero.rs` (the existing gallery
   command stays as is). It scripts a real headless simulation like `tower()` in
   `readme_gallery.rs`: a small work area, explicit requests (walk, wave, tower), and an
   error if the scene does not form. Renders with the app's renderer, bubbles off,
   nearest-neighbor scaling, one exact global palette (fails above 256 colors instead of
   quantizing), 20-25 fps, 8-12 s, about 800x300, target under 1.5 MB. Run twice locally
   and compare bytes to confirm it is deterministic. Documented in `docs/images/README.md`
   (that file is made English-only). No screen recording of the real desktop.
3. `README.md` (English) restructured: hero GIF, badges (CI, latest release, downloads,
   platform), short pitch, features, install, controls, a **"What I built on top of the
   original"** section (original vs now table, timeline, key numbers, links to commits /
   releases), technical highlights (simulation independent of the Win32 layer, FPS-
   independent physics, headless CI on Ubuntu, verified updates, MSI), credits.
   Fix the "75 scenes from the original pack" wording (they come from an imported pack,
   not the Python original).
4. `README.ru.md`: full Russian version, same structure; language switch links at the top
   of both.
5. Light hygiene: `ATTRIBUTION.md` in English (a Russian copy goes into README.ru.md).
   Numbers in the README are stamped "as of v0.15.0".

**Left out of v1 (proposed separately):** feature work or bug fixes in the app; translating `CONTRIBUTING.md`; GitHub
issues for a roadmap (posting public content needs the owner's yes); moving the many
`rust/docs/verification-*.md` / `handoffs/` into an archive; social preview image (web UI only);
pinning a toolchain.

**Architecture choice:** reuse the app's own renderer and simulation for every image, as
the existing gallery already does, so the GIF shows real behavior and can be regenerated
after any visual change. Adding a GIF encoder means a new dependency only for the example
(`[dev-dependencies] gif`), the shipped exe is unchanged.

**Steps / PRs:**
1. PR A `docs/agent-handoff`: AGENTS.md, CLAUDE.md, docs/STATUS.md, legacy notes moved.
2. PR B `docs/portfolio-readme`: hero GIF generator + GIF, README.md, README.ru.md,
   CONTRIBUTING/ATTRIBUTION in English. Checks: `cargo fmt --check`, `cargo clippy
   --all-targets -D warnings`, `cargo test --locked`, CI green, README rendered on GitHub
   reviewed via the PR branch, all links checked.
3. Update this file; owner merges.

**Decisions (owner, 2026-12-19):**
- LICENSE: MIT for the owner's own work (the Rust app and later files); the original
  kerimovernes Python files are explicitly not covered. Added in PR B.
- "What I built" mentions AI-assisted development in one line.

**Risks:**
- Trademark: README must keep saying it is a community project, not affiliated with
  Anthropic (already does).
- GIF size vs quality; GitHub renders large GIFs slowly.
