//! 同一个目录、同一组文件，核对三种布局的分组、实际选区与停用回退。
use super::{
    plugin_official::select_files,
    polish::{capture, frames},
    *,
};
use crate::state::{Pane, projection::Row};
use std::fs;

const ID: &str = "example.batch-rename";

fn titles(pane: &Pane) -> Vec<&str> {
    pane.projected
        .rows
        .iter()
        .filter_map(|row| match row {
            Row::Header(label) => Some(label.as_str()),
            Row::Entry(_) => None,
        })
        .collect()
}

fn names(pane: &Pane) -> Vec<&str> {
    pane.projected
        .indices
        .iter()
        .map(|&i| pane.entries[i].display_name.as_str())
        .collect()
}

fn check_group_range(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 名称排序时 beta 位于两者之间，分组后两者只隔一个标题。
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    select_files(handle, entity, &["sorted-合同.txt"], cx)?;
    shift_selection::check(handle, entity, 0, "alpha.txt", shift, cx)?;
    shift_selection::expect(handle, entity, 0, &["sorted-合同.txt", "alpha.txt"], cx)?;
    shift_selection::check(handle, entity, 0, "sorted-合同.txt", shift, cx)?;
    shift_selection::expect(handle, entity, 0, &["sorted-合同.txt"], cx)?;
    select_files(handle, entity, &["alpha.txt"], cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = PathBuf::from(
        std::env::var_os("AETHER_VIEW_PACKAGE").context("Missing AETHER_VIEW_PACKAGE")?,
    );
    let dir = root.join("交付清单");
    fs::create_dir(&dir)?;
    for name in ["alpha.txt", "beta.csv", "sorted-合同.txt"] {
        fs::write(dir.join(name), name)?;
    }
    go(handle, entity, &dir, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1120.), px(760.))))?;
    frames(handle, cx, 6).await?;
    plugin_archive::install(handle, entity, &package, cx).await?;
    select_files(handle, entity, &["alpha.txt"], cx)?;
    let original = entity.read_with(cx, |this, _| this.selected()[0].clone());
    let unchanged = |this: &Explorer| {
        let selected = this.selected();
        selected.len() == 1
            && selected[0].key == original.key
            && selected[0].identity == original.identity
    };
    click(handle, "sort", cx)?;
    frames(handle, cx, 6).await?;
    capture(handle, "view-menu", cx)?;
    click(handle, format!("file-view:{ID}"), cx)?;
    wait(handle, entity, cx, "declarative grouping", |this| {
        !this.sort_menu && titles(this.tab().pane()) == ["已整理", "待整理"]
    })
    .await?;
    for (shortcut, mode, capture_id) in [
        ("cmd-1", ViewMode::List, "view-list"),
        ("cmd-2", ViewMode::Grid, "view-grid"),
        ("cmd-3", ViewMode::Columns, "view-columns"),
    ] {
        key(handle, shortcut, cx)?;
        frames(handle, cx, 6).await?;
        ensure!(
            entity.read_with(cx, |this, _| {
                let pane = this.tab().pane();
                this.tab().mode() == mode
                    && unchanged(this)
                    && titles(pane) == ["已整理", "待整理"]
                    && pane.projected.keys.len() == 3
                    && pane
                        .visible_item(0)
                        .is_some_and(|(_, e)| e.display_name == "sorted-合同.txt")
                    && (mode != ViewMode::Grid || pane.uses_grouped_grid())
                    && pane.projected.keys.iter().all(|k| {
                        this.pointer
                            .rows
                            .borrow()
                            .contains_key(&(pane.id, k.clone()))
                    })
            }),
            "selection, order or rendering changed in {mode:?}"
        );
        check_group_range(handle, entity, cx)?;
        capture(handle, capture_id, cx)?;
    }
    completed.push("view-order-selection-list-grid-columns");
    key(handle, "cmd-1", cx)?;
    frames(handle, cx, 5).await?;
    // 文件内容就是原名，按大小升序为 beta（8）、alpha（9）、合同（17）。
    click(handle, "list-heading-0-size", cx)?;
    wait(handle, entity, cx, "size sort within each group", |this| {
        let pane = this.tab().pane();
        titles(pane) == ["已整理", "待整理"]
            && names(pane) == ["sorted-合同.txt", "beta.csv", "alpha.txt"]
            && unchanged(this)
    })
    .await?;
    completed.push("view-cross-group-range-and-size-sort");
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "second browser", |this| {
        this.tab().panes.len() == 2
            && this.tab().panes[1].projected.keys.len() == 3
            && this.tab().panes[1].loading == LoadState::Ready
    })
    .await?;
    frames(handle, cx, 6).await?;
    ensure!(
        entity.read_with(cx, |this, _| {
            let tab = this.tab();
            titles(&tab.panes[0]) == ["已整理", "待整理"]
                && names(&tab.panes[0]) == ["sorted-合同.txt", "beta.csv", "alpha.txt"]
                && titles(&tab.panes[1]).is_empty()
                && names(&tab.panes[1]) == ["alpha.txt", "beta.csv", "sorted-合同.txt"]
                && unchanged(this)
                && this.services.tasks.snapshot().is_empty()
        }),
        "view leaked to other browser or created a task"
    );
    capture(handle, "view-dual", cx)?;
    completed.push("view-same-directory-independent-browsers-no-task");
    let service = entity.read_with(cx, |this, _| this.services.plugins.clone());
    let disabled = service.change(|registry| registry.set_enabled(ID, false))?;
    entity.update(cx, |this, cx| this.reload_code_plugins(cx));
    wait(handle, entity, cx, "disabled view fallback", |this| {
        this.plugin_workbench.registry.revision == disabled.revision
            && this.plugin_workbench.file_views.is_empty()
            && this.tab().view_for(0).is_none()
            && titles(&this.tab().panes[0]).is_empty()
            && names(&this.tab().panes[0]) == ["beta.csv", "alpha.txt", "sorted-合同.txt"]
            && names(&this.tab().panes[1]) == ["alpha.txt", "beta.csv", "sorted-合同.txt"]
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| unchanged(this)
        && this.services.tasks.snapshot().is_empty()));
    ensure!(
        fs::read_to_string(dir.join("alpha.txt"))? == "alpha.txt"
            && fs::read_dir(&dir)?.count() == 3
    );
    capture(handle, "view-disabled", cx)?;
    completed.push("view-disabled-restores-order-keeps-selection");
    // 重新启用只恢复菜单项，不替用户选回视图。用真实改名验证操作仍绑定选中的源。
    click(handle, "dual-layout", cx)?;
    let enabled = service.change(|registry| registry.set_enabled(ID, true))?;
    entity.update(cx, |this, cx| this.reload_code_plugins(cx));
    wait(handle, entity, cx, "view re-enabled", |this| {
        this.plugin_workbench.registry.revision == enabled.revision
            && this.plugin_workbench.file_views.len() == 1
            && this.tab().view_for(0).is_none()
            && unchanged(this)
    })
    .await?;
    click(handle, "sort", cx)?;
    frames(handle, cx, 5).await?;
    click(handle, format!("file-view:{ID}"), cx)?;
    wait(handle, entity, cx, "reselected view", |this| {
        titles(this.tab().pane()).len() == 2 && unchanged(this)
    })
    .await?;
    plugin_platform::open_commands(handle, entity, cx).await?;
    let task = plugin_rename::suggest(handle, entity, cx).await?;
    click(handle, "plugin-review-names", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().is_some_and(|p| p
            .rows()
            .len()
            == 1
            && p.preview()[0].contains("sorted-alpha.txt")))
    );
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "regroup committed rename", |this| {
        let pane = this.tab().pane();
        names(pane) == ["sorted-alpha.txt", "sorted-合同.txt", "beta.csv"]
            && matches!(pane.projected.rows.get(3), Some(Row::Header(s)) if s == "待整理")
            && this
                .services
                .tasks
                .task(&format!("rename:{task}"))
                .is_some_and(|t| t.state == aether_core::TaskState::Succeeded)
    })
    .await?;
    ensure!(
        !dir.join("alpha.txt").exists()
            && fs::read_to_string(dir.join("sorted-alpha.txt"))? == "alpha.txt"
            && fs::read_to_string(dir.join("beta.csv"))? == "beta.csv"
            && fs::read_to_string(dir.join("sorted-合同.txt"))? == "sorted-合同.txt"
    );
    frames(handle, cx, 6).await?;
    capture(handle, "view-regrouped", cx)?;
    click(handle, "sort", cx)?;
    frames(handle, cx, 5).await?;
    click(handle, format!("file-view:{ID}"), cx)?;
    wait(handle, entity, cx, "manual ungroup", |this| {
        this.tab().view_for(0).is_none()
            && titles(this.tab().pane()).is_empty()
            && names(this.tab().pane()) == ["beta.csv", "sorted-alpha.txt", "sorted-合同.txt"]
    })
    .await?;
    completed.push("view-confirmed-rename-regroups-selected-source-only");
    Ok(())
}
