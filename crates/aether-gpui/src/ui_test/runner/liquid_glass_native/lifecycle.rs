use super::*;

pub(super) async fn updates(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    active: &NativeSnapshot,
    directory: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.set_setting("transparency", 35.into(), cx);
            window.refresh();
        })
    })?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    let opacity = snapshot(handle, entity, cx)?;
    preserved(active, &opacity)?;
    ensure!(
        opacity.effect == active.effect && applied(handle, entity, cx)?,
        "opacity recreated native effect: {opacity:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| (this
            .workspace_background()
            .a
            - 0.35)
            .abs()
            < 0.001)?,
        "native opacity did not update GPUI alpha"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.set_setting("mode", "dark".into(), cx);
            window.refresh();
        })
    })?;
    liquid_glass::native_frames(handle, cx, 12).await?;
    let dark = snapshot(handle, entity, cx)?;
    ensure!(
        dark.effect == active.effect,
        "appearance recreated native effect"
    );
    preserved(active, &dark)?;
    capture(handle, "on-dark", directory, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1020.), px(700.))))?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    let resized = snapshot(handle, entity, cx)?;
    ensure!(
        resized.effect == active.effect && resized.effect_frame == Some(resized.content_frame),
        "native sibling did not track content resize: {resized:?}"
    );
    preserved(active, &resized)?;
    evidence(
        "updates",
        json!({"opacity":opacity,"dark":dark,"resized":resized}),
    )?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    settings(handle, entity, true, "native", cx)?;
    liquid_glass::native_frames(handle, cx, 12).await?;
    completed.push("liquid-glass-native-opacity-appearance-resize-preserve-identity");
    Ok(())
}

pub(super) async fn failures(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for failure in [FailurePoint::Appearance, FailurePoint::Attach] {
        let before = snapshot(handle, entity, cx)?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.assets.native_fail_next(failure);
                this.assets.native_revision = None;
                this.update_window_effects(window, cx);
            })
        })?;
        let failed = snapshot(handle, entity, cx)?;
        ensure!(
            !applied(handle, entity, cx)?
                && failed.opaque
                && failed.background_restored
                && failed.effect.is_none(),
            "native apply {failure:?} retained stale applied/transparent state: {failed:?}"
        );
        preserved(&before, &failed)?;
        evidence(
            &format!("failure-{failure:?}"),
            json!({"before":before,"failed":failed,"applied":false}),
        )?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.assets.native_revision = None;
                this.update_window_effects(window, cx);
                window.refresh();
            })
        })?;
        liquid_glass::native_frames(handle, cx, 3).await?;
        ensure!(
            applied(handle, entity, cx)?,
            "native failed to recover after {failure:?}"
        );
    }
    completed.push("liquid-glass-native-error-and-attach-failure-restore-and-recover");
    Ok(())
}

pub(super) async fn restore(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    original: &NativeSnapshot,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (enabled, source) in [(false, "native"), (true, "wallpaper")] {
        settings(handle, entity, true, "native", cx)?;
        liquid_glass::native_frames(handle, cx, 3).await?;
        settings(handle, entity, enabled, source, cx)?;
        liquid_glass::native_frames(handle, cx, 3).await?;
        let restored = snapshot(handle, entity, cx)?;
        ensure!(
            restored.opaque == original.original_opaque
                && restored.background_restored
                && restored.effect.is_none()
                && !applied(handle, entity, cx)?,
            "native to {source}/{enabled} lost original window background: {restored:?}"
        );
        preserved(original, &restored)?;
        evidence(
            &format!("restore-{source}"),
            json!({"restored":restored,"applied":false}),
        )?;
    }
    completed.push("liquid-glass-native-source-switch-restores-final-window");
    Ok(())
}

pub(super) async fn drop_owner(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    original: &NativeSnapshot,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    settings(handle, entity, true, "native", cx)?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    let probe = inspect(handle, entity, cx, |this, _, _| {
        this.assets.native_observer()
    })?;
    let before = probe.snapshot();
    ensure!(
        before.delivery_count > 0 && before.all_main_thread && !before.capture_released,
        "production observer never delivered: {before:?}"
    );
    let dropped = handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, _| {
            this.assets.native_drop_owner();
            unsafe { testing::window_state(crate::views::tabs::ns_view(window).unwrap()) }
        })
    })??;
    ensure!(
        dropped.opaque == original.original_opaque
            && dropped.background == original.original_background
            && dropped.content == original.content,
        "WindowEffects Drop failed to restore native window: {dropped:?}"
    );
    ensure!(
        probe.snapshot().capture_released,
        "observer callback retained its capture after Drop"
    );
    testing::post_accessibility_notification();
    let background = testing::post_accessibility_notification_background();
    liquid_glass::native_frames(handle, cx, 3).await?;
    ensure!(
        background.is_finished(),
        "background notification did not finish after Drop"
    );
    background
        .join()
        .map_err(|_| anyhow::anyhow!("background notification panicked"))?;
    ensure!(
        probe.snapshot().delivery_count == before.delivery_count,
        "removed observer received another notification"
    );
    evidence(
        "drop",
        json!({"before":before,"after":probe.snapshot(),"window_after_drop":dropped}),
    )?;
    settings(handle, entity, false, "native", cx)?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    completed.push("liquid-glass-native-drop-removes-observer-capture-and-restores-window");
    Ok(())
}
