use super::{catalogs::COLOR_ROLES, *};
use aether_core::Settings;
use serde_json::json;

fn palette_updates(palette: &Value) -> Vec<(&'static str, Value)> {
    COLOR_ROLES
        .iter()
        .map(|key| {
            (
                *key,
                palette["colors"].get(*key).cloned().unwrap_or(Value::Null),
            )
        })
        .chain(std::iter::once((
            "accentColor",
            palette["accentColor"].clone(),
        )))
        .collect()
}

fn palette_matches(settings: &Settings, palette: &Value) -> bool {
    palette_updates(palette).iter().all(|(key, value)| {
        if *key == "accentColor" {
            return value.as_str().and_then(theme::parse_hex) == Some(theme::seed(settings));
        }
        let current = settings.values.get(*key).unwrap_or(&Value::Null);
        if current.is_null() || value.is_null() {
            current == value
        } else {
            current.as_str().and_then(theme::parse_rgba)
                == value.as_str().and_then(theme::parse_rgba)
        }
    })
}

impl Explorer {
    pub(super) fn render_saved_palettes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scroll = window
            .use_keyed_state("settings-saved-palettes-scroll", cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let palettes = self.settings.values["customColorPalettes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let active = palettes
            .iter()
            .position(|palette| palette_matches(&self.settings, palette));
        let status = active
            .map(|index| {
                let name = palettes[index]["name"].as_str().unwrap_or_default();
                if self.language == Language::Chinese {
                    format!("当前配置：{name}")
                } else {
                    format!("Current palette: {name}")
                }
            })
            .unwrap_or_else(|| {
                self.t(
                    "当前配色有未保存的更改",
                    "Current colors have unsaved changes",
                )
            });
        let save = MaterialButton::new("save-palette")
            .variant(ButtonVariant::Tonal)
            .icon(icon("save"))
            .child(tr("保存当前配色"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_preference_edit(PreferenceEdit::Palette, window, cx)
            }));
        let reset = MaterialButton::new("reset-color-roles")
            .variant(ButtonVariant::Text)
            .child(tr("重置细节颜色"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.preference_batch(
                    COLOR_ROLES.iter().map(|key| (*key, Value::Null)).collect(),
                    cx,
                )
            }));
        let mut section = self
            .settings_section("collections_bookmark", "配色配置", "Saved palettes")
            .pt_4()
            .border_t_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35))
            .child(
                div()
                    .id("settings-palette-status")
                    .role(accesskit::Role::Label)
                    .aria_label(status.clone())
                    .text_size(crate::theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(status),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(crate::ui_test::probe("save-palette", save))
                    .child(crate::ui_test::probe("reset-color-roles", reset)),
            )
            .when(palettes.is_empty(), |section| {
                section.child(
                    div()
                        .text_size(crate::theme::text_size(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(
                            "保存一套配色后，可在这里选择和切换。",
                            "Save a palette to select and switch it here.",
                        )),
                )
            });
        if !palettes.is_empty() {
            let options =
                div()
                    .id("settings-saved-palettes-list")
                    .max_h(px(160.))
                    .overflow_y_scroll()
                    .map(|view| gpui_kit_material::components::contain_scroll(view, &scroll))
                    .child(
                        Self::settings_grid(window)
                            .pr(px(scrollbars::GUTTER))
                            .children(palettes.into_iter().enumerate().map(|(index, palette)| {
                                let selected = active == Some(index);
                                let remove_id = palette["id"].clone();
                                let name = palette["name"].as_str().unwrap_or_default().to_owned();
                                let seed = theme::parse_hex(
                                    palette["accentColor"].as_str().unwrap_or_default(),
                                )
                                .unwrap_or(theme::DEFAULT_SEED);
                                let mut snapshot = self.settings.clone();
                                for (key, value) in palette_updates(&palette) {
                                    snapshot.values.insert(key.into(), value);
                                }
                                let tokens = theme::preview_tokens(seed, self.dark, &snapshot);
                                let button = MaterialButton::new(("apply-palette", index))
                                    .variant(if selected {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .tone(ButtonTone::Neutral)
                                    .toggle(true)
                                    .selected(selected)
                                    .accessibility_label(name.clone())
                                    .flex_1()
                                    .min_w_0()
                                    .h_auto()
                                    .min_h(px(48.))
                                    .rounded(px(12.))
                                    .px_2()
                                    .py_1()
                                    .justify_start()
                                    .gap_2()
                                    .child(
                                        icon(if selected {
                                            "radio_button_checked"
                                        } else {
                                            "radio_button_unchecked"
                                        })
                                        .size(px(18.)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .truncate()
                                                    .text_size(crate::theme::text_size(14.))
                                                    .child(name),
                                            )
                                            .child(
                                                div().flex().gap_1().children(
                                                    [
                                                        rgb(seed),
                                                        tokens.panel,
                                                        tokens.text,
                                                        tokens.selected_bg,
                                                        tokens.icon,
                                                    ]
                                                    .into_iter()
                                                    .map(|value| {
                                                        div()
                                                            .size(px(12.))
                                                            .flex_shrink_0()
                                                            .rounded_full()
                                                            .border_1()
                                                            .border_color(color(
                                                                ColorRole::OUTLINE_VARIANT,
                                                            ))
                                                            .bg(value)
                                                    }),
                                                ),
                                            ),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.preference_batch(palette_updates(&palette), cx)
                                    }));
                                let remove = IconButton::new(
                                    ("remove-palette", index),
                                    icon("delete"),
                                    self.t("删除配色", "Delete palette"),
                                )
                                .button_size(ButtonSize::Small)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let mut palettes = this.settings.values["customColorPalettes"]
                                        .as_array()
                                        .cloned()
                                        .unwrap_or_default();
                                    palettes.retain(|p| p["id"] != remove_id);
                                    this.set_setting("customColorPalettes", json!(palettes), cx);
                                }));
                                div()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(crate::ui_test::probe(("apply-palette", index), button))
                                    .child(crate::ui_test::probe(("remove-palette", index), remove))
                            })),
                    );
            section = section.child(
                div()
                    .relative()
                    .min_w_0()
                    .child(crate::ui_test::probe(
                        "settings-saved-palettes-list",
                        options,
                    ))
                    .child(scrollbars::on_hover(
                        gpui_kit::base::Scrollbar::vertical(&scroll)
                            .id("settings-saved-palettes-scrollbar"),
                        "settings-saved-palettes-scroll-area",
                    )),
            );
        }
        crate::ui_test::probe("settings-saved-palettes", section)
    }
}

#[cfg(test)]
mod tests {
    use super::{COLOR_ROLES, palette_matches, palette_updates};
    use aether_core::Settings;
    use serde_json::{Value, json};

    #[test]
    fn saved_selection_compares_every_override_and_alpha() {
        let mut settings = Settings::default();
        let mut palette = json!({"accentColor": settings.string("accentColor"), "colors": {}});
        assert!(palette_matches(&settings, &palette));
        for &role in COLOR_ROLES {
            settings.set(role, json!("#648BB94D")).unwrap();
            assert!(!palette_matches(&settings, &palette), "{role}");
            palette["colors"][role] = json!("#648bb94d");
            assert!(palette_matches(&settings, &palette), "{role}");
            settings.set(role, json!("#648BB9FF")).unwrap();
            assert!(!palette_matches(&settings, &palette), "alpha {role}");
            settings.set(role, Value::Null).unwrap();
            palette["colors"].as_object_mut().unwrap().remove(role);
        }
        settings.set("accentColor", json!("#AABBCC")).unwrap();
        assert!(!palette_matches(&settings, &palette));
    }

    #[test]
    fn selecting_snapshot_clears_missing_overrides() {
        let palette = json!({"accentColor": "#648BB9", "colors": {"colorPanelBg":"#648BB94D"}});
        let updates = palette_updates(&palette);
        assert_eq!(updates.len(), COLOR_ROLES.len() + 1);
        assert!(updates.contains(&("colorPanelBg", json!("#648BB94D"))));
        assert!(updates.contains(&("colorTextPrimary", Value::Null)));
        assert!(updates.contains(&("accentColor", json!("#648BB9"))));
    }
}
