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

## Checks

6c2ced6 on GitHub: fmt, clippy and tests on Windows (605 passed, 1 ignored) and tests with `--headless` on
Linux (528 passed), none failed. The first five commits of the branch each have failing tests: they were pushed
to be checked. Nothing was measured for cost per frame except a rough run: 13 s with eight pets in a tower
take about 0.5 s of one core.

## Looked at

Strips of consecutive pictures: the bow and the fall, all high fives (also 1.0 with 1.5), headspin,
heart, fright, tug of war, catches of tag, leaps, charge and roll, towers of 3, 4, 5 and 8, mixed sizes,
wobble, sneeze, a base pulled out, a high five broken off. Whole sheets of everything else.

## Weak, or for somebody else

- **A broken tower does not fall apart.** If the lowest pet gets a command, the others stay in the air
  on its head, in the state `Fall` (watched for 8 s); if it is pulled out, they drop straight down and stay a
  column. The engine did this before; only the flailing is new. A push to the side in
  `SocialCoordinator::finish_tower` would cure it. It is physics, so it is left to the owner.
- In a tall tower every pet sinks by 2 or 3 px only: there is no more room under the picture.
- A pet carries a much larger one by stretching. From about 1 to 2 it holds it up with its arms, which
  no test covers.
- In tag the hand is on the friend's back exactly only for pets of about the same size.
- Props between two pets (heart, spark) stop at the edge of a window: with more than 250 px between
  them there is a hole in the middle.
- Whose window is on top decides which hand covers the other one.

## Next

The owner looks at the GIFs. Then merge into `reforge`; expect small conflicts in `rig/variants.rs`
(list of actions) and `rig/mod.rs`.
