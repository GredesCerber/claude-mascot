# Reforge: same character, new animation

Owner's decisions (2026-12-22):

- The 0.17.1 look stays: body 12x8 cells of 5 px, 2x2 arms, thin legs, 1x2 eyes, the
  highlight, the dark strip, the size and the recolouring. Other looks were prototyped and
  declined.
- All animation is redone: weight, tilt, squash, legs, eyes, props with small stories.
- The catalog shrinks from 78 scenes to about 40 strong ones; the rest are merged or dropped.
- There are several ways of doing everything (owner, 2026-12-22): a base action has 2 to 4
  variants that differ in idea or rhythm, not only in size. Quality before number. Walk and
  run stay one gait per temperament.
- Work happens on the `reforge` branch. After each batch the owner gets before/after GIFs.
  Nothing goes to `main` without the owner's approval; a release needs a separate "да".

Work starts in batches after 2026-12-24 21:00 (usage limit reset). At most one heavy
process at a time on the laptop.

## Scenes

The first twelve are redone first. "Absorbs" lists catalog IDs that disappear into a scene;
their slugs keep working as aliases for `--activity`.

| # | Scene | Built from | Absorbs |
| --- | --- | --- | --- |
| 1 | Headphones and dancing notes | new | 39 |
| 2 | Detective with a magnifier finds a bug | 25 | 46, 57 |
| 3 | Wizard: wand, sparks, a trick that misfires | 2 | 15, 17, 40 |
| 4 | Coffee: sleepy, sip, wide awake | 1 | |
| 5 | Broken heart is mended | 20 | 23, 45 |
| 6 | Angry laptop | 0 | 29, 31 |
| 7 | Barbell: struggles, then lifts it | 44 | 77 |
| 8 | Rocket launch | 58 | |
| 9 | Calm in the fire | 33 | |
| 10 | Ninja | 62 | |
| 11 | Confetti party | 76 | 4, 14, 35 |
| 12 | Light bulb idea | 38 | 16, 66, 67 |
| 13 | Writing code | 74 | 10, 49, 65 |
| 14 | Pair programming | 26 | |
| 15 | Plug and socket | 27 | 55 |
| 16 | Video game | 8 | |
| 17 | Laboratory | 43 | |
| 18 | Building blocks | 21 | 24, 47 |
| 19 | Repair with tools | 56 | |
| 20 | Server stack | 60 | 41 |
| 21 | Growing a plant | 34 | 9, 51 |
| 22 | Mushrooms | 50 | |
| 23 | Pie | 19 | |
| 24 | Padlock and key | 59 | |
| 25 | Shield | 6 | |
| 26 | Flag | 75 | 63 |
| 27 | Welcome banner | 72 | |
| 28 | "It depends" sign | 42 | 52 |
| 29 | Reading in glasses | 54 | 36, 53 |
| 30 | Map with points | 68 | 71 |
| 31 | Hourglass | 18 | |
| 32 | Sound sleep | 61 | 5 |
| 33 | Spiral of confusion | 22 | |
| 34 | Dizzy failure | 28 | |
| 35 | Error card | 64 | 11, 48 |
| 36 | Success check mark | 73 | 3, 69 |
| 37 | Leaf in the wind | 37 | |
| 38 | Speech bubbles | 13 | 70 |
| 39 | Dash | 7 | 32 |
| 40 | Costume | 12 | |
| 41 | Green globe | 30 | |

## Design (reviewed by the advisor, 2026-12-22)

- **Rig.** A new `rig` module: a rich `Pose` (tilt, squash, lift, four feet, two hands, eyes
  and mood, look, props), a pure `target(pet)` and a pure `draw(pose, palette)`.
- **Springs store offsets from the target**, only for physics-driven channels, in the pet,
  advanced at the fixed 240 Hz step. Zero by default, so a pet that is only scrubbed through
  time (Gallery, previews, tests) renders exactly the target.
- **Contacts are hard pins, applied last:** window corner, cursor, high-five, tower,
  leapfrog. Springs never write a pinned channel; squash and tilt move the shoulder, not the
  hand. A carrying pet does not stretch upwards. `rig::anchors(pose)` must equal the engine's
  point at scales 0.75 to 3.
- **Scenes are keyframe tables** (time, channel, value, easing with overshoot) plus small
  prop drawers. No springs in scenes, so they stay stateless.
- **One generic hand-off** (previous pose and a crossfade, captured in `set_state`) replaces
  `RestExit`, `SleepOrigin`, `SleepToSit`, `sit_from_dance` and `chase_plant`.
- **No pose clock in targets.** Sample at render time; round only when drawing. Feet use the
  engine's world plant positions. Sub-cell tilt and squash are the approved look, unlike the
  old whole-cell, 15-degree steps.
- **Migration.** New and old drawing are dispatched per state and per scene; the old code goes
  at the end. All 78 IDs stay until then, with `retired_into` hiding merged scenes from the
  menu, the Gallery and automatic choice. The last PR renumbers, replaces the literal `78`
  and adds slug aliases.

## Code map (batches 1 and 2)

- `rust/src/rig/mod.rs`: `Pose`, `Pins`, `Memory` in `Pet` (the last picture, the pose being
  left, two springs), `owns()` (which states and scenes the rig draws), `pins()`. Move a
  state over by adding it to `owns()` and `target()`, and by giving `outgoing()` a rough
  shape as long as its old drawing can hand over to a new one.
- Hand-offs are keyed by what is drawn: state, activity, owned by the rig. `set_state` starts
  one through `rig_leave`; a direct write of the state, a restarted scene or a change of
  `owns()` is found by comparing with the last picture, so pair scenes need no extra call.
- Planted feet stay with their support. Engine code that moves a pet together with its
  support calls `rig_carry`; what is left is clamped to `STRIDE`. `rig_pause` (paused or
  hidden) makes the next step ignore how far the pet was moved meanwhile.
- `rig/acts.rs`: targets of the calm base states, the jump and the balance reaction.
  `rig/run.rs`: run, chase and the braking step. `rig/air.rs`: carried, thrown, tumbling,
  dizzy. `rig/climb.rs`: climbing, the rim and their pins. `rig/drop.rs`: props of
  interrupted scenes. `rig/draw.rs`: the drawer. `rig/keys.rs`:
  keyframe tracks (`Key`, `Ease`, `sample`), the only curve helper.
- `rig/scenes.rs`: the scene table. An entry has `id`, `pose(t)`, `pins(t)`, `hides(t)`
  (arms the scene paints itself) and prop drawers `behind` and `front` the body. A new scene
  is one file plus one line in `SCENES`; `rig/coffee.rs` is the pattern.
- `Pose::lean` and `Pose::skew` together turn the body by up to about 25 degrees without
  resampling. A full turn (tumble) is `rig::turn`: the engine's own `tilt`, in steps of 7.5
  degrees, blitted by `render.rs`, with the height that an impact leaves and the ground on
  which the lowest point of the outline (not of a box around it) stays.
- The engine turns a hard fall into a bounce within one step and reports it with `rig_bounce`;
  `air::contact` keeps the picture on the ground for about 40 ms. A small pet that hits hard
  leaves earlier: the canvas has only 22 px below the feet anchor.
- A body that lands on its side is flattened towards the ground by `Turn::press`; the lower hip
  of the pose comes in as the engine sets it upright (`air::upright`), otherwise height would
  become a shift to the side.
- A landing starts from the last picture of the fall and presses the body down within
  `acts::sink`, 60 ms at 100%. The legs reach for the floor only on the way up of a jump.
- Turning round inside a gait: `Memory::phase` shifts its cycle. A mirrored walk is the same
  walk backwards with the pairs swapped, so all soles stay (`acts::reversed`). In a run
  (`run::turn`) the hind pair, seen from the new side, holds until the front pair has landed
  ahead, so one pair always stands and they never cross.
- Approach is drawn as Walk and Chase as Run (`drawn_as`), so changes between them are no
  hand-off. After a pointer slower than a run the engine alternates between Chase and Idle
  every few steps; `Memory::creep` turns that into one walk on the distance really covered.
- A carried pet is a pendulum (`Spring::tow`): the grabbed point of the trunk is pinned to
  the pointer in `air::hang`, after hand-off and springs. Its legs are a second, longer one.
- `rig/variants.rs`: which way a pet does an action. `Cast::pick(id, action, weights)` when
  the action starts, `variant(pet, action)` when it is drawn. It depends on the id and on how
  often this pet has done it, never repeats itself twice in a row, and is 0 for a pet that is
  only shown. `Pet::show_variant` fixes it for previews and tests.
- `rig/finish.rs`: from the first grip on a rim to standing on top, four ways (somersault,
  vault, pull-up, clumsy). Tracks are places of the window, not of the pet: the picture is on
  top after about 0.6 s and waits there for the engine, which moves as before. The engine only
  reports the free height over the rim (`rig_room`) and a window that moves (`rig_shaken`).
  Hands are pins on the edge, also while the whole picture turns.
- `rig/rest.rs`: sitting, sleeping, getting up. `Rest` remembers how deep the last picture
  was, so nothing stands up between two rests.
- Climbing limbs run on the climbed distance (`climb::grab`), so holds stay on the window
  whatever the engine's speed. `Pins::far` is the second hand at a wall, behind the body.
- `Memory::lost` is the prop of an interrupted scene. A rig scene gives `loose` (where its
  prop is) and `fallen` (the prop alone); it falls, bounces, lies and fades in the world.
  Props of the old scenes shrink behind the pet within 0.16 s.
- Units are sprite pixels at 100%, x forward, y up; only the drawer rounds and mirrors.
- `Renderer::old_drawing` draws everything the old way (comparisons only).
  `Renderer::in_window` lets planted soles make up for the window's whole-pixel position.
- GIFs: `cargo run --release --example reforge_compare -- OUTPUT [CLIP ...]`; the clip `cost`
  prints the time per frame, old and new.

## Pose channels for the scenes

What the scenes prototype (`reforge/proto/scenes.py`) uses, and where it is:

| Prototype | Rig |
| --- | --- |
| `openl`, `openr` | `eyes[side].open`, on top of `open` |
| `eye` happy, squeeze, angry, flat | weights in `eyes[side]`; shown above 0.5 |
| `lin`, `rin` (hand in front of the body) | `over[side]`, px inwards from the side |
| `lw`, `rw` (hand behind the back) | `arm[side]`, length factor |
| hand on a prop | `Scene::pins`: hands, soles, top of the head |
| `crouch`, `spread`, `f0`..`f3`, `tuck` | `y` and `feet`; no channel of their own |
| `soot`, `hide` | `soot`, `hidden` |

| `brow` (low, sullen lid) | `eyes[side].sad` |

## Porting a scene

One file in `rust/src/rig/scenes/`, one line in `SCENES`. The pieces:

- `scenes/cast.rs`: `Tracks` is the acting table, one track per channel, `..Tracks::REST` for
  the rest. `Act::at(t, &TRACKS)` samples it; the scene may add `hop`, `shake`, `gait` (a walk
  cycle driven by `x`, soles planted) or `grip` (a hand closed on a height), then `pose()`.
  Before the start and after the end it is exactly neutral.
- Units differ from the prototype: hands `up = (h + .55) * 15` and `out = (|h| - .62) * 9` px,
  `look` = `(5 * lookx, -4 * looky)` px. `reforge/proto/totable.py` in the work folder writes
  the Rust table from a prototype scene.
- `scenes/paint.rs`: `Art` (a bitmap with its colors that can turn, stretch, flip, ride on the
  tilt of the body), `disc`, `line`, `bar`, `puff` (clouds), `kick` (dust), `star`, `bang`,
  `drop`; on the stage `palm`, `eye`, `head`, `hat`, and `arm`, which paints an arm again over
  the prop it holds. `life(t, from, length)` is the clock of a particle, `chance` its fixed dice.
- `!` is symmetric; every other sign is `Art::sign()` and never mirrors.
- Layers: `behind` the body, `mid` over the body but under a hand laid on it, `front`.
- Within 14 px of the canvas edge a scene fades out, so props may come and go there. The pet
  itself must stay out of that rim.
- One version per scene for now. The moment where another ending could take over is a named
  constant, so a variant can branch there later.
- `scenes/tests.rs` checks every entry of the table: neutral ends, border, floor, mirror, no jumps or
  sliding soles, and the prop in the hand while `holds` says so.
- Pictures: `activity_frames OUTPUT --fps 25 SLUG`.

## Open work after the merge of the scene branch

1. The merge is verified: fmt, clippy and all tests on Windows and Linux (31fc43a).
2. **The engine follows the finish of a climb.** The picture is on top about a second before
   the engine, so clicks and commands use the old place. Intended design, nothing written yet:
   - When the hands take the rim (`finish::GRIP`), the engine picks the way and keeps its start
     time and two times per way: `up` (feet at the height of the rim) and `land`. Proposed
     seconds: somersault 0.22/0.54, vault 0.22/0.44, pull 0.36/0.62, clumsy 0.50/1.20.
   - Until `up` the state stays `Climb`, with x fixed at the side; then `Ledge` at the height
     of the rim, with x going inwards until `land`; about 0.12 s later `Idle`. The arc above
     the rim stays a matter of the picture, so a cancelled climb never leaves the pet in the
     air. Positions are functions of the time, not sums of steps.
   - The flourish after the landing goes on in `Idle` as long as the pet stands there. Then
     `finish::follow` must run before `Memory::catch_up`, or its end is a pop.
   - The support check that lets go of a window shorter than the reach must keep its exception
     for a climb from below.
   - Engine tests that contain the old timing: `corner_load_and_transfer_use_a_weighted_arc_on_both_sides`,
     `corner_grip_manual_climb_shifts_weight_onto_the_window`,
     `approach_climb_and_rollover_have_no_position_snap_at_any_scale` (speed limits); the
     exploration route must still pass through `Approach` after `Ledge`.
3. **Faults of batches 1 and 2 seen in the frames**, with their causes:
   - Done: bounce of a thrown pet above the ground.
   - Done: sideways jump of a thrown pet that lands on its feet.
   - Done: soles under the floor before a landing, and its squash in one picture.
   - Done: all feet in the air while turning round.
   - Still weak: a jump that is not commanded by a crouch has little anticipation.
4. Variants for Dance, Wave, Laptop, waking up, Stretch, LookAround, Peek, Happy, then landing
   and idle fidgets; sitting down and falling asleep have one way each so far. Only then can
   `RestExit`, `SleepOrigin`, `SleepToSit` and `sit_from_dance` go.

## Batches

1. Rig, Idle, Walk, Jump/Fall/Land, Hold (cursor pin), Coffee. Proves every part once. Done.
2. Run, Chase, Approach, Crouch, Climb, Ledge, drag, Thrown, Dizzy, the balance reaction,
   props of interrupted scenes. Done; Peek is left to batch 3, where it is listed.
3. Sit, Sleep, Wave, Dance, Stretch, LookAround, Peek, Laptop, Happy.
4. Social play and the tower.
5. Scenes 1-12 (without Coffee).
6. The other scenes, eight to ten at a time.
7. Removal of the old code, catalog renumbering, README images, app icon check, docs.

## Checks for every batch

- Kept as gates: all engine, contact, tower, leapfrog, social and exploration tests,
  `motion_matrix.rs`, and the mirror and neutral-endpoint tests in `animation_frames.rs`.
- Tests that encode the old drawing are replaced together with the code and listed in the PR.
- Before/after GIFs at 75%, 100% and 200% on light and dark backgrounds, looked at frame by
  frame; loop seams compared numerically; frame cost not above today's.

The prototype that defines the target lives in the work folder (`reforge/proto/rig.py`,
`cur.py`), its GIFs in `reforge/gif/now-*.gif`.
