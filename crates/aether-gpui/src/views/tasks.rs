//! 工具栏任务面板；所有任务状态仍来自 TransferManager。
use crate::{app::Explorer, state::Page, views::icon};
use aether_core::{TaskState, transfer::TaskSnapshot};
use gpui_kit::{
    base::Scrollbar,
    component::{Selectable, popover::Popover},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;
use std::{cell::RefCell, rc::Rc, time::Duration};
pub(crate) mod presentation;
mod templates;

#[derive(gpui_kit::IntoElement)]
struct TaskTrigger(AnyElement, bool);
impl Selectable for TaskTrigger {
    fn selected(mut self, selected: bool) -> Self {
        self.1 = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.1
    }
}
impl RenderOnce for TaskTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

impl Explorer {
    pub(crate) fn set_task_panel(&mut self, open: bool, cx: &mut Context<Self>) {
        self.task_panel_open = open;
        self.task_panel_drag = None;
        self.task_panel_generation = self.task_panel_generation.wrapping_add(1);
        let generation = self.task_panel_generation;
        if open {
            cx.spawn(async move |entity, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    let keep = entity
                        .update(cx, |this, cx| {
                            if !this.task_panel_open || this.task_panel_generation != generation {
                                return false;
                            }
                            cx.notify();
                            true
                        })
                        .unwrap_or(false);
                    if !keep {
                        break;
                    }
                }
            })
            .detach();
        }
        cx.notify();
    }

    pub(crate) fn render_task_trigger(&self, overflow: bool, cx: &mut Context<Self>) -> AnyElement {
        // 常驻的是工具栏角标。弹层关闭时，不生成历史任务卡片和文件列表。
        let tasks = self
            .task_panel_open
            .then(|| presentation::visible_tasks(self.services.tasks.snapshot()));
        let count = tasks.as_ref().map_or_else(
            || self.services.tasks.active_count(),
            |tasks| {
                tasks
                    .iter()
                    .filter(|task| !task.state.is_terminal())
                    .count()
            },
        );
        let preferred = self.task_panel_size.unwrap_or_else(|| {
            size(
                px(504.),
                px(if tasks.as_ref().is_none_or(Vec::is_empty) {
                    234.
                } else {
                    488.
                }),
            )
        });
        let body = RefCell::new(tasks.map(|tasks| self.render_task_panel(tasks, cx)));
        let trigger = div()
            .relative()
            .when(overflow, |trigger| trigger.w_full())
            .child(
                self.toolbar_action_button(
                    "transfer-manager",
                    "format_list_bulleted",
                    "任务列表",
                    "Tasks",
                    overflow,
                    Some(self.task_panel_open),
                )
                .disabled(self.dialog.is_some())
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_task_panel(!this.task_panel_open, cx)),
                )
                .map(|button| crate::ui_test::probe("transfer-manager", button)),
            )
            .when(count > 0, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(-3.))
                        .right(px(-2.))
                        .min_w(px(16.))
                        .h(px(16.))
                        .px_1()
                        .rounded_full()
                        .bg(color(ColorRole::PRIMARY))
                        .text_color(color(ColorRole::ON_PRIMARY))
                        .text_size(px(10.))
                        .text_center()
                        .child(if count > 99 {
                            "99+".into()
                        } else {
                            count.to_string()
                        }),
                )
            });
        let reduced = self.assets.reduced_motion;
        Popover::new("active-tasks-popup")
            .appearance(false)
            .anchor(Anchor::TopRight)
            .offset(px(8.))
            .open(self.task_panel_open)
            .on_open_change(cx.listener(|this, open, _, cx| this.set_task_panel(*open, cx)))
            .trigger(TaskTrigger(
                trigger.into_any_element(),
                self.task_panel_open,
            ))
            .content(move |_, window, cx| {
                let entrance =
                    super::motion::Entrance::sample("tasks-entrance", reduced, window, cx);
                div()
                    .relative()
                    .w(preferred.width.min(window.viewport_size().width - px(32.)))
                    .h(preferred
                        .height
                        .min(window.viewport_size().height - px(48.)))
                    .top(entrance.offset(-6.))
                    .opacity(entrance.opacity())
                    .children(body.borrow_mut().take())
            })
            .into_any_element()
    }

    fn task_resize_grip(&self, cx: &mut Context<Self>) -> AnyElement {
        let owner = cx.entity().downgrade();
        let bounds = Rc::new(RefCell::new(Size::default()));
        let measured = bounds.clone();
        // 弹层右上角锚定工具栏，左下角向左、向下拉伸。拖出手柄后仍接收移动与松开。
        div()
            .absolute()
            .inset_0()
            .child(
                canvas(
                    move |rect, _, _| *measured.borrow_mut() = rect.size,
                    move |_, _, window, _| {
                        let moving = owner.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            let _ = moving.update(cx, |this, cx| {
                                let Some((origin, initial)) = this.task_panel_drag else {
                                    return;
                                };
                                if event.pressed_button != Some(MouseButton::Left) {
                                    this.task_panel_drag = None;
                                    return;
                                }
                                let viewport = window.viewport_size();
                                this.task_panel_size = Some(size(
                                    (initial.width + origin.x - event.position.x)
                                        .max(px(360.))
                                        .min(viewport.width - px(32.)),
                                    (initial.height + event.position.y - origin.y)
                                        .max(px(280.))
                                        .min(viewport.height - px(48.)),
                                ));
                                cx.stop_propagation();
                                cx.notify();
                            });
                        });
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture && event.button == MouseButton::Left
                            {
                                let _ = owner.update(cx, |this, _| this.task_panel_drag = None);
                            }
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .child(crate::ui_test::probe(
                "tasks-resize",
                div()
                    .id("tasks-resize")
                    .absolute()
                    .left_1()
                    .bottom_1()
                    .size(px(24.))
                    .cursor(CursorStyle::ResizeUpRightDownLeft)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        icon("open_in_full")
                            .size(px(16.))
                            .color(color(ColorRole::ON_SURFACE_VARIANT)),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.task_panel_drag = Some((event.position, *bounds.borrow()));
                            cx.stop_propagation();
                        }),
                    ),
            ))
            .into_any_element()
    }

    fn render_task_panel(&self, tasks: Vec<TaskSnapshot>, cx: &mut Context<Self>) -> AnyElement {
        let count = tasks.len();
        let stopped = tasks.iter().any(|task| {
            matches!(
                task.state,
                TaskState::Cancelling | TaskState::Partial | TaskState::Cancelled
            )
        });
        let overall = presentation::overall_progress(&tasks);
        let cancellable: Vec<_> = tasks
            .iter()
            .filter(|task| matches!(task.state, TaskState::Running | TaskState::Queued))
            .map(|task| task.id.clone())
            .collect();
        let active = tasks
            .iter()
            .filter(|task| !task.state.is_terminal())
            .count();
        let scroll = self.task_panel_scroll.clone();
        let list = div()
            .id("active-tasks-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .map(|view| gpui_kit_material::components::contain_scroll(view, &scroll))
            .flex()
            .flex_col()
            .gap_2()
            .children(tasks.into_iter().enumerate().map(|(index, task)| {
                div()
                    .flex_shrink_0()
                    .when(index == active, |d| {
                        d.child(
                            div()
                                .pb_2()
                                .text_size(crate::theme::text_size(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(self.t("最近完成", "Recently finished")),
                        )
                    })
                    .child(self.render_task(task, cx))
            }));
        div()
            .id("active-tasks-panel")
            .relative()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .rounded(px(20.))
            .shadow_lg()
            .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
            .text_color(color(ColorRole::ON_SURFACE))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(crate::theme::text_size(18.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("任务列表", "Tasks")),
                    )
                    .child(
                        IconButton::new(
                            "close-tasks",
                            icon("close"),
                            self.t("关闭任务列表", "Close tasks"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.set_task_panel(false, cx);
                            this.focus.focus(window, cx);
                        }))
                        .map(|button| crate::ui_test::probe("close-tasks", button)),
                    ),
            )
            .when(active > 1, |panel| {
                panel.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .text_size(crate::theme::text_size(13.))
                                .child(
                                    self.t("{count} 个进行中", "{count} active")
                                        .replace("{count}", &active.to_string()),
                                )
                                .when_some(overall, |column, text| {
                                    column.child(
                                        div()
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(
                                                self.t("已处理 {size}", "Processed {size}")
                                                    .replace("{size}", &text),
                                            ),
                                    )
                                }),
                        )
                        .when(cancellable.len() > 1, |row| {
                            row.child(
                                MaterialButton::new("stop-all-tasks")
                                    .variant(ButtonVariant::Tonal)
                                    .button_size(ButtonSize::Small)
                                    .accessibility_label(self.t("停止全部任务", "Stop all tasks"))
                                    .child(self.t("全部停止", "Stop all"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        // 只停止用户看到的这批任务，不波及稍后加入的任务。
                                        for id in &cancellable {
                                            if let Err(error) = this.services.cancel_task(id) {
                                                this.error =
                                                    Some(crate::i18n::display_error(error));
                                            }
                                        }
                                        cx.notify();
                                    }))
                                    .map(|button| crate::ui_test::probe("stop-all-tasks", button)),
                            )
                        }),
                )
            })
            .when(count == 0, |d| {
                d.child(
                    div()
                        .id("tasks-empty")
                        .flex_1()
                        .justify_center()
                        .py_5()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(icon("task_alt").size(px(28.)))
                        .child(self.t("没有进行中的任务", "No active tasks"))
                        .map(|d| crate::ui_test::probe("tasks-empty", d)),
                )
            })
            .when(count > 0, |d| {
                d.child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(crate::ui_test::probe("active-tasks-scroll", list))
                        .child(Scrollbar::vertical(&scroll)),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pl_5()
                    .child(
                        div()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .flex_1().min_w_0()
                            .when(stopped, |row| row.child(self.t("停止不会自动撤回已完成的操作。请在操作历史中核对结果。", "Stopping does not undo completed work. Check History for results.")))
                            .when(!stopped && active == 1, |row| {
                                row.child(self.t("1 个进行中", "1 active"))
                            }),
                    )
                    .child(
                        MaterialButton::new("tasks-history")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .child(self.t("操作历史", "History"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.set_task_panel(false, cx);
                                this.page = Page::History;
                                this.workspace_focus.focus(window, cx);
                                this.refresh_history(cx);
                            }))
                            .map(|button| crate::ui_test::probe("tasks-history", button)),
                    ),
            )
            .child(self.task_resize_grip(cx))
            .map(|d| crate::ui_test::probe("active-tasks-panel", d))
            .into_any_element()
    }

    fn render_task(&self, task: TaskSnapshot, cx: &mut Context<Self>) -> AnyElement {
        self.render_task_card(task, None, cx)
    }
    pub(crate) fn render_task_template_card(
        &self,
        task: TaskSnapshot,
        template: &aether_core::skin_plugins::templates::Node,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.render_task_card(task, Some(template), cx)
    }
    fn render_task_card(
        &self,
        task: TaskSnapshot,
        template: Option<&aether_core::skin_plugins::templates::Node>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = task.id.clone();
        let stopping = task.state == TaskState::Cancelling;
        let terminal = task.state.is_terminal();
        let status = presentation::task_status(&task, self.language);
        let fraction = presentation::progress_fraction(&task);
        let progress = presentation::progress_text(&task, self.language);
        let custom = template.map(|template| self.render_task_fields(&task, template));
        let volumes: Vec<_> = self
            .volumes
            .iter()
            .filter(|v| {
                stopping
                    && aether_platform::volumes::can_force_eject(v)
                    && task.paths.iter().any(|path| path.starts_with(&v.path))
            })
            .cloned()
            .collect();
        div().id(SharedString::from(format!("active-task:{id}"))).flex_shrink_0().p_3().rounded(px(12.))
            .role(accesskit::Role::Group).aria_label(task.title.clone())
            .bg(color(ColorRole::SURFACE_CONTAINER)).flex().flex_col().gap_2()
            .child(div().flex().items_center().gap_2()
                .child(if task.state == TaskState::Succeeded {
                    super::expressive::complete_mark(SharedString::from(format!("task-complete:{id}"))).into_any_element()
                } else if terminal {
                    div().size(px(42.)).flex_none().flex().items_center().justify_center()
                        .child(icon(if task.state == TaskState::Cancelled { "cancel" } else { "error_outline" })
                            .size(px(28.)).color(color(if task.state == TaskState::Cancelled { ColorRole::ON_SURFACE_VARIANT } else { ColorRole::ERROR })))
                        .into_any_element()
                } else {
                    super::expressive::task_ring(SharedString::from(format!("task-ring:{id}")), task.title.clone(), fraction).into_any_element()
                })
                .child(custom.unwrap_or_else(|| div().flex_1().min_w_0().child(MaterialTooltip::plain(SharedString::from(format!("task-title:{id}")), task.title.clone()).trigger(div().line_clamp(2).overflow_hidden().child(task.title)))
                    .child(crate::ui_test::probe(SharedString::from(format!("task-status:{id}")),
                        div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(status))).into_any_element()))
                .when(!terminal, |row| row.child(MaterialButton::new(SharedString::from(format!("stop-task:{id}"))).variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Small).disabled(stopping)
                    .child(self.t("停止", "Stop"))
                    .accessibility_label(self.t("停止任务，已完成的操作不会自动撤回", "Stop task without undoing completed work"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Err(error) = this.services.cancel_task(&id) { this.error = Some(crate::i18n::display_error(error)); }
                        cx.notify();
                    }))
                    .map(|button| crate::ui_test::probe(SharedString::from(format!("stop-task:{}", task.id)), button)))))
            .when(template.is_none() && !progress.is_empty(), |d| d.child(crate::ui_test::probe(SharedString::from(format!("task-progress:{}", task.id)),
                div().text_size(crate::theme::text_size(12.)).child(progress))))
            .when_some(task.paths.first().filter(|_| template.is_none()), |d, path| d.child(div().overflow_hidden().whitespace_nowrap().text_ellipsis_middle().text_size(crate::theme::text_size(12.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(path.display().to_string())))
            .when(!volumes.is_empty(), |d| d.children(volumes.into_iter().map(|volume| {
                MaterialButton::new(SharedString::from(format!("recover-task-volume:{}:{}", task.id, volume.path.display())))
                    .variant(ButtonVariant::Tonal).button_size(ButtonSize::Small)
                    .icon(icon("eject")).child(format!("{} · {}", self.t("恢复磁盘…", "Recover disk…"), volume.name))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_task_panel(false, cx);
                        this.request_force_volume_eject(volume.clone(), window, cx);
                    }))
                    .map(|button| crate::ui_test::probe(SharedString::from(format!("recover-task:{}", task.id)), button))
            })))
            .when(stopping && task.cancel_requested_at.is_some_and(|at| at.elapsed() >= Duration::from_secs(5)), |d| d.child(
                div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t("磁盘尚未响应。任务会保留到实际停止，请勿直接拔盘。", "The disk has not responded. The task stays here until it stops. Do not unplug it yet."))))
            .map(|d| crate::ui_test::probe(SharedString::from(format!("task-row:{}", task.id)), d))
            .into_any_element()
    }
}
