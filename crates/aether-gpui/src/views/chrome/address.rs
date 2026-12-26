use super::*;
use crate::state::{
    path_suggestions::{Query, Source},
    transfer_target::resolve_path,
};
use aether_core::Location;
use std::{path::PathBuf, time::Duration};

impl Explorer {
    pub(crate) fn suggest_paths(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keyword = !text.trim().is_empty() && resolve_path(&text, &self.paths.home).is_none();
        let cancel = self.path_suggestions.begin(keyword);
        let query = Query {
            text,
            current: self.local_directory(),
            home: self.paths.home.clone(),
            entries: self.tab().pane().entries.clone(),
            show_hidden: self.settings.bool("showHiddenFiles"),
            limit: ((f32::from(window.viewport_size().height) - 260.)
                / f32::from(theme::text_size(48.)))
            .clamp(2., 6.) as usize,
        };
        let store = self.services.store.clone();
        let handle = window.window_handle();
        let runtime = self.services.runtime.handle().clone();
        cx.spawn(async move |this, cx| {
            if !query.text.is_empty() {
                cx.background_executor()
                    .timer(Duration::from_millis(55))
                    .await;
            }
            if cancel.is_cancelled() {
                return;
            }
            let token = cancel.clone();
            let result = runtime
                .spawn_blocking(move || query.run(&store, &token))
                .await;
            if cancel.is_cancelled() {
                return;
            }
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    if !this.path_editing || cancel.is_cancelled() {
                        return;
                    }
                    let menu = &mut this.path_suggestions;
                    menu.loading = false;
                    match result {
                        Ok(Ok(rows)) => {
                            menu.rows = rows;
                            menu.selected = (keyword && !menu.rows.is_empty()).then_some(0);
                            if menu.submit_pending {
                                this.submit_path(window, cx);
                            }
                        }
                        Ok(Err(error)) => this.error = Some(crate::i18n::app_error(&error)),
                        Err(error) => {
                            this.error = Some(crate::i18n::display_error(
                                aether_core::AppError::internal(error.to_string()),
                            ))
                        }
                    }
                    cx.notify();
                });
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn submit_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.path_suggestions;
        if menu.loading && menu.keyword {
            menu.submit_pending = true;
            return;
        }
        // 输入的完整路径始终优先，只有用方向键显式选中补全项时例外。
        let target = menu
            .selected
            .and_then(|index| menu.rows.get(index))
            .map(|item| item.path.clone())
            .or_else(|| resolve_path(&self.path_input.read(cx).value(), &self.paths.home));
        if let Some(path) = target {
            self.open_suggestion(path, window, cx);
        }
    }

    fn open_suggestion(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.path_suggestions.cancel.cancel();
        self.navigate(Location::Local(path), window, cx);
        self.focus.focus(window, cx);
    }

    pub(super) fn path_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.path_editing
            || !self.path_input.focus_handle(cx).is_focused(window)
            || event.keystroke.modifiers != Modifiers::default()
            || !matches!(
                event.keystroke.key.as_str(),
                "up" | "down" | "escape" | "enter"
            )
            || self.path_input.update(cx, |input, cx| {
                input.marked_text_range(window, cx).is_some()
            })
        {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" => {
                self.path_suggestions.cancel.cancel();
                self.path_editing = false;
                self.workspace_focus.focus(window, cx);
            }
            "enter" => self.submit_path(window, cx),
            key => self.path_suggestions.step(key == "down"),
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn path_menu(&self, stacked: bool, cx: &mut Context<Self>) -> AnyElement {
        let tokens = theme::tokens();
        let menu = &self.path_suggestions;
        div()
            .id("path-suggestions")
            .role(accesskit::Role::ListBox)
            .aria_label(self.t("目录建议", "Folder suggestions"))
            .absolute()
            .left_0()
            .right_0()
            .top(if stacked {
                theme::text_size(100.)
            } else {
                px(46.)
            })
            .occlude()
            .rounded(px(14.))
            .p_1()
            .shadow_lg()
            .border_1()
            .border_color(tokens.border)
            .bg(color(ColorRole::SURFACE_CONTAINER))
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .when(menu.rows.is_empty(), |d| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .text_size(theme::text_size(13.))
                        .text_color(tokens.secondary)
                        .child(self.t("没有匹配的目录", "No matching folders")),
                )
            })
            .children(menu.rows.iter().enumerate().map(|(index, item)| {
                let path = item.path.clone();
                let name = path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned();
                let parent = path
                    .parent()
                    .map(|p| {
                        if p == self.paths.home {
                            "~".to_owned()
                        } else if let Ok(suffix) = p.strip_prefix(&self.paths.home) {
                            PathBuf::from("~").join(suffix).display().to_string()
                        } else {
                            p.display().to_string()
                        }
                    })
                    .unwrap_or_default();
                let (symbol, label) = match item.source {
                    Source::Frequent => ("folder", self.t("常用", "Frequent")),
                    Source::Recent => ("history", self.t("最近", "Recent")),
                    Source::Favorite => ("star", self.t("收藏", "Favorites")),
                    Source::Folder => ("folder", String::new()),
                };
                let selected = menu.selected == Some(index);
                div()
                    .id(("path-option", index))
                    .role(accesskit::Role::ListBoxOption)
                    .aria_label(format!("{} {}", path.display(), label))
                    .aria_selected(selected)
                    .when(selected, |row| {
                        row.aria_active_descendant()
                            .bg(color(ColorRole::SECONDARY_CONTAINER))
                    })
                    .h(theme::text_size(48.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(10.))
                    .px_3()
                    .cursor_pointer()
                    .hover(|row| row.bg(color(ColorRole::SURFACE_CONTAINER_HIGH)))
                    .child(
                        icon(symbol)
                            .size(theme::text_size(18.))
                            .color(color(ColorRole::PRIMARY)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(theme::text_size(13.))
                                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                    .text_color(tokens.text)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_ellipsis_start()
                                    .text_size(theme::text_size(11.))
                                    .text_color(tokens.secondary)
                                    .child(parent),
                            ),
                    )
                    .when(!label.is_empty(), |row| {
                        row.child(
                            div()
                                .flex_shrink_0()
                                .text_size(theme::text_size(11.))
                                .text_color(tokens.secondary)
                                .child(label),
                        )
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_suggestion(path.clone(), window, cx)
                    }))
                    .map(|row| crate::ui_test::probe(("path-option", index), row))
            }))
            .into_any_element()
    }
}
