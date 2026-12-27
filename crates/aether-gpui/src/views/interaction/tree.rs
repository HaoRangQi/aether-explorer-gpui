use super::*;
use crate::state::{
    filename_match,
    list_tree::{Line, Notice},
    projection::Row,
};

impl Explorer {
    pub(super) fn handle_tree_key(
        &mut self,
        key: &str,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let index = self.tab().active_pane();
        if !self.tab().tree_enabled(index) {
            return false;
        }
        let pane = self.tab().pane();
        if pane.tree.roots.is_empty()
            && pane.tree.focus.is_none()
            && !matches!(key, "left" | "right")
        {
            return false;
        }
        let current = pane
            .tree
            .focus
            .as_ref()
            .or(pane.selection.focused.as_ref())
            .and_then(|k| pane.list_position(k));
        let len = pane.list_len();
        let navigable = |i: &usize| {
            pane.list_entry(*i).is_some()
                && (!shift || matches!(pane.line(*i), Some(Line::Root(_))))
        };
        let target = match key {
            "up" => (0..current.unwrap_or(1)).rev().find(navigable),
            "down" => (current.map_or(0, |i| i + 1)..len).find(navigable),
            "home" => (0..len).find(navigable),
            "end" => (0..len).rev().find(navigable),
            "left" | "right" => {
                let Some(row) = current else {
                    return false;
                };
                let Some(entry) = pane.list_entry(row).cloned() else {
                    return true;
                };
                let branch = pane.tree.roots.branch(&entry.path);
                if key == "left" && branch.is_none() {
                    if let Some(parent) =
                        entry.path.parent().and_then(|p| pane.tree.roots.branch(p))
                    {
                        self.browse_entry(index, &parent.folder.clone(), window, cx);
                        self.scroll_focused_into_view();
                    }
                    return true;
                }
                let retry = branch.is_some_and(|b| {
                    matches!(
                        b.notice,
                        Some(Notice::Failed | Notice::Partial | Notice::Unwatched)
                    )
                });
                if key == "left" || branch.is_none() || retry {
                    self.toggle_branch(index, &entry, key == "right" && retry, cx);
                    return true;
                }
                matches!(pane.line(row + 1), Some(Line::Child { .. })).then_some(row + 1)
            }
            _ if key.chars().count() == 1 && key.chars().all(char::is_alphanumeric) => {
                let scope = (self.tab().id, pane.id, pane.generation);
                let cycling = self.typeahead.push(scope, key, std::time::Instant::now());
                let pane = self.tab().pane();
                filename_match::choose_index(len, current, self.typeahead.prefix(), cycling, |i| {
                    match pane.line(i)? {
                        Line::Root(i) => match pane.projected.rows.get(i)? {
                            Row::Entry(j) => Some(pane.entries.name_key(*j)),
                            _ => None,
                        },
                        Line::Child { entries, index, .. } => Some(entries.name_key(index)),
                        _ => None,
                    }
                })
            }
            _ => return false,
        };
        if matches!(key, "up" | "down" | "home" | "end" | "right") {
            self.typeahead.clear();
        }
        if let Some(row) = target
            && let Some(entry) = self.tab().pane().list_entry(row).cloned()
        {
            if matches!(self.tab().pane().line(row), Some(Line::Root(_))) {
                self.select_entry(index, entry.key, false, shift, window, cx);
            } else {
                self.browse_entry(index, &entry, window, cx);
            }
            self.scroll_focused_into_view();
        }
        true
    }
}
