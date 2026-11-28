use super::*;

impl Explorer {
    pub(super) fn render_terminal_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap_2()
            .child(self.section_title("终端应用", "Terminal application"))
            .child(div().flex().flex_wrap().gap_2().children(
                aether_platform_macos::terminal::installed().into_iter().enumerate().map(|(index, (name, _))| {
                    let selected = self.settings.string("terminalApp") == name;
                    MaterialButton::new(("terminal-choice", index))
                        .variant(if selected {ButtonVariant::Tonal} else {ButtonVariant::Outlined})
                        .button_size(ButtonSize::Small).child(name.clone())
                        .on_click(cx.listener(move |this, _, _, cx| this.set_setting("terminalApp", name.clone().into(), cx)))
                })))
            .child(MaterialButton::new("terminal-choose-app").variant(ButtonVariant::Text)
                .icon(icon("folder_open")).child(self.t("选择其他应用…", "Choose another application…"))
                .on_click(cx.listener(|this, _, _, cx| {
                    match aether_platform_macos::dialogs::choose_application() {
                        Ok(Some(path)) => match aether_core::Settings::local_path_value(&path) {
                            Ok(value) => this.set_setting("terminalApp", value, cx),
                            Err(error) => { this.error = Some(error.to_string()); cx.notify(); }
                        },
                        Ok(None) => {},
                        Err(error) => { this.error = Some(error.to_string()); cx.notify(); }
                    }
                })))
            .when(self.settings.local_path("terminalApp").is_some(), |d| d.child(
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
                            store.save_settings(&aether_core::Settings::default(), revision).map_err(|error| error.to_string())?;
                            Ok(ai.cleanup_credentials().err().map(|error| error.to_string()))
                        }, |this, result, cx| match result {
                            Ok(cleanup_error) => {
                                this.reload_settings(cx);
                                this.notice = Some(this.t("偏好设置已重置", "Preferences reset"));
                                if let Some(error) = cleanup_error { this.error = Some(error); }
                            },
                            Err(error) => this.error = Some(error),
                        }, cx);
                    });
                }).detach();
            })).into_any_element()
    }
}
