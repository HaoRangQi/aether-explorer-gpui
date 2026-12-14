//! 配色保存入口、二维调色和已打开控件同步的完整用户路径。
use super::*;
use crate::theme;

async fn reveal_click(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = id.into();
    category_settings::reveal_setting(handle, 0, id.clone(), cx)?;
    click(handle, id, cx)?;
    polish::frames(handle, cx, 18).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(820.)));
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!("light"), cx);
            this.set_setting("liquidGlassSource", json!("native"), cx);
            this.set_setting("colorPanelBg", json!("#648BB94D"), cx);
        });
    })?;
    settings_controls::saved(handle, entity, cx).await?;
    key(handle, "cmd-,", cx)?;
    polish::frames(handle, cx, 25).await?;
    ensure!(
        settings_controls::bounds(handle, "save-palette").is_ok(),
        "saved palette controls must be available below advanced colors without opening More palettes"
    );
    let advanced = settings_controls::bounds(handle, "settings-advanced-colors-toggle")?;
    let save = settings_controls::bounds(handle, "save-palette")?;
    ensure!(
        save.top() > advanced.bottom(),
        "save controls are not below advanced colors"
    );
    completed.push("saved-palettes-available-below-advanced-colors-with-library-collapsed");
    reveal_click(handle, "settings-advanced-colors-toggle", cx).await?;
    reveal_click(handle, "settings-color-colorPanelBg", cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg-plane", cx)?;
    verify_background_controls(handle, entity, cx).await?;
    completed.push("background-keeps-color-editing-without-inactive-opacity-controls");
    let plane = settings_controls::bounds(handle, "settings-color-colorPanelBg-plane")?;
    let target = point(
        plane.left() + plane.size.width * 0.72,
        plane.top() + plane.size.height * 0.24,
    );
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.services.store.load_settings()
    })??;
    settings_controls::drag_start(handle, plane.center(), target, cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(
                |s| s.revision == before.revision && s.values == before.values
            ))?,
        "color plane persisted its draft before release"
    );
    settings_controls::drag_release(handle, target, cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let chosen = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string("colorPanelBg").to_owned()
    })?;
    ensure!(
        chosen != "#648BB94D"
            && theme::parse_rgba(&chosen).is_some_and(|c| (c.a - 0.30).abs() < 0.005),
        "plane selection did not change color or retain opacity: {chosen}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.revision)? == before.revision + 1,
        "plane release saved more than once"
    );
    completed.push("two-dimensional-color-plane-previews-and-saves-once-with-alpha");
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
    polish::capture(handle, "color-editor-light", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(700.))))?;
    polish::frames(handle, cx, 18).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
    polish::capture(handle, "color-editor-narrow", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(820.))))?;
    polish::frames(handle, cx, 18).await?;

    reveal_click(handle, "save-palette", cx).await?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "海蓝玻璃", cx)?;
    click(handle, "preference-save", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let snapshot = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    ensure!(
        settings_controls::visible_value(handle, "settings-palette-status", cx)?
            .contains("海蓝玻璃"),
        "saved configuration was not shown as current"
    );
    reveal_click(handle, "settings-color-colorPanelBg-hue", cx).await?;
    key(handle, "end", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let status = settings_controls::visible_value(handle, "settings-palette-status", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorPanelBg")
            != chosen)?
            && status.starts_with("当前配色：")
            && !status.contains("海蓝玻璃"),
        "edited configuration still appears saved: {status}"
    );
    reveal_click(handle, "save-palette", cx).await?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "玫瑰玻璃", cx)?;
    click(handle, "preference-save", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    // 加入保存快照中缺失的覆盖，选择配置时必须恢复为跟随主题。
    entity.update(cx, |this, cx| {
        this.set_setting("colorIcon", json!("#B46B88"), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    reveal_click(handle, ("apply-palette", 1usize), cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            snapshot
                .values
                .iter()
                .filter(|(k, _)| k.starts_with("color") || *k == "accentColor")
                .all(|(k, v)| this.settings.values.get(k) == Some(v))
        })?,
        "configuration selection did not restore every color override"
    );
    ensure!(
        settings_controls::visible_value(handle, "settings-color-value-colorPanelBg", cx)?
            == chosen,
        "open color editor did not synchronize to selected configuration"
    );
    category_settings::reveal_setting(handle, 0, "settings-saved-palettes", cx)?;
    polish::capture(handle, "saved-palettes", cx)?;
    completed.push("save-select-restores-all-overrides-and-open-editor-current-state");
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 30).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
    polish::capture(handle, "color-editor-dark", cx)?;
    settings_controls::no_text_inputs(handle, cx)?;
    // 深色主题有独立的配色绑定，先在此主题下应用同一份带透明度的样本。
    reveal_click(handle, ("apply-palette", 1usize), cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        settings_controls::visible_value(handle, "settings-color-value-colorPanelBg", cx)?
            == chosen
    );
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg-plane", cx)?;
    let plane = settings_controls::bounds(handle, "settings-color-colorPanelBg-plane")?;
    let target = point(plane.center().x, plane.bottom() + px(30.));
    settings_controls::drag_start(handle, plane.center(), target, cx)?;
    settings_controls::drag_release(handle, target, cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorPanelBg")
            == "#0000004D")?,
        "drag outside plane did not clamp to black and release"
    );
    key(handle, "pageup", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let resumed = inspect(handle, entity, cx, |this, _, _| {
        theme::parse_rgba(this.settings.string("colorPanelBg")).unwrap()
    })?;
    let resumed_hsl: Hsla = resumed.into();
    let chosen_hsl: Hsla = theme::parse_rgba(&chosen).unwrap().into();
    ensure!(
        (resumed_hsl.h - chosen_hsl.h).abs() < 0.02 && resumed.b > 0.,
        "black lost the previous hue during keyboard editing"
    );
    settings_controls::drag_start(
        handle,
        plane.center(),
        point(plane.right() + px(20.), plane.top() - px(20.)),
        cx,
    )?;
    // 松手事件丢失时，下一次无按键移动必须结束草稿。
    polish::move_pointer(handle, plane.center(), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let released = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string("colorPanelBg").to_owned()
    })?;
    ensure!(
        released != theme::color_hex(resumed),
        "lost mouse release left the plane stuck in a draft"
    );
    reveal_click(handle, ("apply-palette", 1usize), cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        settings_controls::visible_value(handle, "settings-color-value-colorPanelBg", cx)?
            == chosen,
        "configuration did not synchronize after an outside/lost release"
    );
    completed.push("plane-clamps-outside-retains-hue-at-black-and-recovers-lost-release");
    for _ in 0..2 {
        reveal_click(handle, ("remove-palette", 0usize), cx).await?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["customColorPalettes"]
                .as_array()
                .is_some_and(Vec::is_empty)
        })?,
        "palette deletion failed"
    );
    completed.push("saved-palette-deletion-and-light-dark-narrow-color-editor");
    compact_collection(handle, entity, completed, cx).await?;
    Ok(())
}

async fn verify_background_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_core::material_plugins::{MaterialPackage, MaterialRegistry};
    let package = MaterialPackage::parse(include_bytes!(
        "../../../../../plugins/materials/native-glass.json"
    ))?;
    let id = package.id.clone();
    let mut registry = MaterialRegistry::default();
    for state in ["missing", "enabled", "disabled", "removed"] {
        match state {
            "enabled" => registry.install(package.clone(), false)?,
            "disabled" => registry.set_enabled(&id, false)?,
            "removed" => registry.uninstall(&id)?,
            _ => {}
        }
        if state != "missing" {
            entity.update(cx, |this, cx| {
                this.set_setting("materialPlugins", json!(registry), cx)
            });
            settings_controls::saved(handle, entity, cx).await?;
        }
        category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg", cx)?;
        ensure!(plugin_rows::present(
            handle,
            "settings-color-colorPanelBg-hue",
            cx
        )?);
        for control in [
            "alpha",
            "solid",
            "preset:official.native-glass:glass",
            "clear",
        ] {
            ensure!(
                plugin_rows::present(
                    handle,
                    &format!("settings-color-colorPanelBg-{control}"),
                    cx
                )? == (state == "enabled"),
                "wrong {control} visibility with provider {state}"
            );
        }
        ensure!(inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorPanelBg")
            == "#648BB94D")?);
        if matches!(state, "enabled" | "disabled") {
            polish::capture(handle, &format!("panel-provider-{state}"), cx)?;
        }
    }
    category_settings::reveal_setting(handle, 0, "settings-color-colorPanelBg-plane", cx)
}

async fn compact_collection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let palettes = (0..20)
        .map(|index| {
            let seed = theme::SEEDS[index % theme::SEEDS.len()].1;
            json!({
                "id": format!("compact-{index}"),
                "name": if index == 0 {
                    "长名称配色示例 · Long palette name".to_owned()
                } else {
                    format!("配色 {:02}", index + 1)
                },
                "accentColor": format!("#{seed:06X}"),
                "colors": {"colorPanelBg": format!("#{seed:06X}40")}
            })
        })
        .collect::<Vec<_>>();
    for (count, width, mode) in [
        (3, 1200., "light"),
        (10, 1200., "light"),
        (20, 1200., "light"),
        (20, 900., "dark"),
    ] {
        handle.update(cx, |_, window, _| window.resize(size(px(width), px(700.))))?;
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!(mode), cx);
            this.set_setting("customColorPalettes", json!(&palettes[..count]), cx);
        });
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 20).await?;
        category_settings::reveal_setting(handle, 0, "settings-saved-palettes", cx)?;
        let area = settings_controls::bounds(handle, "settings-saved-palettes-list")?;
        ensure!(
            area.size.height <= px(161.),
            "{count} palettes stretch the page: {area:?}"
        );
        if count > 3 {
            zoom::scroll(
                handle,
                area.center(),
                ScrollDelta::Pixels(point(px(0.), px(2000.))),
                false,
                cx,
            )?;
        }
        polish::frames(handle, cx, 3).await?;
        let first = settings_controls::bounds(handle, ("apply-palette", 0usize))?;
        let second = settings_controls::bounds(handle, ("apply-palette", 1usize))?;
        ensure!(
            area.contains(&first.center())
                && first.top() == second.top()
                && second.left() > first.right()
                && first.size.height <= px(50.),
            "saved palettes are not compact columns: {first:?}, {second:?}"
        );
        polish::capture(handle, &format!("saved-palettes-{count}-{width}"), cx)?;
        if count < 20 {
            continue;
        }
        let section = settings_controls::bounds(handle, "settings-saved-palettes")?;
        zoom::scroll(
            handle,
            area.center(),
            ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 3).await?;
        let last = settings_controls::bounds(handle, ("apply-palette", 19usize))?;
        ensure!(
            area.contains(&last.center())
                && settings_controls::bounds(handle, "settings-saved-palettes")? == section,
            "palette scrolling must reveal the last item without moving the page: {last:?}"
        );
        click(handle, ("apply-palette", 19usize), cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(
            settings_controls::visible_value(handle, "settings-palette-status", cx)?
                .contains("配色 20")
                && inspect(handle, entity, cx, |this, _, _| {
                    this.settings.values["accentColor"] == palettes[19]["accentColor"]
                        && this.settings.values["colorPanelBg"]
                            == palettes[19]["colors"]["colorPanelBg"]
                })?,
            "the last scrolled palette did not apply its colors"
        );
        polish::capture(handle, &format!("saved-palettes-20-{width}-selected"), cx)?;
        click(handle, ("remove-palette", 19usize), cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.settings.values["customColorPalettes"]
                    .as_array()
                    .is_some_and(|items| items.len() == 19 && items.last() == Some(&palettes[18]))
            })?,
            "the last scrolled palette did not delete correctly"
        );
    }
    completed.push("compact-palettes-3-10-20-wide-narrow-scroll-select-delete");
    Ok(())
}
