use super::*;

fn button_center(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Point<Pixels>> {
    draw(handle, cx)?;
    let bounds = theme_menus::bounds(handle, "new-tab")?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        bounds.left() >= px(0.)
            && bounds.top() >= px(0.)
            && bounds.right() <= viewport.width
            && bounds.bottom() <= viewport.height,
        "new-tab button is outside the viewport: {bounds:?}"
    );
    Ok(bounds.center())
}

async fn settle_single_click(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    cx.background_executor()
        .timer(native::double_click_interval() + Duration::from_millis(80))
        .await;
    draw(handle, cx)
}

fn gesture_snapshot(
    phase: &'static str,
    started: Instant,
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<serde_json::Value> {
    let window_ids: Vec<_> = windows(cx)
        .into_iter()
        .map(|(window, _)| format!("{:?}", window.window_id()))
        .collect();
    inspect(handle, entity, cx, |this, window, _| {
        json!({
            "phase": phase,
            "elapsed_ms": started.elapsed().as_millis(),
            "source_window": format!("{:?}", handle.window_id()),
            "window_ids": window_ids,
            "tab_ids": this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(),
            "generation": this.new_tab_generation_for_test(),
            "source_active": window.is_window_active(),
        })
    })
}

async fn source_ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    original: u64,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "original tab restored", |this| {
        this.tabs.len() == 1
            && this.tab().id == original
            && this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await
}

async fn new_window(
    source: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    cx: &mut AsyncApp,
) -> Result<(AnyWindowHandle, Entity<Explorer>)> {
    let deadline = Instant::now() + Duration::from_secs(3);
    let (target, target_entity) = loop {
        let current = windows(cx);
        ensure!(
            current.len() <= 2,
            "one double click created multiple windows"
        );
        if let Some(target) = current
            .into_iter()
            .find(|(handle, _)| handle.window_id() != source.window_id())
        {
            break target;
        }
        ensure!(
            Instant::now() < deadline,
            "double click did not create a window"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    };
    wait(
        target,
        &target_entity,
        cx,
        "new window current location",
        |this| {
            this.tabs.len() == 1
                && this.local_directory().as_deref() == Some(root)
                && this.tab().pane().loading == LoadState::Ready
        },
    )
    .await?;
    let (services, profile) = inspect(source, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.data.clone())
    })?;
    ensure!(
        inspect(target, &target_entity, cx, |this, _, _| {
            std::sync::Arc::ptr_eq(&this.services, &services) && this.paths.data == profile
        })?,
        "new window did not use the existing shared services and profile"
    );
    Ok((target, target_entity))
}

fn close_created_window(
    source: AnyWindowHandle,
    target: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> Result<()> {
    let stroke = Keystroke::parse("cmd-w")?;
    target
        .update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            // 最后一个标签关闭会销毁窗口，不能再用 key 的尾部 draw。
            window.dispatch_keystroke(stroke, cx);
        })
        .context("dispatch Cmd-W to the created window")?;
    let remaining = windows(cx);
    ensure!(
        remaining.len() == 1 && remaining[0].0.window_id() == source.window_id(),
        "closing the created window did not leave only the original source window"
    );
    draw(source, cx).context("draw the surviving source after closing the created window")
}

fn keyboard_activate(
    handle: AnyWindowHandle,
    focus: &FocusHandle,
    key: &'static str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let keystroke = Keystroke::parse(key)?;
    handle.update(cx, |_, window, cx| {
        focus.focus(window, cx);
        window.draw(cx).clear(cx);
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    })?;
    draw(handle, cx)
}

pub(crate) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "new-tab fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(windows(cx).len() == 1, "new-tab fixture needs one window");
    let interval = native::double_click_interval();
    ensure!(
        !interval.is_zero(),
        "macOS double-click interval must be positive"
    );
    let original = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    let old_default = handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        entity.update(cx, |this, _| {
            let old = this.settings.string("defaultHomePath").to_owned();
            this.settings
                .set("defaultHomePath", json!("aether://home"))
                .unwrap();
            old
        })
    })?;
    let center = button_center(handle, cx)?;
    pointer(handle, center, Modifiers::default(), 1, cx)?;
    let button_focus = handle
        .update(cx, |_, window, cx| window.focused(cx))?
        .context("new-tab button must take keyboard focus")?;
    ensure!(
        ids(handle, entity, cx)? == [original],
        "single click committed before double-click disambiguation"
    );
    settle_single_click(handle, cx).await?;
    wait(handle, entity, cx, "single click Home tab", |this| {
        this.tabs.len() == 2 && this.page == Page::Home && this.tab().home
    })
    .await?;
    ensure!(windows(cx).len() == 1, "single click created a window");
    polish::capture(handle, "new-tab-single-home", cx)?;
    completed.push("top-plus-single-click-creates-one-default-home-tab-after-system-interval");
    key(handle, "cmd-w", cx)?;
    source_ready(handle, entity, root, original, cx).await?;

    let custom = root.join("destination");
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, _| {
            this.settings.set("defaultHomePath", json!(custom)).unwrap();
        });
    })?;
    click(handle, "new-tab", cx)?;
    settle_single_click(handle, cx).await?;
    wait(handle, entity, cx, "single click custom default", |this| {
        this.tabs.len() == 2
            && !this.tab().home
            && this.local_directory().as_ref() == Some(&custom)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        windows(cx).len() == 1,
        "custom default single click created a window"
    );
    key(handle, "cmd-w", cx)?;
    source_ready(handle, entity, root, original, cx).await?;
    completed.push("top-plus-single-click-honors-custom-default-directory");

    for activation in ["enter", "space"] {
        keyboard_activate(handle, &button_focus, activation, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.tabs.len() == 2 && this.local_directory().as_ref() == Some(&custom)
            })?,
            "{activation} did not immediately create exactly one default tab"
        );
        settle_single_click(handle, cx).await?;
        ensure!(
            ids(handle, entity, cx)?.len() == 2 && windows(cx).len() == 1,
            "{activation} queued a duplicate tab or window"
        );
        key(handle, "cmd-w", cx)?;
        source_ready(handle, entity, root, original, cx).await?;
    }
    key(handle, "cmd-t", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tabs.len() == 2 && this.local_directory().as_ref() == Some(&custom)
        })?,
        "cmd-t no longer uses the same immediate default-tab contract"
    );
    key(handle, "cmd-w", cx)?;
    source_ready(handle, entity, root, original, cx).await?;
    completed.push("top-plus-enter-space-and-cmd-t-create-one-default-tab-immediately");

    let center = button_center(handle, cx)?;
    pointer(handle, center, Modifiers::default(), 1, cx)?;
    pointer(handle, center, Modifiers::default(), 2, cx)?;
    pointer(handle, center, Modifiers::default(), 3, cx)?;
    let (target, _) = new_window(handle, entity, root, cx)
        .await
        .context("double/triple-click: validate the created window")?;
    settle_single_click(handle, cx)
        .await
        .context("double/triple-click: settle the source window")?;
    ensure!(
        ids(handle, entity, cx)? == [original] && windows(cx).len() == 2,
        "double/triple click left an extra source tab or window"
    );
    polish::capture(target, "new-tab-double-window", cx)
        .context("double/triple-click: capture the created window")?;
    close_created_window(handle, target, cx)
        .context("double/triple-click: close the created window")?;
    completed.push("top-plus-double-click-creates-one-current-location-window-without-stray-tab-or-triple-duplicate");

    let center = button_center(handle, cx)?;
    let started = Instant::now();
    let mut held_trace = vec![gesture_snapshot(
        "before-first-click",
        started,
        handle,
        entity,
        cx,
    )?];
    pointer(handle, center, Modifiers::default(), 1, cx)?;
    held_trace.push(gesture_snapshot(
        "after-first-click",
        started,
        handle,
        entity,
        cx,
    )?);
    cx.background_executor().timer(interval / 2).await;
    held_trace.push(gesture_snapshot(
        "before-second-down",
        started,
        handle,
        entity,
        cx,
    )?);
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: center,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 2,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    held_trace.push(gesture_snapshot(
        "after-second-down",
        started,
        handle,
        entity,
        cx,
    )?);
    settle_single_click(handle, cx).await?;
    held_trace.push(gesture_snapshot(
        "after-held-interval",
        started,
        handle,
        entity,
        cx,
    )?);
    ensure!(
        ids(handle, entity, cx)? == [original] && windows(cx).len() == 1,
        "holding the second press allowed the first-click timer to create a tab or window; interval_ms={}; trace={held_trace:#?}",
        interval.as_millis()
    );
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: center,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 2,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    let (target, _) = new_window(handle, entity, root, cx)
        .await
        .context("held double-click: validate the created window")?;
    settle_single_click(handle, cx)
        .await
        .context("held double-click: settle the source window")?;
    ensure!(
        ids(handle, entity, cx)? == [original] && windows(cx).len() == 2,
        "held double-click release created a stray source tab or duplicate window"
    );
    close_created_window(handle, target, cx)
        .context("held double-click: close the created window")?;
    completed
        .push("top-plus-second-press-cancels-first-click-even-when-held-past-the-system-interval");

    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, _| {
            this.settings
                .set("defaultHomePath", json!(old_default))
                .unwrap();
        });
    })?;
    source_ready(handle, entity, root, original, cx).await?;
    ensure!(
        windows(cx).len() == 1,
        "new-tab scenario leaked a created window"
    );
    Ok(())
}
