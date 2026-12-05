use super::*;
use aether_core::{
    ConflictStrategy, OperationContext,
    history::HistoryQuery,
    operations::{FileOperation, execute_operation, prepare_operation},
};
use aether_platform::{NativeAtomicFs, NativeTrash};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    for (name, source) in [
        ("history-manual-one.txt", "manual"),
        ("history-manual-two.txt", "manual"),
        ("history-ai.txt", "ai"),
    ] {
        let plan = prepare_operation(
            FileOperation::CreateFile {
                parent: root.into(),
                name: name.into(),
                contents: b"keep this file".to_vec(),
            },
            ConflictStrategy::Abort,
        )?
        .confirm();
        let result = execute_operation(
            &plan,
            &NativeAtomicFs,
            &NativeTrash,
            &OperationContext::default(),
        );
        store.append_history(&result, source, name)?;
    }
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!("light"), cx);
            this.page = Page::History;
            this.history_query = HistoryQuery {
                source: Some("manual".into()),
                limit: 1,
                ..Default::default()
            };
            this.refresh_history(cx);
        });
    })?;
    wait(handle, entity, cx, "filtered history", |this| {
        !this.history_loading && this.history_total == 2
    })
    .await?;
    polish::frames(handle, cx, 20).await?;
    polish::capture(handle, "history-delete-toolbar", cx)?;
    click(handle, "history-delete-records", cx)?;
    wait(handle, entity, cx, "delete confirmation", |this| {
        this.pending_history_delete
            .as_ref()
            .is_some_and(|d| d.len() == 2)
            && !this.dialog_busy
    })
    .await?;
    polish::frames(handle, cx, 15).await?;
    polish::capture(handle, "history-delete-confirm", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        store.history_page(&HistoryQuery::default())?.total == 3,
        "cancel deleted history"
    );
    completed.push("history-toolbar-delete-previews-filtered-total-and-cancel-keeps-records");
    click(handle, "history-delete-records", cx)?;
    wait(handle, entity, cx, "delete confirmation ready", |this| {
        this.pending_history_delete.is_some() && !this.dialog_busy
    })
    .await?;
    polish::frames(handle, cx, 15).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "delete filtered history", |this| {
        this.dialog.is_none() && !this.history_loading && this.history_total == 0
    })
    .await?;
    ensure!(
        store.history_page(&HistoryQuery::default())?.total == 1,
        "deletion ignored source filter"
    );
    ensure!(
        std::fs::read(root.join("history-manual-one.txt"))? == b"keep this file",
        "history deletion changed files"
    );
    completed.push("filtered-deletion-includes-all-pages-and-keeps-files-other-records");
    click(handle, "history-clear-filters", cx)?;
    wait(handle, entity, cx, "remaining history", |this| {
        !this.history_loading && this.history_total == 1
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(700.))))?;
    polish::frames(handle, cx, 18).await?;
    polish::capture(handle, "history-delete-narrow", cx)?;
    click(handle, "history-delete-records", cx)?;
    wait(handle, entity, cx, "delete all confirmation", |this| {
        this.pending_history_delete.is_some() && !this.dialog_busy
    })
    .await?;
    polish::frames(handle, cx, 15).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "empty history", |this| {
        this.dialog.is_none() && !this.history_loading && this.history_total == 0
    })
    .await?;
    ensure!(
        store.history_page(&HistoryQuery::default())?.total == 0,
        "all history was not deleted"
    );
    ensure!(
        root.join("history-ai.txt").exists(),
        "delete all removed the file"
    );
    completed.push("unfiltered-delete-all-and-narrow-toolbar");
    Ok(())
}
