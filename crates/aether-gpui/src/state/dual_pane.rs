//! 浏览条件跟随目标 pane，异步结果不依赖完成时的活动栏。
use super::{
    Pane, SavedPane, Tab, ViewMode,
    projection::{Group, Sort},
};
use aether_core::Location;
use std::collections::HashMap;

/// 每侧浏览器拥有展示方式、条件和当前列；Pane 仅承载目录数据与选择。
pub struct Browser {
    pub mode: ViewMode,
    pub(crate) file_view: Option<super::file_view::ViewRef>,
    pub browsing: Browsing,
    pub active_pane: u64,
    pub columns_scroll: gpui_kit::ScrollHandle,
    pub table_scroll: gpui_kit::ScrollHandle,
}

impl Browser {
    pub fn new(location: Location, active_pane: u64, mode: ViewMode) -> Self {
        Self {
            mode,
            file_view: None,
            browsing: Browsing::new(location),
            active_pane,
            columns_scroll: Default::default(),
            table_scroll: Default::default(),
        }
    }
}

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
    pub fn is_dual(&self) -> bool {
        self.browsers.len() == 2
    }

    pub fn active_pane(&self) -> usize {
        self.pane_for_browser(self.active_browser)
    }

    pub fn pane_for_browser(&self, browser: usize) -> usize {
        let id = self.browsers[browser].active_pane;
        self.panes.iter().position(|pane| pane.id == id).unwrap()
    }

    pub fn pane_indices(&self, browser: usize) -> Vec<usize> {
        self.panes
            .iter()
            .enumerate()
            .filter_map(|(index, pane)| (pane.browser_index == browser).then_some(index))
            .collect()
    }

    pub fn activate_pane(&mut self, index: usize) {
        let pane = &self.panes[index];
        self.active_browser = pane.browser_index;
        self.browsers[self.active_browser].active_pane = pane.id;
    }

    pub fn mode(&self) -> ViewMode {
        self.browsers[self.active_browser].mode
    }

    pub fn mode_for(&self, pane: usize) -> ViewMode {
        self.browsers[self.panes[pane].browser_index].mode
    }

    pub fn browser(&self) -> &Browsing {
        &self.browsers[self.active_browser].browsing
    }

    pub fn browser_mut(&mut self) -> &mut Browsing {
        &mut self.browsers[self.active_browser].browsing
    }

    pub fn browser_for(&self, pane: usize) -> &Browsing {
        &self.browsers[self.panes[pane].browser_index].browsing
    }

    pub fn browser_for_mut(&mut self, pane: usize) -> &mut Browsing {
        let browser = self.panes[pane].browser_index;
        &mut self.browsers[browser].browsing
    }

    pub fn set_mode(&mut self, mode: ViewMode) {
        if self.mode() != mode {
            self.pane_mut().tree = Default::default();
        }
        if self.mode() != mode && mode != ViewMode::Columns {
            self.retain_current_browser_pane();
        }
        self.browsers[self.active_browser].mode = mode;
    }

    pub(super) fn retain_current_browser_pane(&mut self) {
        let active = self.browsers[self.active_browser].active_pane;
        self.panes
            .retain(|pane| pane.browser_index != self.active_browser || pane.id == active);
    }

    /// 返回新建侧的目录索引；关闭布局时保留活动侧的完整 Miller 列链。
    pub fn set_dual(&mut self, dual: bool) -> Option<usize> {
        if dual == self.is_dual() {
            return None;
        }
        if dual {
            let location = self.pane().location.clone();
            let mut right = Pane::new(self.next_pane_id, location.clone());
            right.browser_index = 1;
            self.browsers
                .push(Browser::new(location, right.id, self.mode()));
            self.next_pane_id += 1;
            self.panes.push(right);
            return Some(self.panes.len() - 1);
        }
        self.panes
            .retain(|pane| pane.browser_index == self.active_browser);
        for pane in &mut self.panes {
            pane.browser_index = 0;
        }
        let browser = self.browsers.remove(self.active_browser);
        self.browsers = vec![browser];
        self.active_browser = 0;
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
        assert_eq!(tab.set_dual(true), Some(1));
        assert_eq!(tab.panes[0].location, tab.panes[1].location);
        assert_ne!(tab.panes[0].id, tab.panes[1].id);
        assert!(tab.browser_for(1).query.is_empty());
        let selected = EntryKey(local("/a/file"));
        tab.panes[0]
            .selection
            .selected_mut()
            .insert(selected.clone());
        assert!(!tab.panes[1].selection.selected.contains(&selected));
        tab.activate_pane(1);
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
        tab.set_mode(ViewMode::Grid);
        assert!(tab.is_dual());
        assert_eq!(tab.mode_for(0), ViewMode::List);
        assert_eq!(tab.mode_for(1), ViewMode::Grid);
        tab.set_dual(false);
        assert_eq!(tab.panes.len(), 1);
        assert_eq!(tab.pane().location, local("/c"));
        assert_eq!(tab.browser().query, "right");
    }

    #[test]
    fn dual_pane_request_identity_survives_focus_but_not_navigation_or_collapse() {
        let mut tab = Tab::new(local("/a"));
        tab.set_dual(true);
        let left = tab.panes[0].begin(tab.id);
        let right = tab.panes[1].begin(tab.id);
        tab.activate_pane(1);
        assert!(tab.accepts(left) && tab.accepts(right));
        tab.navigate(local("/b"), true);
        let current = tab.panes[1].begin(tab.id);
        assert!(tab.accepts(left) && tab.accepts(current));
        assert!(!tab.accepts(right));
        tab.set_dual(false);
        assert!(!tab.accepts(left));
        assert!(tab.accepts(current));
        assert!(!tab.accepts(RequestKey {
            tab_id: tab.id + 1,
            ..current
        }));
    }

    #[test]
    fn dual_pane_keeps_two_independent_miller_chains_and_active_columns() {
        let mut tab = Tab::new(local("/a"));
        tab.set_mode(ViewMode::Columns);
        tab.browser_mut().query = "shared".into();
        tab.expand_column(0, local("/a/b"));
        assert_eq!(tab.browser().query, "shared");
        let left = tab.pane().id;
        assert_eq!(tab.set_dual(true), Some(2));
        assert_eq!(tab.panes.len(), 3);
        assert_eq!(tab.panes[0].location, local("/a"));
        assert_eq!(tab.panes[2].location, local("/a/b"));
        assert_eq!(tab.browser().query, "shared");
        assert_eq!(tab.mode_for(2), ViewMode::Columns);
        assert_eq!(tab.set_dual(true), None);
        tab.activate_pane(2);
        tab.expand_column(2, local("/a/b/c"));
        let right = tab.pane().id;
        assert_eq!(tab.pane_indices(0).len(), 2);
        assert_eq!(tab.pane_indices(1).len(), 2);
        tab.activate_pane(tab.pane_for_browser(0));
        assert_eq!(tab.pane().id, left);
        tab.expand_column(0, local("/a/d"));
        assert_eq!(tab.panes[tab.pane_for_browser(1)].id, right);
        assert_eq!(tab.pane_indices(1).len(), 2);
        tab.activate_pane(tab.pane_for_browser(1));
        tab.set_dual(false);
        assert!(!tab.is_dual());
        assert_eq!(tab.mode(), ViewMode::Columns);
        assert_eq!(tab.panes.len(), 2);
        assert_eq!(tab.pane().id, right);
        assert_eq!(tab.pane().location, local("/a/b/c"));
    }

    #[test]
    fn dual_pane_closed_snapshot_and_transfer_keep_both_browsers_without_live_work() {
        use super::super::{closed_tabs::ClosedTab, tab_transfer};
        let mut tab = Tab::new(local("/left"));
        tab.set_dual(true);
        tab.browser_mut().query = "left".into();
        tab.activate_pane(1);
        tab.set_mode(ViewMode::Grid);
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
        assert!(restored.is_dual());
        assert_eq!(restored.mode_for(0), ViewMode::List);
        assert_eq!(restored.mode_for(1), ViewMode::Grid);
        assert_eq!(restored.active_pane(), 1);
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
    fn dual_mode_changes_preserve_the_other_sides_identity_selection_and_scroll() {
        let mut tab = Tab::new(local("/a"));
        tab.set_dual(true);
        let left = tab.panes[0].begin(tab.id);
        let selected = EntryKey(local("/a/kept.txt"));
        tab.panes[0]
            .selection
            .selected_mut()
            .insert(selected.clone());
        tab.panes[0].pending_anchor = Some(super::super::ScrollAnchor {
            key: selected.clone(),
            offset: 17.,
        });
        tab.activate_pane(1);
        for mode in [ViewMode::Grid, ViewMode::Columns, ViewMode::List] {
            tab.set_mode(mode);
            assert!(tab.is_dual());
            assert_eq!(tab.mode(), mode);
            assert_eq!(tab.mode_for(0), ViewMode::List);
            assert!(tab.accepts(left));
            assert!(tab.panes[0].selection.selected.contains(&selected));
            assert_eq!(tab.panes[0].pending_anchor.as_ref().unwrap().offset, 17.);
        }
    }

    #[test]
    fn switching_miller_to_single_view_keeps_current_directory_and_opposite_chain() {
        let mut tab = Tab::new(local("/a"));
        tab.set_mode(ViewMode::Columns);
        tab.expand_column(0, local("/a/b"));
        tab.set_dual(true);
        tab.activate_pane(2);
        tab.expand_column(2, local("/a/b/c"));
        let opposite = tab.pane().id;
        tab.activate_pane(tab.pane_for_browser(0));
        let active = tab.pane().id;
        tab.set_mode(ViewMode::Grid);
        assert_eq!(tab.pane_indices(0).len(), 1);
        assert_eq!(tab.pane_indices(1).len(), 2);
        assert_eq!(tab.pane().id, active);
        assert_eq!(tab.pane().location, local("/a/b"));
        assert_eq!(tab.panes[tab.pane_for_browser(1)].id, opposite);
        assert_eq!(tab.browsers[1].mode, ViewMode::Columns);
    }

    #[test]
    fn dual_miller_snapshot_restores_each_active_column_and_scroll_without_shared_handles() {
        use super::super::{closed_tabs::ClosedTab, tab_transfer};
        use gpui_kit::{point, px};
        let mut tab = Tab::new(local("/a"));
        tab.set_mode(ViewMode::Columns);
        tab.expand_column(0, local("/a/b"));
        tab.set_dual(true);
        tab.activate_pane(2);
        tab.expand_column(2, local("/a/b/c"));
        tab.browsers[0]
            .columns_scroll
            .set_offset(point(px(-120.), px(0.)));
        tab.browsers[1]
            .columns_scroll
            .set_offset(point(px(-240.), px(0.)));
        let captured = ClosedTab::capture(1, &tab);
        tab_transfer::suspend(&mut tab);
        let restored = captured.restore();
        assert!(restored.is_dual());
        assert_eq!(restored.pane_indices(0), vec![0, 1]);
        assert_eq!(restored.pane_indices(1), vec![2, 3]);
        assert_eq!(restored.pane_for_browser(0), 1);
        assert_eq!(restored.pane_for_browser(1), 3);
        assert_eq!(restored.active_browser, 1);
        assert_eq!(restored.mode(), ViewMode::Columns);
        assert_eq!(restored.browsers[0].columns_scroll.offset().x, px(-120.));
        assert_eq!(restored.browsers[1].columns_scroll.offset().x, px(-240.));
        restored.browsers[1]
            .columns_scroll
            .set_offset(point(px(-60.), px(0.)));
        assert_eq!(restored.browsers[0].columns_scroll.offset().x, px(-120.));
        assert_eq!(tab.browsers[1].columns_scroll.offset().x, px(-240.));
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
