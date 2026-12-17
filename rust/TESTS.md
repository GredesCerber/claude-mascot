# Motion verification matrix

Run `cargo test --locked --all-targets` on Windows; narrower asset smoke: `cargo test --locked --test motion_matrix`.

| ID | Surface and observable checks | Executable evidence |
| --- | --- | --- |
| MOT-01 | Idle, Walk, Approach, Run, Chase: grounding, distance-driven cadence, both paw pairs grounded on walk contact and one on passing at 75/100/300% in either direction; world-space support during Walk, Approach, Run and grounded Chase stance, contact continuity on exit to Idle for Walk/Approach and on grounded Chase stops/reversals, profile distinction, arrival, obstruction and drag | `motion_matrix`, `autonomous_liveliness`, `responsive_regression`, `social_approach_regression` |
| MOT-02 | Sit, Sleep, Happy, Dizzy: visible rest/recovery; automatic settle and wake, manual persistence, interruption | `motion_matrix`, `autonomous_liveliness`, `engine_regression`, `impact_regression`, `responsive_regression` |
| MOT-03 | Crouch, Jump, Fall, Land, Thrown: launch, apex, brace, impact, weighted contact after mild and full drops, recovery, support changes and ceiling | `motion_matrix`, `engine_regression`, `impact_regression`, `ceiling_regression`, `taskbar_regression`, `leapfrog_scale_regression` |
| MOT-04 | Climb, Ledge, Hold, Peek: scaled first grip on both sides, paced load/pull, eased weight transfer, bounded hotspot reach, cursor offset settlement, reassociation and lost support, distinct body-grab pose with fixed hit point, unchanged throw/cancel | `motion_matrix`, `engine_regression`, `exploration_regression`, `native_desktop_regression` |
| MOT-05 | Dance, Wave, Laptop, Stretch, LookAround: pose, duration, replay, cancel and neutral exit; natural wake stretches from sleep height; manual stretch settles before Idle | `motion_matrix`, renderer tests, `engine_regression` |
| MOT-06 | Activity: 78 scenes, entry/mid/last held poses across four Claude motion profiles, two facings and three scales; distinct pose and background/foreground cleanup; queued start, expiry and interruption | `motion_matrix`, `activities` unit tests, `social_regression` |
| MOT-07 | Gallery: selected identity and palette, common scene duration and renderer, reset/replay and a gallery-only neutral pause | `animation_gallery` unit tests; live playback intentionally differs in scale, gaze, speech and collisions |
| MOT-08 | Social: Greeting, HighFive, DanceTogether, ShareLaptop, Comfort; invitations, pair clock/role, support loss and interruption | `social_regression`, `social_approach_regression`, renderer tests |
| MOT-08-HF | HighFive: initiator goes first, both raised palms meet without passing through, then separate; actual renderer pixels, both roles and 75/100/300% | `cargo test --locked --lib high_five_reply` |
| MOT-08-LAPTOP | ShareLaptop: one centred prop; seat/reach/withdraw follow lid phase instead of snapping on/off. CPU renderer pixels in either direction at 75/100/300%; coordinator/wire state unchanged. | `cargo test --locked --lib shared_laptop` |
| MOT-09 | Social: Tag, Tower, Leapfrog, RoughPlay; dynamic formation, collision/gravity, timeouts, strikes and cleanup | `social_play_regression`, `group_tower_regression`, `leapfrog_scale_regression`, `impact_regression`, `five_pet_integration` |
| MOT-10 | Native and settings: mapped window lifecycle, support identity, locale and UI controls, DPI geometry without physical-device claims | `native_desktop_regression`, `native_lifecycle`, settings/preferences/locale tests |

MOT-01 through MOT-06 use synthetic sprite visibility probes (at least 32 nontransparent pixels). Visibility is not a proof of absence of cropping, visual quality, or every possible transition. Separate renderer tests cover specific silhouettes, phase changes and prop geometry. These tests do not verify physical mixed-DPI monitors, real external event streams, all display/graphics-driver combinations, or the installed application.
