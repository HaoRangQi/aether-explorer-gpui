//! 用真实 ZIP 结果检查原生文件区，不给只读条目伪造本地文件和权限。
use super::{
    plugin_official::select_files,
    plugin_platform::{open_commands, result},
    polish::{capture, frames},
    *,
};
use crate::views::file_actions::FileAction;
use aether_core::Location;
use std::fs;

const COMMAND: &str = "plugin-command:example.archive-preview:list-archive";

fn snapshot(this: &Explorer, path: &str) -> bool {
    let pane = this.tab().pane();
    !this.plugin_workbench.result_open
        && pane.loading == LoadState::Ready
        && matches!(&pane.location, Location::Snapshot(item) if item.relative_path() == path)
}

fn read_only(this: &Explorer) -> bool {
    use FileAction::*;
    this.local_directory().is_none()
        && this.file_action_enabled(CopyPaths)
        && [
            Cut,
            Copy,
            Paste,
            Rename,
            Trash,
            PermanentDelete,
            NewFolder,
            NewFile,
            OpenWith,
            Compress,
            Extract,
            Hash,
            QuickLook,
            AddToTray,
            MoveTo,
            CopyTo,
            Favorite,
            Tag,
            Terminal,
            DataPreview,
        ]
        .iter()
        .all(|&a| !this.file_action_enabled(a))
        && this.selected().iter().all(|e| {
            e.path.as_os_str().is_empty() && e.local_drop_target().is_none() && e.identity.is_none()
        })
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = PathBuf::from(
        std::env::var_os("AETHER_DIRECTORY_PACKAGE").context("Missing AETHER_DIRECTORY_PACKAGE")?,
    );
    let fixtures = package.parent().context("Missing ZIP fixture directory")?;
    let dir = root.join("交付");
    fs::create_dir(&dir)?;
    let original = dir.join("项目交付.zip");
    let ambiguous = dir.join("核对.zip");
    fs::copy(fixtures.join("project.zip"), &original)?;
    fs::copy(fixtures.join("ambiguous.zip"), &ambiguous)?;
    go(handle, entity, &dir, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1180.), px(780.))))?;
    frames(handle, cx, 5).await?;
    plugin_archive::install(handle, entity, &package, cx).await?;
    select_files(handle, entity, &["项目交付.zip"], cx)?;
    let original_tab = entity.read_with(cx, |this, _| this.tab().id);
    open_commands(handle, entity, cx).await?;
    click(handle, COMMAND, cx)?;
    result(handle, entity, cx).await?;
    click(handle, "plugin-filter", cx)?;
    text(handle, "签署版", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.visible == [3]),
        "filter did not preserve the source row"
    );
    click(handle, "plugin-row:3", cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "source-table", cx)?;
    click(handle, "source-reveal", cx)?;
    wait(handle, entity, cx, "direct file reveal", |this| {
        snapshot(this, "文档/合同")
    })
    .await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().id != original_tab
            && this.tab().pane().entries.len() == 2
            && this.selected().len() == 1
            && this.selected()[0].display_name == "签署版.pdf"
            && read_only(this)),
        "wrong selection or local access"
    );
    completed.push("source-table-to-selected-file");
    let snapshot_tab = entity.read_with(cx, |this, _| this.tab().id);
    let tasks = entity.read_with(cx, |this, _| this.services.tasks.snapshot().len());
    if !entity.read_with(cx, |this, _| this.show_preview) {
        key(handle, "cmd-i", cx)?;
    }
    frames(handle, cx, 8).await?;
    ensure!(plugin_rows::present(handle, "source-details", cx)?);
    capture(handle, "source-details", cx)?;
    key(handle, "cmd-i", cx)?;
    key(handle, "cmd-backspace", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.dialog.is_none()
        && this.services.tasks.snapshot().len() == tasks
        && this.native_preview.is_none()));
    click(handle, "source-table-0", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(entity.read_with(cx, |this, _| this.plugin_workbench.selected_row == Some(3)));
    click(handle, "source-browse", cx)?;
    wait(handle, entity, cx, "root of same snapshot", |this| {
        snapshot(this, "") && this.tab().id == snapshot_tab
    })
    .await?;
    completed.push("source-read-only-actions-and-metadata");
    key(handle, "cmd-2", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::Grid
            && this.tab().pane().entries.len() == 5)
    );
    capture(handle, "source-grid", cx)?;
    row(handle, entity, "文档", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "grid folder", |this| {
        snapshot(this, "文档")
    })
    .await?;
    key(handle, "cmd-3", cx)?;
    frames(handle, cx, 6).await?;
    row(handle, entity, "合同", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "Miller folder", |this| {
        snapshot(this, "文档/合同") && this.tab().panes.len() == 2
    })
    .await?;
    frames(handle, cx, 6).await?;
    capture(handle, "source-columns", cx)?;
    click(handle, ("address-crumb", 0usize), cx)?;
    wait(handle, entity, cx, "snapshot breadcrumb", |this| {
        snapshot(this, "")
    })
    .await?;
    key(handle, "cmd-1", cx)?;
    completed.push("source-grid-columns-breadcrumbs");
    // 归档已换成别的内容。旧快照仍可独立导航，既不能重读，也不能跟到同名本地文件。
    fs::copy(&ambiguous, &original)?;
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "duplicate snapshot", |this| {
        this.tab().is_dual()
            && this
                .tab()
                .panes
                .iter()
                .all(|p| p.loading == LoadState::Ready)
    })
    .await?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    row(handle, entity, "设计稿", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "independent snapshot", |this| {
        snapshot(this, "设计稿")
    })
    .await?;
    frames(handle, cx, 5).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().panes[0].entries.len() == 5
            && this.tab().pane().entries.len() == 2
            && this.services.tasks.snapshot().len() == tasks)
    );
    capture(handle, "source-dual", cx)?;
    click(handle, "source-up-1", cx)?;
    wait(handle, entity, cx, "parent", |this| snapshot(this, "")).await?;
    key(handle, "cmd-w", cx)?;
    wait(handle, entity, cx, "original local tab", |this| {
        this.tab().id == original_tab && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(fs::read_dir(&dir)?.count() == 2);
    completed.push("source-dual-and-stable-after-replacement");
    select_files(handle, entity, &["核对.zip"], cx)?;
    open_commands(handle, entity, cx).await?;
    click(handle, COMMAND, cx)?;
    result(handle, entity, cx).await?;
    frames(handle, cx, 5).await?;
    ensure!(
        plugin_rows::present(handle, "source-fallback", cx)?
            && !plugin_rows::present(handle, "source-browse", cx)?
    );
    ensure!(entity.read_with(cx, |this, _| {
        this.plugin_workbench
            .table
            .as_ref()
            .is_some_and(|t| t.rows[1].cells[0] == "../outside.txt")
    }));
    ensure!(!root.join("outside.txt").exists());
    capture(handle, "source-fallback", cx)?;
    completed.push("source-ambiguous-table-only");
    Ok(())
}
