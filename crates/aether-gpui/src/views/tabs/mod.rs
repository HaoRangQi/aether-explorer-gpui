//! Browser sessions move between windows; native handles never become tab state.
use crate::{
    app::Explorer,
    state::{
        Page,
        closed_tabs::ClosedTabs,
        tab_groups::{self, GroupColor, GroupRef},
        tab_transfer,
    },
    views::native::Windows,
};
use aether_platform::window_drag::{self as native, ScreenPoint, ScreenRect};
use gpui_kit::{prelude::*, *};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
    time::Instant,
};

mod create;
mod gestures;
mod groups;
mod item;
mod strip;
mod transfer;
mod vertical;
mod worksets;
#[cfg(any(target_os = "windows", test))]
mod window_controls;
pub(crate) use gestures::cancel as cancel_drag;

type TabBounds = Rc<RefCell<Vec<(u64, Bounds<Pixels>)>>>;

#[derive(Default)]
pub(crate) struct TabUi {
    pub strip: Rc<RefCell<Bounds<Pixels>>>,
    pub bounds: TabBounds,
    pub scroll: ScrollHandle,
    pressed: Option<Pressed>,
    suppress_click: bool,
    new_tab_generation: u64,
    pub indicator: Option<usize>,
    collapsed_groups: HashSet<u64>,
    drop_rows: Rc<RefCell<Vec<DropRow>>>,
    editor: Option<groups::GroupEditor>,
    workset: worksets::Editor,
    layout_vertical: Cell<Option<bool>>,
}

impl TabUi {
    // 所有设置入口在渲染owner清除旧轴几何，不另存一套标签状态。
    fn prepare_layout(&self, vertical: bool) -> bool {
        if self.layout_vertical.replace(Some(vertical)) == Some(vertical) {
            return false;
        }
        self.bounds.borrow_mut().clear();
        self.drop_rows.borrow_mut().clear();
        self.scroll.set_offset(Point::default());
        true
    }
}

#[derive(Clone)]
struct TabLanding {
    boundary: usize,
    group: Option<GroupRef>,
}
struct DropRow {
    id: (bool, u64),
    bounds: Bounds<Pixels>,
    before: usize,
    after: usize,
    group: Option<GroupRef>,
}
struct Pressed {
    ids: Vec<u64>,
    whole_window: bool,
    group_drag: bool,
    start: ScreenPoint,
}
pub(crate) struct DragSession {
    source: WeakEntity<Explorer>,
    source_window: AnyWindowHandle,
    ids: Vec<u64>,
    whole_window: bool,
    group_drag: bool,
    origin: native::WindowGeometry,
    start: ScreenPoint,
    position: ScreenPoint,
    tracker: Option<native::DragTracker>,
    target: Option<(AnyWindowHandle, WeakEntity<Explorer>, usize)>,
    target_group: Option<Option<GroupRef>>,
    hovered_at: Instant,
    raised: bool,
    pub(crate) preview: Option<AnyWindowHandle>,
    preview_number: Option<isize>,
    invalid: bool,
    target_lost: bool,
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
impl Explorer {
    pub(crate) fn new_tab_generation_for_test(&self) -> u64 {
        self.tab_ui.new_tab_generation
    }

    pub(crate) fn tab_drag_diagnostics(&self, cx: &App) -> String {
        format!(
            "pressed={:?}; session={:?}",
            self.tab_ui
                .pressed
                .as_ref()
                .map(|p| (&p.ids, p.whole_window)),
            cx.global::<Windows>().1.as_ref().map(|s| (
                &s.ids,
                s.whole_window,
                s.target
                    .as_ref()
                    .map(|(h, _, boundary)| (h.window_id(), *boundary)),
                s.invalid,
                s.target_lost,
                s.position,
            ))
        )
    }
}

pub(crate) fn ns_view(window: &Window) -> Option<*mut std::ffi::c_void> {
    crate::views::native_handle::view(window)
}
fn geometry(window: &Window) -> Option<native::WindowGeometry> {
    unsafe { native::view_geometry(ns_view(window)?).ok() }
}
fn screen_position(position: Point<Pixels>, window: &Window) -> Option<ScreenPoint> {
    let origin = geometry(window)?.content;
    Some(ScreenPoint {
        x: origin.x + f32::from(position.x),
        y: origin.y + f32::from(position.y),
    })
}
fn point_in_rect(p: ScreenPoint, rect: ScreenRect) -> bool {
    p.x >= rect.x && p.x < rect.x + rect.width && p.y >= rect.y && p.y < rect.y + rect.height
}
impl Explorer {
    pub(crate) fn scroll_active_tab(&mut self) {
        if let Some(id) = tab_groups::group_id(self.tab()) {
            self.tab_ui.collapsed_groups.remove(&id);
        }
        let index = if self.vertical_tabs() {
            tab_groups::rows(&self.tabs, &self.tab_ui.collapsed_groups)
                .iter()
                .position(|row| *row == tab_groups::TabRow::Tab(self.active_tab))
                .unwrap_or(0)
        } else {
            self.active_tab * 2 + 1
        };
        self.tab_ui.scroll.scroll_to_item(index);
    }

    pub(crate) fn can_transfer_tabs(&self) -> bool {
        !self.tabs.is_empty()
            && self.dialog.is_none()
            && !self.path_editing
            && !self.settings_dirty
            && !self.settings_saving
    }
    pub(crate) fn resume_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_plugin_results();
        self.reconcile_file_views(cx);
        self.page = Page::Files;
        self.search_generation += 1;
        self.preview_generation += 1;
        self.preview_attachment = None;
        self.native_preview = None;
        self.quick_look_session = None;
        self.preview_text = None;
        let query = self.tab().browser().query.clone();
        self.search_input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        self.scroll_active_tab();
        if self.tab().home {
            self.show_home(window, cx);
            return;
        }
        // Every column needs a fresh subscription; existing rows stay visible until replacement.
        for index in 0..self.tab().panes.len() {
            self.load_pane_contents(index, true, cx);
        }
        self.load_preview(window, cx);
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// Reopen one lightweight record in this window. The restored tab gets a
    /// fresh identity; late callbacks belonging to the closed tab are rejected.
    pub(crate) fn reopen_closed_tab(
        &mut self,
        id: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.reopen_closed_tab_allowed() {
            return;
        }
        let profile = self.paths.data.clone();
        if cx.try_global::<ClosedTabs>().is_none() {
            cx.set_global(ClosedTabs::default());
        }
        let Some(record) = cx.global_mut::<ClosedTabs>().take(&profile, id) else {
            return;
        };
        let tab = record.restore();
        if !self.tabs.is_empty() {
            tab_transfer::suspend(self.tab_mut());
        }
        self.path_editing = false;
        let active_id = tab.id;
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        tab_groups::normalize(&mut self.tabs, &mut self.active_tab);
        self.active_tab = self
            .tabs
            .iter()
            .position(|tab| tab.id == active_id)
            .expect("restored tab retained");
        self.scroll_active_tab();
        self.resume_tab(window, cx);
    }

    fn reopen_closed_tab_allowed(&self) -> bool {
        self.dialog.is_none() && !self.path_editing && !self.settings_saving && !self.settings_dirty
    }
}

#[cfg(test)]
mod tests {
    use super::TabUi;
    use gpui_kit::{point, px};

    #[test]
    fn layout_changes_reset_scroll_axis_but_same_layout_keeps_position() {
        let state = TabUi::default();
        assert!(state.prepare_layout(true));
        state.scroll.set_offset(point(px(0.), px(-160.)));
        assert!(!state.prepare_layout(true));
        assert_eq!(state.scroll.offset().y, px(-160.));
        assert!(state.prepare_layout(false));
        assert_eq!(state.scroll.offset(), point(px(0.), px(0.)));
    }
}
