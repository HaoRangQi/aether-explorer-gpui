//! 最近记录优先返回现场；管理面板仍可在新标签打开快照副本。
use super::*;
use crate::{app::Dialog, state::Tab, views::icon};
use aether_core::settings::worksets::{self, Workset};
use gpui_kit_material::prelude::*;

fn workset_index(tabs: &[Tab], current: usize, name: &str) -> Option<usize> {
    let matches = |tab: &Tab| tab.layout.workset_name.as_deref() == Some(name);
    if tabs.get(current).is_some_and(matches) {
        Some(current)
    } else {
        tabs.iter().rposition(matches)
    }
}

#[derive(Default)]
pub(super) struct Editor {
    width: Option<u16>,
    removing: Option<Workset>,
}

impl Explorer {
    pub(in crate::views) fn open_workset_index(&self, name: &str) -> Option<usize> {
        workset_index(&self.tabs, self.active_tab, name)
    }

    fn open_workset_copy(&mut self, row: &Workset, window: &mut Window, cx: &mut Context<Self>) {
        self.tabs.push(Tab::from_workset(row, self.shell()));
        self.activate_tab(self.tabs.len() - 1, window, cx);
    }

    pub(in crate::views) fn switch_workset(
        &mut self,
        row: &Workset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || self.page != Page::Files {
            return;
        }
        self.path_editing = false;
        match self.open_workset_index(&row.name) {
            Some(i) if i == self.active_tab => self.focus.focus(window, cx),
            Some(i) => self.activate_tab(i, window, cx),
            None => self.open_workset_copy(row, window, cx),
        }
    }

    pub(in crate::views) fn edit_workset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let layout = &self.tab().layout;
        self.tab_ui.workset = Editor {
            width: (layout.saved_layout() == worksets::PaneLayout::LeftMain)
                .then(|| layout.dividers().0[0]),
            removing: None,
        };
        let name = self.tab().workset_title();
        self.form["name"].update(cx, |input, cx| input.set_value(name, window, cx));
        self.dialog_error = None;
        self.dialog = Some(Dialog::Workset);
        cx.notify();
    }

    pub(crate) fn render_worksets(&self, cx: &mut Context<Self>) -> AnyElement {
        let saved = worksets::saved(&self.settings);
        let muted = color(ColorRole::ON_SURFACE_VARIANT);
        let ratios = [50u8, 60, 70].into_iter().map(|percent| {
            let id = format!("workset-width-{percent}");
            crate::ui_test::probe(
                id.clone(),
                MaterialButton::new(id)
                    .variant(
                        if self.tab_ui.workset.width == Some(u16::from(percent) * 100) {
                            ButtonVariant::Filled
                        } else {
                            ButtonVariant::Outlined
                        },
                    )
                    .button_size(ButtonSize::Small)
                    .child(format!("{percent}%"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab_ui.workset.width = Some(u16::from(percent) * 100);
                        cx.notify();
                    })),
            )
        });
        let hint = self.t(
            "保存布局、比例和各栏的本地标签与视图。改名另存一份，不保存搜索或勾选。",
            "Save layout, proportions, local tabs and views. Rename to save a copy. Searches and selections stay private.",
        );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(crate::ui_test::probe(
                "workset-name",
                TextField::new("workset-name", &self.form["name"])
                    .label(self.t("工作集名称", "Workset name"))
                    .outlined()
                    .w_full(),
            ))
            .when(self.tab_ui.workset.width.is_some(), |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(self.t("主栏宽度", "Main width"))
                        .children(ratios),
                )
            })
            .child(div().text_size(px(13.)).text_color(muted).child(hint))
            .when(!saved.is_empty(), |d| {
                d.child(
                    div()
                        .id("saved-worksets")
                        .max_h(px(148.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .children(
                            saved
                                .into_iter()
                                .enumerate()
                                .map(|(i, row)| self.workset_row(i, row, cx)),
                        ),
                )
            })
            .into_any_element()
    }

    fn workset_row(&self, i: usize, row: Workset, cx: &Context<Self>) -> AnyElement {
        let confirming = self.tab_ui.workset.removing.as_ref() == Some(&row);
        let open = row.clone();
        let open_id = ("workset-open", i);
        let remove_id = ("workset-remove", i);
        let remove_label = if confirming {
            self.t("确认移除", "Confirm")
        } else {
            self.t("移除", "Remove")
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(44.))
            .flex_shrink_0()
            .child(div().flex_1().min_w_0().truncate().child(row.name.clone()))
            .child(
                div()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .text_size(px(12.))
                    .child(format!(
                        "{} · {}",
                        super::super::dual_pane::layout_label(row.layout),
                        row.panes.iter().map(|p| p.tabs.len()).sum::<usize>()
                    )),
            )
            .child(crate::ui_test::probe(
                open_id,
                IconButton::new(
                    open_id,
                    icon("open_in_new"),
                    self.t("在新标签中打开", "Open in new tab"),
                )
                .button_size(ButtonSize::Small)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.close_dialog(window, cx);
                    this.open_workset_copy(&open, window, cx);
                })),
            ))
            .child(crate::ui_test::probe(
                remove_id,
                MaterialButton::new(remove_id)
                    .button_size(ButtonSize::Small)
                    .variant(ButtonVariant::Text)
                    .child(remove_label)
                    .on_click(cx.listener(move |this, _, _, cx| this.remove_workset(&row, cx))),
            ))
            .into_any_element()
    }

    fn remove_workset(&mut self, row: &Workset, cx: &mut Context<Self>) {
        if self.tab_ui.workset.removing.as_ref() != Some(row) {
            self.tab_ui.workset.removing = Some(row.clone());
            cx.notify();
            return;
        }
        self.tab_ui.workset.removing = None;
        let mut saved = worksets::saved(&self.settings);
        saved.retain(|other| other != row);
        self.set_setting("savedWorksets", serde_json::json!(saved), cx);
        if worksets::saved(&self.settings) == saved {
            for tab in &mut self.tabs {
                if tab.layout.workset_name.as_ref() == Some(&row.name) {
                    tab.layout.workset_name = None;
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn save_workset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.input("name", cx).trim().to_owned();
        let mut saved = worksets::saved(&self.settings);
        let exists = saved.iter().any(|s| s.name == name);
        let error = if !Workset::valid_name(&name) {
            self.t(
                "请输入 1–60 个字符，不含控制字符。",
                "Use 1–60 characters without control characters.",
            )
        } else if exists && self.tab().layout.workset_name.as_ref() != Some(&name) {
            self.t(
                "名称已存在，请换个名称或打开已有工作集。",
                "Choose a different name or open the saved workset.",
            )
        } else if !exists && saved.len() >= worksets::LIMIT {
            self.t(
                "已保存 16 个工作集，请先移除一个。",
                "Remove a workset first (16 maximum).",
            )
        } else if let Some(mut row) = self.tab().snapshot(name.clone()) {
            if let Some(width) = self.tab_ui.workset.width {
                row.dividers.0[0] = width;
            }
            let dividers = row.dividers;
            saved.retain(|s| s.name != name);
            saved.insert(0, row);
            self.set_setting("savedWorksets", serde_json::json!(saved), cx);
            if worksets::saved(&self.settings) == saved {
                self.tab_mut().layout.workset_name = Some(name);
                self.tab_mut().layout.set_dividers(dividers);
                self.close_dialog(window, cx);
                return;
            }
            self.t(
                "未能保存，请检查设置后重试。",
                "Check your settings and try again.",
            )
        } else {
            self.t(
                "请在所有栏内标签中打开本地文件夹后再保存。",
                "Open local folders in all pane tabs before saving.",
            )
        };
        self.dialog_error = Some(error);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab, workset_index};
    use aether_core::Location;

    #[test]
    fn recent_prefers_current_then_last_named_tab_and_never_a_matching_folder() {
        let mut tabs: Vec<_> = (0..4)
            .map(|_| Tab::new(Location::Local("/Work".into())))
            .collect();
        assert_eq!(workset_index(&tabs, 0, "Work"), None);
        for i in [0, 2] {
            tabs[i].layout.workset_name = Some("Work".into());
        }
        assert_eq!(workset_index(&tabs, 0, "Work"), Some(0));
        assert_eq!(workset_index(&tabs, 1, "Work"), Some(2));
        assert_eq!(workset_index(&tabs, 1, "work"), None);
    }
}
