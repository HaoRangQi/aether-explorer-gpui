//! Ephemeral matching and keyboard selection for known-location navigation.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickJumpSearchText {
    pub title: String,
    pub detail: String,
    pub source: String,
    folded_search_text: String,
}

impl QuickJumpSearchText {
    pub fn new(
        title: impl Into<String>,
        detail: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        let title = title.into();
        let detail = detail.into();
        let source = source.into();
        let folded_search_text = format!("{title}\n{detail}\n{source}").to_lowercase();
        Self {
            title,
            detail,
            source,
            folded_search_text,
        }
    }
}

pub fn visible_indices(entries: &[QuickJumpSearchText], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            (query.is_empty() || entry.folded_search_text.contains(&query)).then_some(index)
        })
        .collect()
}

pub fn move_selection(current: usize, count: usize, direction: isize) -> usize {
    if count == 0 {
        return 0;
    }
    (current as isize + direction).rem_euclid(count as isize) as usize
}
