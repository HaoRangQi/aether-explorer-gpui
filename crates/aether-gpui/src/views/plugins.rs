//! 声明式插件管理。安装与用户配置共用既有 Settings/Store。
mod actions;
pub(super) mod commands;
mod contributions;
mod directory;
mod icons;
mod languages;
mod materials;
mod menus;
mod official;
mod packages;
mod preview;
mod relations;
mod results;
pub(crate) mod reviewed;
mod row;
pub(crate) mod runtime;
mod session;
mod skins;
mod themes;
mod workbench;

use crate::{app::Explorer, views::icon};
use aether_core::plugins::{
    PluginKey, PluginKind, PluginPackage, PluginRegistry, sidebar::Section,
};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::prelude::*;
use row::{PluginRow, PluginRows};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum PluginCategory {
    #[default]
    Official,
    Mine,
}

impl PluginCategory {
    fn contains(self, registry: &PluginRegistry, id: &str) -> bool {
        registry.is_bundled(id) == (self == Self::Official)
    }

    fn id(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Mine => "mine",
        }
    }
}

#[derive(Default)]
pub(crate) struct PluginEditor {
    pub selected: Option<String>,
    pub section: Section,
    pub category: PluginCategory,
    pub checked: std::collections::BTreeSet<PluginKey>,
}

impl Explorer {
    pub(crate) fn render_plugins(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let registry = PluginRegistry::from_settings(&self.settings);
        let mut rows = PluginRows::new(&self.form["plugin-filter-settings"].read(cx).value());
        let packages = self.render_plugin_packages(&registry, &mut rows, window, cx);
        let sections = [
            rows.section(|rows| self.render_skin_plugins(rows, cx)),
            rows.section(|rows| self.render_icon_plugins(rows, cx)),
            rows.section(|rows| self.render_theme_plugins(rows, cx)),
            rows.section(|rows| self.render_material_plugins(rows, cx)),
            rows.section(|rows| self.render_menu_plugins(rows, cx)),
            rows.section(|rows| self.render_language_plugins(rows, cx)),
        ];
        let code = if self.plugin_editor.category == PluginCategory::Official
            || !self.plugin_workbench.diagnostics.is_empty()
        {
            Some(self.render_code_plugins(&mut rows, cx))
        } else {
            rows.section(|rows| self.render_code_plugins(rows, cx))
        };
        let content =
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .children(
                            [
                                (PluginCategory::Official, "官方提供", "Official"),
                                (PluginCategory::Mine, "我的插件", "My plugins"),
                            ]
                            .into_iter()
                            .map(|(category, zh, en)| {
                                MaterialButton::new(format!("plugin-category:{}", category.id()))
                                    .variant(if self.plugin_editor.category == category {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .aria_selected(self.plugin_editor.category == category)
                                    .child(self.t(zh, en))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.plugin_editor.category = category;
                                        this.plugin_editor.checked.clear();
                                        cx.notify();
                                    }))
                                    .map(|view| {
                                        crate::ui_test::probe(
                                            format!("plugin-category:{}", category.id()),
                                            view,
                                        )
                                    })
                            }),
                        )
                        .child(div().flex_1())
                        .when(
                            self.plugin_editor.category == PluginCategory::Mine,
                            |view| {
                                view.child(
                                    MaterialButton::new("plugin-install")
                                        .variant(ButtonVariant::Filled)
                                        .icon(icon("add"))
                                        .child(self.t("安装插件…", "Install plugin…"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.choose_plugin_package(cx)
                                        }))
                                        .map(|view| crate::ui_test::probe("plugin-install", view)),
                                )
                            },
                        ),
                )
                .child(self.setting_switch(
                    "showMorePalettes",
                    "显示更多配色",
                    "在外观中显示主题插件配色库，关闭不影响当前配色。",
                    cx,
                ))
                .child(
                    TextField::new(
                        "plugin-filter-settings",
                        &self.form["plugin-filter-settings"],
                    )
                    .placeholder(self.t(
                        "搜索插件名称、ID 或说明",
                        "Search plugin name, ID or description",
                    ))
                    .outlined()
                    .w_full()
                    .map(|view| crate::ui_test::probe("plugin-filter-settings", view)),
                )
                .child(self.render_official_plugin_actions(rows, cx))
                .child(packages)
                .children(sections.into_iter().flatten())
                .children(code);
        content
            .child(self.setting_anchor("workbenchProfiles", self.render_workbench_profiles(cx)))
            .into_any_element()
    }
}
