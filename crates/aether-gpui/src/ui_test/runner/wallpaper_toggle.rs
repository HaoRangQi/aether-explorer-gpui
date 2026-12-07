//! 壁纸开关沿真实设置控件保存，图片和玻璃参数跨进程保留。
use super::*;
use crate::{
    theme,
    views::glass::{GlassBackend, pipeline::SNAPSHOT_OVERHEAD},
};

async fn toggle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    enabled: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "wallpaperEnabled", cx)?;
    click(handle, "wallpaperEnabled", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    if !enabled {
        wait(handle, entity, cx, "wallpaper resources retired", |this| {
            let (_, textures) = this.assets.glass.resource_watch();
            this.assets.glass.memory_usage().bytes == SNAPSHOT_OVERHEAD
                && textures.get().textures == 0
        })
        .await?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("wallpaperEnabled"))?
            == enabled,
        "wallpaper switch did not reach the requested state"
    );
    polish::capture(
        handle,
        if enabled {
            "wallpaper-switch-on"
        } else {
            "wallpaper-switch-off"
        },
        cx,
    )?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 6).await
}

fn retained(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let saved = this.services.store.load_settings().unwrap();
            !this.settings.string("wallpaperUrl").is_empty()
                && this.settings.number("wallpaperBlur") == 50.
                && saved.values == this.settings.values
        })?,
        "wallpaper preferences were cleared or not persisted"
    );
    Ok(())
}

fn inactive(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.wallpaper.is_none()
                && this.assets.wallpaper_source().is_none()
                && !this.wallpaper_glass_mode()
                && this.assets.glass.memory_usage().bytes == SNAPSHOT_OVERHEAD
                && this.glass_decision().requested == GlassBackend::Solid
        })?,
        "disabled wallpaper retained an image or glass resources"
    );
    wallpaper_panel::solid_matches(handle, theme::tokens().panel, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = PathBuf::from(
        std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR").context("capture directory required")?,
    );
    std::fs::create_dir_all(&directory)?;
    let path = directory.join("toggle-wallpaper.png");
    image::RgbaImage::from_fn(1200, 800, |x, _| {
        image::Rgba(if x < 720 {
            [225, 70, 35, 255]
        } else {
            [25, 80, 230, 255]
        })
    })
    .save(&path)?;
    wallpaper_panel::configure(
        handle,
        entity,
        &[
            ("mode", json!("light")),
            ("wallpaperBlur", json!(50)),
            (
                "wallpaperUrl",
                aether_core::Settings::local_path_value(&path)?,
            ),
        ],
        cx,
    )
    .await?;
    wait(handle, entity, cx, "wallpaper loaded", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    toggle(handle, entity, false, cx).await?;
    retained(handle, entity, cx)?;
    inactive(handle, entity, cx)?;
    polish::capture(handle, "wallpaper-disabled-files", cx)?;
    completed.push("real-switch-disables-wallpaper-and-keeps-image-and-blur");

    toggle(handle, entity, true, cx).await?;
    wait(handle, entity, cx, "wallpaper restored", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    wallpaper_panel::wallpaper_visible(handle, cx)?;
    retained(handle, entity, cx)?;
    completed.push("real-switch-restores-the-selected-wallpaper-with-its-blur");

    material_plugins::install_fixture(handle, entity, cx).await?;
    wallpaper_panel::configure(
        handle,
        entity,
        &[
            ("enableLiquidGlass", json!(true)),
            ("liquidGlassSource", json!("wallpaper")),
            ("transparency", json!(50)),
        ],
        cx,
    )
    .await?;
    wallpaper_panel::glass_ready(handle, entity, cx).await?;
    toggle(handle, entity, false, cx).await?;
    inactive(handle, entity, cx)?;
    retained(handle, entity, cx)?;
    completed.push("wallpaper-switch-releases-refraction-without-disabling-its-plugin-or-settings");

    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    wallpaper_panel::configure(handle, entity, &[("mode", json!("dark"))], cx).await?;
    toggle(handle, entity, true, cx).await?;
    wallpaper_panel::glass_ready(handle, entity, cx).await?;
    toggle(handle, entity, false, cx).await?;
    inactive(handle, entity, cx)?;
    completed.push("narrow-dark-switch-restores-and-disables-wallpaper-refraction");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    polish::frames(handle, cx, 20).await?;
    ensure!(!inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("wallpaperEnabled"))?);
    inactive(handle, entity, cx)?;
    retained(handle, entity, cx)?;
    completed.push("independent-restart-keeps-wallpaper-disabled-with-preferences-intact");
    toggle(handle, entity, true, cx).await?;
    wallpaper_panel::glass_ready(handle, entity, cx).await?;
    retained(handle, entity, cx)?;
    completed.push("independent-restart-can-restore-the-retained-wallpaper-and-refraction");
    Ok(())
}
