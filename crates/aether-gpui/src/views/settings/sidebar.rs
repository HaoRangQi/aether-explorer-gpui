use super::*;
use aether_core::plugins::PluginRegistry;

impl Explorer {
    pub(super) fn render_sidebar_settings(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = PluginRegistry::from_settings(&self.settings);
        let selected = registry
            .packages
            .iter()
            .find(|p| self.plugin_editor.selected.as_deref() == Some(&p.id))
            .or_else(|| {
                registry
                    .packages
                    .iter()
                    .find(|p| registry.active.as_deref() == Some(&p.id))
            })
            .or_else(|| registry.packages.first());
        let mut content = div().w_full().max_w(px(680.)).flex().flex_col().gap_4();
        if let Some(package) = selected {
            let id = &package.id;
            let active = registry.active.as_deref() == Some(id);
            let export = id.clone();
            let reset = id.clone();
            content = content
                .child(div().flex().flex_wrap().items_center().gap_2().children(
                    registry.packages.iter().map(|p| {
                        let choose = p.id.clone();
                        MaterialButton::new(format!("sidebar-layout-select:{}", p.id))
                            .variant(if p.id == *id { ButtonVariant::Tonal } else { ButtonVariant::Outlined })
                            .aria_selected(p.id == *id)
                            .child(p.name.clone())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.plugin_editor.selected = Some(choose.clone());
                                cx.notify();
                            }))
                            .map(|view| crate::ui_test::probe(format!("sidebar-layout-select:{}", p.id), view))
                    }),
                ))
                .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(if active {
                        self.t("正在使用 · 调整会自动保存", "In use · Changes save automatically")
                    } else {
                        self.t("未启用 · 调整仅保存到这套布局，在插件页启用后生效", "Disabled · Changes are saved to this layout. Enable it in Plugins to apply.")
                    }));
            if let Some(layout) = registry.layout(id) {
                content = content.child(self.render_sidebar_plugin_editor(id, layout, window, cx));
            }
            content = content.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35))
                    .child(
                        MaterialButton::new("plugin-export")
                            .variant(ButtonVariant::Text)
                            .child(self.t("导出布局…", "Export layout…"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.export_plugin_package(&export, cx)
                            }))
                            .map(|view| crate::ui_test::probe("plugin-export", view)),
                    )
                    .child(
                        MaterialButton::new("plugin-reset")
                            .variant(ButtonVariant::Text)
                            .child(self.t("恢复布局默认", "Reset layout defaults"))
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
            );
        } else {
            content = content.child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("安装侧栏布局后，可在这里调整分组、入口顺序和显示内容。", "Install a sidebar layout to arrange groups, reorder entries and choose what is shown here.")));
        }
        self.appearance_section("view_sidebar", "侧栏布局", "Sidebar layout")
            .child(content)
            .child(
                MaterialButton::new("sidebar-manage-plugins")
                    .variant(ButtonVariant::Text)
                    .child(self.t("管理侧栏插件", "Manage sidebar plugins"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings_section = 8;
                        cx.notify();
                    }))
                    .map(|view| crate::ui_test::probe("sidebar-manage-plugins", view)),
            )
            .map(|view| crate::ui_test::probe("settings-card-sidebar", view))
            .into_any_element()
    }
}
