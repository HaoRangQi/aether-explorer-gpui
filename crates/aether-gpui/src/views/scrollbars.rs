//! Scrollbars keep their reserved gutter and reveal with their owning viewport.
use gpui_kit::{
    base::{Scrollbar, ScrollbarMode},
    prelude::*,
    *,
};

pub(super) const SCROLL_AREA: &str = "workspace-scroll-area";
pub(super) const GUTTER: f32 = 16.;

pub(super) fn on_hover(scrollbar: Scrollbar) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .invisible()
        .group_hover(SCROLL_AREA, |style| style.visible())
        .child(scrollbar.mode(ScrollbarMode::Always))
        .into_any_element()
}
