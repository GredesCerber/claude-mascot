# Pixel activities

The catalog contains 78 entries with stable IDs 0–77. 41 of them can be seen and
chosen; the other 37 were merged into these (`MERGED` in `activities.rs`, table in
[reforge.md](../../docs/reforge.md)). A merged entry keeps its ID and slug: a menu
command or `--activity` that names it plays the scene that took it in, and the search in
the Gallery finds that scene by the old names too. Scenes 0–74 have authored
start/action/end sequences in `src/pack_actions/` (`simple.rs`, `advanced.rs` and the
gallery modules); scenes 75–77 (flag, confetti stomp, dumbbell workout) live in
`showcase.rs`. Everything is procedural pixel art drawn by the renderer: the app
loads no image or SVG files, and no bodies, faces, other people or pets are painted
by the activity layer.

`pack_actions::Frame` shares physical palm geometry with the canonical renderer.
Props have back and foreground passes; the latter holds cups, glasses and
costume edges without replacing the body or eyes. An activity's visual rig
ignores residual impact squash/rotation, while physics values keep updating.
Positions use whole logical pixels and the shared 12Hz pose clock. Mirroring
moves held objects and hands together; readable sign lettering stays readable.
User body colors apply to every pose.

The scenes in `showcase.rs` use separate timed beats for the waving flag, two
hand-launched confetti bursts and two dumbbell repetitions. Grounded
walking/jumping keeps the existing physics and has a short palm settling pose on
touchdown.

Changing the order of catalog entries would change stable IDs and is a
compatibility change.

Several tests guard the frames: `pack_actions/travel.rs` fails when a paw moves more
than 4 cells in one 12 Hz tick (10 deliberate accents, such as the lightning strike and
the confetti stomp, are listed with a reason, and the list can only shrink), and when one
of those accents falls inside a window where the paw holds a prop (only the bulb flash
may); unit tests in `render.rs` check that nothing is drawn past the canvas edge; `tests/animation_frames.rs` checks that every left-facing frame is
the exact reflection of the right-facing one (lettering is checked for readability
instead) and that every scene starts and ends on the neutral pose. The same file also
checks base states: the held pet keeps four separate toes, the walking stride mirrors
pixel for pixel, and the body moves at most two cells per pose tick when the pet gets up
from Sit or Sleep or sits down at the laptop.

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
