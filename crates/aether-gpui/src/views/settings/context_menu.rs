use super::*;

impl Explorer {
    pub(super) fn render_context_menu_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        self.appearance_section("touch_app", "右键菜单", "Context menu")
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        (false, "material", "MD 菜单（默认）", "MD menu (default)"),
                        (true, "system", "系统菜单", "System menu"),
                    ]
                    .into_iter()
                    .map(|(system, id, zh, en)| {
                        let selected = self.settings.bool("useSystemContextMenu") == system;
                        let id = format!("settings-menu-{id}");
                        MaterialButton::new(id.clone())
                            .variant(ButtonVariant::Tonal)
                            .toggle(true)
                            .selected(selected)
                            .disabled(self.settings_edit_in_progress())
                            .child(self.t(zh, en))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.settings.bool("useSystemContextMenu") != system {
                                    this.set_setting("useSystemContextMenu", system.into(), cx);
                                }
                            }))
                            .map(|button| crate::ui_test::probe(id, button))
                    }),
                ),
            )
            .child(
                div().text_size(theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "默认使用 MD 菜单。安装或启用系统菜单插件不会改变此选择。",
                        "MD menus are the default. Installing or enabling a system menu plugin does not change this choice.",
                    )),
            )
            .map(|view| self.setting_anchor("useSystemContextMenu", view))
    }
}
