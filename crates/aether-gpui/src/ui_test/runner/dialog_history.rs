use super::*;
use aether_core::{
    ActionKind, AppError, AppErrorKind, ConflictStrategy, ItemOutcome, Location, ObjectIdentity,
    OperationResult, TaskState, UndoEligibility, history::HistoryQuery,
};
use aether_platform::volumes::{self, VolumeInfo};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

async fn frames(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    polish::frames(handle, cx, 20).await
}

async fn open_dialog(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    dialog: Dialog,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(dialog, window, cx));
    })?;
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog == Some(dialog))?,
        "dialog did not open"
    );
    let field = match dialog {
        Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress => Some("name"),
        Dialog::Tag => Some("tag"),
        _ => None,
    };
    if let Some(field) = field {
        ensure!(
            inspect(handle, entity, cx, |this, window, cx| this.form[field]
                .focus_handle(cx)
                .is_focused(window))?,
            "dialog {dialog:?} did not give initial focus to {field}"
        );
    }
    Ok(())
}

fn replace_input(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    field: &'static str,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-a", cx)?;
    key(handle, "backspace", cx)?;
    if !value.is_empty() {
        text(handle, value, cx)?;
    }
    let actual = inspect(handle, entity, cx, |this, _, cx| this.input(field, cx))?;
    ensure!(
        actual == value,
        "{field} did not accept typed text: expected={value:?}, actual={actual:?}"
    );
    Ok(())
}

async fn completed_operation(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(
        handle,
        entity,
        cx,
        "direct operation and recorded task",
        |this| {
            this.dialog.is_none()
                && this.tab().pane().loading == LoadState::Ready
                && this
                    .services
                    .tasks
                    .snapshot()
                    .iter()
                    .all(|task| task.state.is_terminal())
        },
    )
    .await?;
    frames(handle, cx).await
}

async fn dialogs(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let before = store.history_page(&HistoryQuery::default())?.total;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    open_dialog(handle, entity, Dialog::Rename, cx).await?;
    replace_input(handle, entity, "name", "failed.txt", cx)?;
    key(handle, "enter", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        !root.join("alpha.txt").exists()
            && std::fs::read(root.join("failed.txt"))? == b"alpha fixture\n",
        "Enter rename changed file contents or failed"
    );
    ensure!(
        store.history_page(&HistoryQuery::default())?.total == before + 1,
        "repeated Enter recorded more than one rename"
    );
    completed.push("rename-enter-runs-directly-once-with-preflight-task-and-history");

    row(handle, entity, "apricot.txt", Modifiers::default(), 1, cx)?;
    open_dialog(handle, entity, Dialog::Rename, cx).await?;
    replace_input(handle, entity, "name", "succeeded.txt", cx)?;
    click(handle, "dialog-confirm", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("succeeded.txt"))? == b"apricot fixture\n",
        "button rename did not use the direct path"
    );
    ensure!(
        store.history_page(&HistoryQuery::default())?.total == before + 2,
        "button rename did not record exactly one operation"
    );
    completed.push("rename-button-shares-enter-path-without-second-review");

    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    entity.update(cx, |this, _| this.conflict = ConflictStrategy::Replace);
    open_dialog(handle, entity, Dialog::Rename, cx).await?;
    for name in ["", "../escaped.txt", "failed.txt"] {
        replace_input(handle, entity, "name", name, cx)?;
        key(handle, "enter", cx)?;
        wait(handle, entity, cx, "local rename validation", |this| {
            !this.dialog_busy && this.dialog_error.is_some()
        })
        .await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.dialog
                == Some(Dialog::Rename))?,
            "rename validation opened a second dialog"
        );
        ensure!(
            std::fs::read(root.join("beta.txt"))? == b"beta fixture\n"
                && std::fs::read(root.join("failed.txt"))? == b"alpha fixture\n",
            "invalid/conflicting rename modified a source or destination"
        );
    }
    polish::capture(handle, "rename-inline-conflict", cx)?;
    replace_input(handle, entity, "name", "conflict-resolved.txt", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        root.join("conflict-resolved.txt").is_file(),
        "rename could not recover after changing the name"
    );
    completed.push("rename-invalid-name-and-conflict-stay-local-preserve-data-and-recover");

    open_dialog(handle, entity, Dialog::NewFolder, cx).await?;
    replace_input(handle, entity, "name", "enter-created-folder", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        root.join("enter-created-folder").is_dir(),
        "Enter did not create the new folder"
    );
    completed.push("new-folder-enter-runs-directly-without-second-review");
    completed_operation(handle, entity, cx).await?;
    let clipboard = entity.read_with(cx, |this, _| this.native_clipboard.clone());
    let original = "  第一行\r\nsecond line\n";
    clipboard.borrow_mut().write_text(original)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.run_file_action(
                crate::views::file_actions::FileAction::PasteTextFile,
                window,
                cx,
            )
        });
    })?;
    frames(handle, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| this
        .input("name", cx)
        .ends_with(".txt"))?);
    clipboard.borrow_mut().write_text("changed after review")?;
    replace_input(handle, entity, "name", "failed.txt", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "paste name in use", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(std::fs::read(root.join("failed.txt"))? == b"alpha fixture\n");
    replace_input(handle, entity, "name", "clipboard.txt", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.dialog_error.is_none()));
    polish::capture(handle, "paste-text-file", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(std::fs::read(root.join("clipboard.txt"))? == original.as_bytes());
    ensure!(entity.read_with(cx, |this, _| this.text_file_draft.is_none()));
    completed.push("clipboard-text-preserves-snapshot-and-utf8-after-name-conflict");
    let before_create = store.history_page(&HistoryQuery::default())?.total;
    open_dialog(handle, entity, Dialog::NewFile, cx).await?;
    replace_input(handle, entity, "name", "enter-created-file.txt", cx)?;
    key(handle, "enter", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("enter-created-file.txt"))?.is_empty()
            && store.history_page(&HistoryQuery::default())?.total == before_create + 1,
        "repeated Enter did not create exactly one empty file and history record"
    );
    completed.push("new-file-enter-runs-directly-once-with-preflight-task-and-history");

    open_dialog(handle, entity, Dialog::NewFile, cx).await?;
    replace_input(handle, entity, "name", "button-created-file.txt", cx)?;
    click(handle, "dialog-confirm", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("button-created-file.txt"))?.is_empty()
            && store.history_page(&HistoryQuery::default())?.total == before_create + 2,
        "new-file button did not run directly and record exactly one operation"
    );
    completed.push("new-file-button-shares-enter-path-without-second-review");

    entity.update(cx, |this, _| this.conflict = ConflictStrategy::Replace);
    open_dialog(handle, entity, Dialog::NewFile, cx).await?;
    for name in ["", "../escaped.txt", "failed.txt", "enter-created-folder"] {
        replace_input(handle, entity, "name", name, cx)?;
        key(handle, "enter", cx)?;
        wait(handle, entity, cx, "local new-file validation", |this| {
            !this.dialog_busy && this.dialog_error.is_some()
        })
        .await?;
        ensure!(
            inspect(handle, entity, cx, |this, window, cx| {
                this.dialog == Some(Dialog::NewFile)
                    && this.form["name"].focus_handle(cx).is_focused(window)
            })?,
            "new-file validation lost the name dialog or input focus"
        );
        ensure!(
            std::fs::read(root.join("failed.txt"))? == b"alpha fixture\n"
                && root.join("enter-created-folder").is_dir()
                && store.history_page(&HistoryQuery::default())?.total == before_create + 2,
            "invalid/conflicting new-file submission changed existing data or recorded an operation"
        );
    }
    polish::capture(handle, "new-file-inline-conflict", cx)?;
    replace_input(handle, entity, "name", "create-conflict-resolved.txt", cx)?;
    key(handle, "enter", cx)?;
    completed_operation(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("create-conflict-resolved.txt"))?.is_empty()
            && store.history_page(&HistoryQuery::default())?.total == before_create + 3,
        "new-file dialog could not recover after changing the name"
    );
    completed.push("new-file-invalid-name-and-existing-file-or-folder-stay-local-and-recover");

    row(handle, entity, "failed.txt", Modifiers::default(), 1, cx)?;
    open_dialog(handle, entity, Dialog::Tag, cx).await?;
    replace_input(handle, entity, "tag", "dialog-tag", cx)?;
    key(handle, "enter", cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "tag Enter save", |this| {
        this.dialog.is_none() && !this.dialog_busy
    })
    .await?;
    ensure!(
        store.tags_for(&Location::Local(root.join("failed.txt")))? == ["dialog-tag"],
        "tag Enter failed to save the captured selection"
    );
    completed.push("tag-enter-saves-captured-selection-with-busy-guard");
    Ok(())
}

fn ax_labels(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Vec<String>> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("dialog-history requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    Ok(tree["nodes"]
        .as_object()
        .context("AX nodes")?
        .values()
        .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
        .collect())
}

async fn choose_filter(
    handle: AnyWindowHandle,
    id: &'static str,
    index: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, id, cx)?;
    frames(handle, cx).await?;
    let bounds = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window
                .find_all_by_role(Role::MenuItem)
                .get(index)
                .map(|row| row.bounds())
        })?
        .with_context(|| format!("{id} has no menu option {index}"))?;
    pointer(handle, bounds.center(), Modifiers::default(), 1, cx)?;
    frames(handle, cx).await
}

async fn loaded_history(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "history query", |this| {
        !this.history_loading
    })
    .await?;
    frames(handle, cx).await
}

async fn search_history(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "history-search", cx)?;
    replace_input(handle, entity, "history-search", value, cx)?;
    wait(handle, entity, cx, "history search text", |this| {
        this.history_query.search == value && !this.history_loading
    })
    .await?;
    frames(handle, cx).await
}

async fn history(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let template = store
        .history(&HistoryQuery {
            category: Some("rename".into()),
            ..Default::default()
        })?
        .into_iter()
        .next()
        .context("rename record missing")?;
    let seed_store = store.clone();
    let seed_root = root.to_owned();
    std::thread::spawn(move || -> Result<()> {
        for index in 0..24 {
            let mut effect = template.effects[0].clone();
            effect.operation_id = format!("history-fixture-{index:02}");
            effect.item_id = format!("fixture-item-{index}");
            effect.action = [ActionKind::Rename, ActionKind::Copy, ActionKind::Move][index % 3];
            effect.source = Some(seed_root.join(format!("history-source-{index:02}.txt")));
            effect.requested_destination = Some(
                seed_root
                    .join("destination")
                    .join(format!("history-target-{index:02}.txt")),
            );
            effect.actual_destination = effect.requested_destination.clone();
            effect.undo = UndoEligibility::Unavailable("UI fixture".into());
            effect.outcome = if index % 4 == 0 {
                ItemOutcome::Failed
            } else {
                ItemOutcome::Renamed
            };
            effect.error = (index % 4 == 0).then(|| {
                AppError::new(AppErrorKind::PermissionDenied, "Fixture permission denied")
            });
            seed_store.append_history(
                &OperationResult {
                    operation_id: effect.operation_id.clone(),
                    state: if index % 4 == 0 {
                        TaskState::Failed
                    } else {
                        TaskState::Succeeded
                    },
                    effects: vec![effect],
                    warnings: Vec::new(),
                },
                if index % 2 == 0 { "manual" } else { "ai" },
                &format!("history-fixture-{index:02}"),
            )?;
        }
        Ok(())
    })
    .join()
    .expect("history fixture thread")?;
    click(handle, "history", cx)?;
    loaded_history(handle, entity, cx).await?;
    search_history(handle, entity, "history-fixture", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 24)?,
        "search did not count the complete result set"
    );
    choose_filter(handle, "history-source", 1, cx).await?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 12
            && this
                .history_records
                .iter()
                .all(|record| record.source == "manual"))?,
        "source filter failed"
    );
    choose_filter(handle, "history-status", 3, cx).await?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 6
            && this
                .history_records
                .iter()
                .all(|record| record.status == "failed"))?,
        "status filter failed"
    );
    choose_filter(handle, "history-category", 1, cx).await?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 2
            && this
                .history_records
                .iter()
                .all(|record| record.category == "rename"))?,
        "operation filter failed"
    );
    choose_filter(handle, "history-date", 1, cx).await?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 2
            && this.history_query.from_ms.is_some())?,
        "date filter failed"
    );
    completed.push("history-search-source-status-type-and-time-filters-combine");
    choose_filter(handle, "history-date", 4, cx).await?;
    click(handle, "history-to", cx)?;
    replace_input(handle, entity, "history-to", "2000-01-01", cx)?;
    loaded_history(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .history_total
        == 0
        && this.history_query.to_ms.is_some())?);
    click(handle, "history-from", cx)?;
    replace_input(handle, entity, "history-from", "2001-01-01", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .history_query
        .from_ms
        .is_none())?);
    click(handle, "history-to", cx)?;
    replace_input(handle, entity, "history-to", "2099-12-31", cx)?;
    loaded_history(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .history_total
        == 2
        && this.history_query.from_ms.is_some())?);
    completed.push("custom-local-dates-open-invalid-and-inclusive");
    click(handle, "history-clear-filters", cx)?;
    loaded_history(handle, entity, cx).await?;
    search_history(handle, entity, "no-matching-operation-unique", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_total == 0
            && this.history_records.is_empty())?,
        "empty search retained stale rows"
    );
    theme_menus::bounds(handle, "history-empty-clear")?;
    click(handle, "history-empty-clear", cx)?;
    loaded_history(handle, entity, cx).await?;
    search_history(handle, entity, "succeeded.txt", cx).await?;
    let labels = ax_labels(handle, cx)?;
    ensure!(
        labels
            .iter()
            .any(|label| label.contains("apricot.txt → succeeded.txt")),
        "history changed user names containing machine-status words"
    );
    ensure!(
        !labels.iter().any(|label| label.contains(" succeeded,")
            || label.contains(" skipped,")
            || label.contains(" failed")),
        "history leaked raw aggregate counters"
    );
    completed.push("history-empty-clear-and-user-filenames-preserve-readable-localized-results");
    click(handle, "history-clear-filters", cx)?;
    loaded_history(handle, entity, cx).await?;
    click(handle, ("history-size", 10usize), cx)?;
    loaded_history(handle, entity, cx).await?;
    let first = inspect(handle, entity, cx, |this, _, _| {
        this.history_records[0].id.clone()
    })?;
    click(handle, "history-next", cx)?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_query.offset
            == 10
            && this.history_records.len() == 10
            && this.history_records[0].id != first)?,
        "next page did not change rows"
    );
    click(handle, "history-prev", cx)?;
    loaded_history(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.history_query.offset
            == 0
            && this.history_records[0].id == first)?,
        "previous page did not return to the first row"
    );
    for (width, mode) in [(1200., "light"), (900., "light"), (900., "dark")] {
        handle.update(cx, |_, window, cx| {
            window.resize(size(px(width), px(800.)));
            entity.update(cx, |this, cx| {
                this.settings.set("mode", json!(mode)).unwrap();
                this.apply_theme(cx);
            });
        })?;
        frames(handle, cx).await?;
        let pagination = theme_menus::bounds(handle, "history-pagination")?;
        let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
        ensure!(
            pagination.bottom() <= viewport.height && pagination.top() > viewport.height / 2.,
            "pagination escaped the fixed bottom toolbar"
        );
        let first_row = theme_menus::bounds(handle, ("history-row", 0usize))?;
        ensure!(
            first_row.size.height <= px(88.),
            "history row is not compact"
        );
        polish::capture(handle, &format!("history-{mode}-{width:.0}"), cx)?;
    }
    completed.push("history-pagination-and-page-size-stay-at-bottom-in-wide-and-narrow-themes");
    Ok(())
}

struct EjectCapture;
impl Drop for EjectCapture {
    fn drop(&mut self) {
        volumes::testing::finish_capture();
    }
}

async fn eject(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let external = VolumeInfo {
        name: "External fixture".into(),
        path: "/Volumes/Aether-eject-fixture".into(),
        filesystem: "apfs".into(),
        total_bytes: 1_000_000,
        available_bytes: 500_000,
        read_only: false,
        is_root: false,
        is_external: true,
        can_eject: true,
        mount_source: "/dev/aether-eject-fixture".into(),
        mount_identity: Some(ObjectIdentity::read(root)?),
        eject_uuid: Some("fixture-uuid".into()),
    };
    let mut recovery = external.clone();
    recovery.name = "Recovery".into();
    recovery.path = "/Volumes/Recovery".into();
    recovery.can_eject = false;
    recovery.is_external = false;
    volumes::testing::start_capture(vec![external.clone()]);
    let _capture = EjectCapture;
    entity.update(cx, |this, cx| {
        this.page = Page::Storage;
        this.storage_loading = false;
        this.volumes = vec![recovery, external.clone()];
        cx.notify();
    });
    frames(handle, cx).await?;
    ensure!(
        theme_menus::bounds(handle, ("eject", 0usize)).is_err(),
        "internal/recovery volume rendered an eject control"
    );
    click(handle, ("eject", 1usize), cx)?;
    frames(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::EjectVolume)
            && this
                .pending_volume_eject
                .as_ref()
                .is_some_and(|volume| volume.name == "External fixture"))?,
        "eject did not confirm the selected volume"
    );
    polish::capture(handle, "eject-volume-confirmation", cx)?;
    click(handle, "dialog-cancel", cx)?;
    frames(handle, cx).await?;
    ensure!(
        volumes::testing::finish_capture().is_empty(),
        "cancel dispatched an eject"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.pending_volume_eject.is_none())?,
        "cancel retained pending eject state"
    );
    completed.push("system-volume-has-no-eject-and-confirmation-cancel-never-dispatches");

    volumes::testing::start_capture(vec![external.clone()]);
    click(handle, ("eject", 1usize), cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "captured eject completion", |this| {
        this.dialog.is_none() && !this.dialog_busy && !this.storage_loading
    })
    .await?;
    ensure!(
        volumes::testing::finish_capture() == [external.path.clone()],
        "confirm did not dispatch exactly the selected volume"
    );

    let mut replaced = external.clone();
    replaced.mount_source = "/dev/replaced-fixture".into();
    volumes::testing::start_capture(vec![replaced]);
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.request_volume_eject(external, window, cx)
        });
    })?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "changed-volume rejection", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(
        volumes::testing::finish_capture().is_empty(),
        "changed mount identity dispatched eject"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("eject-confirmation-captures-one-dispatch-and-rejects-replaced-mount");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "dialog/history fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        cx.activate(true);
        window.activate_window();
        entity.update(cx, |this, cx| {
            this.language = crate::i18n::Language::Chinese;
            this.show_preview = false;
            this.set_view(ViewMode::List, cx);
        });
    })?;
    frames(handle, cx).await?;
    dialogs(handle, entity, root, completed, cx).await?;
    history(handle, entity, root, completed, cx).await?;
    eject(handle, entity, root, completed, cx).await
}
