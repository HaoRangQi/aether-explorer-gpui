use super::*;

impl Explorer {
    fn terminal_catalog() -> Vec<String> {
        aether_platform::terminal::installed()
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

    pub(super) fn render_terminal_picker(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let options = self
            .settings
            .terminal_options(&Self::terminal_catalog())
            .into_iter()
            .map(|value| {
                let path = aether_platform::terminal::application_path(&value);
                (value, path)
            })
            .collect::<Vec<_>>();
        let applications = options
            .iter()
            .filter_map(|(value, path)| {
                path.as_ref()
                    .map(|path| aether_platform::workspace::OpenWithApplication {
                        name: aether_core::settings::terminals::label(value),
                        path: path.clone(),
                        bundle_id: None,
                        is_default: false,
                    })
            })
            .collect::<Vec<_>>();
        self.cache_application_icons(&applications);
        div().flex().flex_col().gap_2()
            .child(div().flex().flex_wrap().gap_2().children(
                options.into_iter().enumerate().map(|(index, (value, path))| {
                    let name = aether_core::settings::terminals::label(&value);
                    let selected = self.settings.string("terminalApp") == value
                        || (aether_core::settings::terminals::is_system(&value) && aether_core::settings::terminals::is_system(self.settings.string("terminalApp")));
                    let select = value.clone();
                    div().flex().items_center().rounded_full().pr_1()
                        .bg(color(if selected { ColorRole::PRIMARY_CONTAINER } else { ColorRole::SURFACE_CONTAINER_HIGH }))
                        .child(MaterialButton::new(("terminal-choice", index))
                        .variant(ButtonVariant::Text)
                        .text_color(color(if selected { ColorRole::ON_PRIMARY_CONTAINER } else { ColorRole::ON_SURFACE_VARIANT }))
                        .button_size(ButtonSize::Small).min_h(px(44.)).gap_2()
                        .child(path.as_ref().and_then(|path| self.application_icon(path, 28.))
                            .map(|image| crate::ui_test::probe(format!("terminal-choice-icon-{index}"), image))
                            .unwrap_or_else(|| icon("terminal").size(px(28.)).into_any_element()))
                        .child(name.clone()).accessibility_label(format!("{name} · {value}"))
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
                    this.native_dialog(aether_platform::dialogs::choose_application(), cx, move |this, result, cx| match result {
                        Ok(Some(path)) => match aether_core::Settings::local_path_value(&path) {
                            Ok(value) => this.select_terminal_option(value.as_str().expect("encoded local path"), false, cx),
                            Err(error) => { this.error = Some(crate::i18n::display_error(error)); cx.notify(); }
                        },
                        Ok(None) => {},
                        Err(error) => { this.error = Some(crate::i18n::display_error(error)); cx.notify(); }
                    })
                })).map(|element| crate::ui_test::probe("terminal-choose-app", element)))
            .when(self.settings.local_path("terminalApp").is_some_and(|path| !aether_platform::terminal::is_otty_application(&path)), |d| d.child(
                div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t("自选应用仅打开目录；启动命令需要受支持的终端。", "Custom applications open folders only; startup commands require a supported terminal."))))
            .into_any_element()
    }

    fn request_reset_preferences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if crate::views::native::active_tasks(&self.services) {
            self.error = Some(self.t(
                "请先等待任务结束，再重置设置。",
                "Wait for active tasks to finish before resetting preferences.",
            ));
            cx.notify();
            return;
        }
        self.clear_settings_search(window, cx);
        self.show_dialog(Dialog::ResetPreferences(self.settings.revision), window, cx);
    }

    pub(super) fn render_reset_preferences(
        &self,
        id: &'static str,
        nav: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let button = MaterialButton::new(id)
            .variant(ButtonVariant::Text)
            .icon(icon("restart_alt"))
            .child(self.t("还原初始设置…", "Restore initial settings…"))
            .disabled(self.settings_edit_in_progress() || self.dialog_busy)
            .on_click(
                cx.listener(|this, _, window, cx| this.request_reset_preferences(window, cx)),
            );
        let button = if nav {
            button
                .w_full()
                .min_w_0()
                .h(px(36.))
                .flex_shrink_0()
                .justify_start()
                .px_3()
                .gap_3()
                .rounded(px(26.))
                .text_size(crate::theme::text_size(14.))
        } else {
            button
        };
        button
            .map(|button| crate::ui_test::probe(id, button))
            .into_any_element()
    }

    pub(crate) fn render_reset_preferences_review(&self) -> AnyElement {
        div().flex().flex_col().gap_3()
            .child(self.t(
                "外观、壁纸、MD 菜单、字体、快捷键、终端、声明式插件和 AI 配置将还原为初始设置。",
                "Appearance, wallpaper, MD menus, fonts, shortcuts, terminal, declarative plugins and AI configuration will return to their initial settings.",
            ))
            .child(self.t(
                "实际文件、收藏、标签、历史、远程连接、已保存的工作台方案和已安装的代码插件保留。此操作不会删除磁盘文件。",
                "Files, favorites, tags, history, remote connections, saved workbench profiles and installed code plugins are kept. No files on disk will be deleted.",
            ))
            .into_any_element()
    }

    pub(crate) fn confirm_reset_preferences(&mut self, revision: u64, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        if crate::views::native::active_tasks(&self.services) || self.settings_edit_in_progress() {
            self.dialog_error = Some(self.t(
                "请先等待任务和设置编辑结束。",
                "Wait for tasks and settings edits to finish.",
            ));
            cx.notify();
            return;
        }
        if self.settings.revision != revision {
            self.dialog_error = Some(self.t(
                "设置已改变，请取消并重新确认还原。",
                "Settings changed. Cancel and review the reset again.",
            ));
            cx.notify();
            return;
        }
        self.dialog_busy = true;
        self.settings_saving = true;
        let store = self.services.store.clone();
        let ai = self.services.ai.clone();
        self.job(
            move || {
                let saved = store
                    .save_settings(&aether_core::Settings::default(), revision)
                    .map_err(crate::i18n::UiError::from)?;
                Ok((saved, ai.cleanup_credentials().err()))
            },
            |this, result, cx| {
                this.settings_saving = false;
                this.dialog_busy = false;
                match result {
                    Ok((settings, cleanup_error)) => {
                        this.apply_workbench_settings(settings.clone(), cx);
                        this.broadcast_settings(settings, cx);
                        this.dialog = None;
                        this.show_notice(this.t("初始设置已还原", "Initial settings restored"), cx);
                        if let Some(error) = cleanup_error {
                            this.error = Some(crate::i18n::app_error(&error));
                        }
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
                this.settle_workbench_settings(cx);
                cx.notify();
            },
            cx,
        );
    }
}
