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
| Menu of a pet | yes | yes; it closes by itself if it is forgotten |
| Sit on and climb windows | yes | not yet; on KDE a KWin script can tell where they are |
| Follow the mouse everywhere | yes | only above X11 programs |
| Hide from a full-screen program | yes | from X11 programs |
| Fall asleep when nobody is there | yes | no: nobody tells how long the user is away |

Not there yet on any of them: the settings window (a hint says where the file is), the tray icon,
updates, an installer, icons, buttons and films to sit on or watch, the place where the user
types. A second start brings pets back that were sent away with "Do not disturb".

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
