pub mod categories;
pub mod closed_tabs;
pub mod directory_delivery;
pub mod directory_entries;
pub(crate) mod directory_projection;
pub mod dual_pane;
pub mod extensions;
pub(crate) mod file_trays;
pub mod interaction;
pub mod layout;
pub mod projection;
pub mod quick_jump;
pub mod remotes;
pub mod selection;
pub(crate) mod tab_transfer;
pub(crate) mod tags;
pub(crate) mod transfer_target;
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
    Dual,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Files,
    Storage,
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

pub struct Pane {
    pub id: u64,
    pub location: Location,
    pub browsing: dual_pane::Browsing,
    pub category_filter: Option<categories::Filter>,
    pub generation: u64,
    pub cancel: CancelToken,
    pub entries: Arc<directory_entries::DirectoryEntries>,
    pub projected: projection::Projection,
    pub projection_metadata: projection::ProjectionMetadata,
    pub(crate) projection_queue: directory_projection::ProjectionQueue,
    pub selection: Selection<EntryKey>,
    pub loading: LoadState,
    pub scroll: gpui_kit::UniformListScrollHandle,
    pub watcher_cancel: CancelToken,
    pub watching: bool,
    pub scroll_mode: ViewMode,
    pub scroll_columns: usize,
    pub scroll_pitch: f32,
    pub pending_anchor: Option<ScrollAnchor>,
    // Result tabs can show hidden outputs until navigation creates a new pane.
    pub reveal_hidden: bool,
    pub(crate) result_reveal: Option<transfer_target::ResultReveal>,
    directory_read_active: bool,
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
            browsing: dual_pane::Browsing::new(location.clone()),
            location,
            category_filter: None,
            generation: 0,
            cancel: CancelToken::new(),
            entries: Arc::default(),
            projected: Default::default(),
            projection_metadata: Default::default(),
            projection_queue: Default::default(),
            selection: Default::default(),
            loading: LoadState::Loading,
            scroll: gpui_kit::UniformListScrollHandle::new(),
            watcher_cancel: CancelToken::new(),
            watching: false,
            scroll_mode: ViewMode::List,
            scroll_columns: 1,
            scroll_pitch: 40.,
            pending_anchor: None,
            reveal_hidden: false,
            result_reveal: None,
            directory_read_active: false,
            watcher_refresh_pending: false,
        }
    }
    pub fn begin(&mut self, tab_id: u64) -> RequestKey {
        self.cancel.cancel();
        self.cancel = CancelToken::new();
        self.generation += 1;
        self.projection_queue.reset();
        self.loading = LoadState::Loading;
        self.directory_read_active = true;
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
        if self.selection.selected.is_empty() {
            return Vec::new();
        }
        self.entries
            .iter()
            .filter(|entry| self.selection.selected.contains(&entry.key))
            .cloned()
            .collect()
    }
    pub fn scroll_anchor(&self) -> Option<ScrollAnchor> {
        if let Some(anchor) = &self.pending_anchor {
            return Some(anchor.clone());
        }
        let offset = -f32::from(self.scroll.0.borrow().base_handle.offset().y);
        let row = (offset / self.scroll_pitch).floor().max(0.) as usize;
        let key = if self.scroll_mode == ViewMode::Grid {
            self.projected
                .keys
                .get(row * self.scroll_columns.max(1))?
                .clone()
        } else {
            self.projected
                .rows
                .iter()
                .skip(row)
                .find_map(|row| match row {
                    projection::Row::Entry(index) => Some(self.entries[*index].key.clone()),
                    _ => None,
                })?
        };
        Some(ScrollAnchor {
            key,
            offset: offset % self.scroll_pitch,
        })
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
        // 只在稳定投影上定位，枚举序中的同一文件可能在完全不同的行。
        let Some(anchor) = self.pending_anchor.take() else {
            return;
        };
        let row = if self.scroll_mode == ViewMode::Grid {
            self.projected
                .keys
                .iter()
                .position(|key| key == &anchor.key)
                .map(|index| index / self.scroll_columns.max(1))
        } else {
            self.projected.rows.iter().position(|row| matches!(row, projection::Row::Entry(index) if self.entries[*index].key == anchor.key))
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
    pub panes: Vec<Pane>,
    pub active_pane: usize,
    pub mode: ViewMode,
    pub next_pane_id: u64,
    pub show_checkboxes: bool,
    pub show_indices: bool,
}
impl Tab {
    pub fn new(location: Location) -> Self {
        let id = NEXT_TAB.fetch_add(1, Ordering::Relaxed);
        Self {
            id,
            panes: vec![Pane::new(1, location.clone())],
            active_pane: 0,
            mode: ViewMode::List,
            next_pane_id: 2,
            show_checkboxes: false,
            show_indices: false,
        }
    }
    pub fn pane(&self) -> &Pane {
        &self.panes[self.active_pane]
    }
    pub fn pane_mut(&mut self) -> &mut Pane {
        &mut self.panes[self.active_pane]
    }
    pub fn title(&self) -> String {
        location_title(
            &self.panes[if self.mode == ViewMode::Dual {
                self.active_pane
            } else {
                0
            }]
            .location,
        )
    }
    pub fn navigate(&mut self, location: Location, add_history: bool) {
        let pane = self.pane();
        let saved_location = pane.location.clone();
        let saved = SavedPane {
            selection: pane.selection.clone(),
            anchor: pane.scroll_anchor(),
        };
        let browser = self.browser_mut();
        browser.saved_panes.insert(saved_location, saved);
        if add_history {
            browser.record(location.clone());
        }
        let index = if self.mode == ViewMode::Dual {
            self.active_pane
        } else {
            0
        };
        let browsing = std::mem::replace(
            &mut self.panes[index].browsing,
            dual_pane::Browsing::new(location.clone()),
        );
        let mut pane = Pane::new(self.panes[index].id, location);
        pane.generation = self.panes[index].generation;
        if let Some(saved) = browsing.saved_panes.get(&pane.location) {
            pane.selection = saved.selection.clone();
            pane.pending_anchor = saved.anchor.clone();
        }
        pane.browsing = browsing;
        if self.mode == ViewMode::Dual {
            self.panes[index] = pane;
        } else {
            self.panes = vec![pane];
            self.active_pane = 0;
        }
    }
    pub fn expand_column(&mut self, parent: usize, location: Location) -> usize {
        self.panes.truncate(parent + 1);
        let id = self.next_pane_id;
        self.next_pane_id += 1;
        self.panes.push(Pane::new(id, location));
        self.active_pane = parent + 1;
        self.active_pane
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
        Location::Local(path) => path
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Macintosh HD".into()),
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
mod title_tests {
    use super::*;
    use aether_core::TagId;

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
