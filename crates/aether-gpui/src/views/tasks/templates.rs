//! 任务模板只读 TransferManager 的当前快照。
use super::*;
use crate::{
    theme,
    views::skin_templates::{Canvas, ItemState},
};
use aether_core::skin_plugins::templates::{Field, Node};
impl Explorer {
    pub(super) fn render_task_fields(&self, task: &TaskSnapshot, template: &Node) -> AnyElement {
        let id = format!("task-{}", task.id);
        Canvas {
            state: ItemState::default(),
            scale: 1.,
            tokens: theme::tokens(),
            id: &id,
        }
        .draw(template, |field, size, _| {
            let value = match field {
                Field::Title => task.title.clone(),
                Field::Status => presentation::task_status(task, self.language),
                Field::Progress => presentation::progress_text(task, self.language),
                Field::Path => task.paths.first()?.display().to_string(),
                Field::Icon => {
                    return Some(
                        icon(if task.state.is_terminal() {
                            "task_alt"
                        } else {
                            "pending"
                        })
                        .size(px(f32::from(size.unwrap_or(18))))
                        .into_any_element(),
                    );
                }
                _ => return None,
            };
            Some(
                div()
                    .id(format!("task-field-{}-{field:?}", task.id))
                    .role(accesskit::Role::Label)
                    .aria_label(value.clone())
                    .min_w_0()
                    .truncate()
                    .text_size(theme::text_size(f32::from(size.unwrap_or(13))))
                    .child(value)
                    .into_any_element(),
            )
        })
    }
}
