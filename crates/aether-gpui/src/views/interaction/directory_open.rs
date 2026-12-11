use super::*;

fn command_click(modifiers: Modifiers) -> bool {
    modifiers.platform && !modifiers.shift && !modifiers.alt && !modifiers.control
}

impl Explorer {
    pub(crate) fn press_directory_click(&mut self) {
        self.pointer.directory_click_generation =
            self.pointer.directory_click_generation.wrapping_add(1);
    }

    pub(crate) fn press_file_entry(
        &mut self,
        pane_index: usize,
        key: EntryKey,
        directory: bool,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // 第二击按下即取消首击，即使第二击长按也不会多开标签。
        self.press_directory_click();
        if directory && command_click(event.modifiers) {
            self.activate_file_pane(pane_index, window, cx);
            self.focus.focus(window, cx);
        } else if !event.modifiers.platform && !event.modifiers.shift {
            self.activate_file_pane(pane_index, window, cx);
            let pane = &mut self.tab_mut().panes[pane_index];
            pane.selection.focused = Some(key.clone());
            pane.selection.anchor = Some(key);
            self.focus.focus(window, cx);
            cx.notify();
        } else {
            self.select_entry(
                pane_index,
                key,
                event.modifiers.platform,
                event.modifiers.shift,
                window,
                cx,
            );
        }
    }

    pub(crate) fn click_directory(
        &mut self,
        location: Location,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.is_keyboard() || !command_click(event.modifiers()) {
            return false;
        }
        self.press_directory_click();
        if self.dialog.is_some() {
            return true;
        }
        match event.click_count() {
            2 => {
                if let Err(error) =
                    crate::app::open_window(self.services.clone(), self.paths.clone(), location, cx)
                {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            3.. => {}
            _ => {
                let generation = self.pointer.directory_click_generation;
                let source_tab = self.tab().id;
                let source_pane = self.tab().pane().id;
                let source_location = self.tab().pane().location.clone();
                let source_page = self.page;
                let handle = Window::window_handle(window);
                let interval = aether_platform::window_drag::double_click_interval();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(interval).await;
                    let _ = handle.update(cx, |_, window, cx| {
                        let _ = this.update(cx, |this, cx| {
                            if this.pointer.directory_click_generation == generation
                                && this.dialog.is_none()
                                && this.page == source_page
                                && this.tab().id == source_tab
                                && this.tab().pane().id == source_pane
                                && this.tab().pane().location == source_location
                            {
                                this.new_tab(location, window, cx);
                                this.focus.focus(window, cx);
                            }
                        });
                    });
                })
                .detach();
            }
        }
        true
    }
}
