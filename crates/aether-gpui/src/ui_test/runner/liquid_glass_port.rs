//! 当前分支壁纸玻璃的真实窗口验收；使用隔离 profile 和平台帧回调。
use super::*;
use crate::views::glass::{GlassBackend, GlassReason, WallpaperPhase};
use crate::views::glass::{
    integration::Slot,
    pipeline::SNAPSHOT_OVERHEAD,
    surface::{OwnerLedger, TextureGroup, rgba_to_bgra},
};
use std::{cell::Cell, rc::Rc};

async fn frame(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    let tick = Rc::new(Cell::new(false));
    let observed = tick.clone();
    handle.update(cx, |_, window, _| {
        window.on_next_frame(move |_, _| observed.set(true));
    })?;
    for _ in 0..100 {
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
        if tick.get() {
            return Ok(());
        }
    }
    anyhow::bail!("platform frame callback did not arrive")
}

pub(in crate::ui_test) async fn settle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut stable = 0;
    loop {
        if crate::ui_test::offscreen_materials() {
            polish::frames(handle, cx, 1).await?;
        } else {
            frame(handle, cx).await?;
        }
        let (phase, reason, current) = inspect(handle, entity, cx, |this, _, _| {
            (
                this.assets.glass.phase(),
                this.glass_decision().reason,
                this.assets
                    .glass_ui
                    .snapshot_is_current(&this.assets.glass.snapshot()),
            )
        })?;
        if phase == WallpaperPhase::Visible && reason.is_none() && current {
            stable += 1;
            // Visible 来自 deferred paint feedback；等下一真实帧更新状态文案。
            if stable >= 2 {
                return Ok(());
            }
        } else {
            stable = 0;
        }
        ensure!(
            !matches!(
                reason,
                Some(
                    GlassReason::ImageFailed
                        | GlassReason::OverBudget
                        | GlassReason::Readability
                        | GlassReason::ReduceTransparency
                        | GlassReason::IncreaseContrast
                )
            ),
            "glass fell back: {phase:?}/{reason:?}"
        );
        ensure!(
            Instant::now() < deadline,
            "glass did not become visible: {phase:?}/{reason:?}; service_failed={}, wallpaper_loaded={}",
            entity.read_with(cx, |this, _| this.assets.glass_ui.service_failed),
            entity.read_with(cx, |this, _| this.assets.wallpaper.is_some())
        );
    }
}

fn configure(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    key: &str,
    value: serde_json::Value,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.set_setting(key, value, cx));
        window.refresh();
    })
}

fn capture(handle: AnyWindowHandle, directory: &Path, name: &str, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, _| -> Result<()> {
        window
            .render_to_image()?
            .save(directory.join(format!("{name}.png")))?;
        Ok(())
    })?
}

async fn cleared(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        frame(handle, cx).await?;
        let (cpu, gpu) = inspect(handle, entity, cx, |this, _, _| {
            (
                this.assets.glass.memory_usage().bytes,
                this.assets.glass.texture_residency(),
            )
        })?;
        // 窗口状态保留固定账本开销；图像、缓存和纹理必须全部退休。
        if cpu == SNAPSHOT_OVERHEAD && gpu.textures == 0 && gpu.bytes == 0 {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "glass resources did not retire: cpu={cpu}, gpu={gpu:?}"
        );
    }
}

pub(super) fn verify_surfaces(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let snapshot = this.assets.glass.snapshot();
            let active = this.tab().id;
            let placement = this.assets.glass_ui.placement(Slot::ActiveTab);
            let auto_contrast = this.settings.bool("liquidGlassAutoContrast");
            (0..3).all(|slot| {
                snapshot.frame_index(slot).is_some()
                    && snapshot.min_contrasts(slot).is_some_and(|values| {
                        (!auto_contrast || values.iter().any(Option::is_some))
                            && values.iter().flatten().all(|v| *v >= 4.5)
                    })
            }) && placement.is_some_and(|p| p.0 == active && p.1.size.height == px(34.))
                && this
                    .assets
                    .glass_ui
                    .tab_foregrounds()
                    .iter()
                    .all(|p| p.is_some_and(|p| p.0 == active))
                && !this.assets.native_applied
                && this.glass_decision().effective == GlassBackend::WallpaperLens
        })?,
        "real surfaces, clipping, foreground contrast or source exclusivity failed: {:?}",
        inspect(handle, entity, cx, |this, window, cx| {
            let snapshot = this.assets.glass.snapshot();
            (
                this.page,
                this.active_tab,
                this.tab_drag_diagnostics(cx),
                window.is_window_active(),
                (0..3)
                    .map(|slot| (snapshot.frame_index(slot), snapshot.min_contrasts(slot)))
                    .collect::<Vec<_>>(),
                this.assets.glass_ui.placement(Slot::ActiveTab),
                this.assets.glass_ui.tab_foregrounds(),
                snapshot.request().cloned(),
            )
        })?
    );
    handle.update(cx, |_, window, _| -> Result<()> {
        let ledger = OwnerLedger::default();
        let frames = vec![
            rgba_to_bgra(1, 1, vec![255; 4])?,
            rgba_to_bgra(1, 1, vec![255; 4])?,
        ];
        ensure!(
            TextureGroup::create_injected(window, &frames, ledger.clone(), 1).is_err(),
            "texture failure injection failed"
        );
        let residency = ledger.get();
        ensure!(
            residency.created == 1
                && residency.removed == 1
                && residency.bytes == 0
                && residency.textures == 0,
            "partial upload leaked"
        );
        Ok(())
    })?
}

pub(super) fn grid_wallpaper(directory: &Path) -> Result<serde_json::Value> {
    let wallpaper = directory.join("wallpaper-grid.png");
    image::RgbaImage::from_fn(512, 512, |x, y| {
        image::Rgba(if x % 32 < 3 || y % 32 < 3 {
            [40, 65, 85, 255]
        } else if (x / 128 + y / 128) % 2 == 0 {
            [220, 185, 135, 255]
        } else {
            [95, 180, 185, 255]
        })
    })
    .save(&wallpaper)?;
    Ok(aether_core::Settings::local_path_value(&wallpaper)?)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "glass fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    material_plugins::install_fixture(handle, entity, cx).await?;
    let directory = PathBuf::from(
        std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR").context("capture directory required")?,
    );
    std::fs::create_dir_all(&directory)?;
    for (key, value) in [
        ("mode", json!("light")),
        ("liquidGlassSource", json!("wallpaper")),
        ("liquidGlassRange", json!(60)),
        ("transparency", json!(20)),
        ("wallpaperBlur", json!(0)),
        ("wallpaperUrl", grid_wallpaper(&directory)?),
        ("enableLiquidGlass", json!(true)),
    ] {
        configure(handle, entity, key, value, cx)?;
    }
    settle(handle, entity, cx).await?;
    verify_surfaces(handle, entity, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let snapshot = this.assets.glass.snapshot();
            (0..3).all(|slot| snapshot.frame_index(slot).is_some())
                && !this.assets.native_applied
                && this.glass_decision().effective == GlassBackend::WallpaperLens
        })?,
        "all three navigation surfaces must use wallpaper exclusively"
    );
    capture(handle, &directory, "glass-light", cx)?;
    completed.push("real-wallpaper-refraction-sidebar-toolbar-active-tab");
    for range in [0, 100] {
        configure(handle, entity, "liquidGlassRange", json!(range), cx)?;
        settle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .assets
                .glass
                .snapshot()
                .request()
                .is_some_and(|r| r
                    .slots
                    .iter()
                    .flatten()
                    .all(|s| s.range == range as f64 / 100.)))?,
            "saved range did not reach optics"
        );
        capture(handle, &directory, &format!("glass-range-{range}"), cx)?;
    }
    configure(handle, entity, "mode", json!("dark"), cx)?;
    settle(handle, entity, cx).await?;
    capture(handle, &directory, "glass-dark", cx)?;
    for (width, height) in [(900., 600.), (1200., 800.)] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            frame(handle, cx).await?;
            let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
            if (f32::from(viewport.width) - width).abs() <= 1.0
                && (f32::from(viewport.height) - height).abs() <= 1.0
            {
                break;
            }
            ensure!(
                Instant::now() < deadline,
                "native resize did not arrive: {viewport:?}"
            );
        }
        settle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, window, _| this
                .assets
                .glass
                .snapshot()
                .request()
                .is_some_and(|r| r.backdrop.width
                    == f32::from(window.viewport_size().width) as f64
                    && r.backdrop.height
                        == f32::from(window.viewport_size().height) as f64))?,
            "resize retained stale glass geometry"
        );
    }
    completed.push("range-extremes-theme-and-window-resize-rebuild-current-cohort");
    let attempts = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.memory_usage().attempts
    })?;
    for _ in 0..5 {
        frame(handle, cx).await?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .memory_usage()
            .attempts
            == attempts)?,
        "idle frames rebuilt glass"
    );
    click(handle, "toggle-sidebar", cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .snapshot()
            .request()
            .is_some_and(|r| r.slots[0].is_none()))?,
        "hidden sidebar kept its lens"
    );
    click(handle, "toggle-sidebar", cx)?;
    settle(handle, entity, cx).await?;
    key(handle, "cmd-l", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.path_editing)?,
        "glass blocked path input"
    );
    key(handle, "escape", cx)?;
    completed.push("idle-reuse-sidebar-toggle-and-path-input");
    let location = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().location.clone()
    })?;
    let aether_core::Location::Local(root) = location else {
        anyhow::bail!("glass transfer fixture is not local")
    };
    configure(handle, entity, "enableMultiWindow", json!(true), cx)?;
    wait(
        handle,
        entity,
        cx,
        "glass settings saved before transfer",
        |this| !this.settings_saving && !this.settings_dirty,
    )
    .await?;
    key(handle, "cmd-t", cx)?;
    go(handle, entity, &root, cx).await?;
    key(handle, "cmd-alt-shift-n", cx)?;
    let (detached, detached_entity) = tab_windows::windows(cx)
        .into_iter()
        .find(|(other, _)| other.window_id() != handle.window_id())
        .context("glass tab did not detach")?;
    settle(detached, &detached_entity, cx).await?;
    verify_surfaces(detached, &detached_entity, cx)?;
    ensure!(
        inspect(detached, &detached_entity, cx, |this, _, _| this
            .settings
            .liquid_glass_source()
            == "wallpaper"
            && this.settings.liquid_glass_range() == 100
            && this.settings.number("transparency") == 20.
            && this.dark)?,
        "detached window lost the inherited glass settings"
    );
    capture(detached, &directory, "glass-detached", cx)?;
    let (cpu, gpu) = inspect(detached, &detached_entity, cx, |this, _, _| {
        this.assets.glass.resource_watch()
    })?;
    detached.update(cx, |_, window, _| window.remove_window())?;
    drop(detached_entity);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        frame(handle, cx).await?;
        let residency = gpu.get();
        if cpu.usage().bytes == 0 && residency.textures == 0 && residency.bytes == 0 {
            ensure!(
                residency.created == residency.removed,
                "window close leaked textures"
            );
            break;
        }
        ensure!(
            Instant::now() < deadline,
            "closed glass window retained CPU/GPU resources"
        );
    }
    settle(handle, entity, cx).await?;
    verify_surfaces(handle, entity, cx)?;
    completed.push("detached-window-inherits-glass-settings-and-retires-its-own-textures");
    click(handle, "settings", cx)?;
    category_settings::reveal_setting(handle, 0, "settings-glass-source-native", cx)?;
    click(handle, "settings-glass-source-native", cx)?;
    frame(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .liquid_glass_source()
            == "native")?,
        "native source control failed"
    );
    click(handle, "settings-glass-source-wallpaper", cx)?;
    settle(handle, entity, cx).await?;
    wait(handle, entity, cx, "source control saved", |this| {
        !this.settings_saving && !this.settings_dirty
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_none())?,
        "glass interaction left a product error"
    );
    capture(handle, &directory, "glass-settings", cx)?;
    completed.push("source-controls-use-production-settings");
    configure(handle, entity, "enableLiquidGlass", json!(false), cx)?;
    cleared(handle, entity, cx).await?;
    capture(handle, &directory, "glass-off", cx)?;
    completed.push("disable-retires-image-reservations-and-gpu-textures-keeps-64kib-state");
    configure(handle, entity, "enableLiquidGlass", json!(true), cx)?;
    configure(handle, entity, "wallpaperUrl", json!(""), cx)?;
    frame(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .glass_decision()
            .reason
            == Some(GlassReason::MissingWallpaper))?,
        "missing wallpaper did not fall back"
    );
    configure(
        handle,
        entity,
        "wallpaperUrl",
        aether_core::Settings::local_path_value(&directory.join("missing.png"))?,
        cx,
    )?;
    wait(handle, entity, cx, "failed wallpaper", |this| {
        this.glass_decision().reason == Some(GlassReason::ImageFailed)
    })
    .await?;
    cleared(handle, entity, cx).await?;
    completed.push("missing-and-unreadable-wallpapers-show-actionable-solid-fallback");
    Ok(())
}
