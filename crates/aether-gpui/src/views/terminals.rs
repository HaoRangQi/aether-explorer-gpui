//! 工具栏和设置共用同一组终端。选择只保存偏好，启动仍走文件操作。
use super::{file_actions::FileAction, icon};
use crate::{app::Explorer, theme, ui_test::probe};
use aether_core::settings::terminals::{is_system, label};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::{path::PathBuf, time::Duration};

type Choice = (String, Option<PathBuf>);

#[derive(Default)]
pub(crate) struct TerminalSwitcher {
    pub(super) active: Option<Choice>,
    choices: Vec<Choice>,
    hold: Option<Task<()>>,
    held: bool,
    hovered: Option<usize>,
    pub(super) removal: Option<(String, u64)>,
}

fn installed() -> Vec<String> {
    aether_platform::terminal::installed()
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

impl Explorer {
    fn terminal_choice(&mut self, value: String) -> Choice {
        let path = aether_platform::terminal::application_path(&value);
        if let Some(path) = &path {
            self.cache_application_icons(&[aether_platform::workspace::OpenWithApplication {
                name: label(&value),
                path: path.clone(),
                bundle_id: None,
                is_default: false,
            }]);
        }
        (value, path)
    }

    pub(super) fn cache_terminal_trigger(&mut self) {
        let app = self.settings.string("terminalApp");
        if self
            .terminals
            .active
            .as_ref()
            .is_none_or(|(value, _)| value != app)
        {
            self.terminals.active = Some(self.terminal_choice(app.to_owned()));
        }
    }

    pub(super) fn terminal_choices(&mut self) -> Vec<Choice> {
        self.settings
            .terminal_options(&installed())
            .into_iter()
            .map(|value| self.terminal_choice(value))
            .collect()
    }

    pub(super) fn terminal_selected(&self, value: &str) -> bool {
        let app = self.settings.string("terminalApp");
        app == value || (is_system(app) && is_system(value))
    }

    pub(super) fn select_terminal_option(
        &mut self,
        value: &str,
        remove: bool,
        cx: &mut Context<Self>,
    ) {
        self.terminals.removal = None;
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let result = if remove {
            self.settings.remove_terminal(value, &installed())
        } else {
            self.settings.remember_terminal(value, &installed())
        };
        match result {
            Ok(()) => self.persist_settings(cx),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn choose_terminal_application(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::choose_application(),
            cx,
            |this, result, cx| {
                match result {
                    Ok(Some(path)) => {
                        // 手选已发现的应用时复用已有身份，不再创建同图标的第二份配置。
                        let apps = installed();
                        let known = this
                            .settings
                            .terminal_options(&apps)
                            .into_iter()
                            .chain(apps)
                            .find(|value| {
                                aether_platform::terminal::application_path(value).as_ref()
                                    == Some(&path)
                            });
                        if let Some(value) = known {
                            this.select_terminal_option(&value, false, cx);
                        } else {
                            match aether_core::Settings::local_path_value(&path) {
                                Ok(value) => this.select_terminal_option(
                                    value.as_str().expect("encoded local path"),
                                    false,
                                    cx,
                                ),
                                Err(error) => {
                                    this.error = Some(crate::i18n::display_error(error));
                                    cx.notify();
                                }
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        this.error = Some(crate::i18n::display_error(error));
                        cx.notify();
                    }
                }
            },
        );
    }

    pub(super) fn dismiss_terminal_switcher(&mut self, cx: &mut Context<Self>) -> bool {
        self.terminals.hold = None;
        if self.terminals.choices.is_empty() {
            return false;
        }
        self.terminals.choices.clear();
        self.terminals.hovered = None;
        cx.notify();
        true
    }

    fn open_terminal_switcher(&mut self, cx: &mut Context<Self>) {
        self.terminals.choices = self.terminal_choices();
        self.terminals.hovered = None;
        cx.notify();
    }

    fn start_terminal_hold(&mut self, cx: &mut Context<Self>) {
        self.terminals.held = false;
        self.terminals.hold = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(420))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.terminals.held = true;
                this.open_terminal_switcher(cx);
            });
        }));
    }

    pub(super) fn terminal_trigger(&self, cx: &mut Context<Self>) -> AnyElement {
        let app = self.settings.string("terminalApp");
        let name = label(app);
        let hint = self.t("右键或长按切换", "Right-click or hold to switch");
        let title = format!(
            "{} · {name} · {hint}",
            self.t("在终端中打开", "Open in terminal")
        );
        let native = self
            .terminals
            .active
            .as_ref()
            .and_then(|(_, path)| path.as_ref())
            .and_then(|path| {
                self.application_icon(path, f32::from(Self::toolbar_icon_width()) * 0.81)
            });
        let open = !self.terminals.choices.is_empty();
        let button = MaterialButton::new("open-terminal")
            .variant(ButtonVariant::Text)
            .button_size(ButtonSize::ExtraSmall)
            .min_w_0()
            .w(Self::toolbar_icon_width())
            .p_0()
            .accessibility_label(title.clone())
            .child(
                native
                    .map(|image| probe("terminal-active-icon", image))
                    .unwrap_or_else(|| icon("terminal").size(px(20.)).into_any_element()),
            )
            .disabled(
                self.local_directory().is_none()
                    && self.tab().pane().selection_info().indices.is_empty(),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) && std::mem::take(&mut this.terminals.held)
                {
                    return;
                }
                this.run_file_action(FileAction::Terminal, window, cx);
            }))
            .map(|button| probe("open-terminal", button));
        let trigger = if open {
            button
        } else {
            MaterialTooltip::plain("toolbar-tooltip-terminal", title)
                .placement(gpui_kit::base::Placement::Bottom)
                .show_delay(Duration::from_millis(150))
                .hide_delay(Duration::ZERO)
                .trigger(button)
                .into_any_element()
        };
        div()
            .id("terminal-trigger")
            .relative()
            .flex_shrink_0()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "down" {
                    this.open_terminal_switcher(cx);
                    cx.stop_propagation();
                }
            }))
            .child(trigger)
            // 与新建标签按钮一致：Material 按钮会阻断父级命中，透明层只观察指针。
            .child(
                div()
                    .id("terminal-pointer")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        match event.button {
                            MouseButton::Right => {
                                cx.stop_propagation();
                                this.open_terminal_switcher(cx);
                            }
                            MouseButton::Left => this.start_terminal_hold(cx),
                            _ => {}
                        }
                    }))
                    .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, _, _| {
                        if event.button == MouseButton::Left {
                            this.terminals.hold = None;
                        }
                    }))
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| this.terminals.hold = None),
                    )
                    .on_hover(cx.listener(|this, inside: &bool, _, _| {
                        if !inside {
                            this.terminals.hold = None;
                        }
                    })),
            )
            .when(open, |trigger| trigger.child(self.terminal_palette(cx)))
            .into_any_element()
    }

    fn terminal_palette(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.terminals.choices.len();
        let width = 14. + 48. * (count + 1).min(7) as f32;
        let mut row = div()
            .id("terminal-switcher")
            .role(accesskit::Role::Group)
            .aria_label(self.t("切换终端", "Switch terminal"))
            .occlude()
            .flex()
            .flex_wrap()
            .w(px(width))
            .p(px(6.))
            .rounded(px(19.))
            .bg(color(ColorRole::SURFACE_CONTAINER))
            .shadow_lg()
            .border_1()
            .border_color(theme::tokens().border)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.dismiss_terminal_switcher(cx);
            }));
        for index in 0..=count {
            let choice = self.terminals.choices.get(index);
            let selected = choice.is_some_and(|(value, _)| self.terminal_selected(value));
            let hovered = self.terminals.hovered == Some(index);
            let size = if hovered && !self.assets.reduced_motion {
                37.
            } else {
                32.
            };
            let (name, image) = if let Some((value, path)) = choice {
                let image = path
                    .as_deref()
                    .and_then(|p| self.application_icon(p, size))
                    .map(|image| probe(("terminal-quick-icon", index), image))
                    .unwrap_or_else(|| icon("terminal").size(px(size * 0.78)).into_any_element());
                (label(value), image)
            } else {
                (
                    self.t("添加终端", "Add terminal"),
                    icon("add").size(px(22.)).into_any_element(),
                )
            };
            let value = choice.map(|(value, _)| value.clone());
            let item = div()
                .id(("terminal-tile", index))
                .relative()
                .size(px(48.))
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |tile| {
                    tile.child(
                        div()
                            .absolute()
                            .size(px(44.))
                            .rounded(px(13.))
                            .bg(color(ColorRole::PRIMARY).opacity(0.12)),
                    )
                })
                .child(
                    MaterialButton::new(("terminal-quick", index))
                        .variant(ButtonVariant::Text)
                        .min_w_0()
                        .size(px(44.))
                        .p_0()
                        .rounded(px(13.))
                        .accessibility_label(name.clone())
                        .toggle(choice.is_some())
                        .selected(selected)
                        .child(image)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dismiss_terminal_switcher(cx);
                            if let Some(value) = &value {
                                if !this.terminal_selected(value) {
                                    this.select_terminal_option(value, false, cx);
                                }
                            } else {
                                this.choose_terminal_application(cx);
                            }
                        }))
                        .map(|button| probe(("terminal-quick", index), button)),
                )
                .child(
                    div()
                        .id(("terminal-hover", index))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .on_hover(cx.listener(move |this, entered: &bool, _, cx| {
                            if *entered {
                                this.terminals.hovered = Some(index);
                            } else if this.terminals.hovered == Some(index) {
                                this.terminals.hovered = None;
                            }
                            cx.notify();
                        })),
                )
                .when(selected, |item| {
                    item.child(
                        div()
                            .absolute()
                            .bottom(px(3.))
                            .size(px(4.))
                            .rounded_full()
                            .bg(color(ColorRole::PRIMARY)),
                    )
                });
            row = row.child(
                MaterialTooltip::plain(("terminal-quick-hint", index), name)
                    .placement(gpui_kit::base::Placement::Bottom)
                    .show_delay(Duration::from_millis(320))
                    .hide_delay(Duration::ZERO)
                    .trigger(item),
            );
        }
        deferred(
            anchored()
                .offset(point(
                    (Self::toolbar_icon_width() - px(width)) * 0.5,
                    px(8.),
                ))
                .snap_to_window_with_margin(px(8.))
                .child(probe("terminal-switcher", row)),
        )
        .into_any_element()
    }
}
