use crate::{
    app::{Dialog, Explorer},
    state::{Page, Pane, directory_entries::DirectoryEntries, selection_info::SelectionInfo},
    views::icon,
};
use aether_core::{
    CollectionId, ConflictStrategy, EntryKey, FileEntry, Location, operations::FileOperation,
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};
mod directory_open;
mod tree;

#[derive(Clone)]
pub struct FileDrag {
    source: EntityId,
    items: DragItems,
}

#[derive(Clone)]
enum DragItems {
    Single(Option<(PathBuf, bool)>),
    Selected(Arc<DirectoryEntries>, Rc<SelectionInfo>),
}

impl DragItems {
    fn capture(pane: &Pane, entry: &FileEntry) -> Self {
        if pane.selection.selected.contains(&entry.key) {
            Self::Selected(pane.entries.clone(), pane.selection_info())
        } else {
            Self::Single(
                entry
                    .capabilities
                    .copy
                    .then(|| (entry.path.clone(), entry.is_dir)),
            )
        }
    }

    fn count(&self) -> usize {
        match self {
            Self::Single(item) => usize::from(item.is_some()),
            Self::Selected(_, info) => info.copy_count,
        }
    }

    // 起拖只需数量。跨窗放下或系统索取文件时，才从同一份快照复制路径。
    fn paths(&self) -> Box<dyn Iterator<Item = (PathBuf, bool)> + '_> {
        match self {
            Self::Single(item) => Box::new(item.iter().cloned()),
            Self::Selected(entries, info) => Box::new(info.indices.iter().filter_map(|&index| {
                let entry = &entries[index];
                entry
                    .capabilities
                    .copy
                    .then(|| (entry.path.clone(), entry.is_dir))
            })),
        }
    }
}

impl FileDrag {
    pub(super) fn badge(
        &self,
        _: Point<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Entity<DragBadge> {
        cx.new(|_| DragBadge(format!("{} items", self.items.count())))
    }

    pub(super) fn external(&self, _: &mut Window, _: &mut App) -> Option<ExternalDragPayload> {
        Some(ExternalDragPayload::Files(FileDragPaths::new(
            self.items.paths(),
        )))
    }
}
pub struct DragBadge(pub String);
impl Render for DragBadge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_4()
            .py_2()
            .rounded(px(16.))
            .bg(color(ColorRole::PRIMARY_CONTAINER))
            .text_color(color(ColorRole::ON_PRIMARY_CONTAINER))
            .flex()
            .items_center()
            .gap_2()
            .child(icon("folder"))
            .child(self.0.clone())
    }
}
type RowBounds = Rc<RefCell<HashMap<(u64, EntryKey), Bounds<Pixels>>>>;

#[derive(Default)]
pub struct PointerState {
    directory_click_generation: u64,
    pub rows: RowBounds,
    pub context_target: crate::views::file_actions::FileActionTarget,
    pub context_press: u64,
    pub panes: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    pub marquee: Option<Marquee>,
    pub pending_drop: Option<(Vec<PathBuf>, PathBuf)>,
    pub viewport: Rc<RefCell<Bounds<Pixels>>>,
    pub zoom_scroll: crate::state::view_zoom::WheelZoom,
}
pub struct Marquee {
    pub start: Point<Pixels>,
    pub end: Point<Pixels>,
    pub base: Arc<HashSet<EntryKey>>,
    pub pane: usize,
    pub content_start: Point<Pixels>,
}
impl Marquee {
    pub fn bounds(&self) -> Bounds<Pixels> {
        Bounds::from_corners(
            point(self.start.x.min(self.end.x), self.start.y.min(self.end.y)),
            point(self.start.x.max(self.end.x), self.start.y.max(self.end.y)),
        )
    }
}
impl Explorer {
    pub fn drag_files(&self, pane_index: usize, entry: &FileEntry, cx: &Context<Self>) -> FileDrag {
        let pane = &self.tab().panes[pane_index];
        FileDrag {
            source: cx.entity_id(),
            items: DragItems::capture(pane, entry),
        }
    }
    pub fn receive_file_drop(
        &mut self,
        drag: &FileDrag,
        target: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = target.or_else(|| self.local_directory()) else {
            return;
        };
        let sources = drag.items.paths().map(|(path, _)| path).collect::<Vec<_>>();
        if sources.is_empty() {
            return;
        }
        let modifiers = window.modifiers();
        let intent = file_drop_intent(
            drag.source != cx.entity_id(),
            self.settings.string("crossWindowDropDefault"),
            modifiers,
            cfg!(windows),
        );
        self.conflict = ConflictStrategy::Abort;
        match intent {
            crate::state::interaction::DropIntent::Copy => self.prepare(
                FileOperation::Copy {
                    sources,
                    target_dir: target,
                },
                window,
                cx,
            ),
            crate::state::interaction::DropIntent::Move => self.prepare(
                FileOperation::Move {
                    sources,
                    target_dir: target,
                },
                window,
                cx,
            ),
            crate::state::interaction::DropIntent::Ask => {
                self.pointer.pending_drop = Some((sources, target));
                self.dialog = Some(Dialog::DropChoice);
                cx.notify();
            }
        }
    }
    pub fn complete_drop(&mut self, moving: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((sources, target_dir)) = self.pointer.pending_drop.take() {
            self.prepare(
                if moving {
                    FileOperation::Move {
                        sources,
                        target_dir,
                    }
                } else {
                    FileOperation::Copy {
                        sources,
                        target_dir,
                    }
                },
                window,
                cx,
            );
        }
    }
    pub fn begin_marquee(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let pane = self
            .pointer
            .panes
            .borrow()
            .iter()
            .find_map(|(index, bounds)| bounds.contains(&event.position).then_some(*index))
            .or_else(|| {
                self.tab().panes.iter().position(|pane| {
                    self.tab().visible_browsers().contains(&pane.browser_index)
                        && pane.scroll_viewport().contains(&event.position)
                })
            })
            .unwrap_or(self.tab().active_pane());
        self.activate_file_pane(pane, window, cx);
        let state = self.tab().pane();
        let content_start = event.position - state.scroll_viewport().origin - state.scroll_offset();
        let base = if event.modifiers.secondary(cx) || event.modifiers.shift {
            self.tab().pane().selection.selected.clone()
        } else {
            Arc::default()
        };
        if !self.settings.bool("listCheckboxes") || self.tab().pane().selection.selected.is_empty()
        {
            self.tab_mut()
                .pane_mut()
                .selection
                .replace_selection(base.clone());
        }
        self.tab_mut().pane_mut().tree.focus = None;
        self.pointer.marquee = Some(Marquee {
            start: event.position,
            end: event.position,
            base,
            pane,
            content_start,
        });
        self.focus.focus(window, cx);
        cx.notify();
    }
    pub fn update_marquee(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(marquee) = self.pointer.marquee.as_mut() else {
            return;
        };
        if !event.dragging() {
            return;
        }
        if marquee.start == marquee.end && (event.position - marquee.start).magnitude() < 3. {
            return;
        }
        marquee.end = event.position;
        let content_start = marquee.content_start;
        let mut selected = (*marquee.base).clone();
        let pane = marquee.pane;
        let state = &self.tab().panes[pane];
        let viewport = state.scroll_viewport();
        let mut offset = state.scroll_offset();
        if event.position.y > viewport.bottom() - px(20.) {
            offset.y -= px(24.);
        }
        if event.position.y < viewport.top() + px(20.) {
            offset.y += px(24.);
        }
        state.set_scroll_offset(offset);
        let offset = state.scroll_offset();
        let end = event.position - viewport.origin - offset;
        let bounds = Bounds::from_corners(
            point(content_start.x.min(end.x), content_start.y.min(end.y)),
            point(content_start.x.max(end.x), content_start.y.max(end.y)),
        );
        if self.tab().mode_for(pane) == crate::state::ViewMode::Grid {
            let metrics = state.grid_metrics;
            let columns = metrics.columns.max(1);
            let (width, height, gap) = (metrics.width, metrics.height, metrics.gap);
            for (index, key) in state.projected.keys.iter().enumerate() {
                let (column, top) = state.grid_layout.as_ref().map_or_else(
                    || (index % columns, (index / columns) as f32 * metrics.pitch()),
                    |layout| {
                        let position = layout.positions[index];
                        (position.column, layout.tops[position.row])
                    },
                );
                let row = Bounds::new(
                    point(px(metrics.inset + column as f32 * (width + gap)), px(top)),
                    size(px(width), px(height)),
                );
                if bounds.intersects(&row) {
                    selected.insert(key.clone());
                }
            }
        } else {
            let pitch = self.row_pitch_for(pane);
            let start = (f32::from(bounds.top()) / pitch).floor().max(0.) as usize;
            let end = (f32::from(bounds.bottom()) / pitch).ceil().max(0.) as usize;
            for index in start..end.min(state.list_len()) {
                let Some(crate::state::list_tree::Line::Root(slot)) = state.line(index) else {
                    continue;
                };
                let crate::state::projection::Row::Entry(entry) = &state.projected.rows[slot]
                else {
                    continue;
                };
                let row = Bounds::new(
                    point(px(0.), px(index as f32 * pitch)),
                    size(viewport.size.width, px(pitch)),
                );
                if bounds.intersects(&row) {
                    selected.insert(state.entries[*entry].key.clone());
                }
            }
        }
        if let Some(pane) = self.tab_mut().panes.get_mut(pane) {
            pane.selection.replace_selection(Arc::new(selected));
        }
        cx.notify();
    }
    pub fn end_marquee(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pointer.marquee.take().is_some() {
            self.load_preview(window, cx);
            cx.notify();
        }
    }
    pub(crate) fn cancel_file_resize(&mut self, cx: &mut Context<Self>) -> bool {
        if self.assets.pane_resize.take().is_none()
            && self.assets.column_resize.is_none()
            && self.assets.list_column_resize.is_none()
        {
            return false;
        }
        self.assets.column_resize = None;
        self.assets.column_width_preview = None;
        self.assets.list_column_resize = None;
        cx.notify();
        true
    }
    /// This is the file-pane key handler. The input widgets have their own
    /// focus handles, so typing/editing can never enter this selection path.
    pub fn handle_file_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::Files || !self.focus.is_focused(window) || self.dialog.is_some() {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "escape" && self.cancel_file_resize(cx) {
            cx.stop_propagation();
            return;
        }
        let modifiers = event.keystroke.modifiers;
        if modifiers.alt
            || modifiers.function
            || !zoom_modifiers(modifiers, cx.platform_info().is_mac())
        {
            return;
        }
        if let Some(steps) = crate::state::view_zoom::key_step(key, modifiers.shift) {
            self.pointer.zoom_scroll.reset();
            self.step_view_zoom(self.tab().mode(), steps, cx);
            cx.stop_propagation();
            return;
        }
        if modifiers.secondary(cx) {
            return;
        }
        if self.handle_tree_key(key, modifiers.shift, window, cx) {
            cx.stop_propagation();
            return;
        }
        let pane = self.tab().pane();
        let current = pane.selection.focused.as_ref().and_then(|key| {
            pane.projected
                .keys
                .iter()
                .position(|candidate| candidate == key)
        });
        let index = match key {
            "up" | "left" | "down" | "right" | "home" | "end" => {
                self.typeahead.clear();
                let pane = self.tab().pane();
                if pane.uses_grouped_grid() {
                    pane.grid_layout
                        .as_ref()
                        .unwrap()
                        .navigation_index(current, key)
                } else {
                    let columns = if self.tab().mode() == crate::state::ViewMode::Grid {
                        pane.scroll_columns.max(1)
                    } else {
                        1
                    };
                    crate::views::shortcut_rules::navigation_index(
                        current,
                        pane.projected.keys.len(),
                        columns,
                        key,
                    )
                }
            }
            _ if key.chars().count() == 1 && key.chars().all(char::is_alphanumeric) => {
                let scope = (self.tab().id, pane.id, pane.generation);
                let cycling = self.typeahead.push(scope, key, std::time::Instant::now());
                let pane = self.tab().pane();
                pane.entries.typeahead_index(
                    &pane.projected.indices,
                    current,
                    self.typeahead.prefix(),
                    cycling,
                )
            }
            _ => return,
        };
        if let Some(index) = index {
            let pane = self.tab_mut().pane_mut();
            if let Some(key) = pane.projected.keys.get(index).cloned() {
                pane.tree.focus = None;
                pane.selection
                    .click(key, &pane.projected.keys, false, modifiers.shift);
                self.scroll_focused_into_view();
                self.load_preview(window, cx);
                cx.notify();
            }
        }
        cx.stop_propagation();
    }
    pub fn default_location(&self) -> Location {
        if self.settings.string("defaultHomePath") == "aether://home" {
            return Location::Local(self.paths.home.clone());
        }
        self.settings
            .local_path("defaultHomePath")
            .map(Location::Local)
            .unwrap_or(Location::Collection(CollectionId::Favorites))
    }
    pub fn new_default(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let location = self.default_location();
        if self.settings.bool("enableMultiWindow") {
            let open = if self.settings.string("defaultHomePath") == "aether://home" {
                crate::app::open_home_window
            } else {
                crate::app::open_window
            };
            if let Err(e) = open(self.services.clone(), self.paths.clone(), location, cx) {
                self.error = Some(crate::i18n::display_error(e));
                cx.notify();
            }
        } else {
            self.path_editing = false;
            self.new_tab(location, window, cx);
            if self.settings.string("defaultHomePath") == "aether://home" {
                self.show_home(window, cx);
            } else {
                self.focus.focus(window, cx);
            }
        }
    }
    pub fn request_quit(&mut self, cx: &mut Context<Self>) {
        if crate::views::native::active_tasks(&self.services)
            || self.settings_saving
            || self.settings_dirty
            || self.dialog.is_some()
        {
            self.dialog = Some(Dialog::QuitConfirm);
            cx.notify();
        } else {
            crate::views::native::quit_after_cleanup(cx);
        }
    }
    pub(super) fn try_finish_quit(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.quit_when_idle
            || self.settings_saving
            || crate::views::native::active_tasks(&self.services)
        {
            return false;
        }
        self.quit_when_idle = false;
        crate::views::native::quit_after_cleanup(cx);
        true
    }
    pub fn cancel_tasks_then_quit(&mut self, cx: &mut Context<Self>) {
        self.services.tasks.cancel_all();
        let _ = self.services.task_events.send(());
        self.quit_when_idle = true;
        self.dialog = None;
        self.show_notice(
            self.t(
                "正在停止任务，完成后退出…",
                "Stopping tasks, then quitting…",
            ),
            cx,
        );
        cx.notify();
    }
    pub fn clear_recent_entries(&mut self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.clear_recents().map_err(crate::i18n::UiError::from),
            |this, result, cx| match result {
                Ok(()) => {
                    if this.page == Page::Home {
                        this.refresh_home_recents(cx);
                    } else {
                        this.load_active(cx);
                    }
                }
                Err(e) => this.error = Some(e),
            },
            cx,
        );
    }
    pub fn remember_recent(&self, location: Location, cx: &mut Context<Self>) {
        self.remember_visit(location, None, cx);
    }
    pub(crate) fn remember_visit(
        &self,
        location: Location,
        origin: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let store = self.services.store.clone();
        self.job(
            move || {
                store
                    .record_visit(&location, origin.as_deref())
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, cx| {
                if let Err(e) = result {
                    this.error = Some(e)
                } else if this.page == Page::Home {
                    this.refresh_home_recents(cx);
                }
            },
            cx,
        );
    }
    pub fn open_history(&mut self, cx: &mut Context<Self>) {
        self.page = Page::History;
        self.refresh_history(cx);
    }
}

// Windows 的 Ctrl 拖放始终复制，不能把跨窗的默认复制反转成移动。
fn file_drop_intent(
    cross_window: bool,
    preference: &str,
    modifiers: Modifiers,
    windows: bool,
) -> crate::state::interaction::DropIntent {
    crate::state::interaction::drop_intent(
        cross_window,
        preference,
        modifiers.alt || (windows && modifiers.control),
        !windows && modifiers.platform,
        modifiers.shift,
    )
}

// GPUI 在 Windows 上把 Win 键记作 platform；缩放只接受 Ctrl 或无主修饰键。
pub(super) fn zoom_modifiers(modifiers: Modifiers, mac: bool) -> bool {
    if mac {
        !modifiers.control
    } else {
        !modifiers.platform
    }
}

#[cfg(test)]
mod tests {
    use super::{Arc, DragItems, FileEntry, Location, Pane, Rc};

    #[test]
    fn windows_ctrl_drag_always_copies_and_win_does_not_toggle_move() {
        use crate::state::interaction::DropIntent::{Ask, Copy, Move};
        use gpui_kit::Modifiers;
        for preference in ["ask", "copy", "move"] {
            assert_eq!(
                super::file_drop_intent(true, preference, Modifiers::control(), true),
                Copy
            );
        }
        assert_eq!(
            super::file_drop_intent(false, "move", Modifiers::control(), true),
            Copy
        );
        assert_eq!(
            super::file_drop_intent(true, "ask", Modifiers::windows(), true),
            Ask
        );
        assert_eq!(
            super::file_drop_intent(true, "copy", Modifiers::command(), false),
            Move
        );
    }

    #[test]
    fn zoom_keeps_the_other_platform_key_out_of_the_file_handler() {
        use gpui_kit::Modifiers;
        for mac in [false, true] {
            assert!(super::zoom_modifiers(Modifiers::none(), mac));
            assert_eq!(super::zoom_modifiers(Modifiers::control(), mac), !mac);
            assert_eq!(super::zoom_modifiers(Modifiers::command(), mac), mac);
            assert!(!super::zoom_modifiers(
                Modifiers {
                    control: true,
                    platform: true,
                    ..Default::default()
                },
                mac
            ));
        }
    }

    #[test]
    fn drag_keeps_copyable_paths_and_directory_flags_from_the_originating_selection() {
        let path = std::env::current_exe().unwrap();
        let dir = path.parent().unwrap();
        let mut pane = Pane::new(1, Location::Local(dir.to_owned()));
        let first = FileEntry::from_path(&path).unwrap();
        let second = FileEntry::from_path(dir).unwrap();
        let mut blocked = FileEntry::from_path(dir.parent().unwrap()).unwrap();
        blocked.capabilities.copy = false;
        pane.selection
            .all(&[second.key.clone(), first.key.clone(), blocked.key.clone()]);
        pane.entries = Arc::new(vec![first, blocked, second].into());
        let drag = DragItems::capture(&pane, &pane.entries[0]);
        let other = DragItems::capture(&pane, &pane.entries[2]);
        let (DragItems::Selected(_, a), DragItems::Selected(_, b)) = (&drag, &other) else {
            panic!("selected rows must share a selection snapshot");
        };
        assert!(Rc::ptr_eq(a, b));
        pane.selection.clear();
        let single = DragItems::capture(&pane, &pane.entries[2]);
        let unavailable = DragItems::capture(&pane, &pane.entries[1]);
        pane.entries = Arc::default();
        assert_eq!(drag.count(), 2);
        assert_eq!(
            drag.paths().collect::<Vec<_>>(),
            [(path.clone(), false), (dir.to_owned(), true)]
        );
        assert_eq!(single.paths().collect::<Vec<_>>(), [(dir.to_owned(), true)]);
        assert_eq!(unavailable.count(), 0);
        assert!(unavailable.paths().next().is_none());
    }
}
