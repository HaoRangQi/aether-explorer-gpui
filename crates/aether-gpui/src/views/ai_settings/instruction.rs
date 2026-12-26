use super::{Scope, *};
use gpui_kit_material::prelude::*;

impl Explorer {
    pub(super) fn render_ai_instruction(&self, cx: &mut Context<Self>) -> AnyElement {
        let settings = self.ai_settings.scope == Scope::Software;
        let owner = cx.entity().downgrade();
        let field = TextField::multi_line("ai-instruction", self.active_instruction())
            .label(if settings {
                self.t("想调整什么？", "What would you like to change?")
            } else {
                self.t(
                    "想怎样整理文件？",
                    "How would you like to organize these files?",
                )
            })
            .placeholder(if settings {
                self.t(
                    "例如：改成深色，字体加粗",
                    "For example: use dark mode and bolder text",
                )
            } else {
                self.t(
                    "例如：统一改为“上海旅行_”加三位编号，保留扩展名",
                    "For example: use Trip_ plus three digits and keep the extensions",
                )
            })
            .outlined()
            .w_full()
            .disabled(self.ai_settings.committing);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(crate::ui_test::probe("ai-instruction", field))
            .child(
                div().flex().justify_end().child(crate::ui_test::probe(
                    "ai-input-resize",
                    div()
                        .id("ai-input-resize")
                        .w(px(40.))
                        .h(px(18.))
                        .flex()
                        .justify_center()
                        .items_center()
                        .cursor(CursorStyle::ResizeUpDown)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(crate::views::icon("drag_handle").size(px(18.)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                this.ai_settings.input_resize =
                                    Some((event.position.y, this.ai_settings.input_rows.max(3)));
                                cx.stop_propagation();
                            }),
                        ),
                )),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        let moving = owner.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            let _ = moving.update(cx, |this, cx| {
                                let Some((start, rows)) = this.ai_settings.input_resize else {
                                    return;
                                };
                                if event.pressed_button != Some(MouseButton::Left) {
                                    this.ai_settings.input_resize = None;
                                    return;
                                }
                                let delta = f32::from(event.position.y - start) / 24.;
                                let rows = (rows as f32 + delta).round().clamp(3., 12.) as usize;
                                this.ai_settings.input_rows = rows;
                                this.ai_instruction
                                    .update(cx, |input, cx| input.set_rows(rows, cx));
                                this.software_instruction
                                    .update(cx, |input, cx| input.set_rows(rows, cx));
                                cx.stop_propagation();
                                cx.notify();
                            });
                        });
                        let released = owner.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture && event.button == MouseButton::Left
                            {
                                let _ = released
                                    .update(cx, |this, _| this.ai_settings.input_resize = None);
                            }
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}
