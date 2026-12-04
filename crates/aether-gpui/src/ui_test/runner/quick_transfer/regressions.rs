use super::*;
use crate::{state::transfer_target::SubmittedFileTask, views::chrome::notice::NoticeAction};
use aether_core::{
    CancelToken, ConflictStrategy, Location, OperationResult, TaskState,
    operations::{FileOperation, execute_recorded_operation, prepare_operation},
    platform::TransferIntent,
};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "ownership fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::frames(handle, cx, 3).await?;
    let snapshot = entity.update(cx, |this, _| {
        this.native_clipboard
            .borrow_mut()
            .write_files(&[root.join("alpha.txt")], TransferIntent::Cut)
    })?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.clipboard_snapshot = Some(snapshot.clone());
            this.dialog = Some(Dialog::Transfer);
            this.close_dialog(window, cx);
            ensure!(
                this.clipboard_snapshot.is_none(),
                "cancelled paste retained its clipboard context"
            );
            this.native_clipboard
                .borrow_mut()
                .write_text("new clipboard text")?;
            this.clipboard_snapshot = Some(snapshot);
            this.prepare(
                FileOperation::Copy {
                    sources: vec![root.join("alpha.txt")],
                    target_dir: root.join("destination"),
                },
                window,
                cx,
            );
            ensure!(
                this.clipboard_snapshot.is_none(),
                "ordinary preparation inherited a stale paste snapshot"
            );
            Ok::<_, anyhow::Error>(())
        })
    })??;
    wait(
        handle,
        entity,
        cx,
        "ordinary plan after stale paste",
        |this| {
            !this.dialog_busy
                && this.dialog.is_none()
                && root.join("destination/alpha.txt").exists()
        },
    )
    .await?;
    ensure!(std::fs::read_to_string(root.join("destination/alpha.txt"))? == "alpha fixture\n");
    completed.push("cancelled-paste-and-ordinary-preparation-release-old-clipboard-context");

    // Verify the eventual viewport after a sorted row is inserted before the anchor.
    for index in 0..80 {
        std::fs::write(
            root.join(format!("scroll-{index:03}.txt")),
            "scroll fixture",
        )?;
    }
    entity.update(cx, |this, cx| this.load_pane_contents(0, true, cx));
    wait(handle, entity, cx, "scroll fixture loaded", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().entries.len() >= 85
    })
    .await?;
    entity.update(cx, |this, _| {
        let pane = this.tab_mut().pane_mut();
        pane.pending_anchor = None;
        pane.scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(-pane.scroll_pitch * 25. - 7.)));
    });
    polish::frames(handle, cx, 3).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().scroll_anchor()
    })?
    .context("scroll anchor missing")?;
    std::fs::write(root.join("000-before-anchor.txt"), "inserted ahead")?;
    entity.update(cx, |this, cx| {
        this.services
            .tasks
            .register("anchor-refresh", "refresh", CancelToken::new());
        this.services.tasks.finish(
            "anchor-refresh",
            OperationResult {
                operation_id: "anchor-refresh".into(),
                state: TaskState::Succeeded,
                effects: vec![],
                warnings: vec![],
            },
        );
        this.consume_task_events(cx);
    });
    wait(handle, entity, cx, "anchor refresh committed", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "000-before-anchor.txt")
    })
    .await?;
    polish::frames(handle, cx, 3).await?;
    let after = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().scroll_anchor()
    })?
    .context("final scroll anchor missing")?;
    ensure!(
        before.key == after.key && (before.offset - after.offset).abs() < 1.,
        "final projection moved the source scroll anchor"
    );
    completed.push("final-refresh-keeps-original-file-at-same-scroll-offset");

    let (services, paths) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.clone())
    })?;
    let (other_handle, other) = cx.update(|cx| {
        crate::app::create_window(
            services.clone(),
            paths,
            Location::Local(root.to_owned()),
            None,
            false,
            cx,
        )
    })?;
    let first = root.join("cut-first.txt");
    let remaining = root.join("cut-skipped.txt");
    let quick = root.join("quick-move.txt");
    let target_a = root.join("destination");
    let target_b = root.join("move-target");
    for path in [&first, &remaining, &quick] {
        std::fs::write(path, "task ownership fixture")?;
    }
    std::fs::write(target_a.join("cut-skipped.txt"), "keep existing")?;
    let clipboard = entity.update(cx, |this, _| {
        this.native_clipboard
            .borrow_mut()
            .write_files(&[first.clone(), remaining.clone()], TransferIntent::Cut)
    })?;
    let plan_a = prepare_operation(
        FileOperation::Move {
            sources: vec![first.clone(), remaining.clone()],
            target_dir: target_a,
        },
        ConflictStrategy::Skip,
    )?
    .confirm();
    let plan_b = prepare_operation(
        FileOperation::Move {
            sources: vec![quick.clone()],
            target_dir: target_b,
        },
        ConflictStrategy::Abort,
    )?
    .confirm();
    let id_a = plan_a.id().to_owned();
    let id_b = plan_b.id().to_owned();
    services
        .tasks
        .register(&id_a, "paste A", CancelToken::new());
    services
        .tasks
        .register(&id_b, "quick B", CancelToken::new());
    entity.update(cx, |this, _| {
        this.submitted_file_tasks.insert(
            id_a.clone(),
            SubmittedFileTask {
                clipboard: Some(clipboard.clone()),
                created_target: None,
                ..Default::default()
            },
        );
    });
    other.update(cx, |this, _| {
        this.submitted_file_tasks.insert(
            id_b.clone(),
            SubmittedFileTask {
                clipboard: None,
                created_target: None,
                ..Default::default()
            },
        );
    });
    let result_b = execute_recorded_operation(
        &services.store,
        &plan_b,
        &aether_platform_macos::MacAtomicFs,
        &aether_platform_macos::MacTrash,
        &Default::default(),
        "manual",
        "B",
    )?;
    services.tasks.finish(&id_b, result_b);
    entity.update(cx, |this, cx| this.consume_task_events(cx));
    other.update(cx, |this, cx| this.consume_task_events(cx));
    ensure!(
        entity
            .update(cx, |this, _| this
                .native_clipboard
                .borrow()
                .validate_snapshot(&clipboard))
            .is_ok(),
        "B completion consumed A cut token"
    );
    ensure!(
        inspect(
            other_handle,
            &other,
            cx,
            |this, _, _| matches!(this.notice.current.as_ref().and_then(|notice| notice.action.as_ref()), Some(NoticeAction::ShowResult(result)) if result.operation_id == id_b)
        )?,
        "B toast refers to another task"
    );
    ensure!(
        first.exists() && remaining.exists() && !quick.exists(),
        "B affected A sources"
    );

    let result_a = execute_recorded_operation(
        &services.store,
        &plan_a,
        &aether_platform_macos::MacAtomicFs,
        &aether_platform_macos::MacTrash,
        &Default::default(),
        "manual",
        "A",
    )?;
    services.tasks.finish(&id_a, result_a);
    other.update(cx, |this, cx| this.consume_task_events(cx));
    let foreign = other
        .update(cx, |this, _| {
            this.native_clipboard.borrow_mut().read_files()
        })?
        .context("foreign window cleared cut board")?;
    ensure!(
        foreign.internal_token == clipboard.internal_token && foreign.paths == clipboard.paths,
        "foreign window consumed A completion"
    );
    entity.update(cx, |this, cx| this.consume_task_events(cx));
    let retained = entity
        .update(cx, |this, _| {
            this.native_clipboard.borrow_mut().read_files()
        })?
        .context("skipped cut item disappeared")?;
    ensure!(
        retained.paths == vec![remaining] && retained.intent == TransferIntent::Cut,
        "A did not consume only its actually moved source"
    );
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| matches!(this.notice.current.as_ref().and_then(|notice| notice.action.as_ref()), Some(NoticeAction::ShowResult(result)) if result.operation_id == id_a)
        )?,
        "A toast refers to another task"
    );
    ensure!(
        inspect(
            other_handle,
            &other,
            cx,
            |this, _, _| matches!(this.notice.current.as_ref().and_then(|notice| notice.action.as_ref()), Some(NoticeAction::ShowResult(result)) if result.operation_id == id_b)
        )?,
        "foreign A completion replaced B toast"
    );
    completed
        .push("two-windows-owned-tasks-complete-out-of-order-with-isolated-cut-token-and-results");
    other_handle.update(cx, |_, window, _| window.remove_window())?;

    // Old history can lack a parent identity; checking today's folder must retain that warning.
    let legacy_target = root.join("legacy-target");
    std::fs::create_dir(&legacy_target)?;
    let legacy_target = legacy_target.canonicalize()?;
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![root.join("alpha.txt")],
            target_dir: legacy_target.clone(),
        },
        ConflictStrategy::Abort,
    )?
    .confirm();
    let mut legacy = aether_core::operations::execute_operation(
        &plan,
        &aether_platform_macos::MacAtomicFs,
        &aether_platform_macos::MacTrash,
        &Default::default(),
    );
    for effect in &mut legacy.effects {
        effect.destination_parent_identity = None;
    }
    services
        .store
        .append_history(&legacy, "manual", "legacy fixture")?;
    entity.update(cx, |this, cx| this.load_pane_contents(0, true, cx));
    wait(handle, entity, cx, "legacy fixture loaded", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    entity.update(cx, |this, _| {
        let pane = this.tab_mut().pane_mut();
        pane.pending_anchor = None;
        pane.scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(0.)));
    });
    polish::frames(handle, cx, 3).await?;
    open(handle, entity, "beta.txt", false, cx).await?;
    wait(handle, entity, cx, "legacy recent candidate", |this| {
        this.transfer_target.draft.as_ref().is_some_and(|draft| {
            !draft.loading
                && draft
                    .candidates
                    .iter()
                    .any(|item| item.path == legacy_target)
        })
    })
    .await?;
    let index = inspect(handle, entity, cx, |this, _, _| {
        this.transfer_target
            .draft
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .position(|item| item.path == legacy_target)
            .unwrap()
    })?;
    click(handle, ("transfer-candidate", index), cx)?;
    wait(handle, entity, cx, "legacy target checked", |this| {
        !this.dialog_busy && this.operation_plan.is_some()
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.transfer_target
                .draft
                .as_ref()
                .and_then(|draft| draft.target.as_ref())
                .is_some_and(|target| {
                    target.historical_identity_missing && target.identity.is_some()
                })
        })?,
        "preflight silently upgraded an unverified historical path"
    );
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "quick-transfer-legacy-confirmation", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        !legacy_target.join("beta.txt").exists(),
        "checking legacy history submitted files"
    );
    completed.push("legacy-recent-path-retains-explicit-confirmation-after-preflight");

    let batch_source = root.join("download-batch");
    std::fs::create_dir(&batch_source)?;
    for index in 0..12 {
        std::fs::write(
            batch_source.join(format!("download-{index:02}.txt")),
            format!("payload {index}"),
        )?;
    }
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.navigate(Location::Local(batch_source.clone()), window, cx)
        });
    })?;
    wait(handle, entity, cx, "twelve download items loaded", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().entries.len() == 12
    })
    .await?;
    row(
        handle,
        entity,
        "download-00.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    key(handle, "cmd-a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 12)?,
        "batch selection missed items"
    );
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 3).await?;
    click(
        handle,
        ("file-menu-action", FileAction::CopyTo as usize),
        cx,
    )?;
    wait(handle, entity, cx, "batch chooser", |this| {
        this.dialog == Some(Dialog::TransferTarget)
    })
    .await?;
    polish::frames(handle, cx, 3).await?;
    target(handle, entity, &legacy_target, cx).await?;
    submit(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.local_directory().as_deref() == Some(batch_source.as_path())
                && this.selected().len() == 12
        })?,
        "batch copy lost source directory or selection"
    );
    for index in 0..12 {
        let name = format!("download-{index:02}.txt");
        ensure!(
            std::fs::read(batch_source.join(&name))? == std::fs::read(legacy_target.join(&name))?,
            "batch output changed bytes"
        );
    }
    click(handle, "notice-action", cx)?;
    wait(handle, entity, cx, "twelve outputs revealed", |this| {
        this.local_directory().as_deref() == Some(legacy_target.as_path())
            && this.selected().len() == 12
    })
    .await?;
    completed.push("twelve-item-copy-preserves-source-selection-and-reveals-all-outputs");
    Ok(())
}
