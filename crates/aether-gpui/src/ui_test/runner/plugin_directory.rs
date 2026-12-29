//! 用真实 ZIP 结果检查原生文件区，不给只读条目伪造本地文件和权限。
use super::{
    plugin_official::select_files,
    plugin_platform::{open_commands, result},
    polish::{capture, frames},
    *,
};
use crate::state::projection::Sort;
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

async fn check_table(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        !plugin_rows::present(handle, "selection-copy", cx)?
            && !plugin_rows::present(handle, COMMAND, cx)?,
        "file actions obscured the result"
    );
    click(handle, "source-commands", cx)?;
    ensure!(
        plugin_rows::present(handle, COMMAND, cx)?
            && !plugin_rows::present(handle, "source-reveal", cx)?,
        "commands and prior result overlapped"
    );
    click(handle, "source-commands", cx)?;
    let width = entity.read_with(cx, |this, _| this.plugin_workbench.widths[0]);
    let start = theme_menus::bounds(handle, "plugin-resize:0")?.center();
    tab_windows::drag_events(handle, start, start + point(px(40.), px(0.)), true, cx)?;
    frames(handle, cx, 3).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.widths[0] > width + 20.
            && this.plugin_workbench.sort.is_none()),
        "resize sorted the table or failed to change the width"
    );
    pointer(
        handle,
        theme_menus::bounds(handle, "plugin-resize:0")?.center(),
        Modifiers::default(),
        2,
        cx,
    )?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.widths[0] == width),
        "double click did not reset table width"
    );
    click(handle, "plugin-heading:2", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.visible
            == [8, 5, 6, 1, 2, 0, 7, 4, 3]),
        "uncompressed bytes not sorted numerically"
    );
    click(handle, "plugin-heading:2", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.plugin_workbench.visible
        == [3, 4, 7, 0, 2, 1, 6, 5, 8]));
    frames(handle, cx, 4).await?;
    capture(handle, "source-sorted", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    frames(handle, cx, 5).await?;
    Ok(())
}

async fn check_hidden(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        entity.read_with(cx, |this, _| {
            let state = &this.plugin_workbench;
            state.selected_row == Some(3)
                && state.sort == Some((2, true))
                && state.filter == "签署版"
                && state.visible == [3]
        }),
        "round-trip lost filter, order, or selection"
    );
    click(handle, "plugin-clear-filter", cx)?;
    text(handle, ".备注", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.plugin_workbench.visible == [6]));
    key(handle, "enter", cx)?;
    wait(
        handle,
        entity,
        cx,
        "filtered Enter reveals the hidden row",
        |this| {
            snapshot(this, "文档/合同")
                && this.tab().pane().entries.len() == 3
                && this
                    .selected()
                    .first()
                    .is_some_and(|e| e.display_name == ".备注.txt")
        },
    )
    .await?;
    ensure!(
        entity.read_with(cx, |this, _| !this.settings.bool("showHiddenFiles")
            && read_only(this))
    );
    select_files(handle, entity, &["附录.txt"], cx)?;
    click(handle, "source-table-0", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(
        entity.read_with(cx, |this, _| {
            let state = &this.plugin_workbench;
            state.selected_row == Some(2)
                && state.filter.is_empty()
                && state.visible.get(4) == Some(&2)
        }),
        "selected item hidden by stale filter or wrong sorted position"
    );
    pointer(
        handle,
        theme_menus::bounds(handle, "plugin-row:2")?.center(),
        Modifiers::default(),
        2,
        cx,
    )?;
    wait(
        handle,
        entity,
        cx,
        "double click restores normal visibility",
        |this| {
            snapshot(this, "文档/合同")
                && this.tab().pane().entries.len() == 2
                && this
                    .selected()
                    .first()
                    .is_some_and(|e| e.display_name == "附录.txt")
        },
    )
    .await?;
    click(handle, "source-table-0", cx)?;
    Ok(())
}

async fn check_large(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    dir: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    const LAST: &str = "记录-10000.txt";
    // 从上一份结果用 ⌘L 切换到本地目录，不能沿用旧表或旧选区。
    go(handle, entity, dir, cx).await?;
    select_files(handle, entity, &["万条记录.zip"], cx)?;
    open_commands(handle, entity, cx).await?;
    click(handle, COMMAND, cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.visible.len() == 10_000)
            && plugin_rows::present(handle, "source-browse", cx)?,
        "10k ZIP truncated or returned without a directory"
    );
    click(handle, "plugin-row:0", cx)?;
    key(handle, "end", cx)?;
    frames(handle, cx, 3).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.selected_row
            == Some(9999))
            && plugin_rows::present(handle, "plugin-row:9999", cx)?,
        "End did not render the final ZIP row"
    );
    key(handle, "cmd-f", cx)?;
    text(handle, LAST, cx)?;
    ensure!(entity.read_with(cx, |this, _| this.plugin_workbench.visible == [9999]));
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "10k folder", |this| {
        snapshot(this, "报告") && this.tab().pane().projected.indices.len() == 10_000
    })
    .await?;
    frames(handle, cx, 5).await?;
    ensure!(entity.read_with(cx, |this, _| this.selected().len() == 1 && read_only(this)));
    // 必须滚到真实可见、已勾选的尾行，仅检查内存里的选择集不够。
    let check = list_columns::check_id(handle, entity, 0, Some(LAST), cx)?;
    list_columns::checkbox_state(handle, &check, "True", cx)?;
    capture(handle, "source-large", cx)?;
    click(handle, "source-table-0", cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        let state = &this.plugin_workbench;
        state.visible == [9999] && state.selected_row == Some(9999) && state.filter == LAST
    }));
    click(handle, "plugin-clear-filter", cx)?;
    frames(handle, cx, 3).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.visible.len() == 10_000
            && this.plugin_workbench.selected_row == Some(9999))
            && plugin_rows::present(handle, "plugin-row:9999", cx)?,
        "clearing the filter lost the original ZIP row"
    );
    Ok(())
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
    let generation = entity.read_with(cx, |this, _| this.tab().pane().generation);
    open_commands(handle, entity, cx).await?;
    click(handle, COMMAND, cx)?;
    result(handle, entity, cx).await?;
    check_table(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().pane().generation == generation),
        "read-only task caused a directory refresh"
    );
    completed.push("source-byte-order-resize-no-reload");
    key(handle, "cmd-f", cx)?;
    text(handle, "签署版", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.plugin_workbench.visible == [3]),
        "filter did not preserve the source row"
    );
    click(handle, "plugin-row:3", cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "source-table", cx)?;
    let cell = theme_menus::bounds(handle, "plugin-cell:3:0")?;
    ensure!(
        cell.bottom() < px(345.)
            && (theme_menus::bounds(handle, "plugin-filter")?.center().y
                - theme_menus::bounds(handle, "plugin-copy-all")?.center().y)
                .abs()
                < px(12.)
            && theme_menus::bounds(handle, "source-browse")?.right() < px(900.),
        "result controls clipped at 900x600"
    );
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
    handle.update(cx, |_, window, _| window.resize(size(px(1180.), px(780.))))?;
    let snapshot_tab = entity.read_with(cx, |this, _| this.tab().id);
    let tasks = entity.read_with(cx, |this, _| this.services.tasks.snapshot().len());
    if !entity.read_with(cx, |this, _| this.show_preview) {
        key(handle, "cmd-i", cx)?;
    }
    frames(handle, cx, 8).await?;
    ensure!(plugin_rows::present(handle, "source-details", cx)?);
    ensure!(
        !plugin_rows::present(handle, "list-heading-0-modified", cx)?
            && !plugin_rows::present(handle, "list-resize-0-name", cx)?,
        "snapshot used local columns or left a resize gesture active"
    );
    click(handle, "list-heading-0-packed", cx)?;
    wait(handle, entity, cx, "packed sort", |this| {
        let pane = this.tab().pane();
        this.tab().browser().sort == Sort::Packed
            && pane.entries[pane.projected.indices[0]].display_name == "附录.txt"
    })
    .await?;
    ensure!(
        entity.read_with(cx, |this, _| this.selected()[0].display_name
            == "签署版.pdf")
    );
    frames(handle, cx, 3).await?;
    capture(handle, "source-details", cx)?;
    click(handle, "list-heading-0-name", cx)?;
    key(handle, "cmd-i", cx)?;
    key(handle, "cmd-backspace", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.dialog.is_none()
        && this.services.tasks.snapshot().len() == tasks
        && this.native_preview.is_none()));
    click(handle, "source-table-0", cx)?;
    frames(handle, cx, 4).await?;
    check_hidden(handle, entity, cx).await?;
    completed.push("source-hidden-enter-filter-and-double-click");
    click(handle, "source-browse", cx)?;
    wait(handle, entity, cx, "root of same snapshot", |this| {
        snapshot(this, "") && this.tab().id == snapshot_tab
    })
    .await?;
    completed.push("source-read-only-actions-and-metadata");
    row(handle, entity, "示例", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "empty folder", |this| {
        snapshot(this, "示例") && this.tab().pane().entries.is_empty()
    })
    .await?;
    key(handle, "cmd-up", cx)?;
    wait(handle, entity, cx, "exit empty folder", |this| {
        snapshot(this, "")
    })
    .await?;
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
    for pane in 0..2 {
        let heading = theme_menus::bounds(handle, format!("list-heading-{pane}-packed"))?;
        let bounds = theme_menus::bounds(handle, format!("source-bar-{pane}"))?;
        ensure!(
            heading.right() <= bounds.right(),
            "packed column not visible on side {pane}"
        );
    }
    click(handle, "list-heading-1-packed", cx)?;
    wait(
        handle,
        entity,
        cx,
        "packed sort on the right only",
        |this| {
            this.tab().browser_for(0).sort == Sort::Name
                && this.tab().browser_for(1).sort == Sort::Packed
        },
    )
    .await?;
    frames(handle, cx, 5).await?;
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
    key(handle, "cmd-shift-t", cx)?;
    wait(handle, entity, cx, "restored snapshot", |this| {
        snapshot(this, "")
            && this.tab().is_dual()
            && this.tab().pane().entries.len() == 5
            && this.tab().browser().sort == Sort::Packed
    })
    .await?;
    ensure!(plugin_rows::present(handle, "source-table-1", cx)?);
    key(handle, "cmd-w", cx)?;
    wait(handle, entity, cx, "restored local session", |this| {
        this.tab().id == original_tab && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        plugin_rows::present(handle, "list-heading-0-modified", cx)?
            && !plugin_rows::present(handle, "list-heading-0-packed", cx)?
    );
    completed.push("source-empty-dual-sort-and-reopen");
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
    let large = root.join("归档");
    fs::create_dir(&large)?;
    fs::copy(fixtures.join("large.zip"), large.join("万条记录.zip"))?;
    check_large(handle, entity, &large, cx).await?;
    completed.push("source-10000-zip-last-row-round-trip");
    Ok(())
}
