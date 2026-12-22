# Port of the scenes: notes

Branch `reforge-cloud`. One commit per scene; the local session reads this file to follow.

## Done

| Scene | Catalog | What differs from the prototype |
| --- | --- | --- |
| Light bulb | 38 | The falling bulb tumbles around its middle and lands in the hand; the hand dips before the toss, and the bulb goes to the head in one arc, without the stop of 0.15 s. |

## Replaced tests

- `pack_actions/travel.rs`: `palm_travel` skips every scene the rig draws, since nobody sees the
  old palms; `rig::scenes::tests` watches the new hands. Gone with it: the exceptions of scenes 2
  and 38 and the held bulb in `held_prop_travel`.
- `preferences.rs`, Gallery search: "lightbulb" now finds "Light bulb idea".

## Checks

Per scene: fmt, clippy, all library tests, `animation_frames`; every third scene the full
`cargo test --locked` and `cargo run --locked -- --headless`. Results are listed below.

- On Linux `cargo clippy --all-targets -D warnings` stops at an unused import of `Settings` in
  `main.rs`, which only the Windows code uses. It was there before; the library, the tests and
  the examples are clean here, and the Windows job of the CI runs clippy on everything.

## Still weak

- Nothing recorded yet.

## Next

Broken heart (20), confetti (76), rocket (58), calm in the fire (33), angry laptop (0), then
the scenes of `proto/scenes2.py` in the order of the table in `docs/reforge.md`.
