use super::{plugin_platform::press, *};
use crate::views::glass::pipeline::SNAPSHOT_OVERHEAD;
use crate::views::glass::{GlassBackend, GlassReason, WallpaperPhase};
use aether_core::material_plugins::{MaterialPackage, MaterialRegistry, MaterialSource};

const NATIVE: &str = "official.native-glass";
const WALLPAPER: &str = "official.wallpaper-refraction";
const TOOLBAR: &str = "official.toolbar-glass";
const LOCAL: &str = "example.my-native-glass";

pub(super) async fn slots(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    reload: bool,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    const CARDS: &str = "example.glass-swatches";
    const TIDE: &str = "settings-color-colorPanelBg-preset:example.glass-swatches:tide";
    const GLASS: &str = "settings-color-colorPanelBg-preset:official.native-glass:glass";
    wait(handle, entity, cx, "material catalog", |this| {
        this.plugin_workbench
            .available_materials
            .iter()
            .any(|package| package.id == NATIVE)
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(820.))))?;
    click(handle, "settings", cx)?;
    if !reload {
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!("light"), cx);
            this.set_setting("liquidGlassSource", json!("native"), cx);
        });
        settings_controls::saved(handle, entity, cx).await?;
        let file = root.join("glass-swatches.json");
        std::fs::write(
            &file,
            include_bytes!("../../../../../examples/glass-swatches.json"),
        )?;
        press(handle, "plugin-category:mine", cx)?;
        aether_platform::dialogs::testing::select_files_on_next_open(vec![file]);
        press(handle, "plugin-install", cx)?;
        wait(handle, entity, cx, "preset extension imported", |this| {
            MaterialRegistry::from_settings(&this.settings)
                .is_source_enabled(MaterialSource::BackgroundPresets)
        })
        .await?;
        settings_controls::saved(handle, entity, cx).await?;
        appearance(handle, cx).await?;
        ensure!(!present(handle, "settings-card-material", cx)?);
        completed.push("local-preset-pack-waits-for-window-provider");
        official(handle, cx).await?;
        action(handle, entity, "install", NATIVE, cx).await?;
    }
    appearance(handle, cx).await?;
    for id in [
        "settings-advanced-colors-toggle",
        "settings-color-colorPanelBg",
    ] {
        category_settings::reveal_setting(handle, 0, id, cx)?;
        click(handle, id, cx)?;
        polish::frames(handle, cx, 18).await?;
    }
    category_settings::reveal_setting(handle, 0, TIDE, cx)?;
    ensure!(present(handle, GLASS, cx)?);
    if !reload {
        click(handle, TIDE, cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 18).await?;
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
        polish::capture(handle, "slot-tidal-blue", cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.string("colorPanelBg") == "#589AD866"
                && this.settings.bool("enableLiquidGlass")
                && this.settings.number("transparency") == 0.
        })?,
        "extension color or opacity did not persist"
    );
    if reload {
        completed.push("relaunch-restores-presets-and-applied-color");
        press(handle, "plugin-category:mine", cx)?;
        action(handle, entity, "uninstall", CARDS, cx).await?;
        appearance(handle, cx).await?;
        category_settings::reveal_setting(handle, 0, GLASS, cx)?;
        ensure!(!present(handle, TIDE, cx)?);
        ensure!(inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorPanelBg")
            == "#589AD866")?);
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
        polish::capture(handle, "slot-after-uninstall", cx)?;
        completed.push("uninstall-retires-only-own-buttons-and-keeps-applied-value");
    } else {
        completed.push("plugin-button-applies-tint-alpha-and-window-preference");
        official(handle, cx).await?;
        action(handle, entity, "disable", NATIVE, cx).await?;
        appearance(handle, cx).await?;
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg-hue", cx)?;
        ensure!(!present(handle, TIDE, cx)? && !present(handle, GLASS, cx)?);
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
        polish::capture(handle, "slot-owner-disabled", cx)?;
        official(handle, cx).await?;
        action(handle, entity, "enable", NATIVE, cx).await?;
        appearance(handle, cx).await?;
        handle.update(cx, |_, window, _| window.resize(size(px(900.), px(700.))))?;
        polish::frames(handle, cx, 18).await?;
        category_settings::reveal_setting(handle, 0, TIDE, cx)?;
        ensure!(present(handle, GLASS, cx)?);
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
        polish::capture(handle, "slot-restored-narrow", cx)?;
        completed.push("parent-disable-and-reenable-removes-and-restores-child-buttons");
    }
    Ok(())
}

fn packages() -> [MaterialPackage; 2] {
    [
        include_bytes!("../../../../../plugins/materials/native-glass.json").as_slice(),
        include_bytes!("../../../../../plugins/materials/wallpaper-refraction.json").as_slice(),
    ]
    .map(|bytes| MaterialPackage::parse(bytes).expect("public material fixture"))
}

/// 旧玻璃专项仍走真实消费端，只在该场景显式安装并启用两个包。
pub(super) async fn install_fixture(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let service = entity.read_with(cx, |this, _| this.services.plugins.clone());
    let folder = crate::views::plugins::runtime::bundled_directory().context("fixture catalog")?;
    let bytes = std::fs::read(folder.join("refraction.aether-plugin"))?;
    let registry = cx
        .background_executor()
        .spawn(async move {
            let plan = service
                .review_install_enabled(&bytes, aether_core::plugins::PluginSource::Official)?;
            service.install_reviewed(&plan)
        })
        .await?;
    entity.update(cx, |this, cx| {
        this.plugin_workbench.registry = registry;
        this.change_material_plugins(
            |registry| {
                for package in packages() {
                    let id = package.id.clone();
                    registry.install(package, true)?;
                    registry.set_enabled(&id, true)?;
                }
                Ok(())
            },
            cx,
        );
    });
    settings_controls::saved(handle, entity, cx).await
}

fn present(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<bool> {
    let id: ElementId = id.to_owned().into();
    super::super::BOUNDS.with(|all| all.borrow_mut().remove(&(handle.window_id(), id.clone())));
    handle.update(cx, |_, window, _| window.refresh())?;
    draw(handle, cx)?;
    Ok(super::super::BOUNDS.with(|all| all.borrow().contains_key(&(handle.window_id(), id))))
}

async fn appearance(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    polish::frames(handle, cx, 4).await
}

async fn official(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:official", cx)
}

async fn action(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    verb: &str,
    id: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    press(handle, format!("material-{verb}:{id}"), cx)?;
    if verb == "install" && id == WALLPAPER {
        plugin_platform::idle(handle, entity, cx).await?;
    }
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.clone())?.is_none(),
        "material review failed: {:?}",
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.clone())?
    );
    Ok(())
}

async fn select(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    source: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, 0, format!("settings-glass-source-{source}"), cx)?;
    click(handle, format!("settings-glass-source-{source}"), cx)?;
    settings_controls::saved(handle, entity, cx).await
}

async fn wallpaper_ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        polish::frames(handle, cx, 2).await?;
        if inspect(handle, entity, cx, |this, _, _| {
            matches!(
                this.glass_decision().reason,
                Some(GlassReason::ReduceTransparency | GlassReason::IncreaseContrast)
            ) || (this.assets.glass.phase() == WallpaperPhase::Visible
                && this
                    .assets
                    .glass_ui
                    .snapshot_is_current(&this.assets.glass.snapshot()))
        })? {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "material wallpaper did not settle: {:?}",
            inspect(handle, entity, cx, |this, window, _| (
                this.glass_decision(),
                this.assets.glass.phase(),
                this.assets.wallpaper_source().is_some(),
                window.is_visible(),
                this.assets.glass.snapshot().request().is_some(),
                this.assets.glass.memory_usage().bytes,
            ))?
        );
    }
}

async fn no_effects(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        polish::frames(handle, cx, 2).await?;
        if inspect(handle, entity, cx, |this, _, _| {
            let (_, textures) = this.assets.glass.resource_watch();
            this.glass_decision().requested == GlassBackend::Solid
                && !this.assets.native_applied
                && this.assets.glass.snapshot().request().is_none()
                && this.assets.glass.memory_usage().bytes == SNAPSHOT_OVERHEAD
                && textures.get().textures == 0
        })? {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "disabled material retained a job, frame or texture"
        );
    }
}

fn toolbar_paint(handle: AnyWindowHandle, expected: Rgba, cx: &mut AsyncApp) -> Result<()> {
    let actions = settings_controls::bounds(handle, "toolbar-actions")?;
    theme_menus::paint_matches(
        handle,
        point(actions.center().x, actions.top() + px(3.)),
        expected,
        "toolbar package surface",
        cx,
    )
}

async fn replace_toolbar(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    const ICE: &str = "example.toolbar-ice";
    let path = root.join("toolbar-ice.json");
    std::fs::write(
        &path,
        include_bytes!("../../../../../examples/toolbar-ice.json"),
    )?;
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "local toolbar style", |this| {
        MaterialRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.package.id == ICE && item.enabled && !item.bundled)
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    let expected = if gpui_kit_material::theme::is_dark() {
        rgb(0x143853)
    } else {
        rgb(0xc5e4ff)
    };
    toolbar_paint(handle, expected, cx)?;
    polish::capture(handle, "material-toolbar-local", cx)?;
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    action(handle, entity, "uninstall", ICE, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    toolbar_paint(handle, crate::theme::tokens().block, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "material fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    entity.update(cx, |this, cx| {
        this.set_setting("enableLiquidGlass", json!(true), cx);
        this.set_setting("liquidGlassSource", json!("native"), cx);
        this.set_setting("liquidGlassRange", json!(41), cx);
        this.set_setting("transparency", json!(20), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    no_effects(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    appearance(handle, cx).await?;
    ensure!(
        !present(handle, "settings-card-material", cx)?,
        "empty material library exposed appearance controls"
    );
    completed.push("uninstalled-window-materials-have-no-controls-effects-or-background-residency");

    official(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            !MaterialRegistry::from_settings(&this.settings).has_installed()
                && this.toolbar_style().is_none()
        })?,
        "fresh profile unexpectedly installed a material plugin"
    );
    completed.push("fresh-profile-has-no-installed-materials-or-toolbar-plugin");
    action(handle, entity, "install", TOOLBAR, cx).await?;
    appearance(handle, cx).await?;
    ensure!(!present(handle, "settings-card-material", cx)?);
    for id in [
        "settings-advanced-colors-toggle",
        "settings-color-colorPanelBg",
    ] {
        category_settings::reveal_setting(handle, 0, id, cx)?;
        click(handle, id, cx)?;
        polish::frames(handle, cx, 18).await?;
    }
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg-plane", cx)?;
    ensure!(present(handle, "settings-color-colorPanelBg-hue", cx)?);
    for suffix in [
        "alpha",
        "solid",
        "preset:official.native-glass:glass",
        "clear",
    ] {
        ensure!(!present(
            handle,
            &format!("settings-color-colorPanelBg-{suffix}"),
            cx
        )?);
    }
    polish::capture(handle, "toolbar-only-panel-color", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    no_effects(handle, entity, cx).await?;
    polish::frames(handle, cx, 12).await?;
    let allowed = inspect(handle, entity, cx, |this, _, _| {
        this.transparent_surfaces_allowed()
    })?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .toolbar_style()
            .is_some())?
            == allowed
    );
    polish::capture(handle, "material-toolbar-enabled", cx)?;
    for reduce_transparency in [true, false] {
        let active = entity.update(cx, |this, _| {
            let policy = this.assets.glass_policy;
            this.assets.glass_policy.reduce_transparency = reduce_transparency;
            this.assets.glass_policy.increase_contrast = !reduce_transparency;
            let active = this.toolbar_style().is_some();
            this.assets.glass_policy = policy;
            active
        });
        ensure!(
            !active,
            "accessibility policy did not disable toolbar glass"
        );
    }
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    action(handle, entity, "disable", TOOLBAR, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(!inspect(handle, entity, cx, |this, _, _| {
        MaterialRegistry::from_settings(&this.settings)
            .toolbar_style()
            .is_some()
    })?);
    polish::capture(handle, "material-toolbar-disabled", cx)?;
    toolbar_paint(handle, crate::theme::tokens().block, cx)?;
    if allowed {
        replace_toolbar(handle, entity, root, cx).await?;
        completed.push("local-toolbar-package-replaces-paint-and-uninstall-restores-theme");
    }
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    action(handle, entity, "enable", TOOLBAR, cx).await?;
    completed.push("toolbar-glass-toggles-independently-and-respects-accessibility");

    action(handle, entity, "install", NATIVE, cx).await?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-native", cx)?;
    ensure!(
        !present(handle, "settings-glass-source-wallpaper", cx)?,
        "uninstalled wallpaper source is visible"
    );
    official(handle, cx).await?;
    action(handle, entity, "install", WALLPAPER, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let registry = MaterialRegistry::from_settings(&this.settings);
        registry.packages.len() == 3
            && registry
                .packages
                .iter()
                .all(|item| item.bundled && item.enabled)
    })?);
    completed
        .push("three-public-material-packages-install-enabled-and-expose-only-installed-sources");
    action(handle, entity, "disable", NATIVE, cx).await?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-wallpaper", cx)?;
    ensure!(!present(handle, "settings-glass-source-native", cx)?);
    ensure!(!present(handle, "enableLiquidGlass", cx)?);
    official(handle, cx).await?;
    action(handle, entity, "disable", WALLPAPER, cx).await?;
    action(handle, entity, "disable", TOOLBAR, cx).await?;
    no_effects(handle, entity, cx).await?;
    appearance(handle, cx).await?;
    ensure!(!present(handle, "settings-card-material", cx)?);
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .liquid_glass_source()
            == "native")?,
        "disabling the source changed the preference"
    );
    polish::capture(handle, "material-installed-disabled", cx)?;
    completed.push("disabled-materials-hide-controls-and-preserve-source-preference");

    official(handle, cx).await?;
    action(handle, entity, "enable", NATIVE, cx).await?;
    action(handle, entity, "enable", WALLPAPER, cx).await?;
    appearance(handle, cx).await?;
    select(handle, entity, "native", cx).await?;
    ensure!(present(handle, "enableLiquidGlass", cx)?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.glass_decision().requested == GlassBackend::Native
            && this.assets.glass.snapshot().request().is_none()
    })?);
    polish::capture(handle, "material-native-selected", cx)?;
    completed.push("enabled-native-provider-reaches-native-owner-with-system-fallback-preserved");

    let wallpaper = root.join("material-wallpaper.png");
    image::RgbaImage::from_fn(512, 512, |x, y| {
        image::Rgba([
            (80 + x / 4) as u8,
            (100 + y / 4) as u8,
            if (x / 64 + y / 64) % 2 == 0 { 180 } else { 110 },
            255,
        ])
    })
    .save(&wallpaper)?;
    entity.update(cx, |this, cx| {
        this.set_setting(
            "wallpaperUrl",
            aether_core::Settings::local_path_value(&wallpaper).unwrap(),
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    select(handle, entity, "wallpaper", cx).await?;
    wallpaper_ready(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.glass_decision().requested == GlassBackend::WallpaperLens
            && !this.assets.native_applied
    })?);
    polish::capture(handle, "material-wallpaper-selected", cx)?;
    completed
        .push("enabled-wallpaper-provider-reaches-refraction-owner-and-clears-native-material");

    official(handle, cx).await?;
    action(handle, entity, "disable", WALLPAPER, cx).await?;
    no_effects(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.settings.bool("enableLiquidGlass")
            && this.settings.liquid_glass_source() == "wallpaper"
            && this.settings.liquid_glass_range() == 41
            && this.settings.number("transparency") == 20.
    })?);
    completed.push("disable-cancels-wallpaper-work-and-releases-cpu-cache-and-textures-with-preferences-intact");

    let mut local = packages()[0].clone();
    local.id = LOCAL.into();
    local.name = "独立原生材质".into();
    let path = root.join("my-material.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&local)?)?;
    press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path.clone()]);
    press(handle, "plugin-install", cx)?;
    wait(
        handle,
        entity,
        cx,
        "local material install conflict",
        |this| this.error.is_some(),
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = MaterialRegistry::from_settings(&this.settings);
            this.error
                .as_ref()
                .is_some_and(|error| error.contains(NATIVE))
                && !registry
                    .packages
                    .iter()
                    .any(|item| item.package.id == LOCAL)
                && registry.is_source_enabled(MaterialSource::Native)
        })?,
        "same-source install did not reject the existing provider atomically"
    );
    entity.update(cx, |this, _| this.error = None);
    official(handle, cx).await?;
    action(handle, entity, "disable", NATIVE, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path.clone()]);
    press(handle, "plugin-install", cx)?;
    wait(
        handle,
        entity,
        cx,
        "local material installed enabled",
        |this| {
            MaterialRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|item| item.package.id == LOCAL && item.enabled)
        },
    )
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    local.version = "1.0.1".into();
    local.contributes = packages()[1].contributes.clone();
    std::fs::write(&path, serde_json::to_vec_pretty(&local)?)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "local material replaced", |this| {
        MaterialRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.package.id == LOCAL && item.package.version == "1.0.1")
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        MaterialRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.package.id == LOCAL && item.enabled && !item.bundled)
    })?);
    action(handle, entity, "uninstall", LOCAL, cx).await?;
    completed.push(
        "independent-json-import-rejects-conflicts-atomically-and-enables-new-source-on-update",
    );

    official(handle, cx).await?;
    ensure!(!present(
        handle,
        &format!("material-uninstall:{WALLPAPER}"),
        cx
    )?);
    appearance(handle, cx).await?;
    ensure!(!present(handle, "settings-card-material", cx)?);
    official(handle, cx).await?;
    ensure!(!present(
        handle,
        &format!("material-uninstall:{NATIVE}"),
        cx
    )?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let registry = MaterialRegistry::from_settings(&this.settings);
        registry.packages.len() == 3 && registry.packages.iter().all(|p| p.bundled && !p.enabled)
    })?);
    appearance(handle, cx).await?;
    ensure!(!present(handle, "settings-card-material", cx)?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.settings.liquid_glass_source() == "wallpaper"
    })?);
    no_effects(handle, entity, cx).await?;
    polish::capture(handle, "material-disabled", cx)?;
    completed
        .push("official-disable-removes-controls-without-uninstalling-or-resetting-preferences");

    official(handle, cx).await?;
    for id in [NATIVE, WALLPAPER, TOOLBAR] {
        action(handle, entity, "enable", id, cx).await?;
    }
    appearance(handle, cx).await?;
    select(handle, entity, "wallpaper", cx).await?;
    wallpaper_ready(handle, entity, cx).await?;
    completed
        .push("enabled-material-registry-and-surface-preferences-persist-for-independent-restart");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "reloaded material registry", |this| {
        let registry = MaterialRegistry::from_settings(&this.settings);
        registry.is_source_enabled(MaterialSource::Native)
            && registry.is_source_enabled(MaterialSource::Wallpaper)
            && registry.is_source_enabled(MaterialSource::Toolbar)
            && this.settings.liquid_glass_source() == "wallpaper"
            && this.settings.bool("enableLiquidGlass")
    })
    .await?;
    wallpaper_ready(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .liquid_glass_range()
        == 41
        && this.settings.number("transparency") == 20.)?);
    click(handle, "settings", cx)?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-wallpaper", cx)?;
    polish::capture(handle, "material-independent-restart", cx)?;
    completed
        .push("independent-restart-restores-installed-enabled-providers-and-the-selected-surface");
    verify_service_toggle(handle, entity, cx).await?;
    wallpaper_ready(handle, entity, cx).await?;
    completed
        .push("service-disable-withdraws-rendering-search-and-controls-and-reenable-restores-them");
    Ok(())
}

async fn verify_service_toggle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    official(handle, cx).await?;
    press(handle, "code-disable:example.refraction", cx)?;
    plugin_platform::idle(handle, entity, cx).await?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-native", cx)?;
    ensure!(!present(handle, "settings-glass-source-wallpaper", cx)?);
    ensure!(!present(handle, "settings-slider-liquidGlassRange", cx)?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.settings.liquid_glass_range() == 41
            && !this.material_glass_available()
            && this.assets.glass.snapshot().request().is_none()
            && !crate::views::settings::rendered_search_targets(
                &this.settings,
                &this.assets.materials,
            )
            .iter()
            .any(|(k, _, _)| *k == "liquidGlassRange")
    })?);
    polish::capture(handle, "surface-service-disabled", cx)?;
    official(handle, cx).await?;
    press(handle, "code-enable:example.refraction", cx)?;
    plugin_platform::idle(handle, entity, cx).await?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-slider-liquidGlassRange", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .material_glass_available()
        && this.settings.liquid_glass_range() == 41)?);
    Ok(())
}

pub(super) async fn behaviors(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_plugin_protocol::behavior::Value;
    wait(handle, entity, cx, "material catalog", |this| {
        this.plugin_workbench
            .available_materials
            .iter()
            .any(|p| p.id == NATIVE)
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(820.))))?;
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    action(handle, entity, "install", NATIVE, cx).await?;
    action(handle, entity, "install", WALLPAPER, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("mode", json!("dark"), cx);
        this.set_setting("liquidGlassSource", json!("native"), cx);
        this.set_setting("enableLiquidGlass", json!(true), cx);
        this.set_setting("wallpaperEnabled", json!(true), cx);
        this.set_setting("liquidGlassRange", json!(42), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    for var in ["AETHER_DUSK_PACKAGE", "AETHER_SOFTEN_PACKAGE"] {
        plugin_platform::install_local(
            handle,
            entity,
            std::env::var_os(var).context("behavior fixture")?.into(),
            cx,
        )
        .await?;
        click(handle, "dismiss-notice", cx)?;
    }
    wait(handle, entity, cx, "native replace plus around", |this| {
        this.behavior_result()
            == Some(Value::Window {
                effect: 1,
                radius: 22,
            })
    })
    .await?;
    completed.push("native-replacement-plus-outer-layer");
    polish::capture(handle, "behavior-plugins", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("liquidGlassSource", json!("wallpaper"), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    draw(handle, cx)?;
    wait(handle, entity, cx, "dark proxy", |this| {
        matches!(
            this.behavior_result(),
            Some(Value::Surface {
                strength: 21,
                rim: 10,
                brightness: 78,
                ..
            })
        )
    })
    .await?;
    entity.update(cx, |this, cx| this.set_setting("mode", json!("light"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    draw(handle, cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this.dark)?);
    wait(handle, entity, cx, "light forward", |this| {
        matches!(
            this.behavior_result(),
            Some(Value::Surface {
                strength: 21,
                rim: 15,
                brightness: 102,
                ..
            })
        )
    })
    .await?;
    completed.push("theme-switch-short-circuit-and-reverse-unwind");
    press(handle, "code-disable:sample.dusk", cx)?;
    plugin_platform::idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "only outer layer", |this| {
        matches!(
            this.behavior_result(),
            Some(Value::Surface {
                strength: 21,
                rim: 9,
                ..
            })
        )
    })
    .await?;
    press(handle, "code-uninstall:sample.soften", cx)?;
    plugin_platform::idle(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .behavior_result()
        .is_none()
        && this.settings.liquid_glass_range() == 42)?);
    completed.push("disable-then-uninstall-restores-original-style-and-retains-preference");
    Ok(())
}

pub(super) async fn services(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "surface catalog", |this| {
        this.plugin_workbench
            .available
            .iter()
            .any(|p| p.manifest.id == "example.refraction")
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(820.))))?;
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    action(handle, entity, "install", NATIVE, cx).await?;
    action(handle, entity, "install", WALLPAPER, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("liquidGlassSource", json!("wallpaper"), cx);
        this.set_setting("liquidGlassRange", json!(41), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    verify_service_toggle(handle, entity, cx).await?;
    completed.push("one-review-install-and-service-only-disable-and-restore-without-wallpaper");
    official(handle, cx).await?;
    action(handle, entity, "disable", WALLPAPER, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    let file = root.join("ripple.json");
    std::fs::write(&file, include_bytes!("../../../../../examples/ripple.json"))?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![file]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "waiting for ripple", |this| {
        MaterialRegistry::from_settings(&this.settings).is_source_enabled(MaterialSource::Wallpaper)
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .material_glass_available())?);
    plugin_platform::install_local(
        handle,
        entity,
        std::env::var_os("AETHER_RIPPLE_PACKAGE")
            .context("ripple fixture")?
            .into(),
        cx,
    )
    .await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .assets
        .materials
        .surface_field()
        .is_some_and(|f| f.service_id == "waves"))?);
    click(handle, "dismiss-notice", cx)?;
    appearance(handle, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-wallpaper", cx)?;
    polish::capture(handle, "ripple-controls", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    let wallpaper = liquid_glass_port::grid_wallpaper(root)?;
    entity.update(cx, |this, cx| {
        this.set_setting("wallpaperUrl", wallpaper, cx);
        this.set_setting("wallpaperBlur", json!(0), cx);
        this.set_setting("transparency", json!(20), cx);
        this.set_setting("enableLiquidGlass", json!(true), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    liquid_glass_port::verify_surfaces(handle, entity, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            window.is_visible()
                && this.assets.materials.surface_field().is_some_and(|field| {
                    field.plugin_id == "sample.ripple" && field.service_id == "waves"
                })
        })?,
        "Third-party surface did not reach a visible window"
    );
    polish::capture(handle, "ripple-visible", cx)?;
    completed.push("third-party-waves-paint-three-visible-surfaces-at-explicit-opacity");
    handle.update(cx, |_, window, _| window.minimize_window())?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while inspect(handle, entity, cx, |_, window, _| window.is_visible())? {
        ensure!(Instant::now() < deadline, "Window did not become hidden");
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
    while !inspect(handle, entity, cx, |this, _, _| {
        let (memory, textures) = this.assets.glass.resource_watch();
        memory.usage().bytes == SNAPSHOT_OVERHEAD
            && textures.get().textures == 0
            && this.assets.glass.snapshot().request().is_none()
    })? {
        ensure!(
            Instant::now() < deadline,
            "Hidden window retained glass resources"
        );
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
    completed.push("minimized-window-releases-textures-and-cpu-cache");
    // AppKit 在主队列异步投递恢复与激活；等待原生帧，不在恢复中模拟 draw。
    handle.update(cx, |_, window, _| window.activate_window())?;
    cx.update(|cx| cx.activate(true));
    liquid_glass_port::settle(handle, entity, cx).await?;
    liquid_glass_port::verify_surfaces(handle, entity, cx)?;
    ensure!(
        inspect(handle, entity, cx, |_, window, _| window.is_visible()
            && window.is_window_active())?,
        "Restored ripple window must be visible and active"
    );
    polish::capture(handle, "ripple-restored", cx)?;
    completed.push("restored-window-repaints-the-third-party-surface");
    // 零模糊网格的圆角遇到深色线条，若所有档位均不可读，只允许明确的可读性回退。
    entity.update(cx, |this, cx| {
        this.set_setting("mode", json!("light"), cx);
        this.set_setting("liquidGlassAutoContrast", json!(true), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    wait(handle, entity, cx, "high-contrast grid", |this| {
        this.assets.glass.phase() == WallpaperPhase::Readability
            || (this.assets.glass.phase() == WallpaperPhase::Visible
                && this
                    .assets
                    .glass_ui
                    .snapshot_is_current(&this.assets.glass.snapshot()))
            || matches!(
                this.glass_decision().reason,
                Some(GlassReason::ImageFailed | GlassReason::OverBudget)
            )
    })
    .await?;
    let decision = inspect(handle, entity, cx, |this, _, _| this.glass_decision())?;
    if decision.reason == Some(GlassReason::Readability) {
        ensure!(inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .snapshot()
            .request()
            .is_none())?);
        completed.push("unreadable-grid-withdraws-the-group-without-timeout");
    } else {
        liquid_glass_port::settle(handle, entity, cx).await?;
        liquid_glass_port::verify_surfaces(handle, entity, cx)?;
        completed.push("high-contrast-grid-meets-4-5-on-all-three-surfaces");
    }
    polish::capture(handle, "ripple-grid-contrast", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("wallpaperBlur", json!(85), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    liquid_glass_port::verify_surfaces(handle, entity, cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("liquidGlassAutoContrast"))?);
    polish::capture(handle, "ripple-contrast", cx)?;
    completed.push("auto-contrast-measures-every-third-party-surface-at-least-4-5");
    click(handle, "settings", cx)?;
    official(handle, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    press(handle, "code-uninstall:sample.ripple", cx)?;
    plugin_platform::idle(handle, entity, cx).await?;
    no_effects(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .material_glass_available()
        && this.settings.liquid_glass_range() == 41)?);
    completed.push("local-material-waits-for-independent-wasm-then-withdraws-on-uninstall");
    Ok(())
}
