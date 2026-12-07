//! 声明式插件管理。安装与用户配置共用既有 Settings/Store。
mod actions;
mod contributions;
mod editor;
mod materials;
mod official;
mod packages;
mod preview;
mod relations;
mod results;
pub(crate) mod reviewed;
mod row;
pub(crate) mod runtime;
mod session;
mod themes;
mod workbench;

use crate::{
    app::Explorer,
    views::{chrome::sidebar::section_labels, icon},
};
use aether_core::plugins::{
    PluginPackage, PluginRegistry,
    sidebar::{Section, SidebarLayout},
};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::prelude::*;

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
}

impl Explorer {
    fn selected_plugin<'a>(&self, registry: &'a PluginRegistry) -> Option<&'a str> {
        let packages = registry
            .packages
            .iter()
            .filter(|p| self.plugin_editor.category.contains(registry, &p.id));
        packages
            .clone()
            .find(|p| self.plugin_editor.selected.as_deref() == Some(&p.id))
            .or_else(|| {
                packages
                    .clone()
                    .find(|p| registry.active.as_deref() == Some(&p.id))
            })
            .or_else(|| packages.clone().next())
            .map(|p| p.id.as_str())
    }

    pub(crate) fn render_plugins(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let registry = PluginRegistry::from_settings(&self.settings);
        let selected = self.selected_plugin(&registry).map(str::to_owned);
        let mut content =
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
                            self.plugin_editor.category == PluginCategory::Official,
                            |view| view.child(self.render_official_plugin_actions(cx)),
                        )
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
                .child(self.render_plugin_packages(&registry, selected.as_deref(), window, cx));
        content = content
            .child(self.render_theme_plugins(cx))
            .child(self.render_material_plugins(cx))
            .child(self.render_code_plugins(cx))
            .child(self.render_workbench_profiles(cx));
        if let Some(id) = selected
            && let Some(layout) = registry.layout(&id)
        {
            content = content.child(self.plugin_configuration(&registry, &id, layout, window, cx));
        }
        content.into_any_element()
    }

    fn plugin_configuration(
        &self,
        registry: &PluginRegistry,
        id: &str,
        layout: &SidebarLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = registry.active.as_deref() == Some(id);
        let export = id.to_owned();
        let reset = id.to_owned();
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(if active {
                                self.t(
                                    "调整会立即应用并自动保存",
                                    "Changes apply immediately and save automatically",
                                )
                            } else {
                                self.t(
                                    "尚未启用，调整仅保存到这套配置",
                                    "Disabled — changes are saved to this configuration",
                                )
                            }),
                    )
                    .child(
                        MaterialButton::new("plugin-export")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .child(self.t("导出插件…", "Export plugin…"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.export_plugin_package(&export, cx)
                            }))
                            .map(|view| crate::ui_test::probe("plugin-export", view)),
                    )
                    .child(
                        MaterialButton::new("plugin-reset")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .child(self.t("恢复插件默认", "Reset plugin defaults"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_plugins(
                                    |registry| {
                                        registry.reset(&reset);
                                        Ok(())
                                    },
                                    cx,
                                );
                            }))
                            .map(|view| crate::ui_test::probe("plugin-reset", view)),
                    ),
            )
            .child(self.render_sidebar_plugin_editor(id, layout, window, cx))
            .into_any_element()
    }
}
