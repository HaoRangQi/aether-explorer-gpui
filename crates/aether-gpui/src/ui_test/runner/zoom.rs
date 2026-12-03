use super::*;

fn percent(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    key: &str,
    cx: &mut AsyncApp,
) -> Result<f64> {
    inspect(handle, entity, cx, |this, _, _| this.settings.number(key))
}

fn entry_bounds(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<Bounds<Pixels>> {
    inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let entry = pane
            .entries
            .iter()
            .find(|entry| entry.display_name == name)?;
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, entry.key.clone()))
            .copied()
    })?
    .with_context(|| format!("{name} has no rendered bounds"))
}

pub(super) fn scroll(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    delta: ScrollDelta,
    command: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let modifiers = Modifiers {
        platform: command,
        ..Default::default()
    };
    polish::move_pointer(handle, position, cx)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position,
                delta,
                modifiers,
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}

fn offset(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<Pixels> {
    inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().scroll.0.borrow().base_handle.offset().y
    })
}

async fn mode_inputs(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    mode_key: &'static str,
    setting: &str,
    capture: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, mode_key, cx)?;
    let mode = inspect(handle, entity, cx, |this, _, _| this.tab().mode)?;
    key(handle, "home", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let before = entry_bounds(handle, entity, "alpha.txt", cx)?;
    let selected = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().selection.selected.clone()
    })?;
    key(handle, "+", cx)?;
    ensure!(
        percent(handle, entity, setting, cx)? == 110.,
        "+ did not zoom {setting}"
    );
    ensure!(
        entry_bounds(handle, entity, "alpha.txt", cx)?.size.height > before.size.height,
        "{setting} changed the setting without changing actual item geometry"
    );
    key(handle, "-", cx)?;
    key(handle, "shift-=", cx)?;
    ensure!(
        percent(handle, entity, setting, cx)? == 110.,
        "Command+Shift+= did not zoom {setting}"
    );
    key(handle, "cmd--", cx)?;
    ensure!(
        percent(handle, entity, setting, cx)? == 100.,
        "Command+- did not zoom {setting}"
    );
    let position = inspect(handle, entity, cx, |this, _, _| {
        this.tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .bounds()
            .center()
    })?;
    let before_scroll = offset(handle, entity, cx)?;
    scroll(
        handle,
        position,
        ScrollDelta::Lines(point(0., 1.)),
        true,
        cx,
    )?;
    ensure!(
        percent(handle, entity, setting, cx)? == 110.,
        "Command+wheel did not zoom {setting}"
    );
    ensure!(
        offset(handle, entity, cx)? == before_scroll,
        "Command+wheel also scrolled {setting}"
    );
    scroll(
        handle,
        position,
        ScrollDelta::Lines(point(0., -1.)),
        true,
        cx,
    )?;
    scroll(
        handle,
        position,
        ScrollDelta::Pixels(point(px(0.), px(18.))),
        true,
        cx,
    )?;
    ensure!(
        percent(handle, entity, setting, cx)? == 100.,
        "small precise event jumped {setting}"
    );
    scroll(
        handle,
        position,
        ScrollDelta::Pixels(point(px(0.), px(22.))),
        true,
        cx,
    )?;
    ensure!(
        percent(handle, entity, setting, cx)? == 110.,
        "precise events did not accumulate {setting}"
    );
    scroll(
        handle,
        position,
        ScrollDelta::Lines(point(0., -3.)),
        false,
        cx,
    )?;
    ensure!(
        percent(handle, entity, setting, cx)? == 110.,
        "ordinary wheel zoomed {setting}"
    );
    ensure!(
        offset(handle, entity, cx)? < before_scroll,
        "ordinary wheel stopped scrolling {setting}"
    );
    let anchor = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().scroll_anchor().unwrap().key
    })?;
    key(handle, "+", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .pointer
            .rows
            .borrow()
            .contains_key(&(this.tab().pane().id, anchor.clone())))?,
        "zoom lost the first visible entry in {setting}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .selection
            .selected
            == selected)?,
        "zoom changed the selected file in {setting}"
    );
    key(handle, "home", cx)?;
    for _ in 0..20 {
        key(handle, "+", cx)?;
    }
    ensure!(
        percent(handle, entity, setting, cx)? == 200.,
        "upper bound failed for {setting}"
    );
    polish::capture(handle, capture, cx)?;
    for _ in 0..20 {
        key(handle, "-", cx)?;
    }
    ensure!(
        percent(handle, entity, setting, cx)? == f64::from(mode.minimum_zoom_percent()),
        "lower bound failed for {setting}"
    );
    polish::capture(handle, &format!("{capture}-minimum"), cx)?;
    for _ in 0..((100 - mode.minimum_zoom_percent()) / 10) {
        key(handle, "shift-=", cx)?;
    }
    ensure!(
        percent(handle, entity, setting, cx)? == 100.,
        "reset baseline failed for {setting}"
    );
    key(handle, "home", cx)?;
    Ok(())
}

async fn miller_columns(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-3", cx)?;
    key(handle, "home", cx)?;
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "two zoom columns", |this| {
        this.tab().panes.len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let before = entry_bounds(handle, entity, "child.txt", cx)?;
    let width = inspect(handle, entity, cx, |this, _, _| {
        this.tab()
            .pane()
            .scroll
            .0
            .borrow()
            .base_handle
            .bounds()
            .size
            .width
    })?;
    key(handle, "+", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab()
                .panes
                .iter()
                .all(|pane| (pane.scroll_pitch - 48.4).abs() < 0.01)
                && this
                    .tab()
                    .pane()
                    .scroll
                    .0
                    .borrow()
                    .base_handle
                    .bounds()
                    .size
                    .width
                    > width
        })?,
        "Miller columns did not share zoomed row and width geometry"
    );
    ensure!(
        entry_bounds(handle, entity, "child.txt", cx)?.size.height > before.size.height,
        "Miller child rows did not grow"
    );
    polish::capture(handle, "zoom-miller-two-columns-110", cx)?;
    key(handle, "-", cx)?;
    completed.push("miller-parent-and-child-column-widths-and-row-pitches-scale-together");
    Ok(())
}

async fn input_scope(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-1", cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, "+-", cx)?;
    key(handle, "cmd-shift-=", cx)?;
    key(handle, "cmd--", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.search_input.read(cx).value().as_str() == "+-"
                && this.search_input.focus_handle(cx).is_focused(window)
        })?,
        "zoom stole +/- from search input"
    );
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 100.,
        "search input changed list zoom"
    );
    key(handle, "cmd-a", cx)?;
    key(handle, "backspace", cx)?;
    wait(handle, entity, cx, "clear zoom search", |this| {
        this.tab().browser().query.is_empty()
    })
    .await?;
    go(handle, entity, root, cx).await?;
    key(handle, "escape", cx)?;
    click(handle, "more-actions", cx)?;
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    key(handle, "down", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| {
            this.dialog == Some(Dialog::NewFolder)
                && this.form["name"].focus_handle(cx).is_focused(window)
        })?,
        "new-folder dialog was not opened and focused before input test"
    );
    text(handle, "+-", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.input("name", cx)
            == "+-")?,
        "zoom stole +/- from dialog input"
    );
    let position = inspect(handle, entity, cx, |this, _, _| {
        this.pointer.viewport.borrow().center()
    })?;
    scroll(
        handle,
        position,
        ScrollDelta::Lines(point(0., 1.)),
        true,
        cx,
    )?;
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 100.,
        "dialog allowed wheel zoom behind modal"
    );
    key(handle, "escape", cx)?;
    scroll(
        handle,
        point(px(100.), px(180.)),
        ScrollDelta::Lines(point(0., 2.)),
        true,
        cx,
    )?;
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 100.,
        "sidebar wheel changed file zoom"
    );
    completed.push("search-and-dialog-typing-modal-and-sidebar-wheel-scope");
    Ok(())
}

async fn settings_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    super::category_settings::reveal_setting(handle, 0, "settings-card-layout", cx)?;
    for (index, setting) in ["listZoom", "gridZoom", "columnZoom"]
        .into_iter()
        .enumerate()
    {
        click(handle, ("zoom-in", index), cx)?;
        ensure!(
            percent(handle, entity, setting, cx)? == 110.,
            "setting + failed for {setting}"
        );
        click(handle, ("zoom-out", index), cx)?;
        ensure!(
            percent(handle, entity, setting, cx)? == 100.,
            "setting - failed for {setting}"
        );
        click(handle, ("zoom-in", index), cx)?;
        click(handle, ("zoom-reset", index), cx)?;
        ensure!(
            percent(handle, entity, setting, cx)? == 100.,
            "setting reset failed for {setting}"
        );
        for _ in 0..=index {
            click(handle, ("zoom-in", index), cx)?;
        }
    }
    for _ in 0..9 {
        click(handle, ("zoom-in", 0usize), cx)?;
    }
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 200.,
        "settings control missed 200% bound"
    );
    click(handle, ("zoom-in", 0usize), cx)?;
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 200.,
        "disabled zoom-in crossed 200%"
    );
    for _ in 0..13 {
        click(handle, ("zoom-out", 0usize), cx)?;
    }
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 70.,
        "settings control missed 70% bound"
    );
    click(handle, ("zoom-out", 0usize), cx)?;
    ensure!(
        percent(handle, entity, "listZoom", cx)? == 70.,
        "disabled zoom-out crossed 70%"
    );
    click(handle, ("zoom-reset", 0usize), cx)?;
    click(handle, ("zoom-in", 0usize), cx)?;
    for _ in 0..5 {
        click(handle, ("zoom-out", 1usize), cx)?;
    }
    ensure!(
        percent(handle, entity, "gridZoom", cx)? == 70.,
        "grid zoom did not reach 70%"
    );
    click(handle, ("zoom-out", 1usize), cx)?;
    ensure!(
        percent(handle, entity, "gridZoom", cx)? == 60.,
        "grid zoom did not pass the old 70% minimum"
    );
    click(handle, ("zoom-out", 1usize), cx)?;
    ensure!(
        percent(handle, entity, "gridZoom", cx)? == 50.,
        "settings control missed grid 50% bound"
    );
    click(handle, ("zoom-out", 1usize), cx)?;
    ensure!(
        percent(handle, entity, "gridZoom", cx)? == 50.,
        "disabled grid zoom-out crossed 50%"
    );
    for _ in 0..6 {
        click(handle, ("zoom-out", 2usize), cx)?;
    }
    ensure!(
        percent(handle, entity, "columnZoom", cx)? == 70.,
        "settings control missed column 70% bound"
    );
    click(handle, ("zoom-out", 2usize), cx)?;
    ensure!(
        percent(handle, entity, "columnZoom", cx)? == 70.,
        "disabled column zoom-out crossed 70%"
    );
    click(handle, ("zoom-reset", 1usize), cx)?;
    for _ in 0..2 {
        click(handle, ("zoom-in", 1usize), cx)?;
    }
    click(handle, ("zoom-reset", 2usize), cx)?;
    for _ in 0..3 {
        click(handle, ("zoom-in", 2usize), cx)?;
    }
    wait(handle, entity, cx, "zoom settings saved", |this| {
        !this.settings_dirty && !this.settings_saving
    })
    .await?;
    for (setting, expected) in [("listZoom", 110.), ("gridZoom", 120.), ("columnZoom", 130.)] {
        ensure!(
            percent(handle, entity, setting, cx)? == expected,
            "independent setting {setting} was overwritten"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .services
                .store
                .load_settings()
                .unwrap()
                .number(setting))?
                == expected,
            "{setting} was not persisted"
        );
    }
    polish::capture(handle, "zoom-settings", cx)?;
    completed.push("three-setting-steppers-reset-and-independent-store-persistence");
    Ok(())
}

async fn saved_preferences(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "saved zoom on startup", |this| {
        this.settings.number("listZoom") == 110.
            && this.settings.number("gridZoom") == 120.
            && this.settings.number("columnZoom") == 130.
    })
    .await?;
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    saved_preferences(handle, entity, cx).await?;
    completed.push("process-startup-restores-three-independent-zoom-preferences");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "zoom fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    for i in 0..80 {
        std::fs::write(
            root.join(format!("zoom-{i:03}.txt")),
            "zoom scroll fixture\n",
        )?;
    }
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-r", cx)?;
    wait(handle, entity, cx, "populated zoom fixture", |this| {
        this.tab().pane().projected.indices.len() == 85
    })
    .await?;
    for (mode, setting, capture, label) in [
        (
            "cmd-1",
            "listZoom",
            "zoom-list-200",
            "list-keyboard-wheel-geometry-selection-anchor-and-bounds",
        ),
        (
            "cmd-2",
            "gridZoom",
            "zoom-grid-200",
            "grid-keyboard-wheel-geometry-selection-anchor-and-bounds",
        ),
        (
            "cmd-3",
            "columnZoom",
            "zoom-columns-200",
            "columns-keyboard-wheel-geometry-selection-anchor-and-bounds",
        ),
    ] {
        mode_inputs(handle, entity, mode, setting, capture, cx).await?;
        completed.push(label);
    }
    miller_columns(handle, entity, completed, cx).await?;
    input_scope(handle, entity, root, completed, cx).await?;
    settings_controls(handle, entity, completed, cx).await?;
    key(handle, "cmd-shift-n", cx)?;
    let (second, second_entity) = cx
        .update(|cx| {
            cx.global::<crate::views::native::Windows>()
                .0
                .last()
                .cloned()
        })
        .context("new zoom window was not registered")?;
    let second_entity = second_entity
        .upgrade()
        .context("new zoom window was dropped")?;
    saved_preferences(second, &second_entity, cx).await?;
    let close = Keystroke::parse("cmd-w")?;
    second.update(cx, |_, window, cx| {
        window.dispatch_keystroke(close, cx);
    })?;
    draw(handle, cx)?;
    ensure!(
        cx.update(|cx| cx.windows().len()) == 1,
        "test window did not close"
    );
    completed.push("new-window-restores-three-independent-zoom-preferences");
    Ok(())
}
