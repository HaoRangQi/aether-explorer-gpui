//! Scrollbars keep their reserved gutter and reveal with their owning viewport.
use gpui_kit::{
    base::{Scrollbar, ScrollbarMode},
    prelude::*,
    *,
};

pub(super) const GUTTER: f32 = 10.;

pub(super) fn on_hover(scrollbar: Scrollbar, area: impl Into<SharedString>) -> AnyElement {
    let area = area.into();
    div()
        .absolute()
        .inset_0()
        // This passive hitbox is painted after row controls, which block parent hover.
        // Later dialogs and menus still occlude the complete scroll area.
        .group(area.clone())
        .child(
            div()
                .absolute()
                .inset_0()
                .invisible()
                .group_hover(area, |style| style.visible())
                .child(
                    scrollbar
                        .styles(|styles| {
                            styles
                                .track(|track| track.width(px(GUTTER)))
                                .track_hover(|track| track.width(px(GUTTER)))
                                .track_active(|track| track.width(px(GUTTER)))
                                .thumb(|thumb| thumb.width(px(4.)).inset(px(3.)))
                                .thumb_hover(|thumb| thumb.width(px(6.)).inset(px(2.)))
                                .thumb_active(|thumb| thumb.width(px(6.)).inset(px(2.)))
                        })
                        .mode(ScrollbarMode::Always),
                ),
        )
        .into_any_element()
}
