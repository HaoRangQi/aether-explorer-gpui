//! 标签、路径历史和任务均消费宿主已有 owner；不保存集合副本或执行状态。
use super::*;
use crate::views::skin_templates::{Canvas as ItemCanvas, ItemState};
use aether_core::skin_plugins::{
    collections::{Axis, Repeat, Source},
    templates::Field,
};

impl Explorer {
    pub(super) fn render_skin_collection(
        &mut self,
        repeat: &Repeat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row = repeat.axis == Axis::Row;
        match repeat.source {
            Source::Favorites
            | Source::Devices
            | Source::Tags
            | Source::Types
            | Source::Locations
            | Source::Remote => return self.render_navigation_collection(repeat, cx),
            Source::Tree => {
                self.prepare_navigation_tree(cx);
                return probe(
                    "collection-tree",
                    div()
                        .w(px(f32::from(repeat.width)))
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(
                            self.render_navigation_tree_template(Some(repeat.template.clone()), cx),
                        ),
                );
            }
            _ => {}
        }
        let id = format!("collection-{:?}", repeat.source).to_ascii_lowercase();
        let scroll = if repeat.source == Source::Tabs {
            self.tab_ui.scroll.clone()
        } else {
            self.skin_ui.scroll.entry(id.clone()).or_default().clone()
        };
        let mut content = div()
            .flex()
            .when(!row, |d| d.flex_col())
            .gap(px(f32::from(repeat.gap)));
        match repeat.source {
            Source::Tabs => {
                content =
                    content.children((0..self.tabs.len()).map(|i| {
                        self.render_tab_template(i, !row, false, Some(&repeat.template), cx)
                    }));
            }
            Source::History => {
                let navigation = &self.tab().browser().navigation;
                let current = navigation.history_index;
                let tab = self.tab().id;
                let browser = self.tab().active_browser;
                for (index, location) in navigation.history.iter().enumerate() {
                    let key = format!("history-{index}-{}", location.stable_key());
                    let target = location.clone();
                    let fields = ItemCanvas {
                        state: ItemState {
                            selected: index == current,
                            ..ItemState::default()
                        },
                        scale: 1.,
                        tokens: theme::tokens(),
                        id: &key,
                    }
                    .draw(&repeat.template, |field, size, _| {
                        Some(match field {
                            Field::Icon => icon("history")
                                .size(px(f32::from(size.unwrap_or(18))))
                                .into_any_element(),
                            Field::Title | Field::Path => div()
                                .min_w_0()
                                .truncate()
                                .text_size(theme::text_size(f32::from(size.unwrap_or(13))))
                                .child(if field == Field::Path {
                                    location.display()
                                } else {
                                    location_title(location)
                                })
                                .into_any_element(),
                            _ => return None,
                        })
                    });
                    content = content.child(probe(
                        key.clone(),
                        div()
                            .id(key)
                            .w(px(f32::from(repeat.width)))
                            .min_h(px(36.))
                            .flex_shrink_0()
                            .p_2()
                            .rounded(px(8.))
                            .when(index == current, |d| {
                                d.bg(theme::tokens().selected_bg)
                                    .text_color(theme::tokens().selected_fg)
                            })
                            .cursor_pointer()
                            .focusable()
                            .child(fields)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.dialog.is_some()
                                    || this.page != Page::Files
                                    || this.tab().id != tab
                                    || this.tab().active_browser != browser
                                {
                                    return;
                                }
                                let nav = &this.tab().browser().navigation;
                                if nav.history.get(index) == Some(&target) {
                                    this.navigate_history(
                                        index as isize - nav.history_index as isize,
                                        window,
                                        cx,
                                    );
                                }
                            })),
                    ));
                }
            }
            Source::Tasks => {
                if self.skin_ui.task_watch.is_none() {
                    let (_, receiver) = self.services.tasks.subscribe();
                    self.skin_ui.task_watch = Some(cx.spawn(async move |entity, cx| {
                        loop {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(250))
                                .await;
                            if receiver.try_iter().count() > 0
                                && entity.update(cx, |_, cx| cx.notify()).is_err()
                            {
                                break;
                            }
                        }
                    }));
                }
                let tasks = crate::views::tasks::presentation::visible_tasks(
                    self.services.tasks.snapshot(),
                );
                content = content.children(
                    tasks
                        .into_iter()
                        .map(|task| self.render_task_template_card(task, &repeat.template, cx)),
                );
            }
            _ => {}
        }
        let _ = window;
        probe(
            id.clone(),
            div()
                .id(id)
                .min_w_0()
                .min_h_0()
                .flex_shrink_0()
                .track_scroll(&scroll)
                .when(row, |d| {
                    d.w_full()
                        .h(px(if repeat.source == Source::Tabs {
                            44.
                        } else {
                            100.
                        }))
                        .overflow_x_scroll()
                })
                .when(!row, |d| {
                    d.w(px(f32::from(repeat.width)))
                        .flex_1()
                        .overflow_y_scroll()
                })
                .child(content),
        )
    }
}
