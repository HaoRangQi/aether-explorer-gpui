use super::*;

impl Explorer {
    pub(super) fn press_new_tab(&mut self, event: &MouseDownEvent) {
        if event.button == MouseButton::Left && event.click_count >= 2 {
            // 第二次按下即取消首击；按住第二击超过时限也不会多开标签。
            self.tab_ui.new_tab_generation += 1;
        }
    }

    pub(super) fn click_new_tab(
        &mut self,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tab_ui.new_tab_generation += 1;
        let generation = self.tab_ui.new_tab_generation;
        if self.dialog.is_some() {
            return;
        }
        if event.is_keyboard() {
            self.new_default_tab(window, cx);
            return;
        }
        match event.click_count() {
            2 => window.dispatch_action(Box::new(crate::app::NewWindow), cx),
            3.. => {}
            _ => {
                let interval = native::double_click_interval();
                let handle = Window::window_handle(window);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(interval).await;
                    let _ = handle.update(cx, |_, window, cx| {
                        let _ = this.update(cx, |this, cx| {
                            if this.tab_ui.new_tab_generation == generation {
                                this.new_default_tab(window, cx);
                            }
                        });
                    });
                })
                .detach();
            }
        }
    }
}
