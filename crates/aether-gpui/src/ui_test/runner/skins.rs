use super::*;
use aether_core::skin_plugins::{SkinRegistry, default_package};
mod canvas;
mod collections;
mod composition;
mod controls;
mod full_window;
pub(super) mod inspector;
mod interactions;
mod runtime_collections;
pub(super) mod scenes;
mod surfaces;
mod templates;
mod tree;
mod usability;

// 热修改样稿只属于隔离数据目录。外部路径可能直接指向作者的工作区。
fn scene_drafts(entity: &Entity<Explorer>, cx: &AsyncApp) -> PathBuf {
    entity.read_with(cx, |this, _| this.paths.data.join("skin-drafts"))
}

async fn click_new_tab(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<u64> {
    let (count, original) = entity.read_with(cx, |this, _| (this.tabs.len(), this.tab().id));
    click(handle, "new-tab", cx)?;
    // 单击要等系统双击间隔结束，不能按机器渲染固定帧数的耗时推算。
    wait(handle, entity, cx, "single click opens one tab", |this| {
        this.tabs.len() == count + 1 && this.tab().id != original
    })
    .await?;
    Ok(entity.read_with(cx, |this, _| this.tab().id))
}

async fn settled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 22).await
}
async fn capture(handle: AnyWindowHandle, name: &str, cx: &mut AsyncApp) -> Result<()> {
    polish::move_pointer(handle, point(px(12.), px(12.)), cx)?;
    polish::frames(handle, cx, 3).await?;
    polish::capture(handle, name, cx)
}
fn current(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<String> {
    inspect(handle, entity, cx, |this, _, _| {
        SkinRegistry::from_settings(&this.settings)
            .current()
            .id
            .clone()
    })
}
async fn apply(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    let probe = format!("skin-apply:{id}");
    category_settings::reveal_setting(handle, 0, probe.clone(), cx)?;
    if id == "new.mulan" {
        capture(handle, "skin-picker", cx).await?;
    }
    click(handle, probe, cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        current(handle, entity, cx)? == id,
        "Skin choice did not apply: {id}"
    );
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 22).await
}
pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let external = PathBuf::from(
        std::env::var_os("AETHER_SKIN_FIXTURES").context("Missing external skins directory")?,
    );
    for name in ["会议资料", "插件开发", "技术文档", "交付归档"] {
        std::fs::create_dir(root.join(name))?;
    }
    std::fs::create_dir(root.join("会议资料/讨论记录"))?;
    for name in [
        "插件接口规范 v2.1.pdf",
        "本周工作清单.md",
        "12 月费用明细.xlsx",
        "Aether-plugins-0.1.2.zip",
        "会议纪要.docx",
        "开发环境配置.json",
        "安装包.dmg",
        "演示.mov",
        "导入记录.csv",
    ] {
        std::fs::write(
            root.join(name),
            if name.ends_with(".json") {
                r#"{
  "project": "Aether Explorer",
  "version": "1.0.0",
  "platform": "macOS",
  "features": ["tabs", "preview"]
}"#
            } else {
                "skin test"
            },
        )?;
    }
    entity.update(cx, |this, cx| {
        this.load_active(cx);
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("showPreviewPanel", true.into(), cx);
    });
    wait(handle, entity, cx, "skin directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    settled(handle, entity, cx).await?;
    let check = list_columns::check_id(handle, entity, 0, Some("开发环境配置.json"), cx)?;
    click(handle, check, cx)?;
    polish::frames(handle, cx, 12).await?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.tab().pane().selection.selected.clone(),
            this.local_directory(),
            this.settings.bool("verticalTabs"),
        )
    };
    let before = inspect(handle, entity, cx, |this, _, _| snapshot(this))?;
    ensure!(!before.1.is_empty());
    capture(handle, "skin-default", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settled(handle, entity, cx).await?;
    capture(handle, "skin-default-dark", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
    let (release, blocked) = std::sync::mpsc::channel();
    services.submit_task_with_paths(
        "skin-background".into(),
        "Skin switch background task",
        vec![],
        move |context| {
            context.report(aether_core::Progress {
                bytes_completed: 64,
                bytes_total: Some(128),
                items_completed: 1,
                items_total: Some(2),
                phase: "Copying".into(),
            });
            let _ = blocked.recv_timeout(Duration::from_secs(120));
            Ok(aether_core::OperationResult {
                operation_id: "skin-background".into(),
                state: if context.cancel.is_cancelled() {
                    aether_core::TaskState::Cancelled
                } else {
                    aether_core::TaskState::Succeeded
                },
                effects: vec![],
                warnings: vec![],
            })
        },
    )?;
    wait(handle, entity, cx, "skin background task", |this| {
        this.services
            .tasks
            .task("skin-background")
            .is_some_and(|task| task.state == aether_core::TaskState::Running)
    })
    .await?;
    for name in ["mulan", "clone", "variant"] {
        let bytes = std::fs::read(external.join(format!("{name}.json")))?;
        entity.update(cx, |this, cx| this.install_plugin_bytes(&bytes, cx));
        settled(handle, entity, cx).await?;
        ensure!(current(handle, entity, cx)? == default_package().id);
    }
    completed.push("external-json-install-does-not-switch");
    for (id, shot) in [
        ("new.clone", "skin-clone"),
        ("new.independent", "skin-author"),
        ("new.mulan", "skin-mulan"),
    ] {
        apply(handle, entity, id, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| snapshot(this))? == before,
            "lost selection, tab or user preferences"
        );
        ensure!(
            services
                .tasks
                .task("skin-background")
                .is_some_and(|task| task.state == aether_core::TaskState::Running)
        );
        if id == "new.clone" {
            ensure!(inspect(handle, entity, cx, |this, _, _| this
                .appearance
                .skin
                .as_ref()
                == &default_package().contributes.skin)?);
        }
        if id == "new.independent" {
            ensure!(inspect(handle, entity, cx, |this, _, _| {
                this.geometry().sidebar_width == 224
                    && this.geometry().row_radius == 10
                    && this.navigation_tokens().block == rgb(0xD6EBE5)
                    && this.appearance.skin.layout.navigation[0]
                        == aether_core::skin_plugins::Slot::Sidebar
                    && this
                        .appearance
                        .skin
                        .banner
                        .as_ref()
                        .is_some_and(|svg| svg.contains("#235649"))
            })?);
            completed.push("external-author-changes-without-host-rebuild");
        }
        capture(handle, shot, cx).await?;
    }
    completed.push("external-default-clone-and-sidebar-preserve-browser");
    ensure!(
        settings_controls::bounds(handle, "skin-sidebar").is_ok(),
        "sidebar skin must replace the full window shell, not only the navigation style"
    );
    let side = settings_controls::bounds(handle, "skin-sidebar")?;
    let title = settings_controls::bounds(handle, "skin-directory-title")?;
    let toolbar = settings_controls::bounds(handle, "file-toolbar")?;
    let viewport = inspect(handle, entity, cx, |_, window, _| window.viewport_size())?;
    ensure!(
        side.top() == px(0.)
            && side.size.height == viewport.height
            && title.left() >= side.right()
            && title.top() == px(0.)
            && toolbar.size.height > title.size.height,
        "incorrect sidebar shell geometry: {side:?} {title:?} {toolbar:?}"
    );
    completed.push("sidebar-shell-full-height-and-right-toolbar");
    usability::layout(handle, entity, completed, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .stacked_nav()
        && this.vertical_tabs()
        && this.appearance.banner.is_some())?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.navigation_tokens().block == rgb(0x282247)
            && this.inspector_tokens().panel == rgb(0xF1EDF9)
            && this.geometry().preview_inset == 0
    })?);
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| snapshot(this))? == before);
    let summary = settings_controls::bounds(handle, "status-summary")?;
    let bar = settings_controls::bounds(handle, "status-bar")?;
    let copy = settings_controls::bounds(handle, "selection-copy")?;
    let tray = settings_controls::bounds(handle, "selection-tray")?;
    let task = settings_controls::bounds(handle, "status-task")?;
    ensure!(
        summary.size.width >= px(80.)
            && summary.left() >= bar.left()
            && summary.right() <= copy.left()
            && tray.right() <= task.left()
            && task.right() <= bar.right(),
        "compact status must keep counts and actions visible: {bar:?} {summary:?} {copy:?} {tray:?} {task:?}"
    );
    click(handle, "selection-copy", cx)?;
    wait(
        handle,
        entity,
        cx,
        "compact copy opens destination",
        |this| this.dialog == Some(Dialog::TransferTarget),
    )
    .await?;
    click(handle, "dialog-cancel", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| snapshot(this))? == before);
    completed.push("sidebar-compact-status-keeps-counts-actions-and-tasks");
    capture(handle, "skin-mulan-compact", cx).await?;
    usability::compact_date(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 8).await?;
    completed.push("skin-navigation-inspector-and-compact-layout");
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .vertical_tabs()
        && !this.settings.bool("verticalTabs"))?);
    apply(handle, entity, "aether.default", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .vertical_tabs()
        && this.navigation_colors().is_none()
        && this.inspector_colors().is_none())?);
    apply(handle, entity, "new.mulan", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .vertical_tabs()
        && snapshot(this) == before)?);
    completed.push("skin-layout-preferences-restore-after-switch");
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settled(handle, entity, cx).await?;
    capture(handle, "skin-mulan-dark", cx).await?;
    ensure!(inspect(
        handle,
        entity,
        cx,
        |_, _, _| crate::theme::tokens().selected_bg == rgb(0x513985)
    )?);
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .navigation_tokens()
        .block
        == rgb(0x302341)
        && this.inspector_tokens().panel == rgb(0x251F31))?);
    completed.push("stacked-nav-and-dark-roles");
    entity.update(cx, |this, cx| {
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("colorSelectedBg", "#BDE5D6".into(), cx);
        this.set_setting("colorSelectedFg", "#12352A".into(), cx);
    });
    settled(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .sidebar_shell()
        && this.vertical_tabs()
        && this.navigation_colors().is_none()
        && crate::theme::tokens().selected_bg == rgb(0xBDE5D6))?);
    capture(handle, "skin-theme", cx).await?;
    apply(handle, entity, "aether.default", cx).await?;
    ensure!(inspect(
        handle,
        entity,
        cx,
        |_, _, _| crate::theme::tokens().selected_bg == rgb(0xBDE5D6)
    )?);
    apply(handle, entity, "new.mulan", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .sidebar_shell()
        && this.navigation_tokens().block == rgb(0x282247)
        && crate::theme::tokens().selected_bg == rgb(0xE7DFFF)
        && this.settings.string("colorSelectedBg") == "#BDE5D6")?);
    capture(handle, "skin-switch-default-colors", cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("colorSelectedBg", "#BDE5D6".into(), cx);
    });
    settled(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .navigation_colors()
        .is_none()
        && crate::theme::tokens().selected_bg == rgb(0xBDE5D6))?);
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, "skin-default-colors".to_owned(), cx)?;
    click(handle, "skin-default-colors", cx)?;
    settled(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .navigation_tokens()
        .block
        == rgb(0x282247))?);
    completed.push("theme-colors-preserve-skin-structure");
    let path = root.join("会议资料");
    let folder_key = aether_core::Location::Local(path.clone()).stable_key();
    click(handle, format!("navigation-tree-toggle:{folder_key}"), cx)?;
    let child_key = aether_core::Location::Local(path.join("讨论记录")).stable_key();
    for _ in 0..120 {
        polish::frames(handle, cx, 1).await?;
        if settings_controls::bounds(handle, format!("navigation-tree-open:{child_key}")).is_ok() {
            break;
        }
    }
    ensure!(settings_controls::bounds(handle, format!("navigation-tree-open:{child_key}")).is_ok());
    capture(handle, "skin-tree", cx).await?;
    click(handle, format!("navigation-tree-toggle:{folder_key}"), cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| snapshot(this))? == before);
    click(handle, format!("navigation-tree-open:{folder_key}"), cx)?;
    wait(handle, entity, cx, "tree navigates real folder", |this| {
        this.local_directory().as_ref() == Some(&path)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-[", cx)?;
    wait(handle, entity, cx, "return to root", |this| {
        this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    completed.push("sidebar-real-tree-expand-collapse-and-navigate");
    usability::navigation(handle, entity, root, completed, cx).await?;
    interactions::run(handle, entity, completed, cx).await?;
    release.send(())?;
    wait(handle, entity, cx, "skin task completes", |this| {
        this.services
            .tasks
            .task("skin-background")
            .is_some_and(|task| task.state == aether_core::TaskState::Succeeded)
    })
    .await?;
    completed.push("skin-switch-preserves-running-task");
    Ok(())
}
pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == "new.mulan");
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    for action in ["disable", "enable", "uninstall"] {
        plugin_platform::press(handle, format!("skin-{action}:new.mulan"), cx)?;
        settled(handle, entity, cx).await?;
        ensure!(current(handle, entity, cx)? == default_package().id);
    }
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .vertical_tabs()
        && this.appearance.banner.is_none()
        && !SkinRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.package.id == "new.mulan"))?);
    completed.push("reload-and-manage-skin-fallback");
    Ok(())
}
