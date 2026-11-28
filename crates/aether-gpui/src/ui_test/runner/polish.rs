use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "polish fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, ("place", 2usize), cx)?;
    key(handle, "cmd-2", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode
            == ViewMode::Grid)?,
        "view shortcut stopped working after sidebar button took focus"
    );
    completed.push("view-shortcuts-work-after-sidebar-focus");
    let generation = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().generation
    })?;
    key(handle, "cmd-r", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .generation
            > generation)?,
        "Refresh shortcut stopped after sidebar focus"
    );
    click(handle, ("view", 0usize), cx)?;
    key(handle, "cmd-3", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode
            == ViewMode::Columns)?,
        "view shortcut stopped after toolbar focus"
    );
    completed.push("refresh-and-view-shortcuts-from-sidebar-and-toolbar");
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-1", cx)?;
    key(handle, "escape", cx)?;
    key(handle, "down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .selected()
            .first()
            .map(|entry| &entry.key)
            == this.tab().pane().projected.keys.first())?,
        "first Down skipped the first entry"
    );
    key(handle, "shift-down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 2)?,
        "Shift+Down did not extend"
    );
    key(handle, "shift-up", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 1)?,
        "Shift+Up did not contract"
    );
    key(handle, "end", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .selection
            .focused
            .as_ref()
            == this.tab().pane().projected.keys.last())?,
        "End failed"
    );
    key(handle, "home", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .selection
            .focused
            .as_ref()
            == this.tab().pane().projected.keys.first())?,
        "Home failed"
    );
    completed.push("first-down-shift-range-home-end-native-input");

    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("alternatingFileRows"))?,
        "alternating file rows did not default to enabled"
    );
    click(handle, "alternatingFileRows", cx)?;
    wait(handle, entity, cx, "alternating rows saved off", |this| {
        !this.settings.bool("alternatingFileRows") && !this.settings_dirty && !this.settings_saving
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(|settings| !settings.bool("alternatingFileRows")))?,
        "alternating row preference was not persisted"
    );
    click(handle, "alternatingFileRows", cx)?;
    wait(handle, entity, cx, "alternating rows restored", |this| {
        this.settings.bool("alternatingFileRows") && !this.settings_dirty && !this.settings_saving
    })
    .await?;
    key(handle, "cmd-f", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files)?,
        "search shortcut did not return from Settings to Files"
    );
    completed.push("alternating-row-setting-default-toggle-and-persistence");

    click(handle, "toolbar-ai-assistant", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::AI))?,
        "toolbar AI action did not open the assistant"
    );
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "toolbar AI dialog did not close"
    );
    completed.push("toolbar-ai-assistant-opens-and-closes");

    key(handle, "escape", cx)?;
    click(handle, "more-actions", cx)?;
    key(handle, "home", cx)?;
    for _ in 0..3 {
        key(handle, "down", cx)?;
    }
    key(handle, "enter", cx)?;
    frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this.dialog
            == Some(Dialog::NewFile)
            && this.form["name"].focus_handle(cx).is_focused(window))?,
        "new-file dialog did not open with input focus"
    );
    capture(handle, "new-file-dialog", cx)?;
    text(handle, "layout-fixture.txt", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.input("name", cx)
            == "layout-fixture.txt")?,
        "new-file input lost text after the layout change"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("new-file-dialog-layout-and-input-focus");

    key(handle, "cmd-t", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 2)?,
        "Cmd+T failed"
    );
    key(handle, "cmd-w", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 1)?,
        "Cmd+W did not close extra tab"
    );
    completed.push("cmd-t-cmd-w-tab-lifecycle");
    input_scope(handle, entity, root, completed, cx).await?;
    motion(handle, entity, completed, cx).await?;
    scrolling(handle, entity, root, completed, cx).await?;
    click(handle, "storage", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Storage)?,
        "workspace footer Storage did not open storage view"
    );
    completed.push("workspace-storage-footer-navigation");
    Ok(())
}

pub(super) fn capture(handle: AnyWindowHandle, name: &str, cx: &mut AsyncApp) -> Result<()> {
    let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") else {
        return Ok(());
    };
    let directory = PathBuf::from(directory);
    std::fs::create_dir_all(&directory)?;
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        window
            .render_to_image()?
            .save(directory.join(format!("{name}.png")))?;
        if let Some(tree) = window.debug_a11y_tree_json() {
            std::fs::write(directory.join(format!("{name}-ax.json")), tree)?;
        }
        Ok(())
    })??;
    Ok(())
}

async fn input_scope(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, "beta", cx)?;
    key(handle, "cmd-a", cx)?;
    key(handle, "backspace", cx)?;
    key(handle, "cmd-backspace", cx)?;
    key(handle, "cmd-down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this.dialog.is_none()
            && this.search_input.focus_handle(cx).is_focused(window))?,
        "file commands escaped the search input"
    );
    wait(
        handle,
        entity,
        cx,
        "cleared search restores all entries",
        |this| this.tab().query.is_empty() && this.tab().pane().projected.keys.len() == 5,
    )
    .await?;
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "/tmp/cancelled-path", cx)?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.path_editing
            && this.local_directory().as_deref() == Some(root))?,
        "Escape navigated instead of cancelling the path edit"
    );
    ensure!(
        root.join("alpha.txt").is_file() && root.join("beta.txt").is_file(),
        "text editing altered files"
    );
    completed.push("search-path-editing-does-not-trigger-file-commands");
    Ok(())
}

pub(super) async fn frames(handle: AnyWindowHandle, cx: &mut AsyncApp, count: usize) -> Result<()> {
    for _ in 0..count {
        cx.background_executor()
            .timer(Duration::from_millis(16))
            .await;
        draw(handle, cx)?;
    }
    Ok(())
}

async fn motion(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let original_reduce = cx.update(|cx| cx.reduce_motion());
    cx.update(|cx| cx.set_reduce_motion(false));
    click(handle, ("place", 2usize), cx)?;
    frames(handle, cx, 40).await?;
    crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow_mut().clear());
    click(handle, ("place", 4usize), cx)?;
    frames(handle, cx, 1).await?;
    let forward = crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow().clone());
    ensure!(
        forward
            .iter()
            .any(|(value, target)| (value - target).abs() > 1.),
        "sidebar selection jumped straight to destination instead of animating"
    );
    click(handle, ("place", 2usize), cx)?;
    frames(handle, cx, 1).await?;
    capture(handle, "navigation-in-flight", cx)?;
    frames(handle, cx, 40).await?;
    let animated = crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow().clone());
    let &(value, target) = animated.last().context("no sidebar motion samples")?;
    ensure!(
        (value - target).abs() < 1.,
        "retargeted sidebar did not settle"
    );
    capture(handle, "navigation-settled", cx)?;
    cx.update(|cx| cx.set_reduce_motion(true));
    crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow_mut().clear());
    click(handle, ("place", 4usize), cx)?;
    frames(handle, cx, 2).await?;
    let reduced = crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow().clone());
    ensure!(
        !reduced.is_empty()
            && reduced
                .iter()
                .all(|(value, target)| (value - target).abs() < 0.1),
        "Reduce Motion left a spatial transition running: {reduced:?}"
    );
    if let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") {
        std::fs::write(
            PathBuf::from(directory).join("navigation-motion.json"),
            serde_json::to_vec_pretty(&json!({"animated":animated,"reduced":reduced}))?,
        )?;
    }
    cx.update(|cx| cx.set_reduce_motion(original_reduce));
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files)?,
        "navigation left files page"
    );
    completed.push("sidebar-spatial-intermediate-frames-retarget-settle-reduce-motion");
    Ok(())
}

fn drag(
    handle: AnyWindowHandle,
    from: Point<Pixels>,
    to: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        let modifiers = Modifiers::default();
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: from,
                modifiers,
                pressed_button: None,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: from,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    for step in 1..=6 {
        let position = from + (to - from) * (step as f32 / 6.);
        handle.update(cx, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    modifiers: Modifiers::default(),
                    pressed_button: Some(MouseButton::Left),
                }),
                cx,
            );
        })?;
        draw(handle, cx)?;
    }
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: to,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}

fn vertical_drag(handle: AnyWindowHandle, bounds: Bounds<Pixels>, cx: &mut AsyncApp) -> Result<()> {
    drag(
        handle,
        point(bounds.right() - px(8.), bounds.top() + px(16.)),
        point(bounds.right() - px(8.), bounds.bottom() - px(20.)),
        cx,
    )
}

pub(super) fn move_pointer(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers: Modifiers::default(),
                pressed_button: None,
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}

async fn scrolling(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let long = root.join("scroll-fixture");
    let nested = long.join("columns-1/columns-2/columns-3");
    std::fs::create_dir_all(&nested)?;
    std::fs::write(nested.join("leaf.txt"), "column fixture")?;
    for i in 0..70 {
        std::fs::write(long.join(format!("item-{i:02}.txt")), "scroll fixture")?;
    }
    go(handle, entity, &long, cx).await?;
    key(handle, "cmd-1", cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.sidebar_scroll_for_test().bounds(),
            this.tab().pane().scroll.0.borrow().base_handle.bounds(),
        )
    })?;
    move_pointer(handle, point(px(900.), px(20.)), cx)?;
    frames(handle, cx, 2).await?;
    capture(handle, "scrollbars-idle", cx)?;
    move_pointer(handle, before.0.center(), cx)?;
    frames(handle, cx, 2).await?;
    capture(handle, "sidebar-hover", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            (
                this.sidebar_scroll_for_test().bounds(),
                this.tab().pane().scroll.0.borrow().base_handle.bounds(),
            )
        })? == before,
        "hovering the scroll region shifted viewport layout"
    );
    completed.push("scrollbar-hover-keeps-sidebar-and-file-geometry-fixed");
    row(handle, entity, "item-00.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-i", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.show_preview)?,
        "inspector shortcut did not open"
    );
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(900.), px(600.)));
        window.draw(cx).clear(cx);
    })?;
    frames(handle, cx, 3).await?;
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        this.assets.preview_scroll.bounds()
    })?;
    vertical_drag(handle, bounds, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .preview_scroll
            .offset()
            .y
            < px(-100.))?,
        "inspector scrollbar thumb did not scroll"
    );
    capture(handle, "inspector-actions-narrow", cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("polish accessibility regression requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let nodes = tree["nodes"].as_object().context("AX tree has no nodes")?;
    for (id, label) in [
        ("inspector-copy-to", "复制到…"),
        ("inspector-rename", "重命名"),
        ("inspector-trash", "废纸篓"),
        ("inspector-quicklook", "Quick Look"),
        ("inspector-finder", "Finder"),
        ("inspector-favorite", "收藏"),
        ("inspector-tag", "标签"),
        ("inspector-open", "打开"),
        ("inspector-terminal", "在终端中打开"),
    ] {
        ensure!(
            nodes
                .values()
                .any(|node| node["element_id"] == format!("Name(\"{id}\")")
                    && node["aria"]["role"] == "Button"
                    && node["aria"]["label"] == label),
            "missing AX button name for {id}"
        );
    }
    ensure!(
        nodes
            .values()
            .any(|node| node["element_id"] == "Name(\"inspector-open-with\")"
                && node["aria"]["label"].as_str().is_some_and(|label| label
                    .starts_with("打开方式: ")
                    && label.len() > "打开方式: ".len())),
        "default application button has no accessible application name"
    );
    completed.push("inspector-ten-buttons-export-accessible-names");
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    vertical_drag(
        handle,
        Bounds::from_corners(
            bounds.origin + point(px(0.), px(34.)),
            bounds.bottom_right(),
        ),
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .offset()
            .y
            < px(-100.))?,
        "file list scrollbar thumb did not scroll"
    );
    drag(
        handle,
        point(bounds.left() + px(20.), bounds.bottom() - px(8.)),
        point(bounds.right() - px(30.), bounds.bottom() - px(8.)),
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .table_scroll
            .offset()
            .x
            < px(-30.))?,
        "narrow file table horizontal scrollbar did not scroll"
    );
    capture(handle, "list-narrow-scrolled", cx)?;
    completed.push("900x600-inspector-and-table-vertical-horizontal-thumb-drag");
    key(handle, "cmd-i", cx)?;
    key(handle, "cmd-2", cx)?;
    key(handle, "home", cx)?;
    frames(handle, cx, 3).await?;
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    eprintln!(
        "AETHER_POLISH_GRID_DRAG bounds={bounds:?} before={:?}",
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .offset())?
    );
    vertical_drag(handle, bounds, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .offset()
            .y
            < px(-100.))?,
        "grid scrollbar thumb did not scroll; bounds={bounds:?}, offset={:?}",
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .offset())?
    );
    capture(handle, "grid-scrolled", cx)?;
    completed.push("grid-scrollbar-thumb-drag");
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        window.draw(cx).clear(cx);
    })?;
    frames(handle, cx, 3).await?;
    go(handle, entity, &long, cx).await?;
    key(handle, "cmd-3", cx)?;
    key(handle, "home", cx)?;
    for (i, name) in ["columns-1", "columns-2", "columns-3"]
        .into_iter()
        .enumerate()
    {
        row(handle, entity, name, Modifiers::default(), 1, cx)?;
        wait(handle, entity, cx, "expanded Miller column", |this| {
            this.tab().panes.len() == i + 2 && this.tab().pane().loading == LoadState::Ready
        })
        .await?;
    }
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        this.assets.columns_scroll.bounds()
    })?;
    drag(
        handle,
        point(bounds.left() + px(24.), bounds.bottom() - px(8.)),
        point(bounds.right() - px(24.), bounds.bottom() - px(8.)),
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .columns_scroll
            .offset()
            .x
            < px(-30.))?,
        "Miller horizontal scrollbar did not scroll"
    );
    capture(handle, "miller-four-columns-scrolled", cx)?;
    completed.push("miller-four-column-expansion-and-horizontal-thumb-drag");
    let sidebar = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_scroll_for_test()
    })?;
    vertical_drag(handle, sidebar.bounds(), cx)?;
    ensure!(
        sidebar.offset().y < px(-50.),
        "sidebar scrollbar thumb did not scroll"
    );
    capture(handle, "sidebar-scrolled", cx)?;
    click(handle, "tag-red", cx)?;
    wait(handle, entity, cx, "tag directory", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().title() == "红色"
    })
    .await?;
    capture(handle, "tag-display-title", cx)?;
    completed.push("sidebar-thumb-drag-and-tag-display-title-native-consumers");
    Ok(())
}
