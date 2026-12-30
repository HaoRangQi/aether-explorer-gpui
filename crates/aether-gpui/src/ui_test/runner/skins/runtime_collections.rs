//! 真实标签、路径历史、目录树和任务快照共用外部集合模板。
use super::*;
use aether_core::skin_plugins::SkinPackage;
use aether_core::{CancelToken, Location, OperationResult, TaskState};

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bytes = std::fs::read(external.join("workspace.json"))?;
    let package = SkinPackage::parse(&bytes)?;
    let draft = external.join("workspace-draft.json");
    std::fs::write(&draft, &bytes)?;
    let initial = entity.read_with(cx, |this, _| {
        (
            this.tab().id,
            this.local_directory().unwrap(),
            this.tab().pane().selection.selected.clone(),
        )
    });
    let tasks = entity.read_with(cx, |this, _| this.services.tasks.clone());
    let task = "skin-collection-fixture";
    ensure!(tasks.register(task, "模板中的真实任务", CancelToken::new()));
    tasks.start(task)?;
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
    tasks.finish(
        task,
        OperationResult {
            operation_id: task.into(),
            state: TaskState::Succeeded,
            effects: vec![],
            warnings: vec![],
        },
    );
    cx.background_executor()
        .timer(std::time::Duration::from_millis(350))
        .await;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        settings_controls::visible_value(handle, "task-field-skin-collection-fixture-Status", cx)?
            == "已完成"
    );
    capture(handle, "workspace-history-and-completed-task", cx).await?;
    completed.push("runtime-collections-tabs-tree-history-tasks-and-virtual-files");
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.skin_ui.file_template.is_none()
            && this.skin_ui.task_watch.is_none()
            && this.tab().id == initial.0
            && this.tab().pane().selection.selected == initial.2)
    );
    Ok(())
}
