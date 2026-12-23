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
