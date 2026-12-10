//! Windows 使用与 macOS 同位置的三色按钮，关闭仍经过应用的任务保护。

#[cfg(target_os = "windows")]
use super::*;

const LIGHT_LEFT: f32 = 12.;
const LIGHT_TOP: f32 = 16.;
const LIGHT_SIZE: f32 = 14.;
const LIGHT_GAP: f32 = 6.;
const HIT_WIDTH: f32 = LIGHT_SIZE + LIGHT_GAP;
const HIT_HEIGHT: f32 = 28.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowButton {
    Close,
    Minimize,
    Maximize,
}

impl WindowButton {
    const ALL: [Self; 3] = [Self::Close, Self::Minimize, Self::Maximize];

    fn id(self) -> &'static str {
        match self {
            Self::Close => "window-close",
            Self::Minimize => "window-minimize",
            Self::Maximize => "window-maximize",
        }
    }

    fn fill(self) -> u32 {
        match self {
            Self::Close => 0xff5f57,
            Self::Minimize => 0xfebc2e,
            Self::Maximize => 0x28c840,
        }
    }

    fn glyph(self, maximized: bool) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Minimize => "remove",
            Self::Maximize if maximized => "close_fullscreen",
            Self::Maximize => "open_in_full",
        }
    }

    fn labels(self, maximized: bool) -> (&'static str, &'static str) {
        match self {
            Self::Close => ("关闭窗口", "Close window"),
            Self::Minimize => ("最小化窗口", "Minimize window"),
            Self::Maximize if maximized => ("还原窗口", "Restore window"),
            Self::Maximize => ("最大化窗口", "Maximize window"),
        }
    }
}

#[cfg(target_os = "windows")]
pub(super) fn render(this: &Explorer, window: &mut Window, cx: &Context<Explorer>) -> AnyElement {
    use crate::views::icon;
    use gpui_kit::base::Button;

    let maximized = window.is_maximized();
    div()
        .id("window-controls")
        .group("window-controls")
        .absolute()
        .left(px(LIGHT_LEFT - (HIT_WIDTH - LIGHT_SIZE) / 2.))
        .top(px(LIGHT_TOP - (HIT_HEIGHT - LIGHT_SIZE) / 2.))
        .flex()
        .items_center()
        .children(WindowButton::ALL.into_iter().map(|button| {
            let (zh, en) = button.labels(maximized);
            // Base Button 统一处理 Tab 焦点、Enter/Space 和辅助功能名称。
            Button::new(button.id())
                .accessibility_label(this.t(zh, en))
                .w(px(HIT_WIDTH))
                .h(px(HIT_HEIGHT))
                .flex_shrink_0()
                .rounded(px(6.))
                .border_1()
                .border_color(rgba(0x00000000))
                .cursor_pointer()
                .focus_visible(|style| style.border_color(crate::theme::tokens().active_icon))
                .active(|style| style.opacity(0.65))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.tab_ui.pressed = None;
                        this.tab_ui.suppress_click = false;
                        cx.stop_propagation();
                    }),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    match button {
                        WindowButton::Close => {
                            crate::views::native::request_close_window(this, window, cx);
                        }
                        WindowButton::Minimize => window.minimize_window(),
                        WindowButton::Maximize => {
                            let result = match crate::views::native_handle::view(window) {
                                Some(handle) => unsafe { native::toggle_maximize(handle) },
                                None => Err(aether_core::AppError::new(
                                    aether_core::AppErrorKind::InvalidPath,
                                    "A live window is required",
                                )),
                            };
                            if let Err(error) = result {
                                this.error = Some(crate::i18n::display_error(error));
                                cx.notify();
                            }
                        }
                    }
                }))
                .child(
                    div()
                        .size(px(LIGHT_SIZE))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(button.fill()))
                        .border_1()
                        .border_color(rgba(0x00000020))
                        .child(
                            div()
                                .flex()
                                .opacity(0.)
                                .group_hover("window-controls", |style| style.opacity(1.))
                                .child(
                                    icon(button.glyph(maximized))
                                        .size(px(10.))
                                        .color(rgb(0x353535)),
                                ),
                        ),
                )
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{
        HIT_HEIGHT, HIT_WIDTH, LIGHT_GAP, LIGHT_LEFT, LIGHT_SIZE, LIGHT_TOP, WindowButton,
    };

    #[test]
    fn lights_match_the_native_macos_position() {
        assert_eq!((LIGHT_LEFT, LIGHT_TOP, LIGHT_SIZE), (12., 16., 14.));
        assert_eq!(HIT_WIDTH, LIGHT_SIZE + LIGHT_GAP);
        assert_eq!(LIGHT_LEFT + 2. * HIT_WIDTH + LIGHT_SIZE, 66.);
        assert_eq!(86. - (LIGHT_LEFT + 3. * HIT_WIDTH), 14.);
        assert_eq!(LIGHT_TOP - (HIT_HEIGHT - LIGHT_SIZE) / 2., 9.);
    }

    #[test]
    fn controls_follow_the_macos_order_and_window_actions() {
        assert_eq!(
            WindowButton::ALL,
            [
                WindowButton::Close,
                WindowButton::Minimize,
                WindowButton::Maximize
            ]
        );
        assert_eq!(
            WindowButton::ALL.map(WindowButton::id),
            ["window-close", "window-minimize", "window-maximize"]
        );
        assert_eq!(WindowButton::Close.glyph(false), "close");
        assert_eq!(WindowButton::Minimize.glyph(false), "remove");
        assert_eq!(WindowButton::Maximize.glyph(false), "open_in_full");
        assert_eq!(WindowButton::Maximize.glyph(true), "close_fullscreen");
        assert_eq!(WindowButton::Close.fill(), 0xff5f57);
        assert_eq!(WindowButton::Minimize.fill(), 0xfebc2e);
        assert_eq!(WindowButton::Maximize.fill(), 0x28c840);
    }

    #[test]
    fn maximize_label_tracks_the_restore_action() {
        assert_eq!(
            WindowButton::Close.labels(false),
            ("关闭窗口", "Close window")
        );
        assert_eq!(
            WindowButton::Minimize.labels(false),
            ("最小化窗口", "Minimize window")
        );
        assert_eq!(
            WindowButton::Maximize.labels(false),
            ("最大化窗口", "Maximize window")
        );
        assert_eq!(
            WindowButton::Maximize.labels(true),
            ("还原窗口", "Restore window")
        );
    }
}
