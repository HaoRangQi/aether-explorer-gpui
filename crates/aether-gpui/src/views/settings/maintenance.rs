use super::*;

impl Explorer {
    fn terminal_catalog() -> Vec<String> {
        aether_platform_macos::terminal::installed()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    fn select_terminal_option(&mut self, value: &str, remove: bool, cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        let installed = Self::terminal_catalog();
        let result = if remove {
            next.remove_terminal(value, &installed)
        } else {
            next.remember_terminal(value, &installed)
        };
        match result {
            Ok(()) => {
                self.settings = next;
                self.set_setting(
                    "terminalOptions",
                    self.settings.values["terminalOptions"].clone(),
                    cx,
                );
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn render_terminal_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap_2()
            .child(div().flex().flex_wrap().gap_2().children(
                self.settings.terminal_options(&Self::terminal_catalog()).into_iter().enumerate().map(|(index, value)| {
                    let name = aether_core::settings::terminals::label(&value);
                    let selected = self.settings.string("terminalApp") == value
                        || (aether_core::settings::terminals::is_system(&value) && aether_core::settings::terminals::is_system(self.settings.string("terminalApp")));
                    let select = value.clone();
                    div().flex().items_center().rounded_full().pr_1()
                        .bg(color(if selected { ColorRole::PRIMARY_CONTAINER } else { ColorRole::SURFACE_CONTAINER_HIGH }))
                        .child(MaterialButton::new(("terminal-choice", index))
                        .variant(ButtonVariant::Text)
                        .text_color(color(if selected { ColorRole::ON_PRIMARY_CONTAINER } else { ColorRole::ON_SURFACE_VARIANT }))
                        .button_size(ButtonSize::Small).min_h(px(40.)).child(name.clone()).accessibility_label(format!("{name} · {value}"))
                        .disabled(self.settings_saving || self.settings_dirty)
                        .on_click(cx.listener(move |this, _, _, cx| this.select_terminal_option(&select, false, cx)))
                        .map(|button| crate::ui_test::probe(("terminal-choice", index), button)))
                        .when(!aether_core::settings::terminals::is_system(&value), |row| row.child(
                            IconButton::new(("terminal-remove", index), icon("close"), format!("{} {name}", self.t("移除选项", "Remove option")))
                                .button_size(ButtonSize::ExtraSmall).min_h(px(32.))
                                .text_color(color(if selected { ColorRole::ON_PRIMARY_CONTAINER } else { ColorRole::ON_SURFACE_VARIANT }))
                                .disabled(self.settings_saving || self.settings_dirty)
                                .on_click(cx.listener(move |this, _, _, cx| this.select_terminal_option(&value, true, cx)))
                                .map(|button| crate::ui_test::probe(("terminal-remove", index), button))))
                        .map(|chip| crate::ui_test::probe(("terminal-option-chip", index), chip))
                })))
            .when_some(self.settings.local_path("terminalApp"), |d, path| {
                let name = path.file_stem().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
                d.child(div().id("selected-terminal-app").role(accesskit::Role::Group).aria_label(format!("{name} · {}", path.display())).w_full().min_w_0().flex().items_center().gap_3().p_3()
                    .rounded(px(14.)).bg(color(ColorRole::PRIMARY_CONTAINER))
                    .child(icon("check_circle").size(px(20.)).color(color(ColorRole::ON_PRIMARY_CONTAINER)))
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_1()
                        .text_color(color(ColorRole::ON_PRIMARY_CONTAINER))
                        .child(crate::ui_test::probe("terminal-current-app", div().truncate().font_weight(FontWeight::MEDIUM).child(name)))
                        .child(div().truncate().text_size(px(12.)).child(path.display().to_string()))))
            })
            .child(MaterialButton::new("terminal-choose-app").variant(ButtonVariant::Tonal).w_full()
                .icon(icon("folder_open")).child(self.t("选择其他应用…", "Choose another application…"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.native_dialog(aether_platform_macos::dialogs::choose_application(), cx, move |this, result, cx| match result {
                        Ok(Some(path)) => match aether_core::Settings::local_path_value(&path) {
                            Ok(value) => this.select_terminal_option(value.as_str().expect("encoded local path"), false, cx),
                            Err(error) => { this.error = Some(crate::i18n::display_error(error)); cx.notify(); }
                        },
                        Ok(None) => {},
                        Err(error) => { this.error = Some(crate::i18n::display_error(error)); cx.notify(); }
                    })
                })).map(|element| crate::ui_test::probe("terminal-choose-app", element)))
            .when(self.settings.local_path("terminalApp").is_some_and(|path| !aether_platform_macos::terminal::is_otty_application(&path)), |d| d.child(
                div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t("自选应用仅打开目录；启动命令需要受支持的终端。", "Custom applications open folders only; startup commands require a supported terminal."))))
            .into_any_element()
    }

    pub(super) fn render_reset_preferences(&self, cx: &mut Context<Self>) -> AnyElement {
        MaterialButton::new("reset-preferences").variant(ButtonVariant::Text)
            .icon(icon("restart_alt")).child(self.t("重置全部偏好设置…", "Reset all preferences…"))
            .disabled(self.settings_saving || self.settings_dirty)
            .on_click(cx.listener(|this, _, window, cx| {
                if crate::views::native::active_tasks(&this.services) {
                    this.error = Some(this.t("请先等待任务结束，再重置设置。", "Wait for active tasks to finish before resetting preferences."));
                    cx.notify(); return;
                }
                let answer = window.prompt(PromptLevel::Warning,
                    &this.t("重置全部偏好设置？", "Reset all preferences?"),
                    Some(&this.t("外观、快捷行为、扩展、语言包和 AI 配置将恢复默认；收藏、历史和远程连接保留。", "Appearance, behavior, extensions, language packs and AI configuration will reset. Favorites, history and remote connections remain.")),
                    &[PromptButton::cancel(this.t("取消", "Cancel")), PromptButton::new(this.t("重置设置", "Reset"))], cx);
                cx.spawn(async move |this, cx| {
                    if answer.await.ok() != Some(1) { return; }
                    let _ = this.update(cx, |this, cx| {
                        let store = this.services.store.clone();
                        let ai = this.services.ai.clone();
                        let revision = this.settings.revision;
                        this.job(move || {
                            store.save_settings(&aether_core::Settings::default(), revision).map_err(crate::i18n::UiError::from)?;
                            Ok(ai.cleanup_credentials().err())
                        }, |this, result, cx| match result {
                            Ok(cleanup_error) => {
                                this.reload_settings(cx);
                                this.show_notice(this.t("偏好设置已重置", "Preferences reset"), cx);
                                if let Some(error) = cleanup_error { this.error = Some(crate::i18n::app_error(&error)); }
                            },
                            Err(error) => this.error = Some(error),
                        }, cx);
                    });
                }).detach();
            })).into_any_element()
    }
}
