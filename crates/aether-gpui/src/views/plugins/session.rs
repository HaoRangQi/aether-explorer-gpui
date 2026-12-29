use super::*;
use aether_core::Settings;

impl Explorer {
    pub(crate) fn dismiss_plugin_results(&mut self) {
        self.plugin_workbench.result_open = false;
        self.plugin_workbench.commands_open = false;
    }

    pub(crate) fn cancel_owned_plugin_tasks(&self) {
        for id in &self.plugin_workbench.owned_tasks {
            if self
                .services
                .tasks
                .task(id)
                .is_some_and(|task| !task.state.is_terminal())
            {
                let _ = self.services.cancel_task(id);
            }
        }
    }

    pub(crate) fn show_plugin_task(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.plugin_workbench.owned_tasks.contains(&id) {
            return;
        }
        let state = &mut self.plugin_workbench;
        // 往返同一目录时保留原表的过滤、排序和列宽；其他任务从空表开始。
        if state.task.as_ref() != Some(&id) || state.directory.is_none() {
            self.form["plugin-filter"].update(cx, |input, cx| input.set_value("", window, cx));
            state.filter.clear();
            state.task = Some(id);
            state.table = None;
            state.directory = None;
            state.task_error = None;
            state.visible.clear();
            state.sort = None;
            state.selected_row = None;
        }
        state.result_open = true;
        state.commands_open = false;
        state.history_open = false;
        self.page = crate::state::Page::Files;
        self.consume_plugin_events(cx);
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn render_plugin_task_history(&self, cx: &mut Context<Self>) -> AnyElement {
        let expanded = self.plugin_workbench.history_open;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                MaterialButton::new("plugin-task-history")
                    .variant(ButtonVariant::Text)
                    .child(self.t(
                        "本窗口的插件任务与结果",
                        "This window’s plugin tasks & results",
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.plugin_workbench.history_open = !this.plugin_workbench.history_open;
                        cx.notify();
                    })),
            )
            .when(expanded, |d| {
                d.child(
                    div()
                        .id("plugin-history-list")
                        .max_h(px(144.))
                        .overflow_y_scroll()
                        .children(
                            self.plugin_workbench
                                .owned_tasks
                                .iter()
                                .rev()
                                .filter_map(|id| self.services.tasks.task(id))
                                .map(|task| {
                                    let id = task.id.clone();
                                    let paths = task
                                        .paths
                                        .iter()
                                        .filter_map(|path| path.file_name())
                                        .map(|name| name.to_string_lossy())
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    MaterialButton::new(format!("plugin-task:{id}"))
                                        .variant(ButtonVariant::Text)
                                        .child(format!(
                                            "{} · {:?} · {}",
                                            task.title, task.state, paths
                                        ))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.show_plugin_task(id.clone(), window, cx)
                                        }))
                                        .map(|v| {
                                            crate::ui_test::probe(
                                                format!("plugin-task:{}", task.id),
                                                v,
                                            )
                                        })
                                }),
                        ),
                )
            })
            .into_any_element()
    }

    pub(crate) fn receive_workbench_settings(
        &mut self,
        settings: Settings,
        cx: &mut Context<Self>,
    ) {
        if settings.revision <= self.settings.revision {
            return;
        }
        if self.settings_edit_in_progress() {
            if self
                .ai_settings
                .pending
                .as_ref()
                .is_none_or(|pending| pending.revision < settings.revision)
            {
                self.ai_settings.pending = Some(settings);
            }
        } else {
            self.apply_workbench_settings(settings, cx);
        }
    }

    pub(crate) fn settle_workbench_settings(&mut self, cx: &mut Context<Self>) {
        if !self.settings_edit_in_progress()
            && let Some(settings) = self.ai_settings.pending.take()
        {
            self.apply_workbench_settings(settings, cx);
        }
    }
}
