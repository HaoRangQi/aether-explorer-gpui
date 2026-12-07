use super::*;
use aether_core::settings::shortcuts::SHORTCUTS;
use serde_json::json;

impl Explorer {
    pub(crate) fn shortcut_recorder(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let owner = window.window_handle().window_id();
        let entity = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle().window_id() != owner {
                return;
            }
            let _ = entity.update(cx, |this, cx| {
                if this.shortcut_edit.is_some()
                    && this.page == crate::state::Page::Settings
                    && this.settings_section == 2
                    && this.dialog.is_none()
                {
                    window.prevent_default();
                    this.capture_shortcut(&event.keystroke, cx);
                } else {
                    this.shortcut_edit = None;
                }
            });
        })
    }

    pub(crate) fn show_shortcut_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = crate::state::Page::Settings;
        self.settings_section = 2;
        self.shortcut_edit = None;
        self.shortcut_error = None;
        self.workspace_focus.focus(window, cx);
        cx.notify();
    }

    fn update_shortcuts(&mut self, value: Value, cx: &mut Context<Self>) {
        match self
            .settings
            .clone()
            .set("shortcutOverrides", value.clone())
        {
            Ok(()) => {
                self.shortcut_edit = None;
                self.shortcut_error = None;
                self.set_setting("shortcutOverrides", value, cx);
            }
            Err(error) => {
                self.shortcut_error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    fn capture_shortcut(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(id) = self.shortcut_edit else {
            return;
        };
        cx.stop_propagation();
        let key = keystroke.key.as_str();
        if key == "escape" {
            self.shortcut_edit = None;
            self.shortcut_error = None;
            cx.notify();
        } else if !keystroke.is_modifier_key() {
            let mut value = self.settings.values["shortcutOverrides"].clone();
            value[id] = json!([keystroke.unparse(cx.platform_info().os)]);
            self.update_shortcuts(value, cx);
        }
    }

    pub(super) fn render_shortcut_settings(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let os = cx.platform_info().os;
        let columns = if window.viewport_size().width >= px(1100.) {
            2
        } else {
            1
        };
        let content = Self::settings_surface().gap_0()
            .child(div().flex().items_center().justify_between().gap_3().pb_2()
                .child(div().flex_1().min_w_0().text_size(theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t("点击快捷键后按下新的组合键，Escape 取消。", "Click a shortcut and press a new combination. Escape cancels.")))
                .child(MaterialButton::new("shortcuts-reset-all").variant(ButtonVariant::Tonal)
                    .button_size(ButtonSize::ExtraSmall).min_h(px(32.)).flex_shrink_0().icon(icon("restart_alt"))
                    .child(self.t("恢复默认快捷键", "Restore defaults"))
                    .disabled(self.settings_saving || self.settings_dirty)
                    .on_click(cx.listener(|this, _, _, cx| this.update_shortcuts(json!({}), cx)))
                    .map(|button| crate::ui_test::probe("shortcuts-reset-all", button))))
            .when_some(self.shortcut_error.as_ref(), |card, error| card.child(crate::ui_test::probe("shortcut-error",
                div().text_size(theme::text_size(13.)).text_color(color(ColorRole::ERROR)).child(error.clone()))))
            .child(div().w_full().min_w_0().grid().grid_cols(columns).gap_x_6().gap_y_0()
                .children(SHORTCUTS.iter().enumerate().map(|(index, command)| {
                let id = command.id;
                let editing = self.shortcut_edit == Some(id);
                let keys = command.keys(&self.settings).iter().map(|raw| {
                    Keystroke::parse_with_os(raw, os).map(|key| key.display(os).to_string()).unwrap_or_else(|_| raw.clone())
                }).collect::<Vec<_>>().join(" / ");
                let customized = self.settings.values["shortcutOverrides"].get(id).is_some();
                Self::settings_control().px_1().py_1().flex().items_center().gap_2()
                    .child(div().flex_1().min_w_0().text_size(theme::text_size(14.)).child(self.t(command.zh, command.en)))
                    .child(MaterialButton::new(("shortcut-key", index))
                        .variant(if editing { ButtonVariant::Filled } else { ButtonVariant::Tonal })
                        .button_size(ButtonSize::ExtraSmall).min_h(px(32.)).w(px(112.)).flex_shrink_0()
                        .child(if editing { self.t("按下新快捷键…", "Press a shortcut…") } else if keys.is_empty() { self.t("未设置", "Unassigned") } else { keys })
                        .disabled(self.settings_saving || self.settings_dirty)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.shortcut_edit = Some(id);
                            this.shortcut_error = None;
                            this.workspace_focus.focus(window, cx);
                            cx.notify();
                        }))
                        .map(|button| crate::ui_test::probe(("shortcut-key", index), button)))
                    .child(IconButton::new(("shortcut-reset", index), icon("undo"), self.t("恢复此项默认快捷键", "Restore this shortcut"))
                        .button_size(ButtonSize::ExtraSmall).min_h(px(32.)).flex_shrink_0().disabled(!customized || self.settings_saving || self.settings_dirty)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut value = this.settings.values["shortcutOverrides"].clone();
                            value.as_object_mut().expect("validated shortcut overrides").remove(id);
                            this.update_shortcuts(value, cx);
                        }))
                        .map(|button| crate::ui_test::probe(("shortcut-reset", index), button)))
                    .map(|row| crate::ui_test::probe(("shortcut-row", index), row))
                    .map(|row| self.setting_anchor(command.id, row))
            })))
            .child(div().pt_2().text_size(theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("文本编辑、方向键、Escape 和视图缩放保持各自的系统操作。", "Text editing, arrow keys, Escape and view zoom keep their contextual controls.")));
        crate::ui_test::probe(
            "settings-card-shortcuts",
            self.settings_section("keyboard", "快捷键", "Keyboard shortcuts")
                .child(content),
        )
        .map(|view| self.setting_anchor("shortcuts", view))
        .into_any_element()
    }
}
