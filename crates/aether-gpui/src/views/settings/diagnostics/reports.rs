//! 诊断只展示白名单字段。崩溃记录与普通报告相互独立，仅由用户主动复制。
use super::*;
use aether_core::{TaskState, ai::ProviderConfig, transfer::TaskSnapshot};
use aether_platform::{
    AppPaths,
    diagnostics::{self, CrashNotice},
};

#[derive(Default)]
pub(crate) struct Diagnostics {
    pending: Option<CrashNotice>,
    unavailable: bool,
    acknowledging: bool,
    loading: bool,
    latest: Option<CrashNotice>,
    empty: bool,
}

impl Global for Diagnostics {}

impl Diagnostics {
    pub(crate) fn startup(paths: &AppPaths) -> Self {
        let hook = diagnostics::install_panic_hook(paths);
        let previous = diagnostics::take_previous_crash(paths);
        Self {
            unavailable: hook.is_err() || previous.is_err(),
            pending: previous.ok().flatten(),
            ..Self::default()
        }
    }

    pub(crate) fn first_window(cx: &mut App) -> Self {
        if cx.has_global::<Self>() {
            cx.remove_global::<Self>()
        } else {
            Self::default()
        }
    }
}

fn support_report(
    tasks: &[TaskSnapshot],
    providers: &[ProviderConfig],
    windows: usize,
    dark: bool,
    language: Language,
) -> String {
    let mut active = 0;
    let mut failed = 0;
    let mut kinds = std::collections::BTreeSet::new();
    for task in tasks {
        active += usize::from(!task.state.is_terminal());
        failed += usize::from(matches!(task.state, TaskState::Failed | TaskState::Partial));
        // 只允许枚举值，不能复制错误 code、路径、服务端响应或请求正文。
        if let Some(result) = &task.result {
            for error in result.warnings.iter().chain(
                result
                    .effects
                    .iter()
                    .flat_map(|effect| effect.error.iter().chain(&effect.warnings)),
            ) {
                kinds.insert(format!("{:?}", error.kind));
            }
        }
        if let Some(error) = task
            .plugin_result
            .as_ref()
            .and_then(|result| result.error.as_ref())
        {
            kinds.insert(format!("{:?}", error.kind));
        }
    }
    let mut report = format!(
        "Aether Explorer GPUI {} · {} {}\nDatabase schema: {} · Settings schema: 1\nActive tasks: {active} · Failed or partial: {failed} · Windows: {windows}\nMode: {} · UI: {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        aether_core::storage::DATABASE_SCHEMA_VERSION,
        if dark { "dark" } else { "light" },
        match language {
            Language::Chinese => "zh",
            Language::English => "en",
        },
    );
    if !kinds.is_empty() {
        report.push_str("\nTask error and warning types: ");
        report.push_str(&kinds.into_iter().collect::<Vec<_>>().join(", "));
    }
    if !providers.is_empty() {
        // 仅检查设置已有的凭据引用，不访问钥匙串，也不暴露提供商名称和地址。
        let enabled = providers.iter().filter(|provider| provider.enabled).count();
        let referenced = providers
            .iter()
            .filter(|provider| provider.secret_id.is_some())
            .count();
        report.push_str(&format!(
            "\nAI providers: {} · Enabled: {enabled} · Credential references: {referenced}",
            providers.len()
        ));
    }
    report
}

impl Explorer {
    pub(crate) fn render_crash_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let unavailable = self.diagnostics.unavailable;
        let viewed = self.diagnostics.pending.as_ref().is_some_and(|pending| {
            self.diagnostics
                .latest
                .as_ref()
                .is_some_and(|latest| latest.record_id == pending.record_id)
        });
        let label = if unavailable {
            self.t(
                "崩溃记录暂时不可用，请检查日志目录权限。",
                "Crash records unavailable. Check the log folder permissions.",
            )
        } else {
            let notice = self.diagnostics.pending.as_ref()?;
            let date = i64::try_from(notice.occurred_at_unix_seconds)
                .ok()
                .and_then(|seconds| chrono::DateTime::from_timestamp(seconds, 0))
                .map(|date| {
                    date.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M")
                        .to_string()
                });
            let mut label = self.t("检测到上次运行的崩溃记录", "A previous crash was recorded");
            if let Some(date) = date {
                label.push_str(&format!(" · {date}"));
            }
            label
        };
        Some(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .px_4()
                .py_1()
                .bg(color(ColorRole::SECONDARY_CONTAINER))
                .text_color(color(ColorRole::ON_SECONDARY_CONTAINER))
                .child(icon("info"))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(theme::text_size(13.))
                        .child(label),
                )
                .when(!unavailable, |row| {
                    row.child(crate::ui_test::probe(
                        "view-startup-crash",
                        MaterialButton::new("view-startup-crash")
                            .variant(ButtonVariant::Text)
                            .child(self.t("查看报告", "View report"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_settings_search(window, cx);
                                this.page = crate::state::Page::Settings;
                                this.settings_section = 5;
                                this.diagnostics.latest = this.diagnostics.pending.clone();
                                this.diagnostics.empty = false;
                                this.settings_search.pending.set(Some("crashReport"));
                                this.workspace_focus.focus(window, cx);
                                cx.notify();
                            })),
                    ))
                })
                .child(crate::ui_test::probe(
                    "acknowledge-crash",
                    MaterialButton::new("acknowledge-crash")
                        .variant(ButtonVariant::Text)
                        .disabled(self.diagnostics.acknowledging)
                        .child(if viewed || unavailable {
                            self.t("知道了", "Got it")
                        } else {
                            self.t("稍后查看", "View later")
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.diagnostics.unavailable {
                                this.diagnostics.unavailable = false;
                                cx.notify();
                                return;
                            }
                            if !viewed {
                                // 暂时关闭不写已读标记，下一次启动仍可查看。
                                this.diagnostics.pending = None;
                                cx.notify();
                                return;
                            }
                            let Some(notice) = &this.diagnostics.pending else {
                                return;
                            };
                            this.diagnostics.acknowledging = true;
                            let id = notice.record_id.clone();
                            let paths = this.paths.clone();
                            this.job(
                                move || {
                                    diagnostics::acknowledge_crash(&paths, &id).map_err(Into::into)
                                },
                                |this, result, _| {
                                    this.diagnostics.acknowledging = false;
                                    match result {
                                        Ok(()) => this.diagnostics.pending = None,
                                        Err(error) => this.error = Some(error),
                                    }
                                },
                                cx,
                            );
                        })),
                ))
                .into_any_element(),
        )
    }

    fn copy_report(
        &self,
        id: &'static str,
        label: String,
        text: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        crate::ui_test::probe(
            id,
            MaterialButton::new(id)
                .variant(ButtonVariant::Text)
                .icon(icon("content_copy"))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let result = this.native_clipboard.borrow_mut().write_text(&text);
                    match result {
                        Ok(()) => this.show_notice(tr("诊断信息已复制"), cx),
                        Err(error) => this.error = Some(crate::i18n::display_error(error)),
                    }
                    cx.notify();
                })),
        )
        .into_any_element()
    }

    pub(super) fn render_diagnostic_report(&self, cx: &mut Context<Self>) -> Div {
        let text = support_report(
            &self.services.tasks.snapshot(),
            &self.ai_providers,
            cx.windows().len(),
            self.dark,
            self.language,
        );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .text_size(theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(text.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(self.copy_report("copy-diagnostics", tr("复制诊断信息"), text, cx))
                    .children(
                        [
                            ("open-logs", tr("打开日志目录"), self.paths.logs.clone()),
                            (
                                "open-profile",
                                self.t("打开配置目录", "Open settings folder"),
                                self.paths.data.clone(),
                            ),
                        ]
                        .into_iter()
                        .map(|(id, label, path)| {
                            crate::ui_test::probe(
                                id,
                                MaterialButton::new(id)
                                    .variant(ButtonVariant::Text)
                                    .icon(icon("folder_open"))
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let path = path.clone();
                                        this.job(
                                            move || {
                                                if !std::fs::symlink_metadata(&path)?.is_dir() {
                                                    return Err(aether_core::AppError::new(
                                                        aether_core::AppErrorKind::InvalidPath,
                                                        "Expected a profile directory",
                                                    )
                                                    .into());
                                                }
                                                aether_platform::workspace::open(&path)
                                                    .map_err(Into::into)
                                            },
                                            |this, result, _| {
                                                if let Err(error) = result {
                                                    this.error = Some(error)
                                                }
                                            },
                                            cx,
                                        );
                                    })),
                            )
                        }),
                    ),
            )
    }

    pub(super) fn render_crash_report(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(crate::ui_test::probe(
                        "read-latest-crash",
                        MaterialButton::new("read-latest-crash")
                            .variant(ButtonVariant::Outlined)
                            .icon(icon("history"))
                            .child(self.t("查看最近一次崩溃", "View latest crash"))
                            .disabled(self.diagnostics.loading)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let paths = this.paths.clone();
                                this.diagnostics.loading = true;
                                this.diagnostics.empty = false;
                                this.job(
                                    move || {
                                        diagnostics::read_latest_crash(&paths).map_err(Into::into)
                                    },
                                    |this, result, _| {
                                        this.diagnostics.loading = false;
                                        match result {
                                            Ok(record) => {
                                                this.diagnostics.empty = record.is_none();
                                                this.diagnostics.latest = record;
                                            }
                                            Err(error) => {
                                                this.diagnostics.latest = None;
                                                this.error = Some(error);
                                            }
                                        }
                                    },
                                    cx,
                                );
                                cx.notify();
                            })),
                    ))
                    .when_some(self.diagnostics.latest.as_ref(), |row, record| {
                        row.child(self.copy_report(
                            "copy-crash",
                            self.t("复制崩溃报告", "Copy crash report"),
                            record.message.clone(),
                            cx,
                        ))
                    }),
            )
            .when_some(self.diagnostics.latest.as_ref(), |column, notice| {
                column.child(
                    div()
                        .text_size(theme::text_size(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(notice.message.clone()),
                )
            })
            .when(self.diagnostics.empty, |column| {
                column.child(crate::ui_test::probe(
                    "no-crash-record",
                    div()
                        .text_size(theme::text_size(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t("未找到本地崩溃记录。", "No local crash record found.")),
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, ProviderConfig, TaskState, support_report};
    use aether_core::{
        AppError, AppErrorKind, CancelToken, OperationResult, ai::ProviderKind, secrets::SecretId,
        transfer::TransferManager,
    };

    #[test]
    fn support_report_uses_counts_and_current_schema_without_paths_or_free_text() {
        let tasks = TransferManager::new();
        let private = "private-fixture";
        for id in ["active", "cancelled", "failed", "partial"] {
            assert!(tasks.register_with_paths(
                id,
                private,
                vec!["/private-fixture".into()],
                CancelToken::new()
            ));
        }
        tasks.start("active").unwrap();
        tasks.cancel("cancelled").unwrap();
        for (id, state) in [
            ("failed", TaskState::Failed),
            ("partial", TaskState::Partial),
        ] {
            tasks.finish(
                id,
                OperationResult {
                    operation_id: id.to_string(),
                    state,
                    effects: vec![],
                    warnings: vec![
                        AppError::new(AppErrorKind::Network, "Authorization: private-fixture")
                            .with_code(private)
                            .at("/private-fixture"),
                    ],
                },
            );
        }
        let mut provider = ProviderConfig::new(private, ProviderKind::OpenAi);
        provider.enabled = true;
        provider.base_url = "https://private-fixture".into();
        provider.secret_id = Some(SecretId(private.into()));
        let report = support_report(&tasks.snapshot(), &[provider], 3, true, Language::English);
        assert!(report.contains(&format!(
            "Database schema: {}",
            aether_core::storage::DATABASE_SCHEMA_VERSION
        )));
        assert!(report.contains("Active tasks: 1 · Failed or partial: 2 · Windows: 3"));
        assert!(report.contains("Mode: dark · UI: en"));
        assert!(report.contains("AI providers: 1 · Enabled: 1 · Credential references: 1"));
        assert_eq!(report.matches("Network").count(), 1);
        assert!(!report.contains(private) && !report.contains("Authorization"));
        assert!(!report.contains('/') && !report.contains('\\'));
        let empty = support_report(&[], &[], 1, false, Language::Chinese);
        assert!(empty.contains("Active tasks: 0 · Failed or partial: 0"));
        assert!(empty.contains("Mode: light · UI: zh"));
    }
}
