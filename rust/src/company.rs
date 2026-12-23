//! Placement of a company in a work area. Positions are body feet anchors.
use crate::{Rect, Vec2};
/// Allocate a display name independently of stable simulation IDs.
pub fn available_name<'a>(pets: impl IntoIterator<Item = (u64, Option<&'a str>)>) -> String {
    let used: std::collections::BTreeSet<String> = pets
        .into_iter()
        .map(|(id, name)| {
            name.map(str::to_owned)
                .unwrap_or_else(|| crate::localized_format!("Claude #{id}", "Клод №{id}"))
        })
        .collect();
    // Saved names are literal, even after a language switch. Reserve each
    // default number in both languages without rewriting anyone's name.
    (1..=used.len() + 1)
        .find_map(|number| {
            let en = format!("Claude #{number}");
            let ru = format!("Клод №{number}");
            if used.contains(&en) || used.contains(&ru) {
                return None;
            }
            Some(if crate::language::russian() { ru } else { en })
        })
        .unwrap()
}
/// Initial feet anchor when adding one pet next to the cursor.
pub fn spawn_position(area: Rect, cursor_x: f64, scale: f64) -> Vec2 {
    let inset = 60.0_f64.max(40.0 * scale);
    let x = if area.w <= 2.0 * inset {
        area.x + area.w * 0.5
    } else {
        (cursor_x + 50.0).clamp(area.x + inset, area.right() - inset)
    };
    Vec2::new(x, area.y + row_height(scale).min(area.h))
}

fn row_height(scale: f64) -> f64 {
    (60.0 * scale).max(55.0 * scale + 8.0)
}
/// Can the user see and reach a pet that stands here? The middle of its body decides.
pub fn within_reach(areas: &[Rect], feet: Vec2, scale: f64) -> bool {
    let middle = Vec2::new(feet.x, feet.y - 20.0 * scale);
    areas.iter().any(|area| area.contains(middle))
}
pub const MOST_PETS: usize = 8;
/// Arrange up to eight pets without body contacts when the work area permits.
pub fn positions(area: Rect, scale: f64, count: usize) -> Vec<Vec2> {
    let count = count.min(MOST_PETS);
    if count == 0 || !area.is_valid() || !scale.is_finite() || scale <= 0.0 {
        return Vec::new();
    }
    let width = 80.0 * scale;
    let height = row_height(scale);
    let columns = ((area.w / width).floor() as usize).clamp(1, count);
    let rows = count.div_ceil(columns);
    let x_step = width.min(area.w / columns as f64);
    let y_step = height.min(area.h / rows as f64);
    (0..count)
        .map(|index| {
            let row = index / columns;
            let in_row = (count - row * columns).min(columns);
            let x = area.x
                + area.w / 2.0
                + ((index % columns) as f64 - (in_row - 1) as f64 / 2.0) * x_step;
            let y = area.y + y_step * (row + 1) as f64;
            Vec2::new(x, y)
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pet_is_within_reach_while_its_middle_is_on_some_monitor() {
        let areas = [
            Rect::new(0., 0., 1920., 1040.),
            Rect::new(1920., -200., 1280., 984.),
        ];
        for (x, y, scale, reach) in [
            (500., 1040., 1., true),  // on the taskbar
            (500., 1200., 1., false), // below the screen
            (500., 0., 1., false),    // on the edge of a maximized window
            (500., 25., 1., true),
            (500., 25., 2., false),
            (-5., 500., 1., false),
            (2000., -100., 1., true),
            (2000., 900., 1., false),
        ] {
            assert_eq!(
                within_reach(&areas, Vec2::new(x, y), scale),
                reach,
                "{x} {y} {scale}"
            );
        }
        assert!(!within_reach(&[], Vec2::default(), 1.));
    }
    #[test]
    fn names_fill_gaps_without_reusing_identity_or_overwriting_custom_names() {
        assert_eq!(available_name([(28, None), (30, None)]), "Claude #1");
        assert_eq!(
            available_name([(91, Some("Claude #1")), (3, None)]),
            "Claude #2"
        );
        assert_eq!(
            available_name([(91, Some("Мятный")), (2, None)]),
            "Claude #1"
        );
        assert_eq!(
            available_name([(100, Some("Claude #1")), (101, Some("Claude #2"))]),
            "Claude #3"
        );
    }
    #[test]
    fn switching_languages_preserves_number_slots_but_not_custom_name_suffixes() {
        use crate::language::{set, Language};

        set(Language::Russian);
        assert_eq!(
            available_name([(1, None), (15, Some("Claude #2"))]),
            "Клод №3"
        );
        set(Language::English);
        assert_eq!(
            available_name([(1, None), (21, Some("Клод №2"))]),
            "Claude #3"
        );
        assert_eq!(
            available_name([(1, None), (21, Some("Клод №2 мой")), (7, Some("Клод №3"))]),
            "Claude #2"
        );
    }
    #[test]
    fn all_supported_scales_and_counts_fit_without_contacts() {
        for area in [
            Rect::new(0.0, 0.0, 1920.0, 1080.0),
            Rect::new(-1300.0, -200.0, 130.0, 1000.0),
        ] {
            for scale in [0.75, 1.0, 1.5] {
                for count in 1..=8 {
                    let positions = positions(area, scale, count);
                    assert_eq!(positions.len(), count);
                    for (i, p) in positions.iter().enumerate() {
                        assert!(p.x - 38.0 * scale >= area.x && p.x + 38.0 * scale <= area.right());
                        assert!(p.y - (55.0 * scale + 8.0) >= area.y && p.y <= area.bottom());
                        for q in &positions[..i] {
                            assert!(
                                (p.x - q.x).abs() >= 76.0 * scale
                                    || (p.y - q.y).abs() >= 55.0 * scale
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn adding_a_pet_centers_it_in_a_tiny_work_area() {
        let area = Rect::new(-120.0, -200.0, 30.0, 20.0);
        assert_eq!(spawn_position(area, -100.0, 1.0), Vec2::new(-105.0, -180.0));
    }
    #[test]
    fn adding_a_pet_keeps_the_scaled_body_visible_near_monitor_edges() {
        let area = Rect::new(-1920.0, -200.0, 1920.0, 1080.0);
        for scale in [3.0, 2.0, 1.5, 1.0, 0.75] {
            for cursor_x in [area.x, area.right() - 1.0, area.right() + 50.0] {
                let p = spawn_position(area, cursor_x, scale);
                assert!(p.x - 38.0 * scale >= area.x && p.x + 38.0 * scale <= area.right());
                assert!(p.y - (55.0 * scale + 8.0) >= area.y && p.y <= area.bottom());
            }
        }
        assert_eq!(spawn_position(area, -900.0, 1.0).x, -850.0);
    }
    #[test]
    fn tiny_work_area_is_bounded_and_never_panics() {
        let area = Rect::new(-50.0, -50.0, 20.0, 20.0);
        for p in positions(area, 1.5, 8) {
            assert!(
                area.contains(p) || (p.y == area.bottom() && p.x >= area.x && p.x <= area.right())
            );
        }
        assert!(positions(area, f64::NAN, 2).is_empty());
    }
}
