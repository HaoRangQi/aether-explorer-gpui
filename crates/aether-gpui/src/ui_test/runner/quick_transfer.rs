use super::*;
use crate::views::file_actions::FileAction;
mod regressions;

async fn open(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    moving: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    polish::frames(handle, cx, 3).await?;
    row(handle, entity, name, Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "source selection", |this| {
        this.selected()
            .iter()
            .any(|entry| entry.display_name == name)
    })
    .await?;
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 3).await?;
    click(
        handle,
        (
            "file-menu-action",
            if moving {
                FileAction::MoveTo
            } else {
                FileAction::CopyTo
            } as usize,
        ),
        cx,
    )?;
    wait(handle, entity, cx, "destination dialog", |this| {
        this.dialog == Some(Dialog::TransferTarget)
    })
    .await?;
    polish::frames(handle, cx, 2).await
}

async fn target(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "transfer-target-input", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &path.to_string_lossy(), cx)?;
    polish::frames(handle, cx, 2).await?;
    let previous = inspect(handle, entity, cx, |this, _, _| {
        this.operation_plan.as_ref().map(|plan| plan.id.clone())
    })?;
    click(handle, "transfer-use-path", cx)?;
    wait(handle, entity, cx, "destination preflight", |this| {
        !this.dialog_busy
            && (this
                .operation_plan
                .as_ref()
                .is_some_and(|plan| Some(&plan.id) != previous.as_ref())
                || this.dialog_error.is_some())
    })
    .await
}

async fn submit(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "destination transfer completed",
        |this| {
            this.dialog.is_none()
                && this
                    .services
                    .tasks
                    .snapshot()
                    .iter()
                    .all(|task| task.state.is_terminal())
        },
    )
    .await?;
    polish::frames(handle, cx, 3).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "quick transfer fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let destination = root.join("destination").canonicalize()?;
    open(handle, entity, "alpha.txt", false, cx).await?;
    target(handle, entity, &destination, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .operation_plan
            .is_some())?,
        "copy target failed preflight"
    );
    click(handle, "transfer-use-path", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::TransferTarget))?
            && !destination.join("alpha.txt").exists(),
        "Check path submitted a file operation instead of checking the destination"
    );
    wait(handle, entity, cx, "repeated check preflight", |this| {
        !this.dialog_busy && this.operation_plan.is_some()
    })
    .await?;
    completed.push("repeated-check-path-never-submits-files");
    let previous = inspect(handle, entity, cx, |this, _, _| {
        this.operation_plan.as_ref().unwrap().id.clone()
    })?;
    click(handle, "transfer-target-input", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.form["transfer-target"]
                .focus_handle(cx)
                .is_focused(window)
        })?,
        "path input click did not focus editor"
    );
    key(handle, "enter", cx)?;
    wait(
        handle,
        entity,
        cx,
        "Enter checks instead of submitting",
        |this| {
            this.dialog == Some(Dialog::TransferTarget)
                && !this.dialog_busy
                && this
                    .operation_plan
                    .as_ref()
                    .is_some_and(|plan| plan.id != previous)
        },
    )
    .await?;
    ensure!(
        !destination.join("alpha.txt").exists(),
        "Enter submitted before explicit confirmation"
    );
    completed.push("path-enter-preflights-without-submitting");
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "quick-transfer-copy-review", cx)?;
    submit(handle, entity, cx).await?;
    ensure!(
        root.join("alpha.txt").exists()
            && std::fs::read(destination.join("alpha.txt"))? == b"alpha fixture\n",
        "copy changed or removed source"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .local_directory()
            .as_deref()
            == Some(root))?,
        "copy navigated away from source"
    );
    completed.push("copy-to-keeps-source-location-and-bytes");
    click(handle, "notice-action", cx)?;
    wait(handle, entity, cx, "result selected", |this| {
        this.local_directory().as_deref() == Some(destination.as_path())
            && this
                .selected()
                .iter()
                .any(|entry| entry.display_name == "alpha.txt")
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 2
            && this.tabs[0].pane().location
                == aether_core::Location::Local(root.to_owned()))?,
        "reveal replaced original tab"
    );
    polish::capture(handle, "quick-transfer-result-selected", cx)?;
    completed.push("show-destination-opens-new-tab-and-selects-actual-output");
    key(handle, "cmd-w", cx)?;
    wait(handle, entity, cx, "source restored", |this| {
        this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;

    open(handle, entity, "alpha.txt", false, cx).await?;
    wait(handle, entity, cx, "recent destination loaded", |this| {
        this.transfer_target.draft.as_ref().is_some_and(|draft| {
            !draft.loading
                && draft.candidates.first().is_some_and(|item| {
                    item.path == destination
                        && item.origin == crate::state::transfer_target::TargetOrigin::Recent
                })
        })
    })
    .await?;
    click(handle, ("transfer-candidate", 0usize), cx)?;
    wait(handle, entity, cx, "copy conflict", |this| {
        !this.dialog_busy && this.operation_conflict
    })
    .await?;
    click(handle, ("target-conflict", 1usize), cx)?;
    wait(handle, entity, cx, "keep both preflight", |this| {
        !this.dialog_busy && this.operation_plan.is_some()
    })
    .await?;
    click(handle, "transfer-target-input", cx)?;
    key(handle, "down", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "highlighted candidate chosen", |this| {
        this.dialog == Some(Dialog::TransferTarget)
            && !this.dialog_busy
            && this
                .transfer_target
                .draft
                .as_ref()
                .and_then(|draft| draft.target.as_ref())
                .is_some_and(|target| target.path == root)
    })
    .await?;
    ensure!(
        !destination.join("alpha copy.txt").exists(),
        "candidate Enter submitted old target"
    );
    completed.push("arrow-enter-chooses-highlighted-target-without-submitting-old-plan");
    click(handle, ("transfer-candidate", 0usize), cx)?;
    wait(handle, entity, cx, "recent target rechecked", |this| {
        !this.dialog_busy
            && this.operation_plan.is_some()
            && this
                .transfer_target
                .draft
                .as_ref()
                .and_then(|draft| draft.target.as_ref())
                .is_some_and(|target| target.path == destination)
    })
    .await?;
    submit(handle, entity, cx).await?;
    ensure!(
        std::fs::read(destination.join("alpha.txt"))? == b"alpha fixture\n"
            && destination.join("alpha copy.txt").exists(),
        "Keep both did not preserve original"
    );
    completed.push("recent-destination-and-keep-both-preserve-existing-file");

    open(handle, entity, "beta.txt", true, cx).await?;
    target(handle, entity, &root.join("move-target"), cx).await?;
    submit(handle, entity, cx).await?;
    ensure!(
        !root.join("beta.txt").exists()
            && std::fs::read(root.join("move-target/beta.txt"))? == b"beta fixture\n",
        "Move to did not move selected item"
    );
    completed.push("move-to-moves-only-the-selected-source");

    open(handle, entity, "apricot.txt", false, cx).await?;
    target(handle, entity, &destination, cx).await?;
    click(handle, "transfer-folder-input", cx)?;
    text(handle, "Collected", cx)?;
    click(handle, "transfer-create-folder", cx)?;
    let created = destination.join("Collected");
    wait(handle, entity, cx, "new subfolder selected", |this| {
        !this.dialog_busy
            && this.operation_plan.is_some()
            && this
                .transfer_target
                .draft
                .as_ref()
                .and_then(|draft| draft.target.as_ref())
                .is_some_and(|target| target.path == created)
    })
    .await?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        created.is_dir() && !created.join("apricot.txt").exists(),
        "cancelling transfer removed created folder or copied source"
    );
    completed.push("create-target-then-cancel-keeps-folder-without-transferring");

    open(handle, entity, "apricot.txt", false, cx).await?;
    for (mode, width, height, capture) in [
        ("dark", 900., 600., "quick-transfer-dark-compact"),
        ("light", 1200., 800., "quick-transfer-light"),
    ] {
        entity.update(cx, |this, cx| this.set_setting("mode", mode.into(), cx));
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 20).await?;
        target(handle, entity, &created, cx).await?;
        polish::frames(handle, cx, 12).await?;
        polish::capture(handle, capture, cx)?;
    }
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.transfer_target.draft.is_none())?,
        "Escape did not cancel chooser"
    );
    completed.push("chooser-renders-in-both-themes-and-escape-discards-draft");

    // An unrelated completion must not steal the clipboard snapshot of a pending paste.
    entity.update(cx, |this, cx| {
        this.copy_files(true, cx);
        let snapshot = this
            .native_clipboard
            .borrow_mut()
            .read_files()
            .unwrap()
            .unwrap();
        this.clipboard_snapshot = Some(snapshot);
        this.services.tasks.register(
            "unrelated-completion",
            "foreign",
            aether_core::CancelToken::new(),
        );
        this.services.tasks.finish(
            "unrelated-completion",
            aether_core::OperationResult {
                operation_id: "unrelated-completion".into(),
                state: aether_core::TaskState::Succeeded,
                effects: Vec::new(),
                warnings: Vec::new(),
            },
        );
        this.consume_task_events(cx);
    });
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .clipboard_snapshot
            .as_ref()
            .is_some_and(|snapshot| this
                .native_clipboard
                .borrow()
                .validate_snapshot(snapshot)
                .is_ok()))?,
        "unrelated task consumed pending paste snapshot"
    );
    completed.push("unrelated-task-completion-keeps-pending-cut-snapshot");
    Ok(())
}

pub(super) async fn results(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use crate::state::transfer_target::{ResultReveal, SubmittedFileTask};
    use aether_core::{CancelToken, ObjectIdentity, TaskState, UndoState};
    wait(handle, entity, cx, "result fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::frames(handle, cx, 3).await?;

    // A terminal task refresh must keep the coherent old snapshot and scroll anchor.
    entity.update(cx, |this, cx| {
        let pane = this.tab_mut().pane_mut();
        let anchor = crate::state::ScrollAnchor {
            key: pane.projected.keys[1].clone(),
            offset: 7.,
        };
        pane.pending_anchor = Some(anchor);
        let entries = pane.entries.clone();
        this.services
            .tasks
            .register("refresh-test", "refresh", CancelToken::new());
        this.services.tasks.finish(
            "refresh-test",
            aether_core::OperationResult {
                operation_id: "refresh-test".into(),
                state: TaskState::Succeeded,
                effects: Vec::new(),
                warnings: Vec::new(),
            },
        );
        this.consume_task_events(cx);
        let pane = this.tab().pane();
        ensure!(
            std::sync::Arc::ptr_eq(&entries, &pane.entries)
                && pane
                    .pending_anchor
                    .as_ref()
                    .is_some_and(|anchor| anchor.offset == 7.),
            "task refresh discarded source snapshot or scroll anchor"
        );
        Ok::<_, anyhow::Error>(())
    })?;
    completed.push("completion-refresh-preserves-source-snapshot-and-scroll-anchor");

    let source = root.join(".hidden-result.txt");
    std::fs::write(&source, "hidden result fixture")?;
    let destination = root.join("destination").canonicalize()?;
    let plan = aether_core::operations::prepare_transfer(
        &[(source.clone(), ObjectIdentity::read(&source)?)],
        destination.clone(),
        false,
        aether_core::ConflictStrategy::Abort,
    )?;
    let operation_id = plan.id.clone();
    ensure!(
        entity.update(cx, |this, cx| this
            .submit_recorded_plan(plan, None, None, cx)),
        "hidden copy was not submitted"
    );
    wait(handle, entity, cx, "hidden copy completed", |this| {
        this.seen_terminal.contains(&operation_id)
    })
    .await?;
    let result = inspect(handle, entity, cx, |this, _, _| {
        this.services
            .tasks
            .snapshot()
            .into_iter()
            .find(|task| task.id == operation_id)
            .and_then(|task| task.result)
    })?
    .context("hidden copy result missing")?;
    click(handle, "notice-action", cx)?;
    entity.update(cx, |this, cx| {
        this.services
            .tasks
            .register("during-reveal", "refresh during reveal", CancelToken::new());
        this.services.tasks.finish(
            "during-reveal",
            aether_core::OperationResult {
                operation_id: "during-reveal".into(),
                state: TaskState::Succeeded,
                effects: Vec::new(),
                warnings: Vec::new(),
            },
        );
        this.consume_task_events(cx);
    });
    wait(handle, entity, cx, "hidden output selected", |this| {
        this.local_directory().as_deref() == Some(destination.as_path())
            && this
                .selected()
                .iter()
                .any(|entry| entry.path == destination.join(".hidden-result.txt"))
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .settings
            .bool("showHiddenFiles")
            && this.tabs.len() == 2
            && !this.tabs[0]
                .pane()
                .entries
                .iter()
                .any(|entry| entry.path == source))?,
        "result reveal changed global hidden preference or source tab"
    );
    completed.push("hidden-output-reveal-is-local-to-new-result-tab");
    completed.push("concurrent-terminal-refresh-keeps-pending-result-reveal");

    entity.update(cx, |this, cx| {
        let tab = this.tab_mut();
        let key = aether_core::RequestKey {
            tab_id: tab.id,
            pane_id: tab.pane().id,
            generation: tab.pane().generation,
        };
        tab.pane_mut().loading = LoadState::Partial("unrelated entry disappeared".into());
        tab.pane_mut().selection.clear();
        this.tab_mut().pane_mut().result_reveal = Some(ResultReveal {
            key,
            result: result.clone(),
        });
        this.apply_result_reveal(key, cx);
        ensure!(
            this.selected().len() == 1 && this.tab().pane().result_reveal.is_none(),
            "Partial snapshot did not apply valid output reveal"
        );
        Ok::<_, anyhow::Error>(())
    })?;
    completed.push("partial-snapshot-selects-verified-output");

    let mut undone = result.clone();
    undone.operation_id = "undo:result-test".into();
    for effect in &mut undone.effects {
        effect.undo_state = UndoState::Succeeded;
    }
    entity.update(cx, |this, cx| {
        this.services
            .tasks
            .register(&undone.operation_id, "undo", CancelToken::new());
        this.submitted_file_tasks.insert(
            undone.operation_id.clone(),
            SubmittedFileTask {
                undo_session: Some("result-test".into()),
                clipboard: None,
                created_target: None,
            },
        );
        this.services
            .tasks
            .finish(&undone.operation_id, undone.clone());
        this.consume_task_events(cx);
        ensure!(
            matches!(
                this.notice
                    .current
                    .as_ref()
                    .and_then(|notice| notice.action.as_ref()),
                Some(crate::views::chrome::notice::NoticeAction::History)
            ),
            "undo completion still links to removed outputs"
        );
        Ok::<_, anyhow::Error>(())
    })?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            let tabs = this.tabs.len();
            this.reveal_operation_result(undone, window, cx);
            ensure!(
                this.tabs.len() == tabs && this.page == Page::History,
                "undone output opened a destination tab"
            );
            Ok::<_, anyhow::Error>(())
        })
    })??;
    completed.push("successful-undo-has-history-action-and-no-output-reveal");
    // An output replaced at the same path must not select the replacement.
    let output = destination.join(".hidden-result.txt");
    std::fs::rename(&output, destination.join("saved-original"))?;
    std::fs::write(&output, "replacement")?;
    entity.update(cx, |this, _| {
        let pane = this.tab_mut().pane_mut();
        pane.entries =
            std::sync::Arc::new(vec![aether_core::FileEntry::from_path(&output).unwrap()].into());
        pane.loading = LoadState::Ready;
        pane.selection.clear();
    });
    entity.update(cx, |this, cx| {
        let tab = this.tab();
        let key = aether_core::RequestKey {
            tab_id: tab.id,
            pane_id: tab.pane().id,
            generation: tab.pane().generation,
        };
        this.tab_mut().pane_mut().result_reveal = Some(ResultReveal { key, result });
        this.apply_result_reveal(key, cx);
        ensure!(
            this.selected().is_empty(),
            "reveal selected a replacement object at the original path"
        );
        Ok::<_, anyhow::Error>(())
    })?;
    completed.push("same-path-replacement-is-not-selected");
    Ok(())
}

pub(super) async fn ownership(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    regressions::run(handle, entity, root, completed, cx).await
}
