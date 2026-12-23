# What the pets do together (batch 4): notes

Branch `reforge-social-2`, cut from `reforge` eb5f446. Code: `rust/src/rig/social/` (loaded as a child
of `rig::scenes`, so it uses the scene tools without changing them), one file per kind, tests in
`tests.rs`. Pictures: `rust/examples/social_gif.rs`, output in `gif/soc-*.gif`, `gif/check-soc-*.png`.

## Kinds and ways (three each, both or all pets play the same one)

| Kind | 0 | 1 | 2 |
| --- | --- | --- | --- |
| Greeting | hop, answered twice as loud | bow against bow, falls on its nose | shy |
| High five | clean | past each other, then carefully | so hard that the partner spins |
| Dance | copy my step | a wave through both, over the gap | robot against headspin |
| Comfort | blows the rain cloud away | throws a heart over | clown, falls by accident |
| Laptop | film, funny, then scary | a mistake that two find | tug of war, snaps |
| Tag | giggles | airplane | teases |
| Leapfrog | legs apart | a roll | on the belly |
| Tower | wave of arms | wobble | sneeze |
| Rough play | boxing | bull and matador | "it was not me" |
| Sign after a game | palm, nod | salute, two nods | point and wink, bow |

Also: the run-up from afar (waves, the other one waits), a laugh after tag, leapfrog and rough play,
a sigh of the lowest one after a tower, flailing when a tower falls.

From the prototypes: the three greetings and the three high fives, the spin shortened to the 2 s of
the engine. No duration was changed.

## How it works

- `Cue` is all that a picture depends on: clock, role, way, distance, size of the partner. `Play` in
  `rig::Memory` keeps what the coordinator says beyond `SocialActivity`.
- Palms meet at a share of the distance by size (`meeting`); equal pets meet in the middle as before.
- Tower: every pet computes all poses below its own (`tower::pose`). Heads may only sink as far as the
  smallest pet can follow: its window has 22 px under the feet (`Stack::carry`).
- Props are painted outside of the body layer (`social::props`), so they stay upright when a pet turns
  over; if a game breaks off they shrink away in 0.16 s.

## Shared files (all small)

`rig/mod.rs`: `Memory::play`, `owns`, `target`, `stands`, `inertia`, `rig_advance`, landing in a game.
`rig/variants.rs`: ten actions, `Cast::last` and `take`. `rig/acts.rs`: `courtesy` calls `nod::sign`.
`rig/air.rs`, `rig/drop.rs`, `rig/draw.rs` (`Brush::melting`), `rig/scenes.rs` (one `mod` line).
They are in the same commit as the module, because neither compiles without the other.
`social.rs` (coordinator): picks the way, reports size, mood, jumps, catches and the stack; turns the
caught one and both leapfroggers to each other. Nothing else about the rules changed.

## Replaced tests

All in `render.rs`; they measured the old drawing (a palm in the highlight color, the lid of the old
laptop, an arm above a fixed row). New ones in `rig/social/tests.rs`:

- `high_five_reply_is_staggered_but_the_raised_palms_meet_once`,
  `high_five_reaches_toward_friend_when_facing_left_or_right`,
  `high_five_lifts_and_returns_the_hand_instead_of_only_blinking_a_spark`:
  now `palms_meet_edge_to_edge_at_every_size_and_only_then`, `the_one_who_began_moves_first`.
- `greeting_partner_watches_before_waving_and_then_lowers_the_arm`: `the_one_who_began_moves_first`,
  `games_begin_and_end_as_the_standing_pet`.
- `shared_laptop_reaches_only_after_opening_and_retracts_during_close`,
  `a_shared_laptop_has_one_owner_and_sits_between_the_two_pets`:
  `one_laptop_stands_in_the_middle_and_belongs_to_one`, `games_begin_and_end_as_the_standing_pet`.

## After the two reviews (greeting to comfort, laptop to tower)

- **Broken tower**: whoever stands above is thrown to both sides in turn, the higher the faster, and
  rolls from 480 px/s on (`finish_tower`, `Pet::topple`). A body at rest on a head slides off it and the
  one below passes the other way; arms (16 px) hold nobody up; bodies inside each other part at 600 px/s,
  not at once (`contacts.rs`). A body near a wall is no longer pulled off it in one step (`engine.rs`).
- **Finished tower**: everybody jumps to a landing place of its own (`TowerGroup::leaves`), and is a body
  like any other from the moment it has left. The next one waits for the larger of the two.
- **Leapfrog**: lower arc (rise from 74, was 140), so that soles, belly or a corner touch the bent back.
  The two of a game no longer collide with each other, and go sideways from 24 px on. The jumper steers
  by the time that is left (`engine.rs`): before, the last step put it 5 px on, onto its place.
- **Tag** ends with the last catch if there are less than 1.6 s left.
- Heart and wave are only chosen up to 112 px (of a pet of size 1) between two pets: further away a
  window cuts them.
- A shared clock for the hand-off: a game keeps its own when the state changes.
- Hands on mouth or chin stay under the eyes, a spinning pet keeps its eyes on the body, nobody laughs
  in step, a fright has no wind-up.

Files touched for it besides the module: `contacts.rs`, `engine.rs`, `engine_impact.rs`, `leapfrog.rs`,
`rig/mod.rs`, `social.rs`. New tests: `rust/tests/tower_topple_regression.rs` (2 to 8 pets, mixed sizes, walls,
windows that close or move, eight on a wide and a narrow floor, no push over 5 px in a step of 1/120 s
beyond the own speed), two in `rig/social/tests.rs` for things thrown over a gap. One test of this batch was
changed: `one_laptop_stands_in_the_middle_and_belongs_to_one` finds the case by its bottom rail and not by
the light upper edge, because the hand of the owner now lies on that; the tolerance is the same.

Left as it is: the runner's hand dips once when the wave of the run ends and the one of the greeting begins
(two waves, not a jump); the snapped laptop shuts in one picture, under the sparks; the end of rough play
(hand on mouth, laugh) is the same in all three ways.

## Checks

e92de4c on GitHub: fmt, clippy and tests on Windows (614 passed, 1 ignored) and tests with `--headless` on
Linux (537 passed), none failed. The three commits before it (a2357b3, 04e8428, 81b00ed) each have one to three
failing tests, and 04e8428 a clippy error: the unit tests only run on GitHub. Squash them or take them together.
The same holds for the first five commits of the branch.

## Looked at

Strips of consecutive pictures of every clip that was changed after the reviews, and whole sheets of the rest.

## Weak, or for somebody else

- In a tall tower every pet sinks by 2 or 3 px only: there is no more room under the picture.
- A pet carries a much larger one by stretching. From about 1 to 2 it holds it up with its arms, which
  no test covers.
- In tag the hand is on the friend's back exactly only for pets of about the same size.
- On a floor hardly wider than the pets some still bounce off a head on their way down.
- Whose window is on top decides which hand covers the other one.

## Next

The owner looks at the GIFs. Then merge into `reforge`; expect small conflicts in `rig/variants.rs`
(list of actions) and `rig/mod.rs`.
