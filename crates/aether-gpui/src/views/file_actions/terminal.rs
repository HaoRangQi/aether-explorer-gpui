use super::*;
use aether_platform::terminal::{self, ExtensionAction};

impl Explorer {
    pub(super) fn open_configured_terminal(
        &mut self,
        target: FileActionTarget,
        cx: &mut Context<Self>,
    ) {
        let selection = (target == FileActionTarget::Selection)
            .then(|| self.selected().first().map(|entry| entry.path.clone()))
            .flatten();
        let current = self.local_directory().or_else(|| {
            selection
                .as_deref()
                .and_then(|path| path.parent())
                .map(|p| p.to_owned())
        });
        let Some(current) = current else {
            return;
        };
        let directory = selection
            .as_deref()
            .map(|path| {
                if path.is_dir() {
                    path
                } else {
                    path.parent().unwrap_or(&current)
                }
            })
            .unwrap_or(&current);
        let commands = match terminal::startup_commands_with_display(&self.settings, directory) {
            Ok(commands) => commands,
            Err(error) => {
                self.error = Some(crate::i18n::terminal_error(&error));
                return;
            }
        };
        let action = ExtensionAction {
            id: "terminal-open".into(),
            label: self.t("在终端中打开", "Open in Terminal"),
            enabled: true,
            action_type: "terminal".into(),
            terminal_app: self.settings.string("terminalApp").into(),
            terminal_args: commands.execution,
            terminal_display_args: commands.display,
            command: String::new(),
            url_template: String::new(),
            working_directory: "selection".into(),
            confirm_execution: false,
            pending_review: false,
        };
        match terminal::prepare_extension(&action, selection.as_deref(), &current) {
            Ok(plan) => {
                self.extension.plan = Some(plan);
                self.execute_extension(cx);
            }
            Err(error) => self.error = Some(crate::i18n::terminal_error(&error)),
        }
    }
}
