use crate::{
    app::{Dialog, Explorer},
    views::icon,
};
use aether_core::operations::FileOperation;
use gpui_kit::{
    base::{Scrollbar, input::InputEvent},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;
mod file_trays;
mod name_operation;
mod transfer;
mod transfer_target;
impl Explorer {
    pub(crate) fn dialog_history_subscriptions(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let mut subscriptions = Vec::new();
        for field in [
            "name",
            "tag",
            "provider-name",
            "provider-url",
            "provider-model",
            "provider-key",
            "remote-name",
            "host",
            "port",
            "username",
            "password",
            "remote-path",
        ] {
            subscriptions.push(cx.subscribe_in(
                &self.form[field],
                window,
                move |this, _, event, window, cx| {
                    let accepts = match this.dialog {
                        Some(
                            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress,
                        ) => field == "name",
                        Some(Dialog::Tag) => field == "tag",
                        Some(Dialog::Provider) => field.starts_with("provider-"),
                        Some(Dialog::Remote) => matches!(
                            field,
                            "remote-name"
                                | "host"
                                | "port"
                                | "username"
                                | "password"
                                | "remote-path"
                        ),
                        _ => false,
                    };
                    if accepts && matches!(event, InputEvent::PressEnter { .. }) {
                        this.submit_dialog(window, cx);
                    }
                },
            ));
        }
        subscriptions.push(cx.subscribe_in(
            &self.form["history-search"],
            window,
            |this, input, event, _, cx| {
                if matches!(event, InputEvent::Change) && this.page == crate::state::Page::History {
                    let search = input.read(cx).value().to_string();
                    if this.history_query.search != search {
                        this.history_query.search = search;
                        this.history_query.offset = 0;
                        this.history_expanded = None;
                        this.refresh_history(cx);
                    }
                }
            },
        ));
        subscriptions
    }

    pub fn render_dialog(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(dialog) = self.dialog else {
            return div().into_any_element();
        };
        let entry_dialog = matches!(
            dialog,
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress
        );
        let title = match dialog {
            Dialog::NewFolder => self.t("新建文件夹", "New folder"),
            Dialog::NewFile => self.t("新建文件", "New file"),
            Dialog::Rename => self.t("重命名", "Rename"),
            Dialog::Trash => self.t("移到废纸篓", "Move to Trash"),
            Dialog::PermanentDelete => self.t("永久删除？", "Delete permanently?"),
            Dialog::EjectVolume => self.t("弹出磁盘？", "Eject volume?"),
            Dialog::AI => self.t("AI 文件助手", "AI file assistant"),
            Dialog::Remote => self.t("连接服务器", "Connect to server"),
            Dialog::Help => self.t("快捷键", "Keyboard shortcuts"),
            Dialog::Transfer => self.transfer_labels().0,
            Dialog::TransferTarget => self.transfer_target_title(false),
            Dialog::FileTrays => self.t("暂存区", "File trays"),
            Dialog::Provider => self.t("添加 AI 提供商", "Add AI provider"),
            Dialog::Tag => self.t("文件标签", "File tags"),
            Dialog::Compress => self.t("压缩为 ZIP", "Compress to ZIP"),
            Dialog::Extract => self.t("解压缩", "Extract archive"),
            Dialog::BackupImport => self.t("导入设置", "Import settings"),
            Dialog::Extension => self.t("编辑扩展动作", "Edit extension action"),
            Dialog::ExtensionRun => self.t("确认执行扩展动作", "Review extension action"),
            Dialog::OpenWith => self.t("打开方式", "Open with"),
            Dialog::DropChoice => self.t("复制还是移动？", "Copy or move?"),
            Dialog::QuitConfirm => self.t("退出 Aether Explorer", "Quit Aether Explorer"),
            Dialog::QuickJump => self.t("快速前往", "Quick jump"),
            Dialog::Preference(edit) => self.preference_title(edit),
        };
        let content = match dialog {
            Dialog::Preference(edit) => self.render_preference_editor(edit, cx),
            Dialog::PermanentDelete => self.render_permanent_delete(cx),
            Dialog::EjectVolume => self.render_volume_eject(),
            Dialog::QuickJump => self.render_quick_jump(window, cx),
            Dialog::OpenWith => self.render_open_with(cx),
            Dialog::DropChoice => div().flex().flex_col().gap_3().child(self.pointer.pending_drop.as_ref().map(|(sources,target)|format!("{} → {}",sources.len(),target.display())).unwrap_or_default()).child(MaterialButton::new("drop-copy").variant(ButtonVariant::Tonal).child(self.t("复制到此处", "Copy here")).on_click(cx.listener(|this,_,window,cx|this.complete_drop(false,window,cx)))).child(MaterialButton::new("drop-move").variant(ButtonVariant::Outlined).child(self.t("移动到此处", "Move here")).on_click(cx.listener(|this,_,window,cx|this.complete_drop(true,window,cx)))).into_any_element(),
            Dialog::Extension => self.render_extension_editor(cx),
            Dialog::ExtensionRun => div().text_size(px(13.)).child(self.extension.plan.as_ref().map(|p|p.preview()).unwrap_or_default()).into_any_element(),
            Dialog::QuitConfirm => div().child(self.t("仍有文件任务或未保存的草稿。等待完成后退出，或取消任务后退出。", "File tasks or unsaved drafts are still active. Wait for completion, or cancel tasks before quitting.")).into_any_element(),
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    TextField::new("entry-name", &self.form["name"])
                        .label(self.t("名称", "Name"))
                        .disabled(self.dialog_busy)
                        .outlined()
                        .w_full()
                        .map(|element| crate::ui_test::probe("entry-name", element)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .min_w_0()
                        .h(px(40.))
                        .px_3()
                        .rounded(px(10.))
                        .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                        .child(icon("folder_open").size(px(16.)).color(color(ColorRole::ON_SURFACE_VARIANT)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(
                                    self.local_directory()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_default(),
                                ),
                        ),
                )
                .into_any_element(),
            Dialog::Tag => div()
                .child(
                    TextField::new("tag-input", &self.form["tag"])
                        .label(self.t("标签，以逗号分隔", "Tags, separated by commas"))
                        .disabled(self.dialog_busy)
                        .outlined().w_full(),
                )
                .into_any_element(),
            Dialog::Trash => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(format!("将 {} 个项目移到废纸篓？", self.selected().len()))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child("文件可在 Finder 的废纸篓中恢复。"),
                )
                .children(self.selected().iter().take(8).map(|e| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon("description"))
                        .child(e.display_name.clone())
                }))
                .into_any_element(),
            Dialog::Transfer => self.transfer_content(cx),
            Dialog::TransferTarget => self.render_transfer_target(cx),
            Dialog::FileTrays => self.render_file_trays(cx),
            Dialog::Help => div()
                .flex()
                .flex_col()
                .gap_2()
                .children(
                    [
                        ("⌘N", "新建（遵循多窗口设置）"),
                        ("⌘T", "新建标签"),
                        ("⌘⇧N", "新建窗口"),
                        ("⌘⌥⇧N", "将标签移到新窗口"),
                        ("⌘⌥T", "标签与窗口菜单"),
                        ("⌘W", "关闭标签"),
                        ("⌘L", "编辑路径"),
                        ("⌘F", "搜索当前目录"),
                        ("⌘1 / 2 / 3", "列表 / 网格 / 分栏"),
                        ("+ / − · ⌘+滚轮", "缩放当前文件视图"),
                        ("⌘C / X / V", "复制 / 剪切 / 粘贴"),
                        ("⌘⌫", "移到废纸篓"),
                        ("Space", "快速查看"),
                        ("⌘I", "属性预览"),
                        ("⌘⇧.", "显示隐藏文件"),
                        ("⌘⇧R", "AI 文件助手"),
                        ("⌘K", "快速前往已知目录或标签"),
                        ("⌘[ / ]", "后退 / 前进"),
                    ]
                    .into_iter()
                    .map(|(key, label)| {
                        div().flex().justify_between().gap_8().child(label).child(
                            div()
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(key),
                        )
                    }),
                )
                .into_any_element(),
            Dialog::AI => self.ai_content(cx),
            Dialog::Remote => self.remote_content(cx),
            Dialog::Provider => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().flex().flex_wrap().gap_2().children([(aether_core::ai::ProviderKind::OpenAi,"OpenAI"),(aether_core::ai::ProviderKind::Claude,"Claude"),(aether_core::ai::ProviderKind::Ollama,"Ollama")].into_iter().enumerate().map(|(index,(kind,label))|MaterialButton::new(("provider-kind",index)).variant(if self.provider_kind==kind{ButtonVariant::Tonal}else{ButtonVariant::Outlined}).child(label).on_click(cx.listener(move|this,_,_,cx|{this.provider_kind=kind;cx.notify();})))))
                .child(
                    TextField::new("provider-name-field", &self.form["provider-name"])
                        .label("名称")
                        .outlined().w_full(),
                )
                .child(
                    TextField::new("provider-url-field", &self.form["provider-url"])
                        .label("API 地址")
                        .placeholder("https://api.openai.com/v1")
                        .outlined().w_full(),
                )
                .child(
                    TextField::new("provider-model-field", &self.form["provider-model"])
                        .label("模型")
                        .outlined().w_full(),
                )
                .child(
                    TextField::new("provider-key-field", &self.form["provider-key"])
                        .label(if self.provider_editing.is_some(){"API Key（留空保留已有凭据）"}else{"API Key"})
                        .outlined().w_full(),
                )
                .when(self.provider_editing.is_some(),|d|d.child(MaterialSwitch::new("clear-provider-secret","清除已保存的 API Key").show_label(true).checked(self.provider_clear_secret).on_change(cx.listener(|this,on:&bool,_,cx|{this.provider_clear_secret = *on;cx.notify();}))))
                .into_any_element(),
            Dialog::BackupImport=>div().flex().flex_col().gap_3().when_some(self.import_plan.as_ref(),|d,plan|d.child(format!("设置：{}\n收藏：{}\n最近使用：{}\n标签：{}\n远程连接：{}\n历史记录：{}\n跳过无效项目：{}",if plan.report.settings_changed{"将更新"}else{"保持当前"},plan.report.favorites,plan.report.recents,plan.report.tags,plan.report.remote_connections,plan.report.history_sessions,plan.report.invalid_items)).children(plan.report.warnings.iter().map(|warning|div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(warning.clone())))).into_any_element(),
            _ => div().into_any_element(),
        };
        let body_scroll = self.assets.dialog_scroll.clone();
        let content = div()
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_4()
            .px(px(24.))
            .child(content)
            .when_some(self.dialog_error.clone(), |d, error| {
                d.child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ERROR))
                        .child(error)
                        .map(|element| crate::ui_test::probe("dialog-error", element)),
                )
            })
            .child(super::scrollbars::on_hover(
                Scrollbar::vertical(&body_scroll).id("dialog-body-scrollbar"),
                "dialog-body-scroll-area",
            ));
        let weak = cx.entity().downgrade();
        let initial_field = match dialog {
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress => Some("name"),
            Dialog::AI => Some("instruction"),
            Dialog::Tag => Some("tag"),
            Dialog::Remote => Some("remote-name"),
            Dialog::Provider => Some("provider-name"),
            Dialog::TransferTarget => Some("transfer-target"),
            Dialog::FileTrays => Some("tray-name"),
            Dialog::Preference(_) => Some("preference-value"),
            _ => None,
        };
        MaterialDialog::new("operation-dialog")
            .headline(title)
            .width(
                if entry_dialog
                    || (dialog == Dialog::Transfer
                        && matches!(
                            self.pending_operation,
                            Some(
                                FileOperation::CreateFile { .. }
                                    | FileOperation::CreateDirectory { .. }
                            )
                        ))
                {
                    480.
                } else if dialog == Dialog::TransferTarget || dialog == Dialog::FileTrays {
                    600.
                } else {
                    560.
                },
            )
            .modal(true)
            .when_some(initial_field, |dialog, field| {
                dialog.initial_focus(&self.form[field].focus_handle(cx))
            })
            .dismiss_on_scrim(false)
            .on_dismiss(move |window, cx| {
                let _ = weak.update(cx, |this, cx| this.close_dialog(window, cx));
            })
            .track_body_scroll(&body_scroll)
            .content(crate::ui_test::probe("dialog-content", content))
            .action(
                MaterialButton::new("dialog-cancel")
                    .variant(ButtonVariant::Text)
                    .disabled(
                        self.dialog_busy
                            && dialog != Dialog::AI
                            && dialog != Dialog::PermanentDelete
                            && dialog != Dialog::TransferTarget,
                    )
                    .child(self.t("取消", "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.close_dialog(window, cx)))
                    .map(|element| crate::ui_test::probe("dialog-cancel", element)),
            )
            .when(
                dialog == Dialog::FileTrays && self.file_trays.collecting.is_some(),
                |d| {
                    d.action(crate::ui_test::probe(
                        "tray-add-selection",
                        MaterialButton::new("tray-add-selection")
                            .variant(ButtonVariant::Filled)
                            .disabled(
                                self.dialog_busy
                                    || self.file_trays.loading
                                    || self.file_trays.focused.is_none(),
                            )
                            .child(self.t("加入此区", "Add to this tray"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_selection_to_tray(window, cx)
                            })),
                    ))
                },
            )
            .when(
                dialog == Dialog::FileTrays && self.file_trays.collecting.is_none(),
                |d| {
                    d.action(crate::ui_test::probe(
                        "tray-copy",
                        MaterialButton::new("tray-copy")
                            .variant(ButtonVariant::Tonal)
                            .disabled(self.dialog_busy || !self.file_trays.can_transfer())
                            .child(self.t("复制到此处", "Copy here"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_file_tray_transfer(false, window, cx)
                            })),
                    ))
                    .action(crate::ui_test::probe(
                        "tray-move",
                        MaterialButton::new("tray-move")
                            .variant(ButtonVariant::Filled)
                            .disabled(self.dialog_busy || !self.file_trays.can_transfer())
                            .child(self.t("移动到此处", "Move here"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_file_tray_transfer(true, window, cx)
                            })),
                    ))
                },
            )
            .when(
                dialog != Dialog::Help
                    && dialog != Dialog::DropChoice
                    && dialog != Dialog::OpenWith
                    && dialog != Dialog::QuickJump
                    && dialog != Dialog::FileTrays,
                |d| {
                    d.action(
                        MaterialButton::new("dialog-confirm")
                            .variant(ButtonVariant::Filled)
                            .when(dialog == Dialog::PermanentDelete, |button| {
                                button.tone(ButtonTone::Danger)
                            })
                            .disabled(
                                self.dialog_busy
                                    || (dialog == Dialog::PermanentDelete
                                        && !self.permanent_delete_ready())
                                    || (dialog == Dialog::EjectVolume
                                        && self.pending_volume_eject.is_none())
                                    || ((dialog == Dialog::Transfer
                                        || dialog == Dialog::TransferTarget)
                                        && self.operation_plan.is_none()),
                            )
                            .loading(self.dialog_busy, "处理中")
                            .child(if dialog == Dialog::AI {
                                if self.ai_plan.is_some() {
                                    self.t("确认执行", "Confirm")
                                } else {
                                    self.t("生成操作计划", "Generate plan")
                                }
                            } else if matches!(dialog, Dialog::Preference(_)) {
                                self.t("保存", "Save")
                            } else if dialog == Dialog::Transfer {
                                self.transfer_labels().1
                            } else if dialog == Dialog::TransferTarget {
                                self.transfer_target_title(true)
                            } else if dialog == Dialog::Remote {
                                if self.remote_host_key.is_some() {
                                    self.t("信任并连接", "Trust and connect")
                                } else {
                                    self.t("连接", "Connect")
                                }
                            } else if dialog == Dialog::Rename {
                                self.t("重命名", "Rename")
                            } else if dialog == Dialog::PermanentDelete {
                                self.t("永久删除", "Delete permanently")
                            } else if dialog == Dialog::EjectVolume {
                                self.t("弹出", "Eject")
                            } else if matches!(dialog, Dialog::NewFolder | Dialog::NewFile) {
                                self.t("新建", "Create")
                            } else if dialog == Dialog::Tag {
                                self.t("保存", "Save")
                            } else {
                                self.t("继续", "Continue")
                            })
                            .on_click(
                                cx.listener(|this, _, window, cx| this.submit_dialog(window, cx)),
                            )
                            .map(|element| {
                                let element = crate::ui_test::probe("dialog-confirm", element);
                                if matches!(dialog, Dialog::Preference(_)) {
                                    crate::ui_test::probe("preference-save", element)
                                } else {
                                    element
                                }
                            }),
                    )
                },
            )
            .into_any_element()
    }
    pub fn submit_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        let name = self.input("name", cx);
        let sources = self
            .dialog_selection
            .clone()
            .iter()
            .map(|e| e.path.clone())
            .collect::<Vec<_>>();
        match self.dialog {
            Some(Dialog::Preference(edit)) => self.save_preference_edit(edit, window, cx),
            Some(Dialog::PermanentDelete) => self.confirm_permanent_delete(window, cx),
            Some(Dialog::EjectVolume) => self.confirm_volume_eject(window, cx),
            Some(Dialog::QuitConfirm) => self.cancel_tasks_then_quit(cx),
            Some(Dialog::Extension) => self.save_extension(cx),
            Some(Dialog::ExtensionRun) => self.execute_extension(cx),
            Some(Dialog::Transfer) => {
                if self.execute_plan(cx) {
                    self.dialog = None;
                    self.focus.focus(window, cx);
                }
            }
            Some(Dialog::TransferTarget) => self.submit_transfer_target(window, cx),
            Some(Dialog::NewFolder) => {
                if let Some(aether_core::Location::Local(parent)) = self.dialog_location.clone() {
                    self.prepare(
                        FileOperation::CreateDirectory {
                            parent,
                            name: name.into(),
                        },
                        window,
                        cx,
                    );
                }
            }
            Some(Dialog::NewFile) => {
                if let Some(aether_core::Location::Local(parent)) = self.dialog_location.clone() {
                    self.submit_name_operation(
                        FileOperation::CreateFile {
                            parent,
                            name: name.into(),
                            contents: Vec::new(),
                        },
                        window,
                        cx,
                    );
                }
            }
            Some(Dialog::Rename) => {
                if let Some(source) = sources.first() {
                    self.submit_name_operation(
                        FileOperation::Rename {
                            source: source.clone(),
                            new_name: name.into(),
                        },
                        window,
                        cx,
                    );
                }
            }
            Some(Dialog::Trash) => self.prepare(FileOperation::Trash { sources }, window, cx),
            Some(Dialog::Compress) => {
                if let Some(aether_core::Location::Local(parent)) = self.dialog_location.clone() {
                    let name = if name.ends_with(".zip") {
                        name
                    } else {
                        format!("{name}.zip")
                    };
                    self.prepare(
                        FileOperation::Compress {
                            sources,
                            output: parent.join(name),
                        },
                        window,
                        cx,
                    );
                }
            }
            Some(Dialog::Tag) => {
                let tags = self
                    .input("tag", cx)
                    .split([',', '，'])
                    .map(|t| t.trim().to_owned())
                    .filter(|t| !t.is_empty())
                    .collect::<Vec<_>>();
                let locations = self
                    .dialog_selection
                    .iter()
                    .map(|e| e.key.0.clone())
                    .collect::<Vec<_>>();
                let store = self.services.store.clone();
                self.dialog_busy = true;
                self.dialog_error = None;
                self.job(
                    move || {
                        for location in locations {
                            store
                                .assign_tags(&location, &tags)
                                .map_err(|e| e.to_string())?;
                        }
                        Ok(())
                    },
                    |this, result, cx| {
                        this.dialog_busy = false;
                        match result {
                            Ok(()) => {
                                this.show_notice(this.t("标签已保存", "Tags saved"), cx);
                                this.dialog = None;
                                this.refresh_sidebar_tags(cx);
                                this.load_active(cx);
                            }
                            Err(error) => this.dialog_error = Some(error),
                        }
                    },
                    cx,
                );
            }
            Some(Dialog::BackupImport) => {
                if let Some(plan) = self.import_plan.take() {
                    let confirmed = plan.confirm();
                    let store = self.services.store.clone();
                    self.dialog_busy = true;
                    self.job(
                        move || {
                            aether_core::import::commit_import(&store, confirmed)
                                .map_err(|e| e.to_string())
                        },
                        |this, result, cx| {
                            this.dialog_busy = false;
                            match result {
                                Ok(report) => {
                                    this.dialog = None;
                                    this.show_notice(
                                        format!("导入完成，{} 项警告", report.warnings.len()),
                                        cx,
                                    );
                                    this.reload_settings(cx);
                                    this.refresh_sidebar_tags(cx);
                                    this.load_active(cx);
                                }
                                Err(error) => this.dialog_error = Some(error),
                            }
                        },
                        cx,
                    );
                }
            }
            Some(Dialog::AI) => self.generate_ai(cx),
            Some(Dialog::Remote) => self.connect_remote(cx),
            Some(Dialog::Provider) => self.save_provider(cx),
            _ => {}
        }
    }
    fn ai_content(&self, _: &mut Context<Self>) -> AnyElement {
        div()
            .when(self.dialog_busy, |d| {
                d.child(super::expressive::wave_progress(
                    "ai-thinking",
                    self.t("正在生成整理计划", "Preparing your file plan"),
                    None,
                ))
            })
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .p_4()
                    .rounded(px(16.))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .child(format!(
                        "作用范围：{} · 已选择 {} 项",
                        crate::app::location_display(&self.tab().pane().location),
                        self.selected().len()
                    )),
            )
            .child(
                TextField::new("ai-instruction", &self.form["instruction"])
                    .label(self.t(
                        "想怎样整理文件？",
                        "How would you like to organize these files?",
                    ))
                    .placeholder("例如：给选中的照片按日期重命名")
                    .outlined()
                    .w_full(),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "先预览计划，再由你确认执行。",
                        "Preview the plan before approving any changes.",
                    )),
            )
            .when_some(self.ai_plan.as_ref(), |d, plan| {
                d.child(
                    div()
                        .id("ai-plan-preview")
                        .max_h(px(280.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(plan.summary.clone())
                        .children(
                            plan.preview()
                                .into_iter()
                                .map(|line| div().text_size(px(12.)).child(line)),
                        )
                        .children(
                            plan.risks()
                                .into_iter()
                                .map(|risk| div().text_color(color(ColorRole::ERROR)).child(risk)),
                        ),
                )
            })
            .into_any_element()
    }
    fn remote_content(&self, _: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                TextField::new("remote-name", &self.form["remote-name"])
                    .label("连接名称")
                    .outlined()
                    .w_full(),
            )
            .child(
                TextField::new("remote-host", &self.form["host"])
                    .label("服务器地址")
                    .placeholder("sftp://example.com")
                    .outlined()
                    .w_full(),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        TextField::new("remote-port", &self.form["port"])
                            .label("端口")
                            .outlined()
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(
                        TextField::new("remote-user", &self.form["username"])
                            .label("用户名")
                            .outlined()
                            .flex_1()
                            .min_w_0(),
                    ),
            )
            .child(
                TextField::new("remote-password", &self.form["password"])
                    .label("密码")
                    .outlined()
                    .w_full(),
            )
            .child(
                TextField::new("remote-path", &self.form["remote-path"])
                    .label("起始目录")
                    .placeholder("/")
                    .outlined()
                    .w_full(),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child("以只读方式浏览远程目录，凭据保存在 macOS 钥匙串。"),
            )
            .when_some(self.remote_host_key.as_ref(), |d, key| {
                d.child(
                    div()
                        .p_4()
                        .rounded(px(12.))
                        .bg(color(ColorRole::TERTIARY_CONTAINER))
                        .text_color(color(ColorRole::ON_TERTIARY_CONTAINER))
                        .child(format!(
                            "服务器 SSH 指纹\n{}\n{}\n请与服务器管理员提供的指纹核对。",
                            key.algorithm, key.fingerprint
                        )),
                )
            })
            .into_any_element()
    }
}
