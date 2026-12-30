use super::*;
use std::collections::BTreeSet;

/// 由实际渲染的行构造批量范围，搜索、分类、平台可用性只判断一次。
pub(super) struct PluginRows {
    filter: String,
    pub visible: BTreeSet<PluginKey>,
    pub installed: BTreeSet<PluginKey>,
    count: usize,
}

pub(super) struct PluginRow {
    key: PluginKey,
    probe_id: String,
    selectable: bool,
}

impl PluginRows {
    pub fn new(filter: &str) -> Self {
        Self {
            filter: filter.trim().to_lowercase(),
            visible: BTreeSet::new(),
            installed: BTreeSet::new(),
            count: 0,
        }
    }

    pub fn unfiltered(&self) -> bool {
        self.filter.is_empty()
    }

    pub fn section(&mut self, render: impl FnOnce(&mut Self) -> AnyElement) -> Option<AnyElement> {
        let before = self.count;
        let section = render(self);
        (self.count > before).then_some(section)
    }

    pub fn installed(&mut self, key: PluginKey, fields: &[&str]) -> Option<PluginRow> {
        let row = self.row(key, true, fields)?;
        self.installed.insert(row.key.clone());
        Some(row)
    }

    pub fn single_install(
        &mut self,
        kind: PluginKind,
        id: &str,
        fields: &[&str],
    ) -> Option<PluginRow> {
        self.row(PluginKey::official(kind, id), false, fields)
    }

    pub fn available(
        &mut self,
        kind: PluginKind,
        id: &str,
        occupied: bool,
        fields: &[&str],
    ) -> Option<PluginRow> {
        // 已安装同类同 ID 的更新/替换是单包操作，不能再提供第二个勾选框。
        self.row(PluginKey::official(kind, id), !occupied, fields)
    }

    fn row(&mut self, key: PluginKey, selectable: bool, fields: &[&str]) -> Option<PluginRow> {
        if !self.filter.is_empty()
            && !key.id.to_lowercase().contains(&self.filter)
            && !fields
                .iter()
                .any(|field| field.to_lowercase().contains(&self.filter))
        {
            return None;
        }
        let probe_id = if !selectable {
            format!("update:{:?}:{}", key.kind, key.id)
        } else if self.visible.iter().any(|entry| entry.id == key.id) {
            format!("{:?}:{:?}:{}", key.kind, key.source, key.id)
        } else {
            key.id.clone()
        };
        if selectable && !self.visible.insert(key.clone()) {
            return None;
        }
        self.count += 1;
        Some(PluginRow {
            key,
            probe_id,
            selectable,
        })
    }

    pub fn selected(&self, checked: &BTreeSet<PluginKey>, enabled: bool) -> BTreeSet<PluginKey> {
        let scope = if enabled {
            &self.visible
        } else {
            &self.installed
        };
        checked.intersection(scope).cloned().collect()
    }
}

/// 各类插件共享布局，安装来源与生命周期操作仍由各自的 Registry 决定。
impl Explorer {
    #[allow(clippy::too_many_arguments)] // 同一行的内容与动作插槽，七类插件共用。
    pub(super) fn plugin_row(
        &self,
        row: PluginRow,
        icon_name: &str,
        title: impl IntoElement,
        description: impl Into<SharedString>,
        status: Option<String>,
        actions: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let PluginRow {
            key,
            probe_id: id,
            selectable,
        } = row;
        let probe = format!("plugin-check:{id}");
        div()
            .min_w_0()
            .min_h(px(88.))
            .flex_shrink_0()
            .p_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(12.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .when(selectable, |view| {
                view.child(
                    MaterialCheckbox::new(
                        format!("plugin-check:{:?}:{:?}:{}", key.kind, key.source, key.id),
                        self.t("选择插件", "Select plugin"),
                    )
                    .show_label(false)
                    .state(if self.plugin_editor.checked.contains(&key) {
                        CheckboxState::Checked
                    } else {
                        CheckboxState::Unchecked
                    })
                    .disabled(self.plugin_workbench.busy)
                    .on_change(cx.listener(move |this, checked, _, cx| {
                        if *checked == CheckboxState::Checked {
                            this.plugin_editor.checked.insert(key.clone());
                        } else {
                            this.plugin_editor.checked.remove(&key);
                        }
                        cx.notify();
                    }))
                    .map(|view| crate::ui_test::probe(probe, view)),
                )
            })
            .child(
                div().flex_shrink_0().child(
                    icon(icon_name)
                        .size(px(24.))
                        .color(color(ColorRole::PRIMARY)),
                ),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title)
                            .map(|view| {
                                crate::ui_test::probe(format!("plugin-row-title:{id}"), view)
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(description.into()),
                    )
                    .when_some(status, |view, status| {
                        view.child(
                            div()
                                .text_size(px(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(status),
                        )
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .child(actions)
                    .map(|view| crate::ui_test::probe(format!("plugin-row-actions:{id}"), view)),
            )
            .map(|view| crate::ui_test::probe(format!("plugin-row:{id}"), view))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn all_and_checked_are_limited_to_visible_actionable_rows() {
        let menu = PluginKey::official(PluginKind::Menu, "shared");
        let language = PluginKey::official(PluginKind::Language, "shared");
        let hidden = PluginKey::official(PluginKind::Code, "other");
        let local = PluginKey::declarative(PluginKind::Menu, false, "shared");
        let mut rows = PluginRows::new(" Shared ");
        let installed = rows.installed(menu.clone(), &[]).unwrap();
        let available = rows
            .available(PluginKind::Language, "shared", false, &[])
            .unwrap();
        assert_ne!(installed.probe_id, available.probe_id);
        let update = rows
            .available(PluginKind::Menu, "shared", true, &[])
            .unwrap();
        assert!(!update.selectable);
        assert!(rows.installed(hidden.clone(), &["checksum"]).is_none());
        assert_eq!(rows.visible, [menu.clone(), language.clone()].into());
        let checked = [language.clone(), hidden, local].into();
        assert_eq!(rows.selected(&checked, true), [language].into());
        assert!(rows.selected(&checked, false).is_empty());
        assert_eq!(rows.selected(&rows.visible, false), [menu].into());
    }

    #[::core::prelude::v1::test]
    fn an_occupied_catalog_row_has_no_bulk_action_even_when_search_matches() {
        let mut rows = PluginRows::new("布局");
        let row = rows
            .available(PluginKind::Sidebar, "layout", true, &["侧栏布局"])
            .unwrap();
        assert!(!row.selectable);
        assert!(rows.visible.is_empty());
    }
}
