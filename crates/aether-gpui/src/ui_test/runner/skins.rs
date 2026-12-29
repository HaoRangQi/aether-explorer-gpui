use super::*;
use aether_core::skin_plugins::{SkinRegistry, default_package};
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
    for name in ["mulan", "simple", "clone", "variant"] {
        let bytes = std::fs::read(external.join(format!("{name}.json")))?;
        entity.update(cx, |this, cx| this.install_plugin_bytes(&bytes, cx));
        settled(handle, entity, cx).await?;
        ensure!(current(handle, entity, cx)? == default_package().id);
    }
    completed.push("external-json-install-does-not-switch");
    for (id, shot) in [
        ("new.clone", "skin-clone"),
        ("new.simple", "skin-simple"),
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
                == default_package().contributes.skin)?);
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
        if id == "new.simple" {
            entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
            settled(handle, entity, cx).await?;
            capture(handle, "skin-simple-dark", cx).await?;
            entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
            settled(handle, entity, cx).await?;
        }
    }
    completed.push("external-default-clone-simple-and-mulan-preserve-browser");
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .stacked_nav()
        && this.vertical_tabs()
        && this.appearance.banner.is_some())?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.navigation_tokens().block == rgb(0xE8DFF5)
            && this.inspector_tokens().panel == rgb(0xFFFCFF)
            && this.geometry().preview_inset == 10
    })?);
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| snapshot(this))? == before);
    capture(handle, "skin-mulan-compact", cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 8).await?;
    completed.push("skin-navigation-inspector-and-compact-layout");
    click(handle, "toggle-vertical-tabs", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .vertical_tabs()
        && !this.settings.bool("verticalTabs"))?);
    apply(handle, entity, "aether.default", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .vertical_tabs()
        && this.navigation_colors().is_none()
        && this.inspector_colors().is_none())?);
    apply(handle, entity, "new.mulan", cx).await?;
    ensure!(!inspect(handle, entity, cx, |this, _, _| this.vertical_tabs())?);
    click(handle, "toggle-vertical-tabs", cx)?;
    settled(handle, entity, cx).await?;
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
