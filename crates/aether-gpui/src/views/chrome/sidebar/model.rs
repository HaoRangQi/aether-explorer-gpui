//! Presentation rules only. Tag assignments remain in the canonical SQLite Store.
pub use crate::state::tags::{TAG_COLORS, TagColor};
pub const ROW_HEIGHT: f32 = 36.;
pub const ITEM_GAP: f32 = 4.;
pub const HEADER_HEIGHT: f32 = 28.;
pub const SECTION_GAP: f32 = 8.;

#[derive(Clone, Copy)]
pub struct SectionLayout {
    pub expanded: bool,
    pub rows: usize,
}

pub fn custom_tags(stored: &[String]) -> Vec<String> {
    let mut tags = stored
        .iter()
        .filter(|tag| !TAG_COLORS.iter().any(|color| color.id == tag.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    tags.sort_unstable();
    tags.dedup();
    tags
}

pub fn selection_top(sections: &[SectionLayout], section: usize, row: usize) -> Option<f32> {
    let selected = sections.get(section)?;
    if !selected.expanded || row >= selected.rows {
        return None;
    }
    let preceding = sections[..section]
        .iter()
        .map(|group| {
            HEADER_HEIGHT
                + if group.expanded {
                    group.rows as f32 * (ROW_HEIGHT + ITEM_GAP)
                } else {
                    0.
                }
                + SECTION_GAP
        })
        .sum::<f32>();
    Some(preceding + HEADER_HEIGHT + ITEM_GAP + row as f32 * (ROW_HEIGHT + ITEM_GAP))
}

pub fn all_have_tag(assignments: &[&[String]], tag: &str) -> bool {
    !assignments.is_empty()
        && assignments
            .iter()
            .all(|tags| tags.iter().any(|value| value == tag))
}

pub fn toggled_tag_values(assignments: &[Vec<String>], tag: &str) -> Vec<Vec<String>> {
    let remove = all_have_tag(
        &assignments.iter().map(Vec::as_slice).collect::<Vec<_>>(),
        tag,
    );
    assignments
        .iter()
        .map(|tags| {
            let mut updated = tags
                .iter()
                .filter(|value| value.as_str() != tag)
                .cloned()
                .collect::<Vec<_>>();
            if !remove {
                updated.push(tag.to_owned());
            }
            updated.sort_unstable();
            updated.dedup();
            updated
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_tag_ids_and_colors_are_not_renamed() {
        assert_eq!(
            TAG_COLORS.map(|tag| (tag.id, tag.rgb)),
            [
                ("tag-red", 0xff5f56),
                ("tag-orange", 0xffbd2e),
                ("tag-yellow", 0xfcd430),
                ("tag-green", 0x27c93f),
                ("tag-blue", 0x007aff),
                ("tag-purple", 0xbf5af2),
                ("tag-gray", 0x8e8e93),
            ]
        );
    }
    #[test]
    fn custom_tag_list_excludes_only_canonical_colors_and_deduplicates() {
        let stored = ["tag-red", "旅行", "Project A", "旅行", "red", "tag-blue"].map(str::to_owned);
        assert_eq!(custom_tags(&stored), ["Project A", "red", "旅行"]);
    }
    #[test]
    fn selection_position_matches_dense_rows_and_section_spacing() {
        let sections = [
            SectionLayout {
                expanded: true,
                rows: 8,
            },
            SectionLayout {
                expanded: true,
                rows: 2,
            },
        ];
        assert_eq!(selection_top(&sections, 0, 2), Some(112.));
        assert_eq!(selection_top(&sections, 0, 4), Some(192.));
        assert_eq!(selection_top(&sections, 1, 1), Some(428.));
    }
    #[test]
    fn collapsed_or_missing_rows_have_no_selection_pill() {
        let sections = [
            SectionLayout {
                expanded: false,
                rows: 8,
            },
            SectionLayout {
                expanded: true,
                rows: 2,
            },
        ];
        assert_eq!(selection_top(&sections, 0, 2), None);
        assert_eq!(selection_top(&sections, 1, 0), Some(68.));
        assert_eq!(selection_top(&sections, 1, 2), None);
        assert_eq!(selection_top(&sections, 2, 0), None);
    }
    #[test]
    fn checked_requires_nonempty_selection_and_every_item_tagged() {
        let tagged = vec!["tag-red".to_owned()];
        let empty = Vec::new();
        assert!(!all_have_tag(&[], "tag-red"));
        assert!(!all_have_tag(&[&tagged, &empty], "tag-red"));
        assert!(all_have_tag(&[&tagged, &tagged], "tag-red"));
    }
    #[test]
    fn mixed_selection_adds_color_without_losing_custom_tags() {
        let assignments = vec![
            vec!["tag-red".into(), "Project A".into()],
            vec!["旅行".into()],
        ];
        assert_eq!(
            toggled_tag_values(&assignments, "tag-red"),
            vec![
                vec!["Project A".to_owned(), "tag-red".to_owned()],
                vec!["tag-red".to_owned(), "旅行".to_owned()],
            ]
        );
    }
    #[test]
    fn fully_tagged_selection_removes_only_requested_color() {
        let assignments = vec![
            vec!["tag-red".into(), "Project A".into()],
            vec!["tag-blue".into(), "tag-red".into()],
        ];
        assert_eq!(
            toggled_tag_values(&assignments, "tag-red"),
            vec![vec!["Project A".to_owned()], vec!["tag-blue".to_owned()],]
        );
    }
}
