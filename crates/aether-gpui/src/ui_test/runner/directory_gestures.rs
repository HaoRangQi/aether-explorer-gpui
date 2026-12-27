use super::*;
use aether_platform::window_drag::double_click_interval;

async fn settle(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    cx.background_executor()
        .timer(double_click_interval() + Duration::from_millis(100))
        .await;
    draw(handle, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let command = Modifiers {
        platform: true,
        ..Modifiers::default()
    };
    for mode in ["cmd-1", "cmd-2", "cmd-3"] {
        go(handle, entity, root, cx).await?;
        key(handle, mode, cx)?;
        polish::frames(handle, cx, 8).await?;
        let source = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
        row(handle, entity, "destination", command, 1, cx)?;
        wait(
            handle,
            entity,
            cx,
            "Cmd directory click opens a tab",
            |this| {
                this.tabs.len() == 2
                    && this.tab().pane().location
                        == aether_core::Location::Local(root.join("destination"))
                    && this.tab().pane().loading == LoadState::Ready
            },
        )
        .await?;
        ensure!(
            tab_windows::windows(cx).len() == 1,
            "single click opened a window"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.tabs[0].id == source
                && this.tabs[0].pane().location
                    == aether_core::Location::Local(root.to_owned()))?,
            "Cmd click navigated its source"
        );
        key(handle, "cmd-w", cx)?;
        wait(handle, entity, cx, "source tab restored", |this| {
            this.tabs.len() == 1 && this.tab().id == source
        })
        .await?;
        row(handle, entity, "destination", command, 1, cx)?;
        row(handle, entity, "destination", command, 2, cx)?;
        settle(handle, cx).await?;
        let windows = tab_windows::windows(cx);
        ensure!(
            windows.len() == 2,
            "Cmd double click did not create exactly one window: {}",
            windows.len()
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1
                && this.tab().id == source)?,
            "double click also created a tab"
        );
        let (target, target_entity) = windows
            .into_iter()
            .find(|(other, _)| other.window_id() != handle.window_id())
            .unwrap();
        wait(
            target,
            &target_entity,
            cx,
            "directory window loaded",
            |this| {
                this.local_directory().as_deref() == Some(root.join("destination").as_path())
                    && this.tab().pane().loading == LoadState::Ready
            },
        )
        .await?;
        target.update(cx, |_, window, _| window.remove_window())?;
        completed.push(match mode {
            "cmd-1" => "list-cmd-click-opens-directory-tab-and-double-click-only-one-window",
            "cmd-2" => "grid-cmd-click-opens-directory-tab-and-double-click-only-one-window",
            _ => "miller-cmd-click-opens-directory-tab-and-double-click-only-one-window",
        });
    }
    key(handle, "cmd-1", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    row(handle, entity, "beta.txt", command, 1, cx)?;
    settle(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .selection
            .selected
            .is_empty()
            && matches!(this.selected().as_slice(), [entry] if entry.display_name == "beta.txt")
            && this.tabs.len() == 1)?,
        "Cmd-clicking a file should only move focus when checkboxes are visible"
    );
    completed.push("file-cmd-click-does-not-check-or-open-tabs");
    std::fs::write(root.join("move-target/visible.txt"), "navigation fixture\n")?;
    row(handle, entity, "destination", command, 1, cx)?;
    go(handle, entity, &root.join("move-target"), cx).await?;
    settle(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1
            && this.local_directory().as_deref()
                == Some(root.join("move-target").as_path()))?,
        "stale click opened after source navigation"
    );
    completed.push("source-navigation-cancels-pending-directory-tab");
    go(handle, entity, root, cx).await?;
    row(handle, entity, "destination", command, 1, cx)?;
    let position = inspect(handle, entity, cx, |this, _, _| {
        let entry = this
            .tab()
            .pane()
            .entries
            .iter()
            .find(|entry| entry.display_name == "destination")
            .unwrap();
        this.pointer.rows.borrow()[&(this.tab().pane().id, entry.key.clone())].center()
    })?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: command,
                click_count: 2,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    settle(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1)?,
        "held second click allowed pending tab"
    );
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: command,
                click_count: 2,
            }),
            cx,
        );
    })?;
    settle(handle, cx).await?;
    let windows = tab_windows::windows(cx);
    ensure!(
        windows.len() == 2 && inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1)?,
        "held double click created wrong destination"
    );
    let (target, _) = windows
        .into_iter()
        .find(|(other, _)| other.window_id() != handle.window_id())
        .unwrap();
    target.update(cx, |_, window, _| window.remove_window())?;
    completed.push("second-mouse-down-cancels-tab-before-long-hold");
    let home = inspect(handle, entity, cx, |this, _, _| this.paths.home.clone())?;
    let position = theme_menus::bounds(handle, ("place", 2usize))?.center();
    pointer(handle, position, command, 1, cx)?;
    wait(handle, entity, cx, "sidebar directory tab", |this| {
        this.tabs.len() == 2
            && this.local_directory().as_deref() == Some(home.as_path())
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-w", cx)?;
    completed.push("sidebar-directory-uses-the-same-cmd-tab-gesture");
    click(handle, "sidebar-home", cx)?;
    wait(handle, entity, cx, "Home recent directory", |this| {
        this.page == Page::Home
            && !this.home.loading
            && this
                .home
                .recents
                .iter()
                .any(|item| item.record.location == aether_core::Location::Local(root.to_owned()))
    })
    .await?;
    let index = inspect(handle, entity, cx, |this, _, _| {
        this.home
            .recents
            .iter()
            .position(|item| item.record.location == aether_core::Location::Local(root.to_owned()))
            .unwrap()
    })?;
    let position = theme_menus::bounds(handle, ("home-recent-open", index))?.center();
    pointer(handle, position, command, 1, cx)?;
    wait(handle, entity, cx, "Home recent directory tab", |this| {
        this.tabs.len() == 2
            && this.page == Page::Files
            && this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs[0].home)?,
        "Home gesture changed its source page"
    );
    completed.push("home-recent-directory-opens-tab-and-retains-home-source");
    polish::capture(handle, "directory-gesture-source-preserved", cx)?;
    Ok(())
}
