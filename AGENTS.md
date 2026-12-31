# Claude Mascot: rules for coding agents

Source of truth for every agent (Claude Code, Codex). `CLAUDE.md` only imports this file.
Current goal, work in progress and decisions live in [docs/STATUS.md](docs/STATUS.md):
read it first.

## What this is

A native Windows 10/11 desktop pet written in Rust: up to 8 pixel Claudes walk, climb
windows, play together and run 41 animated activities. It started from
[kerimovernes/claude-mascot](https://github.com/kerimovernes/claude-mascot) (Python/PyQt6,
10 commits) and is developed independently by GredesCerber. Unofficial community project,
not affiliated with Anthropic.

## Where things live

| Path | What |
| --- | --- |
| `rust/` | The app: `Cargo.toml`, `src/`, `tests/`, `examples/`, build scripts, installer |
| `rust/src/engine*.rs`, `contacts.rs`, `social.rs`, `exploration*.rs` | Platform-independent, deterministic simulation (no drawing, no Win32) |
| `rust/src/rig/` | Every pose and scene of the pets: movement, `scenes/`, `social/`, `calm/`, ways of doing a thing (`variants.rs`), long random run (`soak.rs`); design in `docs/reforge.md` |
| `rust/src/render.rs` | Procedural pixel renderer around the rig (no image assets for the pets) |
| `rust/src/platform.rs`, `desktop.rs`, `main.rs` | Win32 host: windows, input, frame pacing |
| `rust/src/linux/` | The same modules for Linux (X11, XWayland); limits and decisions in `rust/docs/linux.md` |
| `rust/src/menu.rs`, `tray.rs`, `preferences/` | Right-click menu (model and command numbers), tray icon and second start, settings window |
| `rust/src/update*.rs`, `rust/installer/` | Verified GitHub updates, WiX MSI |
| `rust/docs/` | Architecture, behavior model, release notes (`releases/<version>.md`), verification logs |
| `rust/examples/readme_gallery.rs` | Regenerates README images from the real renderer |
| `docs/images/` | README images and GIFs |
| `.github/workflows/` | `rust.yml` (CI on `rust/**` changes and on scripts in the root), `rust-msi-gate.yml` (install, upgrade and uninstall the MSI on a clean Windows runner, also with `install-windows.ps1`, and remove a portable copy; run it before tagging), `rust-release.yml` (on `rust-v*` tags) |
| repo root `*.py`, `install.*`, `kwin_windows.js` | Original Python/Linux version, kept as is; see `LEGACY-PYTHON.md` and `docs/legacy-python-agent-notes.md` |

## Build and test (from `rust/`)

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Rust is pinned in `rust-toolchain.toml` (repo root); every workflow pins the same
version and `rust.yml` fails if they drift. To move to a new Rust, change all of them in
one PR. CI: MSVC on Windows, plus a Linux job that runs tests and `cargo run -- --headless`. The GNU alternative is in `rust/README.md`.
QA flags: `--preview <dir>`, `--headless`, `--pets N`, `--activity <id>`,
`--smoke-test <sec> --trace <file>`.

## Conventions

- Keep the single Claude pixel style, FPS-independent physics (240 Hz physics, 12 Hz
  pose clock), user actions over background reactions, bounded background chatter.
- Behavior changes get a reproducible simulation test. Images for docs come from the
  renderer (examples), never from screenshots of a real desktop.
- The engine never moves the real cursor or sends input to other applications.
- Commit messages in English. The app UI defaults to English with Russian available
  (`language.rs`); keep both strings when adding UI text.
- `.ps1` files that contain non-ASCII text are saved as UTF-8 with BOM.
- No personal paths or machine details in committed files.

## Approval rules for this project

- Changes go through pull requests; the owner merges. Do not push to `main`.
- Creating or pushing a `rust-v*` tag publishes a release that installed copies offer as
  an update: only with the owner's explicit "да". Never rewrite published tags or assets.
- Release in large batches (owner, 2026-12-20): merged PRs accumulate on `main`; do not
  propose a tag after each small change. Propose a release when a substantial batch is
  ready or the owner asks.
- Do not detach the repository from any fork network or change repo settings without
  the owner's "да".
