use super::*;
use aether_core::settings::toolbar::ToolbarItem;

impl Explorer {
    pub(in crate::views) fn toolbar_action_button(
        &self,
        id: &'static str,
        symbol: &'static str,
        zh: &'static str,
        en: &'static str,
        overflow: bool,
        selected: Option<bool>,
    ) -> MaterialButton {
        let label = self.t(zh, en);
        if overflow {
            MaterialButton::new(format!("toolbar-overflow-{id}"))
                .variant(if selected == Some(true) {
                    ButtonVariant::Tonal
                } else {
                    ButtonVariant::Text
                })
                .toggle(selected.is_some())
                .selected(selected == Some(true))
                .button_size(ButtonSize::ExtraSmall)
                .w_full()
                .h(theme::text_size(40.))
                .justify_start()
                .icon(icon(symbol))
                .child(div().min_w_0().truncate().child(label))
        } else {
            IconButton::new(id, icon(symbol), label)
                .button_size(ButtonSize::ExtraSmall)
                .min_w_0()
                .w(Self::toolbar_icon_width())
                .variant(if selected == Some(true) {
                    IconButtonVariant::Tonal
                } else {
                    IconButtonVariant::Standard
                })
                .toggle(selected.is_some())
                .selected(selected == Some(true))
                .into()
        }
    }

    pub(in crate::views) fn render_toolbar_action(
        &self,
        item: ToolbarItem,
        overflow: bool,
        palette: Option<&ToolbarPalette>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // 菜单退出动画仍会绘制自定义行，此时不再提供可激活的工具。
        if overflow && !self.more_menu {
            return div().into_any_element();
        }
        let toggle = |button: MaterialButton, active: bool, id: &'static str| {
            let style = palette.filter(|_| active);
            let button = button.when(style.is_some(), |button| {
                button.variant(ButtonVariant::Text)
            });
            crate::ui_test::probe(id, button)
                .when_some(style, |button, p| material::button(button, &p.selected))
        };
        let element = match item {
            ToolbarItem::QuickJump => self
                .toolbar_action_button(
                    "quick-jump",
                    "search",
                    "快速前往…",
                    "Quick jump…",
                    overflow,
                    None,
                )
                .on_click(cx.listener(|this, _, window, cx| this.show_quick_jump(window, cx)))
                .map(|element| crate::ui_test::probe("quick-jump", element)),
            ToolbarItem::AiAssistant => self
                .toolbar_action_button(
                    "toolbar-ai-assistant",
                    "auto_awesome",
                    "智能操作",
                    "Smart Actions",
                    overflow,
                    None,
                )
                .disabled(!self.file_action_enabled(FileAction::AI))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::AI, window, cx)
                }))
                .map(|element| crate::ui_test::probe("toolbar-ai-assistant", element)),
            ToolbarItem::FileTrays => self
                .toolbar_action_button(
                    "file-trays",
                    "inventory_2",
                    "暂存区",
                    "File trays",
                    overflow,
                    None,
                )
                .disabled(self.dialog.is_some())
                .on_click(cx.listener(|this, _, window, cx| {
                    this.more_menu = false;
                    let collect = this.tab().pane().selection_info().can_collect();
                    this.open_file_trays(collect, window, cx);
                }))
                .map(|element| crate::ui_test::probe("file-trays", element)),
            ToolbarItem::Share => self
                .toolbar_action_button(
                    "share-files",
                    "ios_share",
                    "共享所选文件",
                    "Share selected files",
                    overflow,
                    None,
                )
                .disabled(!self.file_action_enabled(FileAction::Share))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Share, window, cx)
                }))
                .map(|element| crate::ui_test::probe("share-files", element)),
            ToolbarItem::Tasks => self.render_task_trigger(overflow, cx),
            ToolbarItem::Plugins => self.render_plugin_command_trigger(overflow, cx),
            ToolbarItem::Terminal if !overflow => return self.terminal_trigger(cx),
            ToolbarItem::Terminal => self
                .toolbar_action_button(
                    "open-terminal",
                    "terminal",
                    "在终端中打开",
                    "Open in Terminal",
                    overflow,
                    None,
                )
                .disabled(
                    self.local_directory().is_none()
                        && self.tab().pane().selection_info().indices.is_empty(),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Terminal, window, cx)
                }))
                .map(|element| crate::ui_test::probe("open-terminal", element)),
            ToolbarItem::Tags => self
                .toolbar_action_button(
                    "tag-files",
                    "label",
                    "设置标签",
                    "Tag files",
                    overflow,
                    None,
                )
                .disabled(self.tab().pane().selection_info().indices.is_empty())
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Tag, window, cx)
                }))
                .map(|element| crate::ui_test::probe("tag-files", element)),
            ToolbarItem::Sort => self.render_sort_menu(overflow, cx),
            ToolbarItem::Preview => self
                .toolbar_action_button(
                    "preview-toggle",
                    "right_panel_open",
                    "预览",
                    "Preview",
                    overflow,
                    Some(self.show_preview),
                )
                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                    this.more_menu = false;
                    this.set_preview_visible(!this.show_preview, window, cx);
                    if !event.is_keyboard() {
                        this.focus.focus(window, cx);
                    }
                }))
                .map(|button| toggle(button, self.show_preview, "preview-toggle")),
            ToolbarItem::HiddenFiles => self
                .toolbar_action_button(
                    "hidden-toggle",
                    "visibility",
                    "显示隐藏文件",
                    "Show hidden files",
                    overflow,
                    Some(self.settings.bool("showHiddenFiles")),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Hidden, window, cx)
                }))
                .map(|button| {
                    toggle(
                        button,
                        self.settings.bool("showHiddenFiles"),
                        "hidden-toggle",
                    )
                }),
            ToolbarItem::NewTab => self
                .toolbar_action_button(
                    "quick-new-tab",
                    "add_to_queue",
                    "新建标签（双击新建窗口）",
                    "New tab (double-click for a new window)",
                    overflow,
                    None,
                )
                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                    this.quick_create(event.click_count(), window, cx)
                }))
                .map(|element| crate::ui_test::probe("quick-new-tab", element)),
            ToolbarItem::Refresh => self
                .toolbar_action_button("refresh", "refresh", "刷新", "Refresh", overflow, None)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.more_menu = false;
                    this.load_active(cx);
                }))
                .map(|element| crate::ui_test::probe("refresh", element)),
            ToolbarItem::More => self.operation_menu(cx),
        };
        if overflow || item == ToolbarItem::More {
            element
        } else {
            let (_, zh, en) = Self::toolbar_presentation(item);
            MaterialTooltip::plain(format!("toolbar-tooltip-{}", item.id()), self.t(zh, en))
                .placement(gpui_kit::base::Placement::Bottom)
                .show_delay(std::time::Duration::from_millis(150))
                .hide_delay(std::time::Duration::ZERO)
                .trigger(element)
                .into_any_element()
        }
    }
}
