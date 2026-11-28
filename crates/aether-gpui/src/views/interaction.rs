use crate::{
    app::{Dialog, Explorer},
    state::{Page, Tab},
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
};

#[derive(Clone)]
pub struct FileDrag {
    pub source: EntityId,
    pub entries: Vec<FileEntry>,
}
#[derive(Clone)]
pub struct TabDrag {
    pub source: WeakEntity<Explorer>,
    pub id: u64,
    pub title: String,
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
#[derive(Default)]
pub struct PointerState {
    pub rows: Rc<RefCell<HashMap<EntryKey, Bounds<Pixels>>>>,
    pub marquee: Option<Marquee>,
    pub pending_drop: Option<(Vec<PathBuf>, PathBuf)>,
    pub viewport: Rc<RefCell<Bounds<Pixels>>>,
    pub grid: crate::state::layout::GridMetrics,
}
pub struct Marquee {
    pub start: Point<Pixels>,
    pub end: Point<Pixels>,
    pub base: HashSet<EntryKey>,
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
    pub fn drag_files(&self, entry: &FileEntry, cx: &Context<Self>) -> FileDrag {
        let selected = self.selected();
        FileDrag {
            source: cx.entity_id(),
            entries: if selected.iter().any(|e| e.key == entry.key) {
                selected
            } else {
                vec![entry.clone()]
            }
            .into_iter()
            .filter(|e| e.capabilities.copy)
            .collect(),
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
        let sources = drag
            .entries
            .iter()
            .map(|e| e.path.clone())
            .collect::<Vec<_>>();
        if sources.is_empty() {
            return;
        }
        let modifiers = window.modifiers();
        let intent = crate::state::interaction::drop_intent(
            drag.source != cx.entity_id(),
            self.settings.string("crossWindowDropDefault"),
            modifiers.alt,
            modifiers.platform,
            modifiers.shift,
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
    pub fn receive_tab_drop(
        &mut self,
        drag: &TabDrag,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if drag.source.entity_id() == cx.entity_id() {
            if let Some(old) = self.tabs.iter().position(|t| t.id == drag.id) {
                let tab = self.tabs.remove(old);
                let index = index.min(self.tabs.len());
                self.tabs.insert(index, tab);
                self.active_tab = index;
                cx.notify();
            }
            return;
        }
        // The receiving window owns this callback. Acquire the live tab before
        // releasing the source slot, so no timeout or stale index loses a tab.
        let moved = drag
            .source
            .update(cx, |source, cx| {
                let index = source.tabs.iter().position(|t| t.id == drag.id)?;
                let tab = source.tabs.remove(index);
                if source.tabs.is_empty() {
                    source
                        .tabs
                        .push(Tab::new(Location::Collection(CollectionId::Favorites)));
                }
                source.active_tab = source.active_tab.min(source.tabs.len() - 1);
                source.load_active(cx);
                cx.notify();
                Some(tab)
            })
            .ok()
            .flatten();
        if let Some(tab) = moved {
            let index = index.min(self.tabs.len());
            self.tabs.insert(index, tab);
            self.activate_tab(index, window, cx);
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
            .tab()
            .panes
            .iter()
            .position(|pane| {
                pane.scroll
                    .0
                    .borrow()
                    .base_handle
                    .bounds()
                    .contains(&event.position)
            })
            .unwrap_or(self.tab().active_pane);
        self.tab_mut().active_pane = pane;
        let scroll = self.tab().pane().scroll.0.borrow();
        let content_start =
            event.position - scroll.base_handle.bounds().origin - scroll.base_handle.offset();
        drop(scroll);
        let base = if event.modifiers.platform || event.modifiers.shift {
            self.tab().pane().selection.selected.clone()
        } else {
            HashSet::new()
        };
        self.tab_mut().pane_mut().selection.selected = base.clone();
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
        marquee.end = event.position;
        let content_start = marquee.content_start;
        let mut selected = marquee.base.clone();
        let pane = marquee.pane;
        let state = &self.tab().panes[pane];
        let scroll = state.scroll.0.borrow();
        let viewport = scroll.base_handle.bounds();
        let mut offset = scroll.base_handle.offset();
        if event.position.y > viewport.bottom() - px(20.) {
            offset.y -= px(24.);
        }
        if event.position.y < viewport.top() + px(20.) {
            offset.y += px(24.);
        }
        offset.y = offset.y.min(px(0.)).max(-scroll.base_handle.max_offset().y);
        scroll.base_handle.set_offset(offset);
        let end = event.position - viewport.origin - offset;
        let bounds = Bounds::from_corners(
            point(content_start.x.min(end.x), content_start.y.min(end.y)),
            point(content_start.x.max(end.x), content_start.y.max(end.y)),
        );
        if self.tab().mode == crate::state::ViewMode::Grid {
            let metrics = self.pointer.grid;
            let columns = metrics.columns.max(1);
            let (width, height, gap) = (metrics.width, metrics.height, metrics.gap);
            for (index, key) in state.projected.keys.iter().enumerate() {
                let row = Bounds::new(
                    point(
                        px(metrics.inset + (index % columns) as f32 * (width + gap)),
                        px((index / columns) as f32 * (height + gap)),
                    ),
                    size(px(width), px(height)),
                );
                if bounds.intersects(&row) {
                    selected.insert(key.clone());
                }
            }
        } else {
            let pitch = self.row_pitch();
            for (index, item) in state.projected.rows.iter().enumerate() {
                let crate::state::projection::Row::Entry(entry) = item else {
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
        drop(scroll);
        if let Some(pane) = self.tab_mut().panes.get_mut(pane) {
            pane.selection.selected = selected;
        }
        cx.notify();
    }
    pub fn end_marquee(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pointer.marquee.take().is_some() {
            self.load_preview(window, cx);
            cx.notify();
        }
    }
    /// This is the file-pane key handler. The input widgets have their own
    /// focus handles, so typing/editing can never enter this selection path.
    pub fn handle_file_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.is_focused(window) || self.dialog.is_some() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt {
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
                let columns = if self.tab().mode == crate::state::ViewMode::Grid {
                    self.assets.grid_columns.max(1)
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
            _ if key.chars().count() == 1 && key.chars().all(char::is_alphanumeric) => {
                let cycling =
                    self.typeahead_at.elapsed().as_millis() <= 700 && self.typeahead == key;
                if self.typeahead_at.elapsed().as_millis() > 700 {
                    self.typeahead.clear();
                }
                if !cycling {
                    self.typeahead.push_str(key);
                }
                self.typeahead_at = std::time::Instant::now();
                let pane = self.tab().pane();
                let names = pane
                    .projected
                    .indices
                    .iter()
                    .map(|index| pane.entries[*index].display_name.as_str())
                    .collect::<Vec<_>>();
                crate::state::interaction::typeahead_index(
                    &names,
                    current,
                    &self.typeahead,
                    cycling,
                )
            }
            _ => return,
        };
        if let Some(index) = index {
            let pane = self.tab_mut().pane_mut();
            if let Some(key) = pane.projected.keys.get(index).cloned() {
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
        self.settings
            .local_path("defaultHomePath")
            .map(Location::Local)
            .unwrap_or(Location::Collection(CollectionId::Favorites))
    }
    pub fn new_default(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let location = self.default_location();
        if self.settings.bool("enableMultiWindow") {
            if let Err(e) =
                crate::app::open_window(self.services.clone(), self.paths.clone(), location, cx)
            {
                self.error = Some(e.to_string());
            }
        } else {
            self.new_tab(location, window, cx);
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
            crate::views::native::cancel_window_work(cx);
            cx.quit();
        }
    }
    pub fn cancel_tasks_then_quit(&mut self, cx: &mut Context<Self>) {
        self.services.tasks.cancel_all();
        self.quit_when_idle = true;
        self.dialog = None;
        self.notice = Some(self.t(
            "正在停止任务，完成后退出…",
            "Stopping tasks, then quitting…",
        ));
        cx.notify();
    }
    pub fn clear_recent_entries(&mut self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.clear_recents().map_err(|e| e.to_string()),
            |this, result, cx| match result {
                Ok(()) => this.load_active(cx),
                Err(e) => this.error = Some(e),
            },
            cx,
        );
    }
    pub fn remember_recent(&self, location: Location, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.record_recent(&location).map_err(|e| e.to_string()),
            |this, result, _| {
                if let Err(e) = result {
                    this.error = Some(e)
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
