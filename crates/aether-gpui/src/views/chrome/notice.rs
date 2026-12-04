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
}

pub(crate) fn remaining(deadline: Instant, now: Instant) -> f32 {
    (deadline.saturating_duration_since(now).as_secs_f32() / LIFETIME.as_secs_f32()).min(1.)
}

impl Explorer {
    pub(crate) fn show_notice(&mut self, message: String, cx: &mut Context<Self>) {
        self.notice.serial = self.notice.serial.wrapping_add(1);
        let deadline = Instant::now() + LIFETIME;
        self.notice.current = Some(Notice {
            message: crate::i18n::tr(&message),
            deadline,
            serial: self.notice.serial,
            action: None,
        });
        // Replacing the owned task cancels the previous notice's timeout.
        self.notice.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(deadline.saturating_duration_since(Instant::now()))
                .await;
            let _ = this.update(cx, |this, cx| this.dismiss_notice(cx));
        }));
        cx.notify();
    }

    pub(crate) fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.notice.current = None;
        self.notice.timer = None;
        cx.notify();
    }

    pub(crate) fn render_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let notice = self.notice.current.as_ref()?;
        let (deadline, serial) = (notice.deadline, notice.serial);
        let label = self.t("提示将在 3 秒后关闭", "Notification closes after 3 seconds");
        let close = self.t("关闭提示", "Dismiss notification");
        Some(probe(
            "notice-toast",
            Toast::new("notice-toast")
                .transition_status(ToastTransitionStatus::Present)
                .absolute()
                .right(px(16.))
                .bottom(px(16.))
                .w(px(360.))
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
                    icon("check_circle")
                        .size(px(20.))
                        .color(color(ColorRole::PRIMARY)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_ellipsis()
                        .child(notice.message.clone()),
                )
                .when_some(notice.action.clone(), |toast, action| {
                    let label = if matches!(action, NoticeAction::ShowResult(_)) {
                        self.t("显示目标", "Show destination")
                    } else {
                        self.t("查看详情", "View details")
                    };
                    toast.child(probe(
                        "notice-action",
                        IconButton::new("notice-action", icon("folder_open"), label)
                            .button_size(ButtonSize::ExtraSmall)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_notice_action(action.clone(), window, cx)
                            })),
                    ))
                })
                .child(
                    div()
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
                                        .value(Some(remaining(deadline, Instant::now())))
                                        .wavy()
                                        .thickness(px(4.))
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
                                    IconButton::new("dismiss-notice", icon("close"), close)
                                        .button_size(ButtonSize::ExtraSmall)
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
