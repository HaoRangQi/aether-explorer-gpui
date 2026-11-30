use crate::{
    app::{Dialog, Explorer},
    state::projection::format_size,
    views::icon,
};
use aether_core::{
    CancelToken, OperationContext, TaskState,
    operations::{FileOperation, execute_recorded_operation, prepare_operation},
};
use aether_platform_macos::{MacAtomicFs, MacTrash, volumes};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
impl Explorer {
    pub fn operation_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        MenuPopup::new(
            "more-popup",
            IconButton::new("more-actions", icon("more_horiz"), "文件操作")
                .button_size(ButtonSize::ExtraSmall)
                .map(|element| crate::ui_test::probe("more-actions", element)),
            self.build_operation_menu(cx),
        )
        .open(self.more_menu)
        .when(
            self.file_action_enabled(crate::views::file_actions::FileAction::OpenWith),
            |popup| {
                popup.submenu(
                    1,
                    self.build_open_with_menu(cx),
                    self.open_with_menu
                        == Some(crate::views::contextmenu::FileMenuOrigin::Operations),
                )
            },
        )
        .on_submenu_change(cx.listener(|this, open: &bool, _, cx| {
            if *open {
                this.open_with_submenu(crate::views::contextmenu::FileMenuOrigin::Operations, cx);
            } else if this.open_with_menu
                == Some(crate::views::contextmenu::FileMenuOrigin::Operations)
            {
                this.open_with_menu = None;
                cx.notify();
            }
        }))
        .on_open_change(cx.listener(|this, open, _, cx| {
            this.more_menu = *open;
            this.open_with_menu = None;
            if *open {
                this.refresh_sidebar_tags(cx);
            }
            cx.notify();
        }))
        .into_any_element()
    }
    pub fn copy_files(&mut self, cut: bool, cx: &mut Context<Self>) {
        let entries = self.selected();
        if entries.is_empty() || entries.iter().any(|e| !e.capabilities.copy) {
            return;
        }
        let paths = entries.iter().map(|e| e.path.clone()).collect::<Vec<_>>();
        let intent = if cut {
            aether_core::platform::TransferIntent::Cut
        } else {
            aether_core::platform::TransferIntent::Copy
        };
        let result = self
            .native_clipboard
            .borrow_mut()
            .write_files(&paths, intent);
        match result {
            Ok(_) => {
                self.clipboard = Some((paths, cut));
                self.show_notice(
                    if cut {
                        "已剪切，选择目标文件夹后粘贴"
                    } else {
                        "已复制，选择目标文件夹后粘贴"
                    }
                    .into(),
                    cx,
                );
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
    }
    pub fn paste_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target_dir) = self.local_directory() else {
            return;
        };
        let snapshot = self.native_clipboard.borrow_mut().read_files();
        match snapshot {
            Ok(Some(snapshot)) => {
                if let Err(error) = self.native_clipboard.borrow().validate_snapshot(&snapshot) {
                    self.error = Some(error.to_string());
                    cx.notify();
                    return;
                }
                self.clipboard_snapshot = Some(snapshot.clone());
                let operation = if snapshot.intent == aether_core::platform::TransferIntent::Cut {
                    FileOperation::Move {
                        sources: snapshot.paths,
                        target_dir,
                    }
                } else {
                    FileOperation::Copy {
                        sources: snapshot.paths,
                        target_dir,
                    }
                };
                self.prepare(operation, window, cx);
            }
            Ok(None) => {
                self.show_notice("剪贴板中没有文件".into(), cx);
                cx.notify();
            }
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }
    pub fn favorite_selected(&mut self, cx: &mut Context<Self>) {
        let locations = self
            .selected()
            .iter()
            .map(|e| e.key.0.clone())
            .collect::<Vec<_>>();
        let store = self.services.store.clone();
        self.job(
            move || {
                for location in locations {
                    store
                        .set_favorite(&location, true)
                        .map_err(|e| e.to_string())?;
                }
                Ok(())
            },
            |this, result, cx| match result {
                Ok(()) => this.show_notice("已添加到收藏".into(), cx),
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
    pub fn prepare(&mut self, operation: FileOperation, _: &mut Window, cx: &mut Context<Self>) {
        if aether_platform_macos::updater::installation_pending() {
            self.error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            cx.notify();
            return;
        }
        self.pending_operation = Some(operation.clone());
        self.operation_plan = None;
        self.operation_conflict = false;
        self.dialog = Some(Dialog::Transfer);
        self.dialog_busy = true;
        self.dialog_error = None;
        self.more_menu = false;
        let strategy = self.conflict;
        self.job(
            move || Ok(prepare_operation(operation, strategy)),
            |this, result, _| {
                this.dialog_busy = false;
                match result {
                    Ok(Ok(plan)) => this.operation_plan = Some(plan),
                    Ok(Err(error)) => {
                        this.operation_conflict = error.kind == aether_core::AppErrorKind::Conflict;
                        this.dialog_error = Some(error.to_string());
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn execute_plan(&mut self, cx: &mut Context<Self>) {
        if let Some(snapshot) = &self.clipboard_snapshot
            && let Err(error) = self.native_clipboard.borrow().validate_snapshot(snapshot)
        {
            self.dialog_error = Some(error.to_string());
            cx.notify();
            return;
        }
        let Some(plan) = self.operation_plan.take() else {
            return;
        };
        let confirmed = plan.confirm();
        let id = confirmed.id().to_string();
        let cancel = CancelToken::new();
        if !self
            .services
            .tasks
            .register(&id, "文件操作", cancel.clone())
        {
            return;
        }
        let services = self.services.clone();
        let slots = services.operation_slots.clone();
        let store = self.services.store.clone();
        let days = self.settings.number("aiOpsHistoryRetentionDays") as u32;
        let max = self.settings.number("maxHistorySessions") as usize;
        services.runtime.spawn({
            let services = services.clone();
            async move {
                let Ok(_permit) = slots.acquire_owned().await else {
                    return;
                };
                if services.tasks.start(&id).is_err() {
                    services.tasks.finish(
                        &id,
                        aether_core::OperationResult {
                            operation_id: id.clone(),
                            state: TaskState::Cancelled,
                            effects: Vec::new(),
                            warnings: Vec::new(),
                        },
                    );
                    let _ = services.task_events.send(());
                    return;
                }
                let _ = services.task_events.send(());
                let task_services = services.clone();
                let progress_id = id.clone();
                let context = OperationContext {
                    cancel,
                    progress: Some(Arc::new(move |progress| {
                        task_services.tasks.report(&progress_id, progress);
                        let _ = task_services.task_events.send(());
                    })),
                };
                let result = tokio::task::spawn_blocking(move || {
                    let result = execute_recorded_operation(
                        &store,
                        &confirmed,
                        &MacAtomicFs,
                        &MacTrash,
                        &context,
                        "manual",
                        "File operation",
                    );
                    let _ = store.purge_history(days, max);
                    result
                })
                .await;
                match result {
                    Ok(Ok(result)) => services.tasks.finish(&id, result),
                    Ok(Err(error)) => services.tasks.finish(
                        &id,
                        aether_core::OperationResult {
                            operation_id: id.clone(),
                            state: TaskState::Failed,
                            effects: Vec::new(),
                            warnings: vec![error],
                        },
                    ),
                    Err(error) => services.tasks.finish(
                        &id,
                        aether_core::OperationResult {
                            operation_id: id.clone(),
                            state: TaskState::Failed,
                            effects: Vec::new(),
                            warnings: vec![aether_core::AppError::internal(error.to_string())],
                        },
                    ),
                }
                let _ = services.task_events.send(());
            }
        });
        self.dialog_busy = false;
        self.show_notice("任务已开始，可以继续浏览文件".into(), cx);
        cx.notify();
    }
    pub fn quick_look(&mut self, cx: &mut Context<Self>) {
        if !self.settings.bool("enableSpacePreview") {
            return;
        }
        let paths = self
            .selected()
            .iter()
            .filter(|e| e.capabilities.preview)
            .map(|e| e.path.clone())
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return;
        }
        match aether_platform_macos::preview::QuickLookSession::show(&paths) {
            Ok(session) => self.quick_look_session = Some(session),
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
    }
    pub fn refresh_storage(&mut self, cx: &mut Context<Self>) {
        self.storage_loading = true;
        self.job(
            || volumes::list().map_err(|e| e.to_string()),
            |this, result, _| {
                this.storage_loading = false;
                match result {
                    Ok(volumes) => this.volumes = volumes,
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn render_storage(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("storage-page")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_8()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("存储空间", "Storage")),
                    )
                    .child(
                        MaterialButton::new("refresh-volumes")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("refresh"))
                            .child(self.t("刷新", "Refresh"))
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_storage(cx))),
                    ),
            )
            .when(self.storage_loading, |d| {
                d.child(super::expressive::wave_progress(
                    "storage-loading",
                    self.t("正在读取磁盘信息…", "Loading volumes…"),
                    None,
                ))
            })
            .children(self.volumes.iter().enumerate().map(|(index, volume)| {
                let path = volume.path.clone();
                let eject_path = path.clone();
                let used = volume.total_bytes.saturating_sub(volume.available_bytes);
                div()
                    .p_6()
                    .rounded(px(24.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                icon("hard_drive")
                                    .size(px(34.))
                                    .color(color(ColorRole::PRIMARY)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .child(div().text_size(px(20.)).child(volume.name.clone()))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(format!(
                                                "{} · {}",
                                                volume.filesystem,
                                                volume.path.display()
                                            )),
                                    ),
                            )
                            .when(!volume.is_root, |d| {
                                d.child(
                                    IconButton::new(("eject", index), icon("eject"), "推出磁盘")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let path = eject_path.clone();
                                            this.job(
                                                move || {
                                                    volumes::eject(&path).map_err(|e| e.to_string())
                                                },
                                                |this, result, cx| match result {
                                                    Ok(()) => this.refresh_storage(cx),
                                                    Err(e) => this.error = Some(e),
                                                },
                                                cx,
                                            );
                                        })),
                                )
                            }),
                    )
                    .child(
                        div()
                            .h(px(12.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(color(ColorRole::SURFACE_CONTAINER_HIGHEST))
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(if volume.total_bytes > 0 {
                                        used as f32 / volume.total_bytes as f32
                                    } else {
                                        0.
                                    }))
                                    .bg(color(ColorRole::PRIMARY)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_size(px(13.))
                            .child(format!("已用 {}", format_size(Some(used))))
                            .child(format!(
                                "可用 {} / {}",
                                format_size(Some(volume.available_bytes)),
                                format_size(Some(volume.total_bytes))
                            )),
                    )
                    .into_any_element()
            }))
            .into_any_element()
    }
    pub fn refresh_history(&mut self, cx: &mut Context<Self>) {
        self.history_loading = true;
        let store = self.services.store.clone();
        let query = self.history_query.clone();
        self.job(
            move || store.history(&query).map_err(|e| e.to_string()),
            |this, result, _| {
                this.history_loading = false;
                match result {
                    Ok(records) => this.history_records = records,
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn render_history(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let tasks = self.services.tasks.snapshot();
        let records = self.history_records.clone();
        div()
            .id("history-page")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_8()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("操作历史", "Operation history")),
                    )
                    .child(
                        MaterialButton::new("history-refresh")
                            .variant(ButtonVariant::Text)
                            .icon(icon("refresh"))
                            .child("刷新")
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_history(cx))),
                    ),
            )
            .child(
                div().flex().gap_2().children(
                    [(None, "全部"), (Some("manual"), "手动"), (Some("ai"), "AI")]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (source, label))| {
                            MaterialButton::new(("history-filter", index))
                                .variant(if self.history_query.source.as_deref() == source {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Outlined
                                })
                                .child(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.history_query.source = source.map(str::to_owned);
                                    this.history_query.offset = 0;
                                    this.refresh_history(cx);
                                }))
                        }),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child("时间范围")
                    .children(
                        [(7, "7 天"), (30, "30 天"), (90, "90 天")]
                            .into_iter()
                            .enumerate()
                            .map(|(index, (days, label))| {
                                MaterialButton::new(("history-date", index))
                                    .variant(ButtonVariant::Text)
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.history_query.from_ms = Some(
                                            chrono::Utc::now().timestamp_millis()
                                                - days * 86_400_000,
                                        );
                                        this.history_query.offset = 0;
                                        this.refresh_history(cx);
                                    }))
                            }),
                    ),
            )
            .children(
                tasks
                    .into_iter()
                    .filter(|t| !t.state.is_terminal())
                    .enumerate()
                    .map(|(index, task)| {
                        let task_id = task.id.clone();
                        div()
                            .p_5()
                            .rounded(px(20.))
                            .bg(color(ColorRole::SECONDARY_CONTAINER))
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(super::expressive::task_ring(
                                ("transfer-ring", index),
                                task.title.clone(),
                                task.progress
                                    .bytes_total
                                    .filter(|total| *total > 0)
                                    .map(|total| {
                                        task.progress.bytes_completed as f32 / total as f32
                                    }),
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .child(format!(
                                        "{} · {}",
                                        task.title,
                                        if task.state == TaskState::Cancelling {
                                            "正在取消"
                                        } else {
                                            "进行中"
                                        }
                                    ))
                                    .child(format!(
                                        "{} 项 · {}",
                                        task.progress.items_completed,
                                        format_size(Some(task.progress.bytes_completed))
                                    )),
                            )
                            .child(
                                MaterialButton::new(("cancel-task", index))
                                    .variant(ButtonVariant::Text)
                                    .disabled(task.state == TaskState::Cancelling)
                                    .child("取消")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let _ = this.services.tasks.cancel(&task_id);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    }),
            )
            .when(self.history_loading, |d| {
                d.child(super::expressive::wave_progress(
                    "history-loading",
                    self.t("正在读取历史…", "Loading history…"),
                    None,
                ))
            })
            .when(records.is_empty() && !self.history_loading, |d| {
                d.child(
                    div()
                        .py_12()
                        .text_center()
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t("还没有操作记录", "No operations yet")),
                )
            })
            .children(records.into_iter().enumerate().map(|(index, record)| {
                let id = record.id.clone();
                let expand_id = id.clone();
                let delete_id = id.clone();
                let revision = record.revision;
                let expanded = self.history_expanded.as_ref() == Some(&id);
                div()
                    .p_5()
                    .rounded(px(20.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(icon(if record.source == "ai" {
                                "auto_awesome"
                            } else {
                                "folder"
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .child(
                                        div().font_weight(FontWeight::MEDIUM).child(record.title),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(format!(
                                                "{} · {}",
                                                crate::state::projection::format_date(Some(
                                                    aether_core::Timestamp(
                                                        record.timestamp_ms as i128 * 1_000_000
                                                    )
                                                )),
                                                record.summary
                                            )),
                                    ),
                            )
                            .child(
                                MaterialButton::new(("history-detail", index))
                                    .variant(ButtonVariant::Text)
                                    .child(if expanded { "收起" } else { "详情" })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.history_expanded =
                                            if this.history_expanded.as_ref() == Some(&expand_id) {
                                                None
                                            } else {
                                                Some(expand_id.clone())
                                            };
                                        cx.notify();
                                    })),
                            )
                            .child(
                                MaterialButton::new(("undo", index))
                                    .variant(ButtonVariant::Tonal)
                                    .disabled(!record.can_undo)
                                    .icon(icon("undo"))
                                    .child("撤销")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let store = this.services.store.clone();
                                        let id = id.clone();
                                        let task_id = format!("undo:{id}:{revision}");
                                        let result_id = task_id.clone();
                                        match this.services.submit_task(
                                            task_id,
                                            "撤销文件操作",
                                            move |context| {
                                                let session = aether_core::history::undo_session(
                                                    &store,
                                                    &id,
                                                    revision,
                                                    &MacAtomicFs,
                                                    &MacTrash,
                                                    context,
                                                )?;
                                                Ok(aether_core::OperationResult {
                                                    operation_id: result_id,
                                                    state: if session.status == "undone" {
                                                        TaskState::Succeeded
                                                    } else {
                                                        TaskState::Partial
                                                    },
                                                    effects: session.effects,
                                                    warnings: Vec::new(),
                                                })
                                            },
                                        ) {
                                            Ok(true) => this.show_notice(
                                                "正在撤销，可在任务列表查看进度".into(),
                                                cx,
                                            ),
                                            Ok(false) => {
                                                this.show_notice("此记录已在撤销中".into(), cx)
                                            }
                                            Err(error) => this.error = Some(error.to_string()),
                                        }
                                        cx.notify();
                                    }))
                                    .map(|element| crate::ui_test::probe(("undo", index), element)),
                            )
                            .child(
                                IconButton::new(
                                    ("delete-history", index),
                                    icon("delete"),
                                    "删除记录",
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        let store = this.services.store.clone();
                                        let id = delete_id.clone();
                                        this.job(
                                            move || {
                                                store.delete_history(&id).map_err(|e| e.to_string())
                                            },
                                            |this, result, cx| match result {
                                                Ok(()) => this.refresh_history(cx),
                                                Err(error) => this.error = Some(error),
                                            },
                                            cx,
                                        );
                                    },
                                )),
                            ),
                    )
                    .when(expanded, |d| {
                        d.children(record.effects.into_iter().map(|effect| {
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .p_3()
                                .rounded(px(12.))
                                .bg(color(ColorRole::SURFACE_CONTAINER))
                                .text_size(px(12.))
                                .child(format!(
                                    "{} · {}",
                                    effect
                                        .actual_destination
                                        .as_ref()
                                        .or(effect.source.as_ref())
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_default(),
                                    outcome_label(effect.outcome)
                                ))
                                .when_some(effect.error.map(|e| e.to_string()), |d, error| {
                                    d.child(div().text_color(color(ColorRole::ERROR)).child(error))
                                })
                                .when(
                                    matches!(
                                        effect.undo,
                                        aether_core::UndoEligibility::Unavailable(_)
                                    ),
                                    |d| d.child(format!("撤销：{:?}", effect.undo)),
                                )
                        }))
                    })
                    .into_any_element()
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .children([10usize, 20, 50].into_iter().map(|limit| {
                                MaterialButton::new(("history-size", limit))
                                    .variant(if self.history_query.limit == limit {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .child(format!("{limit} / 页"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.history_query.limit = limit;
                                        this.history_query.offset = 0;
                                        this.refresh_history(cx);
                                    }))
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                MaterialButton::new("history-prev")
                                    .variant(ButtonVariant::Outlined)
                                    .disabled(self.history_query.offset == 0)
                                    .child("上一页")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.history_query.offset = this
                                            .history_query
                                            .offset
                                            .saturating_sub(this.history_query.limit);
                                        this.refresh_history(cx);
                                    })),
                            )
                            .child(
                                MaterialButton::new("history-next")
                                    .variant(ButtonVariant::Outlined)
                                    .disabled(self.history_records.len() < self.history_query.limit)
                                    .child("下一页")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.history_query.offset += this.history_query.limit;
                                        this.refresh_history(cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
pub fn outcome_label(outcome: aether_core::ItemOutcome) -> &'static str {
    use aether_core::ItemOutcome::*;
    match outcome {
        Moved => "已移动",
        Copied => "已复制",
        CopiedCrossDevice => "已复制，源保留",
        Renamed => "已重命名",
        Created => "已创建",
        Trashed => "已移到废纸篓",
        SkippedSameDirectory => "同目录，已跳过",
        SkippedConflict => "冲突，已跳过",
        Failed => "失败",
        Cancelled => "已取消",
    }
}

use std::sync::Arc;
