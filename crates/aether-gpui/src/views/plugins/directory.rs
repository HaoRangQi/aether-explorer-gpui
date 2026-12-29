//! 从一次已完成的插件结果进入原生文件区。浏览和回看都只用该次快照。
use super::*;
use crate::state::{ScrollAnchor, Tab, projection::format_size};
use aether_core::{DirectoryIssue, DirectoryResult, EntryKey, Location, SnapshotItem};

impl Explorer {
    pub(crate) fn reveal_plugin_result(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = &self.plugin_workbench;
        if self.page != crate::state::Page::Files || self.dialog.is_some() || !state.showing_table()
        {
            return;
        }
        if let Some(root) = state.directory_root()
            && let Some(row) = state
                .selected_row
                .or_else(|| state.visible.first().copied())
            && let Some(item) = root.for_row(row)
        {
            self.browse_snapshot(root.clone(), Some(item), window, cx);
        }
    }

    pub(super) fn directory_actions(
        &self,
        task: &str,
        source: &DirectoryResult,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let root = match source {
            Err(issue) => {
                let message = match issue {
                    DirectoryIssue::InvalidRow(n) | DirectoryIssue::Ambiguous(n) => self
                        .t(
                            "第 {n} 行无法定位，已保留完整表格",
                            "Cannot map row {n}. Full table retained.",
                        )
                        .replace("{n}", &n.to_string()),
                    DirectoryIssue::Schema => self.t(
                        "目录列不匹配，已保留表格",
                        "Columns do not match. Table retained.",
                    ),
                    DirectoryIssue::Limit => self.t(
                        "目录超出上限，已保留表格",
                        "Directory limit exceeded. Table retained.",
                    ),
                };
                return div()
                    .min_w_0()
                    .truncate()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(message)
                    .map(|v| crate::ui_test::probe("source-fallback", v))
                    .into_any_element();
            }
            Ok(item) => item,
        };
        let selected = self
            .plugin_workbench
            .selected_row
            .and_then(|row| root.for_row(row));
        let button = |reveal: bool, cx: &mut Context<Self>| {
            let task = task.to_owned();
            let root = root.clone();
            let item = if reveal { selected.clone() } else { None };
            let id = if reveal {
                "source-reveal"
            } else {
                "source-browse"
            };
            let label = if reveal {
                self.t("在目录中显示", "Show in folder")
            } else {
                self.t("浏览目录", "Browse folders")
            };
            MaterialButton::new(format!(
                "{id}:{task}:{:?}",
                item.as_ref().and_then(SnapshotItem::row)
            ))
            .disabled(reveal && item.is_none())
            .variant(if reveal {
                ButtonVariant::Tonal
            } else {
                ButtonVariant::Filled
            })
            .icon(icon(if reveal { "folder_open" } else { "folder" }))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| {
                if this.plugin_workbench.task.as_ref() == Some(&task)
                    && this.plugin_workbench.showing_table()
                    && (!reveal
                        || this.plugin_workbench.selected_row
                            == item.as_ref().and_then(SnapshotItem::row))
                {
                    this.browse_snapshot(root.clone(), item.clone(), window, cx);
                }
            }))
            .map(|v| crate::ui_test::probe(id, v))
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(button(true, cx))
            .child(button(false, cx))
            .into_any_element()
    }

    fn browse_snapshot(
        &mut self,
        root: SnapshotItem,
        reveal: Option<SnapshotItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let reuse =
            matches!(&self.tab().pane().location, Location::Snapshot(item) if item.root() == root);
        let location = Location::Snapshot(
            reveal
                .as_ref()
                .and_then(SnapshotItem::parent)
                .unwrap_or(root),
        );
        let select = |tab: &mut Tab| {
            if let Some(item) = reveal {
                let pane = tab.pane_mut();
                pane.reveal_hidden = item.name().starts_with('.');
                let key = EntryKey(Location::Snapshot(item));
                pane.selection.click(key.clone(), &[], false, false);
                pane.pending_anchor = Some(ScrollAnchor { key, offset: 0. });
            }
        };
        if reuse {
            self.dismiss_plugin_results();
            self.search_input
                .update(cx, |s, cx| s.set_value("", window, cx));
            let tab = self.tab_mut();
            tab.browser_mut().query.clear();
            tab.navigate(location.clone(), true);
            select(tab);
            self.display_location(&location, None, window, cx);
        } else {
            let mut tab = Tab::new(location);
            select(&mut tab);
            self.insert_tab(tab, window, cx);
        }
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(in crate::views) fn snapshot_bar(
        &self,
        browser: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let index = self.tab().pane_for_browser(browser);
        let pane = &self.tab().panes[index];
        let Location::Snapshot(folder) = &pane.location else {
            return None;
        };
        let root = folder.root();
        let task = self
            .plugin_workbench
            .directory_tasks
            .get(&Location::Snapshot(root.clone()).stable_key())
            .cloned();
        let selected = pane.selection_info();
        let item = match selected.indices.as_slice() {
            [i] => match &pane.entries[*i].key.0 {
                Location::Snapshot(entry) => Some(entry),
                _ => None,
            },
            _ => None,
        };
        let current = item.unwrap_or(folder);
        let summary = match current.packed_size() {
            Some(bytes) => format!(
                "{}  ·  {} {}",
                format_size(Some(current.size())),
                self.t("压缩后", "Packed"),
                format_size(Some(bytes))
            ),
            None => format_size(Some(current.size())),
        };
        let row = item.and_then(SnapshotItem::row);
        let parent = folder.parent();
        let folder = folder.clone();
        Some(
            div()
                .flex()
                .flex_shrink_0()
                .h(px(38.))
                .w_full()
                .min_w_0()
                .items_center()
                .gap_2()
                .px_2()
                .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                .border_b_1()
                .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.5))
                .child(
                    IconButton::new(
                        ("source-up", browser),
                        icon("arrow_upward"),
                        self.t("上一级目录", "Parent folder"),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(parent.is_none())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(parent) = &parent
                            && this
                                .tab()
                                .panes
                                .get(index)
                                .is_some_and(|p| p.location == Location::Snapshot(folder.clone()))
                        {
                            this.activate_file_pane(index, window, cx);
                            this.navigate(Location::Snapshot(parent.clone()), window, cx);
                        }
                    }))
                    .map(|v| crate::ui_test::probe(format!("source-up-{browser}"), v)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .flex_shrink_0()
                        .text_size(crate::theme::text_size(12.))
                        .text_color(color(ColorRole::PRIMARY))
                        .font_weight(FontWeight::MEDIUM)
                        .child(icon("lock").size(px(14.)))
                        .child(self.t("只读快照", "Read-only snapshot")),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(crate::theme::text_size(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(format!("{}  ·  {summary}", current.name())),
                )
                .when_some(task, |d, task| {
                    d.child(
                        MaterialButton::new(("source-table", browser))
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::ExtraSmall)
                            .icon(icon("table_chart"))
                            .child(self.t("查看原表", "Source table"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this
                                    .services
                                    .tasks
                                    .task(&task)
                                    .is_none_or(|t| t.directory != Some(Ok(root.clone())))
                                {
                                    return;
                                }
                                this.activate_file_pane(index, window, cx);
                                this.show_plugin_task(task.clone(), window, cx);
                                if let Some(row) = row {
                                    this.plugin_workbench.selected_row = Some(row);
                                    if let Some(index) =
                                        this.plugin_workbench.visible.iter().position(|&i| i == row)
                                    {
                                        this.plugin_workbench
                                            .scroll
                                            .scroll_to_item(index, ScrollStrategy::Nearest);
                                    } else {
                                        // 用户在目录中换了选项；只在筛选遮住目标时清空查询。
                                        this.clear_plugin_filter(window, cx);
                                    }
                                }
                            }))
                            .map(|v| crate::ui_test::probe(format!("source-table-{browser}"), v)),
                    )
                })
                .map(|v| crate::ui_test::probe(format!("source-bar-{browser}"), v))
                .into_any_element(),
        )
    }
}
