use super::*;
use crate::ui_test::runner::liquid_glass::native_tab_drag as drag;

fn tab_bounds(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: u64,
    cx: &mut AsyncApp,
) -> Result<Bounds<Pixels>> {
    inspect(handle, entity, cx, |this, _, _| {
        this.tab_ui
            .bounds
            .borrow()
            .iter()
            .find(|(key, _)| *key == id)
            .map(|(_, bounds)| *bounds)
    })?
    .context("tab has no native layout")
}

fn visible(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<u64> {
    let placement = active_placement(handle, entity, cx)?;
    inspect(handle, entity, cx, |this, _, _| -> Result<()> {
        let snapshot = this.assets.glass.snapshot();
        ensure!(
            snapshot.frame_index(2).is_some(),
            "active tab did not produce a real lens"
        );
        let minima = snapshot
            .min_contrasts(2)
            .context("active tab has no final contrast record")?;
        ensure!(
            minima.iter().flatten().all(|minimum| *minimum >= 4.5),
            "active tab text is unreadable: {minima:?}"
        );
        let bounds = snapshot.request().unwrap().slots[2].unwrap().bounds;
        ensure!(
            bounds.origin.x == f32::from(placement.1.origin.x) as f64
                && bounds.size.x == f32::from(placement.1.size.width) as f64,
            "active lens changed the original logical texture rect"
        );
        Ok(())
    })??;
    Ok(placement.0)
}

pub(super) async fn tear_off(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<(AnyWindowHandle, Entity<Explorer>)> {
    let (id, dark, source) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.dark,
            this.assets
                .wallpaper_source()
                .map(|source| source.path().to_path_buf()),
        )
    })?;
    let source = source.context("source window has no fixture wallpaper")?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len())? > 1,
        "tear-off fixture needs a remaining source tab"
    );
    let from = tab_bounds(handle, entity, id, cx)?.center();
    let width = handle.update(cx, |_, window, _| window.viewport_size().width)?;
    drag(handle, from, point(width + px(120.), px(220.)), true, cx).await?;
    let diagnostics = inspect(handle, entity, cx, |this, _, cx| {
        format!(
            "{}; can_transfer={}; ids={:?}; error={:?}",
            this.tab_drag_diagnostics(cx),
            this.can_transfer_tabs(),
            this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(),
            this.error
        )
    })?;
    let (detached, detached_entity) = tab_windows::windows(cx)
        .into_iter()
        .find(|(candidate, state)| {
            candidate.window_id() != handle.window_id()
                && state.read_with(cx, |this, _| this.tabs.iter().any(|tab| tab.id == id))
        })
        .with_context(|| format!("tear-off did not create the new tab window: {diagnostics}"))?;
    let mut ready = false;
    for _ in 0..40 {
        liquid_glass::native_frames(detached, cx, 1).await?;
        ready = inspect(detached, &detached_entity, cx, |this, _, _| {
            this.dark == dark
                && this
                    .assets
                    .wallpaper_source()
                    .is_some_and(|actual| actual.path() == source)
        })?;
        if ready {
            break;
        }
    }
    let actual = inspect(detached, &detached_entity, cx, |this, _, _| {
        (
            this.settings.revision,
            this.settings.string("mode").to_owned(),
            this.settings.string("wallpaperUrl").to_owned(),
            this.dark,
            this.assets
                .wallpaper_source()
                .map(|source| source.path().to_path_buf()),
        )
    })?;
    ensure!(
        ready,
        "tear-off copied runtime settings without consuming their theme and wallpaper assets: expected dark={dark} source={source:?}; actual={actual:?}"
    );
    ensure!(
        active_placement(detached, &detached_entity, cx)?.0 == id,
        "tear-off replaced the stable tab ID"
    );
    Ok((detached, detached_entity))
}

pub(super) async fn ordinary_window_from_store(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let expected = services.store.load_settings()?;
    let expected_dark = match expected.string("mode") {
        "dark" => true,
        "light" => false,
        _ => aether_platform_macos::appearance::system_appearance()?.dark,
    };
    let (ordinary, state) =
        cx.update(|cx| crate::app::create_window(services, paths, location, None, true, cx))?;
    let mut ready = false;
    for _ in 0..80 {
        liquid_glass::native_frames(ordinary, cx, 1).await?;
        ready = inspect(ordinary, &state, cx, |this, _, _| {
            this.settings.revision == expected.revision
                && this.settings.values == expected.values
                && this.dark == expected_dark
        })?;
        if ready {
            break;
        }
    }
    ensure!(
        ready,
        "ordinary new window stopped loading its settings from Store"
    );
    ordinary.update(cx, |_, window, _| window.remove_window())?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    directory: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let original = visible(handle, entity, cx)?;
    eprintln!(
        "AETHER_GLASS_ACTIVE_FOREGROUNDS {:?}",
        inspect(handle, entity, cx, |this, _, _| this
            .assets
            .glass_ui
            .tab_foregrounds())?
    );
    capture(handle, "active-tab", directory, cx)?;
    completed.push("liquid-glass-product-active-tab-visible-with-final-contrast");
    liquid_glass::native_key(handle, "cmd-t", cx).await?;
    settle(handle, entity, cx).await?;
    let created = visible(handle, entity, cx)?;
    ensure!(
        created != original,
        "new tab did not replace the active slot identity"
    );
    liquid_glass::native_click(handle, ("tab", 0usize), cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        visible(handle, entity, cx)? == original,
        "tab click retained the old lens ID"
    );
    liquid_glass::native_click(handle, ("close-tab", created), cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        visible(handle, entity, cx)? == original,
        "closing a tab retained its lens"
    );
    completed.push("liquid-glass-product-active-tab-switch-create-close-stable-identity");

    liquid_glass::native_key(handle, "cmd-t", cx).await?;
    settle(handle, entity, cx).await?;
    let active = visible(handle, entity, cx)?;
    let from = tab_bounds(handle, entity, active, cx)?.center();
    drag(handle, from, point(px(1320.), px(220.)), false, cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.glass_ui.placement(Slot::ActiveTab).is_none()
                && this
                    .assets
                    .glass
                    .snapshot()
                    .request()
                    .is_some_and(|request| request.slots[2].is_none())
        })?,
        "dragged active tab kept a live lens instead of its original Material"
    );
    capture(handle, "active-tab-drag-material", directory, cx)?;
    liquid_glass::native_key(handle, "escape", cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        visible(handle, entity, cx)? == active,
        "Escape did not restore the active lens"
    );
    let from = tab_bounds(handle, entity, active, cx)?.center();
    let to = tab_bounds(handle, entity, original, cx)?.center() - point(px(70.), px(0.));
    drag(handle, from, to, true, cx).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .map(|tab| tab.id)
            .collect::<Vec<_>>())?
            == vec![active, original],
        "same-window reorder changed the tab order"
    );
    ensure!(
        visible(handle, entity, cx)? == active,
        "reorder changed the active lens identity"
    );
    completed.push("liquid-glass-product-active-tab-drag-material-cancel-and-reorder");

    for _ in 0..6 {
        liquid_glass::native_key(handle, "cmd-t", cx).await?;
    }
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.tab_ui.scroll.set_offset(Point::default());
            window.refresh();
            cx.notify();
        });
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    liquid_glass::native_click(handle, ("tab", 0usize), cx).await?;
    let strip = inspect(handle, entity, cx, |this, _, _| *this.tab_ui.strip.borrow())?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: strip.center(),
                delta: ScrollDelta::Pixels(point(px(-55.25), px(0.))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            }),
            cx,
        );
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    settle(handle, entity, cx).await?;
    visible(handle, entity, cx)?;
    let (_, bounds, mask) = active_placement(handle, entity, cx)?;
    ensure!(
        bounds.left() < mask.left() && mask.size.width < bounds.size.width,
        "active tab was not partly clipped by horizontal scroll: {bounds:?}/{mask:?}"
    );
    ensure!(
        mask.left() >= strip.left() && mask.right() <= strip.right(),
        "active lens escaped the exact strip mask"
    );
    capture(handle, "active-tab-partial-scroll", directory, cx)?;
    let with_active = inspect(handle, entity, cx, |this, _, _| {
        this.assets.glass.texture_residency().textures
    })?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.tab_ui
                .scroll
                .set_offset(point(-bounds.size.width - px(24.), px(0.)));
            window.refresh();
            cx.notify();
        });
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.glass.snapshot().frame_index(2).is_none()
                && this.assets.glass.texture_residency().textures < with_active
        })?,
        "fully clipped active tab retained its texture"
    );
    completed.push("liquid-glass-product-active-tab-exact-scroll-mask-and-absence-retirement");

    while inspect(handle, entity, cx, |this, _, _| this.tabs.len())? > 2 {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.activate_tab(this.tabs.len() - 1, window, cx);
            });
        })?;
        liquid_glass::native_key(handle, "cmd-w", cx).await?;
    }
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.tab_ui.scroll.set_offset(Point::default());
            window.refresh();
            cx.notify();
        });
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    liquid_glass::native_click(handle, ("tab", 0usize), cx).await?;
    settle(handle, entity, cx).await?;
    let (detached, detached_entity) = tear_off(handle, entity, cx).await?;
    settle(detached, &detached_entity, cx).await?;
    ensure!(
        visible(detached, &detached_entity, cx)? == active,
        "detached window lost the active lens"
    );
    capture(detached, "active-tab-detached", directory, cx)?;
    detached.update(cx, |_, window, _| window.remove_window())?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    settle(handle, entity, cx).await?;
    ensure!(
        visible(handle, entity, cx)? == original,
        "source window did not retain its own active lens"
    );
    completed.push("liquid-glass-product-active-tab-tear-off-and-source-window-isolation");
    Ok(())
}
