use super::*;
use aether_core::settings::toolbar::ToolbarItem;

pub(super) fn contains_file_action(items: &[ToolbarItem], action: FileAction) -> bool {
    items.iter().any(|item| {
        Some(action)
            == match item {
                ToolbarItem::AiAssistant => Some(FileAction::AI),
                ToolbarItem::Share => Some(FileAction::Share),
                ToolbarItem::Terminal => Some(FileAction::Terminal),
                ToolbarItem::Tags => Some(FileAction::Tag),
                ToolbarItem::HiddenFiles => Some(FileAction::Hidden),
                ToolbarItem::Refresh => Some(FileAction::Refresh),
                _ => None,
            }
    })
}

impl Explorer {
    pub(super) fn toolbar_overflow_group(
        &self,
        items: &[ToolbarItem],
        cx: &mut Context<Self>,
    ) -> MenuGroup {
        let row_height = f32::from(crate::theme::text_size(40.));
        let rows = div().flex().flex_col().children(items.iter().map(|item| {
            div()
                .h(px(row_height))
                .w_full()
                .child(self.render_toolbar_action(*item, true, None, cx))
                .map(|row| crate::ui_test::probe(format!("toolbar-overflow-{}", item.id()), row))
        }));
        MenuGroup::new()
            .label(self.t("工具栏收纳", "From the toolbar"))
            .custom_row(rows, items.len() as f32 * 40.)
    }
}
