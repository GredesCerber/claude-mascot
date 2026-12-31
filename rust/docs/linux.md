# Linux

The program loop in `main.rs`, the simulation and the pictures are the same as on Windows.
What differs lives in `rust/src/linux/` under the names of the Windows modules it stands in
for; `lib.rs` chooses. A function that is missing on one side does not compile there.

## Windows of the pets

X11 through `x11rb`, without libraries of the system. On a Wayland desktop the same windows go
through XWayland: Wayland itself does not let a program say where its windows are.

| | X11 session | Wayland (XWayland) |
| --- | --- | --- |
| Walk, sleep, play, be carried and thrown | yes | yes |
| Settings window | yes | yes |
| Icon in the tray | where the desktop shows such icons | the same; GNOME needs the AppIndicator extension, which Ubuntu has |
| Menu of a pet | yes | yes; it closes by itself if it is forgotten |
| Sit on and climb windows | yes | not yet; on KDE a KWin script can tell where they are |
| Follow the mouse everywhere | yes | only above X11 programs |
| Hide from a full-screen program | yes | from X11 programs |
| Fall asleep when nobody is there | yes | no: nobody tells how long the user is away |

Not there yet on any of them: icons, buttons and films to sit on or watch, the place where the user
types. A second start brings pets back that were sent away with "Do not disturb".

## Install, update, remove

`install-linux.sh` of a release downloads the one file `claude-mascot-linux-x86_64` (x86-64,
linked with musl, no libraries), compares it with `SHA256SUMS` and lets it install itself:

| | |
| --- | --- |
| `claude-mascot --install [--autostart]` | into `~/.local/share/claude-mascot`, an entry in the menu, a link in `~/.local/bin` |
| `claude-mascot --uninstall [--remove-settings]` | ends the running copy and removes exactly these files; also in the menu of the desktop, with a question |

Autostart belongs to the copy it was switched on in. Starting another copy changes nothing about
that, unless the first one is gone: then the started one takes its place in the entry.

Updates ask first, as the portable EXE does on Windows, unless "auto_install_updates" is on in
the settings. The new file is loaded over TLS from GitHub's hosts only (each redirect is
checked), has to have the size and the SHA-256 that GitHub announces, is written beside the
running one, read back and compared again, started once with `--version`, and then renamed
over the old name. The old one stays as `claude-mascot.previous`. It comes back at once if
the new one ends right away, and at the next start if the new one did not live for five
seconds. A version that failed here is offered again, but never installed without a question. A copy that belongs to root or that others can write to never
replaces itself. The hash comes from the same GitHub answer as the file: it protects against
damage and a wrong file, not against somebody who controls the releases (signing: issue 18).

`rust/build-linux.sh` builds the file, `rust/tools/linux-install-test.sh` goes through all of
this without a network. Debug builds take the answers of GitHub from the folder in
`CLAUDE_MASCOT_REHEARSAL`; release builds do not know that name.

## Settings window and tray icon

The pages, their words and what a click means are the same files as on Windows
(`src/preferences`: `pages`, `spec`, `acts`, `model`, `ids`, `look`, `gallery`). On Linux
`linux/preferences` paints them on one canvas and does by itself what the controls of Windows do
there: focus, Tab and arrow keys, text fields with a caret, the wheel. What pets cannot do on
Linux is not offered (`HERE`). Typing goes through the layouts of the X server, two of them;
Ctrl+V works, input methods and copying do not. A screen reader sees nothing of this window yet.

The icon in the tray is a StatusNotifierItem (`linux/tray_icon.rs`, crate `ksni`) with the same
menu as on Windows. It lives on threads of its own. `tools/linux-tray-test.py` plays the desktop
that takes the icon, reads its menu and clicks in it.

## Decisions (2026-12-24)

- One backend. A native Wayland one could not place pets on GNOME at all.
- One file without libraries (musl) that a script puts into `~/.local`, no root. AppImage,
  Flatpak and packages of distributions either cannot update themselves or need root.
- Updates must not be weaker than on Windows: TLS with its own list of authorities, only
  GitHub's hosts, the hash of the staged file, an atomic rename in the same folder, the old
  file kept, never as root.

## Check

`rust/tools/linux-desktop-test.sh PROGRAM` runs the pets on a virtual screen, opens the menu,
carries a pet and starts the program twice. CI does it for every change. It has no compositor:
half-transparent pictures and the order of windows still need eyes on a real desktop.
