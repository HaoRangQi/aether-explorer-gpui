use super::*;
use crate::views::glass::{WallpaperPhase, integration::Slot};

mod active_tab;
mod regression;

async fn prepare(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<PathBuf> {
    wait(handle, entity, cx, "glass product fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
        .map(PathBuf::from)
        .context("glass product capture directory is required")?;
    std::fs::create_dir_all(&directory)?;
    let wallpaper = directory.join("product-grid.png");
    image::RgbaImage::from_fn(512, 512, |x, y| {
        let line = x % 32 < 3 || y % 32 < 3 || (x + y) % 96 < 5;
        if line {
            image::Rgba([40, 65, 85, 255])
        } else if (x / 128 + y / 128) % 2 == 0 {
            image::Rgba([220, 185, 135, 255])
        } else {
            image::Rgba([95, 180, 185, 255])
        }
    })
    .save(&wallpaper)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.settings.set("mode", "light".into()).unwrap();
            this.settings
                .set("enableLiquidGlass", false.into())
                .unwrap();
            this.settings
                .set("liquidGlassSource", "wallpaper".into())
                .unwrap();
            this.settings.set("liquidGlassRange", 60.into()).unwrap();
            this.settings.set("transparency", 20.into()).unwrap();
            this.settings.set("wallpaperBlur", 0.into()).unwrap();
            this.settings
                .set(
                    "wallpaperUrl",
                    aether_core::Settings::local_path_value(&wallpaper).unwrap(),
                )
                .unwrap();
            this.apply_theme(cx);
            this.load_wallpaper(cx);
            window.refresh();
        });
    })?;
    let mut previous = None;
    let mut stable = 0;
    for _ in 0..80 {
        liquid_glass::native_frames(handle, cx, 1).await?;
        let palette = inspect(handle, entity, cx, |this, _, _| {
            this.assets
                .wallpaper_source()
                .map(|_| crate::theme::glass::Palette::current(this.dark))
        })?;
        if palette.is_some() && palette == previous {
            stable += 1;
        } else {
            stable = 0;
        }
        previous = palette;
        if stable == 4 {
            break;
        }
    }
    ensure!(
        stable == 4,
        "glass fixture theme and source did not stabilize"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.settings.set("enableLiquidGlass", true.into()).unwrap();
            window.refresh();
            cx.notify();
        });
    })?;
    Ok(directory)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = prepare(handle, entity, cx).await?;
    if let Ok(scene) = std::env::var("AETHER_GLASS_REGRESSION") {
        return regression::run(handle, entity, &scene, &directory, completed, cx).await;
    }
    if let Ok(mode) = std::env::var("AETHER_GLASS_LAYOUT_ONLY") {
        liquid_glass::native_frames(handle, cx, 3).await?;
        active_placement(handle, entity, cx)?;
        completed.push("liquid-glass-product-active-tab-actual-layout");
        if mode == "tear-off" {
            liquid_glass::native_key(handle, "cmd-t", cx).await?;
            let (detached, _) = active_tab::tear_off(handle, entity, cx).await?;
            detached.update(cx, |_, window, _| window.remove_window())?;
            completed.push("liquid-glass-product-tear-off-settings-assets-consistent");
            active_tab::ordinary_window_from_store(handle, entity, cx).await?;
            completed.push("liquid-glass-product-ordinary-new-window-loads-store");
        }
        return Ok(());
    }
    settle(handle, entity, cx).await?;
    let snapshot = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.snapshot()
    })?;
    ensure!(
        snapshot.frame_index(0).is_some(),
        "sidebar did not produce a real lens"
    );
    drop(snapshot);
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.assets.native_applied)?,
        "wallpaper and native backends overlapped"
    );
    capture(handle, "sidebar", &directory, cx)?;
    completed.push("liquid-glass-product-sidebar-visible-with-exclusive-wallpaper-source");
    sidebar_geometry(handle, entity, &directory, completed, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .snapshot()
            .frame_index(1)
            .is_some())?,
        "toolbar did not produce a real lens"
    );
    capture(handle, "toolbar", &directory, cx)?;
    completed.push("liquid-glass-product-toolbar-visible");
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.memory_usage().attempts
    })?;
    liquid_glass::native_click(handle, ("view", 1usize), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode())? == ViewMode::Grid,
        "toolbar lens blocked the grid view control"
    );
    liquid_glass::native_click(handle, ("view", 0usize), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode())? == ViewMode::List,
        "toolbar lens blocked the list view control"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.error =
                Some("Glass fixture: the error and status keep their original panel.".into());
            window.refresh();
            cx.notify();
        });
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    capture(handle, "toolbar-error-status", &directory, cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.error = None;
            window.refresh();
            cx.notify();
        });
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .memory_usage()
            .attempts)?
            == before,
        "view mode or an error rebuilt static toolbar glass"
    );
    completed.push("liquid-glass-product-toolbar-controls-and-opaque-reading-panel");
    active_tab::run(handle, entity, &directory, completed, cx).await?;
    completed.push("liquid-glass-product-complete");
    Ok(())
}

fn active_placement(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<(u64, Bounds<Pixels>, Bounds<Pixels>)> {
    let (active, placement) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.assets.glass_ui.placement(Slot::ActiveTab),
        )
    })?;
    let placement = placement.context("active tab did not register its real inner background")?;
    ensure!(
        placement.0 == active,
        "active lens lost the stable tab identity"
    );
    ensure!(
        placement.1.size.height == px(34.),
        "active lens used the outer 48px drag bounds"
    );
    let foregrounds = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass_ui.tab_foregrounds()
    })?;
    ensure!(
        foregrounds.iter().all(|p| p.is_some_and(|p| p.0 == active)),
        "active foregrounds were not registered for the current stable tab: {foregrounds:?}"
    );
    Ok(placement)
}

async fn sidebar_geometry(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    directory: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.memory_usage().attempts
    })?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: point(px(110.), px(300.)),
                delta: ScrollDelta::Pixels(point(px(0.), px(-120.))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            }),
            cx,
        );
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .memory_usage()
            .attempts)?
            == before,
        "ordinary sidebar scrolling rebuilt static glass"
    );
    liquid_glass::native_click(handle, ("sidebar-section", 1usize), cx).await?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .memory_usage()
            .attempts)?
            == before,
        "category expansion changed the outer sidebar lens"
    );
    capture(handle, "sidebar-expanded", directory, cx)?;
    liquid_glass::native_click(handle, ("sidebar-section", 1usize), cx).await?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .memory_usage()
            .attempts)?
            == before,
        "category collapse changed the outer sidebar lens"
    );
    liquid_glass::native_click(handle, "toggle-sidebar", cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .snapshot()
            .request()
            .is_some_and(|request| request.slots[0].is_none()))?,
        "hidden sidebar left an active slot"
    );
    capture(handle, "sidebar-hidden", directory, cx)?;
    liquid_glass::native_click(handle, "toggle-sidebar", cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass
            .snapshot()
            .frame_index(0)
            .is_some())?,
        "restored sidebar lens is absent"
    );
    for (width, height) in [(900.0, 600.0), (1200.0, 800.0)] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        liquid_glass::native_frames(handle, cx, 1).await?;
        capture(
            handle,
            &format!("sidebar-resize-first-{width}"),
            directory,
            cx,
        )?;
        settle(handle, entity, cx).await?;
        let dimensions = inspect(handle, entity, cx, |this, _, _| {
            let snapshot = this.assets.glass.snapshot();
            let request = snapshot.request().unwrap();
            (
                request.backdrop.width,
                request.backdrop.height,
                request.slots[0].unwrap().bounds,
            )
        })?;
        ensure!(
            dimensions.0 == width as f64 && dimensions.1 == height as f64,
            "glass viewport did not follow resize: {dimensions:?}"
        );
        ensure!(
            dimensions.2.origin.x + dimensions.2.size.x <= width as f64
                && dimensions.2.origin.y + dimensions.2.size.y <= height as f64,
            "sidebar lens escaped resized viewport"
        );
        capture(handle, &format!("sidebar-resized-{width}"), directory, cx)?;
    }
    liquid_glass::native_key(handle, "cmd-l", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.path_editing)?,
        "glass decoration blocked the path shortcut"
    );
    liquid_glass::native_key(handle, "escape", cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.path_editing)?,
        "glass decoration blocked Escape"
    );
    completed.push("liquid-glass-product-sidebar-scroll-collapse-toggle-resize-and-path-focus");
    Ok(())
}

async fn settle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for _ in 0..160 {
        liquid_glass::native_frames(handle, cx, 1).await?;
        let phase = inspect(handle, entity, cx, |this, _, _| this.assets.glass.phase())?;
        if phase == WallpaperPhase::Visible {
            return Ok(());
        }
        ensure!(
            !matches!(
                phase,
                WallpaperPhase::ImageFailed
                    | WallpaperPhase::OverBudget
                    | WallpaperPhase::Readability
            ),
            "glass product pipeline fell back: {phase:?}"
        );
    }
    anyhow::bail!("glass product never reached Visible")
}

fn capture(handle: AnyWindowHandle, name: &str, directory: &Path, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, _| {
        window
            .render_to_image()?
            .save(directory.join(format!("scene-glass-product-{name}.png")))?;
        Ok(())
    })?
}
