use crate::{
    app::{Dialog, Explorer},
    state::transfer_target::TargetCandidate,
};
use aether_core::{Location, ObjectIdentity, Store, file_trays::FileTray};
use gpui_kit::*;
use std::collections::{HashMap, HashSet};

fn read_trays(
    store: &Store,
) -> Result<(Vec<FileTray>, HashMap<String, aether_core::AppError>), crate::i18n::UiError> {
    let trays = store
        .list_file_trays()
        .map_err(crate::i18n::UiError::from)?;
    let mut issues = HashMap::new();
    // 文件系统检查在数据库快照读取之后进行，不持有 Store 锁。
    for item in trays.iter().flat_map(|tray| &tray.items) {
        let result = match &item.location {
            Location::Local(path) => ObjectIdentity::read(path).and_then(|actual| {
                if actual.same_object(&item.identity) {
                    Ok(())
                } else {
                    Err(aether_core::AppError::new(
                        aether_core::AppErrorKind::Conflict,
                        "文件已变化，请移出后重新加入 / Item changed; remove and add again",
                    ))
                }
            }),
            _ => Err(aether_core::AppError::new(
                aether_core::AppErrorKind::Unsupported,
                "Only local file references are supported",
            )),
        };
        if let Err(error) = result {
            issues.insert(item.id.clone(), error);
        }
    }
    Ok((trays, issues))
}

enum TrayChange {
    Refresh,
    Focus(String),
    Collected(String),
}

impl Explorer {
    pub(crate) fn open_file_trays(
        &mut self,
        collecting: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let sources = if collecting {
            let selected = self.selected();
            if selected.is_empty()
                || selected.iter().any(|entry| {
                    !matches!(entry.key.0, Location::Local(_))
                        || !entry.capabilities.copy
                        || entry.identity.is_none()
                })
            {
                return;
            }
            Some(
                selected
                    .into_iter()
                    .map(|entry| (entry.path, entry.identity.unwrap()))
                    .collect(),
            )
        } else {
            None
        };
        self.file_trays.open(sources, self.local_directory());
        self.show_dialog(Dialog::FileTrays, window, cx);
        self.form["tray-name"].update(cx, |input, cx| input.set_value("", window, cx));
        self.refresh_file_trays(cx);
    }

    pub(crate) fn refresh_file_trays(&mut self, cx: &mut Context<Self>) {
        if self.dialog != Some(Dialog::FileTrays) {
            return;
        }
        self.file_trays.generation = self.file_trays.generation.wrapping_add(1);
        let generation = self.file_trays.generation;
        self.file_trays.loading = true;
        let store = self.services.store.clone();
        self.job(
            move || read_trays(&store),
            move |this, result, _| {
                if this.dialog != Some(Dialog::FileTrays)
                    || this.file_trays.generation != generation
                {
                    return;
                }
                this.file_trays.loading = false;
                match result {
                    Ok((trays, issues)) => this.file_trays.accept(
                        trays,
                        issues
                            .into_iter()
                            .map(|(id, error)| (id, crate::i18n::app_error(&error)))
                            .collect(),
                    ),
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }

    fn change_file_trays(
        &mut self,
        change: impl FnOnce(&Store) -> aether_core::Result<TrayChange> + Send + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy {
            return;
        }
        self.dialog_busy = true;
        self.dialog_error = None;
        let store = self.services.store.clone();
        let events = self.services.tray_events.clone();
        let handle = window.window_handle();
        self.job(
            move || {
                let focused = change(&store).map_err(crate::i18n::UiError::from)?;
                let _ = events.send(());
                Ok(focused)
            },
            move |this, result, cx| {
                this.dialog_busy = false;
                let saved = result.is_ok();
                match result {
                    Ok(change) => {
                        this.file_trays.collected = matches!(change, TrayChange::Collected(_));
                        if this.file_trays.collected {
                            this.file_trays.collecting = None;
                            this.file_trays.selected.clear();
                        }
                        if let TrayChange::Focus(id) | TrayChange::Collected(id) = change {
                            this.file_trays.focus_tray(id.clone());
                            this.file_trays.selected.insert(id);
                        }
                        this.file_trays.renaming = false;
                        this.file_trays.creating = false;
                        this.file_trays.destructive = None;
                        this.refresh_file_trays(cx);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
                if saved {
                    let _ = handle.update(cx, |_, window, cx| {
                        // 保存后输入框或确认按钮会消失，焦点交回仍在树上的弹窗正文。
                        this.tray_focus.focus(window, cx);
                        this.form["tray-name"]
                            .update(cx, |input, cx| input.set_value("", window, cx));
                    });
                }
            },
            cx,
        );
    }

    pub(crate) fn save_file_tray_name(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.file_trays.loading {
            return;
        }
        if self.file_trays.first_collection() {
            return self.add_selection_to_tray(window, cx);
        }
        if !self.file_trays.creating && !self.file_trays.renaming {
            return;
        }
        let name = self.input("tray-name", cx);
        let renaming = self.file_trays.renaming;
        let focused = self.file_trays.focused.clone();
        self.change_file_trays(
            move |store| {
                if renaming {
                    let id = focused
                        .ok_or_else(|| aether_core::AppError::internal("No tray selected"))?;
                    store.rename_file_tray(&id, &name)?;
                    Ok(TrayChange::Focus(id))
                } else {
                    Ok(TrayChange::Focus(store.create_file_tray(&name)?.id))
                }
            },
            window,
            cx,
        );
    }

    pub(crate) fn edit_file_tray_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tray) = self.file_trays.focused_tray() else {
            return;
        };
        let name = tray.name.clone();
        self.file_trays.creating = false;
        self.file_trays.renaming = true;
        self.file_trays.destructive = None;
        self.form["tray-name"].update(cx, |input, cx| input.set_value(name, window, cx));
        self.form["tray-name"].focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    pub(crate) fn add_selection_to_tray(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.file_trays.can_collect() {
            return;
        }
        let id = self.file_trays.focused.clone();
        let mut name = self.input("tray-name", cx);
        if name.trim().is_empty() {
            name = self.t("我的暂存区", "My tray");
        }
        let Some(sources) = self.file_trays.collecting.clone() else {
            return;
        };
        self.change_file_trays(
            move |store| {
                let id = if let Some(id) = id {
                    store.add_file_tray_items(&id, &sources)?;
                    id
                } else {
                    store.create_file_tray_with_items(&name, &sources)?
                };
                Ok(TrayChange::Collected(id))
            },
            window,
            cx,
        );
    }

    pub(crate) fn remove_tray_item(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        self.change_file_trays(
            move |store| {
                store.remove_file_tray_item(&id)?;
                Ok(TrayChange::Refresh)
            },
            window,
            cx,
        );
    }

    pub(crate) fn confirm_clear_tray(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(id) = self.file_trays.focused.clone() else {
            return;
        };
        let Some(delete) = self.file_trays.destructive else {
            return;
        };
        self.change_file_trays(
            move |store| {
                if delete {
                    store.delete_file_tray(&id)?;
                } else {
                    store.clear_file_tray(&id)?;
                }
                Ok(TrayChange::Refresh)
            },
            window,
            cx,
        );
    }

    pub(crate) fn start_file_tray_transfer(
        &mut self,
        moving: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy || !self.file_trays.can_transfer() {
            return;
        }
        let Some(path) = self.file_trays.target.clone() else {
            return;
        };
        let items = self.file_trays.items();
        let mut seen = HashSet::new();
        let sources = items
            .iter()
            .filter_map(|item| match &item.location {
                Location::Local(path) if seen.insert(item.location.stable_key()) => {
                    Some((path.clone(), item.identity.clone()))
                }
                _ => None,
            })
            .collect();
        self.file_trays.close();
        self.begin_transfer_target(sources, moving, Vec::new(), window, cx);
        if let Some(draft) = self.transfer_target.draft.as_mut() {
            draft.tray_items = items;
        }
        self.choose_transfer_target(
            TargetCandidate {
                path,
                identity: None,
                group: "当前目录",
                historical_identity_missing: false,
            },
            cx,
        );
    }
}
