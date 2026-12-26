# README images

Every pet image here comes from the app's own pixel renderer, scaled with
nearest-neighbor and no smoothing. The one exception is the app's own controls
(`settings-*.png`, `menu-*.png`), native Win32 windows that the renderer cannot draw. No image is a
screenshot of a real desktop, so no other windows or screen content can leak in.

## Hero animation (`claude-hero.gif`)

From the repository root:

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example readme_hero -- docs/images
```

Four Claudes get scripted commands (wave, stretch, dance, look around), then a tower
request; everything after that is the app's own behavior. The run uses the
real simulation at 240 Hz with the app's `SocialCoordinator` and `ContactCoordinator`
and records 20 frames per second. The export fails instead of writing a file if:

- the tower does not form;
- any frame touches the image edge (a cropped pet);
- the frames need more than 256 colors (the GIF uses one exact palette, no dithering).

The output is deterministic: two runs on the same machine produce identical bytes.

## Behavior demos (`claude-cursor.gif`, `claude-throw.gif`, `claude-climb.gif`, `claude-surf.gif`)

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example readme_demos -- docs/images
```

Scripted input (a moving pointer, a drag, a window that is dragged, the Chase cursor and Climb commands) drives the real
simulation; chasing is switched off again once the pet is shaken off. Otherwise
the pet's reactions are its own. The pointer and the sample window are drawn by the
example. The export fails if the expected behavior does not happen.

## On the desktop (`claude-bin.gif`, `claude-folder.gif`, `claude-mouse.gif`)

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example icon_gif -- docs/images --readme
```

One play each, drawn by the renderer. The icons and the pointer are sketched by the example.

## Dominoes (`claude-domino.gif`)

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example play_gif -- OUTPUT gif domino
```

A hand builds three towers and throws a pet; the rest is the simulation. Renamed from `domino.gif`.

## Settings window and menus (`settings-pets.png`, `menu-pet.png`)

```powershell
cargo run --release --manifest-path rust/Cargo.toml --example settings_screenshot -- target/shots
cargo run --release --manifest-path rust/Cargo.toml --example menu_screenshot -- target/shots
```

Windows only; add `ru` for Russian. Both write a picture of every page and menu, the
README uses one of each. They open on a desktop of their own that is never shown, filled
with sample data, and `PrintWindow` captures just the app's own windows. Your settings
are not read or written. Fonts and scaling come from the machine, so the files are not
byte-for-byte reproducible.

## Still images

```powershell
cargo run --manifest-path rust/Cargo.toml --example readme_gallery -- docs/images
```

This writes `claude-company.png`, `claude-laptop.png`, `claude-moments.png`,
`claude-tower.png` and `social-preview.png` (1280x640, for the repository's social
preview; it is uploaded by hand in the GitHub settings). The eight pets in the company picture show real poses and the
palette. The tower picture is taken only after four pets actually build a tower in the
simulation; otherwise the export fails.

## Activity GIFs

`claude-flag.gif`, `claude-confetti.gif` and `claude-workout.gif` were assembled from
frames that the `activity_frames` example exports (`--fps 20`), cropped
to the visible bounds and enlarged with nearest-neighbor scaling. Scenes:
`pixel-flag-waver`, `pixel-confetti-stomp`, `lifting-heavy-barbell`.

```powershell
cargo run --manifest-path rust/Cargo.toml --example activity_frames -- target/frames --fps 20 pixel-flag-waver
```
