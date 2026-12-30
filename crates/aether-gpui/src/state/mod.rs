pub mod categories;
pub mod closed_tabs;
pub mod directory_delivery;
pub mod directory_entries;
pub(crate) mod directory_projection;
pub(crate) mod directory_sizes;
pub mod dual_pane;
pub mod extensions;
pub(crate) mod file_trays;
pub(crate) mod file_view;
pub(crate) mod filename_match;
pub mod interaction;
pub mod layout;
pub(crate) mod list_columns;
pub(crate) mod list_tree;
pub(crate) mod pane_layout;
pub(crate) mod path_suggestions;
pub mod projection;
pub mod quick_jump;
pub mod remotes;
pub mod selection;
pub(crate) mod selection_info;
pub(crate) mod tab_groups;
pub(crate) mod tab_transfer;
pub(crate) mod tags;
pub(crate) mod transfer_target;
pub(crate) mod typeahead;
pub(crate) mod view_zoom;

use aether_core::{CancelToken, CollectionId, EntryKey, FileEntry, Location, RequestKey};
use selection::Selection;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT_TAB: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    List,
    Grid,
    Columns,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Files,
    Storage,
    ExternalVolumes,
    History,
    Settings,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadState {
    Loading,
    Ready,
    Partial(String),
    Failed(String),
}

pub(crate) struct DirectoryVisit {
    pub origin: Option<std::path::PathBuf>,
}

pub struct Pane {
    pub id: u64,
    pub location: Location,
    pub browser_index: usize,
    pub category_filter: Option<categories::Filter>,
    pub(crate) category_scope: Option<categories::Scope>,
    pub access_denied: bool,
    pub generation: u64,
    pub cancel: CancelToken,
    pub entries: Arc<directory_entries::DirectoryEntries>,
    pub projected: projection::Projection,
    pub(crate) tree: list_tree::ListTree,
    pub projection_metadata: projection::ProjectionMetadata,
    pub(crate) projection_queue: directory_projection::ProjectionQueue,
    pub(crate) estimates: Option<directory_sizes::DirectoryEstimates>,
    pub selection: Selection<EntryKey>,
    selection_info: std::cell::RefCell<Option<std::rc::Rc<selection_info::SelectionInfo>>>,
    pub loading: LoadState,
    pub scroll: gpui_kit::UniformListScrollHandle,
    pub watcher_cancel: CancelToken,
    pub watching: bool,
    pub scroll_mode: ViewMode,
    pub scroll_columns: usize,
    pub scroll_pitch: f32,
    pub grid_metrics: layout::GridMetrics,
    pub grid_layout: Option<layout::GridLayout>,
    pub grouped_grid_scroll: gpui_kit::ListState,
    pub pending_anchor: Option<ScrollAnchor>,
    // Result tabs can show hidden outputs until navigation creates a new pane.
    pub reveal_hidden: bool,
    pub(crate) result_reveal: Option<transfer_target::ResultReveal>,
    directory_read_active: bool,
    pub(crate) visit_pending: Option<DirectoryVisit>,
    watcher_refresh_pending: bool,
}
#[derive(Clone, Debug)]
pub struct ScrollAnchor {
    pub key: EntryKey,
    pub offset: f32,
}
#[derive(Clone, Debug)]
pub struct SavedPane {
    selection: Selection<EntryKey>,
    anchor: Option<ScrollAnchor>,
}
impl Pane {
    pub fn new(id: u64, location: Location) -> Self {
        Self {
            id,
            browser_index: 0,
            location,
            category_filter: None,
            category_scope: None,
            access_denied: false,
            generation: 0,
            cancel: CancelToken::new(),
            entries: Arc::default(),
            projected: Default::default(),
            tree: Default::default(),
            projection_metadata: Default::default(),
            projection_queue: Default::default(),
            estimates: None,
            selection: Default::default(),
            selection_info: Default::default(),
            loading: LoadState::Loading,
            scroll: gpui_kit::UniformListScrollHandle::new(),
            watcher_cancel: CancelToken::new(),
            watching: false,
            scroll_mode: ViewMode::List,
            scroll_columns: 1,
            scroll_pitch: 40.,
            grid_metrics: Default::default(),
            grid_layout: None,
            grouped_grid_scroll: gpui_kit::ListState::new(
                0,
                gpui_kit::ListAlignment::Top,
                gpui_kit::px(320.),
            ),
            pending_anchor: None,
            reveal_hidden: false,
            result_reveal: None,
            directory_read_active: false,
            visit_pending: None,
            watcher_refresh_pending: false,
        }
    }
    pub fn begin(&mut self, tab_id: u64) -> RequestKey {
        self.cancel.cancel();
        self.cancel = CancelToken::new();
        self.generation += 1;
        self.projection_queue.reset();
        // 刷新先取消旧请求，保留当前可见快照，直到新目录交付。关闭开关才需要还原原始大小。
        self.estimates = None;
        self.loading = LoadState::Loading;
        self.directory_read_active = true;
        self.visit_pending = None;
        self.watcher_refresh_pending = false;
        let key = RequestKey {
            tab_id,
            pane_id: self.id,
            generation: self.generation,
        };
        if let Some(pending) = self.result_reveal.as_mut() {
            pending.key = key;
        }
        key
    }
    // 失效后同一路径可能挂上了另一块卷。旧事件与新订阅不能共用取消令牌。
    pub(crate) fn stop_watching(&mut self) {
        self.watcher_cancel.cancel();
        self.watcher_cancel = CancelToken::new();
        self.watching = false;
        self.watcher_refresh_pending = false;
    }
    /// Records a watcher invalidation without cancelling the current directory read.
    /// Returns true when the caller should wait for that read to finish.
    pub fn defer_watcher_refresh(&mut self) -> bool {
        if !self.directory_read_active {
            return false;
        }
        self.watcher_refresh_pending = true;
        true
    }
    /// Marks the active read finished and returns whether one trailing refresh is required.
    pub fn finish_directory_read(&mut self) -> bool {
        self.directory_read_active = false;
        std::mem::take(&mut self.watcher_refresh_pending)
    }
    pub fn selected_entries(&self) -> Vec<FileEntry> {
        if self.selection.targets().is_empty() {
            return Vec::new();
        }
        let info = self.selection_info();
        info.indices
            .iter()
            .map(|&i| self.entries[i].clone())
            .collect()
    }
    pub fn scroll_anchor(&self) -> Option<ScrollAnchor> {
        if let Some(anchor) = &self.pending_anchor {
            return Some(anchor.clone());
        }
        let offset = -f32::from(self.scroll_offset().y);
        if self.uses_grouped_grid() {
            let layout = self.grid_layout.as_ref()?;
            let row = layout.row_at_offset(offset);
            let index = layout.first_item_at(row)?;
            return Some(ScrollAnchor {
                key: self.projected.keys.get(index)?.clone(),
                offset: offset - layout.tops[layout.positions[index].row],
            });
        }
        let row = (offset / self.scroll_pitch).floor().max(0.) as usize;
        let key = if self.scroll_mode == ViewMode::Grid {
            self.projected
                .keys
                .get(row * self.scroll_columns.max(1))?
                .clone()
        } else {
            (row..self.list_len()).find_map(|i| self.list_entry(i).map(|e| e.key.clone()))?
        };
        Some(ScrollAnchor {
            key,
            offset: offset % self.scroll_pitch,
        })
    }
    pub(crate) fn set_projection(&mut self, projected: projection::Projection) {
        if self.scroll_mode == ViewMode::Grid && self.pending_anchor.is_none() {
            self.pending_anchor = self.scroll_anchor();
        }
        self.tree.roots.align(&self.entries, &projected.indices);
        self.projected = projected;
        self.grid_layout = None;
    }

    pub fn uses_grouped_grid(&self) -> bool {
        self.scroll_mode == ViewMode::Grid
            && self
                .grid_layout
                .as_ref()
                .is_some_and(|layout| layout.grouped)
    }

    pub fn scroll_viewport(&self) -> gpui_kit::Bounds<gpui_kit::Pixels> {
        if self.uses_grouped_grid() {
            self.grouped_grid_scroll.viewport_bounds()
        } else {
            self.scroll.0.borrow().base_handle.bounds()
        }
    }

    pub fn scroll_offset(&self) -> gpui_kit::Point<gpui_kit::Pixels> {
        if self.uses_grouped_grid() {
            let position = self.grouped_grid_scroll.logical_scroll_top();
            let layout = self.grid_layout.as_ref().unwrap();
            let top = layout
                .tops
                .get(position.item_ix)
                .copied()
                .unwrap_or(layout.height);
            gpui_kit::point(
                gpui_kit::px(0.),
                -(gpui_kit::px(top) + position.offset_in_item),
            )
        } else {
            self.scroll.0.borrow().base_handle.offset()
        }
    }

    pub fn set_scroll_offset(&self, offset: gpui_kit::Point<gpui_kit::Pixels>) {
        if self.uses_grouped_grid() {
            let layout = self.grid_layout.as_ref().unwrap();
            let maximum = (layout.height - f32::from(self.scroll_viewport().size.height)).max(0.);
            let offset = (-f32::from(offset.y)).clamp(0., maximum);
            let row = layout.row_at_offset(offset);
            self.grouped_grid_scroll.scroll_to(gpui_kit::ListOffset {
                item_ix: row,
                offset_in_item: gpui_kit::px(offset - layout.tops.get(row).copied().unwrap_or(0.)),
            });
        } else {
            let scroll = self.scroll.0.borrow();
            scroll.base_handle.set_offset(gpui_kit::point(
                offset.x,
                offset
                    .y
                    .min(gpui_kit::px(0.))
                    .max(-scroll.base_handle.max_offset().y),
            ));
        }
    }

    pub fn prepare_grid(&mut self, metrics: layout::GridMetrics, header_height: f32) {
        let changed = self.grid_metrics != metrics
            || self
                .grid_layout
                .as_ref()
                .is_none_or(|layout| layout.header_height != header_height);
        if changed && self.pending_anchor.is_none() && !self.directory_read_active {
            self.pending_anchor = self.scroll_anchor().map(|mut anchor| {
                anchor.offset = 0.;
                anchor
            });
        }
        if changed {
            self.grid_layout = Some(layout::GridLayout::new(
                &self.projected.rows,
                metrics,
                header_height,
            ));
            self.grouped_grid_scroll
                .reset(self.grid_layout.as_ref().unwrap().rows.len());
        }
        self.grid_metrics = metrics;
        self.prepare_scroll(ViewMode::Grid, metrics.columns, metrics.pitch());
    }
    pub fn prepare_scroll(&mut self, mode: ViewMode, columns: usize, pitch: f32) {
        let changed = self.scroll_mode != mode
            || self.scroll_columns != columns
            || self.scroll_pitch != pitch;
        if changed && self.pending_anchor.is_none() && !self.directory_read_active {
            self.pending_anchor = self.scroll_anchor().map(|mut anchor| {
                anchor.offset = 0.;
                anchor
            });
        }
        self.scroll_mode = mode;
        self.scroll_columns = columns;
        self.scroll_pitch = pitch;
        if self.pending_anchor.is_some() {
            if !self.directory_read_active {
                self.restore_scroll_anchor();
            }
        } else if changed {
            self.scroll
                .0
                .borrow()
                .base_handle
                .set_offset(gpui_kit::point(gpui_kit::px(0.), gpui_kit::px(0.)));
        }
    }

    pub(crate) fn restore_scroll_anchor(&mut self) {
        if self.scroll_mode == ViewMode::Grid && self.grid_layout.is_none() {
            return;
        }
        // 只在稳定投影上定位，枚举序中的同一文件可能在完全不同的行。
        let Some(anchor) = self.pending_anchor.take() else {
            return;
        };
        if self.uses_grouped_grid() {
            if let Some(index) = self
                .projected
                .keys
                .iter()
                .position(|key| key == &anchor.key)
            {
                let layout = self.grid_layout.as_ref().unwrap();
                let row = layout.positions[index].row;
                let offset = (layout.tops[row] + anchor.offset).max(0.);
                let top_row = layout.row_at_offset(offset);
                self.grouped_grid_scroll.scroll_to(gpui_kit::ListOffset {
                    item_ix: top_row,
                    offset_in_item: gpui_kit::px(offset - layout.tops[top_row]),
                });
            }
            return;
        }
        let row = if self.scroll_mode == ViewMode::Grid {
            self.projected
                .keys
                .iter()
                .position(|key| key == &anchor.key)
                .map(|index| index / self.scroll_columns.max(1))
        } else {
            self.list_position(&anchor.key)
        };
        if let Some(row) = row {
            self.scroll
                .0
                .borrow()
                .base_handle
                .set_offset(gpui_kit::point(
                    gpui_kit::px(0.),
                    gpui_kit::px(-(row as f32 * self.scroll_pitch + anchor.offset)),
                ));
        }
    }
}
impl Drop for Pane {
    fn drop(&mut self) {
        self.cancel.cancel();
        self.watcher_cancel.cancel();
    }
}

pub struct Tab {
    pub id: u64,
    pub(crate) group: Option<tab_groups::GroupRef>,
    pub home: bool,
    pub panes: Vec<Pane>,
    pub browsers: Vec<dual_pane::Browser>,
    pub active_browser: usize,
    pub(crate) layout: dual_pane::BrowserLayout,
    pub next_pane_id: u64,
    pub show_checkboxes: bool,
    pub show_indices: bool,
}
impl Tab {
    pub fn new(location: Location) -> Self {
        let id = NEXT_TAB.fetch_add(1, Ordering::Relaxed);
        Self {
            id,
            group: None,
            home: false,
            panes: vec![Pane::new(1, location.clone())],
            browsers: vec![dual_pane::Browser::new(location, 1, ViewMode::List)],
            active_browser: 0,
            layout: Default::default(),
            next_pane_id: 2,
            show_checkboxes: false,
            show_indices: false,
        }
    }
    pub fn pane(&self) -> &Pane {
        &self.panes[self.active_pane()]
    }
    pub fn pane_mut(&mut self) -> &mut Pane {
        let index = self.active_pane();
        &mut self.panes[index]
    }
    pub fn title(&self) -> String {
        if self.home {
            return "首页".into();
        }
        location_title(
            &self.panes[if self.browsers.len() > 1 {
                self.active_pane()
            } else {
                0
            }]
            .location,
        )
    }
    pub fn navigate(&mut self, location: Location, add_history: bool) {
        self.home = false;
        let pane = self.pane();
        let saved_location = pane.location.clone();
        let saved = SavedPane {
            selection: pane.selection.clone(),
            anchor: pane.scroll_anchor(),
        };
        let browser = self.browser_mut();
        browser.saved_panes.insert(saved_location, saved);
        if !browser.sort.supported(&location) {
            browser.sort = projection::Sort::Name;
            browser.descending = false;
        }
        if !browser.group.supported(&location) {
            browser.group = projection::Group::None;
        }
        if add_history {
            browser.record(location.clone());
        }
        let index = self.active_pane();
        let mut pane = Pane::new(self.panes[index].id, location);
        pane.browser_index = self.active_browser;
        pane.generation = self.panes[index].generation;
        if let Some(saved) = self.browser().saved_panes.get(&pane.location) {
            pane.selection = saved.selection.clone();
            pane.pending_anchor = saved.anchor.clone();
        }
        self.panes[index] = pane;
        self.retain_current_browser_pane();
    }
    pub fn expand_column(&mut self, parent: usize, location: Location) -> usize {
        let browser = self.panes[parent].browser_index;
        let parent_id = self.panes[parent].id;
        let mut past_parent = false;
        self.panes.retain(|pane| {
            if pane.browser_index != browser {
                return true;
            }
            let keep = !past_parent;
            past_parent |= pane.id == parent_id;
            keep
        });
        let id = self.next_pane_id;
        self.next_pane_id += 1;
        let mut pane = Pane::new(id, location);
        pane.browser_index = browser;
        self.panes.push(pane);
        self.browsers[browser].active_pane = id;
        self.active_browser = browser;
        self.active_pane()
    }
    pub fn accepts(&self, key: RequestKey) -> bool {
        self.id == key.tab_id
            && self
                .panes
                .iter()
                .any(|p| p.id == key.pane_id && p.generation == key.generation)
    }
}
pub fn location_title(location: &Location) -> String {
    match location {
        Location::Snapshot(item) => item.name().into(),
        Location::Local(path) => {
            #[cfg(windows)]
            if let Some(label) = aether_platform::volumes::drive_root_label(path) {
                return label;
            }
            #[cfg(target_os = "macos")]
            if path == std::path::Path::new("/") {
                return "Macintosh HD".into();
            }
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        }
        Location::Collection(CollectionId::Favorites) => "收藏".into(),
        Location::Collection(CollectionId::Recent) => "最近使用".into(),
        Location::Collection(CollectionId::Tag(tag)) => tags::TAG_COLORS
            .iter()
            .find(|color| color.id == tag.0)
            .map_or_else(|| tag.0.clone(), |color| color.zh.to_owned()),
        Location::Remote { path, .. } => path
            .rsplit('/')
            .find(|x| !x.is_empty())
            .unwrap_or("/")
            .to_owned(),
    }
}

#[cfg(test)]
#[test]
fn watch_reset_cancels_the_old_binding_and_discards_its_trailing_refresh() {
    let mut pane = Pane::new(1, Location::Local("old-root".into()));
    pane.begin(1);
    pane.watching = true;
    let old = pane.watcher_cancel.clone();
    assert!(pane.defer_watcher_refresh());
    pane.stop_watching();
    assert!(old.is_cancelled());
    assert!(!pane.watching && !pane.watcher_cancel.is_cancelled());
    assert!(!pane.finish_directory_read());
    assert!(!pane.cancel.is_cancelled());
}

#[cfg(test)]
mod title_tests {
    use super::*;
    use aether_core::TagId;

    #[cfg(windows)]
    #[test]
    fn drive_root_titles_are_shared_by_tabs_and_directory_views() {
        for (path, name) in [(r"C:\", "C:"), (r"D:\", "D:"), (r"D:\Work", "Work")] {
            let location = Location::Local(path.into());
            assert_eq!(location_title(&location), name);
            assert_eq!(Tab::new(location).title(), name);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_keeps_its_root_title() {
        assert_eq!(location_title(&Location::Local("/".into())), "Macintosh HD");
    }

    #[test]
    fn tag_locations_and_tabs_use_display_names_without_changing_custom_tags() {
        for (id, title) in [
            ("tag-red", "红色"),
            ("tag-orange", "橙色"),
            ("tag-yellow", "黄色"),
            ("tag-green", "绿色"),
            ("tag-blue", "蓝色"),
            ("tag-purple", "紫色"),
            ("tag-gray", "灰色"),
            ("Project A", "Project A"),
            ("旅行", "旅行"),
            ("tag-red-custom", "tag-red-custom"),
        ] {
            let location = Location::Collection(CollectionId::Tag(TagId(id.into())));
            assert_eq!(location_title(&location), title);
            assert_eq!(Tab::new(location.clone()).title(), title);
            assert_eq!(
                location,
                Location::Collection(CollectionId::Tag(TagId(id.into())))
            );
        }
    }
}
