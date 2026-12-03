use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "dual-pane fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    // 留一个原标签，后面从真实关闭入口验证完整双栏恢复。
    key(handle, "cmd-t", cx)?;
    go(handle, entity, root, cx).await?;
    click(handle, ("view", 3usize), cx)?;
    wait(handle, entity, cx, "both dual panes ready", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready && pane.projected.indices.len() == 5)
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes.len())? == 2,
        "the fourth view button did not open two independent panes"
    );
    completed.push("fourth view button opens dual panes");
    let left_history = inspect(handle, entity, cx, |this, _, _| {
        this.tab().browser_for(0).history.clone()
    })?;

    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().active_pane == 1
                && this.tab().panes[0]
                    .selection
                    .selected
                    .iter()
                    .any(|key| key.0 == aether_core::Location::Local(root.join("alpha.txt")))
                && this.tab().panes[1]
                    .selection
                    .selected
                    .iter()
                    .any(|key| key.0 == aether_core::Location::Local(root.join("beta.txt")))
        })?,
        "same-path panes shared row geometry or selection"
    );
    completed.push("same-path panes keep separate geometry and selection");
    click(handle, ("dual-copy", 0usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "same-directory transfer was enabled"
    );

    key(handle, "tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().active_pane == 0)?,
        "Tab did not focus the other pane"
    );
    key(handle, "shift-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().active_pane == 1)?,
        "Shift-Tab did not return focus"
    );
    row(handle, entity, "destination", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "right navigation", |this| {
        this.tab().panes[1].location == aether_core::Location::Local(root.join("destination"))
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().panes[0].location == aether_core::Location::Local(root.to_path_buf())
                && this.tab().browser_for(0).history == left_history
                && this.tab().browser_for(1).history.len() == 2
        })?,
        "navigation changed the opposite pane or its history"
    );
    key(handle, "cmd-[", cx)?;
    wait(handle, entity, cx, "right history back", |this| {
        this.tab().panes[1].location == aether_core::Location::Local(root.to_path_buf())
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-]", cx)?;
    wait(handle, entity, cx, "right history forward", |this| {
        this.tab().panes[1].location == aether_core::Location::Local(root.join("destination"))
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    completed.push("keyboard pane switching and independent navigation histories");

    click(handle, ("dual-pane-header", 0usize), cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, "alpha", cx)?;
    // 在 debounce 到期前换栏；旧栏仍须按自身查询完成投影。
    click(handle, ("dual-pane-header", 1usize), cx)?;
    wait(handle, entity, cx, "inactive pane query", |this| {
        this.tab().panes[0].projected.indices.len() == 1
            && this.tab().browser_for(0).query == "alpha"
            && this.tab().browser_for(1).query.is_empty()
            && this.tab().panes[1].projected.indices.len() == 1
    })
    .await?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    key(handle, "cmd-f", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "beta", cx)?;
    wait(handle, entity, cx, "left replacement query", |this| {
        this.tab().panes[0].projected.indices.len() == 1
            && this.tab().panes[0].projected.keys[0].0
                == aether_core::Location::Local(root.join("beta.txt"))
    })
    .await?;
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "left query cleared", |this| {
        this.tab().panes[0].projected.indices.len() == 5
    })
    .await?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    completed.push("search follows focus and inactive completion keeps its target pane");

    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, ("dual-copy", 0usize), cx)?;
    review(handle, entity, cx).await?;
    ensure!(
        !root.join("destination/alpha.txt").exists(),
        "copy ran before confirmation"
    );
    key(handle, "escape", cx)?;
    ensure!(
        !root.join("destination/alpha.txt").exists(),
        "cancelled copy changed files"
    );
    click(handle, ("dual-copy", 0usize), cx)?;
    review(handle, entity, cx).await?;
    submit(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("destination/alpha.txt"))? == b"alpha fixture\n"
            && root.join("alpha.txt").exists(),
        "cross-pane copy changed bytes or removed its source"
    );
    wait(
        handle,
        entity,
        cx,
        "destination watcher after copy",
        |this| {
            this.tab().panes[1]
                .entries
                .iter()
                .any(|entry| entry.display_name == "alpha.txt")
        },
    )
    .await?;
    completed.push("cross-pane copy uses preflight and confirmation; cancellation is inert");

    click(handle, ("dual-copy", 0usize), cx)?;
    wait(handle, entity, cx, "cross-pane conflict", |this| {
        !this.dialog_busy && this.operation_conflict
    })
    .await?;
    ensure!(
        root.join("alpha.txt").exists(),
        "conflicting copy changed its source"
    );
    key(handle, "escape", cx)?;
    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    click(handle, ("dual-move", 0usize), cx)?;
    review(handle, entity, cx).await?;
    submit(handle, entity, cx).await?;
    ensure!(
        !root.join("beta.txt").exists()
            && std::fs::read(root.join("destination/beta.txt"))? == b"beta fixture\n",
        "cross-pane move did not complete"
    );
    wait(handle, entity, cx, "both watchers after move", |this| {
        !this.tab().panes[0]
            .entries
            .iter()
            .any(|entry| entry.display_name == "beta.txt")
            && this.tab().panes[1]
                .entries
                .iter()
                .any(|entry| entry.display_name == "beta.txt")
    })
    .await?;
    completed.push("cross-pane move and conflicts reuse recorded tasks and update both panes");

    click(handle, ("dual-pane-header", 1usize), cx)?;
    row(handle, entity, "child.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-w", cx)?;
    key(handle, "cmd-shift-t", cx)?;
    wait(handle, entity, cx, "restored dual pane", |this| {
        this.tab().mode == ViewMode::Dual
            && this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
            && this.tab().active_pane == 1
            && this.tab().pane().selection.selected.iter().any(|key| {
                key.0 == aether_core::Location::Local(root.join("destination/child.txt"))
            })
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes[0]
            .location
            == aether_core::Location::Local(root.to_path_buf())
            && this.tab().browser_for(1).history.len() == 2)?,
        "closed-tab restore lost dual navigation state"
    );
    completed.push("closing and reopening restores both panes and their active side");

    if inspect(handle, entity, cx, |this, _, _| {
        this.notice.current.is_some()
    })? {
        click(handle, "dismiss-notice", cx)?;
    }

    for (width, height, label) in [
        (900., 600., "dual-pane-narrow"),
        (1200., 800., "dual-pane-wide"),
    ] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 6).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                let bounds = this.pointer.panes.borrow();
                let left = bounds.get(&0).unwrap();
                let right = bounds.get(&1).unwrap();
                left.size.width >= px(240.)
                    && right.size.width >= px(240.)
                    && left.right() <= right.left()
            })?,
            "{label}: panes overlap or lose usable width"
        );
        polish::capture(handle, label, cx)?;
    }
    completed.push("900x600 and 1200x800 panes fit without overlap");

    let scrolling = root.join("scroll-fixture");
    std::fs::create_dir(&scrolling)?;
    for index in 0..240 {
        std::fs::write(
            scrolling.join(format!("scroll-{index:03}.txt")),
            b"scroll fixture\n",
        )?;
    }
    click(handle, ("dual-pane-header", 0usize), cx)?;
    go(handle, entity, &scrolling, cx).await?;
    wait(handle, entity, cx, "scrolling pane loaded", |this| {
        this.tab().panes[0].projected.indices.len() == 240
    })
    .await?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    let (position, before_right) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().panes[0]
                .scroll
                .0
                .borrow()
                .base_handle
                .bounds()
                .center(),
            this.tab().panes[1].scroll.0.borrow().base_handle.offset().y,
        )
    })?;
    zoom::scroll(
        handle,
        position,
        ScrollDelta::Lines(point(0., -10.)),
        false,
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().panes[0].scroll.0.borrow().base_handle.offset().y < px(-100.)
                && this.tab().panes[1].scroll.0.borrow().base_handle.offset().y == before_right
                && this.tab().active_pane == 1
        })?,
        "scrolling the inactive pane changed the other pane or keyboard owner"
    );
    completed.push("each pane scrolls independently without stealing keyboard focus");
    click(handle, ("view", 0usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes.len() == 1
            && this.local_directory().as_deref()
                == Some(root.join("destination").as_path()))?,
        "single mode discarded the active right directory"
    );
    key(handle, "cmd-4", cx)?;
    wait(handle, entity, cx, "dual shortcut", |this| {
        this.tab().mode == ViewMode::Dual
            && this.tab().panes.len() == 2
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    completed.push("single mode keeps the active directory and Command-4 restores dual layout");
    Ok(())
}

async fn review(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "cross-pane transfer review", |this| {
        this.dialog == Some(Dialog::TransferTarget)
            && !this.dialog_busy
            && this.operation_plan.is_some()
    })
    .await
}

async fn submit(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "cross-pane task completion", |this| {
        this.dialog.is_none()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await
}
