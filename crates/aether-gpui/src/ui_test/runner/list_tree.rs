use super::*;
use crate::views::file_actions::FileAction;
use aether_core::Location;
use settings_controls::bounds;

fn assert_safe(this: &Explorer) -> bool {
    let pane = this.tab().pane();
    pane.selection.selected.is_empty()
        && pane.selection.anchor.is_none()
        && pane.selection.focused.is_none()
        && pane.selected_entries().is_empty()
        && pane.selection_info().indices.is_empty()
        && [
            FileAction::Trash,
            FileAction::PermanentDelete,
            FileAction::Rename,
            FileAction::Cut,
            FileAction::AddToTray,
            FileAction::Copy,
        ]
        .iter()
        .all(|&action| !this.file_action_enabled(action))
        && this.dialog.is_none()
        && this.preview_attachment.is_none()
        && this.preview_text.is_none()
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "tree fixture", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().projected.keys.len() == 5
    })
    .await?;
    key(handle, "cmd-1", cx)?;
    let id = |prefix: &str, name: &str| {
        format!(
            "{prefix}-1-{}",
            Location::Local(root.join(name)).stable_key()
        )
    };
    let toggle = |name: &str| id("tree-toggle", name);
    let child = |name: &str| id("tree-child", name);
    let checked = |name: &str| id("file-check", name);
    let visible = |this: &Explorer, name: &str| {
        this.tab()
            .pane()
            .list_position(&aether_core::EntryKey(Location::Local(root.join(name))))
            .is_some()
    };
    let ready = |this: &Explorer, name: &str| {
        this.tab()
            .pane()
            .tree
            .probes
            .get(&root.join(name))
            .is_some_and(|(_, ok)| *ok)
    };
    wait(handle, entity, cx, "disclosure", |this| {
        ready(this, "destination") && ready(this, "move-target")
    })
    .await?;
    click(handle, checked("destination"), cx)?;
    let chosen = |this: &Explorer| {
        this.tab()
            .pane()
            .selected_entries()
            .iter()
            .map(|e| e.path.clone())
            .collect::<Vec<_>>()
            == [root.join("destination")]
    };
    click(handle, toggle("destination"), cx)?;
    wait(handle, entity, cx, "expanded child", |this| {
        visible(this, "destination/child.txt")
    })
    .await?;
    let arrow = bounds(handle, toggle("destination"))?;
    pointer(handle, arrow.center(), Modifiers::default(), 2, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| chosen(this)
            && visible(this, "destination/child.txt")
            && this.tab().pane().projected.keys.len() == 5)?,
        "arrow changed selection, count or navigation"
    );
    click(handle, toggle("destination"), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| chosen(this)
            && this.tab().pane().list_len() == 5)?,
        "arrow-only collapse lost explicit selection"
    );
    completed.push("disclosure preserves explicit root selection, double click does not navigate");
    click(handle, toggle("destination"), cx)?;
    wait(handle, entity, cx, "nested folder", |this| {
        visible(this, "destination/旧版")
    })
    .await?;
    wait(handle, entity, cx, "nested arrow", |this| {
        ready(this, "destination/旧版")
    })
    .await?;
    click(handle, toggle("destination/旧版"), cx)?;
    click(handle, toggle("move-target"), cx)?;
    wait(handle, entity, cx, "nested siblings", |this| {
        visible(this, "destination/旧版/合同.txt") && visible(this, "move-target/child.txt")
    })
    .await?;
    ensure!(
        bounds(handle, checked("destination/child.txt")).is_err(),
        "child checkbox was rendered"
    );
    polish::capture(handle, "tree-expanded", cx)?;
    let first = bounds(handle, child("destination/child.txt"))?;
    let blank = point(
        bounds(handle, checked("destination"))?.center().x,
        first.center().y,
    );
    pointer(handle, blank, Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this))?,
        "indent checkbox space selected a file"
    );
    let end = first.center() + point(px(36.), px(0.));
    settings_controls::drag_start(handle, first.center(), end, cx)?;
    ensure!(
        !cx.update(|cx| cx.has_active_drag()),
        "a child produced a drag payload"
    );
    settings_controls::drag_release(handle, end, cx)?;
    let position = bounds(handle, child("destination/旧版"))?.center();
    let source = root.with_extension("external.txt");
    std::fs::write(&source, "external")?;
    let paths = ExternalPaths([source.clone()].into_iter().collect());
    let task_count = inspect(handle, entity, cx, |this, _, _| {
        this.services.tasks.snapshot().len()
    })?;
    for event in [
        FileDropEvent::Entered { position, paths },
        FileDropEvent::Pending { position },
        FileDropEvent::Submit { position },
        FileDropEvent::Ended,
    ] {
        handle.update(cx, |_, window, cx| {
            window.dispatch_event(PlatformInput::FileDrop(event), cx);
        })?;
        draw(handle, cx)?;
    }
    let from = bounds(
        handle,
        format!(
            "list-cell-1-name-{}",
            Location::Local(root.join("alpha.txt")).stable_key()
        ),
    )?
    .center();
    settings_controls::drag_start(handle, from, position, cx)?;
    ensure!(
        cx.update(|cx| cx.has_active_drag()),
        "control root drag did not start"
    );
    settings_controls::drag_release(handle, position, cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.pending_operation.is_none()
            && this.operation_plan.is_none()
            && this.services.tasks.snapshot().len() == task_count
            && this.error.is_none())?
            && !root.join(source.file_name().unwrap()).exists()
            && !root
                .join("destination/旧版")
                .join(source.file_name().unwrap())
                .exists()
            && root.join("alpha.txt").exists(),
        "drop leaked to parent directory"
    );
    key(handle, "escape", cx)?;
    let last = bounds(handle, checked("beta.txt"))?;
    let start = point(last.center().x, last.bottom() + px(32.));
    settings_controls::drag_start(handle, start, first.center(), cx)?;
    settings_controls::drag_release(handle, first.center(), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let selected = this.selected();
            selected.len() == 4
                && selected
                    .iter()
                    .all(|e| e.path.parent() == Some(root) && e.path != root.join("destination"))
        })?,
        "marquee did not use expanded screen coordinates"
    );
    completed.push(
        "external and internal drops blocked on child; marquee includes only intersected roots",
    );
    key(handle, "escape", cx)?;
    click(handle, checked("destination"), cx)?;
    open_with::right_click_at(handle, first, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this))?
            && bounds(handle, ("file-menu-action", FileAction::Open as usize)).is_ok()
            && bounds(handle, ("file-menu-action", FileAction::Trash as usize)).is_err()
            && bounds(handle, ("file-menu-action", FileAction::Paste as usize)).is_err(),
        "child menu borrowed parent or directory actions"
    );
    polish::capture(handle, "tree-child-menu", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 30).await?;
    completed.push("blank checkbox space, blocked drag source and browse-only child context menu");
    for (name, shift, platform) in [
        ("destination/child.txt", false, false),
        ("destination/旧版/合同.txt", true, false),
        ("move-target/child.txt", false, true),
        ("destination/旧版/合同.txt", true, true),
    ] {
        let pos = bounds(handle, child(name))?.center();
        pointer(
            handle,
            pos,
            Modifiers {
                platform,
                shift,
                ..Default::default()
            },
            1,
            cx,
        )?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| assert_safe(this)
                && this
                    .tab()
                    .pane()
                    .browsed()
                    .is_some_and(|e| e.path == root.join(name)))?,
            "child became executable or wrong focus: {name}"
        );
    }
    polish::capture(handle, "tree-browse", cx)?;
    completed.push("nested browsing and all modifier combinations leave no file action or anchor");
    click(handle, checked("destination"), cx)?;
    click(handle, child("destination/child.txt"), cx)?;
    click(handle, toggle("destination"), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this)
            && !visible(this, "destination/child.txt"))?,
        "collapse promoted parent to selection"
    );
    let tasks = inspect(handle, entity, cx, |this, _, _| {
        this.services.tasks.snapshot().len()
    })?;
    key(handle, "delete", cx)?;
    key(handle, "cmd-backspace", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this)
            && this.services.tasks.snapshot().len() == tasks)?
            && std::fs::read(root.join("destination/旧版/合同.txt"))? == b"v1"
            && std::fs::read(root.join("destination/child.txt"))? == b"Miller focus fixture\n",
        "delete after collapse reached an object"
    );
    completed.push("parent selected → child browsed → collapsed → Delete and cmd-backspace: no task and originals intact");
    key(handle, "right", cx)?;
    wait(handle, entity, cx, "keyboard expansion", |this| {
        visible(this, "destination/child.txt")
    })
    .await?;
    key(handle, "right", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this)
            && this.tab().pane().browsed().is_some_and(
                |e| e.path.parent() == Some(root.join("destination").as_path())
            ))?,
        "right arrow did not browse"
    );
    key(handle, "left", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this)
            && this
                .tab()
                .pane()
                .browsed()
                .is_some_and(|e| e.path == root.join("destination")))?,
        "returning to parent selected it"
    );
    key(handle, "cmd-a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .tree
            .focus
            .is_none()
            && this.selected().len() == 5
            && this
                .selected()
                .iter()
                .all(|e| e.path.parent() == Some(root)))?,
        "select all leaked children"
    );
    key(handle, "cmd-alt-a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "invert picked children"
    );
    click(handle, checked("destination"), cx)?;
    key(handle, "shift-down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 2
            && this
                .selected()
                .iter()
                .all(|e| e.path.parent() == Some(root)))?,
        "shift included a child"
    );
    completed.push("keyboard browse, parent return, select all, invert and Shift skip children");
    let header = list_columns::check_id(handle, entity, 0, None, cx)?;
    click(handle, header.clone(), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 5)?,
        "mixed header selected child rows"
    );
    click(handle, header, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().is_empty())?,
        "header did not clear all"
    );
    key(handle, "j", cx)?;
    key(handle, "b", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| assert_safe(this)
            && this
                .tab()
                .pane()
                .browsed()
                .is_some_and(|e| e.path == root.join("destination/旧版")))?,
        "pinyin did not browse the child folder"
    );
    key(handle, "cmd-4", cx)?;
    wait(handle, entity, cx, "dual tree", |this| {
        this.tab().panes.len() == 2 && this.tab().panes[1].projected.keys.len() == 5
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes[1]
            .list_len()
            == 5
            && this.tab().panes[0].list_len() > 5)?,
        "tree leaked across panes"
    );
    polish::capture(handle, "tree-dual", cx)?;
    key(handle, "cmd-4", cx)?;
    completed.push(
        "header counts root only, pinyin browses child, same-path dual panes stay independent",
    );
    std::fs::write(root.join("destination/live.txt"), "refresh")?;
    wait(handle, entity, cx, "branch watcher", |this| {
        visible(this, "destination/live.txt")
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !visible(
            this,
            "destination/.hidden"
        ))?,
        "hidden file visible"
    );
    completed.push("branch watcher updates visible children without exposing hidden entries");
    key(handle, "cmd-2", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .tree
            .roots
            .is_empty()
            && this.tab().pane().tree.focus.is_none())?,
        "grid retained tree state"
    );
    std::fs::create_dir(root.join(".agents"))?;
    std::fs::write(root.join(".gitignore"), "target/")?;
    entity.update(cx, |this, cx| {
        this.set_setting("showHiddenFiles", true.into(), cx)
    });
    wait(handle, entity, cx, "show hidden root entries", |this| {
        this.tab().pane().loading == LoadState::Ready
            && visible(this, ".agents")
            && visible(this, ".gitignore")
    })
    .await?;
    polish::capture(handle, "grid-hidden", cx)?;
    key(handle, "cmd-1", cx)?;
    wait(handle, entity, cx, "list after grid", |this| {
        ready(this, "destination")
    })
    .await?;
    click(handle, toggle("destination"), cx)?;
    wait(handle, entity, cx, "reopen after grid", |this| {
        visible(this, "destination/旧版") && visible(this, "destination/.hidden")
    })
    .await?;
    ensure!(
        bounds(handle, checked(".gitignore")).is_ok()
            && bounds(handle, checked("destination/.hidden")).is_err(),
        "showing hidden items changed the selection scope"
    );
    polish::capture(handle, "tree-hidden", cx)?;
    completed.push("hidden roots and children respect visibility and current-folder selection");
    click(handle, child("destination/旧版"), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "enter child", |this| {
        this.tab().pane().location == Location::Local(root.join("destination/旧版"))
            && this.tab().pane().projected.keys.len() == 1
    })
    .await?;
    click(
        handle,
        list_columns::check_id(handle, entity, 0, Some("合同.txt"), cx)?,
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .selected()
            .first()
            .is_some_and(
                |e| e.path == root.join("destination/旧版/合同.txt")
            ))?,
        "entered file not selectable"
    );
    completed.push("entering the folder makes its direct child selectable");
    Ok(())
}
