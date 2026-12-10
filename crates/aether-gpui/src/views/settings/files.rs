use super::*;

impl Explorer {
    pub(super) fn render_file_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut browsing = Self::settings_connected_rows();
        for (key, label, description) in [
            (
                "alternatingFileRows",
                "交替高亮文件",
                "用轻微底色区分相邻文件行",
            ),
            (
                "showHiddenFiles",
                "显示隐藏文件",
                "包括以 . 开头的文件和文件夹",
            ),
            (
                "showFolderSizeInList",
                "估算文件夹大小",
                "仅在需要时估算可见文件夹",
            ),
        ] {
            browsing = browsing.child(self.connected_setting_switch(key, label, description, cx));
        }
        let mut preview = Self::settings_connected_rows();
        for (key, label, description) in [
            (
                "showPreviewPanel",
                "显示预览面板",
                "选中文件时查看元数据与内容",
            ),
            (
                "enableSpacePreview",
                "空格快速查看",
                "使用 macOS Quick Look 预览文件",
            ),
            (
                "enableMultiWindow",
                "多窗口模式",
                "新安装默认开启。按 ⌘／Ctrl+N 时新建独立窗口；关闭后新建标签。顶栏 ＋ 单击仍新建标签，双击仍新建窗口；Dock 图标右键也可新建窗口。",
            ),
        ] {
            preview = preview.child(self.connected_setting_switch(key, label, description, cx));
        }
        let locations = self
            .settings_section("home", "默认首页", "Default home")
            .child(
                Self::settings_surface()
                    .child(
                        div()
                            .id("settings-value-defaultHomePath")
                            .role(accesskit::Role::Label)
                            .aria_label(self.settings.string("defaultHomePath").to_owned())
                            .min_w_0()
                            .truncate()
                            .text_size(theme::text_size(15.))
                            .font_weight(theme::font_weight(FontWeight::MEDIUM))
                            .child(
                                if self.settings.string("defaultHomePath") == "aether://home" {
                                    self.t("用户首页", "Home dashboard")
                                } else if self.settings.string("defaultHomePath")
                                    == "aether://favorites"
                                {
                                    self.t("收藏", "Favorites")
                                } else {
                                    self.settings.string("defaultHomePath").to_owned()
                                },
                            )
                            .map(|value| {
                                crate::ui_test::probe("settings-value-defaultHomePath", value)
                            }),
                    )
                    .child(self.render_home_settings(cx)),
            );
        let terminal_picker = self.render_terminal_picker(cx);
        let terminal = self.settings_section("terminal", "终端", "Terminal").child(
            Self::settings_surface()
                .child(self.setting_anchor("terminalApp", terminal_picker))
                .child(self.setting_text_action("terminalArgs", "终端参数", window, cx))
                .child(self.setting_text_action(
                    "customTerminalCommand",
                    "自定义终端命令",
                    window,
                    cx,
                ))
                .child(div().text_size(theme::text_size(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "这两个输入保留旧版启动命令；“终端参数”的内容也按命令执行。顺序是自定义终端命令、终端参数、已勾选的启动脚本，都受“启用终端自定义命令”开关控制。新配置建议在“功能与快捷键 → 终端启动脚本”中逐行管理。",
                        "These inputs retain legacy startup commands; Terminal arguments also runs as a command. Custom terminal command runs first, followed by Terminal arguments and checked startup scripts. Enable terminal commands controls all three. Manage new commands as rows under Features & shortcuts → Terminal startup scripts.",
                    ))),
        );
        let backup = self
            .settings_section("backup", "设置备份", "Settings backup")
            .child(
                Self::settings_surface().child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            MaterialButton::new("export-settings")
                                .variant(ButtonVariant::Tonal)
                                .icon(icon("download"))
                                .child(tr("导出设置"))
                                .disabled(self.settings_saving || self.settings_dirty)
                                .on_click(cx.listener(|this, _, _, cx| this.export_settings(cx))),
                        )
                        .child(
                            MaterialButton::new("import-settings")
                                .variant(ButtonVariant::Outlined)
                                .icon(icon("upload"))
                                .child(tr("导入设置"))
                                .on_click(cx.listener(|this, _, _, cx| this.import_settings(cx))),
                        ),
                ),
            );
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_4()
            .child(crate::ui_test::probe(
                "settings-card-browsing",
                self.settings_section("folder", "浏览习惯", "Browsing preferences")
                    .child(browsing),
            ))
            .child(crate::ui_test::probe(
                "settings-card-preview",
                self.settings_section("preview", "预览与窗口", "Preview & windows")
                    .child(preview),
            ))
            .child(self.setting_anchor(
                "defaultHomePath",
                crate::ui_test::probe("settings-card-home", locations),
            ))
            .child(self.setting_anchor("listColumns", self.render_list_column_settings(cx)))
            .child(crate::ui_test::probe("settings-card-terminal", terminal))
            .child(self.render_file_interaction_settings(cx))
            .child(
                self.settings_section("delete_forever", "删除保护", "Deletion safeguards")
                    .child(self.setting_switch(
                        "enablePermanentDelete",
                        "允许永久删除",
                        "在移到废纸篓下方显示永久删除；每次仍需确认，删除后无法恢复。",
                        cx,
                    )),
            )
            .child(self.setting_anchor(
                "settings-backup",
                crate::ui_test::probe("settings-card-backup", backup),
            ))
            .into_any_element()
    }
}
