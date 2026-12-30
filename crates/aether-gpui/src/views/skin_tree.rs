//! 声明式皮肤树的 GPUI 渲染器：皮肤决定排版，宿主决定组件、状态与权限。
use crate::{
    app::Explorer,
    state::{Page, location_title},
    theme,
};
use crate::{ui_test::probe, views::icon};
use aether_core::settings::toolbar::ToolbarItem;
use aether_core::skin_plugins::ui::{Binding, ButtonStyle, Node, TreeLayout, Widget};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;

mod buttons;
mod layout;
use layout::Canvas;

fn bound_value(this: &Explorer, binding: Binding) -> String {
    let pane = this.tab().pane();
    match binding {
        Binding::Folder => location_title(&pane.location),
        Binding::Items => pane.projected.indices.len().to_string(),
        Binding::Selected => pane.selection.selected.len().to_string(),
        Binding::TabCount => this.tabs.len().to_string(),
    }
}

impl Explorer {
    pub(super) fn render_skin_tree(
        &mut self,
        tree: &TreeLayout,
        center: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.prepare_tabs_layout();
        let tools = self.page == Page::Files && !self.plugin_workbench.showing_directory_table();
        if tools {
            self.prepare_toolbar_inputs(window, cx);
        }
        let nav = self.navigation_tokens();
        let selection = !self.tab().pane().selection.selected.is_empty();
        let canvas = Canvas {
            scale: 1.,
            selection,
            base: theme::tokens(),
            nav,
            inspector: self.inspector_tokens(),
        };
        let mut panels = layout::Panels {
            sidebar: self.sidebar_visible && self.page != Page::Settings,
            preview: self.show_preview
                && tools
                && !self.plugin_workbench.commands_open
                && !self.plugin_workbench.result_open,
            rail: self.geometry().sidebar_width.into(),
            preview_width: self.preview_panel_width()
                + 2. * f32::from(self.geometry().preview_inset),
            selection,
        };
        panels.fit(&tree.body, window.viewport_size().width.into());
        let files = self.file_shortcuts();
        let mut center = Some(center);
        let (header, body) = canvas.draw(tree, |node, row| {
            let flex = || {
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .when(row, |d| d.flex_1())
                    .when(!row, |d| d.flex_shrink_0())
            };
            let toolbar =
                |item, cx: &mut Context<Self>| self.render_toolbar_action(item, false, None, cx);
            Some(match node {
                Node::Repeat(repeat) if self.page != Page::Settings => {
                    self.render_navigation_collection(repeat, cx)
                }
                Node::Slot { name } => match name {
                    Widget::Files => probe("tree-files", center.take()?),
                    Widget::Tabs => probe(
                        "tree-tabs",
                        flex()
                            .h(px(44.))
                            .child(self.horizontal_tab_region(window, cx)),
                    ),
                    Widget::VerticalTabs => probe("tree-tabs", self.render_vertical_tabs(cx)),
                    Widget::Sidebar if panels.sidebar => {
                        probe("tree-sidebar", self.render_sidebar(cx))
                    }
                    Widget::Preview if panels.preview => {
                        probe("tree-preview", self.render_preview(window, cx))
                    }
                    Widget::Status if self.page == Page::Files => {
                        probe("tree-status", self.render_status(window, cx))
                    }
                    Widget::Sidebar | Widget::Preview | Widget::Status => return None,
                    _ if !tools => return None,
                    Widget::Address => flex()
                        .h(px(40.))
                        .child(self.render_address(cx))
                        .into_any_element(),
                    Widget::Search => div()
                        .when(row, |d| d.w(px(190.)).flex_shrink_0())
                        .child(self.render_directory_search(true, cx))
                        .into_any_element(),
                    Widget::Views => self.render_view_switcher(None, window, cx),
                    Widget::Sort => toolbar(ToolbarItem::Sort, cx),
                    Widget::Tasks => toolbar(ToolbarItem::Tasks, cx),
                    Widget::More => toolbar(ToolbarItem::More, cx),
                    Widget::Plugins => toolbar(ToolbarItem::Plugins, cx),
                },
                Node::Button {
                    action,
                    style,
                    square,
                } if tools => self.tree_button(*action, *style, *square, &files, cx),
                Node::Label { text, bind, size } if tools => {
                    let value = text
                        .clone()
                        .or_else(|| bind.map(|b| bound_value(self, b)))?;
                    div()
                        .min_w_0()
                        .max_w(px(260.))
                        .truncate()
                        .text_size(theme::text_size(f32::from(*size)))
                        .when(*size >= 16, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .child(value)
                        .into_any_element()
                }
                _ => return None,
            })
        });
        // 窗口拖动区与设置入口不归第三方皮肤控制，省略侧栏也能切换或卸载。
        let settings = IconButton::new(
            "tree-settings",
            icon("tune").color(nav.text),
            self.t("设置", "Settings"),
        )
        .button_size(ButtonSize::Small)
        .on_click(cx.listener(|this, _, window, cx| {
            this.page = Page::Settings;
            this.workspace_focus.focus(window, cx);
            cx.notify();
        }));
        let header = div()
            .relative()
            .h(px(64.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .overflow_hidden()
            .bg(nav.block)
            .text_color(nav.text)
            .pr_3()
            .gap_2()
            .when_some(self.appearance.banner.clone(), |d, art| {
                d.child(
                    img(art)
                        .absolute()
                        .right_0()
                        .w(px(650.))
                        .h_full()
                        .object_fit(ObjectFit::Fill),
                )
            })
            .child(
                div()
                    .w(px(220.))
                    .flex_shrink_0()
                    .child(self.render_sidebar_brand(false, window, cx)),
            )
            .child(div().min_w_0().flex_1().overflow_hidden().children(header))
            .child(probe("settings", probe("tree-settings", settings)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .into_any_element()
    }
}

pub(super) fn thumbnail(
    tree: &TreeLayout,
    sidebar_width: u16,
    tokens: theme::WorkbenchTokens,
    navigation: Rgba,
    inspector: Rgba,
    selected: Rgba,
) -> AnyElement {
    let canvas = Canvas {
        scale: 0.1,
        selection: true,
        base: theme::WorkbenchTokens {
            selected_bg: selected,
            ..tokens
        },
        nav: theme::WorkbenchTokens {
            block: navigation,
            ..tokens
        },
        inspector: theme::WorkbenchTokens {
            panel: inspector,
            ..tokens
        },
    };
    let muted = tokens.text.opacity(0.30);
    let (header, body) = canvas.draw(tree, |node, row| {
        let strip = div().rounded(px(1.)).bg(muted);
        let block = match node {
            Node::Repeat(repeat) => strip
                .w(px(f32::from(repeat.width) * 0.1))
                .when(
                    repeat.axis == aether_core::skin_plugins::collections::Axis::Row,
                    |d| d.h(px(4.)).w_full(),
                )
                .bg(navigation),
            Node::Slot { name } => match name {
                Widget::Files => strip
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .bg(tokens.panel)
                    .gap(px(3.))
                    .p(px(3.))
                    .children((0..5).map(|i| {
                        div()
                            .h(px(3.))
                            .rounded_full()
                            .bg(if i == 1 { selected } else { muted })
                    })),
                Widget::Sidebar | Widget::VerticalTabs => strip
                    .w(px(f32::from(sidebar_width) * 0.1))
                    .bg(if *name == Widget::Sidebar {
                        navigation
                    } else {
                        selected
                    }),
                Widget::Preview => strip.w(px(32.)).bg(inspector),
                Widget::Status => strip.h(px(3.)),
                Widget::Tabs | Widget::Address => strip.h(px(4.)).when(row, |d| d.flex_1()),
                Widget::Search | Widget::Views => strip.w(px(16.)).h(px(4.)),
                _ => strip.size(px(4.)),
            },
            Node::Button { style, .. } => strip
                .h(px(4.))
                .w(px(
                    if matches!(style, ButtonStyle::Icon | ButtonStyle::Accent) {
                        4.
                    } else {
                        10.
                    },
                ))
                .when(*style == ButtonStyle::Accent, |d| d.bg(selected)),
            Node::Label { .. } => strip.h(px(3.)).w(px(12.)),
            _ => return None,
        };
        Some(block.into_any_element())
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .h(px(7.))
                .flex()
                .flex_col()
                .justify_center()
                .pl(px(22.))
                .pr(px(5.))
                .bg(navigation)
                .children(header),
        )
        .child(body)
        .into_any_element()
}
