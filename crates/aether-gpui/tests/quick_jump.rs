use aether_gpui::state::quick_jump::{QuickJumpSearchText, move_selection, visible_indices};

fn entry(title: &str, detail: &str, source: &str) -> QuickJumpSearchText {
    QuickJumpSearchText::new(title, detail, source)
}

#[test]
fn empty_query_preserves_candidate_order_and_empty_results_are_safe() {
    let entries = vec![
        entry("Projects", "/Users/a/Projects", "最近使用"),
        entry("Projects", "/Users/b/Projects", "收藏"),
    ];

    assert_eq!(visible_indices(&entries, ""), vec![0, 1]);
    assert!(visible_indices(&[], "project").is_empty());
    assert_eq!(move_selection(0, 0, 1), 0);
}

#[test]
fn query_matches_case_folded_title_parent_and_source_without_merging_same_names() {
    let entries = vec![
        entry("Projects", "/Users/a/Projects", "最近使用"),
        entry("Projects", "/Users/b/Projects", "收藏"),
    ];

    assert_eq!(visible_indices(&entries, "USERs/a"), vec![0]);
    assert_eq!(visible_indices(&entries, "收藏"), vec![1]);
    assert_eq!(visible_indices(&entries, "projects"), vec![0, 1]);
}

#[test]
fn selection_wraps_at_both_ends_and_tracks_the_filtered_rows() {
    assert_eq!(move_selection(0, 3, -1), 2);
    assert_eq!(move_selection(2, 3, 1), 0);
    assert_eq!(move_selection(1, 3, 1), 2);
}
