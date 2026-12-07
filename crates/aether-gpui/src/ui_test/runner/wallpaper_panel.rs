//! 文件区必须实际显示壁纸，而不是只通过设置或主题 token 判断。
use super::*;
use crate::{theme, views::glass::WallpaperPhase};

pub(super) async fn configure(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    values: &[(&str, serde_json::Value)],
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| {
        for (key, value) in values {
            this.set_setting(key, value.clone(), cx);
        }
    });
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 30).await
}

fn background_pixels(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<[[u8; 3]; 2]> {
    handle.update(cx, |_, window, cx| -> Result<_> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let points = [0.45, 0.86];
        Ok(points.map(|x| {
            let pixel = image.get_pixel(
                (image.width() as f32 * x) as u32,
                (image.height() as f32 * 0.77) as u32,
            );
            [pixel[0], pixel[1], pixel[2]]
        }))
    })?
}

pub(super) fn wallpaper_visible(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    let [left, right] = background_pixels(handle, cx)?;
    ensure!(
        left.iter().zip(right).any(|(a, b)| a.abs_diff(b) > 8),
        "file area hides wallpaper behind a solid fill: {left:?} / {right:?}"
    );
    Ok(())
}

pub(super) fn solid_matches(
    handle: AnyWindowHandle,
    expected: Rgba,
    cx: &mut AsyncApp,
) -> Result<()> {
    let expected = [expected.r, expected.g, expected.b].map(|v| (v * 255.).round() as u8);
    for actual in background_pixels(handle, cx)? {
        ensure!(
            actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 3),
            "file background {actual:?} does not match solid {expected:?}"
        );
    }
    Ok(())
}

pub(super) async fn glass_ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(25);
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
        ensure!(Instant::now() < deadline, "wallpaper glass did not settle");
    }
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
    let wallpaper = directory.join("wallpaper.png");
    image::RgbaImage::from_fn(1200, 800, |x, _| {
        image::Rgba(if x < 720 {
            [225, 70, 35, 255]
        } else {
            [25, 80, 230, 255]
        })
    })
    .save(&wallpaper)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    configure(
        handle,
        entity,
        &[
            ("mode", json!("light")),
            ("enableGradient", json!(false)),
            ("enableLiquidGlass", json!(false)),
            ("transparency", json!(100)),
            ("colorPanelBg", serde_json::Value::Null),
            ("wallpaperBlur", json!(0)),
            (
                "wallpaperUrl",
                aether_core::Settings::local_path_value(&wallpaper).unwrap(),
            ),
        ],
        cx,
    )
    .await?;
    wait(handle, entity, cx, "wallpaper loaded", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    polish::frames(handle, cx, 30).await?;
    polish::capture(handle, "wallpaper-files-light", cx)?;
    wallpaper_visible(handle, cx)?;
    for (actual, expected) in background_pixels(handle, cx)?
        .into_iter()
        .zip([[225, 70, 35], [25, 80, 230]])
    {
        ensure!(
            actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 3),
            "zero blur must preserve wallpaper without theme tint: {actual:?} / {expected:?}"
        );
    }
    completed.push("ordinary-wallpaper-is-visible-through-default-file-panel");

    configure(handle, entity, &[("wallpaperEnabled", json!(false))], cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.wallpaper.is_none() && this.assets.wallpaper_source().is_none()
        })?,
        "disabling wallpaper left a rendered wallpaper source active"
    );
    solid_matches(
        handle,
        inspect(handle, entity, cx, |this, _, _| this.panel_background())?,
        cx,
    )?;
    completed.push("wallpaper-switch-disables-rendering-without-clearing-preferences");

    configure(handle, entity, &[("wallpaperEnabled", json!(true))], cx).await?;
    wait(
        handle,
        entity,
        cx,
        "wallpaper restored after switch",
        |this| this.assets.wallpaper.is_some(),
    )
    .await?;
    wallpaper_visible(handle, cx)?;
    completed.push("wallpaper-switch-restores-the-retained-image");

    let contrast = |pixels: [[u8; 3]; 2]| -> u32 {
        pixels[0]
            .iter()
            .zip(pixels[1])
            .map(|(a, b)| u32::from(a.abs_diff(b)))
            .sum()
    };
    let mut previous = contrast(background_pixels(handle, cx)?);
    for blur in [50, 100] {
        configure(handle, entity, &[("wallpaperBlur", json!(blur))], cx).await?;
        wait(handle, entity, cx, "blurred wallpaper loaded", |this| {
            this.assets.wallpaper.is_some()
        })
        .await?;
        polish::frames(handle, cx, 3).await?;
        let current = contrast(background_pixels(handle, cx)?);
        ensure!(
            current + 30 < previous,
            "blur {blur} did not increase theme tint: {current} / {previous}"
        );
        previous = current;
        polish::capture(handle, &format!("wallpaper-blur-{blur}"), cx)?;
    }
    configure(handle, entity, &[("wallpaperBlur", json!(0))], cx).await?;
    wait(handle, entity, cx, "sharp wallpaper restored", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        contrast(background_pixels(handle, cx)?) > 390,
        "returning blur to zero retained theme tint"
    );
    completed.push("blur-progressively-adds-theme-tint-and-zero-restores-clear-wallpaper");

    for (view, capture) in [
        (1usize, "wallpaper-files-grid"),
        (2, "wallpaper-files-columns"),
    ] {
        click(handle, ("view", view), cx)?;
        polish::frames(handle, cx, 18).await?;
        wallpaper_visible(handle, cx)?;
        polish::capture(handle, capture, cx)?;
    }
    click(handle, ("view", 0usize), cx)?;
    polish::frames(handle, cx, 18).await?;
    completed.push("grid-and-miller-columns-share-the-visible-wallpaper");

    for reduce_transparency in [true, false] {
        let (actual, expected) = entity.update(cx, |this, _| {
            let original = this.assets.glass_policy;
            this.assets.glass_policy.reduce_transparency = reduce_transparency;
            this.assets.glass_policy.increase_contrast = !reduce_transparency;
            let actual = this.panel_background();
            this.assets.glass_policy = original;
            (actual, theme::tokens().panel.alpha(1.0))
        });
        ensure!(
            actual == expected,
            "accessibility policy did not force a solid panel"
        );
    }
    wallpaper_visible(handle, cx)?;
    completed.push("accessibility-policies-restore-solid-file-surfaces");

    configure(handle, entity, &[("mode", json!("dark"))], cx).await?;
    wallpaper_visible(handle, cx)?;
    polish::capture(handle, "wallpaper-files-dark", cx)?;
    completed.push("theme-mode-change-keeps-wallpaper-visible-without-writing-an-alpha-override");

    configure(handle, entity, &[("colorPanelBg", json!("#123456"))], cx).await?;
    solid_matches(handle, theme::parse_rgba("#123456").unwrap(), cx)?;
    configure(handle, entity, &[("colorPanelBg", json!("#12345680"))], cx).await?;
    wallpaper_visible(handle, cx)?;
    polish::capture(handle, "wallpaper-files-explicit-alpha", cx)?;
    completed.push("explicit-opaque-and-rgba-panel-colors-keep-their-alpha-priority");

    configure(
        handle,
        entity,
        &[
            ("colorPanelBg", serde_json::Value::Null),
            ("wallpaperUrl", json!("")),
        ],
        cx,
    )
    .await?;
    solid_matches(
        handle,
        inspect(handle, entity, cx, |this, _, _| this.panel_background())?,
        cx,
    )?;
    completed.push("removing-wallpaper-restores-the-theme-panel");

    material_plugins::install_fixture(handle, entity, cx).await?;
    configure(
        handle,
        entity,
        &[
            ("mode", json!("light")),
            (
                "wallpaperUrl",
                aether_core::Settings::local_path_value(&wallpaper).unwrap(),
            ),
            ("liquidGlassSource", json!("wallpaper")),
            ("enableLiquidGlass", json!(true)),
            ("liquidGlassAutoContrast", json!(false)),
            ("transparency", json!(0)),
        ],
        cx,
    )
    .await?;
    glass_ready(handle, entity, cx).await?;
    wallpaper_visible(handle, cx)?;
    polish::capture(handle, "wallpaper-glass-clear-files", cx)?;
    configure(handle, entity, &[("transparency", json!(100))], cx).await?;
    glass_ready(handle, entity, cx).await?;
    let alpha = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.snapshot().request().unwrap().slots[1]
            .as_ref()
            .unwrap()
            .grade
            .alpha
    })?;
    ensure!(alpha == 0.0, "zero blur added default glass tint: {alpha}");
    configure(handle, entity, &[("wallpaperBlur", json!(50))], cx).await?;
    glass_ready(handle, entity, cx).await?;
    let request = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.snapshot().request().cloned()
    })?
    .context("missing glass request")?;
    let panel = request.slots[1]
        .as_ref()
        .context("missing middle glass slot")?;
    ensure!(
        (panel.grade.alpha - 0.5).abs() < 0.001 && panel.bounds.size.y > 500.,
        "50% blur with a 100% tint limit did not reach the full file panel: {panel:?}"
    );
    wallpaper_visible(handle, cx)?;
    polish::capture(handle, "wallpaper-glass-half-files", cx)?;
    configure(handle, entity, &[("transparency", json!(50))], cx).await?;
    glass_ready(handle, entity, cx).await?;
    let alpha = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.snapshot().request().unwrap().slots[1]
            .as_ref()
            .unwrap()
            .grade
            .alpha
    })?;
    ensure!(
        (alpha - 0.25).abs() < 0.001,
        "surface opacity did not cap blur tint: {alpha}"
    );
    completed.push("blur-controls-default-glass-tint-and-surface-opacity-caps-it");

    configure(
        handle,
        entity,
        &[
            ("colorPanelBg", json!("#12345680")),
            ("transparency", json!(0)),
            ("wallpaperBlur", json!(0)),
        ],
        cx,
    )
    .await?;
    glass_ready(handle, entity, cx).await?;
    let alpha = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.snapshot().request().unwrap().slots[1]
            .as_ref()
            .unwrap()
            .grade
            .alpha
    })?;
    ensure!(
        (alpha - 128. / 255.).abs() < 0.001,
        "explicit alpha was multiplied twice: {alpha}"
    );
    configure(
        handle,
        entity,
        &[
            ("colorPanelBg", serde_json::Value::Null),
            ("transparency", json!(100)),
            ("wallpaperBlur", json!(100)),
        ],
        cx,
    )
    .await?;
    glass_ready(handle, entity, cx).await?;
    solid_matches(
        handle,
        inspect(handle, entity, cx, |this, _, _| this.panel_background())?,
        cx,
    )?;
    completed.push("explicit-alpha-remains-independent-and-100-percent-glass-is-opaque");
    Ok(())
}
