use super::*;
use crate::views::file_actions::FileAction;
use aether_core::{ItemOutcome, TaskState, history::HistoryQuery};

async fn review(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.run_file_action(FileAction::PermanentDelete, window, cx)
        })
    })?;
    wait(handle, entity, cx, "permanent delete inventory", |this| {
        this.permanent_delete_ready()
    })
    .await?;
    polish::frames(handle, cx, 12).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "delete fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .file_action_enabled(FileAction::PermanentDelete))?,
        "permanent delete is enabled by default"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.run_file_action(FileAction::PermanentDelete, window, cx)
        })
    })?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?
            && root.join("alpha.txt").exists(),
        "disabled delete opened or changed files"
    );
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.page = Page::Settings;
            this.settings_section = 1;
            cx.notify();
        })
    })?;
    category_settings::reveal_setting(handle, 1, "enablePermanentDelete", cx)?;
    click(handle, "enablePermanentDelete", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .unwrap()
            .bool("enablePermanentDelete"))?,
        "delete preference did not persist"
    );
    completed.push("permanent-delete-hidden-and-inert-by-default-explicit-setting-persists");

    review(handle, entity, cx).await?;
    polish::capture(handle, "permanent-delete-confirmation", cx)?;
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains("已选 1 项") && s.contains("含子项共 1 项") && s.contains("14 B"))
    );
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        root.join("alpha.txt").exists()
            && inspect(handle, entity, cx, |this, _, _| this.dialog
                == Some(Dialog::PermanentDelete))?,
        "unfocused Enter executed permanent delete"
    );
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        root.join("alpha.txt").exists()
            && inspect(handle, entity, cx, |this, _, _| this
                .operation_plan
                .is_none())?,
        "Cancel changed data or retained delete plan"
    );
    completed
        .push("dedicated-confirmation-requires-deliberate-action-cancel-and-enter-preserve-file");

    review(handle, entity, cx).await?;
    key(handle, "escape", cx)?;
    ensure!(
        root.join("alpha.txt").exists()
            && entity.read_with(cx, |this, _| this.dialog.is_none()
                && this.operation_plan.is_none())
    );
    completed.push("escape-discards-inventory-without-deleting");

    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let before = store.history_page(&HistoryQuery::default())?.total;
    review(handle, entity, cx).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "permanent deletion task", |this| {
        this.dialog.is_none()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        !root.join("alpha.txt").exists(),
        "confirmed delete retained file"
    );
    let history = store.history_page(&HistoryQuery::default())?;
    ensure!(
        history.total == before + 1 && history.records[0].status == "success",
        "confirmed delete did not record one successful task"
    );
    ensure!(
        !history.records[0].can_undo,
        "permanent deletion incorrectly offers undo"
    );
    let tasks = inspect(handle, entity, cx, |this, _, _| {
        this.services.tasks.snapshot()
    })?;
    ensure!(
        tasks.iter().any(
            |task| task
                .result
                .as_ref()
                .is_some_and(|result| result.state == TaskState::Succeeded
                    && result
                        .effects
                        .iter()
                        .any(|effect| effect.outcome == ItemOutcome::Deleted))
        ),
        "deleted result missing"
    );
    completed.push("confirmed-permanent-delete-uses-recorded-task-refresh-and-unavailable-undo");
    Ok(())
}
