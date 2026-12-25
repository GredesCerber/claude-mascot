//! Only what changes is painted, and nobody can tell by looking.
use claude_mascot::{
    behavior::{BehaviorCoordinator, BehaviorSettings},
    contacts::ContactCoordinator,
    engine::{Pet, Skin, State},
    render::{Canvas, Renderer, Shown},
    social::SocialCoordinator,
    Rect, Vec2, World,
};

const HZ: usize = 240;

/// Four pets on their own for a while, seen `fps` times a second.
fn day(seconds: usize, fps: usize, scale: f64, mut look: impl FnMut(usize, &Pet)) {
    let world = World {
        work_areas: vec![Rect::new(0.0, 0.0, 1440.0, 770.0)],
        cursor: Vec2::new(-5000.0, -5000.0),
        ..World::default()
    };
    let mut pets: Vec<Pet> = (0..4)
        .map(|i| {
            let at = Vec2::new(300.0 + 200.0 * i as f64, 770.0);
            let mut pet = Pet::new(i + 1, Skin::Claude, at);
            pet.display_scale = scale;
            pet
        })
        .collect();
    let mut contacts = ContactCoordinator::new();
    let mut behavior = BehaviorCoordinator::new(BehaviorSettings::default());
    let mut social = SocialCoordinator::new();
    let step = 1.0 / HZ as f64;
    for n in 0..seconds * HZ {
        for pet in &mut pets {
            pet.update(step, &world);
        }
        contacts.update(step, pets.iter_mut(), &world);
        behavior.update(step, pets.iter_mut(), &world);
        social.update(step, pets.iter_mut(), &world);
        if n % (HZ / fps) == 0 {
            for (i, pet) in pets.iter().enumerate() {
                look(i, pet);
            }
        }
    }
}

#[test]
fn painting_only_the_changes_shows_the_same() {
    for (scale, seconds) in [(0.5, 10), (1.0, 10), (1.25, 10), (1.5, 40), (3.0, 6)] {
        let (mut whole, mut parts) = (Renderer::new().unwrap(), Renderer::new().unwrap());
        (whole.in_window, parts.in_window) = (true, true);
        let mut shown: [Shown; 4] = Default::default();
        // What Windows has: it gets the changed parts and nothing else.
        let mut windows: [Vec<u32>; 4] = Default::default();
        let (mut spoken, mut frame) = (0, 0);
        day(seconds, 15, scale, |i, pet| {
            frame += 1;
            // Speech switched off and on again, too.
            let speech = frame % 700 < 500;
            let expected = whole.frame_scaled(pet, speech, scale);
            let changed = parts.repaint(&mut shown[i], pet, speech, scale);
            let window = &mut windows[i];
            window.resize(expected.pixels.len(), 0);
            if let Some(part) = changed {
                for y in part.top..part.bottom {
                    let row = y * expected.width + part.left..y * expected.width + part.right;
                    window[row.clone()].copy_from_slice(&shown[i].pixels()[row]);
                }
            }
            assert!(*window == expected.pixels, "frame {frame} at {scale}");
            spoken += usize::from(pet.bubble_time > 0.0);
        });
        assert!(spoken > 0, "nobody said a word at {scale}");
    }
}

#[test]
fn another_size_or_color_is_painted_anew() {
    let (mut whole, mut parts) = (Renderer::new().unwrap(), Renderer::new().unwrap());
    let mut shown = Shown::default();
    let mut pet = Pet::new(1, Skin::Claude, Vec2::new(300.0, 770.0));
    pet.state = State::Idle;
    for (scale, color) in [
        (1.5, 0xD97757),
        (1.5, 0x63B69A),
        (1.0, 0x63B69A),
        (0.5, 0x63B69A),
        (1.5, 0xD97757),
    ] {
        pet.body_color = color;
        assert!(parts.repaint(&mut shown, &pet, true, scale).is_some());
        assert!(shown.pixels() == whole.frame_scaled(&pet, true, scale).pixels);
        assert_eq!(parts.repaint(&mut shown, &pet, true, scale), None);
    }
}

#[test]
fn a_pet_at_rest_is_not_painted_at_every_frame() {
    let mut renderer = Renderer::new().unwrap();
    renderer.in_window = true;
    let mut shown: [Shown; 4] = Default::default();
    let (mut frames, mut painted) = (0, 0);
    day(60, 120, 1.5, |i, pet| {
        let changed = renderer.repaint(&mut shown[i], pet, false, 1.5);
        if pet.state == State::Idle && pet.social.is_none() {
            frames += 1;
            painted += usize::from(changed.is_some());
        }
    });
    let share = painted as f64 / frames as f64;
    println!("{frames} frames at rest, {:.1}% painted", share * 100.0);
    assert!(frames > 2000);
    assert!(share < 0.2, "{:.1}% painted", share * 100.0);
}

#[test]
fn enlarging_takes_the_nearest_pixel() {
    let (width, height) = (28, 24);
    let mut small = Canvas::new(width, height);
    for (i, pixel) in small.pixels.iter_mut().enumerate() {
        *pixel = i as u32;
    }
    for scale in [0.5, 0.75, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.6, 3.0] {
        let large = small.scaled(scale);
        assert_eq!(large.width, (width as f64 * scale).round() as usize);
        for (i, &pixel) in large.pixels.iter().enumerate() {
            let from = |v: usize, end: usize| ((v as f64 / scale) as usize).min(end - 1);
            let (x, y) = (i % large.width, i / large.width);
            let expected = from(y, height) * width + from(x, width);
            assert_eq!(pixel as usize, expected, "{x},{y} at {scale}");
        }
    }
}

/// A pet that has the size of an icon for a while: the window and the place of
/// the feet stay, and the next picture of the ordinary size is a whole one.
#[test]
fn a_pet_of_another_size_keeps_its_feet_and_leaves_nothing_behind() {
    use claude_mascot::render::{FEET_X, FEET_Y, WIDTH};
    let mut renderer = Renderer::new().unwrap();
    let mut pet = Pet::new(1, Skin::Claude, Vec2::default());
    pet.state = State::Idle;
    for scale in [1.0, 1.5, 2.0] {
        let mut picture = Shown::default();
        renderer.repaint_fit(&mut picture, &pet, false, scale, 1.0);
        let usual = picture.pixels().to_vec();
        let wide = (WIDTH as f64 * scale).round() as usize;
        let bounds = |pixels: &[u32]| {
            let (mut left, mut right, mut low) = (wide, 0, 0);
            for (i, _) in pixels.iter().enumerate().filter(|(_, &v)| v != 0) {
                left = left.min(i % wide);
                right = right.max(i % wide);
                low = low.max(i / wide);
            }
            (left as f64, right as f64, low as f64)
        };
        let own = bounds(&usual);
        for fit in [0.4, 0.75, 1.3, 1.6] {
            renderer.repaint_fit(&mut picture, &pet, false, scale, fit);
            assert_eq!(picture.pixels().len(), usual.len());
            // Nothing has changed: nothing to do.
            let again = renderer.repaint_fit(&mut picture, &pet, false, scale, fit);
            assert!(again.is_none(), "{scale} {fit}");
            let now = bounds(picture.pixels());
            let width = (now.1 - now.0) / (own.1 - own.0);
            assert!((width - fit).abs() < 0.08, "{scale} {fit}: {width}");
            assert!((now.2 - FEET_Y * scale).abs() <= 2.5 * scale * fit.max(1.0));
            let middle = (now.0 + now.1) / 2.0 - FEET_X * scale;
            assert!(middle.abs() <= 3.0 * scale, "{scale} {fit}: {middle}");
        }
        let changed = renderer.repaint_fit(&mut picture, &pet, false, scale, 1.0);
        assert!(changed.is_some());
        assert!(picture.pixels() == usual, "{scale}: something is left");
    }
}
