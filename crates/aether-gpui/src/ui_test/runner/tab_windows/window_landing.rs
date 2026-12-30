use super::*;

fn screen_point(
    handle: AnyWindowHandle,
    local: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<ScreenPoint> {
    handle.update(cx, |_, window, _| {
        let g = unsafe { native::view_geometry(ns_view(window).unwrap()) }.unwrap();
        ScreenPoint {
            x: g.content.x + f32::from(local.x),
            y: g.content.y + f32::from(local.y),
        }
    })
}

fn finish(
    handle: AnyWindowHandle,
    destination: ScreenPoint,
    release: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let position = at_screen(handle, destination, cx)?;
    handle.update(cx, |_, window, cx| {
        let event = if release {
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            })
        } else {
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            })
        };
        window.dispatch_event(event, cx);
    })?;
    draw(handle, cx)
}

fn source_frame() -> ScreenRect {
    ScreenRect {
        x: 1100.,
        y: 150.,
        width: 1000.,
        height: 700.,
    }
}

pub(crate) async fn run(
    target: AnyWindowHandle,
    target_entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(target, target_entity, cx, "target listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    place(
        target,
        ScreenRect {
            x: 40.,
            y: 90.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let target_ids = ids(target, target_entity, cx)?;
    key(target, "cmd-shift-n", cx)?;
    let (source, source_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != target.window_id())
        .context("second window")?;
    wait(source, &source_entity, cx, "source listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(source, "cmd-t", cx)?;
    let source_ids = ids(source, &source_entity, cx)?;
    let source_folder = source_ids[0];
    let source_home = inspect(source, &source_entity, cx, |this, _, _| this.tab().home)?;
    let source_active = inspect(source, &source_entity, cx, |this, _, _| this.tab().id)?;
    let grip = point(px(175.), px(24.));

    for (local, label) in [
        (
            point(px(650.), px(300.)),
            "file-area-release-keeps-window-position",
        ),
        (
            point(px(100.), px(300.)),
            "sidebar-release-keeps-window-position",
        ),
        (
            point(px(175.), px(24.)),
            "title-brand-release-keeps-window-position",
        ),
    ] {
        place(source, source_frame(), cx)?;
        ensure!(
            inspect(target, target_entity, cx, |this, _, _| !this
                .tab_ui
                .strip
                .borrow()
                .contains(&local))?,
            "fixture must land outside the tab strip: {label}"
        );
        let destination = screen_point(target, local, cx)?;
        let to = at_screen(source, destination, cx)?;
        drag_events(source, grip, to, false, cx)?;
        let moved = frame(source, cx)?;
        ensure!(
            moved != source_frame(),
            "window did not follow pointer: {label}"
        );
        ensure!(
            inspect(target, target_entity, cx, |this, _, _| this
                .tab_ui
                .indicator
                .is_none())?,
            "non-strip surface showed a merge indicator: {label}"
        );
        finish(source, destination, true, cx)?;
        ensure!(
            frame(source, cx)? == moved,
            "non-strip whole-window release snapped back: {label}; moved={moved:?}, released={:?}",
            frame(source, cx)?
        );
        ensure!(
            ids(source, &source_entity, cx)? == source_ids
                && ids(target, target_entity, cx)? == target_ids
                && windows(cx).len() == 2
                && cx.update(|cx| cx.global::<crate::views::native::Windows>().1.is_none()),
            "ordinary window move changed tab ownership or kept a drag alive: {label}"
        );
        completed.push(label);
    }
    polish::capture(source, "non-strip-release-source", cx)?;
    polish::capture(target, "non-strip-release-target", cx)?;

    // A rejected tab drop still must not become an implicit tear-off.
    place(source, source_frame(), cx)?;
    let destination = screen_point(target, point(px(650.), px(300.)), cx)?;
    let from = tab_center(source, &source_entity, source_active, cx)?;
    let to = at_screen(source, destination, cx)?;
    drag_events(source, from, to, true, cx)?;
    ensure!(
        frame(source, cx)? == source_frame()
            && ids(source, &source_entity, cx)? == source_ids
            && windows(cx).len() == 2,
        "tab body landing must retain its original window and tabs"
    );
    completed.push("tab-body-drop-still-rejects-without-tear-off");

    let strip = screen_tab(target, target_entity, target_ids[0], cx)?;
    let strip = ScreenPoint {
        x: strip.x + 70.,
        ..strip
    };
    let to = at_screen(source, strip, cx)?;
    drag_events(source, grip, to, false, cx)?;
    ensure!(
        inspect(target, target_entity, cx, |this, _, _| this
            .tab_ui
            .indicator
            .is_some())?,
        "entering the actual tab strip must advertise merge"
    );
    let body = screen_point(target, point(px(650.), px(300.)), cx)?;
    finish(source, body, false, cx)?;
    let moved = frame(source, cx)?;
    ensure!(
        inspect(target, target_entity, cx, |this, _, _| this
            .tab_ui
            .indicator
            .is_none())?,
        "leaving the tab strip must remove merge feedback"
    );
    finish(source, body, true, cx)?;
    finish(source, body, true, cx)?;
    ensure!(
        frame(source, cx)? == moved
            && ids(source, &source_entity, cx)? == source_ids
            && ids(target, target_entity, cx)? == target_ids,
        "leaving a candidate strip or duplicate release must not restore or merge"
    );
    completed.push("leaving-strip-for-body-cancels-merge-only-not-window-move");

    place(source, source_frame(), cx)?;
    let to = at_screen(source, body, cx)?;
    drag_events(source, grip, to, false, cx)?;
    key(source, "escape", cx)?;
    ensure!(
        frame(source, cx)? == source_frame() && ids(source, &source_entity, cx)? == source_ids,
        "explicit Escape must still restore the original window"
    );
    completed.push("escape-still-restores-window-frame-and-tabs");

    let to = at_screen(source, strip, cx)?;
    drag_events(source, grip, to, true, cx)?;
    ensure!(
        ids(target, target_entity, cx)? == [target_ids, source_ids].concat()
            && inspect(target, target_entity, cx, |this, _, _| this.tab().id)? == source_active
            && source.update(cx, |_, _, _| ()).is_err()
            && windows(cx).len() == 1,
        "actual strip drop must still merge once, preserve active tab and close empty source"
    );
    completed.push("only-actual-tab-strip-merges-the-whole-window");
    wait(target, target_entity, cx, "merged active tab", |this| {
        this.tab().id == source_active && this.tab().home == source_home && active_page_ready(this)
    })
    .await?;
    polish::capture(target, "actual-strip-merged", cx)?;
    let folder = tab_center(target, target_entity, source_folder, cx)?;
    pointer(target, folder, Modifiers::default(), 1, cx)?;
    wait(target, target_entity, cx, "merged folder listing", |this| {
        this.tab().id == source_folder && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    completed.push("merged-active-page-and-folder-remain-usable");
    Ok(())
}
