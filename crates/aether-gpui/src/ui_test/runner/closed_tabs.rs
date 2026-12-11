//! Native closed-tab evidence: transfer is silent, menu and shortcut restore
//! the full browsing state, and a last-tab close can be recovered in a new window.
use super::tab_windows::windows;
use super::*;
use crate::state::closed_tabs::{self, ClosedTabs};

fn closed_ids(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<Vec<u64>> {
    inspect(handle, entity, cx, |this, _, app| {
        app.try_global::<ClosedTabs>()
            .map(|history| {
                history
                    .records(&this.paths.data)
                    .iter()
                    .map(|record| record.id)
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn closed_locations(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<Vec<aether_core::Location>> {
    inspect(handle, entity, cx, |this, _, app| {
        app.try_global::<ClosedTabs>()
            .map(|history| {
                history
                    .records(&this.paths.data)
                    .iter()
                    .map(|record| record.location().clone())
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn open_tab_menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.tab_menu(id, window, cx));
    })?;
    Ok(())
}

/// Dispatch a key without drawing the window afterwards. Closing the last tab
/// destroys its window, so the shared `key` helper's trailing draw is invalid.
fn dispatch_key(handle: AnyWindowHandle, key: &'static str, cx: &mut AsyncApp) -> Result<()> {
    let stroke = Keystroke::parse(key)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_keystroke(stroke, cx);
    })?;
    Ok(())
}

async fn other_window(
    excluded: &[WindowId],
    cx: &mut AsyncApp,
) -> Result<(AnyWindowHandle, Entity<Explorer>)> {
    for _ in 0..150 {
        if let Some(found) = windows(cx)
            .into_iter()
            .find(|(handle, _)| !excluded.contains(&handle.window_id()))
        {
            return Ok(found);
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    anyhow::bail!("expected another window")
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "closed-tab fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;

    // Moving a tab between windows must not create a closed-tab record.
    key(handle, "cmd-t", cx)?;
    // 默认新页是 Home；文件浏览恢复夹具须先明确进入目录。
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-alt-shift-n", cx)?;
    let (target_handle, target_entity) = other_window(&[handle.window_id()], cx).await?;
    wait(
        target_handle,
        &target_entity,
        cx,
        "transferred tab",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    ensure!(
        closed_ids(handle, entity, cx)?.is_empty(),
        "tab transfer recorded a closed tab"
    );
    let empty_entries =
        native_menus::interact(handle, None, cx, |cx| open_tab_menu(handle, entity, cx)).await?;
    ensure!(
        empty_entries.contains(&(4, false)) && empty_entries.contains(&(5, false)),
        "empty closed-tab menu was not disabled: {empty_entries:?}"
    );
    completed.push("transfer is silent and the empty closed-tab menu is disabled");

    // Build a target tab with query and a two-column Miller chain, then close it.
    key(target_handle, "cmd-t", cx)?;
    target_handle.update(cx, |_, window, cx| {
        target_entity.update(cx, |this, cx| this.activate_tab(0, window, cx));
    })?;
    go(target_handle, &target_entity, root, cx).await?;
    key(target_handle, "cmd-3", cx)?;
    key(target_handle, "cmd-f", cx)?;
    text(target_handle, "t", cx)?;
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    row(
        target_handle,
        &target_entity,
        "destination",
        Modifiers::default(),
        2,
        cx,
    )?;
    wait(target_handle, &target_entity, cx, "Miller target", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    row(
        target_handle,
        &target_entity,
        "child.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    let before = inspect(target_handle, &target_entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.tab().mode(),
            this.tab().browser().query.clone(),
            this.tab().panes.len(),
            this.tab().active_pane(),
            this.tab()
                .panes
                .iter()
                .map(|pane| (pane.location.clone(), pane.selection.focused.clone()))
                .collect::<Vec<_>>(),
        )
    })?;
    ensure!(
        before.1 == ViewMode::Columns
            && before.2 == "t"
            && before.3 == 2
            && before.4 == 1
            && before.5[1].1.is_some(),
        "fixture did not establish the expected browsing state: {before:?}"
    );
    // Close through the real strip probe, not a direct state mutation.
    click(target_handle, ("close-tab", before.0), cx)?;
    wait(
        target_handle,
        &target_entity,
        cx,
        "target recorded and removed",
        |this| this.tabs.iter().all(|tab| tab.id != before.0),
    )
    .await?;
    let ids = closed_ids(target_handle, &target_entity, cx)?;
    ensure!(ids.len() == 1, "close did not record exactly once: {ids:?}");
    completed.push("real close-button probe records exactly one tab");
    let action = closed_tabs::menu_action(ids[0]).context("menu action encoding")?;

    // Cancelling the native menu must not consume the record.
    let entries = native_menus::interact(target_handle, None, cx, |cx| {
        open_tab_menu(target_handle, &target_entity, cx)
    })
    .await?;
    ensure!(
        entries.contains(&(5, true)) && entries.contains(&(action, true)),
        "closed-tab submenu did not expose the newest record: {entries:?}"
    );
    ensure!(
        closed_ids(target_handle, &target_entity, cx)? == ids,
        "cancelling the native menu consumed a closed-tab record"
    );

    native_menus::interact(target_handle, Some(action), cx, |cx| {
        open_tab_menu(target_handle, &target_entity, cx)
    })
    .await?;
    wait(
        target_handle,
        &target_entity,
        cx,
        "menu-reopened tab",
        |this| {
            this.tabs.len() == 2
                && this.tab().id != before.0
                && this.tab().panes.len() == 2
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|pane| pane.loading == LoadState::Ready)
        },
    )
    .await?;
    let restored = inspect(target_handle, &target_entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.tab().mode(),
            this.tab().browser().query.clone(),
            this.tab().panes.len(),
            this.tab().active_pane(),
            this.tab()
                .panes
                .iter()
                .map(|pane| (pane.location.clone(), pane.selection.focused.clone()))
                .collect::<Vec<_>>(),
        )
    })?;
    ensure!(
        restored.0 != before.0
            && restored.1 == before.1
            && restored.2 == before.2
            && restored.3 == before.3
            && restored.4 == before.4
            && restored.5 == before.5,
        "menu restore lost browsing state: before={before:?}, after={restored:?}"
    );
    ensure!(
        closed_ids(target_handle, &target_entity, cx)?.is_empty(),
        "menu restore did not consume the selected record"
    );
    completed.push(
        "native submenu restores path, query, Miller columns, active column and selection focus once",
    );

    // Closing the restored tab records again; Cmd-Shift-T reopens the newest one.
    key(target_handle, "cmd-w", cx)?;
    wait(
        target_handle,
        &target_entity,
        cx,
        "restored tab closed again",
        |this| this.tabs.len() == 1,
    )
    .await?;
    ensure!(
        closed_ids(target_handle, &target_entity, cx)?.len() == 1,
        "second close was not recorded"
    );
    key(target_handle, "cmd-shift-t", cx)?;
    wait(
        target_handle,
        &target_entity,
        cx,
        "shortcut-reopened tab",
        |this| {
            this.tabs.len() == 2
                && this.tab().browser().query == "t"
                && this.tab().panes.len() == 2
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|pane| pane.loading == LoadState::Ready)
        },
    )
    .await?;
    let shortcut = inspect(target_handle, &target_entity, cx, |this, _, _| {
        (
            this.tab().mode(),
            this.tab().browser().query.clone(),
            this.tab().panes.len(),
            this.tab().active_pane(),
            this.tab()
                .panes
                .iter()
                .map(|pane| (pane.location.clone(), pane.selection.focused.clone()))
                .collect::<Vec<_>>(),
        )
    })?;
    ensure!(
        shortcut.0 == before.1
            && shortcut.1 == before.2
            && shortcut.2 == before.3
            && shortcut.3 == before.4
            && shortcut.4 == before.5,
        "Cmd-Shift-T restore lost browsing state: {shortcut:?}"
    );
    ensure!(
        closed_ids(target_handle, &target_entity, cx)?.is_empty(),
        "Cmd-Shift-T did not consume the newest record"
    );
    completed.push("closing again records again and Cmd-Shift-T restores the newest state");

    // Last-tab close removes a window; a fresh window can recover that tab.
    key(target_handle, "cmd-shift-n", cx)?;
    let (last_handle, last_entity) =
        other_window(&[handle.window_id(), target_handle.window_id()], cx).await?;
    go(last_handle, &last_entity, root, cx).await?;
    wait(last_handle, &last_entity, cx, "last-tab window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let last_location = inspect(last_handle, &last_entity, cx, |this, _, _| {
        this.tab().pane().location.clone()
    })?;
    dispatch_key(last_handle, "cmd-w", cx)?;
    for _ in 0..150 {
        if windows(cx).len() == 2 {
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    ensure!(
        windows(cx).len() == 2,
        "closing the last tab left its empty window behind"
    );
    ensure!(
        closed_locations(target_handle, &target_entity, cx)? == vec![last_location.clone()],
        "closing the last tab did not record its location"
    );

    key(target_handle, "cmd-shift-n", cx)?;
    let (fresh_handle, fresh_entity) =
        other_window(&[handle.window_id(), target_handle.window_id()], cx).await?;
    go(fresh_handle, &fresh_entity, root, cx).await?;
    wait(fresh_handle, &fresh_entity, cx, "fresh window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(fresh_handle, "cmd-shift-t", cx)?;
    wait(
        fresh_handle,
        &fresh_entity,
        cx,
        "last tab recovered in a new window",
        |this| {
            this.tabs.len() == 2
                && this.tab().pane().location == last_location
                && this.tab().pane().loading == LoadState::Ready
        },
    )
    .await?;
    ensure!(
        closed_ids(fresh_handle, &fresh_entity, cx)?.is_empty(),
        "new-window recovery did not consume the record"
    );
    completed.push("closing the last tab is recorded and Cmd-Shift-T recovers it in a new window");
    Ok(())
}
