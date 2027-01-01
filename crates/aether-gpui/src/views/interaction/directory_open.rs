use super::*;

fn command_click(modifiers: Modifiers, cx: &App) -> bool {
    modifiers.secondary(cx) && modifiers.number_of_modifiers() == 1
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
        if directory && command_click(event.modifiers, cx) {
            self.activate_file_pane(pane_index, window, cx);
            self.focus.focus(window, cx);
        } else if self.settings.bool("listCheckboxes") {
            self.point_file_entry(pane_index, key, window, cx);
        } else {
            self.select_entry(
                pane_index,
                key,
                event.modifiers.secondary(cx),
                event.modifiers.shift,
                window,
                cx,
            );
        }
    }

    fn point_file_entry(
        &mut self,
        index: usize,
        key: EntryKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_file_pane(index, window, cx);
        let pane = self.tab_mut().pane_mut();
        pane.tree.focus = None;
        pane.selection.point(key);
        self.focus.focus(window, cx);
        self.load_preview(window, cx);
        cx.notify();
    }

    pub(crate) fn context_file_entry(
        &mut self,
        index: usize,
        key: EntryKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_file_pane(index, window, cx);
        self.pointer.context_target = crate::views::file_actions::FileActionTarget::Selection;
        if !self.tab().pane().selection.selected.contains(&key) {
            if self.settings.bool("listCheckboxes") {
                // 在勾选范围外打开菜单时，旧批次不能成为本次菜单的操作对象。
                self.tab_mut().pane_mut().selection.clear();
                self.point_file_entry(index, key, window, cx);
            } else {
                self.select_entry(index, key, false, false, window, cx);
            }
        }
        self.refresh_sidebar_tags(cx);
        if self.settings.bool("useSystemContextMenu") {
            cx.stop_propagation();
            self.native_context_menu(window, cx);
        }
    }

    pub(crate) fn click_directory(
        &mut self,
        location: Location,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.is_keyboard() || !command_click(event.modifiers(), cx) {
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
