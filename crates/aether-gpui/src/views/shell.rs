//! 两种结构合同只组合共享组件，不拥有文件、标签或任务状态。
use crate::{app::Explorer, state::Page};
use gpui_kit::{prelude::*, *};

impl Explorer {
    pub(crate) fn render_shell(
        &mut self,
        content: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.sidebar_shell() {
            self.prepare_tabs_layout();
            self.prepare_navigation_tree(cx);
            self.render_sidebar_shell(content, window, cx)
        } else {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.render_tabs(window, cx))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .px(px(self.geometry().gap.into()))
                        .pb(px(self.geometry().gap.into()))
                        .gap(px(self.geometry().gap.into()))
                        .children(self.render_navigation(window, cx))
                        .child(self.render_workspace_panel(content, window, cx)),
                )
                .into_any_element()
        }
    }

    fn render_sidebar_shell(
        &mut self,
        content: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = f32::from(self.geometry().sidebar_width);
        let tokens = self.navigation_tokens();
        let banner = self
            .appearance
            .banner
            .clone()
            .filter(|_| f32::from(window.viewport_size().height) >= 640.);
        let header_height = if banner.is_some() {
            64. + width * 0.43
        } else {
            64.
        };
        let tabs_height = (60. + self.vertical_tab_rows() as f32 * 44.).clamp(
            112.,
            (f32::from(window.viewport_size().height) * 0.34).clamp(112., 264.),
        );
        let sidebar = div()
            .id("skin-sidebar")
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(tokens.block)
            .text_color(tokens.text)
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(header_height))
                    .flex_shrink_0()
                    .when_some(banner, |d, image| {
                        d.child(
                            img(image)
                                .absolute()
                                .size_full()
                                .object_fit(ObjectFit::Fill),
                        )
                    })
                    .child(self.render_sidebar_brand(header_height > 64., window, cx)),
            )
            .child(
                div()
                    .h(px(tabs_height))
                    .flex_shrink_0()
                    .py_2()
                    .child(self.render_vertical_tabs(cx)),
            )
            .child(div().mx_3().h(px(1.)).flex_shrink_0().bg(tokens.divider))
            .child(self.render_sidebar_navigation(cx))
            .child(self.render_sidebar_footer(cx))
            .map(|d| crate::ui_test::probe("skin-sidebar", d));
        div()
            .size_full()
            .flex()
            .child(sidebar)
            .child(self.render_workspace_panel(content, window, cx))
            .into_any_element()
    }

    fn render_workspace_panel(
        &mut self,
        content: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sidebar = self.sidebar_shell();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .when(!sidebar, |d| {
                d.rounded(px(self.geometry().panel_radius.into()))
            })
            .when(
                self.wallpaper_glass_mode() && self.page == Page::Files,
                |d| d.child(self.glass_panel_probe()),
            )
            .when(
                !self.wallpaper_glass_mode() || self.page != Page::Files,
                |d| d.bg(self.panel_background()),
            )
            .when(
                self.page == Page::Files && !self.plugin_workbench.showing_directory_table(),
                |d| d.child(self.render_toolbar(window, cx)),
            )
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
            .when(
                self.page == Page::Files
                    && (!sidebar
                        || self.plugin_workbench.commands_open
                        || self.plugin_workbench.result_open),
                |d| d.child(self.render_status(window, cx)),
            )
            .into_any_element()
    }
}
