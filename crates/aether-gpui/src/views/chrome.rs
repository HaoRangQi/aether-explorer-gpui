use crate::{app::Explorer, theme, views::icon};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
pub(crate) mod notice;
pub(crate) mod sidebar;
mod toolbar;
impl Explorer {
    pub fn render_error(&self, message: String, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_5()
            .py_2()
            .bg(color(ColorRole::ERROR_CONTAINER))
            .text_color(color(ColorRole::ON_ERROR_CONTAINER))
            .child(icon("error"))
            .child(div().flex_1().child(message))
            .child(
                IconButton::new("dismiss-error", icon("close"), "关闭").on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.error = None;
                        cx.notify();
                    },
                )),
            )
            .into_any_element()
    }
    pub fn render_status(&self, _: &mut Context<Self>) -> AnyElement {
        let pane = self.tab().pane();
        let text = format!(
            "{} 项{}{}",
            pane.projected.indices.len(),
            if pane.selection.selected.is_empty() {
                String::new()
            } else {
                format!(" · 已选择 {} 项", pane.selection.selected.len())
            },
            match &pane.loading {
                crate::state::LoadState::Loading => " · 正在读取",
                crate::state::LoadState::Partial(_) => " · 部分内容不可用",
                _ => "",
            }
        );
        let running = self
            .services
            .tasks
            .snapshot()
            .iter()
            .filter(|t| !t.state.is_terminal())
            .count();
        div()
            .h(px(30.))
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.))
            .text_color(theme::tokens().secondary)
            .border_t_1()
            .border_color(theme::tokens().divider)
            .child(text)
            .when(running > 0, |d| {
                d.child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(icon("sync").size(px(14.)))
                        .child(format!("{running} 个任务进行中")),
                )
            })
            .into_any_element()
    }
}
