use super::{plugin_platform::press, *};
use crate::views::glass::pipeline::SNAPSHOT_OVERHEAD;
use crate::views::glass::{GlassBackend, GlassReason, WallpaperPhase};
use aether_core::material_plugins::{MaterialPackage, MaterialRegistry, MaterialSource};

const NATIVE: &str = "official.native-glass";
const WALLPAPER: &str = "official.wallpaper-refraction";
const LOCAL: &str = "example.my-native-glass";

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
    entity.update(cx, |this, cx| {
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
    settings_controls::saved(handle, entity, cx).await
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
    completed.push("uninstalled-materials-have-no-controls-effects-or-background-residency");

    official(handle, cx).await?;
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
        registry.packages.len() == 2
            && registry
                .packages
                .iter()
                .all(|item| item.bundled && item.enabled)
    })?);
    completed
        .push("two-public-material-packages-install-enabled-and-expose-only-installed-sources");
    action(handle, entity, "disable", NATIVE, cx).await?;
    action(handle, entity, "disable", WALLPAPER, cx).await?;
    no_effects(handle, entity, cx).await?;
    appearance(handle, cx).await?;
    select(handle, entity, "wallpaper", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .liquid_glass_source()
            == "native")?,
        "disabled source button changed the preference"
    );
    polish::capture(handle, "material-installed-disabled", cx)?;
    completed.push("disabled-installed-materials-retain-controls-without-effects");

    official(handle, cx).await?;
    action(handle, entity, "enable", NATIVE, cx).await?;
    action(handle, entity, "enable", WALLPAPER, cx).await?;
    appearance(handle, cx).await?;
    select(handle, entity, "native", cx).await?;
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
    local.contributes.material.source = MaterialSource::Wallpaper;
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
    category_settings::reveal_setting(handle, 0, "settings-glass-source-native", cx)?;
    ensure!(present(handle, "settings-glass-source-wallpaper", cx)?);
    official(handle, cx).await?;
    ensure!(!present(
        handle,
        &format!("material-uninstall:{NATIVE}"),
        cx
    )?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let registry = MaterialRegistry::from_settings(&this.settings);
        registry.packages.len() == 2 && registry.packages.iter().all(|p| p.bundled && !p.enabled)
    })?);
    appearance(handle, cx).await?;
    ensure!(present(handle, "settings-card-material", cx)?);
    let selected_source = inspect(handle, entity, cx, |this, _, _| {
        this.settings.liquid_glass_source().to_owned()
    })?;
    for source in ["native", "wallpaper"] {
        select(handle, entity, source, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.settings.liquid_glass_source() == selected_source
            })?,
            "disabled source changed the material preference"
        );
    }
    no_effects(handle, entity, cx).await?;
    polish::capture(handle, "material-disabled", cx)?;
    completed.push(
        "official-disable-retains-disabled-controls-and-installation-without-effects-or-preference-reset",
    );

    official(handle, cx).await?;
    for id in [NATIVE, WALLPAPER] {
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
    Ok(())
}
