//! 从真实的智能操作入口测试扫描、选择、撤回预检与文件任务。
use super::{
    polish::{capture, frames},
    *,
};
use std::fs;

async fn submit(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "scan or preflight complete", |this| {
        !this.dialog_busy
    })
    .await?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog_error.is_none()),
        "unexpected scan error: {:?}",
        entity.read_with(cx, |this, _| this.dialog_error.clone())
    );
    frames(handle, cx, 5).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let parent = root.join("摄影作品整理与交付归档/2026/十二月/复核清单");
    let a = parent.join("原片/照片");
    let b = parent.join("交付/照片");
    for path in [&a, &b] {
        fs::create_dir_all(path.join("风景"))?;
        fs::write(path.join("说明.txt"), "same")?;
    }
    fs::write(a.join("风景/湖畔.jpg"), "lake")?;
    fs::write(a.join("风景/湖畔副本.jpg"), "lake")?;
    fs::write(a.join("封面.jpg"), "blue")?;
    fs::write(b.join("封面.jpg"), "pink")?;
    fs::write(b.join("备注.txt"), "mine")?;
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    go(handle, entity, &a, cx).await?;
    key(handle, "cmd-4", cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    go(handle, entity, &b, cx).await?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-folders", cx)?;
    click(handle, "folders-reverse", cx)?;
    click(handle, "folders-reverse", cx)?;
    submit(handle, entity, cx).await?;
    capture(handle, "compare", cx)?;
    click(handle, "folders-all-new", cx)?;
    submit(handle, entity, cx).await?;
    ensure!(!b.join("风景/湖畔.jpg").exists());
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    capture(handle, "sync-review", cx)?;
    let labels = operation_guide::labels(handle, cx)?;
    for path in ["原片/照片", "交付/照片"] {
        ensure!(
            labels.iter().any(|s| s == path),
            "ambiguous sync endpoint {path}"
        );
    }
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    click(handle, "folders-back", cx)?;
    click(handle, ("folders-check", 0usize), cx)?;
    submit(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.folder_destructive()));
    click(handle, "folders-back", cx)?;
    click(handle, "folders-all-new", cx)?;
    submit(handle, entity, cx).await?;
    click(handle, "dialog-confirm", cx)?;
    direct_complete(handle, entity, cx).await?;
    ensure!(
        fs::read(b.join("风景/湖畔.jpg"))? == b"lake"
            && fs::read(b.join("风景/湖畔副本.jpg"))? == b"lake"
            && fs::read(b.join("封面.jpg"))? == b"pink"
            && fs::read(b.join("备注.txt"))? == b"mine"
    );
    completed.push("recursive compare, reverse, replacement warning, edited review, only additions copied into a nested directory");
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-folders", cx)?;
    click(handle, "folders-duplicates", cx)?;
    submit(handle, entity, cx).await?;
    click(handle, ("folders-check", 0usize), cx)?;
    click(handle, ("folders-keep", 0usize), cx)?;
    ensure!(entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)));
    click(handle, ("folders-check", 0usize), cx)?;
    submit(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.folder_destructive()));
    capture(handle, "duplicate-review", cx)?;
    key(handle, "escape", cx)?;
    ensure!(a.join("风景/湖畔.jpg").exists() && a.join("风景/湖畔副本.jpg").exists());
    completed.push(
        "duplicate review shows a keeper, requires confirmation, cancellation keeps both files",
    );
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-folders", cx)?;
    click(handle, "folders-search", cx)?;
    click(handle, "folders-open", cx)?;
    click(handle, "folders-query", cx)?;
    text(handle, "湖畔", cx)?;
    frames(handle, cx, 5).await?;
    click(handle, "folders-save", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let saved = entity.read_with(cx, |this, _| {
        aether_core::settings::smart_folders::saved(&this.settings)
    });
    ensure!(saved.len() == 1 && saved[0].roots == [a.clone(), b.clone()]);
    click(handle, "folders-current", cx)?;
    click(handle, ("folders-load", 0usize), cx)?;
    submit(handle, entity, cx).await?;
    settings_controls::bounds(handle, ("folders-reveal", 3usize))?;
    capture(handle, "smart-folder", cx)?;
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    capture(handle, "smart-folder-compact", cx)?;
    click(handle, ("folders-reveal", 0usize), cx)?;
    wait(handle, entity, cx, "open a result in its own tab", |this| {
        this.dialog.is_none()
            && this.tab().pane().loading == LoadState::Ready
            && this.local_directory().is_some_and(|p| p.ends_with("风景"))
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().pane().selection.focused.is_some()));
    completed.push("saved smart folder restores two roots, finds four nested matches and reveals a file in a fresh tab");
    Ok(())
}
