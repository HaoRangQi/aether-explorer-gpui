use super::*;
use aether_core::icon_plugins::{IconRegistry, original_package};

impl Explorer {
    pub(super) fn render_icon_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = IconRegistry::from_settings(&self.settings);
        let choices = std::iter::once((None, original_package())).chain(
            registry
                .packages
                .iter()
                .filter(|entry| entry.enabled)
                .map(|entry| (Some(entry.package.id.as_str()), &entry.package)),
        );
        self.appearance_section("folder", "图标", "Icons")
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(choices.map(|(id, package)| {
                        let selected = registry.active.as_deref() == id;
                        let label = match id {
                            None => self.t("默认图标", "Default icons"),
                            Some("official.icons-soft-color") => {
                                self.t("图标－轻彩", "Icons – Soft color")
                            }
                            Some(_) => package.name.clone(),
                        };
                        let probe = id.map_or_else(
                            || "settings-icons-default".to_owned(),
                            |id| format!("settings-icons:{id}"),
                        );
                        let id = id.map(str::to_owned);
                        MaterialButton::new(probe.clone())
                            .variant(ButtonVariant::Tonal)
                            .toggle(true)
                            .selected(selected)
                            .disabled(self.settings_edit_in_progress())
                            .w(px(220.))
                            .h_auto()
                            .px_4()
                            .py_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .aria_label(label.clone())
                            .child(div().flex().items_center().gap_2().children(
                                ["folder", "document", "image", "code", "archive"].map(|role| {
                                    crate::views::appearance::file_icons::preview(
                                        package, role, 28.,
                                    )
                                }),
                            ))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_icon_plugins(
                                    |registry| registry.select(id.as_deref()),
                                    cx,
                                );
                            }))
                            .map(|button| crate::ui_test::probe(probe, button))
                    })),
            )
            .map(|view| self.setting_anchor("fileIcons", view))
    }
}
