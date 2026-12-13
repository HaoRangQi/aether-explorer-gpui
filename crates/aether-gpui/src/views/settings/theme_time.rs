use super::*;
use std::rc::Rc;

impl Explorer {
    pub(super) fn setting_time_action(
        &self,
        key: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let value = self.settings.string(key);
        MaterialButton::new(format!("settings-edit-{key}"))
            .variant(ButtonVariant::Outlined)
            .tone(ButtonTone::Neutral)
            .icon(icon("schedule"))
            .child(format!("{}  {value}", tr(label)))
            .accessibility_label(format!("{} {value}", tr(label)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_preference_edit(PreferenceEdit::Time { key, label }, window, cx)
            }))
            .map(|button| crate::ui_test::probe(format!("settings-edit-{key}"), button))
            .map(|button| self.setting_anchor(key, button))
            .into_any_element()
    }

    pub(super) fn open_theme_time(
        &mut self,
        key: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Ok(time) = self.settings.string(key).parse() else {
            self.error = Some(self.t("无法读取主题切换时间", "Unable to read the theme schedule"));
            cx.notify();
            return;
        };
        let labels = TimePickerLabels {
            select_title: tr(label).into(),
            enter_title: tr(label).into(),
            hour: self.t("小时", "Hour").into(),
            minute: self.t("分钟", "Minute").into(),
            am: self.t("上午", "AM").into(),
            pm: self.t("下午", "PM").into(),
            confirm: self.t("保存", "Save").into(),
            cancel: self.t("取消", "Cancel").into(),
            switch_to_input: self.t("键盘输入时间", "Enter time with keyboard").into(),
            switch_to_dial: self.t("表盘选择时间", "Choose time on clock").into(),
            number: Rc::new(|n| n.to_string().into()),
            two_digits: Rc::new(|n| format!("{n:02}").into()),
            separator: ":".into(),
        };
        self.settings_search.theme_time = Some(cx.new(|cx| {
            TimePickerState::new(labels, time, window, cx).format(
                TimeFormat::TwentyFourHour,
                window,
                cx,
            )
        }));
        self.show_dialog(
            Dialog::Preference(PreferenceEdit::Time { key, label }),
            window,
            cx,
        );
    }

    pub(crate) fn render_theme_time_picker(
        &self,
        key: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(picker) = &self.settings_search.theme_time else {
            return div().into_any_element();
        };
        let save = cx.entity().downgrade();
        let cancel = cx.entity().downgrade();
        let dismiss = cx.entity().downgrade();
        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(crate::ui_test::probe(
                "theme-time-picker",
                TimePicker::new("theme-time", picker)
                    .on_confirm(move |time, window, cx| {
                        let value = format!("{:02}:{:02}", time.hour(), time.minute());
                        let _ = save
                            .update(cx, |this, cx| this.save_theme_time(key, value, window, cx));
                    })
                    .on_cancel(move |window, cx| {
                        let _ = cancel.update(cx, |this, cx| this.close_dialog(window, cx));
                    }),
            ))
            .when_some(self.dialog_error.clone(), |view, error| {
                view.child(crate::ui_test::probe(
                    "dialog-error",
                    div()
                        .text_size(theme::text_size(13.))
                        .text_color(color(ColorRole::ERROR))
                        .child(error),
                ))
            });
        MaterialDialog::new("theme-time-dialog")
            .label(tr(label))
            .width(376.)
            .initial_focus(picker.read(cx).dial_focus())
            .modal(true)
            .dismiss_on_scrim(false)
            .on_dismiss(move |window, cx| {
                let _ = dismiss.update(cx, |this, cx| this.close_dialog(window, cx));
            })
            .content(content)
            .into_any_element()
    }

    pub(super) fn save_theme_time(
        &mut self,
        key: &'static str,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings.string(key) == value {
            self.close_dialog(window, cx);
            return;
        }
        if let Err(error) = self.settings.clone().set(key, value.clone().into()) {
            self.dialog_error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        self.set_setting(key, value.into(), cx);
        self.close_dialog(window, cx);
    }
}
