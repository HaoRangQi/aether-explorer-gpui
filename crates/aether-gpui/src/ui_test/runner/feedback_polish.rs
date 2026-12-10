//! 用户截图中图标比例、密度控件和终端图标的真实渲染合同。
use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    entity.update(cx, |this, cx| {
        for (key, value) in [("gridWidth", 240), ("gridHeight", 220), ("gridZoom", 100)] {
            this.set_setting(key, value.into(), cx);
        }
    });
    settings_controls::saved(handle, entity, cx).await?;
    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 8).await?;
    let id = inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let entry = pane
            .entries
            .iter()
            .find(|entry| entry.display_name == "alpha.txt")
            .unwrap();
        format!("grid-file-icon-{}-{}", pane.id, entry.key.0.stable_key())
    })?;
    let image = settings_controls::bounds(handle, id)?;
    let glyph_id = inspect(handle, entity, cx, |this, _, _| {
        let entry = this
            .tab()
            .pane()
            .entries
            .iter()
            .find(|entry| entry.display_name == "alpha.txt")
            .unwrap();
        format!(
            "file-icon-content-{}-{:.0}x{:.0}",
            entry.key.0.stable_key(),
            f32::from(image.size.width),
            f32::from(image.size.height)
        )
    })?;
    let glyph = settings_controls::bounds(handle, glyph_id)?;
    let mut gaps = Vec::new();
    if image.size.width < px(120.) || image.size.height < px(120.) || glyph.size.width < px(120.) {
        gaps.push(format!(
            "file icon still occupies only {:?}; 240×220 card requires at least 120×120",
            image.size
        ));
    }
    polish::capture(handle, "large-file-icons", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("gridWidth", 144.into(), cx);
        this.set_setting("gridHeight", 152.into(), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 8).await?;
    let ordinary = settings_controls::bounds(
        handle,
        inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            let entry = pane
                .entries
                .iter()
                .find(|entry| entry.display_name == "alpha.txt")
                .unwrap();
            format!("grid-file-icon-{}-{}", pane.id, entry.key.0.stable_key())
        })?,
    )?;
    ensure!(
        ordinary.size.width >= px(80.),
        "default-size card icon remains too small: {:?}",
        ordinary.size
    );
    polish::capture(handle, "default-file-icons", cx)?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-target-listDensity", cx)?;
    if settings_controls::bounds(handle, "settings-slider-listDensity").is_err() {
        gaps.push("List density still uses buttons instead of a four-stop slider".into());
    } else {
        settings_controls::focus_slider(handle, 0, "listDensity", cx)?;
        for (stroke, value) in [
            ("home", "relaxed"),
            ("right", "normal"),
            ("right", "compact"),
            ("end", "ultra"),
        ] {
            key(handle, stroke, cx)?;
            settings_controls::saved(handle, entity, cx).await?;
            ensure!(
                inspect(handle, entity, cx, |this, _, _| {
                    this.settings.string("listDensity") == value
                        && this
                            .services
                            .store
                            .load_settings()
                            .is_ok_and(|saved| saved.string("listDensity") == value)
                })?,
                "density slider failed to persist the string preference {value}"
            );
        }
        click(handle, "settings-slider-reset-listDensity", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .settings
                .string("listDensity")
                == "normal")?,
            "density reset failed"
        );
    }
    for group in ["list", "grid", "columns"] {
        if settings_controls::bounds(handle, format!("settings-layout-{group}")).is_err() {
            gaps.push(format!("missing separate {group} layout group"));
        }
    }
    polish::capture(handle, "grouped-view-sliders", cx)?;
    category_settings::select_section(handle, entity, 1, cx).await?;
    category_settings::reveal_setting(handle, 1, "terminal-choose-app", cx)?;
    polish::frames(handle, cx, 32).await?;
    if settings_controls::bounds(handle, "terminal-choice-icon-0").is_err() {
        gaps.push("Terminal option still has no application icon".into());
    }
    let png = inspect(handle, entity, cx, |_, _, _| {
        let path = aether_platform::terminal::application_path("Terminal")
            .context("system terminal path")?;
        aether_platform::workspace::application_icon(&path).map_err(anyhow::Error::from)
    })??;
    std::fs::write(root.join("terminal-application-icon.png"), png)?;
    polish::capture(handle, "terminal-application-icons", cx)?;
    ensure!(gaps.is_empty(), "{}", gaps.join("; "));
    completed.extend([
        "ordinary-grid-icons-fill-the-upper-left-card-area",
        "view-layout-groups-use-sliders-including-four-stop-density",
        "terminal-picker-displays-real-application-icons",
    ]);
    Ok(())
}
