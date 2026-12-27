//! 滚动条保留固定沟槽；预览和暂存列表溢出时常显，其他区域按悬停状态显示。
use gpui_kit::{
    base::{Scrollbar, ScrollbarMode},
    prelude::*,
    *,
};

pub(super) const GUTTER: f32 = 10.;

/// 横向滚轮只在底部横条区域生效，文件内容区保留纵向滚动。
pub(super) fn horizontal_on_hover(
    scroll: &ScrollHandle,
    id: impl Into<ElementId>,
    area: impl Into<SharedString>,
) -> AnyElement {
    let wheel_scroll = scroll.clone();
    div()
        .absolute()
        .inset_0()
        .child(on_hover(
            Scrollbar::horizontal(scroll).id(id).viewport_from_layout(),
            area,
        ))
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(GUTTER))
                .on_scroll(move |event, window, cx| {
                    let delta = event.delta.pixel_delta(window.line_height());
                    let step = if delta.x.abs() > delta.y.abs() {
                        delta.x
                    } else {
                        delta.y
                    };
                    let before = wheel_scroll.offset();
                    let x = (before.x + step).clamp(-wheel_scroll.max_offset().x, px(0.));
                    if x != before.x {
                        wheel_scroll.set_offset(point(x, before.y));
                        window.refresh();
                    }
                    cx.stop_propagation();
                }),
        )
        .into_any_element()
}

pub(super) fn on_hover(scrollbar: Scrollbar, area: impl Into<SharedString>) -> AnyElement {
    styled_scrollbar(scrollbar.mode(ScrollbarMode::Hover), area)
}

pub(super) fn always(scrollbar: Scrollbar, area: impl Into<SharedString>) -> AnyElement {
    styled_scrollbar(scrollbar.mode(ScrollbarMode::Always), area)
}

fn styled_scrollbar(scrollbar: Scrollbar, area: impl Into<SharedString>) -> AnyElement {
    div()
        .id(area.into())
        .absolute()
        .inset_0()
        .child(scrollbar.styles(|styles| {
            styles
                .track(|track| track.width(px(GUTTER)))
                .track_hover(|track| track.width(px(GUTTER)))
                .track_active(|track| track.width(px(GUTTER)))
                .thumb(|thumb| thumb.width(px(4.)).inset(px(3.)))
                .thumb_hover(|thumb| thumb.width(px(6.)).inset(px(2.)))
                .thumb_active(|thumb| thumb.width(px(6.)).inset(px(2.)))
        }))
        .into_any_element()
}
