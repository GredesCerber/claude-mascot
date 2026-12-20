# Status

Updated: 2026-12-21

## Palm travel (2026-12-21)

Issue 16, branch `feat/palm-exceptions`. Passes A and B are committed. Pass C
is local pending review. Scenes 36, 38 and 54 bring the exception count to ten.
Canvas bounds and held-prop tests cover clipping and grip travel. The bulb flash
is the only allowed over-limit hold. See `rust/work/exceptions/PASS-C.md` locally.

## Manual climb follow-up (2026-12-20)

Local branch `fix/climb-walk-to-edge` addresses issue 25. Social play and impacts
cancel travel. Mid-air commands beyond grip range are ignored. Floating-window
climbs preserve height and interrupted exploration rollovers keep walking speed.
Pending owner review. Local verification notes are in `rust/work/seams-audit/CLIMB.md`.

## Current goal

Next release is a large one, 0.17.0 (owner, 2026-12-20: no release after each small fix).
`main` already carries unreleased work with version 0.16.1 and notes
`rust/docs/releases/0.16.1.md`; before the tag, bump to 0.17.0 and merge those notes into
`0.17.0.md`. Planned for 0.17.0:
1. #25 Climb walks to the window edge instead of teleporting (PR #26, merged).
2. #16 palm-travel exceptions 46 -> 10 (36 smoothed in scenes 0, 5, 7, 20, 22, 23, 25,
   26, 29, 36, 38, 54; 10 deliberate accents kept with reasons), canvas-edge and
   held-prop tests (PR `feat/palm-exceptions`). Triage and per-pass notes were kept in the
   implementer's work folder, not in the repo.
Then: MSI gate on `main`, tag `rust-v0.17.0` only with the owner's "да".

Unreleased on `main` (PR #24, merged 2026-12-20): smooth rise from Sit/Sleep and into
Laptop, Hold keeps four toes, exact left/right walk mirror, scene 4 lid, rest rise cleared
after social play; `examples/motion_frames.rs` exports loops and state changes for review.

Not in 0.17.0: #18 signing (needs a paid certificate, owner's call), #19 winget (after
the large release), #20 mixed-DPI check on the owner's hardware. The owner uploads
`docs/images/social-preview.png` in the repository settings (GitHub has no API for it).

## Releases (2026-12-20)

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
