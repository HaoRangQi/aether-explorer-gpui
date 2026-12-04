use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    scene: &str,
    directory: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    settle(handle, entity, cx).await?;
    let (root, store, settings) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.local_directory(),
            this.services.store.clone(),
            this.settings.clone(),
        )
    })?;
    let root = root.context("glass regression requires a local fixture")?;
    // 普通新窗保留 Store 入口，因此显式保存隔离 fixture，使其同样实际启用玻璃。
    let saved = store.save_settings(&settings, settings.revision)?;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, _| this.settings = saved)
    })?;
    let marker = match scene {
        "theme-sidebar" => {
            theme_sidebar::run(handle, entity, completed, cx).await?;
            "liquid-glass-product-regression-theme-sidebar"
        }
        "zoom" => {
            zoom::run(handle, entity, &root, completed, cx).await?;
            "liquid-glass-product-regression-zoom"
        }
        "dual-pane" => {
            dual_pane::run(handle, entity, &root, completed, cx).await?;
            "liquid-glass-product-regression-dual-pane"
        }
        "tab-windows" => {
            tab_windows::run(handle, entity, &root, completed, cx).await?;
            "liquid-glass-product-regression-tab-windows"
        }
        "directory-gestures" => {
            directory_gestures::run(handle, entity, &root, completed, cx).await?;
            "liquid-glass-product-regression-directory-gestures"
        }
        _ => anyhow::bail!("unknown glass regression: {scene}"),
    };
    let windows = tab_windows::windows(cx);
    ensure!(
        !windows.is_empty(),
        "glass regression left no product windows"
    );
    for (index, (handle, entity)) in windows.into_iter().enumerate() {
        handle.update(cx, |_, window, _| {
            window.activate_window();
            window.refresh();
        })?;
        liquid_glass::native_frames(handle, cx, 3).await?;
        settle(handle, &entity, cx).await?;
        inspect(handle, &entity, cx, |this, _, _| -> Result<()> {
            ensure!(
                this.wallpaper_glass_mode(),
                "legacy regression disabled wallpaper glass"
            );
            ensure!(
                !this.assets.native_applied,
                "legacy regression overlapped native and wallpaper backends"
            );
            let snapshot = this.assets.glass.snapshot();
            for (i, slot) in [Slot::Sidebar, Slot::Toolbar, Slot::ActiveTab]
                .into_iter()
                .enumerate()
            {
                let present = this
                    .assets
                    .glass_ui
                    .placement(slot)
                    .is_some_and(|p| p.2.size.width > px(0.) && p.2.size.height > px(0.));
                ensure!(
                    snapshot.frame_index(i).is_some() == present,
                    "{scene} slot {i} no longer matches its real layout"
                );
                if present {
                    let minima = snapshot
                        .min_contrasts(i)
                        .context("visible regression slot has no final contrast record")?;
                    ensure!(
                        minima.iter().flatten().all(|c| *c >= 4.5),
                        "{scene} slot {i} is unreadable: {minima:?}"
                    );
                }
            }
            Ok(())
        })??;
        capture(
            handle,
            &format!("regression-{scene}-{index}"),
            directory,
            cx,
        )?;
    }
    completed.push(marker);
    Ok(())
}
