use super::{
    plugin_platform::{idle, press},
    *,
};

pub(super) fn present(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<bool> {
    let id: ElementId = id.to_owned().into();
    super::super::BOUNDS.with(|all| all.borrow_mut().remove(&(handle.window_id(), id.clone())));
    handle.update(cx, |_, window, _| window.refresh())?;
    draw(handle, cx)?;
    Ok(super::super::BOUNDS.with(|all| all.borrow().contains_key(&(handle.window_id(), id))))
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "plugin rows catalog", |this| {
        !this.plugin_workbench.available_themes.is_empty()
            && !this.plugin_workbench.available.is_empty()
    })
    .await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    for (install, uninstall) in [
        (
            "plugin-install-bundled:aether.sidebar-customizer",
            "plugin-uninstall:aether.sidebar-customizer",
        ),
        (
            "theme-install:official.chinese-elegance-v2",
            "theme-uninstall:official.chinese-elegance-v2",
        ),
        (
            "material-install:official.native-glass",
            "material-uninstall:official.native-glass",
        ),
        (
            "code-install:example.checksum",
            "code-uninstall:example.checksum",
        ),
        (
            "menu-install:official.system-context-menu",
            "menu-uninstall:official.system-context-menu",
        ),
        (
            "icons-install:official.icons-soft-color",
            "icons-uninstall:official.icons-soft-color",
        ),
    ] {
        press(handle, install, cx)?;
        idle(handle, entity, cx).await?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(
            !present(handle, uninstall, cx)?,
            "official plugin exposes uninstall: {uninstall}"
        );
    }
    for language in aether_core::language_plugins::bundled_packages() {
        let id = &language.id;
        press(handle, format!("language-install:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(!present(handle, &format!("language-uninstall:{id}"), cx)?);
    }
    completed.push("all-official-plugin-kinds-install-without-uninstall-actions");
    ensure!(
        official_enabled(handle, entity, cx)?,
        "installed plugins must enable immediately"
    );
    completed.push("installing-any-official-kind-enables-it-in-the-same-flow");
    press(handle, "plugins-select-all", cx)?;
    press(handle, "plugins-disable-selected", cx)?;
    wait(handle, entity, cx, "bulk disable review", |this| {
        this.dialog == Some(Dialog::PluginReview) && !this.plugin_workbench.busy
    })
    .await?;
    polish::capture(handle, "official-bulk-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        official_enabled(handle, entity, cx)?,
        "cancelling bulk review changed plugins"
    );
    press(handle, "plugins-disable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            use aether_core::{
                material_plugins::MaterialRegistry, plugins::PluginRegistry,
                theme_plugins::ThemeRegistry,
            };
            PluginRegistry::from_settings(&this.settings)
                .active
                .is_none()
                && ThemeRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .all(|p| !p.enabled)
                && MaterialRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .all(|p| !p.enabled)
                && !aether_core::menu_plugins::MenuRegistry::from_settings(&this.settings)
                    .uses_system_menu()
                && aether_core::language_plugins::options(&this.settings)
                    .iter()
                    .all(|p| p["enabled"] == false)
                && aether_core::icon_plugins::IconRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .all(|p| !p.enabled)
                && this
                    .plugin_workbench
                    .registry
                    .installed
                    .iter()
                    .all(|p| !p.enabled && p.granted.is_empty())
        })?,
        "bulk disable failed to revoke all seven official kinds"
    );
    completed
        .push("one-bulk-review-can-cancel-or-disable-all-seven-kinds-and-revoke-code-permissions");
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        official_enabled(handle, entity, cx)?,
        "bulk enable did not enable all installed kinds; errors={:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.error.clone(),
            this.dialog_error.clone(),
        ))?
    );
    completed.push("one-bulk-review-enables-official-kinds-and-installs-missing-catalog-packages");
    press(handle, "plugin-category:mine", cx)?;
    let mut local = aether_core::plugins::PluginPackage::parse(include_bytes!(
        "../../../../../plugins/sidebar-customizer/aether-plugin.json"
    ))?;
    local.id = "example.row-layout".into();
    local.name = "自定义侧栏".into();
    let path = inspect(handle, entity, cx, |this, _, _| {
        this.local_directory().unwrap()
    })?
    .join("row-layout.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&local)?)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "local row plugin installed", |this| {
        aether_core::plugins::PluginRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.id == "example.row-layout")
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, "plugin-check:example.row-layout", cx)?;
    press(handle, "plugins-disable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::plugins::PluginRegistry::from_settings(&this.settings)
                .active
                .is_none()
                && aether_core::language_plugins::options(&this.settings)
                    .iter()
                    .all(|p| p["enabled"] == true)
                && this
                    .plugin_workbench
                    .registry
                    .installed
                    .iter()
                    .all(|p| p.enabled)
        })?,
        "disabling selected third-party layout touched unselected plugins"
    );
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::plugins::PluginRegistry::from_settings(&this.settings)
                .active
                .as_deref()
                == Some("example.row-layout")
        })?,
        "selected third-party layout was not enabled"
    );
    completed.push("third-party-selection-bulk-disable-enable-preserves-unselected-packages");
    press(handle, "plugin-uninstall:example.row-layout", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(!present(handle, "plugin-row:example.row-layout", cx)?);
    completed.push("third-party-plugin-still-installs-and-uninstalls-through-shared-row");
    press(handle, "plugin-category:official", cx)?;
    press(handle, "plugins-select-all", cx)?;
    for (width, height, mode) in [(1200., 800., "light"), (900., 650., "dark")] {
        handle.update(cx, |_, window, cx| {
            window.resize(size(px(width), px(height)));
            entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        })?;
        settings_controls::saved(handle, entity, cx).await?;
        for id in [
            "aether.sidebar-customizer",
            crate::theme::ELEGANCE_V2_ID,
            "official.native-glass",
            "official.system-context-menu",
            "official.language-fr",
            "official.language-ru",
            "example.checksum",
        ] {
            let key = format!("plugin-row:{id}");
            press_reveal(handle, &key, cx)?;
            let row = theme_menus::bounds(handle, key)?;
            let actions = theme_menus::bounds(handle, format!("plugin-row-actions:{id}"))?;
            let title = theme_menus::bounds(handle, format!("plugin-row-title:{id}"))?;
            ensure!(
                actions.left() >= title.right() && actions.right() <= row.right(),
                "plugin actions overlap text: {id}"
            );
            ensure!(
                actions.top() >= row.top() && actions.bottom() <= row.bottom(),
                "plugin actions escaped row: {id}"
            );
            ensure!(
                row.size.height < px(155.),
                "plugin row is a vertical card: {id}: {:?}",
                row.size
            );
        }
        polish::capture(handle, &format!("plugin-rows-{mode}-{width}"), cx)?;
        category_settings::reveal_setting(handle, 8, "plugins-enable-selected", cx)?;
        polish::capture(handle, &format!("official-bulk-actions-{mode}-{width}"), cx)?;
    }
    completed.push("shared-horizontal-plugin-rows-fit-wide-and-narrow-light-and-dark");
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(official_enabled(handle, entity, cx)?);
    Ok(())
}

pub(super) async fn first_run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "first-run official catalog", |this| {
        !this.plugin_workbench.available.is_empty()
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.registry.installed.is_empty()
                && !aether_core::material_plugins::MaterialRegistry::from_settings(&this.settings)
                    .has_installed()
        })?,
        "loading the official catalog installed plugins without user action"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_editor
            .checked
            .is_empty())?,
        "plugins are selected by default"
    );
    polish::capture(handle, "official-fresh-profile", cx)?;
    press(handle, "plugins-enable-selected", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "empty selection opened a bulk review"
    );
    press(handle, "plugin-check:official.language-fr", cx)?;
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.registry.installed.is_empty()
                && aether_core::language_plugins::options(&this.settings).len() == 1
                && aether_core::language_plugins::options(&this.settings)[0]["code"] == "fr"
                && aether_core::theme_plugins::ThemeRegistry::from_settings(&this.settings)
                    .packages
                    .is_empty()
                && !aether_core::material_plugins::MaterialRegistry::from_settings(&this.settings)
                    .has_installed()
        })?,
        "choosing only French installed unselected plugins"
    );
    completed
        .push("default-empty-selection-and-language-only-install-leave-other-packages-untouched");
    press(handle, "plugins-select-all", cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.settings.values.clone(),
            this.plugin_workbench.registry.clone(),
        )
    })?;
    polish::capture(handle, "official-first-run-before", cx)?;
    press(handle, "plugins-enable-selected", cx)?;
    wait(handle, entity, cx, "first-run install review", |this| {
        this.dialog == Some(Dialog::PluginReview) && !this.plugin_workbench.busy
    })
    .await?;
    polish::capture(handle, "official-first-run-install-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .values
        == before.0
        && this.plugin_workbench.registry == before.1)?);
    completed.push("selected-install-review-cancel-writes-nothing");
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        official_enabled(handle, entity, cx)?,
        "first-run bulk enable failed; errors={:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.error.clone(),
            this.dialog_error.clone(),
        ))?
    );
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .plugin_workbench
        .registry
        .installed
        .len()
        == this.plugin_workbench.available.len())?);
    completed
        .push("one-confirmation-installs-and-enables-entire-official-catalog-with-exact-grants");
    polish::capture(handle, "official-first-run-after", cx)?;
    press(handle, "plugins-disable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .plugin_workbench
        .registry
        .installed
        .iter()
        .all(|p| !p.enabled && p.granted.is_empty()))?);
    completed.push("all-close-revokes-official-code-permissions");
    press(handle, "plugins-enable-selected", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(official_enabled(handle, entity, cx)?);
    Ok(())
}

fn official_enabled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<bool> {
    inspect(handle, entity, cx, |this, _, _| {
        use aether_core::{
            material_plugins::MaterialRegistry, plugins::PluginRegistry,
            theme_plugins::ThemeRegistry,
        };
        PluginRegistry::from_settings(&this.settings)
            .active
            .as_deref()
            == Some("aether.sidebar-customizer")
            && ThemeRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .all(|p| p.enabled)
            && MaterialRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .all(|p| p.enabled)
            && aether_core::menu_plugins::MenuRegistry::from_settings(&this.settings)
                .uses_system_menu()
            && aether_core::language_plugins::options(&this.settings).len()
                == aether_core::language_plugins::bundled_packages().len()
            && aether_core::language_plugins::options(&this.settings)
                .iter()
                .all(|p| p["enabled"] == true)
            && aether_core::icon_plugins::IconRegistry::from_settings(&this.settings)
                .packages
                .len()
                == 1
            && aether_core::icon_plugins::IconRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .all(|p| p.enabled)
            && !this.plugin_workbench.registry.installed.is_empty()
            && this
                .plugin_workbench
                .registry
                .installed
                .iter()
                .all(|p| p.enabled && p.granted == p.manifest.capabilities)
    })
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "bulk plugins restored", |this| {
        !this.plugin_workbench.registry.installed.is_empty()
    })
    .await?;
    ensure!(
        official_enabled(handle, entity, cx)?,
        "separate process lost bulk plugin states"
    );
    completed.push("independent-process-restores-all-seven-official-plugin-states-and-permissions");
    Ok(())
}

fn press_reveal(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 8, id.to_owned(), cx)
}
