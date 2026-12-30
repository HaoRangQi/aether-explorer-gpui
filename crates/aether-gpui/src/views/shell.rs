//! 所有皮肤只经同一棵通用树；此层仅保留宿主消息的生命周期。
use crate::app::Explorer;
use gpui_kit::{prelude::*, *};

impl Explorer {
    pub(crate) fn render_shell(
        &mut self,
        content: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let center = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(content)
                    .children(self.render_notice(window, cx)),
            )
            .children(self.render_crash_notice(cx))
            .when_some(self.error.clone(), |d, error| {
                d.child(self.render_error(error, cx))
            })
            .into_any_element();
        let ui = self.appearance.ui.clone();
        self.render_skin_tree(
            ui.at_width(window.viewport_size().width.into()),
            center,
            window,
            cx,
        )
    }
}
