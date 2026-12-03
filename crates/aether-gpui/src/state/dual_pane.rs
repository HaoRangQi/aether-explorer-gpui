//! 浏览条件跟随目标 pane，异步结果不依赖完成时的活动栏。
use super::{
    Pane, SavedPane, Tab, ViewMode,
    projection::{Group, Sort},
};
use aether_core::Location;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Browsing {
    pub query: String,
    pub sort: Sort,
    pub group: Group,
    pub descending: bool,
    pub history: Vec<Location>,
    pub history_index: usize,
    pub saved_panes: HashMap<Location, SavedPane>,
}

impl Browsing {
    pub fn new(location: Location) -> Self {
        Self {
            query: String::new(),
            sort: Sort::Name,
            group: Group::None,
            descending: false,
            history: vec![location],
            history_index: 0,
            saved_panes: HashMap::new(),
        }
    }

    pub fn record(&mut self, location: Location) {
        if self.history.get(self.history_index) != Some(&location) {
            self.history.truncate(self.history_index + 1);
            self.history.push(location);
            self.history_index = self.history.len() - 1;
        }
    }
}

impl Tab {
    pub fn browser(&self) -> &Browsing {
        self.browser_for(self.active_pane)
    }

    pub fn browser_mut(&mut self) -> &mut Browsing {
        self.browser_for_mut(self.active_pane)
    }

    pub fn browser_for(&self, pane: usize) -> &Browsing {
        &self.panes[if self.mode == ViewMode::Dual { pane } else { 0 }].browsing
    }

    pub fn browser_for_mut(&mut self, pane: usize) -> &mut Browsing {
        let index = if self.mode == ViewMode::Dual { pane } else { 0 };
        &mut self.panes[index].browsing
    }

    /// 返回新建的栏，由调用方启动读取；切回单栏保留当前侧。
    pub fn set_mode(&mut self, mode: ViewMode) -> Option<usize> {
        if self.mode == mode {
            return None;
        }
        if mode == ViewMode::Dual {
            let location = self.pane().location.clone();
            let browsing = self.browser().clone();
            let mut left = self.panes.remove(self.active_pane);
            self.panes.clear();
            left.browsing = browsing;
            left.browsing.record(location.clone());
            let right = Pane::new(self.next_pane_id, location);
            self.next_pane_id += 1;
            self.panes = vec![left, right];
            self.active_pane = 0;
            self.mode = mode;
            return Some(1);
        }
        if self.mode == ViewMode::Dual {
            let pane = self.panes.remove(self.active_pane);
            self.panes = vec![pane];
            self.active_pane = 0;
        } else if mode != ViewMode::Columns {
            self.panes.truncate(1);
            self.active_pane = 0;
        }
        self.mode = mode;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{EntryKey, RequestKey};

    fn local(name: &str) -> Location {
        Location::Local(name.into())
    }

    #[test]
    fn dual_pane_navigation_and_queries_are_independent_even_at_the_same_path() {
        let mut tab = Tab::new(local("/a"));
        tab.browser_mut().query = "left".into();
        assert_eq!(tab.set_mode(ViewMode::Dual), Some(1));
        assert_eq!(tab.panes[0].location, tab.panes[1].location);
        assert_ne!(tab.panes[0].id, tab.panes[1].id);
        assert!(tab.browser_for(1).query.is_empty());
        let selected = EntryKey(local("/a/file"));
        tab.panes[0].selection.selected.insert(selected.clone());
        assert!(!tab.panes[1].selection.selected.contains(&selected));
        tab.active_pane = 1;
        tab.browser_mut().query = "right".into();
        tab.browser_mut().sort = Sort::Size;
        tab.navigate(local("/b"), true);
        tab.navigate(local("/c"), true);
        assert_eq!(tab.panes.len(), 2);
        assert_eq!(tab.panes[0].location, local("/a"));
        assert_eq!(tab.browser_for(0).query, "left");
        assert_eq!(tab.browser_for(0).history, vec![local("/a")]);
        assert_eq!(tab.browser().query, "right");
        assert_eq!(
            tab.browser().history,
            vec![local("/a"), local("/b"), local("/c")]
        );
        assert_eq!(tab.browser().sort, Sort::Size);
        assert_eq!(tab.set_mode(ViewMode::Grid), None);
        assert_eq!(tab.panes.len(), 1);
        assert_eq!(tab.pane().location, local("/c"));
        assert_eq!(tab.browser().query, "right");
    }

    #[test]
    fn dual_pane_request_identity_survives_focus_but_not_navigation_or_collapse() {
        let mut tab = Tab::new(local("/a"));
        tab.set_mode(ViewMode::Dual);
        let left = tab.panes[0].begin(tab.id);
        let right = tab.panes[1].begin(tab.id);
        tab.active_pane = 1;
        assert!(tab.accepts(left) && tab.accepts(right));
        tab.navigate(local("/b"), true);
        let current = tab.panes[1].begin(tab.id);
        assert!(tab.accepts(left) && tab.accepts(current));
        assert!(!tab.accepts(right));
        tab.set_mode(ViewMode::List);
        assert!(!tab.accepts(left));
        assert!(tab.accepts(current));
        assert!(!tab.accepts(RequestKey {
            tab_id: tab.id + 1,
            ..current
        }));
    }

    #[test]
    fn dual_pane_from_miller_uses_current_column_and_keeps_single_view_contract() {
        let mut tab = Tab::new(local("/a"));
        tab.mode = ViewMode::Columns;
        tab.browser_mut().query = "shared".into();
        tab.expand_column(0, local("/a/b"));
        assert_eq!(tab.browser().query, "shared");
        tab.set_mode(ViewMode::Dual);
        assert_eq!(tab.panes.len(), 2);
        assert_eq!(tab.panes[0].location, local("/a/b"));
        assert_eq!(tab.browser().query, "shared");
        assert_eq!(tab.set_mode(ViewMode::Dual), None);
        assert_eq!(tab.panes.len(), 2);
    }

    #[test]
    fn dual_pane_closed_snapshot_and_transfer_keep_both_browsers_without_live_work() {
        use super::super::{closed_tabs::ClosedTab, tab_transfer};
        let mut tab = Tab::new(local("/left"));
        tab.set_mode(ViewMode::Dual);
        tab.browser_mut().query = "left".into();
        tab.active_pane = 1;
        tab.navigate(local("/right"), true);
        tab.browser_mut().query = "right".into();
        tab.browser_mut().descending = true;
        let left_request = tab.panes[0].begin(tab.id);
        let right_request = tab.panes[1].begin(tab.id);
        let left_token = tab.panes[0].cancel.clone();
        let right_token = tab.panes[1].cancel.clone();
        tab_transfer::suspend(&mut tab);
        assert!(left_token.is_cancelled() && right_token.is_cancelled());
        assert!(!tab.accepts(left_request) && !tab.accepts(right_request));
        assert_eq!(tab.browser_for(0).query, "left");
        assert_eq!(tab.browser_for(1).query, "right");
        let restored = ClosedTab::capture(1, &tab).restore();
        assert_eq!(restored.mode, ViewMode::Dual);
        assert_eq!(restored.active_pane, 1);
        assert_eq!(restored.panes[0].location, local("/left"));
        assert_eq!(restored.panes[1].location, local("/right"));
        assert_eq!(restored.browser_for(0).query, "left");
        assert_eq!(restored.browser_for(1).query, "right");
        assert!(restored.browser_for(1).descending);
        assert_eq!(restored.browser_for(1).history, tab.browser_for(1).history);
        assert!(!restored.accepts(left_request) && !restored.accepts(right_request));
        assert!(
            restored
                .panes
                .iter()
                .all(|pane| pane.entries.is_empty() && pane.generation == 0)
        );
    }

    #[test]
    fn browsing_history_discards_only_its_forward_branch_and_does_not_duplicate_current() {
        let mut browsing = Browsing::new(local("/a"));
        browsing.record(local("/a"));
        assert_eq!(browsing.history.len(), 1);
        browsing.record(local("/b"));
        browsing.record(local("/c"));
        browsing.history_index = 0;
        browsing.record(local("/d"));
        assert_eq!(browsing.history, vec![local("/a"), local("/d")]);
        assert_eq!(browsing.history_index, 1);
    }
}
