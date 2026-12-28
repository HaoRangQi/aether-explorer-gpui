//! 两次进程使用同一份独立配置。只在隐藏的内屏窗口派发 Material 事件。
use super::{
    plugin_official::{install_packages, open_material_menu, select_files},
    plugin_platform::{back_to_files, idle, press, result},
    *,
};
use aether_core::workbench::WorkbenchProfiles;

const PACKAGES: &[&str] = &[
    "example.checksum",
    "example.data-preview",
    "example.selection-report",
];
const CHECK: &str = "example.checksum:calculate";
const DATA: &str = "example.data-preview:preview-data";
const REPORT: &str = "example.selection-report:selection-report";
const PROVIDER: &str = "example.data-preview:data-table";
const ANALYSIS: &str = "数据分析";
const AUDIT: &str = "文件核验";
const FILE: &str = "月度汇总.csv";

fn profiles(entity: &Entity<Explorer>, cx: &AsyncApp) -> WorkbenchProfiles {
    entity.read_with(cx, |this, _| this.plugin_workbench.profiles.clone())
}

fn settings(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)
}

async fn save_as(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = profiles(entity, cx);
    press(handle, "workbench-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, name, cx)?;
    press(handle, "workbench-save", cx)?;
    idle(handle, entity, cx).await?;
    let after = profiles(entity, cx);
    ensure!(
        after.active == before.active && after.profiles.len() == before.profiles.len() + 1,
        "Save as unexpectedly switched or overwrote the active workbench"
    );
    let copy = after
        .profiles
        .iter()
        .find(|p| p.name == name)
        .context("Missing new workbench")?;
    if let Some(original) = before.active_profile() {
        ensure!(
            copy.command_order == original.command_order
                && copy.preferences == original.preferences,
            "Save as lost the active order or profile preferences"
        );
    }
    Ok(())
}

async fn apply(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let saved = profiles(entity, cx);
    let target = saved
        .profiles
        .iter()
        .find(|p| p.name == name)
        .context("Missing saved workbench")?;
    press(handle, format!("workbench-apply:{}", target.id), cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        profiles(entity, cx).active_profile() == Some(target),
        "Did not apply {name}"
    );
    if plugin_rows::present(handle, "dismiss-notice", cx)? {
        click(handle, "dismiss-notice", cx)?;
    }
    Ok(())
}

async fn select_csv(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    select_files(handle, entity, &[FILE], cx)?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    Ok(())
}

async fn open_csv_table(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "plugin-preview-open", cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let state = &this.plugin_workbench;
            state.result_open
                && state.table.as_ref().is_some_and(|table| {
                    table.complete
                        && table.rows.len() == 1
                        && table.rows[0].cells == ["差旅", "1,280"]
                })
        })?,
        "Preview did not parse the selected CSV"
    );
    back_to_files(handle, entity, cx).await
}

async fn configure(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        profiles(entity, cx).profiles.is_empty(),
        "Expected a fresh profile"
    );
    settings(handle, cx)?;
    install_packages(handle, entity, PACKAGES, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    select_csv(handle, entity, cx).await?;
    let prefer = format!("plugin-prefer:{PROVIDER}");
    // 先设置全局提供方，才能区分“跟随全局”和“固定内置”的实际执行效果。
    click(handle, prefer.clone(), cx)?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "global CSV provider", |this| {
        this.plugin_workbench.registry.preferred_preview("csv") == Some(PROVIDER)
    })
    .await?;
    settings(handle, cx)?;
    save_as(handle, entity, ANALYSIS, cx).await?;
    apply(handle, entity, ANALYSIS, cx).await?;
    for action in [
        format!("workbench-up:{DATA}"),
        format!("workbench-menu:{CHECK}"),
    ] {
        press(handle, action, cx)?;
        idle(handle, entity, cx).await?;
    }
    click(handle, "settings-back-to-files", cx)?;
    select_csv(handle, entity, cx).await?;
    click(handle, prefer, cx)?;
    idle(handle, entity, cx).await?;

    settings(handle, cx)?;
    save_as(handle, entity, AUDIT, cx).await?;
    apply(handle, entity, AUDIT, cx).await?;
    for action in [
        format!("workbench-down:{DATA}"),
        format!("workbench-menu:{CHECK}"),
        format!("workbench-menu:{DATA}"),
    ] {
        press(handle, action, cx)?;
        idle(handle, entity, cx).await?;
    }
    click(handle, "settings-back-to-files", cx)?;
    select_csv(handle, entity, cx).await?;
    click(handle, "plugin-preview-inherit", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        profiles(entity, cx)
            .active_profile()
            .is_some_and(|p| !p.preferences.previews.contains_key("csv")),
        "Inherit did not clear the profile override"
    );
    open_csv_table(handle, entity, cx).await?;
    click(handle, "plugin-preview-builtin", cx)?;
    idle(handle, entity, cx).await
}

async fn verify_desk(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (first, hidden, preview, capture) = if name == ANALYSIS {
        (DATA, CHECK, Some(PROVIDER.to_owned()), "analysis-menu")
    } else {
        (CHECK, DATA, None, "audit-menu")
    };
    let saved = profiles(entity, cx);
    let profile = saved.active_profile().context("No active profile")?;
    ensure!(
        saved.profiles.len() == 2
            && profile.name == name
            && profile.command_order == [first, hidden, REPORT]
            && profile.preferences.hidden_commands.len() == 1
            && profile.preferences.hidden_commands.contains(hidden)
            && profile.preferences.previews.get("csv") == Some(&preview),
        "Wrong order, menu or preview for {name}: {profile:?}"
    );
    select_csv(handle, entity, cx).await?;
    // 右键隐藏的命令仍可在工作台找到，且排序按方案生效。
    plugin_platform::open_commands(handle, entity, cx).await?;
    let mut positions = Vec::new();
    for id in [first, hidden, REPORT] {
        let button = format!("plugin-command:{id}");
        ensure!(
            plugin_rows::present(handle, &button, cx)?,
            "Missing command: {id}"
        );
        let bounds = theme_menus::bounds(handle, button)?;
        positions.push((bounds.top(), bounds.left()));
    }
    ensure!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "Rendered order mismatch for {name}"
    );
    back_to_files(handle, entity, cx).await?;

    let before = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.owned_tasks.len()
    })?;
    open_material_menu(handle, entity, cx).await?;
    let command = format!("file-plugin-command:{first}");
    let report = format!("file-plugin-command:{REPORT}");
    ensure!(
        plugin_rows::present(handle, &command, cx)?
            && plugin_rows::present(handle, &report, cx)?
            && !plugin_rows::present(handle, &format!("file-plugin-command:{hidden}"), cx)?
            && theme_menus::bounds(handle, command)?.top()
                < theme_menus::bounds(handle, report.clone())?.top(),
        "Wrong file menu for {name}"
    );
    polish::capture(handle, capture, cx)?;
    click(handle, report, cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let state = &this.plugin_workbench;
            state.result_open
                && state.owned_tasks.len() == before + 1
                && state.table.as_ref().is_some_and(|table| {
                    table.complete
                        && table.rows.len() == 2
                        && table.rows[0].cells.first().is_some_and(|file| file == FILE)
                })
        })?,
        "Menu did not run the selection report for {FILE}"
    );
    back_to_files(handle, entity, cx).await?;

    if preview.is_some() {
        open_csv_table(handle, entity, cx).await?;
    } else {
        click(handle, "plugin-preview-open", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.show_preview
                && !this.plugin_workbench.result_open
                && this.plugin_workbench.owned_tasks.len() == before + 1)?,
            "Built-in preview launched the global provider"
        );
    }
    Ok(())
}

fn menu_disabled(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<bool> {
    ensure!(
        plugin_rows::present(handle, id, cx)?,
        "Missing menu item: {id}"
    );
    let rows = theme_menus::menu_rows(handle, "file-actions", cx)?;
    let mark = theme_menus::bounds(handle, id.to_owned())?.center();
    let row = rows
        .iter()
        .find(|row| row.bounds().contains(&mark))
        .with_context(|| format!("No rendered menu row for {id}"))?;
    Ok(row.disabled() == Some(true))
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    reload: bool,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        crate::ui_test::is_running_smoke()
            && std::env::var("AETHER_UI_DISPLAY").as_deref() == Ok("builtin")
            && std::env::var("AETHER_UI_WINDOW_MODE").as_deref() == Ok("direct-dispatch"),
        "Composition requires a hidden built-in window"
    );
    wait(
        handle,
        entity,
        cx,
        "composition catalog and registry",
        |this| {
            let state = &this.plugin_workbench;
            !state.available.is_empty()
                && (!reload
                    || (state.profiles.profiles.len() == 2
                        && state.registry.installed.len() == PACKAGES.len()))
        },
    )
    .await?;
    std::fs::write(root.join(FILE), "类别,金额\n差旅,\"1,280\"\n")?;
    go(handle, entity, root, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    let (first, second) = if reload {
        (ANALYSIS, AUDIT)
    } else {
        configure(handle, entity, cx).await?;
        (AUDIT, ANALYSIS)
    };
    let registry = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.registry.clone()
    })?;
    ensure!(
        registry.preferred_preview("csv") == Some(PROVIDER)
            && registry.installed.len() == PACKAGES.len()
            && PACKAGES
                .iter()
                .all(|id| registry.installed.iter().any(|p| p.manifest.id == *id
                    && p.enabled
                    && p.granted == p.manifest.capabilities)),
        "Unexpected shared packages, grants or global CSV preference"
    );
    verify_desk(handle, entity, first, cx).await?;
    let (services, paths) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.clone())
    })?;
    // 第二扇窗也走内屏创建与实际 display 校验，禁止激活或回退主屏。
    let (peer, other) = cx.update(|cx| {
        crate::app::create_window(
            services.clone(),
            paths,
            aether_core::Location::Local(root.into()),
            None,
            false,
            cx,
        )
    })?;
    let mut stale = profiles(entity, cx);
    wait(peer, &other, cx, "second window profile", |this| {
        this.plugin_workbench.profiles == stale
            && this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|file| file.display_name == FILE)
    })
    .await?;
    select_files(peer, &other, &[FILE], cx)?;
    open_material_menu(peer, &other, cx).await?;
    let old = format!(
        "file-plugin-command:{}",
        if first == AUDIT { CHECK } else { DATA }
    );
    ensure!(!menu_disabled(peer, &old, cx)?, "Initial menu was disabled");
    settings(handle, cx)?;
    apply(handle, entity, second, cx).await?;
    let current = profiles(entity, cx);
    wait(peer, &other, cx, "second window receives switch", |this| {
        this.plugin_workbench.profiles == current
    })
    .await?;
    stale.profiles[0].command_order.reverse();
    let conflict = services
        .store
        .save_workbench_profiles(&stale, stale.revision)
        .unwrap_err();
    ensure!(
        conflict.kind == aether_core::AppErrorKind::Conflict
            && services.store.load_workbench_profiles()? == current,
        "Stale order overwrote switched workbench"
    );
    // 已重绘的 Material 菜单在控件层禁用旧行，点击不会进入命令回调。
    ensure!(
        menu_disabled(peer, &old, cx)?,
        "Stale command still enabled"
    );
    polish::capture(peer, "stale-menu", cx)?;
    click(peer, old.clone(), cx)?;
    ensure!(
        inspect(peer, &other, cx, |this, _, _| {
            let state = &this.plugin_workbench;
            state.owned_tasks.is_empty() && state.task.is_none() && !state.result_open
        })?,
        "Clicking a disabled command submitted a task or opened results"
    );
    key(peer, "escape", cx)?;
    polish::frames(peer, cx, 15).await?;
    open_material_menu(peer, &other, cx).await?;
    let new = format!(
        "file-plugin-command:{}",
        if second == AUDIT { CHECK } else { DATA }
    );
    ensure!(
        !plugin_rows::present(peer, &old, cx)? && !menu_disabled(peer, &new, cx)?,
        "Reopening did not refresh the command snapshot"
    );
    click(peer, format!("file-plugin-command:{REPORT}"), cx)?;
    result(peer, &other, cx).await?;
    ensure!(
        inspect(peer, &other, cx, |this, _, _| {
            let state = &this.plugin_workbench;
            state.owned_tasks.len() == 1
                && state.result_open
                && state.table.as_ref().is_some_and(|table| {
                    table.complete
                        && table.rows.len() == 2
                        && table.rows[0].cells.first().is_some_and(|file| file == FILE)
                })
        })?,
        "Reopened menu did not run exactly one selection report"
    );
    peer.update(cx, |_, window, _| window.remove_window())?;
    completed.push("second-window-rejects-stale-menu-and-save");
    category_settings::reveal_setting(handle, 8, "workbench-profiles", cx)?;
    polish::capture(handle, "order", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    verify_desk(handle, entity, second, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .registry
            == registry)?,
        "Switching profiles changed shared plugin state"
    );
    completed.push(if reload {
        "restart-restores-both-workbenches"
    } else {
        "save-as-reorder-and-preview-three-states"
    });
    completed.push("shared-packages-distinct-menus-and-previews");
    Ok(())
}
