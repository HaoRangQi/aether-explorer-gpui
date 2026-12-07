use super::*;
use aether_core::settings::toolbar::ToolbarItem;

impl Explorer {
    pub(super) fn render_toolbar_action(
        &self,
        item: ToolbarItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match item {
            ToolbarItem::QuickJump => IconButton::new(
                "quick-jump",
                icon("search").size(px(18.)),
                self.t("快速前往…", "Quick jump…"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .on_click(cx.listener(|this, _, window, cx| this.show_quick_jump(window, cx)))
            .map(|element| crate::ui_test::probe("quick-jump", element)),
            ToolbarItem::AiAssistant => IconButton::new(
                "toolbar-ai-assistant",
                icon("auto_awesome"),
                self.t("AI 助手", "AI assistant"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(!self.file_action_enabled(FileAction::AI))
            .on_click(
                cx.listener(|this, _, window, cx| this.run_file_action(FileAction::AI, window, cx)),
            )
            .map(|element| crate::ui_test::probe("toolbar-ai-assistant", element)),
            ToolbarItem::FileTrays => IconButton::new(
                "file-trays",
                icon("inventory_2"),
                self.t("暂存区", "File trays"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(self.dialog.is_some())
            .on_click(cx.listener(|this, _, window, cx| this.open_file_trays(false, window, cx)))
            .map(|element| crate::ui_test::probe("file-trays", element)),
            ToolbarItem::Share => IconButton::new(
                "share-files",
                icon("ios_share"),
                self.t("共享所选文件", "Share selected files"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(!self.file_action_enabled(FileAction::Share))
            .on_click(cx.listener(|this, _, window, cx| {
                this.run_file_action(FileAction::Share, window, cx)
            }))
            .map(|element| crate::ui_test::probe("share-files", element)),
            ToolbarItem::Tasks => self.render_task_trigger(cx),
            ToolbarItem::Plugins => self.render_plugin_command_trigger(cx),
            ToolbarItem::Terminal => IconButton::new(
                "open-terminal",
                icon("terminal"),
                self.t("在终端中打开", "Open in Terminal"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(self.local_directory().is_none() && self.selected().is_empty())
            .on_click(cx.listener(|this, _, window, cx| {
                this.run_file_action(FileAction::Terminal, window, cx)
            }))
            .map(|element| crate::ui_test::probe("open-terminal", element)),
            ToolbarItem::Tags => {
                IconButton::new("tag-files", icon("label"), self.t("设置标签", "Tag files"))
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(self.selected().is_empty())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.run_file_action(FileAction::Tag, window, cx)
                    }))
                    .map(|element| crate::ui_test::probe("tag-files", element))
            }
            ToolbarItem::Sort => self.render_sort_menu(cx),
            ToolbarItem::Preview => IconButton::new(
                "preview-toggle",
                icon("right_panel_open"),
                self.t("预览", "Preview"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .variant(if self.show_preview {
                IconButtonVariant::Tonal
            } else {
                IconButtonVariant::Standard
            })
            .toggle(true)
            .selected(self.show_preview)
            .on_click(cx.listener(|this, _, window, cx| {
                this.show_preview = !this.show_preview;
                this.load_preview(window, cx);
                cx.notify();
            }))
            .map(|element| crate::ui_test::probe("preview-toggle", element)),
            ToolbarItem::HiddenFiles => IconButton::new(
                "hidden-toggle",
                icon("visibility"),
                self.t("显示隐藏文件", "Show hidden files"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .variant(if self.settings.bool("showHiddenFiles") {
                IconButtonVariant::Tonal
            } else {
                IconButtonVariant::Standard
            })
            .toggle(true)
            .selected(self.settings.bool("showHiddenFiles"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.run_file_action(FileAction::Hidden, window, cx)
            }))
            .map(|element| crate::ui_test::probe("hidden-toggle", element)),
            ToolbarItem::NewTab => IconButton::new(
                "quick-new-tab",
                icon("add_to_queue"),
                self.t(
                    "新建标签（双击新建窗口）",
                    "New tab (double-click for a new window)",
                ),
            )
            .button_size(ButtonSize::ExtraSmall)
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                this.quick_create(event.click_count(), window, cx)
            }))
            .map(|element| crate::ui_test::probe("quick-new-tab", element)),
            ToolbarItem::Refresh => {
                IconButton::new("refresh", icon("refresh"), self.t("刷新", "Refresh"))
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, _, cx| this.load_active(cx)))
                    .map(|element| crate::ui_test::probe("refresh", element))
            }
            ToolbarItem::More => self.operation_menu(cx),
        }
    }
}
