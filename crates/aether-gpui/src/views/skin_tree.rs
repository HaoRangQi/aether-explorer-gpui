//! 声明式皮肤树的 GPUI 渲染器：皮肤决定排版，宿主决定组件、状态与权限。
use crate::{
    app::Explorer,
    state::{Page, location_title},
    theme,
};
use crate::{ui_test::probe, views::icon};
use aether_core::settings::toolbar::ToolbarItem;
use aether_core::skin_plugins::ui::{
    Action as SkinAction, Binding, ButtonStyle, Node, TreeLayout, Widget,
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;

mod buttons;
mod collections;
mod host;
mod layout;
mod resize;
mod runtime;
pub(crate) mod state;
pub(super) mod style;
use aether_core::skin_plugins::canvas::Material;
use layout::Canvas;

fn bound_value(this: &Explorer, binding: Binding) -> String {
    let pane = this.tab().pane();
    match binding {
        Binding::Folder => location_title(&pane.location),
        Binding::Items => pane.projected.indices.len().to_string(),
        Binding::Selected => pane.selection.selected.len().to_string(),
        Binding::TabCount => this.tabs.len().to_string(),
        Binding::CurrentPath => pane.location.display(),
        Binding::SearchQuery => this.tab().browser().query.clone(),
        Binding::TaskCount => this.services.tasks.active_count().to_string(),
        Binding::SelectedName => pane
            .entries
            .iter()
            .find(|entry| pane.selection.selected.contains(&entry.key))
            .map_or_else(String::new, |entry| entry.display_name.clone()),
    }
}

impl Explorer {
    pub(super) fn resolve_skin_canvas(&mut self, width: f32) {
        use aether_core::skin_plugins::collections::Source;
        let ui = self.appearance.ui.clone();
        let ui = ui.as_ref();
        self.skin_ui.sync(&self.appearance.id, ui);
        let tree = ui.at_width(width);
        let facts = self.skin_facts();
        if let Some(vertical) = state::tab_axis(ui, tree, facts, &self.skin_ui.values) {
            self.appearance.vertical = vertical;
        }
        let facts = self.skin_facts();
        let template = state::source(ui, &tree.body, Source::Files, facts, &self.skin_ui.values)
            .map(|r| &r.template);
        if self.skin_ui.file_template.as_ref() != template {
            self.skin_ui.file_template = template.cloned();
        }
        // 每帧只解析一次背景，不让虚拟网格中的每个文件重复遍历皮肤树。
        // 根层的活动标签纹理会被自绘底板盖住。此时由标签自己画选中色，避免文字悬空。
        self.skin_ui.tabs_on_material =
            state::material_for(ui, tree, facts, &self.skin_ui.values, &|node| {
                matches!(
                    node,
                    Node::Slot {
                        name: Widget::Tabs | Widget::VerticalTabs
                    }
                ) || matches!(node, Node::Repeat(r) if r.source == Source::Tabs)
            }) != Material::Solid;
        let panel = state::material_for(ui, tree, facts, &self.skin_ui.values, &|node| {
            matches!(
                node,
                Node::Slot {
                    name: Widget::Files
                }
            ) || matches!(node, Node::Repeat(r) if r.source == Source::Files)
        });
        let surface = matches!(panel, Material::Surface | Material::Glass)
            || state::active_control(ui, tree, facts, &self.skin_ui.values, &|node| {
                matches!(
                    node,
                    Node::Slot {
                        name: Widget::PanelSurface
                    }
                )
            })
            .is_some();
        self.skin_ui.transparent_panel =
            facts.files && surface && self.canvas_surface_fill(None, facts.files).a < 1.;
    }
    fn skin_facts(&self) -> state::Facts {
        state::Facts {
            selection: !self.tab().pane().selection.selected.is_empty(),
            files: self.page == Page::Files && !self.plugin_workbench.showing_directory_table(),
            sidebar: self.sidebar_visible,
            preview: self.show_preview,
            vertical: self.vertical_tabs(),
            loading: self.tab().pane().loading != crate::state::LoadState::Ready,
            searching: !self.tab().browser().query.is_empty(),
            drawer: self.sidebar.drawer_open && self.page != Page::Settings,
            glass: self.wallpaper_glass_mode() && self.page == Page::Files,
        }
    }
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
        let ui = self.appearance.ui.clone();
        let ui = ui.as_ref();
        self.skin_ui.sync(&self.appearance.id, ui);
        let values = self.skin_ui.values.clone();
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
        let mut facts = self.skin_facts();
        facts.sidebar = panels.sidebar;
        facts.preview = panels.preview;
        let title_bottom = std::rc::Rc::new(std::cell::Cell::new(px(0.)));
        let canvas = Canvas {
            title_bottom: Some(title_bottom.clone()),
            scale: 1.,
            ui: Some(ui),
            state: Some(&values),
            facts,
            base: theme::tokens(),
            nav,
            inspector: self.inspector_tokens(),
        };
        let files = self.file_shortcuts();
        let mut center = Some(center);
        let selection = self.studio_selection(ui);
        let (header, body) = canvas.draw(tree, |node, row, block| {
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
                Node::Element(element) => {
                    let (block, path) = block?;
                    let feedback = selection
                        .as_ref()
                        .filter(|(e, _)| std::ptr::eq(*e, element.as_ref()))
                        .map(|(_, feedback)| feedback.clone());
                    self.styled_control(element, block, path, tools, feedback, window, cx)
                }
                Node::Graphic(graphic) => self.canvas_graphic(graphic),
                Node::Repeat(repeat)
                    if repeat.source == aether_core::skin_plugins::collections::Source::Files =>
                {
                    probe("tree-files", center.take()?)
                }
                Node::Repeat(repeat) if self.page != Page::Settings => {
                    self.render_skin_collection(repeat, window, cx)
                }
                Node::Slot { name } => match name {
                    Widget::Logo
                    | Widget::WindowControls
                    | Widget::TabMenu
                    | Widget::Toolbar
                    | Widget::SidebarNavigation
                    | Widget::SidebarFooter
                    | Widget::NavigationShortcuts
                    | Widget::Artwork
                    | Widget::ActionsSurface
                    | Widget::SidebarSurface
                    | Widget::ToolbarSurface
                    | Widget::PanelSurface
                    | Widget::Glass => self.skin_host_widget(*name, row, tools, window, cx)?,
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
                        probe("tree-preview", self.render_preview(row, window, cx))
                    }
                    Widget::Status if self.page == Page::Files => {
                        let status = self.render_status(window, cx);
                        let status = self.skin_measured(false, status, cx);
                        probe("tree-status", status)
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
                    Widget::Views => {
                        let on_glass = state::material_for(ui, tree, facts, &values, &|node| {
                            matches!(
                                node,
                                Node::Slot {
                                    name: Widget::Views
                                }
                            )
                        }) == Material::Glass;
                        let legacy = state::active_control(ui, tree, facts, &values, &|node| {
                            matches!(
                                node,
                                Node::Slot {
                                    name: Widget::ToolbarSurface
                                }
                            )
                        })
                        .is_some();
                        let palette = if on_glass || legacy {
                            self.toolbar_palette()
                        } else {
                            None
                        };
                        let views = self.render_view_switcher(palette, window, cx);
                        // 紧凑版可能收起独立按钮。仅在当前树没有其他布局入口时补到视图组旁。
                        if state::active_control(ui, tree, facts, &values, &|node| {
                            matches!(
                                node,
                                Node::Button {
                                    action: SkinAction::DualPane,
                                    ..
                                } | Node::Slot {
                                    name: Widget::Toolbar
                                }
                            )
                        })
                        .is_some()
                        {
                            views
                        } else {
                            div()
                                .flex()
                                .items_center()
                                .flex_shrink_0()
                                .gap_1()
                                .child(views)
                                .child(self.layout_picker(true, window, cx))
                                .into_any_element()
                        }
                    }
                    Widget::Sort => toolbar(ToolbarItem::Sort, cx),
                    Widget::Tasks => toolbar(ToolbarItem::Tasks, cx),
                    Widget::Terminal => {
                        self.cache_terminal_trigger();
                        self.terminal_trigger(cx)
                    }
                    Widget::More => toolbar(ToolbarItem::More, cx),
                    Widget::Plugins => toolbar(ToolbarItem::Plugins, cx),
                },
                Node::Button {
                    action,
                    style,
                    square,
                } if tools
                    || matches!(
                        action,
                        aether_core::skin_plugins::ui::Action::Settings
                            | aether_core::skin_plugins::ui::Action::TabLayout
                            | aether_core::skin_plugins::ui::Action::Sidebar
                            | aether_core::skin_plugins::ui::Action::NewTab
                    ) =>
                {
                    let button = self.tree_button(*action, *style, *square, &files, cx);
                    if *action == SkinAction::DualPane {
                        div()
                            .flex()
                            .items_center()
                            .flex_shrink_0()
                            .child(button)
                            .child(self.layout_picker(false, window, cx))
                            .into_any_element()
                    } else {
                        button
                    }
                }
                Node::Label { text, bind, size } => {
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    if event.position.y < title_bottom.get() {
                        this.skin_begin_window_drag(event, window, cx);
                    }
                }),
            )
            .children(header)
            .child(body)
            .into_any_element()
    }
}

pub(super) fn thumbnail(
    ui: &aether_core::skin_plugins::ui::Ui,
    sidebar_width: u16,
    tokens: theme::WorkbenchTokens,
    navigation: Rgba,
    inspector: Rgba,
    selected: Rgba,
) -> AnyElement {
    let canvas = Canvas {
        title_bottom: None,
        scale: 0.1,
        ui: Some(ui),
        state: Some(&ui.state),
        facts: state::Facts {
            selection: true,
            files: true,
            sidebar: true,
            ..state::Facts::default()
        },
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
    let (header, body) = canvas.draw(&ui.wide, |node, row, block| {
        let strip = div().rounded(px(1.)).bg(muted);
        let block = match node {
            Node::Element(e) => {
                let (mut block, _) = block?;
                let class = e.class.as_ref().and_then(|c| ui.styles.get(c));
                if e.style.background.is_none() && class.is_none_or(|s| s.background.is_none()) {
                    block = match e.material(class) {
                        Material::Solid => block,
                        Material::Surface => block.bg(tokens.panel),
                        Material::Glass => block.bg(tokens.panel.opacity(0.6)),
                        Material::ControlGlass => block.bg(tokens.block),
                    };
                }
                return Some(block.into_any_element());
            }
            Node::Graphic(graphic) => strip.size(px(f32::from(graphic.size) * 0.1)),
            Node::Repeat(repeat) => strip
                .w(px(f32::from(repeat.width) * 0.1))
                .when(
                    repeat.axis == aether_core::skin_plugins::collections::Axis::Row,
                    |d| d.h(px(4.)).w_full(),
                )
                .bg(navigation),
            Node::Slot { name } => match name {
                Widget::SidebarSurface => div().absolute().inset_0().bg(navigation),
                Widget::ActionsSurface => {
                    div().absolute().inset_0().rounded_full().bg(tokens.block)
                }
                Widget::ToolbarSurface | Widget::PanelSurface => {
                    div().absolute().inset_0().bg(tokens.panel)
                }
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
        .children(header)
        .child(body)
        .into_any_element()
}
