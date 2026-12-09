use super::*;
use aether_core::{
    ConflictStrategy, ItemOutcome, ObjectIdentity,
    operations::{FileOperation, prepare_operation},
};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "file list ready", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let fixture = root.join(format!("transfer-tracking-{}", uuid::Uuid::new_v4()));
    let destination = fixture.join("destination");
    std::fs::create_dir_all(&destination)?;
    let source = fixture.join("copy.bin");
    std::fs::write(&source, vec![0x61; 64 * 1024])?;
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source.clone()],
            target_dir: destination.clone(),
        },
        ConflictStrategy::Abort,
    )?;
    let copy_id = plan.id.clone();
    ensure!(
        entity.update(cx, |this, cx| this
            .submit_recorded_plan(plan, None, None, cx)),
        "real copy was not submitted through the file-operation task owner"
    );
    wait(handle, entity, cx, "real copy task and history", |this| {
        this.services
            .tasks
            .task(&copy_id)
            .is_some_and(|task| task.state.is_terminal())
            && this
                .services
                .store
                .history_session(&copy_id)
                .is_ok_and(|session| session.is_some())
    })
    .await?;
    let copied = inspect(handle, entity, cx, |this, _, _| {
        this.services.tasks.task(&copy_id)
    })?
    .context("real copy task missing")?;
    ensure!(
        copied.progress.bytes_completed == 64 * 1024
            && copied.progress.bytes_total == Some(64 * 1024),
        "real copy byte progress is not cumulative/complete: {:?}",
        copied.progress
    );
    ensure!(
        std::fs::read(&source)? == std::fs::read(destination.join("copy.bin"))?,
        "real copied bytes differ"
    );

    let move_source = fixture.join("move.bin");
    std::fs::write(&move_source, vec![0x62; 32 * 1024])?;
    let identity = ObjectIdentity::read(&move_source)?;
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![move_source.clone()],
            target_dir: destination.clone(),
        },
        ConflictStrategy::Abort,
    )?;
    let move_id = plan.id.clone();
    ensure!(
        entity.update(cx, |this, cx| this
            .submit_recorded_plan(plan, None, None, cx)),
        "same-volume move was not submitted"
    );
    wait(handle, entity, cx, "metadata move terminal", |this| {
        this.services
            .tasks
            .task(&move_id)
            .is_some_and(|task| task.state.is_terminal())
    })
    .await?;
    let moved = inspect(handle, entity, cx, |this, _, _| {
        this.services.tasks.task(&move_id)
    })?
    .context("move task missing")?;
    ensure!(
        moved.progress.bytes_completed == 0 && moved.progress.bytes_total.is_none(),
        "metadata move falsely reported copied bytes"
    );
    ensure!(
        moved.result.as_ref().is_some_and(|result| result
            .effects
            .iter()
            .any(|effect| effect.outcome == ItemOutcome::Moved)),
        "same-volume move did not use move outcome"
    );
    ensure!(
        !move_source.exists()
            && identity.same_object(&ObjectIdentity::read(&destination.join("move.bin"))?),
        "same-volume move did not preserve the object identity"
    );

    click(handle, "transfer-manager", cx)?;
    polish::frames(handle, cx, 12).await?;
    settings_controls::bounds(handle, "active-tasks-panel")?;
    settings_controls::bounds(handle, "tasks-history")?;
    settings_controls::bounds(handle, format!("task-row:{move_id}"))?;
    settings_controls::bounds(handle, format!("task-status:{move_id}"))?;
    settings_controls::bounds(handle, format!("task-row:{copy_id}"))?;
    settings_controls::bounds(handle, format!("task-status:{copy_id}"))?;
    settings_controls::bounds(handle, format!("task-progress:{copy_id}"))?;
    ensure!(
        settings_controls::bounds(handle, format!("stop-task:{copy_id}")).is_err(),
        "terminal copy still offers Stop"
    );
    polish::capture(handle, "transfer-tracking-completed", cx)?;
    click(handle, "tasks-history", cx)?;
    wait(handle, entity, cx, "operation history opened", |this| {
        this.page == Page::History
    })
    .await?;
    completed.push("actual-copy-progress-history-and-completed-panel");
    completed.push("same-volume-move-completes-without-fake-byte-progress");
    Ok(())
}
