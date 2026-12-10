use super::*;
use aether_core::settings::toolbar::{ToolbarItem, ToolbarLayout};

impl Explorer {
    pub(in crate::views) fn toolbar_presentation(
        item: ToolbarItem,
    ) -> (&'static str, &'static str, &'static str) {
        match item {
            ToolbarItem::QuickJump => ("search", "快速前往", "Quick jump"),
            ToolbarItem::AiAssistant => ("auto_awesome", "AI 助手", "AI assistant"),
            ToolbarItem::FileTrays => ("inventory_2", "暂存区", "File trays"),
            ToolbarItem::Share => ("ios_share", "共享所选文件", "Share selected files"),
            ToolbarItem::Tasks => ("format_list_bulleted", "任务列表", "Tasks"),
            ToolbarItem::Plugins => ("extension", "插件工作台", "Plugin workbench"),
            ToolbarItem::Terminal => ("terminal", "在终端中打开", "Open in Terminal"),
            ToolbarItem::Tags => ("label", "设置标签", "Tag files"),
            ToolbarItem::Sort => ("layers", "排序和分组", "Sort and group"),
            ToolbarItem::Preview => ("right_panel_open", "预览", "Preview"),
            ToolbarItem::HiddenFiles => ("visibility", "显示隐藏文件", "Show hidden files"),
            ToolbarItem::NewTab => ("add_to_queue", "新建标签／窗口", "New tab / window"),
            ToolbarItem::Refresh => ("refresh", "刷新", "Refresh"),
            ToolbarItem::More => ("more_horiz", "更多文件操作", "More file operations"),
        }
    }

    pub(super) fn render_toolbar_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let layout = ToolbarLayout::from_settings(&self.settings);
        let items = layout.ordered();
        let count = items.len();
        let rows = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let id = item.id();
                let (symbol, zh, en) = Self::toolbar_presentation(item);
                let label = self.t(zh, en);
                let shown = layout.visible().contains(&item);
                div()
                    .id(format!("toolbar-setting-{id}"))
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
                    .drag_over::<ToolbarItem>(|style, _, _, _| {
                        style.bg(color(ColorRole::SECONDARY_CONTAINER))
                    })
                    .on_drop(cx.listener(move |this, source: &ToolbarItem, _, cx| {
                        let mut layout = ToolbarLayout::from_settings(&this.settings);
                        let mut order = layout.ordered();
                        if super::reorder::move_to(&mut order, source, &item) {
                            layout.order = order;
                            this.set_setting("toolbarLayout", serde_json::json!(layout), cx);
                        }
                    }))
                    .child(super::reorder::drag_handle(
                        format!("toolbar-drag-{id}"),
                        label.clone(),
                        item,
                    ))
                    .child(
                        icon(symbol)
                            .size(px(22.))
                            .color(color(ColorRole::ON_SURFACE_VARIANT)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::text_size(14.))
                            .child(label.clone()),
                    )
                    .children(
                        [(-1, "up", "arrow_upward"), (1, "down", "arrow_downward")]
                            .into_iter()
                            .map(|(direction, action, symbol)| {
                                let key = format!("toolbar-{action}-{id}");
                                let tooltip = if direction < 0 {
                                    self.t("{name}：向前移动", "Move {name} earlier")
                                        .replace("{name}", &label)
                                } else {
                                    self.t("{name}：向后移动", "Move {name} later")
                                        .replace("{name}", &label)
                                };
                                IconButton::new(key.clone(), icon(symbol), tooltip)
                                    .button_size(ButtonSize::ExtraSmall)
                                    .disabled(if direction < 0 {
                                        index == 0
                                    } else {
                                        index + 1 == count
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.move_toolbar_item(item, direction, cx)
                                    }))
                                    .map(|button| crate::ui_test::probe(key, button))
                            }),
                    )
                    .when(item == ToolbarItem::More, |row| {
                        row.child(
                            div()
                                .text_size(theme::text_size(13.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(self.t("始终显示", "Always shown"))
                                .map(|label| {
                                    crate::ui_test::probe("toolbar-more-always-shown", label)
                                }),
                        )
                    })
                    .when(item != ToolbarItem::More, |row| {
                        row.child(
                            MaterialSwitch::new(format!("toolbar-visible-{}", id), label)
                                .checked(shown)
                                .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                    let mut layout = ToolbarLayout::from_settings(&this.settings);
                                    layout.hidden.retain(|candidate| *candidate != item);
                                    if !*on {
                                        layout.hidden.push(item);
                                    }
                                    this.set_setting(
                                        "toolbarLayout",
                                        serde_json::json!(layout),
                                        cx,
                                    );
                                }))
                                .map(|switch| {
                                    crate::ui_test::probe(format!("toolbar-visible-{id}"), switch)
                                }),
                        )
                    })
                    .map(|row| crate::ui_test::probe(format!("toolbar-setting-{id}"), row))
            })
            .collect::<Vec<_>>();
        self.settings_group("tune", "工具栏", "Toolbar")
            .child(div().text_size(theme::text_size(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("拖动左侧手柄调整顺序，也可用上下箭头。关闭开关后，工具收纳到“更多文件操作”中；功能和快捷键仍可用。修改自动保存。", "Drag the leading handle to reorder, or use the arrows. Switching an entry off moves it into More file operations; the feature and shortcut remain available. Changes save automatically.")))
            .child(Self::settings_connected_rows().children(rows))
            .child(MaterialButton::new("toolbar-layout-reset").variant(ButtonVariant::Text)
                .button_size(ButtonSize::Small).icon(icon("restart_alt"))
                .child(self.t("恢复默认工具栏", "Reset toolbar"))
                .on_click(cx.listener(|this, _, _, cx| this.set_setting("toolbarLayout", serde_json::json!(ToolbarLayout::default()), cx)))
                .map(|button| crate::ui_test::probe("toolbar-layout-reset", button)))
            .map(|section| crate::ui_test::probe("settings-toolbar-layout", section))
            .into_any_element()
    }

    fn move_toolbar_item(&mut self, item: ToolbarItem, direction: isize, cx: &mut Context<Self>) {
        let mut layout = ToolbarLayout::from_settings(&self.settings);
        let mut order = layout.ordered();
        let Some(index) = order.iter().position(|candidate| *candidate == item) else {
            return;
        };
        let Some(next) = index
            .checked_add_signed(direction)
            .filter(|next| *next < order.len())
        else {
            return;
        };
        order.swap(index, next);
        layout.order = order;
        self.set_setting("toolbarLayout", serde_json::json!(layout), cx);
    }
}
