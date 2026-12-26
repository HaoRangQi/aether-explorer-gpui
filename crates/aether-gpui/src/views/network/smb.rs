use crate::{
    app::{Dialog, Explorer},
    state::{Page, Tab},
    views::dialogs::RemoteEditor,
};
use aether_core::{Location, remote::RemoteConnection, secrets::SecretChange};
use gpui_kit::*;

impl Explorer {
    pub(crate) fn reconnect_smb(
        &mut self,
        connection: RemoteConnection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_dialog(Dialog::Remote, window, cx);
        self.edit_remote(connection.clone(), window, cx);
        if self.dialog_error.is_none() {
            self.connect_smb(connection, window, cx);
        }
    }

    pub(super) fn connect_smb(
        &mut self,
        connection: RemoteConnection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (generation, cancel) = self
            .remote_draft
            .begin(crate::state::remotes::RemoteWork::Save);
        let password = self.input("password", cx);
        self.form["password"].update(cx, |input, cx| input.set_value("", window, cx));
        let service = self.services.remote.clone();
        self.dialog_busy = true;
        self.smb_connecting = true;
        self.dialog_error = None;
        self.job(
            move || {
                let paths = aether_platform::smb::mount(&connection, &password, &cancel)
                    .map_err(crate::i18n::UiError::from)?;
                cancel.check().map_err(crate::i18n::UiError::from)?;
                // 凭据由系统 NetAuth/钥匙串负责，配置只保存地址和用户名。
                let saved = service
                    .save(connection, SecretChange::Keep)
                    .map_err(crate::i18n::UiError::from);
                Ok((paths, saved))
            },
            move |this, result, cx| {
                if !this.remote_draft.accepts(generation) || this.dialog != Some(Dialog::Remote) {
                    return;
                }
                this.dialog_busy = false;
                this.remote_draft.work = None;
                this.smb_connecting = false;
                match result {
                    Ok((paths, saved)) => {
                        match saved {
                            Ok(config) => {
                                this.remote_connections.retain(|old| old.id != config.id);
                                this.remote_connections.push(config);
                                this.sort_connections();
                                this.notify_connection_change(cx);
                            }
                            Err(error) => this.error = Some(error.message()),
                        }
                        let mut paths = paths.into_iter();
                        if let Some(first) = paths.next() {
                            this.remote_editor = RemoteEditor::New;
                            this.page = Page::Files;
                            this.path_editing = false;
                            this.preview_attachment = None;
                            this.native_preview = None;
                            this.preview_generation += 1;
                            this.preview_text = None;
                            this.tab_mut().navigate(Location::Local(first), true);
                            for path in paths {
                                this.tabs.push(Tab::new(Location::Local(path)));
                            }
                            this.dialog = None;
                            this.load_active(cx);
                            this.show_notice(this.t("SMB 共享已连接", "SMB share connected"), cx);
                        }
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
                cx.notify();
            },
            cx,
        );
        cx.notify();
    }
}
