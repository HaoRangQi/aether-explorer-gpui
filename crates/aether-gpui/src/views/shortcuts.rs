//! App aliases and the file-command focus boundary. Text inputs retain their
//! own copy/cut/paste, selection, deletion and navigation bindings.
use crate::{app::*, state::Page, views::shortcut_rules};
use aether_core::{Settings, settings::shortcuts::Shortcut};
use gpui_kit::{prelude::*, *};

actions!(
    aether,
    [DuplicateFiles, CopySelectedPaths, ShowPluginWorkbench]
);
mod bindings;
pub(crate) use bindings::apply as apply_settings;

pub fn register(cx: &mut App) {
    bindings::register(cx);
}

/// 设置、使用指南和菜单从同一份有效绑定生成提示，菜单只取首项。
pub(super) fn labels(
    command: &Shortcut,
    settings: &Settings,
    os: OperatingSystem,
) -> impl Iterator<Item = String> {
    command
        .keys(settings)
        .into_iter()
        .map(move |raw| match raw.as_str() {
            "enter" if os == OperatingSystem::Mac => "↩".into(),
            "enter" => "Enter".into(),
            "space" => "Space".into(),
            key if key
                .strip_prefix('f')
                .is_some_and(|n| n.parse::<u8>().is_ok()) =>
            {
                key.to_ascii_uppercase()
            }
            _ => Keystroke::parse_with_os(&raw, os)
                .map(|key| key.display(os).to_string())
                .unwrap_or(raw),
        })
}

impl Explorer {
    pub fn navigation_shortcuts_allowed(&self, window: &Window, cx: &App) -> bool {
        self.page == Page::Files
            && !self.terminals.is_open()
            && !self.plugin_workbench.result_open
            && !self.plugin_workbench.commands_open
            && self.dialog.is_none()
            && !self.path_input.focus_handle(cx).is_focused(window)
            && !self.search_input.focus_handle(cx).is_focused(window)
    }

    pub fn file_shortcuts_allowed(&self, window: &Window) -> bool {
        shortcut_rules::file_commands_allowed(
            self.page == Page::Files
                && !self.terminals.is_open()
                && !self.plugin_workbench.result_open
                && !self.plugin_workbench.commands_open,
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
        self.insert_tab(crate::state::Tab::new(self.default_location()), window, cx);
        if self.settings.string("defaultHomePath") == "aether://home" {
            self.show_home(window, cx);
        } else {
            self.focus.focus(window, cx);
        }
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
                self.close_tab(window, cx);
            }
        }
    }
}
