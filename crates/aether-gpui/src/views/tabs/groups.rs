//! 分组只整理现有标签；编辑与转移复用原窗口和对话框入口。
use super::*;
use crate::{app::Dialog, views::icon};
use aether_platform::menu::MenuEntry;
use gpui_kit_material::prelude::*;

pub(super) struct GroupEditor {
    tab_id: u64,
    group: Option<GroupRef>,
    color: GroupColor,
}

impl Explorer {
    pub(crate) fn toggle_vertical_tabs(&mut self, cx: &mut Context<Self>) {
        self.set_setting(
            "verticalTabs",
            (!self.settings.bool("verticalTabs")).into(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn cycle_tab(
        &mut self,
        direction: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || self.path_editing || self.tabs.is_empty() {
            return;
        }
        let index =
            (self.active_tab as isize + direction).rem_euclid(self.tabs.len() as isize) as usize;
        self.activate_tab(index, window, cx);
    }

    pub(crate) fn edit_tab_group(
        &mut self,
        tab_id: u64,
        group: Option<GroupRef>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_transfer_tabs() || !self.tabs.iter().any(|tab| tab.id == tab_id) {
            return;
        }
        let name = group
            .as_ref()
            .map(|group| group.borrow().name.clone())
            .unwrap_or_else(|| self.t("新分组", "New group"));
        let color = group
            .as_ref()
            .map_or(GroupColor::Blue, |group| group.borrow().color);
        self.tab_ui.editor = Some(GroupEditor {
            tab_id,
            group,
            color,
        });
        self.form["name"].update(cx, |input, cx| input.set_value(name, window, cx));
        self.dialog_error = None;
        self.dialog = Some(Dialog::TabGroup);
        cx.notify();
    }

    pub(crate) fn cancel_tab_group_edit(&mut self) {
        self.tab_ui.editor = None;
    }

    pub(crate) fn render_tab_group_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let selected_color = self
            .tab_ui
            .editor
            .as_ref()
            .map_or(GroupColor::Blue, |edit| edit.color);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(crate::ui_test::probe(
                "tab-group-name",
                TextField::new("tab-group-name", &self.form["name"])
                    .label(self.t("分组名称", "Group name"))
                    .outlined()
                    .w_full(),
            ))
            .child(
                div().flex().items_center().gap_2().children(
                    GroupColor::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(index, value)| {
                            let (zh, en) = value.labels();
                            crate::ui_test::probe(
                                format!("tab-group-color-{index}"),
                                IconButton::new(
                                    format!("tab-group-color-{index}"),
                                    icon(if value == selected_color {
                                        "check_circle"
                                    } else {
                                        "circle"
                                    })
                                    .color(rgb(value.value())),
                                    self.t(zh, en),
                                )
                                .selected(value == selected_color)
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(edit) = &mut this.tab_ui.editor {
                                            edit.color = value;
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                        }),
                ),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "分组只整理打开的标签，不移动或删除文件。",
                        "Groups organize open tabs without moving or deleting files.",
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn save_tab_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.input("name", cx);
        if !tab_groups::TabGroup::valid_name(&name) {
            self.dialog_error = Some(self.t(
                "分组名称须为 1–80 个字符，不能包含控制字符。",
                "Group names must contain 1–80 characters without control characters.",
            ));
            cx.notify();
            return;
        }
        let Some(edit) = self.tab_ui.editor.as_ref() else {
            return;
        };
        if !self.tabs.iter().any(|tab| tab.id == edit.tab_id) {
            self.dialog_error = Some(self.t(
                "此标签已不在当前窗口。",
                "This tab is no longer in this window.",
            ));
            cx.notify();
            return;
        }
        let tab_id = edit.tab_id;
        let group = if let Some(group) = edit.group.clone() {
            {
                let mut value = group.borrow_mut();
                value.name = name.trim().into();
                value.color = edit.color;
            }
            group
        } else {
            tab_groups::TabGroup::new(&name, edit.color).expect("validated group name")
        };
        tab_groups::assign(
            &mut self.tabs,
            &mut self.active_tab,
            &[tab_id],
            Some(group.clone()),
        );
        self.tab_ui.collapsed_groups.remove(&group.borrow().id);
        self.cancel_tab_group_edit();
        self.close_dialog(window, cx);
        self.notify_group_windows(cx);
    }

    pub(crate) fn assign_tab_group(
        &mut self,
        tab_id: u64,
        group: Option<GroupRef>,
        cx: &mut Context<Self>,
    ) {
        if !self.can_transfer_tabs() {
            return;
        }
        if tab_groups::assign(
            &mut self.tabs,
            &mut self.active_tab,
            &[tab_id],
            group.clone(),
        ) {
            if let Some(group) = group {
                self.tab_ui.collapsed_groups.remove(&group.borrow().id);
            }
            self.scroll_active_tab();
            cx.notify();
        }
    }

    fn notify_group_windows(&self, cx: &mut Context<Self>) {
        cx.defer(|cx| {
            for (_, entity) in cx.global::<Windows>().0.clone() {
                let _ = entity.update(cx, |_, cx| cx.notify());
            }
        });
    }

    pub(crate) fn tab_group_menu(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_transfer_tabs() {
            return;
        }
        let Some(group) = tab_groups::groups(&self.tabs)
            .into_iter()
            .find(|group| group.borrow().id == id)
        else {
            return;
        };
        let Some(tab_id) = self
            .tabs
            .iter()
            .find(|tab| tab_groups::group_id(tab) == Some(id))
            .map(|tab| tab.id)
        else {
            return;
        };
        let entries = [
            (1, "编辑分组", "Edit group"),
            (2, "在组内新建标签", "New tab in group"),
            (3, "解散分组（保留标签）", "Ungroup and keep tabs"),
            (4, "将分组移到新窗口", "Move group to new window"),
        ]
        .map(|(id, zh, en)| MenuEntry {
            id,
            title: self.t(zh, en),
            enabled: true,
            icon_path: None,
            color_swatch: None,
            children: vec![],
        });
        let Some(view) = ns_view(window) else {
            return;
        };
        let selection = unsafe { aether_platform::menu::popup_for_view(view, &entries) };
        self.native_dialog_in(
            selection,
            window,
            cx,
            move |this, result, window, cx| match result {
                Ok(Some(1)) => this.edit_tab_group(tab_id, Some(group), window, cx),
                Ok(Some(2)) => this.new_tab_in_group(group, window, cx),
                Ok(Some(3)) => {
                    tab_groups::dissolve(&mut this.tabs, id);
                    this.tab_ui.collapsed_groups.remove(&id);
                    cx.notify();
                }
                Ok(Some(4)) => this.move_group_to_new_window(id, window, cx),
                Err(error) => {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
                _ => {}
            },
        );
    }

    pub(crate) fn new_tab_in_group(
        &mut self,
        group: GroupRef,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_transfer_tabs() {
            return;
        }
        self.new_default_tab(window, cx);
        self.tab_mut().group = Some(group);
        tab_groups::normalize(&mut self.tabs, &mut self.active_tab);
        self.scroll_active_tab();
        cx.notify();
    }

    pub(crate) fn move_group_to_new_window(
        &mut self,
        id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ids: Vec<_> = self
            .tabs
            .iter()
            .filter(|tab| tab_groups::group_id(tab) == Some(id))
            .map(|tab| tab.id)
            .collect();
        if ids.is_empty() || !self.can_transfer_tabs() {
            return;
        }
        if let Some(g) = geometry(window) {
            let source = cx.entity().downgrade();
            let handle = window.window_handle();
            cx.defer(move |cx| {
                transfer::detach(
                    &source,
                    handle,
                    &ids,
                    ScreenPoint {
                        x: g.frame.x + 40.,
                        y: g.frame.y + 40.,
                    },
                    g.frame,
                    cx,
                );
            });
        }
    }
}
