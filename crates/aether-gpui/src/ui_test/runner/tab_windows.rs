use super::*;
use crate::views::tabs::ns_view;
use aether_core::RequestKey;
use aether_platform_macos::window_drag::{self as native, ScreenPoint, ScreenRect};

pub(super) mod new_tab_button;
pub(super) mod single_tab_transfer;
pub(super) mod window_landing;

async fn frame_key(handle: AnyWindowHandle, stroke: &'static str, cx: &mut AsyncApp) -> Result<()> {
    if !crate::ui_test::is_running_smoke() {
        liquid_glass::native_key(handle, stroke, cx).await
    } else {
        key(handle, stroke, cx)
    }
}

async fn dialog_shortcuts(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (page, marker) in [
        (
            Page::Files,
            "Files dialog close preserves workspace shortcuts",
        ),
        (
            Page::Home,
            "Home dialog close preserves workspace shortcuts",
        ),
    ] {
        if page == Page::Files {
            go(handle, entity, root, cx).await?;
        } else {
            handle.update(cx, |_, window, cx| {
                entity.update(cx, |this, cx| this.show_home(window, cx))
            })?;
        }
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.show_dialog(Dialog::NewFile, window, cx))
        })?;
        click(handle, "dialog-cancel", cx)?;
        let restored = inspect(handle, entity, cx, |this, window, cx| {
            (
                this.dialog.is_none() && this.page == page,
                window.context_stack(),
                window.is_action_available(&crate::app::MoveTabToNewWindow, cx),
            )
        })?;
        ensure!(
            restored.0 && !restored.1.is_empty() && restored.2,
            "closing the {page:?} dialog did not restore its Explorer dispatch path: {restored:?}"
        );
        let before = ids(handle, entity, cx)?;
        frame_key(handle, "cmd-t", cx).await?;
        ensure!(
            ids(handle, entity, cx)?.len() == before.len() + 1,
            "closing the {page:?} dialog lost the new-tab shortcut"
        );
        frame_key(handle, "cmd-w", cx).await?;
        ensure!(
            ids(handle, entity, cx)? == before,
            "closing the {page:?} dialog lost the close-tab shortcut"
        );
        completed.push(marker);
    }
    go(handle, entity, root, cx).await
}

async fn settle_projection_fixture(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    if crate::ui_test::is_running_smoke() {
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(6);
    let mut previous = None;
    let mut stable_since = Instant::now();
    loop {
        liquid_glass::native_frames(handle, cx, 1).await?;
        let actual = inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            (
                pane.id,
                pane.generation,
                pane.entries.len(),
                pane.projected.keys.len(),
                pane.loading == LoadState::Ready,
            )
        })?;
        if previous == Some(actual) && actual.4 {
            // WatchService 合并 160 ms 的文件事件；人工替换不能与该真实尾刷竞争。
            if stable_since.elapsed() >= Duration::from_millis(400) {
                return Ok(());
            }
        } else {
            previous = Some(actual);
            stable_since = Instant::now();
        }
        ensure!(
            Instant::now() < deadline,
            "directory fixture did not settle before synthetic replacement: {actual:?}"
        );
    }
}

async fn drag_events(
    handle: AnyWindowHandle,
    from: Point<Pixels>,
    to: Point<Pixels>,
    release: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    if !crate::ui_test::is_running_smoke() {
        return liquid_glass::native_tab_drag(handle, from, to, release, cx).await;
    }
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
        for step in 1..=12 {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: from + (to - from) * (step as f32 / 12.),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
        }
        if release {
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position: to,
                    button: MouseButton::Left,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        }
    })?;
    if handle.update(cx, |_, _, _| ()).is_ok() {
        draw(handle, cx)?;
    }
    Ok(())
}
async fn drag_pointer(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    release: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    if !crate::ui_test::is_running_smoke() {
        use native::testing::PointerPhase;
        return liquid_glass::native_tab_pointer(
            handle,
            position,
            if release {
                PointerPhase::Up
            } else {
                PointerPhase::Drag
            },
            cx,
        )
        .await;
    }
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            if release {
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
            },
            cx,
        );
    })?;
    Ok(())
}
fn tab_center(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: u64,
    cx: &mut AsyncApp,
) -> Result<Point<Pixels>> {
    draw(handle, cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        this.tab_ui
            .bounds
            .borrow()
            .iter()
            .find(|(key, _)| *key == id)
            .map(|(_, b)| b.center())
    })?
    .context("tab is not rendered")
}
pub(super) fn windows(cx: &mut AsyncApp) -> Vec<(AnyWindowHandle, Entity<Explorer>)> {
    cx.update(|cx| {
        cx.global::<crate::views::native::Windows>()
            .0
            .clone()
            .into_iter()
            .filter_map(|(h, e)| {
                e.upgrade()
                    .filter(|_| h.update(cx, |_, _, _| ()).is_ok())
                    .map(|e| (h, e))
            })
            .collect()
    })
}
fn place(handle: AnyWindowHandle, frame: ScreenRect, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, _| unsafe {
        native::set_frame(ns_view(window).unwrap(), frame)
    })??;
    draw(handle, cx)
}
fn frame(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<ScreenRect> {
    Ok(handle.update(cx, |_, window, _| unsafe {
        native::view_geometry(ns_view(window).unwrap()).map(|g| g.frame)
    })??)
}
fn at_screen(
    handle: AnyWindowHandle,
    point: ScreenPoint,
    cx: &mut AsyncApp,
) -> Result<Point<Pixels>> {
    handle.update(cx, |_, window, _| {
        let g = unsafe { native::view_geometry(ns_view(window).unwrap()) }.unwrap();
        point_to_local(point, g.content)
    })
}
fn point_to_local(p: ScreenPoint, r: ScreenRect) -> Point<Pixels> {
    point(px(p.x - r.x), px(p.y - r.y))
}
fn screen_tab(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: u64,
    cx: &mut AsyncApp,
) -> Result<ScreenPoint> {
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            if let Some(index) = this.tabs.iter().position(|tab| tab.id == id) {
                this.tab_ui.scroll.scroll_to_item(index * 2 + 1);
                cx.notify();
            }
        })
    })?;
    let p = tab_center(handle, entity, id, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab_ui
            .strip
            .borrow()
            .contains(&p))?,
        "drop target tab {id} is outside its visible strip"
    );
    handle.update(cx, |_, window, _| {
        let g = unsafe { native::view_geometry(ns_view(window).unwrap()) }.unwrap();
        ScreenPoint {
            x: g.content.x + f32::from(p.x),
            y: g.content.y + f32::from(p.y),
        }
    })
}
fn ids(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<Vec<u64>> {
    inspect(handle, entity, cx, |this, _, _| {
        this.tabs.iter().map(|t| t.id).collect()
    })
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "source listing", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    dialog_shortcuts(handle, entity, root, completed, cx).await?;
    place(
        handle,
        ScreenRect {
            x: 40.,
            y: 90.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let original = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    key(handle, "cmd-t", cx)?;
    let other = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    let center = tab_center(handle, entity, original, cx)?;
    pointer(handle, center, Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "reactivated source", |this| {
        this.tab().id == original && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-2", cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, "txt", cx)?;
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().browser().query.clone(),
            this.tab().browser().history.clone(),
            this.tab().pane().selection.selected.clone(),
            this.tab().mode(),
            this.tab().pane().generation,
        )
    })?;
    let from = tab_center(handle, entity, original, cx)?;
    drag_events(handle, from, point(px(1120.), px(220.)), true, cx).await?;
    ensure!(
        windows(cx).len() == 2,
        "tear-off must create exactly one window"
    );
    let (detached, detached_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != handle.window_id())
        .context("new window")?;
    draw(detached, cx)?;
    ensure!(
        ids(handle, entity, cx)? == vec![other],
        "source must keep only its remaining tab"
    );
    let after = inspect(detached, &detached_entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.tab().browser().query.clone(),
            this.tab().browser().history.clone(),
            this.tab().pane().selection.selected.clone(),
            this.tab().mode(),
            this.tab().pane().generation,
            this.tab().pane().watching,
        )
    })?;
    ensure!(
        after.0 == original
            && after.1 == before.0
            && after.2 == before.1
            && after.3 == before.2
            && after.4 == before.3
            && after.5 > before.4
            && after.6,
        "tear-off lost browsing state or watcher: {after:?}"
    );
    completed.push(
        "tear-off preserves stable ID, search, history, selection, view mode and rebinds watcher",
    );
    polish::capture(detached, "tabs-detached-grid", cx)?;
    std::fs::write(
        root.join("after-transfer.txt"),
        "watcher must follow transferred tab",
    )?;
    wait(
        detached,
        &detached_entity,
        cx,
        "transferred watcher update",
        |this| {
            this.tab().pane().loading == LoadState::Ready
                && this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|e| e.display_name == "after-transfer.txt")
        },
    )
    .await?;
    completed.push("directory changes refresh the transferred tab");

    let (slow_request, active_read) = detached.update(cx, |_, _, cx| {
        detached_entity.update(cx, |this, _| {
            let tab_id = this.tab().id;
            let request = this.tab_mut().pane_mut().begin(tab_id);
            (request, this.tab().pane().cancel.clone())
        })
    })?;
    let coalesced = detached.update(cx, |_, _, cx| {
        detached_entity.update(cx, |this, cx| {
            for _ in 0..8 {
                this.request_watcher_refresh_for_test(0, cx);
            }
            let pane = this.tab().pane();
            pane.generation == slow_request.generation && !active_read.is_cancelled()
        })
    })?;
    ensure!(
        coalesced,
        "watcher invalidations cancelled or replaced the active directory read"
    );
    std::fs::write(root.join("late-during-refresh.txt"), "trailing refresh")?;
    let generation_after_terminal = detached.update(cx, |_, _, cx| {
        detached_entity.update(cx, |this, cx| {
            this.directory_event_for_test(
                aether_core::DirectoryEvent::Finished {
                    request: slow_request,
                    total: 0,
                    warnings: Vec::new(),
                },
                cx,
            );
            this.tab().pane().generation
        })
    })?;
    ensure!(
        generation_after_terminal == slow_request.generation,
        "watcher refresh superseded the completed read before its projection could commit"
    );
    wait(
        detached,
        &detached_entity,
        cx,
        "trailing refresh sees a change from the active read",
        |this| {
            this.tab().pane().generation == slow_request.generation + 1
                && this.tab().pane().loading == LoadState::Ready
                && this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == "late-during-refresh.txt")
        },
    )
    .await?;
    completed.push(
        "continuous directory changes retain the active read and coalesce one trailing refresh",
    );

    place(
        detached,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let from = tab_center(detached, &detached_entity, original, cx)?;
    drag_events(detached, from, point(px(1250.), px(280.)), false, cx).await?;
    let preview = cx
        .update(|cx| {
            cx.global::<crate::views::native::Windows>()
                .1
                .as_ref()
                .and_then(|s| s.preview)
        })
        .context("detached drag preview")?;
    polish::capture(preview, "tabs-floating-preview", cx)?;
    key(detached, "escape", cx)?;
    ensure!(
        windows(cx).len() == 2 && ids(detached, &detached_entity, cx)? == vec![original],
        "Escape changed tab ownership"
    );
    ensure!(
        cx.update(|cx| cx.global::<crate::views::native::Windows>().1.is_none()),
        "Escape left an active drag"
    );
    completed.push("Escape cancels without creating or losing a tab");

    let target = screen_tab(handle, entity, other, cx)?;
    let to = at_screen(
        detached,
        ScreenPoint {
            x: target.x + 70.,
            ..target
        },
        cx,
    )?;
    let from = tab_center(detached, &detached_entity, original, cx)?;
    drag_events(detached, from, to, true, cx).await?;
    ensure!(
        ids(handle, entity, cx)? == vec![other, original],
        "drop did not insert at indicated boundary"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id)? == original,
        "target must activate moved tab"
    );
    ensure!(
        detached.update(cx, |_, _, _| ()).is_err(),
        "last source tab did not close its empty window"
    );
    completed.push("cross-window drop inserts once and closes the empty source window");

    let before_active = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    let from = tab_center(handle, entity, other, cx)?;
    let end = tab_center(handle, entity, original, cx)? + point(px(70.), px(0.));
    drag_events(handle, from, end, true, cx).await?;
    ensure!(
        ids(handle, entity, cx)? == vec![original, other],
        "same-window reorder failed"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id)? == before_active,
        "reorder switched active tab"
    );
    completed.push("same-window reorder preserves active identity");

    // Make a second window and give it multiple tabs before dragging its titlebar.
    key(handle, "cmd-shift-n", cx)?;
    let (second, second_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != handle.window_id())
        .context("second window")?;
    wait(second, &second_entity, cx, "second window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(second, "cmd-t", cx)?;
    let source_ids = ids(second, &second_entity, cx)?;
    let active = inspect(second, &second_entity, cx, |this, _, _| this.tab().id)?;
    place(
        second,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let target = screen_tab(handle, entity, original, cx)?;
    let to = at_screen(
        second,
        ScreenPoint {
            x: target.x - 60.,
            ..target
        },
        cx,
    )?;
    drag_events(second, point(px(175.), px(24.)), to, true, cx).await?;
    let result = ids(handle, entity, cx)?;
    ensure!(
        result == [source_ids.clone(), vec![original, other]].concat(),
        "whole-window merge order wrong: {result:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().id)? == active,
        "whole-window merge lost active page"
    );
    ensure!(
        second.update(cx, |_, _, _| ()).is_err(),
        "merged window stayed open"
    );
    completed.push("titlebar drag merges every tab in order and preserves source active tab");
    wait(handle, entity, cx, "merged active directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::capture(handle, "tabs-merged-window", cx)?;

    // Modal destination rejects transfer, and a failed/invalid landing keeps the source intact.
    key(handle, "cmd-shift-n", cx)?;
    let (guarded, guarded_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != handle.window_id())
        .context("guard window")?;
    wait(guarded, &guarded_entity, cx, "guarded window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    place(
        guarded,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let guarded_id = inspect(guarded, &guarded_entity, cx, |this, _, _| this.tab().id)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::NewFile, window, cx))
    })?;
    let target = screen_tab(handle, entity, original, cx)?;
    let to = at_screen(guarded, target, cx)?;
    let from = tab_center(guarded, &guarded_entity, guarded_id, cx)?;
    drag_events(guarded, from, to, true, cx).await?;
    ensure!(
        ids(guarded, &guarded_entity, cx)? == vec![guarded_id],
        "rejected destination removed source"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("modal destination rejects the drop without losing the source");

    // Columns retain the entire chain and per-pane selection after a menu/keyboard detach.
    go(guarded, &guarded_entity, root, cx).await?;
    key(guarded, "cmd-3", cx)?;
    row(
        guarded,
        &guarded_entity,
        "destination",
        Modifiers::default(),
        2,
        cx,
    )?;
    wait(guarded, &guarded_entity, cx, "columns expanded", |this| {
        this.tab().panes.len() == 2 && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(guarded, "cmd-t", cx)?;
    let from = tab_center(guarded, &guarded_entity, guarded_id, cx)?;
    pointer(guarded, from, Modifiers::default(), 1, cx)?;
    wait(
        guarded,
        &guarded_entity,
        cx,
        "column state selected",
        |this| this.tab().panes.len() == 2 && this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    let old_key = inspect(guarded, &guarded_entity, cx, |this, _, _| RequestKey {
        tab_id: this.tab().id,
        pane_id: this.tab().pane().id,
        generation: this.tab().pane().generation,
    })?;
    let from = tab_center(guarded, &guarded_entity, guarded_id, cx)?;
    drag_events(guarded, from, point(px(-1300.), px(250.)), true, cx).await?;
    let (column_handle, column_entity) = windows(cx)
        .into_iter()
        .find(|(h, e)| {
            h.window_id() != handle.window_id()
                && h.window_id() != guarded.window_id()
                && e.read_with(cx, |this, _| this.tabs.iter().any(|t| t.id == guarded_id))
        })
        .context("detached columns")?;
    ensure!(
        column_entity.read_with(cx, |this, _| this.tab().panes.len() == 2
            && this.tab().mode() == ViewMode::Columns
            && !this.tab().accepts(old_key)),
        "column chain or stale generation guard was lost"
    );
    completed.push("Miller column chain survives transfer and rejects pre-transfer callbacks");

    // A running app task stays registered while its last source tab moves and its window closes.
    let task_cancel = aether_core::CancelToken::new();
    let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
    ensure!(
        services.tasks.register(
            "tab-window-task",
            "Transfer lifecycle fixture",
            task_cancel.clone()
        ),
        "register fixture task"
    );
    services.tasks.start("tab-window-task")?;
    let before_tasks = services.tasks.snapshot().len();
    place(
        column_handle,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let target = screen_tab(handle, entity, original, cx)?;
    let to = at_screen(column_handle, target, cx)?;
    key(column_handle, "cmd-t", cx)?;
    drag_events(column_handle, point(px(175.), px(24.)), to, true, cx).await?;
    ensure!(
        column_handle.update(cx, |_, _, _| ()).is_err(),
        "task must not prevent transfer-close"
    );
    ensure!(
        services.tasks.snapshot().len() == before_tasks
            && services
                .tasks
                .task("tab-window-task")
                .is_some_and(|task| task.state == aether_core::TaskState::Running)
            && !task_cancel.is_cancelled(),
        "transfer duplicated/cancelled a shared task"
    );
    services.tasks.finish(
        "tab-window-task",
        aether_core::OperationResult {
            operation_id: "tab-window-task".into(),
            state: aether_core::TaskState::Succeeded,
            effects: vec![],
            warnings: vec![],
        },
    );
    completed.push("transfer-close preserves running shared task ID and cancellation state");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            let index = this.tabs.iter().position(|t| t.id == guarded_id).unwrap();
            this.activate_tab(index, window, cx);
        })
    })?;
    wait(
        handle,
        entity,
        cx,
        "inactive transferred columns resume",
        |this| {
            this.tab().panes.len() == 2
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|pane| pane.watching && pane.loading == LoadState::Ready)
        },
    )
    .await?;
    std::fs::write(root.join("resumed-parent.txt"), "parent watcher")?;
    std::fs::write(root.join("destination/resumed-child.txt"), "child watcher")?;
    wait(handle, entity, cx, "both column watchers", |this| {
        this.tab().panes[0]
            .entries
            .iter()
            .any(|e| e.display_name == "resumed-parent.txt")
            && this.tab().panes[1]
                .entries
                .iter()
                .any(|e| e.display_name == "resumed-child.txt")
    })
    .await?;
    completed.push("inactive merged column tab rebinds and updates both parent and child panes");

    // A long list preserves the top EntryKey across a keyboard-initiated tear-off.
    for i in 0..100 {
        std::fs::write(root.join(format!("scroll-{i:03}.txt")), "scroll fixture")?;
    }
    go(guarded, &guarded_entity, root, cx).await?;
    wait(guarded, &guarded_entity, cx, "large listing", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().entries.len() > 100
    })
    .await?;
    settle_projection_fixture(guarded, &guarded_entity, cx).await?;
    let (coherent, short_request) = guarded.update(cx, |_, _, cx| {
        guarded_entity.update(cx, |this, cx| {
            let pane = this.tab().pane();
            let request = RequestKey {
                tab_id: this.tab().id,
                pane_id: pane.id,
                generation: pane.generation,
            };
            let entry = pane
                .entries
                .iter()
                .find(|e| e.display_name == "scroll-000.txt")
                .unwrap()
                .clone();
            this.receive_directory(request, Ok(vec![entry].into()), cx);
            // Compete with an old-list sort and a new search while replacement is pending.
            this.tab_mut().browser_mut().query = "scroll-000".into();
            this.reproject(cx);
            let pane = this.tab().pane();
            (
                pane.projected
                    .indices
                    .iter()
                    .all(|index| *index < pane.entries.len()),
                request,
            )
        })
    })?;
    ensure!(
        coherent,
        "preserved refresh exposed old projection indices against a shorter replacement listing"
    );
    draw(guarded, cx)?;
    wait(
        guarded,
        &guarded_entity,
        cx,
        "atomic short directory projection",
        |this| {
            let pane = this.tab().pane();
            pane.entries.len() == 1
                && pane.projected.keys.len() == 1
                && pane.projected.keys[0] == pane.entries[0].key
                && pane.entries[0].display_name == "scroll-000.txt"
        },
    )
    .await
    .with_context(|| {
        let actual = inspect(guarded, &guarded_entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            (
                pane.id,
                pane.generation,
                pane.entries.len(),
                pane.projected.keys.len(),
                this.tab().browser().query.clone(),
            )
        });
        format!(
            "short replacement request={short_request:?}; actual (pane, generation, entries, keys, query)={actual:?}"
        )
    })?;
    guarded.update(cx, |_, _, cx| {
        guarded_entity.update(cx, |this, cx| {
            this.tab_mut().browser_mut().query.clear();
            this.load_pane_contents(0, true, cx);
        })
    })?;
    wait(
        guarded,
        &guarded_entity,
        cx,
        "replacement refresh",
        |this| {
            this.tab().pane().loading == LoadState::Ready && this.tab().pane().entries.len() > 100
        },
    )
    .await?;
    completed.push(
        "directory replacement and competing search/sort retain coherent entry/projection pairs",
    );
    key(guarded, "cmd-1", cx)?;
    let list_id = inspect(guarded, &guarded_entity, cx, |this, _, _| this.tab().id)?;
    key(guarded, "cmd-t", cx)?;
    let from = tab_center(guarded, &guarded_entity, list_id, cx)?;
    pointer(guarded, from, Modifiers::default(), 1, cx)?;
    wait(guarded, &guarded_entity, cx, "list focus", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    guarded.update(cx, |_, _, cx| {
        guarded_entity.update(cx, |this, cx| {
            this.tab()
                .pane()
                .scroll
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), px(-700.)));
            cx.notify();
        })
    })?;
    draw(guarded, cx)?;
    let (anchor, anchor_context) = inspect(guarded, &guarded_entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        (
            pane.scroll_anchor().map(|a| a.key),
            (
                pane.pending_anchor.clone(),
                pane.scroll_offset(),
                pane.scroll_pitch,
                pane.entries.len(),
                pane.projected.keys.len(),
                pane.generation,
                pane.loading.clone(),
            ),
        )
    })?;
    frame_key(guarded, "cmd-alt-shift-n", cx).await?;
    let (list_window, list_entity) = windows(cx)
        .into_iter()
        .find(|(h, e)| {
            h.window_id() != handle.window_id()
                && h.window_id() != guarded.window_id()
                && e.read_with(cx, |this, _| this.tabs.iter().any(|tab| tab.id == list_id))
        })
        .context("keyboard detached list")?;
    draw(list_window, cx)?;
    let moved_anchor = inspect(list_window, &list_entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        (
            pane.scroll_anchor().map(|a| a.key),
            pane.pending_anchor.clone(),
            pane.scroll_offset(),
            pane.scroll_pitch,
            pane.entries.len(),
            pane.projected.keys.len(),
            pane.generation,
            pane.loading.clone(),
        )
    })?;
    ensure!(
        moved_anchor.0 == anchor,
        "list scroll anchor reset on keyboard tear-off: before={anchor:?}, context={anchor_context:?}; after={moved_anchor:?}"
    );
    completed.push("keyboard tear-off preserves the visible list item and scroll anchor");
    polish::capture(list_window, "tabs-detached-list-scroll", cx)?;

    let before_ids = ids(guarded, &guarded_entity, cx)?;
    let from = tab_center(guarded, &guarded_entity, before_ids[0], cx)?;
    let target = screen_tab(list_window, &list_entity, list_id, cx)?;
    let to = at_screen(guarded, target, cx)?;
    drag_events(guarded, from, to, false, cx).await?;
    list_window.update(cx, |_, window, _| window.remove_window())?;
    // A native polling frame may arrive before mouse-up, after the destination has closed.
    drag_pointer(guarded, to, false, cx).await?;
    drag_pointer(guarded, to, true, cx).await?;
    ensure!(
        ids(guarded, &guarded_entity, cx)? == before_ids,
        "closed target changed source tabs"
    );
    ensure!(
        windows(cx).len() == 2,
        "closed target spawned an unintended replacement window"
    );
    completed.push("destination closing before release cancels without implicit tear-off");

    let tab_count = ids(guarded, &guarded_entity, cx)?.len();
    guarded.update(cx, |_, _, cx| {
        guarded_entity.update(cx, |this, _| {
            this.settings
                .set("enableMultiWindow", serde_json::json!(false))
                .unwrap();
        })
    })?;
    key(guarded, "cmd-n", cx)?;
    ensure!(
        ids(guarded, &guarded_entity, cx)?.len() == tab_count + 1 && windows(cx).len() == 2,
        "CmdN with multi-window disabled must create a tab"
    );
    guarded.update(cx, |_, _, cx| {
        guarded_entity.update(cx, |this, _| {
            this.settings
                .set("enableMultiWindow", serde_json::json!(true))
                .unwrap();
        })
    })?;
    key(guarded, "cmd-n", cx)?;
    ensure!(
        windows(cx).len() == 3 && ids(guarded, &guarded_entity, cx)?.len() == tab_count + 1,
        "CmdN with multi-window enabled must create a window"
    );
    guarded.update(cx, |_, window, cx| {
        guarded_entity.update(cx, |this, cx| this.show_dialog(Dialog::NewFile, window, cx))
    })?;
    key(guarded, "cmd-n", cx)?;
    ensure!(windows(cx).len() == 3, "CmdN must preserve modal input");
    click(guarded, "dialog-cancel", cx)?;
    completed.push("CmdN respects multi-window preference and modal draft protection");

    let (single, single_entity) = windows(cx)
        .into_iter()
        .find(|(h, _)| h.window_id() != handle.window_id() && h.window_id() != guarded.window_id())
        .context("single-tab policy window")?;
    place(
        single,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let single_ids = ids(single, &single_entity, cx)?;
    let single_frame = frame(single, cx)?;
    let from = tab_center(single, &single_entity, single_ids[0], cx)?;
    drag_events(single, from, point(px(1250.), px(260.)), true, cx).await?;
    ensure!(
        windows(cx).len() == 3
            && ids(single, &single_entity, cx)? == single_ids
            && frame(single, cx)? != single_frame,
        "single-tab tear-off must reuse its native window"
    );
    completed.push("single-tab tear-off reuses the existing native window");

    let before_frame = frame(single, cx)?;
    drag_events(
        single,
        point(px(175.), px(24.)),
        point(px(210.), px(160.)),
        false,
        cx,
    )
    .await?;
    ensure!(
        frame(single, cx)? != before_frame,
        "whole-window drag must move its frame"
    );
    key(single, "escape", cx)?;
    ensure!(
        frame(single, cx)? == before_frame && ids(single, &single_entity, cx)? == single_ids,
        "whole-window cancellation must restore frame and tabs"
    );
    completed.push("whole-window Escape restores its starting frame and tabs");

    place(
        single,
        ScreenRect {
            x: 1100.,
            y: 150.,
            width: 1000.,
            height: 700.,
        },
        cx,
    )?;
    let before_frame = frame(single, cx)?;
    let target = screen_tab(handle, entity, original, cx)?;
    let to = at_screen(single, target, cx)?;
    drag_events(single, point(px(175.), px(24.)), to, false, cx).await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::NewFile, window, cx))
    })?;
    let to = at_screen(single, target, cx)?;
    drag_pointer(single, to, true, cx).await?;
    draw(single, cx)?;
    let restored_frame = frame(single, cx)?;
    ensure!(
        restored_frame == before_frame && ids(single, &single_entity, cx)? == single_ids,
        "destination becoming modal before whole-window release must restore frame: before={before_frame:?}, after={restored_frame:?}"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("failed whole-window landing restores source frame and ownership");

    let before_ids = ids(guarded, &guarded_entity, cx)?;
    let failure_context = inspect(guarded, &guarded_entity, cx, |this, window, cx| {
        format!(
            "can_transfer={}, page={:?}, dialog={:?}, path_editing={}, settings_dirty={}, settings_saving={}, active={}, focused={:?}, contexts={:?}, action_available={}, binding={}",
            this.can_transfer_tabs(),
            this.page,
            this.dialog,
            this.path_editing,
            this.settings_dirty,
            this.settings_saving,
            window.is_window_active(),
            window.focused(cx),
            window.context_stack(),
            window.is_action_available(&crate::app::MoveTabToNewWindow, cx),
            window.keystroke_text_for(&crate::app::MoveTabToNewWindow, cx),
        )
    })?;
    crate::ui_test::FAIL_NEXT_TAB_WINDOW.with(|flag| flag.set(true));
    frame_key(guarded, "cmd-alt-shift-n", cx).await?;
    ensure!(
        ids(guarded, &guarded_entity, cx)? == before_ids
            && windows(cx).len() == 3
            && !crate::ui_test::FAIL_NEXT_TAB_WINDOW.with(|flag| flag.get()),
        "failed window construction must retain all source tabs: before={before_ids:?}, after={:?}, windows={}, pending_failure={}, before_context={failure_context}",
        ids(guarded, &guarded_entity, cx)?,
        windows(cx).len(),
        crate::ui_test::FAIL_NEXT_TAB_WINDOW.with(|flag| flag.get()),
    );
    completed.push("failed window creation leaves source tab ownership intact");

    let dragged = inspect(guarded, &guarded_entity, cx, |this, _, _| this.tab().id)?;
    let from = tab_center(guarded, &guarded_entity, dragged, cx)?;
    drag_events(guarded, from, from + point(px(12.), px(0.)), false, cx).await?;
    frame_key(guarded, "cmd-alt-shift-n", cx).await?;
    ensure!(
        windows(cx).len() == 4 && !ids(guarded, &guarded_entity, cx)?.contains(&dragged),
        "keyboard action did not move the actively dragged source tab"
    );
    let before_release: Vec<_> = windows(cx)
        .into_iter()
        .flat_map(|(h, e)| ids(h, &e, cx).unwrap())
        .collect();
    drag_pointer(guarded, point(px(1300.), px(270.)), false, cx).await?;
    for _ in 0..2 {
        drag_pointer(guarded, point(px(1300.), px(270.)), true, cx).await?;
    }
    let after_release: Vec<_> = windows(cx)
        .into_iter()
        .flat_map(|(h, e)| ids(h, &e, cx).unwrap())
        .collect();
    ensure!(
        before_release == after_release
            && cx.update(|cx| cx.global::<crate::views::native::Windows>().1.is_none()),
        "source tab removal during drag must cancel without preview panic or duplicate terminal commit"
    );
    completed
        .push("keyboard transfer invalidates the old drag; repeated release cannot duplicate tabs");

    place(
        handle,
        ScreenRect {
            x: 40.,
            y: 90.,
            width: 900.,
            height: 600.,
        },
        cx,
    )?;
    if !crate::ui_test::is_running_smoke() {
        // set_frame 的 resize 事件先进入 AppKit；取拖拽坐标前等待真实布局。
        liquid_glass::native_frames(handle, cx, 3).await?;
    }
    let before_overflow = ids(handle, entity, cx)?.len();
    for _ in 0..10 {
        key(handle, "cmd-t", cx)?;
    }
    ensure!(
        ids(handle, entity, cx)?.len() == before_overflow + 10,
        "overflow fixture did not create 10 actual tabs"
    );
    let active_id = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    let active_center = tab_center(handle, entity, active_id, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab_ui
            .strip
            .borrow()
            .contains(&active_center))?,
        "new active tab must be visible when strip overflows"
    );
    let first_id = ids(handle, entity, cx)?[0];
    let first_screen = screen_tab(handle, entity, first_id, cx)?;
    let from = at_screen(handle, first_screen, cx)?;
    let edge = inspect(handle, entity, cx, |this, _, _| {
        let strip = this.tab_ui.strip.borrow();
        point(strip.right() - px(8.), strip.center().y)
    })?;
    let before_offset = inspect(handle, entity, cx, |this, _, _| {
        this.tab_ui.scroll.offset().x
    })?;
    drag_events(handle, from, edge, false, cx).await?;
    ensure!(
        cx.update(|cx| cx.global::<crate::views::native::Windows>().1.is_some()),
        "overflow gesture did not start a real tab drag session"
    );
    for _ in 0..24 {
        drag_pointer(handle, edge, false, cx).await?;
        draw(handle, cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab_ui
            .scroll
            .offset()
            .x)?
            < before_offset - px(60.),
        "dragging at overflow edge must scroll the tab strip: before={before_offset:?}, edge={edge:?}, state={:?}",
        inspect(handle, entity, cx, |this, window, cx| {
            let geometry = unsafe { native::view_geometry(ns_view(window).unwrap()) };
            let top = geometry.as_ref().ok().map(|g| {
                native::window_at_point(
                    ScreenPoint {
                        x: g.content.x + f32::from(edge.x),
                        y: g.content.y + f32::from(edge.y),
                    },
                    &[],
                )
            });
            (
                this.tab_ui.scroll.offset(),
                *this.tab_ui.strip.borrow(),
                this.tab_drag_diagnostics(cx),
                window.is_window_active(),
                geometry,
                top,
            )
        })?
    );
    let middle = edge - point(px(120.), px(0.));
    drag_pointer(handle, middle, false, cx).await?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab_ui
            .indicator
            .is_some())?,
        "overflow destination has no insertion indicator"
    );
    polish::frames(handle, cx, 10).await?;
    polish::capture(handle, "tabs-overflow-dark-insertion", cx)?;
    cx.update(|cx| cx.set_reduce_motion(true));
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.settings
                .set("mode", serde_json::json!("light"))
                .unwrap();
            this.apply_theme(cx);
        })
    })?;
    polish::frames(handle, cx, 2).await?;
    polish::capture(handle, "tabs-minimum-light-reduced-motion", cx)?;
    key(handle, "escape", cx)?;
    completed.push(
        "overflow auto-scroll and insertion render at 900x600 in dark/light and Reduce Motion",
    );
    Ok(())
}
