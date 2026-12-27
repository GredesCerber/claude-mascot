# Context, distance and contact

The desktop simulation uses local rules and public window/cursor snapshots.
It does not send desktop context to an online model, read folder contents or
observe keyboard input. Decisions have explicit reasons, priorities and
cooldowns so a pet can keep its current intention instead of changing every frame.

Dialogue uses 37 event/role banks and four scene-specific lines for each of the
75 activities. It distinguishes opening/navigation in Explorer from merely
refocusing an existing folder window. Recent lines are remembered, repeated
same-event clicks are throttled and ambient speech waits after an action.
Native sessions reseed only speech; deterministic physics randomness is untouched.
Close social partners take turns showing bubbles.

Manual input comes first. Dragging, explicit sleep/sit, a selected activity or
an owned social scene prevents optional idle reactions from replacing it.
Explorer activity, nearby friends, available support and mood can invite a
brief observation or rest. Existing cursor play and video-window interest use
their own bounded routes. A quiet pet continues to obey manual commands.
A pet that was told to sleep sleeps on while the user works. It wakes up when the
user has been away for a minute or more and is back.

## Personal space

The default free gap between body edges is 24–96 pixels at scale 1; the body
half-width allowance is 40 pixels per pet and scales with the pet. The selected
range is a settling band, not a leash: pets may wander farther apart and do not
have to approach one another to greet, dance or offer comfort. Contact actions
such as high-five have a separate, closer distance range.

Crowding produces bounded steering with hysteresis. During ordinary walking,
a pet can jump over a friend when the runway and headroom allow it. For
head-on walkers on a window ledge, the lower stable ID takes the jump. After a
safe launch the other pauses mid-step and looks up for about 0.36 s at normal
scale. This does not suspend support checks, contact physics or commands.
Without a safe launch it yields or waits. This is distinct from throwing a pet into another pet.
A short run of a pet's own looks ahead as well: it leaps over whoever is in the
way, and stops if there is no room to land, if another runner leaps, or if a
friend is just coming down there. A game of tag runs past bystanders. Eight pets
on one 1920 px floor so push each other about 16 px a minute instead of 368.
Sleep, manual actions, different windows and monitor-separated supports are
not treated as a reason to pull two pets together.

The Desktop section of the settings window offers closer, normal and farther,
and the numbers behind them. `--spacing MIN:MAX` saves a custom range, for
example `--spacing 32:112`. Values are checked before use.

## Play with windows

A pet that stands about before a window, or on top of one, plays with it now and then:
every 38 to 68 seconds at the usual intensity, plus the few seconds until it has the idea.
`engine_windows.rs` decides, `rig/scenes/windows.rs` draws; the ideas are answers
(`State::Watch`) that belong to nobody else's scene.

| Where | Ideas |
| --- | --- |
| Before or on a window of the file manager | leafs through a folder and finds its own picture; dives into one head first |
| Before any other window | reads along with its back to the user (shrugs, laughs or falls asleep); a magnifying glass; knocks and listens; polishes the pane |
| On top of any other window | the magnifying glass; knocks |

- A folder that the user opens is looked into at once, also after a walk of up to 420 px;
  of several pets not all go, and they stand side by side. The next folder in the same window
  counts only after the usual rest.
- When the user has been typing for six seconds, a pet on the same monitor that has nothing
  to do takes out its laptop and types along, every one or two minutes at most. It knows that
  somebody types and where (`World::typing`), not what. Not on Linux yet.
- A window that is closed or minimized behind an idle pet is missed, and so is one a pet is
  busy with. One that is dragged away or
  covered is simply let go.
- "Play with a window" in "What to do" asks for one: the pet goes to the nearest window
  that reaches down to its floor, or climbs one if there is none and plays up there.
- On the way up a window, one of five ways over the rim begins with three chin-ups.
- It needs reactions and scenes of its own to be on, and stops for everything the user or
  a friend wants. A pet without a window near it behaves as before, down to the random numbers.

It knows where a window is, whether it is on top there, whether the file manager owns it
(by its class) and whether it still exists. What is written in it or lies in the folder it
does not know: the papers and the letters are drawn. It clicks and moves nothing.

## Play on icons

`engine_icons.rs` decides. It knows which icon is the recycle bin and whether that holds
anything, which icons are folders and which are programs (`World::icons`), and where they are.
It reads no names and opens, moves and deletes nothing.

| On | Ideas |
| --- | --- |
| The recycle bin | rummages in it; finds it empty; looks what has just been thrown away |
| A folder | peeps in and pulls something out; gets stuck; hides (never the same twice in a row) |
| A program | knocks; pushes it with its shoulder |

- A pet that stands on an icon steps into its middle, plays within a few seconds and then rests
  25 to 45 seconds at the usual intensity.
- Every 35 to 75 seconds an idle pet elsewhere sets off: for the bin (most often), a folder or,
  now and then, the nearest program, never the one of the last time while there is another. It
  goes up to 1400 px at 100% to get below it, a longer way at a run, and jumps off the icon it
  stands on if the way begins on the floor.
- When something is thrown into a visible bin, half of the idle pets (a lone one always) go and
  look, at most every 20 seconds. An emptied bin only gets a word from a pet that sits there.
- One new icon that stays for a second is measured. One that vanishes startles a pet on another
  icon or close below it. Several changes at once, an empty list or another screen layout mean
  nothing.
- A covered, moved or removed icon ends the play.
- Explorer moves an icon at once when the user lets go of it. Nobody rides along: the pet falls
  where it stands, wonders, and after about three seconds goes after its icon, however far
  (`loses_icon`, `goes_after_icon`).
- "Rummage on the desktop" in "What to do" asks for one, chosen in the same way, however far it
  is; if there is none within reach, the pet plays with a window instead.
- Everything else is as for windows: the switches, quiet mode, intensity 0, the typing zone,
  friends' scenes, orders and full screen.

A hop goes upwards only, at most about 830 px at 100%, and the pet has to fit on the screen
above the icon. A higher icon is reached over another one of the same column. Before a bin or a
folder with no room above it, as in the top left corner, the pet leaps up from below, takes hold
of it (`hangs`) and plays in front of it: through a door in the front of the bin, or under the
cover of the folder; the next time it only knocks, and a ball of paper or a paper plane comes out. Then it lets go.

**Size.** Icons have their size and the user has chosen one for the pets. On the last leap the pet
takes on the size that suits the icon (`Fit`, from 0.3 to 1.6 times its own; the width of the bin
or folder that is to be seen, else the size of the pictures), plays, and is itself again afterwards. The host calls `set_size` and paints with
`repaint_fit`: the window keeps its size, and the feet their place in it.

**Edge.** The cell of an icon begins well above the thing in its picture. For every icon the
host finds in the opacity of the picture where to stand (`desktop_kinds::outline`): the first row
that is wide enough, for the bin and the folders their rim or front. The rectangle of the icon
begins there. The pictures come from the cache of Explorer, one after the other on a thread of
their own, about ten minutes apart. An edge stays until the icon moves or another item lies there.
If the picture tells nothing, the cell counts. Photos lie at the lower end of their square.

## The computer

`engine_computer.rs`, `rig/scenes/computer.rs`. The host tells facts (`World::computer`), no
titles, no names:

| What | The pet |
| --- | --- |
| Music plays | headphones, conductor, guitar; often in the first two minutes, then with longer and longer pauses; stops with it |
| A full hour | is a cuckoo clock and calls as often as the hour; of several pets about half |
| 15 % or less in the battery, no charger | is worn out and holds up a plug, every four to six minutes |
| The charger goes in | a jolt, and full of energy |
| The user is back after five minutes or more | is very glad |

All of it only from an idle pet with reactions on, no quiet mode and an intensity over 0. While
the computer does nothing special nothing changes, not even the random numbers.

Music counts from two polls on and only from a music app, such as Spotify, Yandex Music or AIMP:
browsers call every video music, so they never count. For up to a quarter of an hour without the user it keeps
the pets awake, and whoever listens or watches is not away. A loose plug is worth one jolt in a
minute and a half. Of several pets all play, but only about a third of them says something.

## Windows that move, their edges, and the mouse

`engine_edges.rs`, `rig/scenes/edges.rs`. The pet knows where windows and the mouse are and touches
neither.

- **Dragged window:** after 240 px (at 100 %) in one go a pet on top of it surfs, on a board or flat on
  its tummy, until the window stands still for 0.6 s. Four strokes to and fro in quick succession
  make it dizzy.
- **Still mouse:** one that has been lying for 6 s at the height of a pet is poked with a stick or
  leaned on. One that lies higher, up to 420 px at 100 %, is jumped for from right below. When it moves the pet jumps.
- **Edge:** a pet beside a window that reaches down to the floor goes behind its edge, peeps out and
  comes back. If the window goes away or moves it is found out.

One pet to a mouse or a window, about once a minute, with the same switches as the rest.

## Let go of beside a window

A pet that the user puts down (not throws) within reach of the edge of a window takes hold of it
(`engine_grab.rs`): of the left or right side, or before the window of its upper or lower edge. It
hangs there for 1.1 s, swings, and climbs up. Where a window has no room above it, such as one snapped
to half of the screen, it lets go after 2.6 s. Not if something lies over that edge, if the edge is not
on the screen, near the floor, above the upper edge (it lands on that), in quiet mode, without reactions
of its own, in full screen, or where the user types. A friend below catches it first.

**Thrown** from the bare desktop against the left or right side of a window, a pet takes hold of it if
it is slower than 700 px/s. A faster one sticks to it for 0.6 s, slides down 95 px, and then holds on
(three times in five) or falls. One that is thrown from before a window flies before all of them, and
over the upper edge it lands on top as ever.

**In the hand** it stretches its arms out for the edge that it would take if it were let go.

## How often

`cargo run --release --example life_report` counts what begins in an ordinary day at the desk, for one
pet and for four: every scene, game and play per hour, and what the pets do in between. Look at it
after a new play: it must not push the others out, and has to be seen now and then itself.

## Physical contact

The contact coordinator checks at most eight bodies (28 pairs), including
swept fast crossings. Strong hits exchange velocity using scaled body mass
and restitution. A dragged pet is kinematic, preserving the pointer's control.
Soft contact resolves overlap without repeatedly injecting impulse energy.
Members of a coordinated tower follow its assembly/dismount plan; unrelated
impacts can interrupt their scene. Contact and spacing contain no native UI calls.

## Preferences and color

The modeless native settings window shares the app's bounded message pump.
Its Character section sets how often pets act on their own. Intensity changes optional activity
frequency, not the physics step or the presentation frame rate.

Each live Claude can use its own body color. Native palette presets and the
system color picker derive matching shadows/highlights from one RGB color.
The original palette remains exact; dark colors use readable light eyes.
Accessories keep their own colors. The last selected color is saved as the
default for newly invited pets and future sessions; a persistent multi-pet
roster is not implemented.

## Exploration routes (0.9.0)

Pure geometry planners are separated from `engine_exploration.rs`, which owns
approach, crouch, flight, climb and ledge arrival. Decisions use the simulation
RNG; safety checks use window IDs and geometry only. Normal transitions use
17% exploration / up to 25% ledge-descent thresholds, bounded by availability,
intensity and cooldowns. Manual commands and social activities have priority.
Short routes have a 45-second lifetime; a long climb has a larger finite budget
calculated from its approach distance and vertical travel. Physics runs during airborne travel;
missing destinations do not teleport or stop the pet in midair.

Climbing starts only after walking to the actual edge position, preserves feet
height on attachment and uses ordinary vertical climb motion. Once the hands take the rim,
75 px over the feet, `engine_climb.rs` carries the pet over it in one of five ways (0.44 to
1.20 s, and 3.3 s with chin-ups first). Its place is a function of the time since the grip: beside the window up to the rim
(`Climb`), then inwards on top (`Ledge`). A route ends as soon as the pet stands there. A rim
that starts lower than the raised hands is stepped over without such a finish. Jump preparation holds a fixed pixel pose for 0.22 seconds.
Descent can first stage at a safe ledge and must clear its old platform on the
returning arc. See [upstream comparison](behavior-parity.md).

Manual Climb works even with exploration disabled. Within two physical pixels
of the scaled grip it attaches immediately. Otherwise the pet moves on the
first update, walking up to one second of walking distance (55 px) and running
longer distances at 150 px/s. It keeps its current support until attachment.
An airborne command beyond grip range is ignored through landing. Manual
attachment preserves foot height even below a floating window. The pet climbs
along the extended side until its hands reach the window. A new command,
social scene, tumble, drag, lost support or a changed or missing target cancels travel.
Clearing or aborting exploration while the pet goes over a rim does not change its way.
Climb on the selected window top leaves the pet doing what it was doing.
Desktop icons retain their own jump and short-range grip.

A floating window can require a standing hop before its side enters hand reach.
The hop uses ordinary gravity and only attaches at the real edge height. Direct
jumps and side climbs remain random alternatives, even when a direct jump would
be shorter. Hidden/offscreen tops and covered climbing edges are rejected.
Settled zero-speed spacing holds allow occasional exploration attempts, while
active steering, manual controls and social ownership retain priority.

## Keeping clear of typing

`World::typing` is the area around the text caret, or none. It is a soft constraint.
A pet that covers it takes one committed walk to the nearer clear spot on its support,
climbs down if there is none, or stays. Walks, routes, scenes and games that pets start
themselves do not lead into the area. Dragged, airborne and commanded pets are left
alone, and running games end first. Without an area nothing changes, not even the
sequence of random numbers.

## Room for scenes, and an audience

A scene takes more floor than a body: `activities::reach` has the measured width of every
one, and a test compares it with the pictures. `stage.rs` runs inside the behavior
coordinator after every step:

- A scene of a pet's own starts only where it fits, facing either way, or another scene
  that does; otherwise the pet does something small and tries again later. Friends who
  stand or stroll in the way step off on their own side; nobody else is moved for it.
- Walks, hops, spacing and pair games do not lead onto a running scene. Tag needs the whole
  support and waits until no friend performs on it.
- All of it has to be on the screen: `activities::extent` has the measured size of every scene, also
  above the heads. Too near to a side of the screen the pet turns round, or walks inwards first and
  plays there (`engine_sight.rs`); with too little room above it plays another one. The next monitor
  counts as more room. Games of two do the same, see `social-play.md`. An order is played inwards too, at a run, and here if there is no such place.
- An order always plays. Friends in its way leave what they are doing, also a scene of
  their own. Two scenes that were both ordered both play.
- An idle friend next to a scene may answer it (`State::Watch`): a marshmallow over the
  fire, flags for the barbell, dancing to the music, applause, worry, a sniff at the pie, a
  finger to the lips next to a sleeper. Two at most, one after the other, and not from pets that
  are quiet, busy or were told what to do. `rig/scenes/audience.rs` draws them.

A pet that is alone on its support behaves as before, down to the random numbers. With eight
pets on one floor somebody stood in a friend's scene 31% of its time, now under 3%, while
they step off; two scenes in one place (11%) no longer happen. `cargo test --test
stage_regression -- --ignored --nocapture` prints the numbers.
