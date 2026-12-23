# Pixel activities

The catalog contains 78 entries with stable IDs 0–77. 41 of them can be seen and
chosen; the other 37 were merged into these (`MERGED` in `activities.rs`, table in
[reforge.md](../../docs/reforge.md)). A merged entry keeps its ID and slug: a menu
command or `--activity` that names it plays the scene that took it in, and the search in
the Gallery finds that scene by the old names too.

Every scene is one file in `src/rig/scenes/` and one line in `SCENES`
(`src/rig/scenes.rs`): keyframe tables for the body plus small prop drawers behind, over
and in front of it. Everything is procedural pixel art; the app loads no image or SVG
files. How a scene is built is described under "Porting a scene" in
[reforge.md](../../docs/reforge.md). User body colors apply to every pose, held props
mirror together with the hands, and readable signs stay readable.

Changing the order of catalog entries would change stable IDs and is a
compatibility change.

Several tests guard the frames. `src/rig/scenes/tests.rs` checks every scene for neutral
ends, the canvas border, the floor, the mirror image, jumps, sliding soles and the prop in
the hand. Unit tests in `render.rs` check that nothing is drawn past the canvas edge.
`tests/animation_frames.rs` checks through the public renderer that a left-facing frame is
the reflection of the right-facing one except for the signs, and that every scene starts
and ends on the neutral pose. It also checks base states: the held pet keeps four separate
toes, the walking stride mirrors pixel for pixel, and the body moves at most two cells per
pose tick when the pet gets up from Sit or Sleep or sits down at the laptop.

`cargo run --release --example motion_frames -- <dir>` exports base-state loops, state
changes from the headless simulation and Gallery exits as 12 Hz PNG sequences with an
`index.csv` of states and positions, for reviewing hand-offs between states.

## Inspecting animations

```powershell
cargo run --manifest-path rust/Cargo.toml --example activity_frames -- rust/work/activity-review --samples 5
cargo run --manifest-path rust/Cargo.toml --example activity_frames -- rust/work/activity-left --facing -1 --scale 3 --samples 5 pixel-flag-waver reading-data-document
```

Without `--samples`, the exporter writes the full 12Hz sequence. It uses the
actual renderer, not separate demonstration artwork. Older coverage and review notes are archived:
[rollout](archive/planning/activity-animation-rollout.md),
[simple scenes](archive/handoffs/sol-simple-actions.md),
[advanced scenes](archive/handoffs/sol-advanced-actions.md).
