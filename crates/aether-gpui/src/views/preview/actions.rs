use super::*;
use aether_core::{ConflictStrategy, operations::FileOperation};

impl Explorer {
    pub(super) fn render_preview_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let pane = self.tab().pane();
        let selected = pane.selection_info();
        let enabled_actions = self
            .file_actions()
            .into_iter()
            .filter_map(|(action, _, _, enabled)| enabled.then_some(action))
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .pt_2()
            .border_t_1()
            .border_color(theme::tokens().divider)
            .when_some(
                pane.single_selected().filter(|entry| {
                    entry.capabilities.open
                        || entry.capabilities.read_children
                        || selected.can_collect()
                }),
                |actions, entry| {
                    actions.child(crate::ui_test::probe(
                        "preview-primary-actions",
                        self.preview_primary_actions(entry, cx),
                    ))
                },
            )
            .child(
                MaterialButton::new("inspector-copy-to")
                    .variant(ButtonVariant::Filled)
                    .icon(icon("file_copy"))
                    .accessibility_label(self.t("复制到…", "Copy to…"))
                    .disabled(!selected.can_copy())
                    .child(self.t("复制到…", "Copy to…"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let entries = this.selected();
                        if entries.is_empty()
                            || entries.iter().any(|entry| {
                                !entry.capabilities.copy
                                    || !matches!(entry.key.0, Location::Local(_))
                            })
                        {
                            return;
                        }
                        this.native_dialog_in(
                            aether_platform::dialogs::choose_directory(
                                this.local_directory().as_deref(),
                            ),
                            window,
                            cx,
                            move |this, result, window, cx| match result {
                                Ok(Some(target_dir)) => {
                                    this.conflict = ConflictStrategy::Abort;
                                    this.prepare(
                                        FileOperation::Copy {
                                            sources: entries
                                                .into_iter()
                                                .map(|entry| entry.path)
                                                .collect(),
                                            target_dir,
                                        },
                                        window,
                                        cx,
                                    );
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    this.error = Some(crate::i18n::display_error(error));
                                    cx.notify();
                                }
                            },
                        )
                    }))
                    .map(|button| crate::ui_test::probe("inspector-copy-to", button)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        self.inspector_action(
                            "inspector-rename",
                            FileAction::Rename,
                            "edit",
                            self.t("重命名", "Rename"),
                            &enabled_actions,
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(
                        self.inspector_action(
                            "inspector-trash",
                            FileAction::Trash,
                            "delete",
                            if cfg!(windows) {
                                self.t("回收站", "Recycle Bin")
                            } else {
                                self.t("废纸篓", "Trash")
                            },
                            &enabled_actions,
                            cx,
                        )
                        .tone(ButtonTone::Danger)
                        .flex_1(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        self.inspector_action(
                            "inspector-quicklook",
                            FileAction::QuickLook,
                            "visibility",
                            if cfg!(windows) {
                                self.t("默认应用", "Default app")
                            } else {
                                "Quick Look".into()
                            },
                            &enabled_actions,
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(
                        self.inspector_action(
                            "inspector-finder",
                            FileAction::Reveal,
                            "folder_open",
                            if cfg!(windows) {
                                self.t("资源管理器", "File Explorer")
                            } else {
                                "Finder".into()
                            },
                            &enabled_actions,
                            cx,
                        )
                        .flex_1(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        self.inspector_action(
                            "inspector-favorite",
                            FileAction::Favorite,
                            "star",
                            self.t("收藏", "Favorite"),
                            &enabled_actions,
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(
                        self.inspector_action(
                            "inspector-tag",
                            FileAction::Tag,
                            "label",
                            self.t("标签", "Tags"),
                            &enabled_actions,
                            cx,
                        )
                        .flex_1(),
                    ),
            )
            .when(selected.indices.len() > 1, |d| {
                d.child(self.inspector_action(
                    "inspector-open",
                    FileAction::Open,
                    "open_in_new",
                    self.t("打开", "Open"),
                    &enabled_actions,
                    cx,
                ))
            })
            .child(self.inspector_action(
                "inspector-terminal",
                FileAction::Terminal,
                "terminal",
                self.t("在终端中打开", "Open in Terminal"),
                &enabled_actions,
                cx,
            ))
            .into_any_element()
    }

    fn preview_primary_actions(&self, entry: &FileEntry, cx: &mut Context<Self>) -> AnyElement {
        let enabled = self.tab().pane().selection_info();
        div()
            .flex()
            .items_center()
            .gap_2()
            .when(
                entry.capabilities.open || entry.capabilities.read_children,
                |row| {
                    row.child(
                        self.inspector_action(
                            "inspector-open",
                            FileAction::Open,
                            "open_in_new",
                            self.t("打开", "Open"),
                            &[FileAction::Open],
                            cx,
                        )
                        .flex_1(),
                    )
                },
            )
            .when(enabled.can_collect(), |row| {
                row.child(
                    self.inspector_action(
                        "inspector-add-tray",
                        FileAction::AddToTray,
                        "inventory_2",
                        self.t("暂存…", "Add to tray…"),
                        &[FileAction::AddToTray],
                        cx,
                    )
                    .flex_1(),
                )
            })
            .into_any_element()
    }

    fn inspector_action(
        &self,
        id: &'static str,
        action: FileAction,
        symbol: &'static str,
        label: String,
        enabled_actions: &[FileAction],
        cx: &mut Context<Self>,
    ) -> MaterialButton {
        let enabled = enabled_actions.contains(&action);
        MaterialButton::new(id)
            .variant(ButtonVariant::Tonal)
            .button_size(ButtonSize::Small)
            .icon(icon(symbol))
            .accessibility_label(label.clone())
            .disabled(!enabled)
            .child(label)
            .on_click(
                cx.listener(move |this, _, window, cx| this.run_file_action(action, window, cx)),
            )
    }
}
