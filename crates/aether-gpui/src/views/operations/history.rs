use super::presentation::{
    category_icon, category_label, effect_path, outcome_label, record_summary, result_counts,
    status_label, undo_reason,
};
use super::*;
use aether_core::history::{HistoryQuery, HistorySession};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    Source,
    Date,
    Status,
    Category,
}

const SOURCES: &[Option<&str>] = &[None, Some("manual"), Some("ai")];
const STATUSES: &[Option<&str>] = &[
    None,
    Some("success"),
    Some("partial"),
    Some("failed"),
    Some("cancelled"),
    Some("undone"),
    Some("undo_partial"),
    Some("undo_failed"),
];
const CATEGORIES: &[Option<&str>] = &[
    None,
    Some("rename"),
    Some("copy"),
    Some("move"),
    Some("create-file"),
    Some("create-folder"),
    Some("trash"),
    Some("delete"),
    Some("compress"),
    Some("decompress"),
    Some("batch"),
];
const DAYS: &[Option<i64>] = &[None, Some(7), Some(30), Some(90)];
const CUSTOM: usize = DAYS.len();

fn local_range(from: &str, to: &str) -> Option<(Option<i64>, Option<i64>)> {
    use chrono::{Local, NaiveDate};
    let parse = |s: &str| {
        let date = NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()?;
        (s.trim().len() == 10).then_some(date)
    };
    let midnight = |date: NaiveDate| {
        date.and_hms_opt(0, 0, 0)?
            .and_local_timezone(Local)
            .earliest()
            .map(|d| d.timestamp_millis())
    };
    let start = if from.trim().is_empty() {
        None
    } else {
        Some(midnight(parse(from)?)?)
    };
    // SQL 两端均包含，按下一个本地日的午夜计算，不能假定每天都是 24 小时。
    let end = if to.trim().is_empty() {
        None
    } else {
        Some(midnight(parse(to)?.succ_opt()?)? - 1)
    };
    if start.is_none() && end.is_none() || start.zip(end).is_some_and(|(a, b)| a > b) {
        return None;
    }
    Some((start, end))
}

pub(super) fn filter_active(query: &HistoryQuery) -> bool {
    !query.search.is_empty()
        || query.source.is_some()
        || query.status.is_some()
        || query.category.is_some()
        || query.from_ms.is_some()
        || query.to_ms.is_some()
}

fn timestamp(milliseconds: i64) -> String {
    chrono::DateTime::from_timestamp_millis(milliseconds)
        .map(|date| {
            date.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

fn history_task_paths(record: &HistorySession) -> Vec<std::path::PathBuf> {
    record
        .effects
        .iter()
        .flat_map(|effect| {
            effect
                .source
                .iter()
                .chain(effect.actual_destination.iter())
                .chain(effect.requested_destination.iter())
        })
        .cloned()
        .collect()
}

fn query_filter(
    kind: Filter,
    id: &'static str,
    label: String,
    options: Vec<String>,
    selected: usize,
    open: &Entity<Option<Filter>>,
    cx: &mut Context<Explorer>,
) -> AnyElement {
    let is_open = *open.read(cx) == Some(kind);
    let open_change = open.clone();
    let choose = open.clone();
    ExposedDropdown::new(id, label)
        .density(TextFieldDensity::Compact)
        .width(if kind == Filter::Category { 146. } else { 128. })
        .options(options)
        .selected(Some(selected))
        .open(is_open)
        .on_open_change(cx.listener(move |_, value: &bool, _, cx| {
            open_change.update(cx, |state, cx| {
                *state = value.then_some(kind);
                cx.notify();
            });
        }))
        .on_select(cx.listener(move |this, index: &usize, _, cx| {
            match kind {
                Filter::Source => this.history_query.source = SOURCES[*index].map(str::to_owned),
                Filter::Status => this.history_query.status = STATUSES[*index].map(str::to_owned),
                Filter::Category => {
                    this.history_query.category = CATEGORIES[*index].map(str::to_owned)
                }
                Filter::Date if *index == CUSTOM => {
                    this.history_period = CUSTOM;
                    choose.update(cx, |state, cx| {
                        *state = None;
                        cx.notify();
                    });
                    this.apply_history_dates(cx);
                    return;
                }
                Filter::Date => {
                    this.history_period = *index;
                    this.history_query.from_ms = DAYS[*index]
                        .map(|days| chrono::Utc::now().timestamp_millis() - days * 86_400_000);
                    this.history_query.to_ms = None;
                }
            }
            this.history_query.offset = 0;
            this.history_expanded = None;
            choose.update(cx, |state, cx| {
                *state = None;
                cx.notify();
            });
            this.refresh_history(cx);
        }))
        .map(|element| crate::ui_test::probe(id, element))
        .into_any_element()
}

impl Explorer {
    pub(crate) fn apply_history_dates(&mut self, cx: &mut Context<Self>) {
        if self.history_period != CUSTOM {
            return;
        }
        cx.notify();
        if let Some((from, to)) = local_range(
            &self.input("history-from", cx),
            &self.input("history-to", cx),
        ) && (self.history_query.from_ms, self.history_query.to_ms) != (from, to)
        {
            self.history_query.from_ms = from;
            self.history_query.to_ms = to;
            self.history_query.offset = 0;
            self.history_expanded = None;
            self.refresh_history(cx);
        }
    }

    pub fn refresh_history(&mut self, cx: &mut Context<Self>) {
        self.history_loading = true;
        self.history_generation = self.history_generation.wrapping_add(1);
        let generation = self.history_generation;
        let store = self.services.store.clone();
        let query = self.history_query.clone();
        self.job(
            move || {
                store
                    .history_page(&query)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, _| {
                if this.history_generation != generation {
                    return;
                }
                this.history_loading = false;
                match result {
                    Ok(page) => {
                        this.history_records = page.records;
                        this.history_total = page.total;
                        this.history_query.offset = page.offset;
                    }
                    Err(error) => {
                        this.history_records.clear();
                        this.history_total = 0;
                        this.error = Some(error);
                    }
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn clear_history_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let limit = self.history_query.limit;
        self.history_query = HistoryQuery {
            limit,
            ..Default::default()
        };
        self.history_expanded = None;
        self.history_period = 0;
        for field in ["history-search", "history-from", "history-to"] {
            self.form[field].update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.refresh_history(cx);
    }

    pub fn render_history(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let compact = window.viewport_size().width < px(1000.);
        let custom = self.history_period == CUSTOM;
        let active = custom || filter_active(&self.history_query);
        let invalid = custom
            && local_range(
                &self.input("history-from", cx),
                &self.input("history-to", cx),
            )
            .is_none();
        let open = window.use_keyed_state("history-filter-popup", cx, |_, _| None::<Filter>);
        let selected = |values: &[Option<&str>], value: Option<&str>| {
            values
                .iter()
                .position(|candidate| *candidate == value)
                .unwrap_or(0)
        };
        let filters = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div().w(px(if compact { 260. } else { 300. })).child(
                    TextField::new("history-search-field", &self.form["history-search"])
                        .label(self.t("搜索名称或路径", "Search names or paths"))
                        .density(TextFieldDensity::Compact)
                        .outlined()
                        .w_full()
                        .map(|element| crate::ui_test::probe("history-search", element)),
                ),
            )
            .child(query_filter(
                Filter::Source,
                "history-source",
                self.t("来源", "Source"),
                vec![
                    self.t("全部来源", "All sources"),
                    self.t("手动", "Manual"),
                    "AI".into(),
                ],
                selected(SOURCES, self.history_query.source.as_deref()),
                &open,
                cx,
            ))
            .child(query_filter(
                Filter::Date,
                "history-date",
                self.t("时间", "Time"),
                vec![
                    self.t("不限时间", "Any time"),
                    self.t("近 7 天", "Last 7 days"),
                    self.t("近 30 天", "Last 30 days"),
                    self.t("近 90 天", "Last 90 days"),
                    self.t("自定义日期", "Custom dates"),
                ],
                self.history_period,
                &open,
                cx,
            ))
            .child(query_filter(
                Filter::Status,
                "history-status",
                self.t("结果", "Result"),
                STATUSES
                    .iter()
                    .map(|status| {
                        status
                            .map(|status| status_label(status, self.language).to_owned())
                            .unwrap_or_else(|| self.t("全部结果", "All results"))
                    })
                    .collect(),
                selected(STATUSES, self.history_query.status.as_deref()),
                &open,
                cx,
            ))
            .child(query_filter(
                Filter::Category,
                "history-category",
                self.t("操作类型", "Operation"),
                CATEGORIES
                    .iter()
                    .map(|category| {
                        category
                            .map(|category| category_label(category, self.language).to_owned())
                            .unwrap_or_else(|| self.t("全部操作", "All operations"))
                    })
                    .collect(),
                selected(CATEGORIES, self.history_query.category.as_deref()),
                &open,
                cx,
            ));
        let tasks = self
            .services
            .tasks
            .snapshot()
            .into_iter()
            .filter(|task| !task.state.is_terminal())
            .enumerate()
            .map(|(index, task)| {
                let id = task.id.clone();
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .rounded(px(10.))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .child(super::super::expressive::task_ring(
                        ("transfer-ring", index),
                        task.title.clone(),
                        task.progress
                            .bytes_total
                            .filter(|total| *total > 0)
                            .map(|total| task.progress.bytes_completed as f32 / total as f32),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().child(task.title))
                            .child(div().text_size(crate::theme::text_size(12.)).child(
                                if task.state == TaskState::Cancelling {
                                    self.t(
                                        "正在停止，已完成的操作不会自动撤回。",
                                        "Stopping. Completed work is not undone.",
                                    )
                                } else {
                                    self.t("进行中", "In progress")
                                },
                            )),
                    )
                    .child(
                        MaterialButton::new(("cancel-task", index))
                            .variant(ButtonVariant::Tonal)
                            .button_size(ButtonSize::Small)
                            .disabled(task.state == TaskState::Cancelling)
                            .child(self.t("停止", "Stop"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = this.services.cancel_task(&id);
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        let count = self.history_total;
        let limit = self.history_query.limit.max(1);
        let page_count = count.div_ceil(limit).max(1);
        let page = self.history_query.offset / limit + 1;
        div()
            .id("history-page")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_5()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .text_size(crate::theme::text_size(24.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .child(self.t("操作历史", "Operation history")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap_1()
                            .child(
                                MaterialButton::new("history-settings")
                                    .variant(ButtonVariant::Tonal)
                                    .button_size(ButtonSize::Small)
                                    .child(self.t("设置记录", "Settings history"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_settings_history(window, cx)
                                    })),
                            )
                            .child(
                                MaterialButton::new("history-clear-filters")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .disabled(!active)
                                    .child(self.t("清除筛选", "Clear filters"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.clear_history_filters(window, cx)
                                    }))
                                    .map(|element| {
                                        crate::ui_test::probe("history-clear-filters", element)
                                    }),
                            )
                            .child(
                                MaterialButton::new("history-delete-records")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .icon(icon("delete"))
                                    .disabled(
                                        invalid || self.history_loading || self.history_total == 0,
                                    )
                                    .child(self.t("删除记录…", "Delete records…"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.request_history_delete(window, cx)
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe("history-delete-records", button)
                                    }),
                            )
                            .child(
                                MaterialButton::new("history-refresh")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .icon(icon("refresh"))
                                    .disabled(self.history_loading)
                                    .child(self.t("刷新", "Refresh"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.refresh_history(cx)),
                                    )
                                    .map(|element| {
                                        crate::ui_test::probe("history-refresh", element)
                                    }),
                            ),
                    ),
            )
            .child(filters)
            .when(custom, |page| {
                page.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap_2()
                        .children(
                            [
                                ("history-from", self.t("开始日期", "From")),
                                ("history-to", self.t("结束日期", "Through")),
                            ]
                            .into_iter()
                            .map(|(id, label)| {
                                div().w(px(162.)).child(
                                    TextField::new(id, &self.form[id])
                                        .outlined()
                                        .label(label)
                                        .placeholder("YYYY-MM-DD")
                                        .density(TextFieldDensity::Compact)
                                        .w_full()
                                        .map(|e| crate::ui_test::probe(id, e)),
                                )
                            }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(crate::theme::text_size(12.))
                                .text_color(color(if invalid {
                                    ColorRole::ERROR
                                } else {
                                    ColorRole::ON_SURFACE_VARIANT
                                }))
                                .child(if invalid {
                                    self.t(
                                        "请填写有效日期范围，当前结果尚未更新。",
                                        "Enter a valid range. Previous results are still shown.",
                                    )
                                } else {
                                    self.t(
                                        "含起止日，可留空一端。",
                                        "Inclusive local dates. Either end may be blank.",
                                    )
                                }),
                        ),
                )
            })
            .when(!tasks.is_empty(), |body| {
                body.child(
                    div()
                        .id("history-active-tasks")
                        .max_h(px(132.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(tasks),
                )
            })
            .when(self.history_loading, |body| {
                body.child(
                    div()
                        .text_size(crate::theme::text_size(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t("正在查询…", "Searching…")),
                )
            })
            .child(
                div()
                    .id("history-records")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scroll()
                    .when(
                        self.history_records.is_empty() && !self.history_loading,
                        |body| {
                            body.child(crate::ui_test::probe(
                                "history-empty",
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_3()
                                    .py_12()
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(
                                        icon(if active { "search_off" } else { "history" })
                                            .size(px(32.)),
                                    )
                                    .child(if active {
                                        self.t(
                                            "没有符合筛选条件的操作",
                                            "No operations match these filters",
                                        )
                                    } else {
                                        self.t("还没有操作记录", "No operations yet")
                                    })
                                    .when(active, |empty| {
                                        empty.child(
                                            MaterialButton::new("history-empty-clear")
                                                .variant(ButtonVariant::Text)
                                                .button_size(ButtonSize::Small)
                                                .child(self.t("清除筛选", "Clear filters"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.clear_history_filters(window, cx)
                                                }))
                                                .map(|element| {
                                                    crate::ui_test::probe(
                                                        "history-empty-clear",
                                                        element,
                                                    )
                                                }),
                                        )
                                    }),
                            ))
                        },
                    )
                    .children(
                        self.history_records
                            .iter()
                            .enumerate()
                            .map(|(index, record)| self.history_row(index, record, compact, cx)),
                    ),
            )
            .child(crate::ui_test::probe(
                "history-pagination",
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(crate::theme::text_size(12.))
                            .child(if self.language == crate::i18n::Language::Chinese {
                                format!("共 {count} 条")
                            } else {
                                format!("{count} records")
                            })
                            .children([10usize, 20, 50].into_iter().map(|size| {
                                MaterialButton::new(("history-size", size))
                                    .variant(if limit == size {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .button_size(ButtonSize::Small)
                                    .disabled(self.history_loading)
                                    .child(format!("{size}{}", self.t(" / 页", " / page")))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.history_query.limit = size;
                                        this.history_query.offset = 0;
                                        this.refresh_history(cx);
                                    }))
                                    .map(|element| {
                                        crate::ui_test::probe(("history-size", size), element)
                                    })
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                IconButton::new(
                                    "history-prev",
                                    icon("chevron_left"),
                                    self.t("上一页", "Previous page"),
                                )
                                .button_size(ButtonSize::Small)
                                .disabled(self.history_loading || self.history_query.offset == 0)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.history_query.offset = this
                                        .history_query
                                        .offset
                                        .saturating_sub(this.history_query.limit);
                                    this.refresh_history(cx);
                                }))
                                .map(|element| crate::ui_test::probe("history-prev", element)),
                            )
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(12.))
                                    .child(format!("{page} / {page_count}")),
                            )
                            .child(
                                IconButton::new(
                                    "history-next",
                                    icon("chevron_right"),
                                    self.t("下一页", "Next page"),
                                )
                                .button_size(ButtonSize::Small)
                                .disabled(
                                    self.history_loading
                                        || self.history_query.offset + self.history_records.len()
                                            >= count,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.history_query.offset += this.history_query.limit;
                                    this.refresh_history(cx);
                                }))
                                .map(|element| crate::ui_test::probe("history-next", element)),
                            ),
                    ),
            ))
            .into_any_element()
    }

    fn history_row(
        &self,
        index: usize,
        record: &HistorySession,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = category_label(&record.category, self.language);
        let summary = record_summary(record, self.language);
        let status = status_label(&record.status, self.language);
        let mut detail = result_counts(record, self.language);
        if record.can_undo {
            detail.push_str(&self.t(" · 可撤销此记录", " · Can undo this record"));
        }
        let time = timestamp(record.timestamp_ms);
        let source = if record.source == "ai" {
            "AI".to_owned()
        } else {
            self.t("手动", "Manual")
        };
        let expanded = self.history_expanded.as_deref() == Some(&record.id);
        let expand_id = record.id.clone();
        let undo_id = record.id.clone();
        let undo_paths = history_task_paths(record);
        let delete_id = record.id.clone();
        let revision = record.revision;
        let status_role = if matches!(record.status.as_str(), "failed" | "undo_failed") {
            ColorRole::ERROR
        } else {
            ColorRole::ON_SURFACE_VARIANT
        };
        crate::ui_test::probe(("history-row", index), div().flex().flex_col().border_b_1().border_color(color(ColorRole::OUTLINE_VARIANT)).px_2().py_2().gap_2()
            .child(div().flex().items_center().gap_3().min_w_0()
                .child(div().w(px(if compact { 86. } else { 116. })).flex_shrink_0().flex().items_center().gap_2().text_size(crate::theme::text_size(13.)).child(icon(category_icon(&record.category)).size(px(18.)).color(color(ColorRole::ON_SURFACE_VARIANT))).child(label))
                .child(div().flex_1().min_w_0().flex().flex_col().gap_1()
                    .child(crate::ui_test::probe(("history-summary", index), div().id(("history-summary", index)).truncate().text_size(crate::theme::text_size(14.)).font_weight(crate::theme::font_weight(FontWeight::MEDIUM)).role(accesskit::Role::Label).aria_label(summary.clone()).child(summary)))
                    .child(div().truncate().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(if compact { format!("{time} · {source} · {detail}") } else { format!("{source} · {detail}") })))
                .child(div().w(px(if compact { 68. } else { 90. })).flex_shrink_0().text_size(crate::theme::text_size(12.)).text_color(color(status_role)).child(status))
                .when(!compact, |row| row.child(div().w(px(124.)).flex_shrink_0().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(time)))
                .child(div().flex().items_center().gap_1()
                    .child(IconButton::new(("history-detail", index), icon(if expanded { "expand_less" } else { "expand_more" }), self.t("详情", "Details")).button_size(ButtonSize::ExtraSmall).on_click(cx.listener(move |this, _, _, cx| { this.history_expanded = if this.history_expanded.as_deref() == Some(&expand_id) { None } else { Some(expand_id.clone()) }; cx.notify(); })).map(|element| crate::ui_test::probe(("history-detail", index), element)))
                    .child(IconButton::new(("undo", index), icon("undo"), self.t("撤销", "Undo")).button_size(ButtonSize::ExtraSmall).disabled(!record.can_undo).on_click(cx.listener(move |this, _, _, cx| this.undo_history(undo_id.clone(), revision, undo_paths.clone(), cx))).map(|element| crate::ui_test::probe(("undo", index), element)))
                    .child(IconButton::new(("delete-history", index), icon("delete"), self.t("删除记录", "Delete record")).button_size(ButtonSize::ExtraSmall).on_click(cx.listener(move |this, _, _, cx| {
                        let store = this.services.store.clone(); let id = delete_id.clone();
                        this.job(move || store.delete_history(&id).map_err(crate::i18n::UiError::from), |this, result, cx| match result { Ok(()) => this.refresh_history(cx), Err(error) => this.error = Some(error) }, cx);
                    })).map(|element| crate::ui_test::probe(("delete-history", index), element)))))
            .when_some(record.plugin_provenance.as_ref(), |row, provider| row.child(crate::ui_test::probe(("history-provider", index), div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(format!("{} {} · {} · {}", if provider.slot == "rename.propose" { self.t("改名建议：", "Names suggested by:") } else {self.t("压缩提供方：", "Archive provider:")}, provider.plugin_id, provider.version, provider.contribution_id)))))
            .when(expanded, |body| body.child(div().flex().flex_col().gap_2().pl_5().pb_2().children(record.effects.iter().enumerate().map(|(effect_index, effect)| {
                let output = effect.clone();
                div().flex().flex_col().gap_1().text_size(crate::theme::text_size(12.))
                    .child(div().truncate().child(effect_path(effect, true)))
                    .children(effect.warnings.iter().map(|error| div().text_color(color(ColorRole::ERROR)).child(crate::i18n::app_error(error))))
                    .child(div().flex().items_center().gap_2().child(outcome_label(effect.outcome, self.language))
                        .when(super::super::file_tasks::locatable_output(effect), |row| row.child(MaterialButton::new(SharedString::from(format!("history-locate-{index}-{effect_index}"))).variant(ButtonVariant::Text).button_size(ButtonSize::Small).icon(icon("folder_open")).child(self.t("显示目标", "Show destination")).on_click(cx.listener(move |this, _, window, cx| this.reveal_operation_result(aether_core::OperationResult { operation_id: output.operation_id.clone(), state: TaskState::Succeeded, effects: vec![output.clone()], warnings: Vec::new() }, window, cx))))))
                    .when_some(effect.error.as_ref(), |row, error| row.child(div().text_color(color(ColorRole::ERROR)).child(crate::i18n::app_error(error))))
                    .when_some(match &effect.undo { aether_core::UndoEligibility::Unavailable(reason) => Some(reason), _ => None }, |row, reason| row.child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(format!("{}{}", self.t("无法撤销：", "Undo unavailable: "), undo_reason(reason, self.language)))))
                    .into_any_element()
            })))))
            .into_any_element()
    }

    pub(crate) fn undo_latest_file_operation(&mut self, cx: &mut Context<Self>) {
        if self.undo_pending {
            return;
        }
        if crate::views::native::active_tasks(&self.services) || self.dialog_busy {
            self.show_notice(
                self.t(
                    "文件操作正在进行，请完成后再撤销。",
                    "Wait for the current file operation to finish before undoing.",
                ),
                cx,
            );
            return;
        }
        self.undo_pending = true;
        let store = self.services.store.clone();
        self.job(
            move || {
                store
                    .latest_file_operation_for_undo()
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, cx| {
                this.undo_pending = false;
                match result {
                    Ok(Some(record)) if record.can_undo => {
                        let paths = history_task_paths(&record);
                        this.undo_history(record.id, record.revision, paths, cx)
                    }
                    Ok(Some(record)) => {
                        let reason = record
                            .effects
                            .iter()
                            .find_map(|effect| match &effect.undo {
                                aether_core::UndoEligibility::Unavailable(reason) => {
                                    Some(undo_reason(reason, this.language).to_owned())
                                }
                                _ => None,
                            })
                            .unwrap_or_else(|| {
                                this.t("此操作无法撤销", "This operation cannot be undone")
                            });
                        this.error = Some(format!(
                            "{}：{reason}",
                            this.t(
                                "最近的文件操作无法撤销",
                                "The latest file operation cannot be undone"
                            )
                        ));
                    }
                    Ok(None) => this.show_notice(
                        this.t("没有可撤销的文件操作", "No file operation to undo"),
                        cx,
                    ),
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }

    fn undo_history(
        &mut self,
        id: String,
        revision: u64,
        paths: Vec<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let store = self.services.store.clone();
        let task_id = format!("undo:{id}:{revision}");
        let undo_session = id.clone();
        let result_id = task_id.clone();
        match self.services.submit_task_with_paths(
            task_id.clone(),
            self.t("撤销文件操作", "Undo file operation"),
            paths,
            move |context| {
                let session = aether_core::history::undo_session(
                    &store,
                    &id,
                    revision,
                    &NativeAtomicFs,
                    &NativeTrash,
                    context,
                )?;
                Ok(aether_core::OperationResult {
                    operation_id: result_id,
                    state: match session.status.as_str() {
                        "undone" => TaskState::Succeeded,
                        "undo_partial" => TaskState::Partial,
                        _ => TaskState::Failed,
                    },
                    effects: session.effects,
                    warnings: Vec::new(),
                })
            },
        ) {
            Ok(true) => {
                self.submitted_file_tasks.insert(
                    task_id,
                    crate::state::transfer_target::SubmittedFileTask {
                        undo_session: Some(undo_session),
                        clipboard: None,
                        created_target: None,
                    },
                );
                self.show_notice(
                    self.t(
                        "正在撤销，可在任务列表查看进度",
                        "Undo started. View progress in Tasks.",
                    ),
                    cx,
                );
            }
            Ok(false) => self.show_notice(
                self.t(
                    "此记录已在撤销中",
                    "This operation is already being undone.",
                ),
                cx,
            ),
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
        cx.notify();
    }
}

#[cfg(test)]
mod date_tests {
    use super::local_range;
    #[test]
    fn inclusive_local_dates_and_open_limits() {
        let (Some(start), Some(end)) = local_range("2024-02-29", "2024-02-29").unwrap() else {
            panic!()
        };
        assert_eq!(super::timestamp(start), "2024-02-29 00:00");
        assert_eq!(super::timestamp(end), "2024-02-29 23:59");
        assert_eq!(local_range("", "2024-02-29"), Some((None, Some(end))));
        assert_eq!(local_range("2024-03-01", ""), Some((Some(end + 1), None)));
        for (a, b) in [
            ("", ""),
            ("2026-02-29", ""),
            ("2026-10", ""),
            ("2026-12-01", "2026-11-30"),
        ] {
            assert!(local_range(a, b).is_none());
        }
    }
}
