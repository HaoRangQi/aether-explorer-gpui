//! 真实标签、路径历史、目录树和任务快照共用外部集合模板。
use super::*;
use aether_core::skin_plugins::SkinPackage;
use aether_core::{Location, OperationResult, TaskState};

// 发布构建不带 element_id。按任务组核对模板真实呈现的状态，不读取后台快照代替画面。
fn expect_task_status(handle: AnyWindowHandle, expected: &str, cx: &mut AsyncApp) -> Result<()> {
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("skin-scenes requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let nodes = tree["nodes"].as_object().context("missing AX nodes")?;
    let card = nodes
        .values()
        .find(|v| v["aria"]["role"] == "Group" && v["aria"]["label"] == "模板中的真实任务")
        .context("missing task card")?;
    let fields = card["children"]
        .as_array()
        .context("missing rendered task fields")?;
    for text in ["模板中的真实任务", expected] {
        ensure!(
            fields
                .iter()
                .filter_map(|id| nodes.get(id.as_str()?))
                .any(|n| n["aria"]["role"] == "Label" && n["aria"]["label"] == text),
            "missing task field {text}"
        );
    }
    Ok(())
}

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bytes = std::fs::read(external.join("workspace.json"))?;
    let package = SkinPackage::parse(&bytes)?;
    let draft = scene_drafts(entity, cx).join("workspace-draft.json");
    std::fs::write(&draft, &bytes)?;
    let initial = entity.read_with(cx, |this, _| {
        (
            this.tab().id,
            this.local_directory().unwrap(),
            this.tab().pane().selection.selected.clone(),
        )
    });
    let services = entity.read_with(cx, |this, _| this.services.clone());
    let listeners = services.task_events.receiver_count();
    let task = "skin-collection-fixture";
    let (release, blocked) = std::sync::mpsc::channel();
    ensure!(
        services.submit_task(task.into(), "模板中的真实任务", move |context| {
            blocked
                .recv_timeout(Duration::from_secs(120))
                .map_err(|error| aether_core::AppError::internal(error.to_string()))?;
            context.cancel.check()?;
            Ok(OperationResult {
                operation_id: task.into(),
                state: TaskState::Succeeded,
                effects: vec![],
                warnings: vec![],
            })
        })?
    );
    wait(handle, entity, cx, "collection task started", |_| {
        services
            .tasks
            .task(task)
            .is_some_and(|t| t.state == TaskState::Running)
    })
    .await?;
    entity.update(cx, |this, cx| this.start_skin_trial(draft, cx));
    wait(handle, entity, cx, "workspace collections", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 18).await?;
    let b = |id: &str| settings_controls::bounds(handle, id.to_owned());
    ensure!(b("collection-tabs")?.right() <= b("tree-files")?.left());
    ensure!(b("collection-history")?.bottom() <= b("tree-files")?.top());
    ensure!(b("collection-tasks")?.left() >= b("tree-files")?.right());
    ensure!(b("template-task-skin-collection-fixture-title").is_ok());
    let pane = entity.read_with(cx, |this, _| this.tab().pane().id);
    let key = Location::Local(initial.1.join("alpha.txt")).stable_key();
    ensure!(
        b(&format!("template-list-{pane}-{key}-name"))?.right()
            <= b(&format!("template-list-{pane}-{key}-icon"))?.left()
    );
    expect_task_status(handle, "进行中", cx)?;
    capture(handle, "workspace-collections", cx).await?;
    let target = Location::Local(initial.1.join("destination"));
    let tree_key = target.stable_key();
    click(handle, format!("navigation-tree-open:{tree_key}"), cx)?;
    wait(handle, entity, cx, "template tree navigation", |this| {
        this.tab().pane().location == target && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let root = Location::Local(initial.1.clone());
    let history_index = entity
        .read_with(cx, |this, _| {
            this.tab()
                .browser()
                .navigation
                .history
                .iter()
                .rposition(|path| path == &root)
        })
        .context("Missing original history entry")?;
    click(
        handle,
        format!("history-{history_index}-{}", root.stable_key()),
        cx,
    )?;
    wait(handle, entity, cx, "template history click", |this| {
        this.local_directory().as_ref() == Some(&initial.1)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let before_tabs = entity.read_with(cx, |this, _| this.tabs.len());
    click(handle, "tree-NewTab", cx)?;
    polish::frames(handle, cx, 10).await?;
    let added = entity.read_with(cx, |this, _| this.tab().id);
    ensure!(entity.read_with(cx, |this, _| this.tabs.len() == before_tabs + 1));
    click(handle, ("close-tab", added), cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().id == initial.0));
    ensure!(services.task_events.receiver_count() == listeners);
    release.send(())?;
    wait(handle, entity, cx, "task completion broadcast", |this| {
        this.seen_terminal.contains(task)
            && services
                .tasks
                .task(task)
                .is_some_and(|t| t.state == TaskState::Succeeded)
    })
    .await?;
    polish::frames(handle, cx, 8).await?;
    expect_task_status(handle, "已完成", cx)?;
    capture(handle, "workspace-history-and-completed-task", cx).await?;
    completed.push("runtime-collections-tabs-tree-history-tasks-and-virtual-files");
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.skin_ui.file_template.is_none()
            && services.task_events.receiver_count() == listeners
            && this.tab().id == initial.0
            && this.tab().pane().selection.selected == initial.2)
    );
    Ok(())
}
