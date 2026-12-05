use super::*;
use aether_platform_macos::appearance::{
    self, SystemAppearance,
    testing::{self, FailurePoint, NativeSnapshot},
};

mod compatibility;
mod lifecycle;
mod policy;

fn snapshot(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<NativeSnapshot> {
    inspect(handle, entity, cx, |this, _, _| {
        this.assets.native_snapshot()
    })?
    .context("production WindowEffects missing")
}

fn settings(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    enabled: bool,
    source: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.settings
                .set("enableLiquidGlass", enabled.into())
                .unwrap();
            this.settings
                .set("liquidGlassSource", source.into())
                .unwrap();
            this.settings.set("mode", "light".into()).unwrap();
            this.settings.set("transparency", 20.into()).unwrap();
            this.apply_theme(cx);
            window.refresh();
            cx.notify();
        })
    })?;
    Ok(())
}

fn applied(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<bool> {
    inspect(handle, entity, cx, |this, _, _| this.assets.native_applied)
}

fn evidence(name: &str, value: serde_json::Value) -> Result<()> {
    let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
        .map(PathBuf::from)
        .context("native evidence directory required")?;
    std::fs::write(
        directory.join(format!("native-{name}.json")),
        serde_json::to_vec_pretty(&value)?,
    )?;
    Ok(())
}

fn preserved(before: &NativeSnapshot, after: &NativeSnapshot) -> Result<()> {
    ensure!(
        after.content == before.content && after.content == after.original_content,
        "native effect replaced GPUI contentView: {before:?} -> {after:?}"
    );
    ensure!(
        after.first_responder == before.first_responder,
        "native effect changed firstResponder: {before:?} -> {after:?}"
    );
    Ok(())
}

async fn capture_activation(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    let number = handle
        .update(cx, |_, window, _| unsafe {
            aether_platform_macos::window_drag::view_geometry(
                crate::views::tabs::ns_view(window).unwrap(),
            )
        })??
        .window_number;
    evidence(
        "capture-ready",
        json!({
            "pid":std::process::id(), "executable":std::env::current_exe()?, "window_number":number,
            "data_dir":std::env::var("AETHER_GPUI_DATA_DIR")?, "scenario":std::env::var("AETHER_UI_SCENARIO")?
        }),
    )?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let state = handle.update(cx, |_, window, _| unsafe {
            testing::window_state(crate::views::tabs::ns_view(window).unwrap())
        })??;
        if state.app_active && state.occlusion_state & 8192 != 0 {
            evidence("activated-window", json!(state))?;
            return Ok(());
        }
        if Instant::now() >= deadline {
            evidence("activation-failure", json!(state))?;
            anyhow::bail!("isolated native capture window never became active and visible");
        }
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
}

async fn capture(
    handle: AnyWindowHandle,
    name: &str,
    directory: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    if let Err(error) = liquid_glass::native_frames(handle, cx, 3).await {
        evidence("frame-failure", cx.update(|app| app.debug_state()))?;
        return Err(error);
    }
    let number = handle
        .update(cx, |_, window, _| unsafe {
            aether_platform_macos::window_drag::view_geometry(
                crate::views::tabs::ns_view(window).unwrap(),
            )
        })??
        .window_number;
    let path = directory.join(format!("os-native-{name}.png"));
    let result = cx
        .background_executor()
        .spawn(async move {
            std::process::Command::new("/usr/sbin/screencapture")
                .args(["-x", "-o", "-l"])
                .arg(number.to_string())
                .arg(path)
                .output()
        })
        .await?;
    ensure!(
        result.status.success(),
        "native system capture failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

fn backdrop(
    handle: AnyWindowHandle,
    directory: &Path,
    cx: &mut AsyncApp,
) -> Result<testing::NativeBackdrop> {
    let path = directory.join("native-owned-grid.png");
    image::RgbaImage::from_fn(1200, 800, |x, y| {
        let color = if x % 96 < 6 || y % 96 < 6 {
            [25, 35, 60, 255]
        } else if (x / 192 + y / 192) % 2 == 0 {
            [242, 106, 70, 255]
        } else {
            [42, 181, 205, 255]
        };
        image::Rgba(color)
    })
    .save(&path)?;
    handle
        .update(cx, |_, window, _| unsafe {
            testing::NativeBackdrop::behind(crate::views::tabs::ns_view(window).unwrap(), &path)
        })?
        .map_err(anyhow::Error::from)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
        .map(PathBuf::from)
        .context("native capture directory required")?;
    std::fs::create_dir_all(&directory)?;
    handle.update(cx, |_, window, cx| {
        cx.activate(true);
        window.activate_window();
    })?;
    let start = handle.update(cx, |_, window, _| unsafe {
        testing::window_state(crate::views::tabs::ns_view(window).unwrap())
    })??;
    evidence("start-window", json!(start))?;
    capture_activation(handle, cx).await?;
    if let Err(error) = liquid_glass::native_frames(handle, cx, 3).await {
        evidence("frame-failure", cx.update(|app| app.debug_state()))?;
        return Err(error);
    }
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.settings
                .set("enableLiquidGlass", false.into())
                .unwrap();
            this.settings
                .set("liquidGlassSource", "native".into())
                .unwrap();
            this.settings.set("wallpaperUrl", "".into()).unwrap();
            this.settings.set("mode", "light".into()).unwrap();
            this.apply_theme(cx);
            this.load_wallpaper(cx);
            this.assets.native_drop_owner();
            unsafe {
                testing::seed_window_background(crate::views::tabs::ns_view(window).unwrap())
                    .unwrap();
            }
            this.update_window_effects(window, cx);
        })
    })?;
    let original = snapshot(handle, entity, cx)?;
    let mut system = handle.update(cx, |_, _, _| appearance::system_appearance())??;
    system.reduce_transparency = false;
    system.increase_contrast = false;
    testing::set_system_override(Some(system));
    testing::post_accessibility_notification();
    let case = std::env::var("AETHER_NATIVE_CASE").unwrap_or_else(|_| "all".into());
    let _backdrop = if case == "all" {
        Some(backdrop(handle, &directory, cx)?)
    } else {
        None
    };
    let off_baseline = if case == "all" {
        Some(compatibility::baseline(handle, entity, &original, &directory, cx).await?)
    } else {
        None
    };
    settings(handle, entity, true, "native", cx)?;
    liquid_glass::native_frames(handle, cx, 3).await?;
    let active = snapshot(handle, entity, cx)?;
    ensure!(
        applied(handle, entity, cx)?
            && active.effect.is_some()
            && active.same_parent
            && !active.opaque,
        "native effect did not attach: {active:?}"
    );
    ensure!(
        active.effect_index < active.content_index
            && active.effect_frame == Some(active.content_frame),
        "native sibling has invalid frame/z-order: {active:?}"
    );
    preserved(&original, &active)?;
    if case == "all" {
        capture(handle, "on-light", &directory, cx).await?;
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.native_set_effect_hidden(true)
        })?;
        capture(handle, "transparent-only-light", &directory, cx).await?;
        inspect(handle, entity, cx, |this, _, _| {
            this.assets.native_set_effect_hidden(false)
        })?;
        lifecycle::updates(handle, entity, &active, &directory, completed, cx).await?;
    }
    if case == "policy" || case == "all" {
        policy::run(handle, entity, system, completed, cx).await?;
    }
    if case == "failure" || case == "all" {
        lifecycle::failures(handle, entity, completed, cx).await?;
    }
    if case == "restore" || case == "all" {
        lifecycle::restore(handle, entity, &original, completed, cx).await?;
    }
    if let Some(baseline) = off_baseline {
        compatibility::restored(
            handle, entity, &original, baseline, &directory, completed, cx,
        )
        .await?;
    }
    if case == "all" {
        lifecycle::drop_owner(handle, entity, &original, completed, cx).await?;
    }
    std::fs::write(
        directory.join("native-snapshots.json"),
        serde_json::to_vec_pretty(&json!({"original":original,"active":active}))?,
    )?;
    testing::set_system_override(None);
    completed.push("liquid-glass-native-t07-complete");
    Ok(())
}
