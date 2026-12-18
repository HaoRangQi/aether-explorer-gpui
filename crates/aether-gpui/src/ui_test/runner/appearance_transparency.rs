//! 通过实际颜色控件验证透明度提交、持久化和文件面板合成。
use super::*;
use crate::{theme, views::glass::WallpaperPhase};

async fn reveal_click(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 0, id.to_owned(), cx)?;
    click(handle, id.to_owned(), cx)?;
    polish::frames(handle, cx, 18).await
}

async fn settled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        polish::frames(handle, cx, 2).await?;
        if inspect(handle, entity, cx, |this, _, _| {
            this.assets.glass.phase() == WallpaperPhase::Visible
                && this
                    .assets
                    .glass_ui
                    .snapshot_is_current(&this.assets.glass.snapshot())
        })? {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "transparent glass did not settle: {:?}",
            inspect(handle, entity, cx, |this, window, _| (
                this.assets.glass.phase(),
                this.glass_decision().reason,
                window.is_visible(),
                this.assets.glass_ui.service_failed,
                this.assets.wallpaper_source().is_some(),
                this.assets
                    .materials
                    .surface_field()
                    .and_then(|field| field.provider(&this.plugin_workbench.registry))
                    .is_some(),
            ))?
        );
    }
}

fn capture(handle: AnyWindowHandle, directory: &Path, name: &str, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        window
            .render_to_image()?
            .save(directory.join(format!("{name}.png")))?;
        Ok(())
    })?
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    material_plugins::install_fixture(handle, entity, cx).await?;
    let directory = PathBuf::from(
        std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR").context("capture directory required")?,
    );
    std::fs::create_dir_all(&directory)?;
    let wallpaper = directory.join("wallpaper.png");
    image::RgbaImage::from_fn(640, 480, |x, y| {
        image::Rgba([
            (140 + x / 8) as u8,
            (155 + y / 8) as u8,
            if x / 80 % 2 == 0 { 200 } else { 150 },
            255,
        ])
    })
    .save(&wallpaper)?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(820.)));
        entity.update(cx, |this, cx| {
            for (key, value) in [
                ("mode", json!("light")),
                ("liquidGlassSource", json!("wallpaper")),
                (
                    "wallpaperUrl",
                    aether_core::Settings::local_path_value(&wallpaper).unwrap(),
                ),
                ("wallpaperBlur", json!(0)),
                ("transparency", json!(0)),
                ("enableLiquidGlass", json!(true)),
            ] {
                this.set_setting(key, value, cx);
            }
        });
    })?;
    settled(handle, entity, cx).await?;
    capture(handle, &directory, "default-transparent-panel", cx)?;
    key(handle, "cmd-,", cx)?;
    polish::frames(handle, cx, 25).await?;
    reveal_click(handle, "settings-advanced-colors-toggle", cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-group-0", cx)?;
    capture(handle, &directory, "color-groups", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(700.))))?;
    polish::frames(handle, cx, 18).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-group-0", cx)?;
    capture(handle, &directory, "color-groups-narrow", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(820.))))?;
    polish::frames(handle, cx, 18).await?;
    reveal_click(handle, "settings-color-colorPanelBg", cx).await?;
    reveal_click(
        handle,
        "settings-color-colorPanelBg-preset:official.wallpaper-refraction:glass",
        cx,
    )
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            theme::parse_rgba(this.settings.string("colorPanelBg"))
                .is_some_and(|c| (c.a - 0.16).abs() < 0.005)
                && this.settings.bool("enableLiquidGlass")
        })?,
        "glass preset did not preserve a translucent background"
    );
    completed.push("background-glass-preset-enables-shared-material-and-saves-alpha");

    reveal_click(handle, "settings-color-colorPanelBg-alpha", cx).await?;
    key(handle, "home", cx)?;
    for _ in 0..3 {
        key(handle, "pageup", cx)?;
    }
    settings_controls::saved(handle, entity, cx).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        theme::parse_rgba(this.settings.string("colorPanelBg")).unwrap()
    })?;
    ensure!(
        (before.a - 0.30).abs() < 0.005,
        "opacity keyboard did not reach 30%: {before:?}"
    );
    reveal_click(handle, "settings-color-colorPanelBg-hue", cx).await?;
    key(handle, "right", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let value = this.settings.string("colorPanelBg");
            theme::parse_rgba(value).is_some_and(|c| c.a == before.a)
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|s| s.string("colorPanelBg") == value)
        })?,
        "hue edit discarded alpha or persistence"
    );
    completed.push("alpha-slider-keyboard-and-hue-edits-round-trip-without-alpha-loss");
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
    capture(handle, &directory, "color-controls", cx)?;

    reveal_click(handle, "settings-color-colorPanelBg-clear", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 30).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Files)?,
        "return to files did not leave Settings"
    );
    settled(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            theme::tokens().panel.a == 0.0
                && this.panel_background().a == 0.0
                && !this.settings.bool("liquidGlassAutoContrast")
        })?,
        "zero alpha was replaced by an opaque file background"
    );
    capture(handle, &directory, "clear-panel", cx)?;
    completed.push("zero-opacity-file-panel-reveals-wallpaper-without-duplicate-fills");

    key(handle, "cmd-,", cx)?;
    polish::frames(handle, cx, 20).await?;
    // 返回设置时会保留当前颜色及其展开状态。
    ensure!(plugin_rows::present(
        handle,
        "settings-color-colorPanelBg-alpha",
        cx
    )?);
    reveal_click(handle, "settings-color-reset-colorPanelBg", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 50).await?;
    let reset = inspect(handle, entity, cx, |this, _, _| {
        (
            this.settings.values["colorPanelBg"].clone(),
            theme::tokens().panel.a,
            this.page,
        )
    })?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["colorPanelBg"].is_null()
                && theme::tokens().panel.a == 1.0
        )?,
        "theme reset did not restore the opaque default: {reset:?}"
    );
    completed.push("restore-theme-clears-color-and-alpha-override");
    Ok(())
}
