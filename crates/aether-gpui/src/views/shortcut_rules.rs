//! Small rules shared by the real keyboard handlers; kept GPUI-independent so
//! focus, boundary and close-gate regressions can run without a native window.

pub fn file_commands_allowed(
    files_page: bool,
    dialog_open: bool,
    pane_focused: bool,
    workspace_focused: bool,
) -> bool {
    files_page && !dialog_open && (pane_focused || workspace_focused)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseRequest {
    DismissDialog,
    ConfirmQuit,
    CloseTab,
}

pub fn close_request(dialog_open: bool, must_wait: bool, tab_count: usize) -> CloseRequest {
    if dialog_open {
        CloseRequest::DismissDialog
    } else if tab_count == 1 && must_wait {
        CloseRequest::ConfirmQuit
    } else {
        CloseRequest::CloseTab
    }
}

pub fn navigation_index(
    current: Option<usize>,
    count: usize,
    columns: usize,
    key: &str,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    if key == "end" {
        return Some(count - 1);
    }
    if key == "home" || current.is_none() {
        return Some(0);
    }
    let current = current.unwrap().min(count - 1);
    Some(match key {
        "up" => current.saturating_sub(columns.max(1)),
        "down" => current.saturating_add(columns.max(1)).min(count - 1),
        "left" => current.saturating_sub(1),
        "right" => current.saturating_add(1).min(count - 1),
        _ => current,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    mod selection {
        include!("../state/selection.rs");
    }

    #[test]
    fn text_input_and_other_pages_do_not_receive_file_commands() {
        assert!(!file_commands_allowed(true, false, false, false));
        assert!(!file_commands_allowed(false, false, true, false));
        assert!(!file_commands_allowed(true, true, true, false));
        assert!(file_commands_allowed(true, false, true, false));
        assert!(file_commands_allowed(true, false, false, true));
    }

    #[test]
    fn last_tab_close_respects_active_task_or_unsaved_setting_gate() {
        assert_eq!(close_request(false, true, 1), CloseRequest::ConfirmQuit);
        assert_eq!(close_request(false, false, 1), CloseRequest::CloseTab);
        assert_eq!(close_request(false, true, 2), CloseRequest::CloseTab);
        assert_eq!(close_request(true, true, 1), CloseRequest::DismissDialog);
    }

    #[test]
    fn first_arrow_starts_at_first_entry_instead_of_skipping_it() {
        for key in ["up", "down", "left", "right", "home"] {
            assert_eq!(navigation_index(None, 20, 4, key), Some(0), "{key}");
        }
        assert_eq!(navigation_index(None, 20, 4, "end"), Some(19));
    }

    #[test]
    fn grid_columns_and_bounds_are_preserved() {
        assert_eq!(navigation_index(Some(2), 20, 4, "down"), Some(6));
        assert_eq!(navigation_index(Some(6), 20, 4, "up"), Some(2));
        assert_eq!(navigation_index(Some(19), 20, 4, "right"), Some(19));
        assert_eq!(navigation_index(Some(2), 20, 4, "home"), Some(0));
        assert_eq!(navigation_index(Some(2), 20, 4, "end"), Some(19));
        assert_eq!(navigation_index(None, 0, 4, "down"), None);
    }
    #[test]
    fn shift_arrow_extends_and_contracts_from_the_original_anchor() {
        let order = ["a", "b", "c", "d"];
        let mut selection = selection::Selection::default();
        selection.click("b", &order, false, false);
        let next = navigation_index(Some(1), order.len(), 1, "down").unwrap();
        selection.click(order[next], &order, false, true);
        assert_eq!(
            *selection.selected,
            std::collections::HashSet::from(["b", "c"])
        );
        let next = navigation_index(Some(next), order.len(), 1, "down").unwrap();
        selection.click(order[next], &order, false, true);
        assert_eq!(
            *selection.selected,
            std::collections::HashSet::from(["b", "c", "d"])
        );
        let next = navigation_index(Some(next), order.len(), 1, "up").unwrap();
        selection.click(order[next], &order, false, true);
        assert_eq!(
            *selection.selected,
            std::collections::HashSet::from(["b", "c"])
        );
        assert_eq!(selection.anchor, Some("b"));
        selection.all(&order);
        assert_eq!(selection.selected.len(), 4);
        selection.clear();
        assert_eq!(navigation_index(None, order.len(), 1, "down"), Some(0));
    }
}
