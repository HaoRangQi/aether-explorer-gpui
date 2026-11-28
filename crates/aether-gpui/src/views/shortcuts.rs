//! App aliases and the file-command focus boundary. Text inputs retain their
//! own copy/cut/paste, selection, deletion and navigation bindings.
use crate::{app::*, state::Page, views::shortcut_rules};
use gpui_kit::{prelude::*, *};

actions!(aether, [DuplicateFiles, CopySelectedPaths]);

pub fn register(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-t", NewTab, Some("Explorer")),
        KeyBinding::new("cmd-down", OpenSelection, Some("FilePane")),
        KeyBinding::new("delete", TrashFiles, Some("FilePane")),
        KeyBinding::new("cmd-d", DuplicateFiles, Some("FilePane")),
        KeyBinding::new("cmd-shift-c", CopySelectedPaths, Some("FilePane")),
        KeyBinding::new("f5", Refresh, Some("Explorer")),
    ]);
}

impl Explorer {
    pub fn navigation_shortcuts_allowed(&self, window: &Window, cx: &App) -> bool {
        self.page == Page::Files
            && self.dialog.is_none()
            && !self.path_input.focus_handle(cx).is_focused(window)
            && !self.search_input.focus_handle(cx).is_focused(window)
    }

    pub fn file_shortcuts_allowed(&self, window: &Window) -> bool {
        shortcut_rules::file_commands_allowed(
            self.page == Page::Files,
            self.dialog.is_some(),
            self.focus.is_focused(window),
            self.workspace_focus.is_focused(window),
        )
    }

    pub fn new_default_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        self.path_editing = false;
        self.new_tab(self.default_location(), window, cx);
        self.focus.focus(window, cx);
    }

    pub fn request_close_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use shortcut_rules::CloseRequest;
        match shortcut_rules::close_request(
            self.dialog.is_some(),
            self.settings_saving
                || self.settings_dirty
                || crate::views::native::active_tasks(&self.services),
            self.tabs.len(),
        ) {
            CloseRequest::DismissDialog => self.close_dialog(window, cx),
            CloseRequest::ConfirmQuit => {
                self.dialog = Some(Dialog::QuitConfirm);
                cx.notify();
            }
            CloseRequest::CloseTab => {
                self.path_editing = false;
                if self.tabs.len() == 1 {
                    self.close_tab(window, cx);
                } else {
                    self.tabs.remove(self.active_tab);
                    self.active_tab = self.active_tab.min(self.tabs.len() - 1);
                    self.activate_tab(self.active_tab, window, cx);
                }
            }
        }
    }
}
