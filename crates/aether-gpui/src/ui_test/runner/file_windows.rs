use super::*;

fn source_point(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<Point<Pixels>> {
    draw(handle, cx)?;
    inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let entry = pane
            .entries
            .iter()
            .find(|entry| entry.display_name == name)?;
        this.pointer
            .rows
            .borrow()
            .get(&(pane.id, entry.key.clone()))
            .map(|bounds| bounds.center())
    })?
    .context("source file row is not visible")
}

fn drag_between_windows(
    source: AnyWindowHandle,
    source_entity: &Entity<Explorer>,
    target: AnyWindowHandle,
    target_entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let from = source_point(source, source_entity, name, cx)?;
    draw(target, cx)?;
    let to = inspect(target, target_entity, cx, |this, _, _| {
        this.pointer
            .panes
            .borrow()
            .get(&0)
            .map(|bounds| point(bounds.center().x, bounds.bottom() - px(40.)))
    })?
    .context("target file area is not visible")?;
    source.update(cx, |_, window, cx| {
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
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: from + point(px(16.), px(0.)),
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })?;
    ensure!(
        cx.update(|cx| cx.has_active_drag()),
        "file drag did not start from its row"
    );
    draw(source, cx)?;
    target.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: to,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })?;
    draw(target, cx)?;
    target.update(cx, |_, window, cx| {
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
    draw(target, cx)?;
    ensure!(
        !cx.update(|cx| cx.has_active_drag()),
        "target did not consume the file drag"
    );
    Ok(())
}

pub(super) async fn run(
    source: AnyWindowHandle,
    source_entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(source, source_entity, cx, "source files", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(source, "cmd-shift-n", cx)?;
    let (target, target_entity) = tab_windows::windows(cx)
        .into_iter()
        .find(|(handle, _)| handle.window_id() != source.window_id())
        .context("second native file window was not created")?;
    wait(target, &target_entity, cx, "second window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    go(target, &target_entity, &root.join("destination"), cx).await?;
    let services = inspect(source, source_entity, cx, |this, _, _| {
        this.services.clone()
    })?;
    ensure!(
        inspect(target, &target_entity, cx, |this, _, _| {
            std::sync::Arc::ptr_eq(&this.services, &services)
        })?,
        "windows must share file tasks and clipboard ownership"
    );

    row(
        source,
        source_entity,
        "beta.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    key(source, "cmd-x", cx)?;
    key(target, "cmd-v", cx)?;
    wait(
        target,
        &target_entity,
        cx,
        "cross-window move preview",
        |this| {
            this.dialog == Some(Dialog::Transfer)
                && !this.dialog_busy
                && this.operation_plan.is_some()
        },
    )
    .await?;
    ensure!(
        root.join("beta.txt").is_file() && !root.join("destination/beta.txt").exists(),
        "cross-window cut/paste moved files before confirmation"
    );
    key(target, "escape", cx)?;
    ensure!(
        root.join("beta.txt").is_file() && !root.join("destination/beta.txt").exists(),
        "cancelling cross-window cut/paste changed files"
    );
    completed.push("cross-window-cut-paste-preview-and-cancel-preserve-both-directories");
    key(target, "cmd-v", cx)?;
    confirm(target, &target_entity, cx).await?;
    ensure!(
        !root.join("beta.txt").exists()
            && std::fs::read(root.join("destination/beta.txt"))? == b"beta fixture\n",
        "cross-window cut/paste did not move the exact source bytes"
    );
    completed.push("cross-window-cut-paste-confirm-removes-source-and-preserves-destination-bytes");

    target_entity.update(cx, |this, _| {
        this.settings
            .set("crossWindowDropDefault", json!("move"))
            .unwrap();
    });
    row(
        source,
        source_entity,
        "alpha.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    drag_between_windows(
        source,
        source_entity,
        target,
        &target_entity,
        "alpha.txt",
        cx,
    )?;
    wait(
        target,
        &target_entity,
        cx,
        "cross-window drag move preview",
        |this| {
            this.dialog == Some(Dialog::Transfer)
                && !this.dialog_busy
                && this.operation_plan.is_some()
        },
    )
    .await?;
    ensure!(
        root.join("alpha.txt").is_file() && !root.join("destination/alpha.txt").exists(),
        "cross-window file drag bypassed confirmation"
    );
    polish::capture(target, "cross-window-file-move-preview", cx)?;
    confirm(target, &target_entity, cx).await?;
    ensure!(
        !root.join("alpha.txt").exists()
            && std::fs::read(root.join("destination/alpha.txt"))? == b"alpha fixture\n",
        "cross-window application file drag copied instead of moving or changed bytes"
    );
    completed.push("cross-window-application-file-drag-honors-move-preference-and-confirmation");

    target_entity.update(cx, |this, _| {
        this.settings
            .set("crossWindowDropDefault", json!("ask"))
            .unwrap();
    });
    row(
        source,
        source_entity,
        "apricot.txt",
        Modifiers::default(),
        1,
        cx,
    )?;
    drag_between_windows(
        source,
        source_entity,
        target,
        &target_entity,
        "apricot.txt",
        cx,
    )?;
    wait(
        target,
        &target_entity,
        cx,
        "cross-window drop choice",
        |this| this.dialog == Some(Dialog::DropChoice),
    )
    .await?;
    key(target, "escape", cx)?;
    ensure!(
        root.join("apricot.txt").is_file() && !root.join("destination/apricot.txt").exists(),
        "cancelling cross-window drop choice changed files"
    );
    completed.push("cross-window-application-file-drag-ask-and-cancel-leave-source-intact");
    drag_between_windows(
        source,
        source_entity,
        target,
        &target_entity,
        "apricot.txt",
        cx,
    )?;
    wait(
        target,
        &target_entity,
        cx,
        "cross-window drop choice again",
        |this| this.dialog == Some(Dialog::DropChoice),
    )
    .await?;
    click(target, "drop-move", cx)?;
    confirm(target, &target_entity, cx).await?;
    ensure!(
        !root.join("apricot.txt").exists()
            && std::fs::read(root.join("destination/apricot.txt"))? == b"apricot fixture\n",
        "cross-window drop choice did not move the requested file"
    );
    completed.push("cross-window-application-file-drag-ask-move-uses-the-confirmed-task");
    wait(
        source,
        source_entity,
        cx,
        "source watcher after cross-window moves",
        |this| {
            !this.tab().pane().entries.iter().any(|entry| {
                matches!(
                    entry.display_name.as_str(),
                    "alpha.txt" | "apricot.txt" | "beta.txt"
                )
            })
        },
    )
    .await?;
    wait(
        target,
        &target_entity,
        cx,
        "destination watcher after cross-window moves",
        |this| {
            ["alpha.txt", "apricot.txt", "beta.txt"].iter().all(|name| {
                this.tab()
                    .pane()
                    .entries
                    .iter()
                    .any(|entry| entry.display_name == *name)
            })
        },
    )
    .await?;
    ensure!(
        std::fs::read(root.join("destination/child.txt"))? == b"Miller focus fixture\n",
        "cross-window moves changed an unrelated destination file"
    );
    polish::capture(source, "cross-window-file-source-after", cx)?;
    polish::capture(target, "cross-window-file-target-after", cx)?;
    completed.push("both-window-watchers-refresh-after-moves-and-unrelated-files-remain-intact");
    target.update(cx, |_, window, _| window.remove_window())?;
    ensure!(
        tab_windows::windows(cx).len() == 1,
        "file transfer scenario leaked a second window"
    );
    Ok(())
}
