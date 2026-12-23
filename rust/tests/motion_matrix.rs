use claude_mascot::{
    activities::{visible, Answer, CATALOG},
    engine::{Pet, Skin, State},
    render::Renderer,
    Vec2,
};

fn has_visible_sprite(renderer: &mut Renderer, pet: &Pet, scale: f64) -> bool {
    let frame = renderer.frame_scaled(pet, false, scale);
    frame
        .pixels
        .iter()
        .filter(|pixel| **pixel >> 24 != 0)
        .take(32)
        .count()
        == 32
}

#[test]
fn every_state_renders_at_min_default_and_max_scale() {
    // No wildcard: an engine state added later must be classified for this matrix.
    fn group(state: State) -> &'static str {
        match state {
            State::Idle | State::Sit | State::Sleep | State::Happy | State::Dizzy => "rest",
            State::Walk | State::Approach | State::Run | State::Chase => "locomotion",
            State::Crouch | State::Fall | State::Jump | State::Thrown | State::Land => "air",
            State::Climb | State::Ledge | State::Hold | State::Peek => "contact",
            State::Dance | State::Wave | State::Laptop | State::Stretch | State::LookAround => {
                "gesture"
            }
            State::Social | State::Activity | State::Watch => "scene",
        }
    }

    let states = [
        State::Idle,
        State::Walk,
        State::Approach,
        State::Crouch,
        State::Run,
        State::Sit,
        State::Sleep,
        State::Happy,
        State::Fall,
        State::Jump,
        State::Thrown,
        State::Land,
        State::Climb,
        State::Ledge,
        State::Chase,
        State::Hold,
        State::Peek,
        State::Dance,
        State::Wave,
        State::Laptop,
        State::Stretch,
        State::LookAround,
        State::Social,
        State::Activity,
        State::Watch,
        State::Dizzy,
    ];
    let mut render = Renderer::new().unwrap();
    for state in states {
        for id in 1..=4 {
            let mut pet = Pet::new(id, Skin::Claude, Vec2::default());
            pet.state = state;
            pet.activity = (state == State::Activity).then_some(CATALOG[0].id);
            pet.watch = (state == State::Watch).then_some((9, Answer::Cheer));
            for scale in [0.75, 1.0, 3.0] {
                pet.display_scale = scale;
                for (time, velocity) in [(0.0, -360.0), (0.25, 0.0), (0.75, 360.0)] {
                    pet.time = time;
                    pet.state_time = time;
                    pet.vel.y = velocity;
                    assert!(
                        has_visible_sprite(&mut render, &pet, scale),
                        "invisible {} {state:?}, pet {id}, scale {scale}, time {time}",
                        group(state)
                    );
                }
            }
        }
    }
}

#[test]
fn every_catalog_scene_renders_its_first_middle_and_last_pose() {
    let mut render = Renderer::new().unwrap();
    for spec in visible() {
        for id in 1..=4 {
            let mut pet = Pet::new(id, Skin::Claude, Vec2::default());
            pet.state = State::Activity;
            pet.activity = Some(spec.id);
            for scale in [0.75, 1.0, 3.0] {
                pet.display_scale = scale;
                for facing in [-1.0, 1.0] {
                    pet.facing = facing;
                    for time in [
                        0.0,
                        spec.id.duration() / 2.0,
                        spec.id.duration() - 1.0 / 12.0,
                    ] {
                        pet.time = time;
                        pet.state_time = time;
                        assert!(
                            has_visible_sprite(&mut render, &pet, scale),
                            "invisible scene {:?}, pet {id}, scale {scale}, facing {facing}, time {time}",
                            spec.id
                        );
                    }
                }
            }
        }
    }
}
