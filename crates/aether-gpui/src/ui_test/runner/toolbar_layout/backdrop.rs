use super::*;
use aether_core::material_plugins::OFFICIAL_TOOLBAR_GLASS_ID;
use gpui_apple::backdrop_glass::residency;
use std::time::Duration;

fn resident(cx: &mut AsyncApp) -> Result<(usize, usize)> {
    Ok(cx.update(|_| residency()))
}

async fn wait_for_residency(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    expected: (usize, usize),
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if resident(cx)? == expected {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "toolbar residency did not settle: expected={expected:?}, current={:?}",
            resident(cx)?
        );
        polish::frames(handle, cx, 1).await?;
        // A hidden smoke window has no display-link callback after the policy
        // change; drive one renderer pass before checking the recreated pane.
        handle.update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            let _ = window.render_to_image();
        })?;
    }
}

pub(super) async fn verify(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    eprintln!(
        "AETHER_TOOLBAR_WINDOW initial={}",
        cx.update(|cx| cx.debug_state())
    );
    let allowed = inspect(handle, entity, cx, |this, _, _| {
        this.transparent_surfaces_allowed()
    })?;
    if !allowed {
        ensure!(
            resident(cx)? == (0, 0),
            "system policy retained toolbar textures"
        );
        completed.push("system-policy-keeps-toolbar-backdrop-unallocated");
        return Ok(());
    }
    polish::frames(handle, cx, 8).await?;
    let initial = resident(cx)?;
    ensure!(
        initial.0 == 3 && initial.1 > 0,
        "three toolbar backdrops were not prepared: {initial:?}"
    );
    let started = Instant::now();
    polish::frames(handle, cx, 120).await?;
    let elapsed = started.elapsed();
    ensure!(
        resident(cx)? == initial,
        "toolbar textures grew during stable frames"
    );
    if let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") {
        std::fs::write(
            PathBuf::from(directory).join("toolbar-backdrop-frames.json"),
            serde_json::to_vec_pretty(&json!({
                "frames": 120, "wallElapsedMs": elapsed.as_millis(),
                "paneCount": initial.0, "outputTextureBytes": initial.1,
                "measurement": "Native frame-loop wall time including display scheduling; not GPU execution time or FPS"
            }))?,
        )?;
    }
    completed.push("three-toolbar-backdrops-stay-bounded-across-120-native-frames");

    for reduce_transparency in [true, false] {
        let policy = aether_platform::appearance::testing::override_surface_policy(
            reduce_transparency,
            !reduce_transparency,
        );
        entity.update(cx, |_, cx| cx.notify());
        polish::frames(handle, cx, 8).await?;
        ensure!(
            resident(cx)? == (0, 0),
            "accessibility fallback retained toolbar textures"
        );
        check_order(handle, &ITEMS, cx)?;
        drop(policy);
        entity.update(cx, |_, cx| cx.notify());
        wait_for_residency(handle, cx, initial).await.map_err(|error| {
            anyhow::anyhow!(
                "toolbar did not recover from accessibility fallback: initial={initial:?}, current={:?}; {error:#}",
                resident(cx).unwrap_or_default()
            )
        })?;
    }
    completed.push("accessibility-fallback-releases-toolbar-textures-and-recovers");

    for enabled in [false, true] {
        entity.update(cx, |this, cx| {
            this.change_material_plugins(
                |registry| registry.set_enabled(OFFICIAL_TOOLBAR_GLASS_ID, enabled),
                cx,
            );
        });
        settings_controls::saved(handle, entity, cx).await?;
        let expected = if enabled { initial } else { (0, 0) };
        wait_for_residency(handle, cx, expected)
            .await
            .map_err(|error| {
                anyhow::anyhow!(
                    "toolbar plugin lifecycle did not update textures: enabled={enabled}, expected={expected:?}, current={:?}; {error:#}",
                    resident(cx).unwrap_or_default()
                )
            })?;
        check_order(handle, &ITEMS, cx)?;
    }
    completed.push("disabling-toolbar-plugin-releases-textures-and-enabling-recreates-them");
    fallback(handle, entity, cx).await?;
    completed.push("device-error-restores-exact-original-toolbar-material-without-retry");
    // 驻留检查保持同一主题和几何；壁纸对照会切换主题，单独验收。
    if wallpaper(handle, entity, cx).await? {
        completed.push("light-and-dark-toolbar-glass-is-visible-over-loaded-wallpaper");
    }
    Ok(())
}

async fn wallpaper(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<bool> {
    let Some(path) = std::env::var_os("AETHER_UI_TOOLBAR_WALLPAPER") else {
        return Ok(false);
    };
    let path = PathBuf::from(path);
    let values = [
        ("mode", json!("light")),
        ("enableGradient", json!(false)),
        ("enableLiquidGlass", json!(false)),
        ("colorPanelBg", serde_json::Value::Null),
        ("wallpaperEnabled", json!(true)),
        ("wallpaperBlur", json!(0)),
        (
            "wallpaperUrl",
            aether_core::Settings::local_path_value(&path).context("invalid wallpaper path")?,
        ),
    ];
    let original = inspect(handle, entity, cx, |this, _, _| {
        values
            .iter()
            .map(|(key, _)| {
                (
                    *key,
                    this.settings.values.get(*key).cloned().unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>()
    })?;
    wallpaper_panel::configure(handle, entity, &values, cx).await?;
    wait(handle, entity, cx, "toolbar wallpaper loaded", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    for mode in ["light", "dark"] {
        wallpaper_panel::configure(handle, entity, &[("mode", json!(mode))], cx).await?;
        ensure!(resident(cx)?.0 == 3 && resident(cx)?.1 > 0);
        polish::capture(handle, &format!("toolbar-wallpaper-{mode}"), cx)?;
        let glass = toolbar_image(handle, cx)?;
        let textures = resident(cx)?;
        polish::frames(handle, cx, 24).await?;
        ensure!(
            resident(cx)? == textures,
            "wallpaper toolbar textures changed during stable {mode} frames"
        );
        let registry = entity.update(cx, |this, cx| {
            let registry = this.assets.materials.clone();
            for entry in &mut this.assets.materials.packages {
                if let Some(style) = entry.package.contributes.material.style.as_mut() {
                    style.backdrop_refraction = false;
                }
            }
            cx.notify();
            registry
        });
        polish::frames(handle, cx, 24).await?;
        ensure!(resident(cx)? == (0, 0));
        polish::capture(handle, &format!("toolbar-wallpaper-{mode}-material"), cx)?;
        ensure!(
            glass != toolbar_image(handle, cx)?,
            "wallpaper toolbar glass is indistinguishable from the original material"
        );
        entity.update(cx, |this, cx| {
            this.assets.materials = registry;
            cx.notify();
        });
        polish::frames(handle, cx, 8).await?;
        check_order(handle, &ITEMS, cx)?;
    }
    wallpaper_panel::configure(handle, entity, &original, cx).await?;
    Ok(true)
}

fn toolbar_image(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<image::RgbaImage> {
    let bounds = settings_controls::bounds(handle, "file-toolbar")?;
    handle.update(cx, |_, window, cx| -> Result<_> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        Ok(image::imageops::crop_imm(
            &image,
            (f32::from(bounds.left()) * scale) as u32,
            (f32::from(bounds.top()) * scale) as u32,
            (f32::from(bounds.size.width) * scale) as u32,
            (f32::from(bounds.size.height) * scale) as u32,
        )
        .to_image())
    })?
}

async fn fallback(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 先让窗口静止；错误通知本身必须唤醒 UI，验收不能主动请求帧。
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    cx.update(|_| gpui_apple::backdrop_glass::simulate_device_error());
    cx.background_executor()
        .timer(Duration::from_millis(500))
        .await;
    eprintln!(
        "AETHER_TOOLBAR_WINDOW device-error={}",
        cx.update(|cx| cx.debug_state())
    );
    ensure!(
        resident(cx)? == (0, 0),
        "idle device error did not wake the window and release output textures"
    );
    let failed = toolbar_image(handle, cx)?;
    let original = entity.update(cx, |this, cx| {
        let original = this.assets.materials.clone();
        for entry in &mut this.assets.materials.packages {
            if let Some(style) = entry.package.contributes.material.style.as_mut() {
                style.backdrop_refraction = false;
            }
        }
        cx.notify();
        original
    });
    polish::frames(handle, cx, 24).await?;
    ensure!(
        failed == toolbar_image(handle, cx)?,
        "device fallback differs from original package material"
    );
    entity.update(cx, |this, cx| {
        this.assets.materials = original;
        cx.notify();
    });
    polish::frames(handle, cx, 8).await?;
    ensure!(
        resident(cx)?.0 == 3,
        "toolbar did not recover after material reactivation"
    );
    Ok(())
}
