use claude_mascot::{
    activities::CATALOG,
    engine::{Pet, Skin, State},
    render::Renderer,
    Vec2,
};

// Native grid coordinates of the readable passes. Inside each pass compare
// in reading order, everywhere else reflect around the feet.
fn lettering(id: usize, n: usize) -> Option<(usize, usize, usize, &'static str)> {
    match (id, n) {
        (3, 6..=16) => Some((
            [30, 30, 35, 35, 40, 40, 40, 40, 50, 50, 50][n - 6],
            [131, 131, 121, 121, 116, 116, 116, 116, 126, 126, 136][n - 6],
            55,
            "API",
        )),
        (42, 19..=33) => Some((
            45,
            match n {
                19..=21 => 91,
                22..=26 => 101,
                27..=30 => 106,
                31..=32 => 111,
                _ => 116,
            },
            195,
            "IT DEPENDS",
        )),
        (72, 15..=30) => Some((
            75,
            match n {
                15 => 106,
                16..=28 => 96,
                29 => 101,
                _ => 116,
            },
            135,
            "WELCOME",
        )),
        _ => None,
    }
}

fn glyph(text: &str, x: usize, y: usize) -> bool {
    let rows = match text.as_bytes()[x / 20] as char {
        'A' => [2, 5, 7, 5, 5],
        'P' => [6, 5, 6, 4, 4],
        'I' => [7, 2, 2, 2, 7],
        'T' => [7, 2, 2, 2, 2],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'N' => [5, 7, 7, 7, 5],
        'S' => [3, 4, 2, 1, 6],
        'W' => [5, 5, 7, 7, 5],
        'L' => [4, 4, 4, 4, 7],
        'C' => [3, 4, 4, 4, 3],
        'O' => [2, 5, 5, 5, 2],
        'M' => [5, 7, 7, 5, 5],
        _ => [0; 5],
    };
    x % 20 < 15 && rows[y / 5] & (4 >> ((x % 20) / 5)) != 0
}

#[test]
fn every_catalog_tick_mirrors_with_readable_letters() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    for spec in &CATALOG {
        let id = spec.id.index();
        p.activity = Some(spec.id);
        for n in 0..=(spec.duration * 12.).ceil() as usize {
            p.time = n as f64 / 12.;
            p.state_time = p.time;
            p.facing = 1.;
            let right = r.frame(&p, false).pixels.clone();
            p.facing = -1.;
            let l = r.frame(&p, false);
            let text = lettering(id, n);
            let mut ink = 0;
            for (i, &v) in right.iter().enumerate() {
                let x = i % l.width;
                let y = i / l.width;
                let other = l.pixels[y * l.width + l.width - 1 - x];
                if let Some((x0, y0, w, word)) = text {
                    if (x0..x0 + w).contains(&x) && (y0..y0 + 25).contains(&y) {
                        assert_eq!(
                            v,
                            l.pixels[y * l.width + l.width - x0 - w + x - x0],
                            "reading order {id}/{n}"
                        );
                        // Top left of the A is blank. The other words start in ink.
                        let first = right[y0 * l.width + x0];
                        assert_eq!(
                            v == first,
                            glyph(word, x - x0, y - y0) == glyph(word, 0, 0),
                            "glyph {id}/{n}"
                        );
                        if other != v {
                            assert_ne!(
                                glyph(word, x - x0, y - y0),
                                glyph(word, w - 1 - (x - x0), y - y0),
                                "non-letter {id}/{n}"
                            );
                            ink += 1;
                        }
                        continue;
                    }
                }
                assert_eq!(v, other, "scene {id}/{n} at {x},{y}");
            }
            if text.is_some() {
                assert_eq!(
                    ink,
                    match id {
                        3 => 750,
                        42 => 2200,
                        _ => 1200,
                    },
                    "glyphs {id}/{n}"
                );
            }
        }
    }
}

#[test]
fn endpoints_match_neutral_rig() {
    let mut r = Renderer::new().unwrap();
    let mut p = Pet::new(1, Skin::Claude, Vec2::default());
    p.state = State::Activity;
    for spec in &CATALOG {
        for n in [0., (spec.duration * 12.).ceil()] {
            for facing in [-1., 1.] {
                p.facing = facing;
                p.time = n / 12.;
                p.state_time = p.time;
                p.activity = Some(spec.id);
                let frame = r.frame(&p, false).pixels.clone();
                // A different track at its resting key. Only the pose clock resets,
                // preserving global blink time, skin and satisfaction.
                p.activity = Some(CATALOG[if spec.id.index() == 0 { 5 } else { 0 }].id);
                p.state_time = 0.;
                assert!(
                    frame == r.frame(&p, false).pixels,
                    "{} tick {n} facing {facing}",
                    spec.slug
                );
            }
        }
    }
}

// States without preview effects must mirror exactly. States with effects
// that are not mirrored on purpose (stride edges, the readable sleep "z",
// floating hearts, velocity trails, the upper highlight) must still mirror
// every eye-coloured pixel (eyes and brows). Checking colours instead of a
// fingerprint of the differences keeps the test independent of
// floating-point differences between platforms.
fn check_base(r: &mut Renderer, p: &mut Pet) {
    const EYES: u32 = 0xFF1B_1B1B;
    p.facing = 1.;
    let right = r.frame(p, false);
    let w = right.width;
    let right = right.pixels.clone();
    p.facing = -1.;
    let l = r.frame(p, false);
    let effects = matches!(
        p.state,
        State::Walk | State::Approach | State::Sleep | State::Happy | State::Thrown | State::Hold
    );
    assert!(right.contains(&EYES), "{:?}: no eyes drawn", p.state);
    for (i, &v) in right.iter().enumerate() {
        let other = l.pixels[i / w * w + w - 1 - i % w];
        if v == other || (effects && v != EYES && other != EYES) {
            continue;
        }
        panic!(
            "{:?} at {}: mirror differs at {},{}",
            p.state,
            p.time,
            i % w,
            i / w
        );
    }
}

#[test]
fn preview_states_mirror_without_speech_bubbles() {
    let mut r = Renderer::new().unwrap();
    let states = [
        State::Idle,
        State::Walk,
        State::Run,
        State::Approach,
        State::Crouch,
        State::Chase,
        State::Sit,
        State::Sleep,
        State::Happy,
        State::Jump,
        State::Thrown,
        State::Hold,
        State::Dance,
        State::Wave,
        State::Climb,
        State::Laptop,
        State::Stretch,
        State::LookAround,
    ];

    for state in states {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.state = state;
        if state == State::Thrown {
            p.vel = Vec2::new(650., -180.);
        }
        if state == State::Happy {
            p.hearts = 1.;
        }
        let phases: &[f64] = match state {
            State::Laptop => &[0., 0.5, 1.5, 3., 9.5],
            State::Stretch => &[0.5, 0.2, 1.2, 2.3],
            State::LookAround => &[0.5, 0.2, 0.8, 1.8],
            _ => &[0.5],
        };
        for &t in phases {
            p.time = t;
            p.state_time = t;
            check_base(&mut r, &mut p);
        }
    }
    // Landing squash scales the face; it must still mirror exactly.
    for squash in [0.5, 1.0] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.squash = squash;
        check_base(&mut r, &mut p);
    }
    for satisfaction in [10., 50., 95.] {
        let mut p = Pet::new(1, Skin::Claude, Vec2::default());
        p.satisfaction = satisfaction;
        check_base(&mut r, &mut p);
    }
}
