use super::*;
use crate::views::plugins::{
    contributions::{ContributionContext, contribution_entries},
    runtime::PluginWorkbench,
};
use aether_core::Settings;
use std::collections::HashSet;

impl PluginWorkbench {
    fn workbench_order(&self) -> Vec<String> {
        // 从原始意图开始，不因暂时停用、缺包或选中的文件类型丢失位置。
        let mut order = self
            .profiles
            .active_profile()
            .map(|p| p.command_order.clone())
            .unwrap_or_default();
        let mut seen = order.iter().cloned().collect::<HashSet<_>>();
        for entry in contribution_entries(&self.registry, &ContributionContext::Empty) {
            let id = entry.qualified_id();
            if seen.insert(id.clone()) {
                order.push(id);
            }
        }
        order
    }

    pub(in crate::views::plugins) fn capture_workbench(
        &self,
        name: String,
        settings: &Settings,
    ) -> aether_core::Result<WorkbenchProfile> {
        let mut copy = WorkbenchProfile::capture(
            uuid::Uuid::new_v4().to_string(),
            name,
            settings,
            self.workbench_order(),
        )?;
        if let Some(active) = self.profiles.active_profile() {
            copy.preferences = active.preferences.clone();
            copy.validate()?;
        }
        Ok(copy)
    }
}

impl Explorer {
    pub(super) fn render_workbench_commands(
        &self,
        profile: &WorkbenchProfile,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = &self.plugin_workbench;
        let order = state.workbench_order();
        let entries = command_diagnostics(&order, &state.registry);
        if entries.is_empty() {
            return div().into_any_element();
        }
        let revision = state.profiles.revision;
        let registry_revision = state.registry.revision;
        let rows = entries.iter().enumerate().map(|(position, entry)| {
            let title = entry
                .command_id
                .split_once(':')
                .and_then(|(plugin, id)| {
                    state
                        .registry
                        .installed
                        .iter()
                        .find(|p| p.manifest.id == plugin)?
                        .manifest
                        .contributes
                        .commands
                        .iter()
                        .find(|command| command.id == id)
                })
                .map(|command| command.title.clone());
            let id = entry.command_id.clone();
            let hidden = profile.preferences.hidden_commands.contains(&id);
            let key = format!("workbench-menu:{id}");
            let toggle = IconButton::new(
                key.clone(),
                icon(if hidden {
                    "visibility_off"
                } else {
                    "visibility"
                }),
                if hidden {
                    self.t("在右键菜单显示", "Show in file menu")
                } else {
                    self.t("从右键菜单隐藏", "Hide from file menu")
                },
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(state.busy || (!hidden && title.is_none()))
            .on_click(cx.listener(move |this, _, _, cx| {
                let id = id.clone();
                this.edit_workbench(
                    revision,
                    move |profile| {
                        if hidden {
                            profile.preferences.hidden_commands.remove(&id);
                        } else {
                            profile.preferences.hidden_commands.insert(id);
                        }
                    },
                    cx,
                );
            }))
            .map(|v| crate::ui_test::probe(key, v));
            let arrows = [
                (-1isize, "up", "arrow_upward", self.t("上移", "Move up")),
                (1, "down", "arrow_downward", self.t("下移", "Move down")),
            ]
            .into_iter()
            .map(|(delta, action, glyph, label)| {
                let key = format!("workbench-{action}:{}", entry.command_id);
                let next = position
                    .checked_add_signed(delta)
                    .filter(|i| *i < entries.len());
                IconButton::new(key.clone(), icon(glyph), label)
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(next.is_none() || state.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let Some(next) = next else { return };
                        let state = &this.plugin_workbench;
                        if state.registry.revision != registry_revision
                            || state.profiles.revision != revision
                        {
                            return;
                        }
                        let mut order = state.workbench_order();
                        order.swap(position, next);
                        this.edit_workbench(
                            revision,
                            move |profile| profile.command_order = order,
                            cx,
                        );
                    }))
                    .map(|v| crate::ui_test::probe(key, v))
            });
            div()
                .flex()
                .gap_1()
                .items_center()
                .min_w_0()
                .w_full()
                .h(px(58.))
                .child(
                    div()
                        .flex_shrink_0()
                        .w(px(30.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child((position + 1).to_string()),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .when_some(title, |v, title| {
                            v.child(div().text_size(px(14.)).truncate().child(title))
                        })
                        .child(
                            div()
                                .truncate()
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(workbench_command_line(entry, self.language)),
                        ),
                )
                .child(toggle)
                .children(arrows)
        });
        div()
            .w_full().min_w_0().flex().flex_col().gap_2().pt_2().text_size(px(13.))
            .child(div().flex().flex_wrap().items_center().gap_2()
                .child(div().font_weight(FontWeight::MEDIUM).child(self.t("命令顺序", "Command order")))
                .child(div().flex_1())
                .child(command_summary(&entries, self.language)))
            .child(div().whitespace_normal().text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("调整后自动保存。右键菜单显示适用的前三条命令。", "Changes save automatically. The file menu shows the first three applicable commands.")))
            .child(div().id(format!("workbench-commands:{}", profile.id)).max_h(px(240.)).overflow_y_scroll()
                .children(rows))
            .map(|view| crate::ui_test::probe(format!("workbench-command-status:{}", profile.id), view))
            .into_any_element()
    }
}
