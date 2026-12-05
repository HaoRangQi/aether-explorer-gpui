use super::*;
use crate::views::glass::{GlassBackend, GlassReason};

async fn change(
    handle: AnyWindowHandle,
    system: SystemAppearance,
    background: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    testing::set_system_override(Some(system));
    if background {
        let post = testing::post_accessibility_notification_background();
        liquid_glass::native_frames(handle, cx, 4).await?;
        ensure!(
            post.is_finished(),
            "background NSWorkspace notification did not finish"
        );
        post.join()
            .map_err(|_| anyhow::anyhow!("background notification panicked"))?;
    } else {
        testing::post_accessibility_notification();
        liquid_glass::native_frames(handle, cx, 4).await?;
    }
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    mut system: SystemAppearance,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (services, paths, location, initial) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
            this.settings.clone(),
        )
    })?;
    let (other, other_entity) = cx.update(|cx| {
        crate::app::create_window_with_settings(
            services,
            paths,
            location,
            None,
            true,
            Some(initial),
            cx,
        )
    })?;
    liquid_glass::native_frames(other, cx, 3).await?;
    let before = snapshot(handle, entity, cx)?;
    let probe = inspect(handle, entity, cx, |this, _, _| {
        this.assets.native_observer()
    })?;
    let deliveries = probe.snapshot().delivery_count;
    system.reduce_transparency = true;
    change(handle, system, false, cx).await?;
    for (handle, entity) in [(handle, entity), (other, &other_entity)] {
        let reduced = snapshot(handle, entity, cx)?;
        ensure!(
            !applied(handle, entity, cx)?
                && reduced.opaque
                && reduced.background_restored
                && reduced.effect.is_none(),
            "unchanged settings ignored Reduce Transparency: {reduced:?}"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .settings
                .bool("enableLiquidGlass")
                && this.settings.liquid_glass_source() == "native"
                && this.glass_decision().reason
                    == Some(GlassReason::ReduceTransparency))?,
            "system preference changed user intent or unified decision"
        );
    }
    ensure!(
        snapshot(handle, entity, cx)?.system_revision > before.system_revision,
        "system revision never advanced"
    );
    system.reduce_transparency = false;
    change(handle, system, false, cx).await?;
    ensure!(
        applied(handle, entity, cx)? && applied(other, &other_entity, cx)?,
        "clearing accessibility policy did not restore every window"
    );
    system.increase_contrast = true;
    change(handle, system, true, cx).await?;
    ensure!(
        !applied(handle, entity, cx)? && !applied(other, &other_entity, cx)?,
        "background Increase Contrast notification was ignored"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let decision = this.glass_decision();
            decision.requested == GlassBackend::Native
                && decision.effective == GlassBackend::Solid
                && decision.reason == Some(GlassReason::IncreaseContrast)
        })?,
        "Increase Contrast did not use unified resolver"
    );
    system.increase_contrast = false;
    system.reduce_motion = true;
    change(handle, system, true, cx).await?;
    ensure!(
        applied(handle, entity, cx)?,
        "Reduce Motion incorrectly disabled native material"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.assets.reduced_motion
            && cx.reduce_motion())?,
        "Reduce Motion was not consumed on the UI scheduler"
    );
    system.reduce_motion = false;
    change(handle, system, false, cx).await?;
    let delivered = probe.snapshot();
    ensure!(
        delivered.delivery_count >= deliveries + 5 && delivered.all_main_thread,
        "NSWorkspace mainQueue delivery failed: {delivered:?}"
    );
    evidence(
        "policy",
        json!({"before":before,"after":snapshot(handle, entity, cx)?,"observer":delivered,"window_count":2}),
    )?;
    other.update(cx, |_, window, _| window.remove_window())?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    completed.push("liquid-glass-native-system-policy-main-background-all-windows");
    Ok(())
}
