# Social play

The social coordinator uses stable pet IDs and fixed-size pair slots. Manual
requests are resolved against the current pet list on the next scheduler tick;
autonomous play is deterministic and infrequent. It never moves the operating
system cursor.

If a friend disappears or leaves the nearby range during an automatic
invitation, the inviter releases the approach and looks at the last known
position for 0.65 s. It cannot immediately start another automatic meeting.
Manual commands, long-distance menu requests and loss of support take priority.

## Tag

Tag lasts about 7.5 seconds on a shared, sufficiently wide floor or visible
window ledge. One pet runs after its friend and the other runs toward the
available runway. A gentle catch swaps roles with a short cooldown. Both actors
remain within the support bounds. A catch in the last 1.6 seconds ends the game. Dragging either pet, issuing a command,
removing a participant, closing their supporting window, or disabling social
play cancels the pair and clears its motion intents.

## Tower

Tower reserves all available pets on one support, up to eight. A group base is
chosen near the support center and the others jump in order of distance. Each
trajectory rises clear of the column before crossing it and perches only on a
descending head crossing. The complete group must fit by height and jump range;
an unsafe group is refused with a bubble instead of taking a silent subset.

After about 2.5 seconds together, upper pets dismount one by one, waiting for
the preceding pet to clear the column horizontally. Each one jumps to a landing
place of its own, to both sides in turn while there is room. Mixed sizes, support
loss, input, removal and timeout have explicit cancellation rules. Reserved members
do not receive mutual free-steering or body impulses during planned stack motion;
whoever has jumped off is an ordinary body again.

A tower that breaks topples: the upper pets are pushed to alternating sides, the
higher the faster, away from a wall that is too close, and the fastest roll. A
body that comes to rest on a head slides off it, so nobody stays in the air.

## At the edge of the screen

`game_room` has the measured reach of every game beyond the two bodies. Two who would play partly
outside the screen first go inwards together (`goes_into_sight`), at a run if the user asked for the
game, and once only: if something comes in the way they play where they are.

## The user's hand

A pet can be put onto a friend, taken out again, thrown to somebody or put down
next to somebody. `social_hands.rs` and `social_toys.rs` answer that; both work with
the social setting on only.

**A tower by hand.** A pet that is let go gently at or up to 110 px above a head (at
100 %) stays there. It is the tower of above with `by_hand`: the members are led to
their places instead of leaping, so nobody misses. Any friend on a support can be the
base, a sleeper or one in a scene too. It stops walking and looks up while the user
holds somebody over its head, and nobody is shoved by a pet that is carried past.

- Several towers may stand at the same time, up to four of two. While the user builds on one the
  others wait, and in the end they come down one after the other. Whoever comes down from one passes
  the next one instead of knocking it over; a throw still does. The pets on their own build one only
  while none stands.
- Two towers on one floor compare (`social_rivals.rs`): when one has grown and both have stood for a
  moment, the top ones wave, the higher one is proud and the lower one answers.
- A throw that brings a tower down with another one right behind it takes that along, and so on
  through the row.
- Taking one out lowers the ones above by a storey. Without its base the tower falls.
- A click pets a member. A command makes it leave; the rest stays.
- Put on by more than 14 px beside the middle, a pet stands askew. If the weight on
  any head gets more than 20 px beside it, the tower rocks for 1.3 s and falls. To take
  one off in time saves it.
- After 45 s without a change they get tired and jump down as from any tower.
- Only the one on top speaks: it would cover the words of the others.

**A catch.** For a thrown pet the coordinator works out where it will come down. An idle
friend that can be there in time runs and catches it on its head; five seconds later they
part. A throw too fast sideways (950 px/s) knocks over as before. A throw into the side of
a tower brings it down.

**A visit.** Next to a friend who has nothing to do the newcomer is greeted. Next to a
scene it watches at once; every third time it says boo instead, and gets chased for it.

**Sleepers** less than 220 px apart move together, a little whenever they turn over.

Pictures: `cargo run --release --example play_gif -- OUTPUT gif [CLIP ...]`.

**Marks for a throw.** Up to three friends who have nothing to do and are within 900 px hold
up a card, 3 to 10, one after the other: farther, higher and longer is better, and they never
quite agree. A flight under 0.55 s, a pet that is caught or taken in hand again get none.
`social_jury.rs`; the cards are drawn by `rig/scenes/marks.rs` as an answer (`Answer::Mark`).

## Train

Two or more on one floor line up behind the outermost one, on the side with more room, hold
on to each other and ride for 13 seconds. The one in front steams. At the end of the floor,
before a scene or before somebody who does not ride along they all turn round and the last
one leads. Whoever the user takes out leaves no gap; one alone is no train. Of their own
accord only three or more, and then the place where the user types is an end as well. They
pass whoever stands between two wagons. `social_train.rs`.

## Holidays

On these days, by the clock of the computer, pets wear something on their heads. There are
three hats for every holiday; which one a pet wears goes by its number (`holidays.rs` has the
dates, `rig/hats.rs` and `rig/hats/art.rs` the drawings):

| Days | Holiday | Hats |
| --- | --- | --- |
| 15 December to 14 January | New Year | red cap, knitted cap, antlers |
| 12 to 14 February | Valentine's Day | headband with hearts, bow, beret with a heart |
| 6 to 8 March | International Women's Day | wreath of flowers, sun hat, tulips |
| 1 April | April Fools' Day | jester's cap, clown's wig, saucepan |
| 12 April | International Day of Human Space Flight | rocket, antennae with stars, Saturn |
| 22 April | Earth Day | sprout, globe, tree |
| 1 June | Children's Day | propeller cap, paper boat, party hat |
| 5 October | World Teachers' Day | graduation cap, books, apple |
| 25 to 31 October | Halloween | witch's hat, pumpkin, bat |

A scene takes the hat off, and so does a friend on the head. "Holiday hats" on the page
Character turns all of them off. The host sets `Pet::holiday`; the simulation itself knows
no date. Holidays whose date moves are left out.

Snowballs can be asked for at any time; around New Year pets also start them by
themselves. Three ways, see the table below. Both windows paint a ball that flies, each as
far as it reaches; hand and face are the same points seen from either side.

**Presents.** One brings out a box, pushes it over and the other one opens it. The box
belongs to the friend and has its size: up to the middle of the way the giver paints it,
from there on the one who gets it, never both. They do it all year,
a little more often around New Year. `rig/social/gift.rs`.

## Fireworks

"Fireworks" in "What to do": the pet counts down from three with a card for every second,
then it and every friend who has time light something, one after the other: rockets,
sparklers or a cracker. One pet is enough, and the social setting does not matter. While it
lasts nobody begins a game. `social_fireworks.rs`, drawn as answers by
`rig/scenes/firework.rs`.

Ten seconds before midnight on 31 December, by the clock of the computer, somebody counts
down from ten, if "Holiday hats" is on and the pets are not hidden. If the user takes the
one who counts away, a friend goes on at the right figure. Whoever sleeps or plays a scene is
left alone, and so is everybody with reactions off or in quiet mode; if that is all of them,
there is no show. The host tells `SocialCoordinator::new_year` in every pass how much is left,
so pets that were hidden for a moment go on at the right figure.

## Leapfrog

Two friends alternate between crouching and jumping across one another, changing
roles after landing. The arc is just high enough for the jumper to touch the bent
back, and the two do not collide with each other during the game. Headroom and a
safe shared runway are required. Ordinary
walking can also trigger a single jump over a friend, separate from this game.

Two friends play what they would like (`wish`): if they stand too far apart for it, one goes over
first. Comfort is for those who are unhappy, and rare otherwise. If there are too few friends for a
tower or a train they look again after 12 s.

Greeting, dancing and comfort work from a distance without pulling friends
together. High-five and shared laptop use separate, closer, scale-aware ranges.

Completing a high-five, dance or shared laptop scene leaves a short
acknowledgment of five twelfths of a second: the initiator raises a palm,
salutes or points with a wink, and their friend nods once, twice or with the
whole body. It plays after both are free, never on cancellation. Dragging,
sitting or starting another scene takes precedence immediately. Tag, leapfrog,
rough play and the tower end with a laugh or a sigh of relief instead.

## How it is drawn

`rig/social/` holds one file per kind of play. Every pet has its own window, so
both work out their pictures from the same few numbers: the clock of the pair
(`SocialActivity::elapsed`), the role, the distance, the size of the partner and
the way they play. The coordinator picks one of three ways for all
participants by the temperament of the initiator, never the last way of any of
them if that leaves one, and leaves out what is thrown over (the heart, the wave)
when the gap is too wide for two windows to show it whole. It hands over what the picture needs: how large the
partner is, who feels worse, when a jump began, who was caught, and for a
tower the whole stack.

| Kind | Ways |
| --- | --- |
| Greeting | a hop answered twice as loud; bow against bow until one falls on its nose; shy |
| High five | clean; past each other first; so hard that the partner spins |
| Dance | copy my step; a wave through both; robot against headspin |
| Comfort | the rain cloud is blown away; a heart is thrown over; a clown who falls by accident |
| Shared laptop | a funny film that turns scary; a mistake found together; a tug of war |
| Tag | giggling; as an airplane; teasing |
| Leapfrog | legs apart; a roll; on the belly |
| Snowballs | one each, then two that meet; ducks, shows off and gets the next one; a ball too large for its maker |
| Present | a rubber duck; a boxing glove on a spring; a box in a box in a box |
| Tower | a wave of arms; a wobble; a sneeze |
| Rough play | boxing; bull and matador; out of the blue |

Palms of a high five meet edge to edge, shared by size, so that a small and a
large pet reach the same point. In a tower every pet computes the poses of all
below it and puts its soles on the head that this gives: the stack sags under
its weight, shocks run down through it and a sway travels up. The smallest
member limits how far it may sag, because a window has 22 px below the feet.

Pictures: `cargo run --release --example social_gif -- OUTPUT gif [CLIP ...]`.

## Rough play

A short, friendly shove between two content Claudes on one wide support. Both
square up for 0.8 seconds, the initiator runs in and stops
just short of body contact, and the partner receives a small playful hop with
about one roll, a short dizzy beat and a laugh. The shove needs room on the
partner's far side, both moods at least 40, and for autonomous selection random
activities enabled, intensity of at least 25 and moods of at least 55. It is a
rare, separately hashed choice. Sleep, dragging, manual commands, chase, lost
support, disabled social play and existing pair or tower ownership all prevent
or cancel it without a shove.

## Knock-back

Only genuinely hard hits tumble a Claude: a side contact closing at 480 px/s or
more (vertical drops need 950 px/s), a thrown body hitting a screen edge at
900 px/s or more, or a hard thrown floor landing. The receiving body must also
change velocity by at least 240 px/s, so walking, running, tag, leapfrog, jump
overs and a normal hop onto a friend's head never spin. Pets owned by a social
coordinator only tumble from much harder hits.

A tumble keeps the ordinary momentum transfer, gives a grounded body a bounded
upward pop, and spins in the direction of the push (at most 14 rad/s, lightly
damped). It has one or two floor bounces, then a 0.7 to 1.8 second dizzy
recovery with circling stars before Claude eases upright. A 0.45 second
cooldown prevents a second launch from the same collision. The body stays below
the top of the work area and inside its walls. Petting, jumping, dragging and
commands interrupt the tumble or dizziness. The renderer rotates only the body
sprite, sampled on the shared 12 Hz pose clock in 15 degree nearest-neighbor
steps; speech stays upright.

All interactions are cancelled when actor identity, support, or manual input
becomes invalid. No pair may claim a ghost actor after list compaction because
all participation is resolved by stable IDs every update.
