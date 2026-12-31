use crate::{
    app::{Dialog, Explorer},
    i18n::tr,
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
mod remote;
pub(crate) use name_operation::TextFileDraft;
pub(crate) use remote::RemoteEditor;
pub(super) use remote::protocol_icon;
mod transfer;
mod transfer_target;

// MaterialButton 不会把子文本自动暴露为 macOS 辅助功能名称。
pub(super) trait DialogButtonLabel {
    fn labeled(self, text: String) -> Self;
}

impl DialogButtonLabel for MaterialButton {
    fn labeled(self, text: String) -> Self {
        let label = SharedString::from(text);
        self.accessibility_label(label.clone()).child(label)
    }
}

impl Explorer {
    fn render_import_summary(&self) -> AnyElement {
        let Some(plan) = &self.import_plan else {
            return div().into_any_element();
        };
        let report = &plan.report;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(
                [
                    (
                        "设置",
                        tr(if report.settings_changed {
                            "将更新"
                        } else {
                            "保持当前"
                        }),
                    ),
                    ("收藏", report.favorites.to_string()),
                    ("最近使用", report.recents.to_string()),
                    ("标签", report.tags.to_string()),
                    ("远程连接", report.remote_connections.to_string()),
                    ("历史记录", report.history_sessions.to_string()),
                    ("跳过无效项目", report.invalid_items.to_string()),
                ]
                .into_iter()
                .map(|(label, value)| div().child(format!("{}: {value}", tr(label)))),
            )
            .children(report.warning_details.iter().map(|warning| {
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(crate::i18n::app_error(warning))
            }))
            .into_any_element()
    }
    pub(crate) fn dialog_history_subscriptions(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &self.form["smart-query"],
            window,
            |this, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.search_changed(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &self.form["organize-prefix"],
            window,
            |this, _, event, _, cx| {
                if this.dialog == Some(Dialog::AI) && matches!(event, InputEvent::Change) {
                    this.numbering_changed(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &self.form["organize-rule"],
            window,
            |this, _, event, _, cx| {
                if this.dialog == Some(Dialog::AI) && matches!(event, InputEvent::Change) {
                    this.recipe_changed(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &self.form["organize-name"],
            window,
            |this, _, event, _, cx| {
                if matches!(this.dialog, Some(Dialog::AI | Dialog::RenameReview))
                    && matches!(event, InputEvent::PressEnter { .. })
                {
                    this.apply_organize_edit(cx);
                }
            },
        ));
        for input in [&self.ai_instruction, &self.software_instruction] {
            subscriptions.push(cx.subscribe_in(input, window, |this, input, event, _, cx| {
                if matches!(event, InputEvent::Change)
                    && input == this.active_instruction()
                    && this.dialog == Some(Dialog::AI)
                    && this.uses_ai_instruction()
                    && !this.ai_settings.committing
                {
                    this.invalidate_ai();
                    cx.notify();
                }
            }));
        }
        for field in [
            "name",
            "tag",
            "provider-name",
            "provider-url",
            "provider-key",
            "remote-name",
            "remote-search",
            "host",
            "port",
            "username",
            "password",
            "remote-key",
            "remote-path",
        ] {
            subscriptions.push(cx.subscribe_in(
                &self.form[field],
                window,
                move |this, _, event, window, cx| {
                    if this.dialog == Some(Dialog::Provider)
                        && matches!(field, "provider-url" | "provider-key")
                        && matches!(event, InputEvent::Change)
                    {
                        this.provider_input_changed(cx);
                    }
                    if field == "remote-search" {
                        if this.dialog == Some(Dialog::Remote)
                            && matches!(this.remote_editor, RemoteEditor::List)
                        {
                            match event {
                                InputEvent::Change => {
                                    this.assets.dialog_scroll.set_offset(Point::default());
                                    this.assets
                                        .remote_history_scroll
                                        .set_offset(Point::default());
                                    cx.notify();
                                }
                                InputEvent::PressEnter { .. } => {
                                    this.connect_search_result(window, cx)
                                }
                                _ => {}
                            }
                        }
                        return;
                    }
                    let accepts = match this.dialog {
                        Some(
                            Dialog::NewFolder
                            | Dialog::NewFile
                            | Dialog::Rename
                            | Dialog::Compress
                            | Dialog::TabGroup
                            | Dialog::Workset,
                        ) => field == "name",
                        Some(Dialog::Tag) => field == "tag",
                        Some(Dialog::Provider) => field.starts_with("provider-"),
                        Some(Dialog::Remote) => {
                            this.remote_editor.is_form()
                                && matches!(
                                    field,
                                    "remote-name"
                                        | "host"
                                        | "port"
                                        | "username"
                                        | "password"
                                        | "remote-key"
                                        | "remote-path"
                                )
                        }
                        _ => false,
                    };
                    if accepts && matches!(event, InputEvent::PressEnter { .. }) {
                        this.submit_dialog(window, cx);
                    }
                    if field == "name"
                        && accepts
                        && !this.dialog_busy
                        && matches!(event, InputEvent::Change)
                        && matches!(
                            this.dialog,
                            Some(Dialog::NewFolder | Dialog::NewFile | Dialog::Rename)
                        )
                    {
                        this.dialog_error = None;
                        this.operation_conflict = false;
                        cx.notify();
                    }
                    if this.dialog == Some(Dialog::Remote)
                        && accepts
                        && !this.dialog_busy
                        && matches!(event, InputEvent::Change)
                    {
                        this.remote_draft.invalidate();
                        if matches!(field, "host" | "port" | "username" | "remote-key")
                            && !this.input("password", cx).is_empty()
                        {
                            this.form["password"]
                                .update(cx, |input, cx| input.set_value("", window, cx));
                        }
                        this.dialog_error = None;
                        cx.notify();
                    }
                },
            ));
        }
        subscriptions.push(cx.subscribe_in(
            &self.form["provider-model-search"],
            window,
            |this, _, event, _, cx| {
                if this.dialog == Some(Dialog::Provider) && matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        for field in ["history-from", "history-to"] {
            subscriptions.push(cx.subscribe_in(
                &self.form[field],
                window,
                |this, _, event, _, cx| {
                    if matches!(event, InputEvent::Change)
                        && this.page == crate::state::Page::History
                    {
                        this.apply_history_dates(cx);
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
        if let Dialog::Preference(crate::views::settings::PreferenceEdit::Time { key, label }) =
            dialog
        {
            return self.render_theme_time_picker(key, label, cx);
        }
        let entry_dialog = matches!(
            dialog,
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress
        );
        let title = match dialog {
            Dialog::Workset => self.t("管理工作集", "Manage worksets"),
            Dialog::TabGroup => self.t("编辑标签分组", "Edit tab group"),
            Dialog::NewFolder => self.t("新建文件夹", "New folder"),
            Dialog::NewFile if self.text_file_draft.is_some() => {
                self.t("粘贴为文本文件", "Paste as Text File")
            }
            Dialog::NewFile => self.t("新建文件", "New file"),
            Dialog::Rename => self.t("重命名", "Rename"),
            Dialog::PermanentDelete => self.t("永久删除？", "Delete permanently?"),
            Dialog::DeleteHistory => self.t("删除操作历史？", "Delete operation history?"),
            Dialog::EjectVolume => {
                if self.force_volume_eject {
                    self.t("强制弹出磁盘？", "Force eject disk?")
                } else {
                    self.t("弹出磁盘？", "Eject volume?")
                }
            }
            Dialog::AI => self.t("智能操作", "Smart Actions"),
            Dialog::Remote => match self.remote_editor {
                RemoteEditor::New if !self.remote_connections.is_empty() => {
                    self.t("新建连接", "New connection")
                }
                RemoteEditor::New | RemoteEditor::List => self.t("连接服务器", "Connect to server"),
                RemoteEditor::Edit(_) => self.t("编辑连接", "Edit connection"),
                RemoteEditor::Delete(_) => self.t("移除连接？", "Remove connection?"),
            },
            Dialog::Transfer => self.transfer_labels().0,
            Dialog::TransferTarget => self.transfer_target_title(false),
            Dialog::FileTrays if self.file_trays.collected => self.t("已暂存", "Saved to tray"),
            Dialog::FileTrays if self.file_trays.collecting.is_some() => {
                self.t("加入暂存区", "Add to file tray")
            }
            Dialog::FileTrays => self.t("暂存区", "File trays"),
            Dialog::Provider => {
                if self.provider_editing.is_some() {
                    self.t("编辑 AI 提供商", "Edit AI provider")
                } else {
                    self.t("添加 AI 提供商", "Add AI provider")
                }
            }
            Dialog::Tag => self.t("文件标签", "File tags"),
            Dialog::Compress => self.t("压缩为 ZIP", "Compress to ZIP"),
            Dialog::PluginReview => self.t("审阅插件变更", "Review plugin changes"),
            Dialog::RenameReview => self.t("审阅批量改名", "Review file names"),
            Dialog::Extract => self.t("解压缩", "Extract archive"),
            Dialog::BackupImport => self.t("导入设置", "Import settings"),
            Dialog::Extension => self.t("编辑扩展动作", "Edit extension action"),
            Dialog::ExtensionRun => self.t("确认执行扩展动作", "Review extension action"),
            Dialog::OpenWith => self.t("打开方式", "Open with"),
            Dialog::DropChoice => self.t("复制还是移动？", "Copy or move?"),
            Dialog::QuitConfirm => self.t("退出 Aether Explorer", "Quit Aether Explorer"),
            Dialog::ResetPreferences(_) => self.t("还原初始设置？", "Restore initial settings?"),
            Dialog::QuickJump => self.t("快速前往", "Quick jump"),
            Dialog::Preference(edit) => self.preference_title(edit),
        };
        let content = match dialog {
            Dialog::TabGroup => self.render_tab_group_editor(cx),
            Dialog::Workset => self.render_worksets(cx),
            Dialog::PluginReview => self.render_plugin_review(),
            Dialog::RenameReview => self.render_rename_review(cx),
            Dialog::ResetPreferences(_) => self.render_reset_preferences_review(),
            Dialog::Preference(edit) => self.render_preference_editor(edit, cx),
            Dialog::PermanentDelete => self.render_permanent_delete(cx),
            Dialog::DeleteHistory => self.render_history_delete(),
            Dialog::EjectVolume => self.render_volume_eject(),
            Dialog::QuickJump => self.render_quick_jump(window, cx),
            Dialog::OpenWith => self.render_open_with(cx),
            Dialog::DropChoice => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(self.pointer.pending_drop.as_ref().map(|(sources,target)|format!("{} → {}",sources.len(),target.display())).unwrap_or_default())
                .child(MaterialButton::new("drop-copy").variant(ButtonVariant::Tonal).child(self.t("复制到此处", "Copy here")).on_click(cx.listener(|this,_,window,cx|this.complete_drop(false,window,cx))))
                .child(crate::ui_test::probe(
                    "drop-move",
                    MaterialButton::new("drop-move")
                        .variant(ButtonVariant::Outlined)
                        .child(self.t("移动到此处", "Move here"))
                        .on_click(cx.listener(|this,_,window,cx|this.complete_drop(true,window,cx))),
                ))
                .into_any_element(),
            Dialog::Extension => self.render_extension_editor(cx),
            Dialog::ExtensionRun => div().text_size(px(13.)).child(self.extension.plan.as_ref().map(|p|p.preview_with_labels(&tr("工作目录"), &tr("所选项目"), &tr("打开目录"))).unwrap_or_default()).into_any_element(),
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
                                    match &self.dialog_location {
                                        Some(aether_core::Location::Local(path)) => path.display().to_string(),
                                        _ => String::new(),
                                    },
                                ),
                        ),
                )
                .when(dialog == Dialog::Compress, |view| view.child(self.render_archive_provider(false, cx)))
                .into_any_element(),
            Dialog::Tag => div()
                .child(
                    TextField::new("tag-input", &self.form["tag"])
                        .label(self.t("标签，以逗号分隔", "Tags, separated by commas"))
                        .disabled(self.dialog_busy)
                        .outlined().w_full(),
                )
                .into_any_element(),
            Dialog::Transfer => self.transfer_content(cx),
            Dialog::TransferTarget => self.render_transfer_target(cx),
            Dialog::FileTrays => div()
                .track_focus(&self.tray_focus)
                .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.close_dialog(window, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(self.render_file_trays(cx))
                .into_any_element(),
            Dialog::AI => self.render_ai_content(cx),
            Dialog::Remote => self.remote_content(cx),
            Dialog::Provider => self.render_provider_content(cx),
            Dialog::BackupImport => self.render_import_summary(),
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
            Dialog::TabGroup | Dialog::Workset => Some("name"),
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress => Some("name"),
            Dialog::Tag => Some("tag"),
            Dialog::Remote if self.remote_editor.is_form() => Some("host"),
            Dialog::Remote if matches!(self.remote_editor, RemoteEditor::List) => {
                Some("remote-search")
            }
            Dialog::Provider => Some("provider-name"),
            Dialog::TransferTarget => Some("transfer-target"),
            Dialog::Preference(_) => Some("preference-value"),
            _ => None,
        };
        MaterialDialog::new("operation-dialog")
            .label(title.clone())
            .when(dialog != Dialog::AI, |dialog| dialog.headline(title))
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
                } else if dialog == Dialog::FileTrays && self.file_trays.collected {
                    440.
                } else if dialog == Dialog::TransferTarget || dialog == Dialog::FileTrays {
                    600.
                } else {
                    560.
                },
            )
            .when(
                dialog == Dialog::Remote && !matches!(self.remote_editor, RemoteEditor::Delete(_)),
                |d| d.size(DialogSize::Large).max_width(656.),
            )
            .modal(true)
            .when(matches!(dialog, Dialog::AI | Dialog::RenameReview), |d| {
                d.size(DialogSize::Large).max_width(704.)
            })
            .when_some(initial_field, |dialog, field| {
                dialog.initial_focus(&self.form[field].focus_handle(cx))
            })
            .when(dialog == Dialog::FileTrays, |d| {
                d.initial_focus(&self.tray_focus)
            })
            .when(
                dialog == Dialog::AI
                    && self.uses_ai_instruction()
                    && !self.ai_settings.history
                    && self.ai_plan.is_none(),
                |dialog| dialog.initial_focus(&self.active_instruction().focus_handle(cx)),
            )
            .dismiss_on_scrim(false)
            .on_dismiss(move |window, cx| {
                let _ = weak.update(cx, |this, cx| this.close_dialog(window, cx));
            })
            .track_body_scroll(&body_scroll)
            .content(crate::ui_test::probe("dialog-content", content))
            .action(
                MaterialButton::new("dialog-cancel")
                    .variant(ButtonVariant::Tonal)
                    .when(dialog == Dialog::FileTrays, |b| {
                        b.variant(if self.file_trays.collected {
                            ButtonVariant::Filled
                        } else {
                            ButtonVariant::Text
                        })
                    })
                    .disabled(
                        self.dialog_busy
                            && !matches!(dialog, Dialog::AI | Dialog::RenameReview)
                            && dialog != Dialog::PermanentDelete
                            && dialog != Dialog::TransferTarget
                            && !(dialog == Dialog::Remote
                                && (self.smb_connecting || self.remote_draft.can_close())),
                    )
                    .labeled(
                        if dialog == Dialog::FileTrays && self.file_trays.collected {
                            self.t("完成", "Done")
                        } else if dialog == Dialog::Remote && self.remote_back_available() {
                            self.t("返回列表", "Back to list")
                        } else if dialog == Dialog::Remote
                            && matches!(self.remote_editor, RemoteEditor::List)
                            || dialog == Dialog::AI && self.ai_settings.history
                        {
                            self.t("关闭", "Close")
                        } else {
                            self.t("取消", "Cancel")
                        },
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.dialog == Some(Dialog::Remote) && this.remote_back_available() {
                            this.show_saved_remotes(window, cx);
                        } else {
                            this.close_dialog(window, cx);
                        }
                    }))
                    .map(|element| crate::ui_test::probe("dialog-cancel", element)),
            )
            .when(
                dialog == Dialog::Remote
                    && self.remote_editor.is_form()
                    && self.remote_protocol(cx) != aether_core::remote::RemoteProtocol::Smb,
                |d| {
                    d.action(crate::ui_test::probe(
                        "test-remote",
                        MaterialButton::new("test-remote")
                            .variant(ButtonVariant::Text)
                            .disabled(self.dialog_busy || self.input("host", cx).trim().is_empty())
                            .child(if self.remote_draft.host_key.is_some() {
                                self.t("信任并测试", "Trust and test")
                            } else {
                                self.t("测试连接", "Test connection")
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.connect_remote(true, window, cx)
                            })),
                    ))
                },
            )
            .when(
                dialog == Dialog::FileTrays
                    && (self.file_trays.collecting.is_some() || self.file_trays.collected),
                |d| {
                    let count = self.file_trays.collecting.as_ref().map_or(0, Vec::len);
                    let d = d.action(crate::ui_test::probe(
                        "tray-manage",
                        MaterialButton::new("tray-manage")
                            .variant(ButtonVariant::Text)
                            .disabled(self.dialog_busy)
                            .labeled(self.t("管理暂存区", "Manage trays"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.file_trays.collecting = None;
                                this.file_trays.collected = false;
                                this.file_trays.creating = false;
                                this.file_trays.destructive = None;
                                this.file_trays.renaming = false;
                                this.tray_focus.focus(window, cx);
                                this.form["tray-name"]
                                    .update(cx, |input, cx| input.set_value("", window, cx));
                                cx.notify();
                            })),
                    ));
                    if self.file_trays.collected {
                        return d;
                    }
                    d.action(crate::ui_test::probe(
                        "tray-add-selection",
                        MaterialButton::new("tray-add-selection")
                            .variant(ButtonVariant::Filled)
                            .disabled(self.dialog_busy || !self.file_trays.can_collect())
                            .labeled(
                                self.t("暂存 {count} 项", "Add selection ({count})")
                                    .replace("{count}", &count.to_string()),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_selection_to_tray(window, cx)
                            })),
                    ))
                },
            )
            .when(
                dialog == Dialog::FileTrays
                    && self.file_trays.collecting.is_none()
                    && !self.file_trays.collected
                    && !self.file_trays.trays.is_empty(),
                |d| {
                    d.action(crate::ui_test::probe(
                        "tray-copy",
                        MaterialButton::new("tray-copy")
                            .variant(ButtonVariant::Filled)
                            .disabled(self.dialog_busy || !self.file_trays.can_transfer())
                            .child(self.t("复制到此处", "Copy here"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_file_tray_transfer(false, window, cx)
                            })),
                    ))
                    .action(crate::ui_test::probe(
                        "tray-move",
                        MaterialButton::new("tray-move")
                            .variant(ButtonVariant::Outlined)
                            .disabled(self.dialog_busy || !self.file_trays.can_transfer())
                            .child(self.t("移动到此处", "Move here"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_file_tray_transfer(true, window, cx)
                            })),
                    ))
                },
            )
            .when(
                dialog != Dialog::DropChoice
                    && dialog != Dialog::OpenWith
                    && dialog != Dialog::QuickJump
                    && dialog != Dialog::FileTrays
                    && !(dialog == Dialog::Transfer
                        && self.operation_conflict
                        && matches!(
                            self.pending_operation,
                            Some(FileOperation::Copy { .. } | FileOperation::Move { .. })
                        ))
                    && (dialog != Dialog::AI || self.show_smart_submit()),
                |d| {
                    d.action(
                        MaterialButton::new("dialog-confirm")
                            .variant(ButtonVariant::Filled)
                            .when(
                                matches!(
                                    dialog,
                                    Dialog::PermanentDelete
                                        | Dialog::DeleteHistory
                                        | Dialog::ResetPreferences(_)
                                ) || dialog == Dialog::AI
                                    && (self.organize_trash_count() > 0
                                        || self.folder_destructive())
                                    || dialog == Dialog::EjectVolume && self.force_volume_eject
                                    || dialog == Dialog::Remote
                                        && matches!(self.remote_editor, RemoteEditor::Delete(_)),
                                |button| button.tone(ButtonTone::Danger),
                            )
                            .disabled(
                                self.dialog_busy
                                    || (matches!(dialog, Dialog::AI | Dialog::RenameReview)
                                        && self.organize_submit_disabled(cx))
                                    || (dialog == Dialog::Remote
                                        && self.remote_editor.is_form()
                                        && self.input("host", cx).trim().is_empty())
                                    || (dialog == Dialog::PluginReview
                                        && self.plugin_workbench.review.is_none())
                                    || (dialog == Dialog::Compress
                                        && self.archive_ui.manual.is_none())
                                    || (dialog == Dialog::AI
                                        && self
                                            .ai_plan
                                            .as_ref()
                                            .is_some_and(crate::views::archive::ai_uses_archive)
                                        && self.archive_ui.ai.is_none())
                                    || (dialog == Dialog::DeleteHistory
                                        && self
                                            .pending_history_delete
                                            .as_ref()
                                            .is_none_or(|deletion| deletion.is_empty()))
                                    || (dialog == Dialog::PermanentDelete
                                        && !self.permanent_delete_ready())
                                    || (dialog == Dialog::EjectVolume
                                        && self.pending_volume_eject.is_none())
                                    || ((dialog == Dialog::Transfer
                                        || dialog == Dialog::TransferTarget)
                                        && self.operation_plan.is_none()),
                            )
                            .loading(self.dialog_busy, tr("处理中"))
                            .labeled(if dialog == Dialog::PluginReview {
                                self.plugin_workbench.review_label.clone()
                            } else if dialog == Dialog::RenameReview {
                                let count = self
                                    .ai_plan
                                    .as_ref()
                                    .map_or(0, |p| p.included_operations().count());
                                self.t("确认改名 {count} 项", "Rename {count} files")
                                    .replace("{count}", &count.to_string())
                            } else if dialog == Dialog::AI {
                                self.organize_submit_label()
                            } else if matches!(
                                dialog,
                                Dialog::Preference(_) | Dialog::TabGroup | Dialog::Workset
                            ) {
                                self.t("保存", "Save")
                            } else if matches!(dialog, Dialog::ResetPreferences(_)) {
                                self.t("还原初始设置", "Restore initial settings")
                            } else if dialog == Dialog::Transfer {
                                self.transfer_labels().1
                            } else if dialog == Dialog::TransferTarget {
                                self.transfer_target_title(true)
                            } else if dialog == Dialog::Remote {
                                if matches!(self.remote_editor, RemoteEditor::List) {
                                    self.t("新建连接", "New connection")
                                } else if matches!(self.remote_editor, RemoteEditor::Delete(_)) {
                                    self.t("移除", "Remove")
                                } else if self.remote_draft.host_key.is_some() {
                                    self.t("信任并连接", "Trust and connect")
                                } else {
                                    self.t("连接并保存", "Connect and save")
                                }
                            } else if dialog == Dialog::Rename {
                                self.t("重命名", "Rename")
                            } else if dialog == Dialog::Compress {
                                self.t("压缩", "Compress")
                            } else if dialog == Dialog::PermanentDelete {
                                self.t("永久删除", "Delete permanently")
                            } else if dialog == Dialog::DeleteHistory {
                                self.t("删除记录", "Delete records")
                            } else if dialog == Dialog::EjectVolume {
                                if self.force_volume_eject {
                                    self.t("强制弹出", "Force eject")
                                } else {
                                    self.t("弹出", "Eject")
                                }
                            } else if matches!(dialog, Dialog::NewFolder | Dialog::NewFile) {
                                self.t("新建", "Create")
                            } else if dialog == Dialog::Tag || dialog == Dialog::Provider {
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
            Some(Dialog::TabGroup) => self.save_tab_group(window, cx),
            Some(Dialog::Workset) => self.save_workset(window, cx),
            Some(Dialog::PluginReview) => self.confirm_plugin_review(cx),
            Some(Dialog::RenameReview) if !self.organize_submit_disabled(cx) => {
                self.submit_reviewed_plan(window, cx)
            }
            Some(Dialog::ResetPreferences(revision)) => {
                self.confirm_reset_preferences(revision, cx)
            }
            Some(Dialog::Preference(edit)) => self.save_preference_edit(edit, window, cx),
            Some(Dialog::PermanentDelete) => self.confirm_permanent_delete(window, cx),
            Some(Dialog::EjectVolume) => self.confirm_volume_eject(window, cx),
            Some(Dialog::DeleteHistory) => self.confirm_history_delete(window, cx),
            Some(Dialog::QuitConfirm) => self.cancel_tasks_then_quit(cx),
            Some(Dialog::Extension) => self.save_extension(cx),
            Some(Dialog::ExtensionRun) => self.execute_extension(cx),
            Some(Dialog::Transfer) => {
                if self.operation_conflict
                    && matches!(
                        self.pending_operation,
                        Some(FileOperation::Copy { .. } | FileOperation::Move { .. })
                    )
                {
                    return;
                }
                if self.execute_plan(cx) {
                    self.dialog = None;
                    self.focus.focus(window, cx);
                }
            }
            Some(Dialog::TransferTarget) => self.submit_transfer_target(window, cx),
            Some(Dialog::NewFolder) => {
                if let Some(aether_core::Location::Local(parent)) = self.dialog_location.clone() {
                    self.submit_name_operation(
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
                            contents: self
                                .text_file_draft
                                .as_ref()
                                .map(|draft| draft.contents.clone())
                                .unwrap_or_default(),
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
            Some(Dialog::Compress) => {
                if aether_core::validate_child_name(std::ffi::OsStr::new(&name)).is_err()
                    || name.trim().is_empty()
                {
                    self.dialog_error = Some(self.t(
                        "请输入有效名称，不能留空或包含路径分隔符。",
                        "Enter a valid name without path separators.",
                    ));
                    cx.notify();
                    return;
                }
                if let Some(aether_core::Location::Local(parent)) = self.dialog_location.clone() {
                    let name = crate::views::archive::zip_name(name);
                    self.submit_name_operation(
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
                                .map_err(crate::i18n::UiError::from)?;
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
                                .map_err(crate::i18n::UiError::from)
                        },
                        |this, result, cx| {
                            this.dialog_busy = false;
                            match result {
                                Ok(report) => {
                                    this.dialog = None;
                                    this.show_notice(
                                        tr("导入完成，{count} 项提示")
                                            .replace("{count}", &report.warnings.len().to_string()),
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
            Some(Dialog::AI) if !self.organize_submit_disabled(cx) => self.generate_ai(window, cx),
            Some(Dialog::AI) => (),
            Some(Dialog::Remote) => match &self.remote_editor {
                RemoteEditor::List => {
                    self.reset_remote_form(window, cx);
                    self.form["host"].focus_handle(cx).focus(window, cx);
                }
                RemoteEditor::Delete(config) => self.remove_remote(config.as_ref().clone(), cx),
                _ => self.connect_remote(false, window, cx),
            },
            Some(Dialog::Provider) => self.save_provider(cx),
            _ => {}
        }
    }
}
