//! 浏览条件跟随目标 pane，异步结果不依赖完成时的活动栏。
use super::{
    Pane, SavedPane, Tab, ViewMode,
    pane_layout::{Dividers, LayoutChoice, PaneLayout},
    projection::{Group, Sort},
};
use aether_core::{
    Location,
    settings::worksets::{self, Workset},
    skin_plugins::Shell,
};
use std::collections::HashMap;

/// 每侧浏览器拥有展示方式、条件和当前列；Pane 仅承载目录数据与选择。
pub struct Browser {
    // 同一栏内的标签共享栏位，不共享目录、筛选和历史。
    pub(super) lane: usize,
    pub(crate) tabs_scroll: gpui_kit::ScrollHandle,
    pub mode: ViewMode,
    pub(super) panorama_mode: Option<ViewMode>,
    pub(crate) file_view: Option<super::file_view::ViewRef>,
    pub browsing: Browsing,
    pub active_pane: u64,
    pub columns_scroll: gpui_kit::ScrollHandle,
    pub table_scroll: gpui_kit::ScrollHandle,
}

impl Browser {
    pub fn new(location: Location, active_pane: u64, mode: ViewMode) -> Self {
        Self {
            lane: 0,
            tabs_scroll: Default::default(),
            mode,
            panorama_mode: None,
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
    pub navigation: aether_core::Navigation,
    pub saved_panes: HashMap<Location, SavedPane>,
}

impl Browsing {
    pub fn new(location: Location) -> Self {
        Self {
            query: String::new(),
            sort: Sort::Name,
            group: Group::None,
            descending: false,
            navigation: aether_core::Navigation::new(location),
            saved_panes: HashMap::new(),
        }
    }

    pub fn record(&mut self, location: Location) {
        self.navigation.record(location);
    }
}

/// 布局仅改变可见顺序。切换皮肤、临时单栏和交换两侧不重排目录数据或异步请求。
#[derive(Clone, Debug)]
pub(crate) struct BrowserLayout {
    shell: Shell,
    classic: LayoutChoice,
    panorama: LayoutChoice,
    transfer: LayoutChoice,
    workset: LayoutChoice,
    // 所有逻辑栏的当前标签；双栏可交换，缩为三栏时允许保留活动的第四栏。
    lanes: Vec<usize>,
    trio: [usize; 3],
    pub(crate) workset_name: Option<String>,
    pair: [usize; 2],
}

impl Default for BrowserLayout {
    fn default() -> Self {
        Self {
            shell: Shell::Classic,
            classic: LayoutChoice::new(PaneLayout::Single),
            panorama: LayoutChoice::new(PaneLayout::Single),
            transfer: LayoutChoice::new(PaneLayout::SideBySide),
            workset: {
                let mut choice = LayoutChoice::new(PaneLayout::LeftMain);
                choice.set_dividers(Dividers([6000, 5000, 0]));
                choice
            },
            lanes: vec![0],
            trio: [0, 1, 2],
            workset_name: None,
            pair: [0, 1],
        }
    }
}

impl BrowserLayout {
    fn choice(&self) -> &LayoutChoice {
        match self.shell {
            Shell::Classic | Shell::Sidebar => &self.classic,
            Shell::Panorama => &self.panorama,
            Shell::Transfer => &self.transfer,
            Shell::Workset => &self.workset,
        }
    }
    pub(crate) fn current(&self) -> PaneLayout {
        self.choice().current()
    }
    pub(crate) fn saved_layout(&self) -> PaneLayout {
        self.choice().saved_layout()
    }
    pub(crate) fn dividers(&self) -> Dividers {
        self.choice().dividers()
    }
    pub(crate) fn set_dividers(&mut self, dividers: Dividers) {
        self.choice_mut(self.shell).set_dividers(dividers);
    }

    fn choice_mut(&mut self, shell: Shell) -> &mut LayoutChoice {
        match shell {
            Shell::Classic | Shell::Sidebar => &mut self.classic,
            Shell::Panorama => &mut self.panorama,
            Shell::Transfer => &mut self.transfer,
            Shell::Workset => &mut self.workset,
        }
    }
}

impl Tab {
    pub fn is_dual(&self) -> bool {
        self.layout.current().count() == 2
    }

    pub(crate) fn visible_browsers(&self) -> &[usize] {
        self.browsers_for(self.layout.current())
    }

    fn browsers_for(&self, layout: PaneLayout) -> &[usize] {
        match layout.count() {
            4 => &self.layout.lanes,
            3 => &self.layout.trio,
            2 => &self.layout.pair,
            _ => std::slice::from_ref(&self.active_browser),
        }
    }

    pub(crate) fn next_browser(&self, reverse: bool) -> usize {
        let visible = self.visible_browsers();
        let current = visible
            .iter()
            .position(|&i| i == self.active_browser)
            .unwrap_or(0);
        let step = if reverse { visible.len() - 1 } else { 1 };
        visible[(current + step) % visible.len()]
    }

    pub(crate) fn swap_sides(&mut self) {
        if self.is_dual() {
            self.layout.pair.swap(0, 1);
        }
    }

    pub(crate) fn workset_main(&self) -> usize {
        self.layout.lanes[0]
    }

    pub(crate) fn workset_title(&self) -> String {
        self.layout.workset_name.clone().unwrap_or_else(|| {
            let main = self.browsers_for(self.layout.saved_layout())[0];
            super::location_title(&self.panes[self.pane_for_browser(main)].location)
        })
    }

    pub(crate) fn snapshot(&self, name: String) -> Option<Workset> {
        if self.home {
            return None;
        }
        let layout = self.layout.saved_layout();
        let visible = self.browsers_for(layout);
        let mut panes = Vec::new();
        for &current in visible {
            let browsers = self.side_tabs(current);
            let mut tabs = Vec::new();
            for &browser in &browsers {
                let index = self.pane_for_browser(browser);
                let Location::Local(path) = &self.panes[index].location else {
                    return None;
                };
                if !path.is_absolute() || path.to_str().is_none() {
                    return None;
                }
                let view = match self.mode_for(index) {
                    ViewMode::List => worksets::View::List,
                    ViewMode::Grid => worksets::View::Grid,
                    ViewMode::Columns => worksets::View::Columns,
                };
                tabs.push(worksets::Folder {
                    path: path.clone(),
                    view,
                });
            }
            panes.push(worksets::SavedPane {
                tabs,
                active: browsers.iter().position(|&b| b == current)?,
            });
        }
        Some(Workset {
            name,
            layout,
            panes,
            dividers: self.layout.dividers(),
            active: visible.iter().position(|&b| b == self.active_browser)?,
        })
    }

    /// 已验证的本地快照创建全新浏览器。请求、选区、搜索和文件操作不进入模板。
    pub(crate) fn from_workset(saved: &Workset, shell: Shell) -> Self {
        let mut tab = Self::new(Location::Local(saved.panes[0].tabs[0].path.clone()));
        tab.select_layout(shell, saved.layout);
        for (slot, lane) in saved.panes.iter().enumerate() {
            let mut selected = slot;
            for (i, folder) in lane.tabs.iter().enumerate() {
                let browser = if i == 0 { slot } else { tab.add_side_tab(slot) };
                let location = Location::Local(folder.path.clone());
                let index = tab.pane_for_browser(browser);
                tab.panes[index].location = location.clone();
                let mode = match folder.view {
                    worksets::View::List => ViewMode::List,
                    worksets::View::Grid => ViewMode::Grid,
                    worksets::View::Columns => ViewMode::Columns,
                };
                let b = &mut tab.browsers[browser];
                b.mode = mode;
                b.panorama_mode = Some(mode).filter(|m| *m != ViewMode::Columns);
                b.browsing = Browsing::new(location);
                if i == lane.active {
                    selected = browser;
                }
            }
            tab.show_side_tab(selected);
        }
        tab.activate_pane(tab.pane_for_browser(tab.layout.lanes[saved.active]));
        tab.layout.set_dividers(saved.dividers);
        tab.layout.workset_name = Some(saved.name.clone());
        tab
    }

    pub(crate) fn workset_slot(&self) -> usize {
        self.layout
            .trio
            .iter()
            .position(|&browser| browser == self.active_browser)
            .unwrap_or(0)
    }

    pub(crate) fn side_tabs(&self, browser: usize) -> Vec<usize> {
        let lane = self.browsers[browser].lane;
        self.browsers
            .iter()
            .enumerate()
            .filter_map(|(i, b)| (b.lane == lane).then_some(i))
            .collect()
    }

    pub(crate) fn add_side_tab(&mut self, slot: usize) -> usize {
        let source = self.visible_browsers()[slot];
        self.append_browser(source, self.browsers[source].lane)
    }

    /// 先更新可见栏，再由宿主激活目标列、同步搜索框和预览。
    pub(crate) fn show_side_tab(&mut self, browser: usize) -> usize {
        let lane = self.browsers[browser].lane;
        let old = std::mem::replace(&mut self.layout.lanes[lane], browser);
        for index in self.layout.pair.iter_mut().chain(&mut self.layout.trio) {
            if *index == old {
                *index = browser;
            }
        }
        let tabs = self.side_tabs(browser);
        if let Some(position) = tabs.iter().position(|&i| i == browser) {
            self.browsers[browser].tabs_scroll.scroll_to_item(position);
        }
        self.pane_for_browser(browser)
    }

    pub(crate) fn close_side_tab(&mut self, browser: usize) -> bool {
        let tabs = self.side_tabs(browser);
        if tabs.len() == 1 {
            return false;
        }
        let lane = self.browsers[browser].lane;
        if self.layout.lanes[lane] == browser {
            let position = tabs.iter().position(|&i| i == browser).unwrap();
            let next = tabs
                .get(position + 1)
                .copied()
                .unwrap_or(tabs[position.saturating_sub(1)]);
            let pane = self.show_side_tab(next);
            if self.active_browser == browser {
                self.activate_pane(pane);
            }
        }
        // 丢弃整个列链并取消其任务。只压缩浏览器下标，异步请求使用的 pane.id 绝不复用。
        self.panes.retain(|p| p.browser_index != browser);
        self.browsers.remove(browser);
        for index in self
            .panes
            .iter_mut()
            .map(|p| &mut p.browser_index)
            .chain(&mut self.layout.lanes)
            .chain(&mut self.layout.trio)
            .chain(&mut self.layout.pair)
            .chain(std::iter::once(&mut self.active_browser))
        {
            if *index > browser {
                *index -= 1;
            }
        }
        true
    }

    /// 只为新出现的栏位发起目录读取，已有的独立标签不会被当作新栏。
    pub(crate) fn project_shell(&mut self, shell: Shell) -> std::ops::Range<usize> {
        self.layout.shell = shell;
        let start = self.panes.len();
        let count = self.layout.saved_layout().count();
        while self.layout.lanes.len() < count {
            let browser = self.append_browser(self.active_browser, self.layout.lanes.len());
            self.layout.lanes.push(browser);
            // 新栏可能排在传送皮肤的多个隐藏标签之后，并不等于其逻辑编号。
            if self.layout.lanes.len() == 2 {
                self.layout.pair.copy_from_slice(&self.layout.lanes);
            } else if self.layout.lanes.len() == 3 {
                self.layout.trio.copy_from_slice(&self.layout.lanes);
            }
        }
        if count == 3 && !self.layout.trio.contains(&self.active_browser) {
            self.layout.trio[2] = self.active_browser;
        }
        if count == 2 && !self.layout.pair.contains(&self.active_browser) {
            // 从第三栏回到双栏时保留主目录在原侧。
            let slot = usize::from(self.layout.pair[0] == self.workset_main());
            self.layout.pair[slot] = self.active_browser;
        }
        start..self.panes.len()
    }

    pub(crate) fn toggle_layout(&mut self, shell: Shell) -> std::ops::Range<usize> {
        self.layout.choice_mut(shell).toggle();
        self.project_shell(shell)
    }

    pub(crate) fn select_layout(
        &mut self,
        shell: Shell,
        layout: PaneLayout,
    ) -> std::ops::Range<usize> {
        self.layout.choice_mut(shell).select(layout);
        self.project_shell(shell)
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
        self.mode_for(self.active_pane())
    }

    pub fn mode_for(&self, pane: usize) -> ViewMode {
        let browser = &self.browsers[self.panes[pane].browser_index];
        if self.layout.shell == Shell::Panorama
            && browser.mode != ViewMode::Columns
            && browser.file_view.is_none()
        {
            browser.panorama_mode.unwrap_or(ViewMode::Grid)
        } else {
            browser.mode
        }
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
        let browser = &mut self.browsers[self.active_browser];
        if self.layout.shell == Shell::Panorama
            && mode != ViewMode::Columns
            && browser.mode != ViewMode::Columns
            && browser.file_view.is_none()
        {
            browser.panorama_mode = Some(mode);
        } else {
            browser.mode = mode;
            if self.layout.shell == Shell::Panorama {
                browser.panorama_mode = Some(mode).filter(|m| *m != ViewMode::Columns);
            }
        }
    }

    pub(super) fn retain_current_browser_pane(&mut self) {
        let active = self.browsers[self.active_browser].active_pane;
        self.panes
            .retain(|pane| pane.browser_index != self.active_browser || pane.id == active);
    }

    pub fn set_dual(&mut self, dual: bool) -> Option<usize> {
        if (dual && self.is_dual()) || (!dual && self.layout.current() == PaneLayout::Single) {
            return None;
        }
        if dual {
            self.select_layout(Shell::Classic, PaneLayout::SideBySide)
                .next()
        } else {
            self.toggle_layout(Shell::Classic).next()
        }
    }

    fn append_browser(&mut self, source: usize, lane: usize) -> usize {
        let location = self.panes[self.pane_for_browser(source)].location.clone();
        let mut pane = Pane::new(self.next_pane_id, location.clone());
        pane.browser_index = self.browsers.len();
        let mut browser = Browser::new(location, pane.id, self.browsers[source].mode);
        browser.lane = lane;
        self.browsers.push(browser);
        self.next_pane_id += 1;
        self.panes.push(pane);
        self.browsers.len() - 1
    }

    /// 只转移标签所有权；列链及所有异步请求仍指向原浏览器。
    pub(crate) fn move_side_tab(&mut self, browser: usize, destination: usize) -> Option<usize> {
        let lane = self.browsers.get(browser)?.lane;
        let target = self.browsers.get(destination)?.lane;
        if lane == target
            || !self.visible_browsers().contains(&destination)
            || !self.visible_browsers().contains(&self.layout.lanes[lane])
            || self.side_tabs(destination).len() >= worksets::TAB_LIMIT
        {
            return None;
        }
        let next = self
            .side_tabs(browser)
            .into_iter()
            .find(|&b| b != browser)?;
        if self.layout.lanes[lane] == browser {
            self.show_side_tab(next);
        }
        self.browsers[browser].lane = target;
        Some(self.show_side_tab(browser))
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
    fn every_layout_keeps_distinct_live_browsers_and_cycles_in_both_directions() {
        let mut tab = Tab::new(local("/main"));
        for (layout, expected) in PaneLayout::ALL
            .into_iter()
            .zip([1, 2, 2, 4, 3, 3, 3, 3, 3, 3, 4, 4])
        {
            tab.select_layout(Shell::Classic, layout);
            let visible = tab.visible_browsers().to_vec();
            assert_eq!(visible.len(), expected);
            assert!(visible.contains(&tab.active_browser));
            for (i, &browser) in visible.iter().enumerate() {
                assert!(!visible[..i].contains(&browser));
                tab.activate_pane(tab.pane_for_browser(browser));
                assert_eq!(tab.next_browser(false), visible[(i + 1) % expected]);
                assert_eq!(
                    tab.next_browser(true),
                    visible[(i + expected - 1) % expected]
                );
            }
        }
        assert_eq!(tab.browsers.len(), 4);
    }

    #[test]
    fn fourth_pane_survives_shrink_reopen_and_shell_changes() {
        let mut tab = Tab::new(local("/a"));
        assert_eq!(tab.select_layout(Shell::Classic, PaneLayout::Grid), 1..4);
        tab.activate_pane(3);
        tab.navigate(local("/d"), true);
        tab.browser_mut().query = "four".into();
        let request = tab.pane_mut().begin(1);
        tab.select_layout(Shell::Classic, PaneLayout::ThreeColumns);
        assert_eq!(tab.visible_browsers(), &[0, 1, 3]);
        tab.select_layout(Shell::Classic, PaneLayout::Stacked);
        assert_eq!(tab.visible_browsers(), &[0, 3]);
        tab.select_layout(Shell::Classic, PaneLayout::Single);
        assert_eq!(tab.visible_browsers(), &[3]);
        tab.toggle_layout(Shell::Classic);
        assert_eq!(tab.layout.current(), PaneLayout::Stacked);
        assert_eq!(tab.pane().id, request.pane_id);
        tab.project_shell(Shell::Workset);
        assert_eq!(tab.workset_slot(), 2);
        tab.select_layout(Shell::Workset, PaneLayout::FourRows);
        assert_eq!(tab.snapshot("Four".into()).unwrap().panes.len(), 4);
        tab.project_shell(Shell::Classic);
        assert_eq!(tab.visible_browsers(), &[0, 3]);
        let mut tab = crate::state::closed_tabs::ClosedTab::capture(1, &tab).restore();
        assert_eq!(tab.layout.current(), PaneLayout::Stacked);
        assert!(
            tab.select_layout(Shell::Classic, PaneLayout::Grid)
                .is_empty()
        );
        assert_eq!(tab.visible_browsers(), &[0, 1, 2, 3]);
        assert_eq!(tab.pane().location, local("/d"));
        assert_eq!(tab.browser().query, "four");
    }

    #[test]
    fn hidden_side_tabs_never_become_extra_cells() {
        let mut tab = Tab::new(local("/a"));
        tab.project_shell(Shell::Transfer);
        let extra = tab.add_side_tab(0);
        let pane = tab.show_side_tab(extra);
        tab.activate_pane(pane);
        tab.select_layout(Shell::Classic, PaneLayout::Grid);
        assert_eq!(tab.visible_browsers(), &[2, 1, 3, 4]);
        tab.project_shell(Shell::Transfer);
        assert!(tab.close_side_tab(0));
        tab.select_layout(Shell::Classic, PaneLayout::TopMain);
        assert_eq!(tab.visible_browsers(), &[1, 0, 2]);
        tab.select_layout(Shell::Classic, PaneLayout::FourRows);
        assert_eq!(tab.visible_browsers(), &[1, 0, 2, 3]);
    }

    #[test]
    fn workset_survives_compaction_switch_swap_and_reopen() {
        let mut tab = Tab::new(local("/a"));
        assert_eq!(tab.project_shell(Shell::Workset), 1..3);
        tab.activate_pane(2);
        tab.navigate(local("/c"), true);
        tab.browser_mut().query = "draft".into();
        let request = tab.pane_mut().begin(1);
        assert!(tab.toggle_layout(Shell::Workset).is_empty());
        assert_eq!(tab.visible_browsers(), &[2]);
        tab.toggle_layout(Shell::Workset);
        assert_eq!(tab.next_browser(false), 0);
        tab.project_shell(Shell::Transfer);
        assert_eq!(tab.visible_browsers(), &[0, 2]);
        tab.swap_sides();
        assert_eq!(tab.visible_browsers(), &[2, 0]);
        assert_eq!(tab.pane().id, request.pane_id);
        tab.project_shell(Shell::Classic);
        assert_eq!(tab.visible_browsers(), &[2]);
        let mut restored = crate::state::closed_tabs::ClosedTab::capture(1, &tab).restore();
        assert!(restored.project_shell(Shell::Workset).is_empty());
        assert_eq!(restored.visible_browsers(), &[0, 1, 2]);
        assert_eq!(
            restored.browser().navigation.history,
            vec![local("/a"), local("/c")]
        );
        assert_eq!(restored.browser().query, "draft");
        assert!(restored.browser_for(1).query.is_empty());
    }

    #[test]
    fn workset_restores_local_tabs_and_views_but_not_queries() {
        let root = std::env::temp_dir();
        let mut tab = Tab::new(Location::Local(root.join("hidden")));
        tab.project_shell(Shell::Transfer);
        let extra = tab.add_side_tab(0);
        let pane = tab.show_side_tab(extra);
        tab.activate_pane(pane);
        tab.project_shell(Shell::Workset);
        let paths = ["main", "reference", "output"].map(|name| root.join(name));
        for (slot, path) in paths.iter().enumerate() {
            tab.activate_pane(tab.pane_for_browser(tab.visible_browsers()[slot]));
            tab.navigate(Location::Local(path.clone()), true);
        }
        tab.browser_mut().query = "private".into();
        tab.set_mode(ViewMode::Grid);
        tab.layout.set_dividers(Dividers([5500, 4400, 0]));
        tab.toggle_layout(Shell::Workset);
        let saved = tab.snapshot("Example".into()).unwrap();
        assert_eq!(saved.panes[0].tabs.len(), 2);
        assert_eq!(saved.panes[0].active, 1);
        assert_eq!(saved.active, 2);
        let restored = Tab::from_workset(&saved, Shell::Classic);
        assert_ne!(restored.id, tab.id);
        assert_eq!(restored.visible_browsers(), &[3, 1, 2]);
        assert_eq!(restored.workset_title(), "Example");
        assert_eq!(restored.workset_slot(), 2);
        assert_eq!(restored.layout.dividers(), saved.dividers);
        assert_eq!(restored.mode(), ViewMode::Grid);
        for (&i, path) in restored.visible_browsers().iter().zip(paths) {
            assert_eq!(
                restored.browsers[i].browsing.navigation.history,
                [Location::Local(path)]
            );
            assert!(restored.browsers[i].browsing.query.is_empty());
        }
        tab.navigate(local("relative"), true);
        assert!(tab.snapshot("Example".into()).is_none());
    }

    #[test]
    fn moving_a_tab_preserves_live_identity_and_never_empties_a_lane() {
        let mut tab = Tab::new(Location::Local(std::env::temp_dir()));
        tab.select_layout(Shell::Classic, PaneLayout::Grid);
        assert!(tab.move_side_tab(2, 3).is_none());
        let new = tab.add_side_tab(3);
        let pane = tab.show_side_tab(new);
        tab.activate_pane(pane);
        let request = tab.pane_mut().begin(1);
        assert_eq!(tab.move_side_tab(new, 2), Some(pane));
        assert_eq!(tab.visible_browsers(), [0, 1, new, 3]);
        assert_eq!(tab.side_tabs(2), [2, new]);
        assert_eq!(tab.pane().id, request.pane_id);
        assert!(tab.move_side_tab(new, new).is_none());
        tab.layout.set_dividers(Dividers([4000, 6000, 7000]));
        tab.toggle_layout(Shell::Classic);
        let saved = tab.snapshot("grid".into()).unwrap();
        let restored = Tab::from_workset(&saved, Shell::Transfer);
        assert_eq!(restored.snapshot("grid".into()), Some(saved));
        tab.select_layout(Shell::Classic, PaneLayout::Single);
        let one = tab.snapshot("one".into()).unwrap();
        assert_eq!(one.panes.len(), 1);
        let mut restored = Tab::from_workset(&one, Shell::Classic);
        assert_eq!(restored.snapshot("one".into()), Some(one));
        restored.toggle_layout(Shell::Classic);
        assert_eq!(restored.visible_browsers(), [1, 2]);
    }

    #[test]
    fn side_tabs_keep_their_lane_selection_and_history_across_layouts() {
        let mut tab = Tab::new(local("/left"));
        tab.project_shell(Shell::Transfer);
        tab.activate_pane(1);
        tab.navigate(local("/right"), true);
        tab.browser_mut().query = "one".into();
        assert!(!tab.close_side_tab(1));
        let left = tab.add_side_tab(0);
        let pane = tab.show_side_tab(left);
        tab.activate_pane(pane);
        assert_eq!(tab.pane().location, local("/left"));
        tab.navigate(local("/extra"), true);
        tab.swap_sides();
        assert_eq!(tab.visible_browsers(), &[1, left]);
        assert_eq!(tab.project_shell(Shell::Workset), 3..4);
        assert_eq!(tab.visible_browsers(), &[left, 1, 3]);
        let mut tab = crate::state::closed_tabs::ClosedTab::capture(1, &tab).restore();
        tab.project_shell(Shell::Transfer);
        assert_eq!(tab.visible_browsers(), &[1, left]);
        assert_eq!(tab.side_tabs(left), vec![0, left]);
        assert_eq!(
            tab.browser().navigation.history,
            vec![local("/left"), local("/extra")]
        );
        let pane = tab.show_side_tab(0);
        tab.activate_pane(pane);
        assert_eq!(tab.browser().navigation.history, vec![local("/left")]);
        assert_eq!(tab.browser_for(1).query, "one");
        assert!(tab.close_side_tab(left));
        assert_eq!(tab.visible_browsers(), &[1, 0]);
        tab.project_shell(Shell::Workset);
        assert_eq!(tab.visible_browsers(), &[0, 1, 2]);
    }

    #[test]
    fn closing_side_tab_drops_its_columns_without_reusing_request_ids() {
        let mut tab = Tab::new(local("/a"));
        tab.project_shell(Shell::Transfer);
        let extra = tab.add_side_tab(0);
        tab.set_mode(ViewMode::Columns);
        tab.expand_column(0, local("/a/b"));
        let id = tab.id;
        let removed = tab.pane_mut().begin(id);
        let keep = tab.panes[1].begin(id);
        assert!(tab.close_side_tab(0));
        assert!(!tab.accepts(removed));
        assert!(tab.accepts(keep));
        assert_eq!(tab.active_browser, extra - 1);
        assert_eq!(tab.visible_browsers(), &[1, 0]);
        assert_eq!(tab.panes.len(), 2);
        let new = tab.add_side_tab(1);
        let pane = tab.show_side_tab(new);
        assert!(tab.panes[pane].id > removed.pane_id);
        assert!(tab.close_side_tab(new));
        assert_eq!(tab.active_browser, 1);
        assert!(tab.accepts(keep));
    }

    #[test]
    fn panorama_default_does_not_change_the_original_view_or_miller_chain() {
        let mut tab = Tab::new(local("/a"));
        tab.project_shell(Shell::Panorama);
        assert_eq!(tab.mode(), ViewMode::Grid);
        tab.set_mode(ViewMode::List);
        tab.project_shell(Shell::Classic);
        assert_eq!(tab.mode(), ViewMode::List);
        tab.set_mode(ViewMode::Grid);
        tab.project_shell(Shell::Panorama);
        assert_eq!(tab.mode(), ViewMode::List);
        tab.project_shell(Shell::Classic);
        assert_eq!(tab.mode(), ViewMode::Grid);
        tab.project_shell(Shell::Panorama);
        tab.set_mode(ViewMode::Columns);
        tab.expand_column(0, local("/a/b"));
        assert_eq!(tab.project_shell(Shell::Workset), 2..4);
        assert_eq!(tab.pane_indices(0), vec![0, 1]);
        assert_eq!(tab.pane_for_browser(2), 3);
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
        assert_eq!(tab.browser_for(0).navigation.history, vec![local("/a")]);
        assert_eq!(tab.browser().query, "right");
        assert_eq!(
            tab.browser().navigation.history,
            vec![local("/a"), local("/b"), local("/c")]
        );
        assert_eq!(tab.browser().sort, Sort::Size);
        tab.set_mode(ViewMode::Grid);
        assert!(tab.is_dual());
        assert_eq!(tab.mode_for(0), ViewMode::List);
        assert_eq!(tab.mode_for(1), ViewMode::Grid);
        tab.set_dual(false);
        assert_eq!(tab.visible_browsers(), [1]);
        assert_eq!(tab.panes.len(), 2);
        assert_eq!(tab.pane().location, local("/c"));
        assert_eq!(tab.browser().query, "right");
    }

    #[test]
    fn dual_pane_request_identity_survives_focus_and_collapse_but_not_navigation() {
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
        assert!(tab.accepts(left));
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
        assert_eq!(tab.panes.len(), 4);
        assert_eq!(tab.visible_browsers(), [1]);
        tab.set_dual(true);
        assert_eq!(tab.pane_indices(0).len(), 2);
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
        assert_eq!(
            restored.browser_for(1).navigation.history,
            tab.browser_for(1).navigation.history
        );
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
        assert_eq!(browsing.navigation.history.len(), 1);
        browsing.record(local("/b"));
        browsing.record(local("/c"));
        browsing.navigation.history_index = 0;
        browsing.record(local("/d"));
        assert_eq!(browsing.navigation.history, vec![local("/a"), local("/d")]);
        assert_eq!(browsing.navigation.history_index, 1);
    }
}
