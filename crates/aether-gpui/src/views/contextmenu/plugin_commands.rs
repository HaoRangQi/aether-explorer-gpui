use super::*;
use crate::views::plugins::commands::FileCommand;
use std::rc::Rc;

// 正 ID 属于静态操作、扩展、标签和打开方式。负 ID 只索引本次弹出的命令快照。
fn command_id(index: usize) -> i64 {
    -1 - index as i64
}

pub(super) fn command_index(id: i64) -> Option<usize> {
    usize::try_from(id.checked_neg()?.checked_sub(1)?).ok()
}

pub(super) fn native(commands: &[FileCommand]) -> MenuEntry {
    MenuEntry {
        title: crate::i18n::text("插件命令", "Plugin commands"),
        enabled: true,
        children: commands
            .iter()
            .enumerate()
            .map(|(index, command)| MenuEntry {
                id: command_id(index),
                title: command.label.clone(),
                enabled: true,
                ..separator()
            })
            .collect(),
        ..separator()
    }
}

pub(super) fn material(
    commands: Rc<[FileCommand]>,
    enabled: bool,
    cx: &mut Context<Explorer>,
) -> MenuGroup {
    let mut section = MenuGroup::new().label(crate::i18n::text("插件命令", "Plugin commands"));
    for (index, command) in commands.iter().enumerate() {
        let id = format!("file-plugin-command:{}", command.key());
        let snapshot = commands.clone();
        section = section.item(
            MaterialMenuItem::new(command.label.clone())
                .disabled(!enabled)
                .leading(crate::ui_test::probe(id, icon("extension")))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.run_file_command(&snapshot[index], window, cx);
                })),
        );
    }
    section
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn plugin_menu_ids_never_alias_file_tags_extensions_or_open_with() {
        for id in [0, 1, 999, 1000, 2000, 3000, 3001, i64::MIN, i64::MAX] {
            assert_eq!(command_index(id), None);
        }
        for index in 0..3 {
            assert_eq!(command_index(command_id(index)), Some(index));
        }
    }
}
