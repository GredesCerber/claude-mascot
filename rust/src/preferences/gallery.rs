//! Search and status line of the animation gallery page.
use super::*;

pub(super) fn gallery_search_key(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}
pub(super) fn matching_activities(query: &str) -> Vec<usize> {
    // Titles and groups are fixed in both languages, independent of the UI locale.
    // A scene is also found by the names of those that were merged into it.
    static INDEX: OnceLock<Vec<(usize, String, String)>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        activities::visible()
            .map(|spec| {
                let mut text = format!(
                    "{} {} {} {}",
                    spec.group.label_ru(),
                    spec.title_ru,
                    spec.group.label_en(),
                    spec.title_en
                );
                let mut joined = spec.title_en.to_ascii_lowercase();
                for old in spec.absorbed() {
                    // A line break keeps a term from spanning two names.
                    text += &format!("\n{}\n{}", old.title_ru, old.title_en);
                    joined += &format!("\n{}", old.title_en.to_ascii_lowercase());
                }
                let joined = joined.replace([' ', '-'], "");
                (spec.id.index(), gallery_search_key(&text), joined)
            })
            .collect()
    });
    let key = gallery_search_key(query);
    let terms = key.split_whitespace();
    let find = |allow_joined: bool| {
        index
            .iter()
            .filter(|(_, text, joined)| {
                terms
                    .clone()
                    .all(|term| text.contains(term) || (allow_joined && joined.contains(term)))
            })
            .map(|&(id, ..)| id)
            .collect::<Vec<_>>()
    };
    // Accept "checkmark" and "onscreen" without polluting ordinary substring results.
    let matches = find(false);
    if matches.is_empty() {
        find(true)
    } else {
        matches
    }
}
pub(super) unsafe fn update_activity_status(s: &mut WindowState) {
    let selected = s.gallery.as_ref().and_then(|g| g.selected());
    EnableWindow(
        GetDlgItem(s.hwnd, ID_RUN_ACTIVITY),
        i32::from(selected.is_some()),
    );
    let count = s.gallery.as_ref().map_or(0, |g| g.item_count());
    set_text(
        s.activity_status,
        &if let Some(id) = selected {
            crate::localized_format!(
                "{} of {} · {:.1} s",
                "{} из {} · {:.1} с",
                count,
                activities::visible().count(),
                CATALOG[id].duration
            )
        } else {
            crate::language::text(
                "No matches. Try a different search.",
                "Ничего не найдено. Измените запрос.",
            )
            .into()
        },
    );
}
pub(super) unsafe fn filter_activities(s: &mut WindowState, query: &str) {
    EnableWindow(
        GetDlgItem(s.hwnd, ID_CLEAR_SEARCH),
        i32::from(!query.is_empty()),
    );
    s.activity_items = matching_activities(query);
    if let Some(gallery) = s.gallery.as_mut() {
        gallery.set_items(s.activity_items.clone());
    }
    update_activity_status(s);
}
