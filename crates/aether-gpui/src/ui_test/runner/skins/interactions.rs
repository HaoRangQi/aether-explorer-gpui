use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    toolbar_layout::overflow_item(handle, entity, "tasks", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.task_panel_open)?);
    ensure!(plugin_rows::present(handle, "active-tasks-panel", cx)?);
    click(handle, "close-tasks", cx)?;
    polish::frames(handle, cx, 8).await?;
    if inspect(handle, entity, cx, |this, _, _| this.more_menu)? {
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 8).await?;
    }
    for (index, mode) in [(1usize, ViewMode::Grid), (0usize, ViewMode::List)] {
        click(handle, ("view", index), cx)?;
        wait(handle, entity, cx, "sidebar view switch", |this| {
            this.tab().mode() == mode
        })
        .await?;
    }
    controls::run(handle, entity, completed, cx).await?;
    usability::search(handle, entity, completed, cx).await?;
    let original = inspect(handle, entity, cx, |this, _, _| {
        (this.tabs.len(), this.tab().id)
    })?;
    click(handle, "vertical-tabs-collapse", cx)?;
    polish::frames(handle, cx, 12).await?;
    let new_id = inspect(handle, entity, cx, |this, _, _| {
        ensure!(this.tabs.len() == original.0 + 1 && this.tab().id != original.1);
        Ok(this.tab().id)
    })??;
    click(handle, ("close-tab", new_id), cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        (this.tabs.len(), this.tab().id) == original
    })?);
    completed.push("sidebar-more-search-views-and-new-tab-use-shared-actions");
    Ok(())
}
