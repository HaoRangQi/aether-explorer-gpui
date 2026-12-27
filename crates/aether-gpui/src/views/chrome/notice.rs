use crate::{app::Explorer, ui_test::probe, views::icon};
use gpui_kit::{
    base::{Toast, ToastTransitionStatus},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub(crate) enum NoticeAction {
    ShowResult(Arc<aether_core::OperationResult>),
    History,
    PermissionSettings,
}

const LIFETIME: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(crate) struct NoticeState {
    pub(crate) current: Option<Notice>,
    serial: usize,
    timer: Option<Task<()>>,
}

pub(crate) struct Notice {
    pub(crate) message: String,
    pub(crate) deadline: Instant,
    serial: usize,
    pub(crate) action: Option<NoticeAction>,
    paused_remaining: Option<Duration>,
    pub(crate) failure: Option<String>,
}

pub(crate) fn remaining(deadline: Instant, now: Instant) -> f32 {
    (deadline.saturating_duration_since(now).as_secs_f32() / LIFETIME.as_secs_f32()).min(1.)
}

impl Explorer {
    pub(crate) fn show_notice(&mut self, message: String, cx: &mut Context<Self>) {
        self.show_notice_with_action(message, None, cx);
    }

    pub(crate) fn show_notice_with_action(
        &mut self,
        message: String,
        action: Option<NoticeAction>,
        cx: &mut Context<Self>,
    ) {
        self.notice.serial = self.notice.serial.wrapping_add(1);
        let deadline = Instant::now() + LIFETIME;
        self.notice.current = Some(Notice {
            message: crate::i18n::tr(&message),
            deadline,
            serial: self.notice.serial,
            action,
            paused_remaining: None,
            failure: None,
        });
        self.arm_notice_timer(cx);
        cx.notify();
    }

    fn arm_notice_timer(&mut self, cx: &mut Context<Self>) {
        self.notice.timer = None;
        let Some(notice) = self
            .notice
            .current
            .as_ref()
            .filter(|notice| notice.paused_remaining.is_none())
        else {
            return;
        };
        let (deadline, serial) = (notice.deadline, notice.serial);
        self.notice.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(deadline.saturating_duration_since(Instant::now()))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.notice.current.as_ref().is_some_and(|notice| {
                    notice.serial == serial && notice.paused_remaining.is_none()
                }) {
                    this.dismiss_notice(cx);
                }
            });
        }));
    }

    fn hover_notice_close(&mut self, hovered: bool, cx: &mut Context<Self>) {
        let Some(notice) = self.notice.current.as_mut() else {
            return;
        };
        if hovered {
            notice
                .paused_remaining
                .get_or_insert_with(|| notice.deadline.saturating_duration_since(Instant::now()));
            self.notice.timer = None;
        } else if let Some(remaining) = notice.paused_remaining.take() {
            notice.deadline = Instant::now() + remaining;
            self.notice.serial = self.notice.serial.wrapping_add(1);
            notice.serial = self.notice.serial;
            self.arm_notice_timer(cx);
        }
        cx.notify();
    }

    pub(crate) fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.notice.current = None;
        self.notice.timer = None;
        cx.notify();
    }

    pub(crate) fn render_notice(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let notice = self.notice.current.as_ref()?;
        let entrance = crate::views::motion::Entrance::sample(
            "notice-entrance",
            self.assets.reduced_motion,
            window,
            cx,
        );
        let (deadline, serial) = (notice.deadline, notice.serial);
        let paused_remaining = notice.paused_remaining;
        let label = self.t("提示将在 3 秒后关闭", "Notification closes after 3 seconds");
        let close = self.t("关闭提示", "Dismiss notification");
        Some(probe(
            "notice-toast",
            Toast::new("notice-toast")
                .transition_status(ToastTransitionStatus::Present)
                .absolute()
                .right(px(16.))
                .bottom(px(16.) - entrance.offset(8.))
                .opacity(entrance.opacity())
                .w(px(if notice.action.is_some() { 468. } else { 360. }))
                .max_w_full()
                .h(px(64.))
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .rounded(px(16.))
                .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
                .text_color(color(ColorRole::ON_SURFACE))
                .shadow_sm()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    icon(if notice.failure.is_some() {
                        "error"
                    } else {
                        "check_circle"
                    })
                    .size(px(20.))
                    .color(color(if notice.failure.is_some() {
                        ColorRole::ERROR
                    } else {
                        ColorRole::PRIMARY
                    })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_ellipsis().child(notice.message.clone()))
                        .when_some(notice.failure.as_ref(), |body, failure| {
                            body.child(
                                div()
                                    .text_ellipsis()
                                    .text_color(color(ColorRole::ERROR))
                                    .child(failure.clone()),
                            )
                        }),
                )
                .when_some(notice.action.clone(), |toast, action| {
                    let (symbol, label) = match action {
                        NoticeAction::ShowResult(_) => {
                            ("folder_open", self.t("显示目标", "Show destination"))
                        }
                        NoticeAction::PermissionSettings => (
                            "settings",
                            self.t("打开权限设置", "Open permission settings"),
                        ),
                        NoticeAction::History => ("history", self.t("操作历史", "History")),
                    };
                    toast.child(probe(
                        "notice-action",
                        MaterialButton::new("notice-action")
                            .variant(ButtonVariant::Text)
                            .icon(icon(symbol))
                            .flex_shrink_0()
                            .button_size(ButtonSize::Small)
                            .accessibility_label(label.clone())
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_notice_action(action.clone(), window, cx)
                            })),
                    ))
                })
                .child(
                    div()
                        .id("notice-close-area")
                        .relative()
                        .size(px(48.))
                        .flex_shrink_0()
                        .child(div().size_full().with_animation(
                            ("notice-clock", serial),
                            Animation::new(LIFETIME).with_max_fps(30.),
                            move |slot, _| {
                                slot.child(probe(
                                    "notice-progress",
                                    CircularProgress::new(("notice-ring", serial), label.clone())
                                        .value(Some(
                                            paused_remaining
                                                .map(|remaining| {
                                                    remaining.as_secs_f32() / LIFETIME.as_secs_f32()
                                                })
                                                .unwrap_or_else(|| {
                                                    remaining(deadline, Instant::now())
                                                }),
                                        ))
                                        .wavy()
                                        .thickness(px(2.))
                                        .size(48.),
                                ))
                            },
                        ))
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(probe(
                                    "dismiss-notice",
                                    MaterialButton::from(
                                        IconButton::new(
                                            ("dismiss-notice", serial),
                                            icon("close"),
                                            close,
                                        )
                                        .button_size(ButtonSize::ExtraSmall),
                                    )
                                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                        this.hover_notice_close(*hovered, cx)
                                    }))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.dismiss_notice(cx)),
                                    ),
                                )),
                        ),
                ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;

    #[test]
    fn countdown_uses_the_three_second_deadline_and_clamps_at_expiry() {
        let start = Instant::now();
        let deadline = start + LIFETIME;
        assert_eq!(remaining(deadline, start), 1.);
        assert_eq!(
            remaining(deadline, start + Duration::from_millis(1500)),
            0.5
        );
        assert_eq!(remaining(deadline, deadline), 0.);
        assert_eq!(remaining(deadline, deadline + Duration::from_secs(1)), 0.);
    }
}
