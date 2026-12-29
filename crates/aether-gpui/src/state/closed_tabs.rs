//! Lightweight, process-local history of tabs the user closed.
//!
//! Records keep only browsing intent (locations, view options, selection and
//! scroll anchors). Directory snapshots, projections, tasks, watchers and
//! native handles stay owned by the live tab and never enter this history.

use super::{
    Pane, ScrollAnchor, Selection, Tab, ViewMode,
    categories::Filter,
    dual_pane::{Browser, Browsing},
};
use aether_core::{CollectionId, EntryKey, Location};
use gpui_kit::Global;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Newest-first records retained per profile for this process only.
pub const CAPACITY: usize = 49;
static FALLBACK_LOCATION: Location = Location::Collection(CollectionId::Favorites);
static NEXT_RECORD: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq)]
pub struct ClosedAnchor {
    pub key: EntryKey,
    pub offset: f32,
}

#[derive(Clone, Debug)]
pub struct ClosedPane {
    pub location: Location,
    pub browser_index: usize,
    pub selection: Selection<EntryKey>,
    pub scroll_anchor: Option<ClosedAnchor>,
    pub category_filter: Option<Filter>,
    pub(crate) category_scope: Option<super::categories::Scope>,
}

#[derive(Clone, Debug)]
pub struct ClosedBrowser {
    pub mode: ViewMode,
    lane: usize,
    panorama_mode: Option<ViewMode>,
    pub browsing: Browsing,
    pub active_pane: usize,
    pub columns_offset: f32,
    pub table_offset: f32,
}

#[derive(Clone, Debug)]
pub struct ClosedTab {
    pub id: u64,
    pub(crate) group: Option<super::tab_groups::GroupRef>,
    pub home: bool,
    pub panes: Vec<ClosedPane>,
    pub browsers: Vec<ClosedBrowser>,
    pub active_browser: usize,
    layout: super::dual_pane::BrowserLayout,
}

impl ClosedTab {
    /// Snapshot a live tab without borrowing any directory or task state.
    pub fn capture(id: u64, tab: &Tab) -> Self {
        let panes = tab
            .panes
            .iter()
            .map(|pane| ClosedPane {
                location: pane.location.clone(),
                browser_index: pane.browser_index,
                selection: pane.selection.clone(),
                scroll_anchor: pane.scroll_anchor().map(|anchor| ClosedAnchor {
                    key: anchor.key,
                    offset: anchor.offset,
                }),
                category_filter: pane.category_filter,
                category_scope: pane.category_scope.clone(),
            })
            .collect();
        Self {
            id,
            group: tab.group.clone(),
            home: tab.home,
            panes,
            browsers: tab
                .browsers
                .iter()
                .enumerate()
                .map(|(index, browser)| ClosedBrowser {
                    mode: browser.mode,
                    lane: browser.lane,
                    panorama_mode: browser.panorama_mode,
                    browsing: browser.browsing.clone(),
                    active_pane: tab.pane_for_browser(index),
                    columns_offset: f32::from(browser.columns_scroll.offset().x),
                    table_offset: f32::from(browser.table_scroll.offset().x),
                })
                .collect(),
            active_browser: tab.active_browser,
            layout: tab.layout.clone(),
        }
    }

    pub fn location(&self) -> &Location {
        self.panes
            .first()
            .map_or(&FALLBACK_LOCATION, |pane| &pane.location)
    }

    /// Restore into a brand-new tab with fresh IDs, cancellation and generations.
    pub fn restore(&self) -> Tab {
        let primary = self.location().clone();
        let mut tab = Tab::new(primary);
        tab.group = self.group.clone();
        tab.home = self.home;
        let pane_count = self.panes.len().max(1);
        tab.panes = self
            .panes
            .iter()
            .enumerate()
            .map(|(index, saved)| {
                let mut pane = Pane::new(index as u64 + 1, saved.location.clone());
                pane.browser_index = saved
                    .browser_index
                    .min(self.browsers.len().saturating_sub(1));
                pane.selection = saved.selection.clone();
                pane.pending_anchor = saved.scroll_anchor.clone().map(|anchor| ScrollAnchor {
                    key: anchor.key,
                    offset: anchor.offset,
                });
                pane.category_filter = saved.category_filter;
                pane.category_scope = saved.category_scope.clone();
                pane
            })
            .collect();
        if tab.panes.is_empty() {
            tab.panes = vec![Pane::new(1, FALLBACK_LOCATION.clone())];
        }
        if !self.browsers.is_empty() {
            tab.browsers = self
                .browsers
                .iter()
                .enumerate()
                .map(|(index, saved)| {
                    let active = saved.active_pane.min(tab.panes.len() - 1);
                    let pane = if tab.panes[active].browser_index == index {
                        &tab.panes[active]
                    } else {
                        tab.panes
                            .iter()
                            .find(|pane| pane.browser_index == index)
                            .unwrap_or(&tab.panes[0])
                    };
                    let mut browser = Browser::new(pane.location.clone(), pane.id, saved.mode);
                    browser.lane = saved.lane;
                    browser.browsing = saved.browsing.clone();
                    browser.panorama_mode = saved.panorama_mode;
                    if browser.browsing.history.is_empty() {
                        browser.browsing.history.push(pane.location.clone());
                    }
                    browser.browsing.history_index = browser
                        .browsing
                        .history_index
                        .min(browser.browsing.history.len() - 1);
                    browser.columns_scroll.set_offset(gpui_kit::point(
                        gpui_kit::px(saved.columns_offset),
                        gpui_kit::px(0.),
                    ));
                    browser.table_scroll.set_offset(gpui_kit::point(
                        gpui_kit::px(saved.table_offset),
                        gpui_kit::px(0.),
                    ));
                    browser
                })
                .collect();
        }
        tab.active_browser = self.active_browser.min(tab.browsers.len() - 1);
        tab.layout = self.layout.clone();
        tab.next_pane_id = pane_count as u64 + 1;
        tab
    }
}

#[derive(Default)]
pub struct ClosedTabHistory {
    records: Vec<ClosedTab>,
}

impl ClosedTabHistory {
    pub fn records(&self) -> &[ClosedTab] {
        &self.records
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn record(&mut self, tab: &Tab) -> u64 {
        let id = NEXT_RECORD.fetch_add(1, Ordering::Relaxed);
        self.records.insert(0, ClosedTab::capture(id, tab));
        self.records.truncate(CAPACITY);
        id
    }

    /// Nothing is consumed unless an exact stable ID (or the newest record) is found.
    pub fn take(&mut self, id: Option<u64>) -> Option<ClosedTab> {
        let index = match id {
            Some(id) => self.records.iter().position(|record| record.id == id)?,
            None if !self.records.is_empty() => 0,
            None => return None,
        };
        Some(self.records.remove(index))
    }
}

/// Process-local owner, isolated by the profile data directory.
#[derive(Default)]
pub struct ClosedTabs {
    profiles: HashMap<PathBuf, ClosedTabHistory>,
}

impl Global for ClosedTabs {}

impl ClosedTabs {
    pub fn record(&mut self, profile: &Path, tab: &Tab) -> u64 {
        self.profiles
            .entry(profile.to_path_buf())
            .or_default()
            .record(tab)
    }

    pub fn records(&self, profile: &Path) -> &[ClosedTab] {
        self.profiles
            .get(profile)
            .map_or(&[], ClosedTabHistory::records)
    }

    pub fn len(&self, profile: &Path) -> usize {
        self.profiles.get(profile).map_or(0, ClosedTabHistory::len)
    }

    pub fn is_empty(&self, profile: &Path) -> bool {
        self.profiles
            .get(profile)
            .is_none_or(ClosedTabHistory::is_empty)
    }

    pub fn take(&mut self, profile: &Path, id: Option<u64>) -> Option<ClosedTab> {
        self.profiles.get_mut(profile)?.take(id)
    }
}

/// Native menu IDs must not collide with the tab/window menu's existing
/// single, destination (`100+`) or whole-window (`1000+`) action ranges.
pub const MENU_ACTION_BASE: i64 = 10_000;

pub fn menu_action(id: u64) -> Option<i64> {
    i64::try_from(id).ok()?.checked_add(MENU_ACTION_BASE)
}

pub fn parse_menu_action(action: i64) -> Option<u64> {
    let id = u64::try_from(action.checked_sub(MENU_ACTION_BASE)?).ok()?;
    (id > 0).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        LoadState,
        categories::Kind,
        projection::{Group, Sort},
    };
    use aether_core::{CollectionId, RequestKey};
    use std::path::PathBuf;

    fn location(path: &str) -> Location {
        Location::Local(PathBuf::from(path))
    }
    fn key(path: &str) -> EntryKey {
        EntryKey(location(path))
    }
    fn tab(path: &str) -> Tab {
        Tab::new(location(path))
    }

    #[test]
    fn home_survives_close_restore_and_navigation_replaces_it() {
        let mut source = tab("/work");
        source.home = true;
        let mut restored = ClosedTab::capture(1, &source).restore();
        assert!(restored.home);
        assert_eq!(restored.title(), "首页");
        restored.navigate(location("/work/project"), true);
        assert!(!restored.home);
        assert_eq!(restored.title(), "project");
    }

    fn full_tab() -> Tab {
        let mut tab = tab("/work/project");
        tab.set_mode(ViewMode::Columns);
        tab.browser_mut().query = "report".into();
        tab.browser_mut().sort = Sort::Size;
        tab.browser_mut().group = Group::Kind;
        tab.browser_mut().descending = true;
        tab.browser_mut().history = vec![
            location("/work"),
            location("/work/project"),
            location("/work/project/src"),
        ];
        tab.browser_mut().history_index = 0;
        tab.expand_column(0, location("/work/project/src"));
        tab.activate_pane(1);

        let root_key = key("/work/project/report.pdf");
        tab.panes[0]
            .selection
            .selected_mut()
            .insert(root_key.clone());
        tab.panes[0].selection.anchor = Some(root_key.clone());
        tab.panes[0].selection.focused = Some(root_key.clone());
        tab.panes[0].category_filter = Some(Filter::Kind(Kind::Pdf));
        tab.panes[0].pending_anchor = Some(ScrollAnchor {
            key: root_key,
            offset: 23.5,
        });

        let child_key = key("/work/project/src/main.rs");
        tab.panes[1]
            .selection
            .selected_mut()
            .insert(child_key.clone());
        tab.panes[1].selection.anchor = Some(child_key.clone());
        tab.panes[1].selection.focused = Some(child_key);
        tab.panes[1].pending_anchor = Some(ScrollAnchor {
            key: key("/work/project/src/lib.rs"),
            offset: 4.0,
        });
        tab
    }

    #[test]
    fn history_keeps_newest_first_and_caps_at_49() {
        let mut history = ClosedTabHistory::default();
        for index in 0..55 {
            history.record(&tab(&format!("/dir/{index:02}")));
        }
        assert_eq!(history.len(), CAPACITY);
        assert_eq!(history.records()[0].location(), &location("/dir/54"));
        assert_eq!(history.records()[48].location(), &location("/dir/06"));
        assert!(
            history
                .records()
                .windows(2)
                .all(|pair| pair[0].id > pair[1].id)
        );
    }

    #[test]
    fn every_close_is_kept_even_for_the_same_location() {
        let source = tab("/same");
        let mut history = ClosedTabHistory::default();
        let first = history.record(&source);
        let second = history.record(&source);
        assert_eq!(history.len(), 2);
        assert_ne!(first, second);
        assert_eq!(history.records()[0].id, second);
        assert_eq!(history.records()[1].id, first);
        assert_eq!(
            history.records()[0].location(),
            history.records()[1].location()
        );

        assert_eq!(history.take(None).map(|record| record.id), Some(second));
        assert_eq!(
            history.take(Some(first)).map(|record| record.id),
            Some(first)
        );
        assert!(history.is_empty());
    }

    #[test]
    fn take_uses_stable_id_not_menu_position() {
        let mut history = ClosedTabHistory::default();
        let oldest = history.record(&tab("/one"));
        let middle = history.record(&tab("/two"));
        let newest = history.record(&tab("/three"));

        let taken = history.take(Some(middle)).expect("stable middle record");
        assert_eq!(taken.id, middle);
        assert_eq!(taken.location(), &location("/two"));
        assert_eq!(
            history
                .records()
                .iter()
                .map(|record| record.id)
                .collect::<Vec<_>>(),
            vec![newest, oldest]
        );
        assert!(history.take(Some(middle)).is_none());
        assert!(history.take(None).is_some_and(|record| record.id == newest));
    }

    #[test]
    fn restore_starts_a_fresh_request_scope_and_keeps_no_directory_snapshot() {
        let source = full_tab();
        let old_tab_id = source.id;
        let old_key = RequestKey {
            tab_id: source.id,
            pane_id: source.panes[0].id,
            generation: 7,
        };
        let old_token = source.panes[0].cancel.clone();
        let old_token2 = source.panes[1].cancel.clone();

        let mut history = ClosedTabHistory::default();
        let id = history.record(&source);
        let restored = history.take(Some(id)).expect("record").restore();

        assert_ne!(restored.id, old_tab_id);
        old_token.cancel();
        old_token2.cancel();
        assert!(!restored.panes[0].cancel.is_cancelled());
        assert!(!restored.panes[1].cancel.is_cancelled());
        assert_eq!(restored.panes[0].generation, 0);
        assert!(!restored.accepts(old_key));
        assert!(
            restored
                .panes
                .iter()
                .all(|pane| pane.entries.is_empty() && pane.projected.keys.is_empty())
        );
        assert!(
            restored
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Loading && !pane.watching)
        );
    }

    #[test]
    fn restore_preserves_complete_browsing_state_and_missing_location() {
        let source = full_tab();
        let snapshot = ClosedTab::capture(9, &source);
        let restored = snapshot.restore();

        assert_eq!(restored.mode(), ViewMode::Columns);
        assert_eq!(restored.browser().query, "report");
        assert_eq!(restored.browser().sort, Sort::Size);
        assert_eq!(restored.browser().group, Group::Kind);
        assert!(restored.browser().descending);
        assert_eq!(restored.browser().history, source.browser().history);
        assert_eq!(restored.browser().history_index, 0);
        assert_eq!(restored.panes.len(), 2);
        assert_eq!(restored.active_pane(), 1);
        assert_eq!(restored.panes[0].location, location("/work/project"));
        assert_eq!(restored.panes[1].location, location("/work/project/src"));
        for (restored_pane, source_pane) in restored.panes.iter().zip(&source.panes) {
            assert_eq!(
                restored_pane.selection.selected,
                source_pane.selection.selected
            );
            assert_eq!(restored_pane.selection.anchor, source_pane.selection.anchor);
            assert_eq!(
                restored_pane.selection.focused,
                source_pane.selection.focused
            );
        }
        assert_eq!(
            restored.panes[0]
                .pending_anchor
                .as_ref()
                .map(|anchor| (anchor.key.clone(), anchor.offset)),
            Some((key("/work/project/report.pdf"), 23.5))
        );
        assert_eq!(
            restored.panes[1]
                .pending_anchor
                .as_ref()
                .map(|anchor| (anchor.key.clone(), anchor.offset)),
            Some((key("/work/project/src/lib.rs"), 4.0))
        );
        assert_eq!(
            restored.panes[0].category_filter,
            Some(Filter::Kind(Kind::Pdf))
        );
        assert_eq!(restored.next_pane_id, 3);

        let missing = tab("/definitely/missing/leaf");
        let restored = ClosedTab::capture(10, &missing).restore();
        assert_eq!(
            restored.pane().location,
            location("/definitely/missing/leaf")
        );
    }

    #[test]
    fn restore_clamps_malformed_snapshots_instead_of_guessing_locations() {
        let source = tab("/safe");
        let mut snapshot = ClosedTab::capture(11, &source);
        snapshot.active_browser = 99;
        snapshot.browsers[0].active_pane = 99;
        snapshot.browsers[0].browsing.history.clear();
        snapshot.browsers[0].browsing.history_index = 99;
        let restored = snapshot.restore();
        assert_eq!(restored.active_pane(), 0);
        assert_eq!(restored.browser().history, vec![location("/safe")]);
        assert_eq!(restored.browser().history_index, 0);
    }

    #[test]
    fn profiles_have_separate_histories_and_stable_ids() {
        let mut all = ClosedTabs::default();
        let first = Path::new("/profiles/first");
        let second = Path::new("/profiles/second");
        let first_id = all.record(first, &tab("/first/profile"));
        let second_id = all.record(second, &tab("/second/profile"));

        assert_eq!(all.len(first), 1);
        assert_eq!(all.len(second), 1);
        assert!(all.take(second, Some(first_id)).is_none());
        assert_eq!(all.len(second), 1);
        assert_eq!(
            all.records(first)[0].location(),
            &location("/first/profile")
        );
        assert_eq!(
            all.records(second)[0].location(),
            &location("/second/profile")
        );
        assert_eq!(all.take(first, Some(first_id)).unwrap().id, first_id);
        assert!(all.is_empty(first));
        assert_eq!(all.take(second, None).unwrap().id, second_id);
    }

    #[test]
    fn native_menu_actions_never_overlap_existing_ranges() {
        let action = menu_action(42).expect("representable");
        assert!(action >= MENU_ACTION_BASE);
        assert_eq!(parse_menu_action(action), Some(42));
        assert_eq!(parse_menu_action(1), None);
        assert_eq!(parse_menu_action(100), None);
        assert_eq!(parse_menu_action(1000), None);
        assert_eq!(parse_menu_action(MENU_ACTION_BASE), None);
        assert!(menu_action(u64::MAX).is_none());
    }

    #[test]
    fn empty_history_consumes_nothing() {
        let mut history = ClosedTabHistory::default();
        assert!(history.take(None).is_none());
        assert!(history.take(Some(1)).is_none());
        assert!(history.is_empty());
        let mut all = ClosedTabs::default();
        assert!(all.take(Path::new("/p"), None).is_none());
        assert!(all.records(Path::new("/p")).is_empty());
    }

    #[test]
    fn collections_are_recorded_as_single_locations() {
        let source = Tab::new(Location::Collection(CollectionId::Favorites));
        let mut history = ClosedTabHistory::default();
        let id = history.record(&source);
        let restored = history.take(Some(id)).unwrap().restore();
        assert_eq!(
            restored.pane().location,
            Location::Collection(CollectionId::Favorites)
        );
    }
}
