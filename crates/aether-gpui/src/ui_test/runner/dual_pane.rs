use super::*;

pub(super) async fn right_click_header(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &'static str,
    slot: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let header = theme_menus::bounds(handle, (id, slot))?;
    theme_menus::right_click(handle, header.center(), cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| {
            this.tab().active_browser == this.tab().visible_browsers()[slot]
                && this.pointer.context_target
                    == crate::views::file_actions::FileActionTarget::Directory
        }),
        "right-click on {id} {slot} targeted a different pane"
    );
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 10).await
}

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
    click(handle, "dual-layout", cx)?;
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
        "the separate layout toggle did not open two independent panes"
    );
    completed.push("separate layout toggle opens dual panes");
    for slot in [1, 0] {
        right_click_header(handle, entity, "dual-pane-header", slot, cx).await?;
    }
    completed.push("right-click on each pane header targets its own directory");
    let left_history = inspect(handle, entity, cx, |this, _, _| {
        this.tab().browser_for(0).navigation.history.clone()
    })?;

    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let focused = |index: usize, name: &str| {
                let selection = &this.tab().panes[index].selection;
                selection.selected.is_empty()
                    && selection
                        .focused
                        .as_ref()
                        .is_some_and(|key| key.0 == aether_core::Location::Local(root.join(name)))
            };
            this.tab().active_pane() == 1 && focused(0, "alpha.txt") && focused(1, "beta.txt")
        })?,
        "same-path row clicks changed checkboxes or focused the wrong pane"
    );
    // 行点击只移动焦点；跨栏勾选还须验证另一侧的选区没有被替换。
    shift_selection::check(handle, entity, 0, "alpha.txt", Modifiers::default(), cx)?;
    shift_selection::check(handle, entity, 1, "beta.txt", Modifiers::default(), cx)?;
    shift_selection::expect(handle, entity, 0, &["alpha.txt"], cx)?;
    shift_selection::expect(handle, entity, 1, &["beta.txt"], cx)?;
    completed.push("same-path panes keep separate geometry and selection");
    click(handle, ("dual-copy", 0usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "same-directory transfer was enabled"
    );

    key(handle, "tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().active_pane()
            == 0)?,
        "Tab did not focus the other pane"
    );
    key(handle, "shift-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().active_pane()
            == 1)?,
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
                && this.tab().browser_for(0).navigation.history == left_history
                && this.tab().browser_for(1).navigation.history.len() == 2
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

    check_files(handle, entity, &["alpha.txt"], cx)?;
    click(handle, ("dual-copy", 0usize), cx)?;
    review(handle, entity, cx).await?;
    let folder = root.file_name().unwrap().to_string_lossy();
    let route = format!("左栏「{folder}」 → 右栏「destination」");
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains(&route)),
        "missing opposite pane direction: {route}"
    );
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
    check_files(handle, entity, &["beta.txt"], cx)?;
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
    check_files(handle, entity, &["child.txt"], cx)?;
    // 上一项操作的结果提示位于右下角，等它退出后再点击右栏的移动按钮。
    wait(handle, entity, cx, "previous result toast", |this| {
        this.notice.current.is_none()
    })
    .await?;
    click(handle, ("dual-move", 1usize), cx)?;
    review(handle, entity, cx).await?;
    let route = format!("右栏「destination」 → 左栏「{folder}」");
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains(&route)),
        "missing reverse direction: {route}"
    );
    key(handle, "escape", cx)?;
    ensure!(root.join("destination/child.txt").is_file() && !root.join("child.txt").exists());
    key(handle, "cmd-w", cx)?;
    key(handle, "cmd-shift-t", cx)?;
    wait(handle, entity, cx, "restored dual pane", |this| {
        this.tab().is_dual()
            && this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
            && this.tab().active_pane() == 1
            && this.tab().pane().selection.selected.iter().any(|key| {
                key.0 == aether_core::Location::Local(root.join("destination/child.txt"))
            })
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes[0]
            .location
            == aether_core::Location::Local(root.to_path_buf())
            && this.tab().browser_for(1).navigation.history.len() == 2)?,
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
                && this.tab().active_pane() == 1
        })?,
        "scrolling the inactive pane changed the other pane or keyboard owner"
    );
    completed.push("each pane scrolls independently without stealing keyboard focus");
    click(handle, "dual-layout", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .visible_browsers()
            == [1]
            && this.tab().panes[0].scroll.0.borrow().base_handle.offset().y
                < px(-100.)
            && this.local_directory().as_deref()
                == Some(root.join("destination").as_path()))?,
        "single mode discarded the active right directory"
    );
    key(handle, "cmd-4", cx)?;
    wait(handle, entity, cx, "dual shortcut", |this| {
        this.tab().is_dual()
            && this.tab().panes.len() == 2
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    completed.push("single mode keeps the active directory and Command-4 restores dual layout");
    layout_modes(handle, entity, root, &scrolling, completed, cx).await?;
    Ok(())
}

async fn layout_modes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    scrolling: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("dual-pane-header", 0usize), cx)?;
    go(handle, entity, root, cx).await?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    check_files(handle, entity, &["child.txt"], cx)?;
    shift_selection::expect(handle, entity, 1, &["child.txt"], cx)?;
    let selected = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().selection.selected.clone()
    })?;
    for (key_name, mode) in [
        ("cmd-2", ViewMode::Grid),
        ("cmd-3", ViewMode::Columns),
        ("cmd-1", ViewMode::List),
    ] {
        key(handle, key_name, cx)?;
        polish::frames(handle, cx, 3).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.tab().is_dual()
                    && this.tab().mode() == mode
                    && this.tab().browsers[0].mode == ViewMode::List
                    && this.tab().pane().selection.selected == selected
                    && this.tab().panes[this.tab().pane_for_browser(0)].location
                        == aether_core::Location::Local(root.to_path_buf())
            })?,
            "{key_name} changed layout, opposite mode, directory or selection"
        );
    }
    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 3).await?;
    polish::capture(handle, "dual-list-grid", cx)?;
    let geometry = inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let width = this
            .pointer
            .panes
            .borrow()
            .get(&this.tab().active_pane())
            .unwrap()
            .size
            .width;
        let grid = pane.grid_metrics;
        (width, grid)
    })?;
    ensure!(
        geometry.1.width * geometry.1.columns as f32
            + geometry.1.gap * geometry.1.columns.saturating_sub(1) as f32
            + geometry.1.inset * 2.
            <= f32::from(geometry.0),
        "grid uses the whole window width inside a dual pane"
    );
    completed.push("Command-1/2/3 changes only the active side; grid uses its own viewport");

    key(handle, "cmd-3", cx)?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "right Miller expansion", |this| {
        this.tab().pane_indices(1).len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let right_id = inspect(handle, entity, cx, |this, _, _| this.tab().pane().id)?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    key(handle, "cmd-3", cx)?;
    row(
        handle,
        entity,
        "scroll-fixture",
        Modifiers::default(),
        1,
        cx,
    )?;
    wait(handle, entity, cx, "left Miller expansion", |this| {
        this.tab().pane_indices(0).len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane_indices(1).len() == 2
                && this.tab().panes[this.tab().pane_for_browser(1)].id == right_id
                && this.local_directory().as_deref() == Some(scrolling)
        })?,
        "left Miller expansion truncated the right chain"
    );
    polish::capture(handle, "dual-miller-chains", cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().pane().id
            == right_id)?,
        "switching sides forgot the right active Miller column"
    );
    click(handle, "dual-layout", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            !this.tab().is_dual()
                && this.tab().mode() == ViewMode::Columns
                && this.tab().panes.len() == 4
                && this.tab().visible_browsers() == [1]
                && this.tab().pane().id == right_id
        })?,
        "closing dual layout discarded the active Miller chain"
    );
    completed
        .push("each side keeps a real Miller chain; closing dual layout keeps the active chain");
    Ok(())
}

pub(super) async fn review(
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

pub(super) async fn submit(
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
