//! Browser sessions move between windows; native handles never become tab state.
use crate::{app::Explorer, state::Page, views::native::Windows};
use aether_platform_macos::window_drag::{self as native, ScreenPoint, ScreenRect};
use gpui_kit::{prelude::*, *};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{cell::RefCell, rc::Rc, time::Instant};

mod gestures;
mod strip;
mod transfer;
pub(crate) use gestures::cancel as cancel_drag;

type TabBounds = Rc<RefCell<Vec<(u64, Bounds<Pixels>)>>>;

#[derive(Default)]
pub(crate) struct TabUi {
    pub strip: Rc<RefCell<Bounds<Pixels>>>,
    pub bounds: TabBounds,
    pub scroll: ScrollHandle,
    pressed: Option<Pressed>,
    suppress_click: bool,
    pub indicator: Option<usize>,
}
struct Pressed {
    ids: Vec<u64>,
    whole_window: bool,
    start: ScreenPoint,
}
pub(crate) struct DragSession {
    source: WeakEntity<Explorer>,
    source_window: AnyWindowHandle,
    ids: Vec<u64>,
    whole_window: bool,
    origin: native::WindowGeometry,
    start: ScreenPoint,
    position: ScreenPoint,
    tracker: Option<native::DragTracker>,
    target: Option<(AnyWindowHandle, WeakEntity<Explorer>, usize)>,
    hovered_at: Instant,
    raised: bool,
    pub(crate) preview: Option<AnyWindowHandle>,
    preview_number: Option<isize>,
    invalid: bool,
    target_lost: bool,
}

#[cfg(feature = "visual-test")]
impl Explorer {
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
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::AppKit(handle) => Some(handle.ns_view.as_ptr()),
        _ => None,
    }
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
    pub(crate) fn can_transfer_tabs(&self) -> bool {
        !self.tabs.is_empty()
            && self.dialog.is_none()
            && !self.path_editing
            && !self.settings_dirty
            && !self.settings_saving
    }
    pub(crate) fn resume_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Files;
        self.search_generation += 1;
        self.preview_generation += 1;
        self.preview_attachment = None;
        self.native_preview = None;
        self.quick_look_session = None;
        self.preview_text = None;
        let query = self.tab().query.clone();
        self.search_input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        // Every column needs a fresh subscription; existing rows stay visible until replacement.
        for index in 0..self.tab().panes.len() {
            self.load_pane_contents(index, true, cx);
        }
        self.tab_ui.scroll.scroll_to_item(self.active_tab * 2 + 1);
        self.load_preview(window, cx);
        self.focus.focus(window, cx);
        cx.notify();
    }
}
