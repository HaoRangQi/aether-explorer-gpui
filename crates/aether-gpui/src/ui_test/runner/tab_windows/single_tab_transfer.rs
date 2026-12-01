use super::*;

async fn send_pointer(
    source: AnyWindowHandle,
    screen: ScreenPoint,
    phase: native::testing::PointerPhase,
    cx: &mut AsyncApp,
) -> Result<()> {
    use native::testing::PointerPhase;
    let position = at_screen(source, screen, cx)?;
    source.update(cx, |_, window, cx| -> Result<()> {
        if !crate::ui_test::is_running_smoke() {
            let view = ns_view(window).unwrap();
            let down = matches!(phase, PointerPhase::Down);
            unsafe {
                native::testing::post_pointer(view, screen, phase)?;
                if down {
                    // App-local events do not hold a physical button. Queue the first
                    // drag with the press so desktop hover cannot clear the armed tab.
                    native::testing::post_pointer(
                        view,
                        ScreenPoint {
                            x: screen.x + 8.,
                            ..screen
                        },
                        PointerPhase::Drag,
                    )?;
                }
            }
            return Ok(());
        }
        let event = match phase {
            PointerPhase::Down => PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            PointerPhase::Drag => PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            PointerPhase::Up => PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
        };
        window.dispatch_event(event, cx);
        Ok(())
    })??;
    cx.background_executor()
        .timer(Duration::from_millis(40))
        .await;
    draw(source, cx)
}

async fn drag_one(
    source: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: u64,
    destination: ScreenPoint,
    grip_offset_y: f32,
    cx: &mut AsyncApp,
) -> Result<String> {
    use native::testing::PointerPhase;
    let mut start = screen_tab(source, entity, id, cx)?;
    start.y += grip_offset_y;
    let origin = frame(source, cx)?;
    if !crate::ui_test::is_running_smoke() {
        source.update(cx, |_, window, cx| {
            cx.activate(true);
            window.activate_window();
        })?;
        let started = Instant::now();
        loop {
            let ready = source.update(cx, |_, window, cx| {
                let g = unsafe { native::view_geometry(ns_view(window).unwrap()) }.unwrap();
                cx.active_window()
                    .is_some_and(|h| h.window_id() == source.window_id())
                    && native::window_at_point(start, &[]).ok().flatten() == Some(g.window_number)
            })?;
            if ready {
                break;
            }
            ensure!(
                started.elapsed() < Duration::from_secs(3),
                "native source window did not become active and exposed before input"
            );
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
    }
    send_pointer(source, start, PointerPhase::Down, cx).await?;
    let pressed = inspect(source, entity, cx, |this, _, cx| {
        this.tab_drag_diagnostics(cx)
    })?;
    for step in 1..=16 {
        let fraction = step as f32 / 16.;
        let position = ScreenPoint {
            x: start.x + (destination.x - start.x) * fraction,
            y: start.y + (destination.y - start.y) * fraction,
        };
        send_pointer(source, position, PointerPhase::Drag, cx).await?;
        ensure!(
            frame(source, cx)? == origin,
            "dragging one tab moved its whole window at step {step}"
        );
    }
    cx.background_executor()
        .timer(Duration::from_millis(750))
        .await;
    ensure!(
        ids(source, entity, cx)?.contains(&id) && frame(source, cx)? == origin,
        "hover must not transfer the tab or move its window before release"
    );
    let landing = inspect(source, entity, cx, |this, _, cx| {
        this.tab_drag_diagnostics(cx)
    })?;
    send_pointer(source, destination, PointerPhase::Up, cx).await?;
    Ok(format!("{pressed}; landing={landing}"))
}

pub(crate) async fn run(
    source: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(source, entity, cx, "source listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let original = inspect(source, entity, cx, |this, _, _| this.tab().id)?;
    row(source, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let selected = inspect(source, entity, cx, |this, _, _| {
        this.tab().pane().selection.selected.clone()
    })?;
    key(source, "cmd-t", cx)?;
    key(source, "cmd-t", cx)?;
    let before_source = ids(source, entity, cx)?;
    let active_source = inspect(source, entity, cx, |this, _, _| this.tab().id)?;
    key(source, "cmd-shift-n", cx)?;
    let (target, target_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != source.window_id())
        .context("second window")?;
    wait(target, &target_entity, cx, "target listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(target, "cmd-t", cx)?;
    key(target, "cmd-t", cx)?;
    let before_target = ids(target, &target_entity, cx)?;
    ensure!(
        before_source.len() == 3 && before_target.len() == 3,
        "both fixtures need three tabs"
    );
    place(
        source,
        ScreenRect {
            x: 40.,
            y: 90.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    place(
        target,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let source_frame = frame(source, cx)?;
    let target_frame = frame(target, cx)?;

    // Move an inactive tab between two multi-tab windows, not a single-tab tear-off.
    let mut destination = screen_tab(target, &target_entity, before_target[1], cx)?;
    destination.x -= 45.;
    let landing = drag_one(source, entity, original, destination, 0., cx).await?;
    let remaining: Vec<_> = before_source
        .iter()
        .copied()
        .filter(|id| *id != original)
        .collect();
    let mut expected = before_target.clone();
    expected.insert(1, original);
    ensure!(
        ids(source, entity, cx)? == remaining,
        "single-tab drag did not move exactly one page: {:?}; {landing}",
        ids(source, entity, cx)?
    );
    ensure!(
        ids(target, &target_entity, cx)? == expected,
        "destination must receive exactly the dragged tab at its boundary: {:?}; {landing}",
        ids(target, &target_entity, cx)?
    );
    ensure!(
        inspect(source, entity, cx, |this, _, _| this.tab().id)? == active_source,
        "inactive transfer changed source active tab"
    );
    ensure!(
        inspect(target, &target_entity, cx, |this, _, _| this.tab().id
            == original
            && this.tab().pane().selection.selected == selected)?,
        "moved tab lost identity or selection"
    );
    ensure!(
        frame(source, cx)? == source_frame
            && frame(target, cx)? == target_frame
            && windows(cx).len() == 2,
        "single-tab transfer moved or closed a multi-tab window"
    );
    completed.push("inactive-single-tab-transfers-between-two-multi-tab-windows");
    wait(source, entity, cx, "remaining source listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    wait(target, &target_entity, cx, "transferred listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::capture(source, "single-tab-source-siblings", cx)?;
    polish::capture(target, "single-tab-target-inserted", cx)?;

    // Moving the active tab back leaves all its siblings in the other window.
    let mut destination = screen_tab(source, entity, remaining[0], cx)?;
    destination.x -= 45.;
    drag_one(target, &target_entity, original, destination, 0., cx).await?;
    let mut expected = remaining;
    expected.insert(0, original);
    ensure!(
        ids(source, entity, cx)? == expected && ids(target, &target_entity, cx)? == before_target,
        "active single-tab transfer moved siblings or duplicated pages"
    );
    ensure!(
        inspect(source, entity, cx, |this, _, _| this.tab().id)? == original
            && windows(cx).len() == 2,
        "destination did not activate moved single tab"
    );
    completed.push("active-single-tab-transfers-back-without-merging-siblings");
    // The top/bottom padding belongs to the tab slot, not a whole-window grip.
    let mut destination = screen_tab(target, &target_entity, before_target[1], cx)?;
    destination.x -= 45.;
    let landing = drag_one(source, entity, original, destination, -21., cx).await?;
    let mut target_with_one = before_target.clone();
    target_with_one.insert(1, original);
    ensure!(
        ids(source, entity, cx)? == before_source[1..]
            && ids(target, &target_entity, cx)? == target_with_one,
        "upper tab-slot grip must move only that page; source={:?}; target={:?}; {landing}",
        ids(source, entity, cx)?,
        ids(target, &target_entity, cx)?
    );
    completed.push("upper-tab-slot-grip-cannot-escalate-to-whole-window-merge");
    let mut destination = screen_tab(source, entity, before_source[1], cx)?;
    destination.x -= 45.;
    drag_one(target, &target_entity, original, destination, 21., cx).await?;
    ensure!(
        ids(source, entity, cx)? == before_source
            && ids(target, &target_entity, cx)? == before_target,
        "lower tab-slot grip must move only that page"
    );
    completed.push("lower-tab-slot-grip-cannot-escalate-to-whole-window-merge");
    place(
        source,
        ScreenRect {
            x: 40.,
            y: 300.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    place(
        target,
        ScreenRect {
            x: 400.,
            y: 90.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    source.update(cx, |_, window, _| window.activate_window())?;
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
    let mut destination = screen_tab(target, &target_entity, before_target[1], cx)?;
    destination.x -= 45.;
    let landing = drag_one(source, entity, original, destination, 0., cx).await?;
    ensure!(
        ids(source, entity, cx)? == before_source[1..]
            && ids(target, &target_entity, cx)? == target_with_one
            && windows(cx).len() == 2,
        "overlapping windows must move only one tab after hover; source={:?}; target={:?}; windows={}; {landing}",
        ids(source, entity, cx)?,
        ids(target, &target_entity, cx)?,
        windows(cx).len()
    );
    completed.push("single-tab-transfer-with-overlapping-windows-and-hover-raise");
    wait(source, entity, cx, "remaining overlap listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    wait(
        target,
        &target_entity,
        cx,
        "overlap transferred listing",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    polish::capture(source, "single-tab-overlap-source", cx)?;
    polish::capture(target, "single-tab-overlap-target", cx)?;
    Ok(())
}
