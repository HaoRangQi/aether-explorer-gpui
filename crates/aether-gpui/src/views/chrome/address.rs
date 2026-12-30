use super::*;
use crate::state::{
    path_suggestions::{Pending, Query, Source},
    transfer_target::resolve_path,
};
use aether_core::{Location, storage::DirectoryPreference};
use gpui_kit::base::ElementExt;
use std::{path::PathBuf, time::Duration};

#[derive(Default)]
pub(crate) struct AddressUi {
    anchor: Option<(Bounds<Pixels>, Pixels)>,
    scroll: ScrollHandle,
    pub(super) crumbs: ScrollHandle,
}

const MENU_GAP: Pixels = px(6.);

impl Explorer {
    pub(crate) fn suggest_paths(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keyword = !text.trim().is_empty() && resolve_path(&text, &self.paths.home).is_none();
        let cancel = self.path_suggestions.begin(keyword);
        self.address_ui.scroll.scroll_to_item(0);
        self.path_suggestions.text = text.clone();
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
                            match menu.pending.take() {
                                Some(Pending::Open) => this.submit_path(window, cx),
                                Some(Pending::Complete) => {
                                    this.complete_path(window, cx);
                                }
                                None => {}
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
            menu.pending = Some(Pending::Open);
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

    // Tab 在 GPUI 中先派发焦点动作，不能仅在按键回调中处理。
    pub(super) fn path_tab(
        &mut self,
        _: &crate::app::CompletePath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.path_editing
            || !self.path_input.focus_handle(cx).is_focused(window)
            || self.path_input.update(cx, |input, cx| {
                input.marked_text_range(window, cx).is_some()
            })
            || !self.complete_path(window, cx)
        {
            cx.propagate();
        }
    }

    fn complete_path(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let menu = &mut self.path_suggestions;
        if menu.text.is_empty() && menu.selected.is_none() {
            return false;
        }
        if menu.loading {
            menu.pending = Some(Pending::Complete);
            return true;
        }
        let Some(row) = menu.rows.get(menu.selected.unwrap_or(0)) else {
            return false;
        };
        let Some(path) = row.path.to_str() else {
            return false;
        };
        let mut value = path.to_owned();
        if !value.ends_with(std::path::is_separator) {
            value.push(std::path::MAIN_SEPARATOR);
        }
        self.path_input
            .update(cx, |input, cx| input.set_value(value.clone(), window, cx));
        self.suggest_paths(value, window, cx);
        true
    }

    fn toggle_path_actions(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let menu = &mut self.path_suggestions;
        menu.actions = (menu.actions != Some(index)).then_some(index);
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn change_path_preference(
        &mut self,
        index: usize,
        choice: Option<DirectoryPreference>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        let Some(row) = self.path_suggestions.rows.get(index) else {
            return;
        };
        let path = row.path.clone();
        let store = self.services.store.clone();
        let cancel = self.path_suggestions.cancel.clone();
        self.path_suggestions.loading = true;
        self.path_suggestions.actions = None;
        let runtime = self.services.runtime.handle().clone();
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let result = runtime
                .spawn_blocking(move || store.set_directory_preference(&path, choice))
                .await;
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(Ok(())) => {}
                        Ok(Err(error)) => this.error = Some(crate::i18n::app_error(&error)),
                        Err(error) => {
                            this.error = Some(crate::i18n::display_error(
                                aether_core::AppError::internal(error.to_string()),
                            ))
                        }
                    }
                    if this.path_editing && !cancel.is_cancelled() {
                        this.suggest_paths(this.path_suggestions.text.clone(), window, cx);
                    }
                    cx.notify();
                });
            });
        })
        .detach();
        cx.notify();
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
            "escape" if self.path_suggestions.actions.take().is_some() => {}
            "escape" => {
                self.path_suggestions.cancel.cancel();
                self.path_editing = false;
                self.workspace_focus.focus(window, cx);
            }
            "enter" => self.submit_path(window, cx),
            key => {
                self.path_suggestions.step(key == "down");
                if let Some(index) = self.path_suggestions.selected {
                    self.address_ui.scroll.scroll_to_item(index);
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn with_path_menu(
        &self,
        bar: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let entity = cx.entity().downgrade();
        // 地址栏可在任意高度。只在编辑期间跟随实际布局，避免按皮肤或窗口宽度猜位置。
        let bar = bar.on_prepaint(move |bounds, window, cx| {
            let below = window.viewport_size().height - bounds.bottom();
            let space = (bounds.top().max(below) - MENU_GAP - px(8.)).max(px(0.));
            let anchor = Some((bounds, space));
            let _ = entity.update(cx, |this, cx| {
                if this.address_ui.anchor != anchor {
                    this.address_ui.anchor = anchor;
                    cx.notify();
                }
            });
        });
        let menu = &self.path_suggestions;
        if menu.loading || (menu.rows.is_empty() && !menu.keyword) {
            return bar;
        }
        bar.when_some(self.address_ui.anchor, |bar, (bounds, space)| {
            bar.child(deferred(
                anchored()
                    .attach(bounds, Anchor::BottomLeft)
                    .offset(point(px(0.), MENU_GAP))
                    .snap_to_window_with_margin(px(8.))
                    .child(self.path_menu(bounds.size.width, space, cx)),
            ))
        })
    }

    fn path_menu(&self, width: Pixels, space: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let tokens = theme::tokens();
        let menu = &self.path_suggestions;
        div()
            .id("path-suggestions")
            .role(accesskit::Role::ListBox)
            .aria_label(self.t("目录建议", "Folder suggestions"))
            .w(width)
            .max_h(space)
            .overflow_y_scroll()
            .track_scroll(&self.address_ui.scroll)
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
                let name = menu.row_name(index);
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
                    Source::Pinned => ("push_pin", self.t("已固定", "Pinned")),
                    Source::Related => ("arrow_forward", self.t("常去下一站", "Often next")),
                    Source::Ignored => ("visibility_off", self.t("已忽略", "Ignored")),
                    Source::Frequent => ("folder", self.t("常用", "Frequent")),
                    Source::Recent => ("history", self.t("最近", "Recent")),
                    Source::Favorite => ("star", self.t("收藏", "Favorites")),
                    Source::Folder => ("folder", String::new()),
                };
                let selected = menu.selected == Some(index);
                let expanded = menu.actions == Some(index);
                let pinned = item.source == Source::Pinned;
                let ignored = item.source == Source::Ignored;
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
                    .flex_shrink_0()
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
                    .when(!expanded && !label.is_empty(), |row| {
                        row.child(
                            div()
                                .flex_shrink_0()
                                .text_size(theme::text_size(11.))
                                .text_color(tokens.secondary)
                                .child(label),
                        )
                    })
                    .when(expanded, |row| {
                        let pin = if pinned {
                            self.t("取消固定", "Unpin")
                        } else {
                            self.t("固定到顶部", "Pin to top")
                        };
                        let hide = if ignored {
                            self.t("恢复推荐", "Suggest again")
                        } else {
                            self.t("不再推荐", "Stop suggesting")
                        };
                        row.children(
                            [
                                (
                                    "path-pin",
                                    pin,
                                    (!pinned).then_some(DirectoryPreference::Pinned),
                                ),
                                (
                                    "path-ignore",
                                    hide,
                                    (!ignored).then_some(DirectoryPreference::Ignored),
                                ),
                            ]
                            .into_iter()
                            .map(|(id, label, choice)| {
                                div()
                                    .id((id, index))
                                    .role(accesskit::Role::Button)
                                    .aria_label(label.clone())
                                    .px_2()
                                    .py_1()
                                    .rounded(px(8.))
                                    .text_size(theme::text_size(12.))
                                    .text_color(color(ColorRole::PRIMARY))
                                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                                    .hover(|d| d.bg(color(ColorRole::PRIMARY_CONTAINER)))
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.change_path_preference(index, choice, window, cx);
                                    }))
                                    .map(|button| crate::ui_test::probe((id, index), button))
                            }),
                        )
                    })
                    .child(
                        div()
                            .id(("path-actions", index))
                            .role(accesskit::Role::Button)
                            .aria_label(format!(
                                "{} · {}",
                                self.t("管理推荐", "Manage suggestion"),
                                path.display()
                            ))
                            .size(theme::text_size(28.))
                            .rounded_full()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .hover(|d| d.bg(color(ColorRole::SECONDARY_CONTAINER)))
                            .child(
                                icon(if expanded { "close" } else { "more_horiz" })
                                    .size(theme::text_size(17.))
                                    .color(tokens.secondary),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.toggle_path_actions(index, window, cx);
                            }))
                            .map(|button| crate::ui_test::probe(("path-actions", index), button)),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.toggle_path_actions(index, window, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_suggestion(path.clone(), window, cx)
                    }))
                    .map(|row| crate::ui_test::probe(("path-option", index), row))
            }))
            .map(|list| crate::ui_test::probe("path-suggestions", list))
    }
}
