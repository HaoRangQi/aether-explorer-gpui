use crate::{
    app::{Dialog, Explorer},
    state::transfer_target::{TargetCandidate, resolve_path},
};
use aether_core::{
    AppError, AppErrorKind, ConflictStrategy, FileKind, Location, ObjectIdentity,
    operations::{FileOperation, prepare_operation, prepare_transfer},
};
use gpui_kit::{prelude::*, *};
use std::{collections::HashSet, path::Path};

fn directory_identity(path: &Path) -> aether_core::Result<ObjectIdentity> {
    let metadata = std::fs::metadata(path).map_err(|e| AppError::from_io(&e, path))?;
    if !metadata.is_dir() {
        return Err(AppError::new(AppErrorKind::InvalidPath, "目标位置不是文件夹").at(path));
    }
    ObjectIdentity::read_follow(path)
}

impl Explorer {
    pub(crate) fn open_transfer_target(
        &mut self,
        moving: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.selected();
        let sources = selected
            .iter()
            .filter_map(|entry| {
                entry
                    .identity
                    .clone()
                    .map(|identity| (entry.path.clone(), identity))
            })
            .collect::<Vec<_>>();
        if sources.is_empty() || sources.len() != selected.len() {
            return;
        }
        let panes = if self.tab().visible_browsers().len() > 2 && !self.native_workset_layout() {
            self.pane_destinations(self.tab().active_pane(), moving)
                .collect()
        } else {
            Vec::new()
        };
        self.begin_transfer_target(sources, moving, panes, window, cx);
    }

    pub(crate) fn begin_transfer_target(
        &mut self,
        sources: Vec<(std::path::PathBuf, ObjectIdentity)>,
        moving: bool,
        mut candidates: Vec<TargetCandidate>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_dialog(Dialog::TransferTarget, window, cx);
        self.transfer_target.begin(sources, moving);
        self.conflict = ConflictStrategy::Abort;
        self.operation_plan = None;
        self.pending_operation = None;
        self.operation_conflict = false;
        for field in ["transfer-target", "transfer-folder"] {
            self.form[field].update(cx, |input, cx| input.set_value("", window, cx));
        }
        let session = self.transfer_target.session;
        let open = self
            .tabs
            .iter()
            .flat_map(|tab| tab.panes.iter())
            .filter_map(|pane| match &pane.location {
                Location::Local(path) => Some(path.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let store = self.services.store.clone();
        self.job(
            move || {
                candidates.extend(
                    store
                        .recent_transfer_destinations(8)
                        .map_err(crate::i18n::UiError::from)?
                        .into_iter()
                        .map(|item| TargetCandidate {
                            path: item.path,
                            historical_identity_missing: item.identity.is_none(),
                            identity: item.identity,
                            group: "最近目标",
                        }),
                );
                for location in store.favorites().map_err(crate::i18n::UiError::from)? {
                    if let Location::Local(path) = location
                        && std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_dir())
                    {
                        candidates.push(TargetCandidate {
                            path,
                            identity: None,
                            group: "收藏目录",
                            historical_identity_missing: false,
                        });
                    }
                }
                candidates.extend(open.into_iter().map(|path| TargetCandidate {
                    path,
                    identity: None,
                    group: "已打开的位置",
                    historical_identity_missing: false,
                }));
                let mut seen = HashSet::new();
                candidates
                    .retain(|item| seen.insert(Location::Local(item.path.clone()).stable_key()));
                Ok(candidates)
            },
            move |this, result, _| {
                if this.transfer_target.session != session {
                    return;
                }
                if let Some(draft) = this.transfer_target.draft.as_mut() {
                    draft.loading = false;
                    match result {
                        Ok(candidates) => draft.candidates = candidates,
                        Err(error) => this.dialog_error = Some(error),
                    }
                }
            },
            cx,
        );
    }

    pub(crate) fn transfer_target_query(&mut self, query: String, cx: &mut Context<Self>) {
        if self.dialog != Some(Dialog::TransferTarget) {
            return;
        }
        if let Some(draft) = self.transfer_target.draft.as_mut() {
            if draft.creating || draft.query == query {
                return;
            }
            draft.query = query;
            draft.highlighted = 0;
            draft.target = None;
            draft.conflicts_seen = false;
            self.transfer_target.invalidate();
            self.operation_plan = None;
            self.pending_operation = None;
            self.operation_conflict = false;
            self.dialog_busy = false;
            self.dialog_error = None;
            cx.notify();
        }
    }

    pub(crate) fn transfer_target_enter(&mut self, cx: &mut Context<Self>) {
        if self.dialog != Some(Dialog::TransferTarget) {
            return;
        }
        let Some(draft) = self.transfer_target.draft.as_ref() else {
            return;
        };
        if draft.creating {
            return;
        }
        let candidate = resolve_path(&draft.query, &self.paths.home)
            .map(|path| TargetCandidate {
                path,
                identity: None,
                group: "输入的路径",
                historical_identity_missing: false,
            })
            .or_else(|| {
                draft
                    .filtered()
                    .get(draft.highlighted)
                    .and_then(|index| draft.candidates.get(*index))
                    .cloned()
            });
        if let Some(candidate) = candidate {
            self.choose_transfer_target(candidate, cx);
        } else {
            self.dialog_error = Some(self.t(
                "请选择已知目录，或输入绝对路径",
                "Choose a known folder or enter an absolute path",
            ));
            cx.notify();
        }
    }

    pub(crate) fn choose_transfer_target(
        &mut self,
        candidate: TargetCandidate,
        cx: &mut Context<Self>,
    ) {
        let Some(draft) = self.transfer_target.draft.as_mut() else {
            return;
        };
        if draft.creating {
            return;
        }
        if draft
            .target
            .as_ref()
            .is_none_or(|previous| previous.path != candidate.path)
        {
            draft.conflicts_seen = false;
        }
        draft.target = Some(candidate.clone());
        let sources = draft.sources.clone();
        let tray_items = draft.tray_items.clone();
        let moving = draft.moving;
        let ticket = self.transfer_target.invalidate();
        self.operation_plan = None;
        self.pending_operation = None;
        self.operation_conflict = false;
        self.dialog_error = None;
        self.dialog_busy = true;
        let conflict = self.conflict;
        self.job(
            move || {
                let sources = if tray_items.is_empty() {
                    sources
                } else {
                    aether_core::file_trays::transfer_sources(&tray_items)
                        .map_err(crate::i18n::UiError::from)?
                };
                let identity =
                    directory_identity(&candidate.path).map_err(crate::i18n::UiError::from)?;
                if candidate
                    .identity
                    .as_ref()
                    .is_some_and(|expected| !identity.same_object(expected))
                {
                    return Err("此历史位置已被其他目录替换，请通过“其他位置”重新选择。".into());
                }
                let result = prepare_transfer(&sources, candidate.path.clone(), moving, conflict)
                    .and_then(|plan| {
                        plan.verify_target_directory(&candidate.path, &identity)?;
                        Ok(plan)
                    });
                Ok((identity, result))
            },
            move |this, result, _| {
                if !this.transfer_target.accepts(ticket) {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok((identity, result)) => {
                        if let Some(target) = this
                            .transfer_target
                            .draft
                            .as_mut()
                            .and_then(|draft| draft.target.as_mut())
                        {
                            target.identity = Some(identity);
                        }
                        match result {
                            Ok(plan) => {
                                if let Some(draft) = this.transfer_target.draft.as_mut() {
                                    draft.conflicts_seen |= plan.items().iter().any(|item| {
                                        item.destination_identity.is_some()
                                            && item.source != item.destination
                                    });
                                }
                                this.pending_operation = Some(plan.operation().clone());
                                this.operation_plan = Some(plan);
                            }
                            Err(error) => {
                                this.operation_conflict = error.kind == AppErrorKind::Conflict;
                                if let Some(draft) = this.transfer_target.draft.as_mut() {
                                    draft.conflicts_seen |= this.operation_conflict;
                                }
                                this.dialog_error = Some(crate::i18n::display_error(error));
                            }
                        }
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }

    pub(crate) fn browse_transfer_target(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.transfer_target.session;
        let initial = self
            .transfer_target
            .draft
            .as_ref()
            .and_then(|draft| draft.target.as_ref())
            .map(|item| item.path.clone())
            .or_else(|| self.local_directory());
        self.native_dialog_in(
            aether_platform::dialogs::choose_directory(initial.as_deref()),
            window,
            cx,
            move |this, result, _, cx| {
                if this.transfer_target.session != session
                    || this.dialog != Some(Dialog::TransferTarget)
                {
                    return;
                }
                match result {
                    Ok(Some(path)) => this.choose_transfer_target(
                        TargetCandidate {
                            path,
                            identity: None,
                            group: "选择的位置",
                            historical_identity_missing: false,
                        },
                        cx,
                    ),
                    Ok(None) => {}
                    Err(error) => this.dialog_error = Some(crate::i18n::display_error(error)),
                }
            },
        );
    }

    pub(crate) fn create_transfer_folder(&mut self, cx: &mut Context<Self>) {
        let name = self.input("transfer-folder", cx);
        if let Err(error) = aether_core::validate_child_name(std::ffi::OsStr::new(&name)) {
            self.dialog_error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        let Some(draft) = self.transfer_target.draft.as_mut() else {
            return;
        };
        if draft.creating || self.dialog_busy {
            return;
        }
        let Some(parent) = draft.target.clone().filter(|target| {
            target
                .identity
                .as_ref()
                .is_some_and(|identity| identity.kind == FileKind::Directory)
        }) else {
            return;
        };
        draft.creating = true;
        let session = self.transfer_target.session;
        let ticket = self.transfer_target.invalidate();
        self.operation_plan = None;
        self.dialog_busy = true;
        self.dialog_error = None;
        self.job(
            move || {
                let plan = prepare_operation(
                    FileOperation::CreateDirectory {
                        parent: parent.path.clone(),
                        name: name.clone().into(),
                    },
                    ConflictStrategy::Abort,
                )
                .map_err(crate::i18n::UiError::from)?;
                plan.verify_target_directory(&parent.path, parent.identity.as_ref().unwrap())
                    .map_err(crate::i18n::UiError::from)?;
                Ok((plan, parent.path.join(name)))
            },
            move |this, result, cx| {
                if !this.transfer_target.accepts(ticket) {
                    return;
                }
                match result {
                    Ok((plan, path)) => {
                        this.submit_recorded_plan(plan, None, Some((session, path)), cx);
                    }
                    Err(error) => {
                        this.dialog_busy = false;
                        if let Some(draft) = this.transfer_target.draft.as_mut() {
                            draft.creating = false;
                        }
                        this.dialog_error = Some(error);
                    }
                }
            },
            cx,
        );
    }

    pub(crate) fn submit_transfer_target(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || self.operation_plan.is_none() {
            return;
        }
        if self.execute_plan(cx) {
            self.transfer_target.close();
            self.dialog = None;
            self.focus.focus(window, cx);
        }
    }
}
