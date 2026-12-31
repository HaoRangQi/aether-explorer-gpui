use super::*;
use crate::views::file_actions::FileAction;

async fn ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "tray panel ready", |this| {
        this.dialog == Some(Dialog::FileTrays) && !this.dialog_busy && !this.file_trays.loading
    })
    .await?;
    polish::frames(handle, cx, 3).await
}

async fn name(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    if !entity.read_with(cx, |this, _| this.file_trays.renaming) {
        click(handle, "tray-new", cx)?;
        polish::frames(handle, cx, 3).await?;
    }
    click(handle, "tray-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)?;
    click(handle, "tray-save-name", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_none())?,
        "tray name was rejected"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .trays
            .iter()
            .any(|tray| tray.name == value))?,
        "Create/Save did not reach the tray store"
    );
    Ok(())
}

async fn collect(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    names: &[&str],
    create: Option<&str>,
    focus: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, path, cx).await?;
    polish::frames(handle, cx, 3).await?;
    check_files(handle, entity, names, cx)?;
    ensure!(
        entity.read_with(cx, |this, _| {
            let selected = this.selected();
            selected.len() == names.len()
                && selected
                    .iter()
                    .all(|entry| names.contains(&entry.display_name.as_str()))
        }),
        "wrong selection before collecting {names:?} from {path:?}"
    );
    click(handle, "more-actions", cx)?;
    // 收纳工具后“加入暂存区”靠近菜单底部，待展开动画结束再点击。
    polish::frames(handle, cx, 20).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.more_menu),
        "file menu closed before collecting {names:?}"
    );
    click(
        handle,
        ("file-menu-action", FileAction::AddToTray as usize),
        cx,
    )?;
    ready(handle, entity, cx)
        .await
        .with_context(|| format!("opening tray for {names:?} from {path:?}"))?;
    let first = entity.read_with(cx, |this, _| this.file_trays.first_collection());
    if let Some(value) = create {
        if first {
            click(handle, "tray-name", cx)?;
            text(handle, value, cx)?;
        } else {
            name(handle, entity, value, cx).await?;
        }
    }
    if !first {
        click(handle, ("tray-focus", focus), cx)?;
        polish::frames(handle, cx, 6).await?;
        polish::capture(handle, "tray-choose-existing", cx)?;
    }
    click(handle, "tray-add-selection", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_none())?,
        "collecting files failed"
    );
    key(handle, "escape", cx)?;
    Ok(())
}

async fn manager(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    both: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "file-trays", cx)?;
    ready(handle, entity, cx).await?;
    if entity.read_with(cx, |this, _| this.file_trays.collecting.is_some()) {
        click(handle, "tray-manage", cx)?;
        ready(handle, entity, cx).await?;
    }
    if both {
        click(handle, ("tray-check", 1usize), cx)?;
    }
    Ok(())
}

async fn preflight(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "tray transfer preflight", |this| {
        this.dialog == Some(Dialog::TransferTarget)
            && !this.dialog_busy
            && (this.operation_plan.is_some()
                || this.operation_conflict
                || this.dialog_error.is_some())
    })
    .await
}

async fn submit(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "tray task completed", |this| {
        this.dialog.is_none()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await?;
    polish::frames(handle, cx, 3).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "file tray fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, "file-trays", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .trays
            .is_empty()
            && !this.file_trays.can_transfer())?,
        "empty tray panel enabled a transfer"
    );
    key(handle, "escape", cx)?;
    completed.push("toolbar opens named file trays");

    let a = root.join("tray-source-a");
    let b = root.join("tray-source-b");
    let c = root.join("tray-source-c");
    for folder in [&a, &b, &c] {
        std::fs::create_dir(folder)?;
    }
    for (path, bytes) in [
        (a.join("shared.txt"), "shared A"),
        (a.join("one.txt"), "one"),
        (b.join("shared.txt"), "shared B"),
        (b.join("two.txt"), "two"),
        (c.join("three.txt"), "three"),
    ] {
        std::fs::write(path, bytes)?;
    }
    go(handle, entity, &a, cx).await?;
    row(handle, entity, "one.txt", Modifiers::default(), 1, cx)?;
    click(handle, "selection-tray", cx)?;
    ready(handle, entity, cx).await?;
    let source = settings_controls::bounds(handle, ("tray-source", 0usize))?;
    let field = settings_controls::bounds(handle, "tray-name")?;
    let action = settings_controls::bounds(handle, "tray-add-selection")?;
    ensure!(
        source.bottom() < field.top() && field.bottom() < action.top(),
        "tray source, name and submit overlap"
    );
    polish::capture(handle, "tray-single", cx)?;
    key(handle, "escape", cx)?;
    go(handle, entity, root, cx).await?;
    check_files(handle, entity, &["tray-source-a", "tray-source-b"], cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().pane().selection_info().folders
            == 2)
    );
    polish::capture(handle, "folder-selection", cx)?;
    key(handle, "cmd-shift-r", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| !this.show_smart_submit()));
    polish::capture(handle, "folder-smart", cx)?;
    click(handle, "smart-selection-copy", cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        this.dialog == Some(Dialog::TransferTarget)
            && this
                .transfer_target
                .draft
                .as_ref()
                .is_some_and(|draft| draft.sources.len() == 2)
    }));
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 4).await?;
    click(handle, "selection-move", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.dialog == Some(Dialog::TransferTarget)));
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 4).await?;
    click(handle, "file-trays", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.file_trays.first_collection()
            && this.file_trays.collecting.as_ref().unwrap().len() == 2)
    );
    polish::capture(handle, "tray-first", cx)?;
    click(handle, "tray-add-selection", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.file_trays.collected
        && this.file_trays.unique_count() == 2));
    polish::capture(handle, "tray-saved", cx)?;
    click(handle, "tray-manage", cx)?;
    ready(handle, entity, cx).await?;
    polish::capture(handle, "tray-manage", cx)?;
    click(handle, "tray-delete", cx)?;
    ensure!(!entity.read_with(cx, |this, _| this.file_trays.can_transfer()));
    click(handle, "tray-confirm-clear", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(a.join("one.txt").exists() && b.join("two.txt").exists());
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| this.dialog.is_none()
            && this.focus.is_focused(window))?,
        "Escape after deletion did not return focus to files"
    );
    completed.push("folder shortcuts preserve selection and first collection needs no name");
    go(handle, entity, &a, cx).await?;
    go(handle, entity, root, cx).await?;
    // 返回目录时应恢复 A、B 两项。取消勾选 B，再勾选不相邻的 C。
    ensure!(
        entity.read_with(cx, |this, _| this.tab().pane().selection_info().folders
            == 2)
    );
    for folder in ["tray-source-b", "tray-source-c"] {
        let id = list_columns::check_id(handle, entity, 0, Some(folder), cx)?;
        click(handle, id, cx)?;
    }
    click(handle, "selection-tray", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.file_trays.collecting.as_ref().is_some_and(|items| {
            items.len() == 2 && items.iter().all(|(path, _)| path == &a || path == &c)
        })
    }));
    key(handle, "escape", cx)?;
    completed
        .push("non-adjacent checked folders arrive together; cancelling keeps the store empty");
    collect(
        handle,
        entity,
        &a,
        &["one.txt", "shared.txt"],
        Some("资料 A"),
        0,
        cx,
    )
    .await?;
    collect(
        handle,
        entity,
        &b,
        &["shared.txt", "two.txt"],
        Some("资料 B"),
        1,
        cx,
    )
    .await?;
    collect(handle, entity, &c, &["three.txt"], None, 1, cx).await?;
    collect(handle, entity, &a, &["shared.txt"], None, 1, cx).await?;
    collect(handle, entity, &a, &["shared.txt"], None, 1, cx).await?;
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.file_trays.trays.len()
            == 2
            && this.file_trays.items().len() == 6
            && this.file_trays.unique_count() == 5)?,
        "tray collection did not preserve cross-source names or deduplicate same-tray references"
    );
    completed.push(
        "three directories collected into two trays; duplicates and same names preserved correctly",
    );

    click(handle, ("tray-focus", 1usize), cx)?;
    click(handle, "tray-rename", cx)?;
    ensure!(!entity.read_with(cx, |this, _| this.file_trays.can_transfer()));
    name(handle, entity, "项目 B", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .focused_tray()
            .is_some_and(|tray| tray.name == "项目 B"))?,
        "renaming changed the wrong tray"
    );
    completed.push("named tray rename preserves references");
    for (width, height, label) in [
        (900., 600., "file-trays-narrow"),
        (1200., 800., "file-trays-wide"),
    ] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 6).await?;
        polish::capture(handle, label, cx)?;
    }
    key(handle, "escape", cx)?;

    let target = root.join("destination");
    go(handle, entity, &target, cx).await?;
    manager(handle, entity, true, cx).await?;
    click(handle, "tray-copy", cx)?;
    preflight(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.operation_conflict
            && this.operation_plan.is_none()
            && this
                .transfer_target
                .draft
                .as_ref()
                .is_some_and(|draft| draft.sources.len() == 5))?,
        "same-name sources did not require a conflict strategy"
    );
    draw(handle, cx)?;
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s == "已选 5 项 · 新增 4 · 来源重名 1"),
        "tray references were counted as incoming files or overwrites"
    );
    polish::capture(handle, "tray-source-conflicts", cx)?;
    click(handle, ("target-conflict", 1usize), cx)?;
    preflight(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .operation_plan
            .is_some())?,
        "Keep both did not create a fresh plan"
    );
    let previous = inspect(handle, entity, cx, |this, _, _| {
        this.operation_plan.as_ref().unwrap().id.clone()
    })?;
    click(handle, ("target-conflict", 0usize), cx)?;
    preflight(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .operation_plan
            .is_none()
            && this.operation_conflict)?,
        "changing back to Abort kept the old executable plan"
    );
    click(handle, ("target-conflict", 1usize), cx)?;
    preflight(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .operation_plan
            .as_ref()
            .is_some_and(|plan| plan.id != previous))?,
        "changing conflict strategy did not reprepare the batch"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Escape did not close tray transfer; focus/dialog={:?}",
        inspect(handle, entity, cx, |this, window, cx| (
            this.dialog,
            this.form["transfer-target"]
                .focus_handle(cx)
                .is_focused(window),
            this.form["tray-name"].focus_handle(cx).is_focused(window),
            this.focus.is_focused(window),
            this.workspace_focus.is_focused(window)
        ))?
    );
    ensure!(
        !target.join("one.txt").exists() && a.join("one.txt").exists(),
        "cancelled tray copy changed files"
    );
    completed.push("multi-tray copy freezes five sources and cancellation changes no files");
    manager(handle, entity, true, cx).await?;
    click(handle, "tray-copy", cx)?;
    preflight(handle, entity, cx).await?;
    click(handle, ("target-conflict", 1usize), cx)?;
    preflight(handle, entity, cx).await?;
    submit(handle, entity, cx).await?;
    let mut contents = std::fs::read_dir(&target)?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .collect::<Vec<_>>();
    contents.sort();
    ensure!(
        contents.iter().any(|body| body == "shared A")
            && contents.iter().any(|body| body == "shared B")
            && target.join("one.txt").exists()
            && target.join("two.txt").exists()
            && target.join("three.txt").exists(),
        "batch copy lost same-name sources or bytes"
    );
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .items()
            .len()
            == 6)?,
        "copy consumed tray references"
    );
    key(handle, "escape", cx)?;
    completed.push("confirmed Keep both copies all five files and keeps six tray references");

    std::fs::rename(c.join("three.txt"), c.join("three-original.txt"))?;
    std::fs::write(c.join("three.txt"), "replacement must never be copied")?;
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .file_trays
            .issues
            .is_empty()
            && !this.file_trays.can_transfer())?,
        "same-path replacement was silently rebound"
    );
    click(handle, "tray-copy", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::FileTrays))?,
        "invalid selection opened an executable plan"
    );
    key(handle, "escape", cx)?;
    std::fs::remove_file(c.join("three.txt"))?;
    std::fs::rename(c.join("three-original.txt"), c.join("three.txt"))?;
    completed.push("same-path replacement blocks the whole selection without rebinding");

    // 目标取双栏的活动右侧，而不是左侧或上次目标。
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-4", cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    let move_target = root.join("move-target");
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &move_target.to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "empty right-pane destination", |this| {
        this.local_directory().as_deref() == Some(move_target.as_path())
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .target
            .as_deref()
            == Some(move_target.as_path()))?,
        "tray target did not follow active dual pane"
    );
    click(handle, "tray-move", cx)?;
    preflight(handle, entity, cx).await?;
    click(handle, ("target-conflict", 2usize), cx)?;
    preflight(handle, entity, cx).await?;
    ensure!(
        std::fs::read_dir(&move_target)?.count() == 0
            && a.join("one.txt").exists()
            && b.join("two.txt").exists()
            && c.join("three.txt").exists(),
        "tray move changed files before confirmation"
    );
    submit(handle, entity, cx).await?;
    ensure!(
        std::fs::read_dir(&move_target)?.count() == 4
            && std::fs::read_to_string(move_target.join("one.txt"))? == "one"
            && std::fs::read_to_string(move_target.join("two.txt"))? == "two"
            && std::fs::read_to_string(move_target.join("three.txt"))? == "three"
            && !a.join("one.txt").exists()
            && !b.join("two.txt").exists()
            && !c.join("three.txt").exists()
            && (a.join("shared.txt").exists() ^ b.join("shared.txt").exists()),
        "Skip move did not preserve exactly the conflicting source"
    );
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .items()
            .len()
            == 1
            && this.file_trays.issues.is_empty())?,
        "move did not clean only actual Moved references while keeping skipped sources"
    );
    let persisted = inspect(handle, entity, cx, |this, _, _| {
        this.file_trays.trays.clone()
    })?;
    let saved_path = inspect(handle, entity, cx, |this, _, _| {
        this.paths.data.join("file-trays-expected.json")
    })?;
    std::fs::write(saved_path, serde_json::to_vec(&persisted)?)?;
    completed.push("active dual-pane move uses recorded effects; skipped source stays; copied source references clean precisely");
    polish::capture(handle, "file-trays-after-move", cx)?;
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "restart fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let path = inspect(handle, entity, cx, |this, _, _| {
        this.paths.data.join("file-trays-expected.json")
    })?;
    let expected: Vec<aether_core::file_trays::FileTray> =
        serde_json::from_slice(&std::fs::read(path)?)?;
    manager(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .trays
            .clone())?
            == expected,
        "application restart lost tray data"
    );
    completed.push("application restart preserves exact tray identities, names and references");
    click(handle, ("tray-focus", 1usize), cx)?;
    let kept = inspect(handle, entity, cx, |this, _, _| {
        this.file_trays.focused_tray().unwrap().items[0]
            .location
            .clone()
    })?;
    click(handle, ("tray-remove", 0usize), cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .focused_tray()
            .unwrap()
            .items
            .is_empty())?
            && matches!(&kept, aether_core::Location::Local(path) if path.exists()),
        "removing the last reference changed the original file"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Escape did not close the tray panel after removing the last reference"
    );
    completed.push("removing the last reference preserves the file and keyboard dismissal");
    let source = kept.local_path()?;
    collect(
        handle,
        entity,
        source.parent().unwrap(),
        &[source.file_name().unwrap().to_str().unwrap()],
        None,
        1,
        cx,
    )
    .await?;
    manager(handle, entity, true, cx).await?;
    click(handle, ("tray-focus", 1usize), cx)?;
    click(handle, "tray-clear", cx)?;
    click(handle, "tray-confirm-clear", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .file_trays
            .focused_tray()
            .unwrap()
            .items
            .is_empty())?,
        "clear did not remove references"
    );
    ensure!(
        matches!(&kept,aether_core::Location::Local(path) if path.exists()),
        "clearing tray deleted original"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Escape did not close the tray panel after clearing"
    );
    completed.push("clear requires confirmation and preserves original file");
    manager(handle, entity, true, cx).await?;
    click(handle, ("tray-focus", 1usize), cx)?;
    click(handle, "tray-delete", cx)?;
    click(handle, "tray-confirm-clear", cx)?;
    ready(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.file_trays.trays.len())? == 1,
        "delete removed wrong number of trays"
    );
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Escape did not close the tray panel after deleting"
    );
    completed.push("delete removes only the selected tray");

    key(handle, "cmd-shift-n", cx)?;
    let (other_handle, other_entity) = super::tab_windows::windows(cx)
        .into_iter()
        .find(|(other, _)| other.window_id() != handle.window_id())
        .context("second file tray window")?;
    wait(
        other_handle,
        &other_entity,
        cx,
        "second tray window",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    manager(handle, entity, false, cx).await?;
    manager(other_handle, &other_entity, false, cx).await?;
    name(other_handle, &other_entity, "共享区", cx).await?;
    wait(handle, entity, cx, "cross-window tray creation", |this| {
        !this.file_trays.loading && this.file_trays.trays.len() == 2
    })
    .await?;
    click(handle, ("tray-focus", 1usize), cx)?;
    click(handle, "tray-delete", cx)?;
    click(other_handle, "tray-delete", cx)?;
    click(other_handle, "tray-confirm-clear", cx)?;
    ready(other_handle, &other_entity, cx).await?;
    wait(handle, entity, cx, "cross-window tray deletion", |this| {
        !this.file_trays.loading
            && this.file_trays.trays.len() == 1
            && this.file_trays.destructive.is_none()
    })
    .await?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "cross-window refresh broke keyboard dismissal"
    );
    completed
        .push("windows share tray changes and stale deletion cannot target a neighboring tray");
    Ok(())
}
