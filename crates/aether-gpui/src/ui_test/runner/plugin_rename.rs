//! 仓库外构建的组件，按真实工作台入口进入原生审阅。只访问独立测试目录。
use super::{
    plugin_official::select_files,
    polish::{capture, frames},
    *,
};
use aether_core::TaskState;
use std::fs;

const ID: &str = "example.batch-rename";

pub(super) async fn suggest(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<String> {
    click(handle, format!("plugin-command:{ID}:prefix"), cx)?;
    let task = entity
        .read_with(cx, |this, _| this.plugin_workbench.task.clone())
        .context("Missing rename task")?;
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        if let Some(t) = entity.read_with(cx, |this, _| this.services.tasks.task(&task))
            && t.state.is_terminal()
        {
            ensure!(
                t.state == TaskState::Succeeded && t.rename_review.is_some() && t.result.is_none(),
                "No rename review: {:?}",
                t.plugin_result
            );
            break;
        }
        ensure!(Instant::now() < deadline, "Rename guest did not finish");
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        draw(handle, cx)?;
    }
    frames(handle, cx, 5).await?;

    Ok(task)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = PathBuf::from(
        std::env::var_os("AETHER_RENAME_PACKAGE").context("Missing AETHER_RENAME_PACKAGE")?,
    );
    let input = root.join("batch");
    fs::create_dir(&input)?;
    let names = ["alpha.txt", "beta.csv", "sorted-existing.txt"];
    for name in names {
        fs::write(input.join(name), name)?;
    }
    go(handle, entity, &input, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1050.), px(720.))))?;
    frames(handle, cx, 5).await?;
    plugin_archive::install(handle, entity, &package, cx).await?;
    select_files(handle, entity, &names, cx)?;
    plugin_platform::open_commands(handle, entity, cx).await?;
    let expired = suggest(handle, entity, cx).await?;
    click(handle, "plugin-review-names", cx)?;
    frames(handle, cx, 5).await?;
    let service = entity.read_with(cx, |this, _| this.services.plugins.clone());
    service.change(|r| r.grant(ID, vec![]))?;
    click(handle, "dialog-confirm", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(entity.read_with(cx, |this, cx| {
        this.dialog == Some(Dialog::RenameReview)
            && this.dialog_error.is_some()
            && this.organize_submit_disabled(cx)
            && this
                .services
                .tasks
                .task(&format!("rename:{expired}"))
                .is_none()
    }));
    ensure!(names.iter().all(|n| input.join(n).is_file()));
    capture(handle, "rename-revoked", cx)?;
    click(handle, "dialog-cancel", cx)?;
    let registry = service.change(|r| {
        r.grant(ID, vec![aether_plugin_protocol::Capability::RenamePropose])?;
        r.set_enabled(ID, true)
    })?;
    entity.update(cx, |this, cx| this.reload_code_plugins(cx));
    wait(handle, entity, cx, "new grant", |this| {
        this.plugin_workbench.registry.revision == registry.revision
    })
    .await?;
    completed.push("rename-revoked-during-review-no-host-task");
    let task = suggest(handle, entity, cx).await?;
    capture(handle, "rename-workbench", cx)?;
    click(handle, "plugin-review-names", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog == Some(Dialog::RenameReview)
            && this
                .ai_plan
                .as_ref()
                .is_some_and(|plan| plan.rows().len() == 2
                    && plan.plugin().is_some_and(|p| p.plugin_id == ID)))
    );
    ensure!(!plugin_rows::present(handle, "ai-scope-files", cx)?);
    capture(handle, "rename-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(
        names.iter().all(|n| input.join(n).is_file()) && !input.join("sorted-alpha.txt").exists()
    );
    completed.push("rename-guest-native-review-cancel-no-write");
    click(handle, "plugin-review-names", cx)?;
    frames(handle, cx, 5).await?;
    let alpha = entity
        .read_with(cx, |this, _| {
            this.ai_plan.as_ref().and_then(|p| {
                p.preview()
                    .iter()
                    .position(|s| s.contains("sorted-alpha.txt"))
            })
        })
        .context("Missing alpha suggestion")?;
    click(handle, ("organize-check", 1usize - alpha), cx)?;
    click(handle, ("organize-edit", alpha), cx)?;
    frames(handle, cx, 4).await?;
    click(handle, "organize-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "封面.txt", cx)?;
    click(handle, "apply-edit", cx)?;
    wait(handle, entity, cx, "edited rename plan", |this| {
        !this.dialog_busy
            && this.ai_plan.as_ref().is_some_and(|p| {
                p.included_operations().count() == 1 && p.preview()[alpha].contains("封面.txt")
            })
    })
    .await?;
    frames(handle, cx, 5).await?;
    capture(handle, "rename-edited", cx)?;
    ensure!(!input.join("封面.txt").exists());
    click(handle, "dialog-confirm", cx)?;
    let file_task = format!("rename:{task}");
    wait(handle, entity, cx, "confirmed rename", |this| {
        this.dialog.is_none()
            && this
                .services
                .tasks
                .task(&file_task)
                .is_some_and(|t| t.state == TaskState::Succeeded && t.plugin_id.is_none())
    })
    .await?;
    ensure!(
        fs::read_to_string(input.join("封面.txt"))? == "alpha.txt"
            && !input.join(names[0]).exists()
            && input.join(names[1]).is_file()
            && input.join(names[2]).is_file()
    );
    completed.push("rename-edited-subset-confirmed-host-task");
    service.change(|r| r.grant(ID, vec![]))?;
    entity.update(cx, |this, cx| {
        this.page = Page::History;
        this.refresh_history(cx);
    });
    wait(handle, entity, cx, "rename history", |this| {
        !this.history_loading
            && this.history_records.first().is_some_and(|r| {
                r.can_undo
                    && r.source == "manual"
                    && r.plugin_provenance
                        .as_ref()
                        .is_some_and(|p| p.plugin_id == ID && p.contribution_id == "prefix")
            })
    })
    .await?;
    frames(handle, cx, 6).await?;
    theme_menus::bounds(handle, ("history-provider", 0usize))?;
    capture(handle, "rename-history", cx)?;
    click(handle, ("undo", 0usize), cx)?;
    wait(handle, entity, cx, "undo without plugin", |this| {
        input.join(names[0]).is_file()
            && this
                .history_records
                .first()
                .is_some_and(|record| record.status == "undone")
    })
    .await?;
    ensure!(
        fs::read_to_string(input.join(names[0]))? == "alpha.txt"
            && !input.join("封面.txt").exists()
    );
    completed.push("rename-provenance-and-undo-after-revoke");
    Ok(())
}
