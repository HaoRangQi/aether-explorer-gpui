use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-2", cx)?;
    let source = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    let entries = native_menus::interact(handle, None, cx, |cx| {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.tab_menu(source, window, cx))
        })?;
        Ok(())
    })
    .await?;
    ensure!(
        entries.contains(&(6, true)),
        "tab context menu has no enabled Duplicate tab item: {entries:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1)?,
        "cancelling context menu created a tab"
    );
    native_menus::interact(handle, Some(6), cx, |cx| {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.tab_menu(source, window, cx))
        })?;
        Ok(())
    })
    .await?;
    wait(handle, entity, cx, "duplicated tab", |this| {
        this.tabs.len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.active_tab == 1
            && this.tabs[0].id == source
            && this.tab().id != source
            && this.tabs[0].pane().location == this.tab().pane().location
            && this.tab().mode() == ViewMode::Grid)?,
        "duplicate lost location or view, or reused identity"
    );
    go(handle, entity, &root.join("destination"), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs[0]
            .pane()
            .location
            == aether_core::Location::Local(root.to_owned())
            && this.tabs[0].browser().navigation.history.last()
                != this.tab().browser().navigation.history.last())?,
        "duplicate navigation changed its source"
    );
    polish::capture(handle, "duplicated-tab-independent-navigation", cx)?;
    completed
        .push("native-tab-menu-duplicate-has-fresh-identity-same-view-and-independent-navigation");
    Ok(())
}
