//! 国风雅色 2.0 沿官方包发现、预览、选择与禁用链路独立验收。
use super::*;
use crate::theme;
use aether_core::theme_plugins::ThemeRegistry;
use theme::ELEGANCE_V2_ID as V2_ID;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let revised = theme_menus::package();
    wait(
        handle,
        entity,
        cx,
        "only Elegance 2.0 in the official catalog",
        |this| this.plugin_workbench.available_themes == std::slice::from_ref(&revised),
    )
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(900.))))?;
    click(handle, "settings", cx)?;

    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, format!("theme-install:{V2_ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    inspect(handle, entity, cx, |this, _, _| -> Result<()> {
        let registry = ThemeRegistry::from_settings(&this.settings);
        ensure!(
            registry.packages.len() == 1
                && registry.active.is_none()
                && registry.packages[0].package == revised
                && registry.packages[0].enabled
                && registry.packages[0].bundled,
            "only Elegance 2.0 should install without changing the selection"
        );
        Ok(())
    })??;
    completed.push("only-elegance-v2-is-offered-and-installs-without-selection");
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    for (mode, width, height) in [("light", 1250., 900.), ("dark", 900., 700.)] {
        entity.update(cx, |this, cx| this.set_setting("mode", mode.into(), cx));
        theme_menus::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        for (index, palette) in revised.contributes.palettes.iter().enumerate() {
            let card = format!("theme-palette:{V2_ID}:{}", palette.id);
            category_settings::reveal_setting(handle, 0, card.clone(), cx)?;
            click(handle, card.clone(), cx)?;
            theme_menus::saved(handle, entity, cx).await?;
            let (active, actual, expected) = inspect(handle, entity, cx, |this, _, _| {
                let registry = ThemeRegistry::from_settings(&this.settings);
                (
                    registry.active_palette() == Some(palette),
                    theme::tokens(),
                    theme::preview_theme_tokens(palette, this.dark, &this.settings),
                )
            })?;
            let expected_surface = palette
                .colors
                .as_ref()
                .and_then(|colors| colors.light.get("colorAppBg"))
                .map(String::as_str)
                .context("v2 palette surface missing")?;
            let ink = if palette.id == "tea-celadon" {
                rgb(0)
            } else {
                rgb(0xffffff)
            };
            ensure!(
                actual.text == ink
                    && actual.secondary == ink
                    && actual.hover_fg == ink
                    && actual.selected_fg == rgb(0xffffff),
                "{} {mode}: wrong foreground after applying palette",
                palette.id
            );
            ensure!(
                active
                    && actual == expected
                    && actual.app
                        == theme::parse_rgba(expected_surface)
                            .context("invalid v2 surface color")?,
                "{} {mode}: applied palette must match its preview and light surface; active={active} actual={actual:?} expected={expected:?}",
                palette.id,
            );
            let card_bounds = theme_menus::bounds(handle, card)?;
            let title_bounds = theme_menus::bounds(
                handle,
                format!("theme-palette-title:{V2_ID}:{}", palette.id),
            )?;
            ensure!(
                card_bounds.contains(&title_bounds.center()),
                "{} title label must remain inside its palette card",
                palette.id
            );
            let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
            ensure!(card_bounds.left() >= px(0.) && card_bounds.right() <= viewport.width);
            let swatches = palette
                .colors
                .as_ref()
                .context("v2 palette colors missing")?
                .swatches
                .iter();
            for (swatch, value) in swatches.enumerate() {
                let swatch_bounds = theme_menus::bounds(
                    handle,
                    format!("theme-swatch:{V2_ID}:{}:{swatch}", palette.id),
                )?;
                ensure!(card_bounds.contains(&swatch_bounds.center()));
                theme_menus::paint_matches(
                    handle,
                    swatch_bounds.center(),
                    theme::parse_rgba(value).context("invalid v2 swatch color")?,
                    "2.0 reference swatch",
                    cx,
                )?;
            }
            if index == 0 {
                polish::capture(handle, &format!("elegance-v2-{mode}-settings"), cx)?;
            } else if mode == "light"
                && matches!(palette.id.as_str(), "tea-celadon" | "ochre-apricot")
            {
                polish::capture(handle, &format!("elegance-v2-{}", palette.id), cx)?;
            }
        }
        completed.push(if mode == "light" {
            "ten-light-v2-palettes-preview-apply-and-thirty-reference-swatches-match"
        } else {
            "ten-dark-v2-palettes-preview-apply-and-thirty-reference-swatches-match"
        });
    }

    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, format!("theme-disable:{V2_ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.active.is_none()
                && registry
                    .packages
                    .iter()
                    .any(|installed| installed.package.id == V2_ID && !installed.enabled)
        })?,
        "disabling Elegance 2.0 must clear the active selection"
    );
    plugin_platform::press(handle, format!("theme-enable:{V2_ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    let v2_star_sage = format!("theme-palette:{V2_ID}:star-sage");
    category_settings::reveal_setting(handle, 0, v2_star_sage.clone(), cx)?;
    click(handle, v2_star_sage, cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    completed.push("v2-disable-clears-selection-and-reenable-allows-reselection");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let revised = theme_menus::package();
    wait(handle, entity, cx, "restored 2.0 palette", |this| {
        !this.plugin_workbench.available_themes.is_empty()
            && ThemeRegistry::from_settings(&this.settings)
                .active
                .as_ref()
                .is_some_and(|active| active.plugin_id == V2_ID && active.palette_id == "star-sage")
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            let v2_install = registry
                .packages
                .iter()
                .find(|installed| installed.package.id == V2_ID);
            registry.packages.len() == 1
                && v2_install
                    .is_some_and(|installed| installed.enabled && installed.package == revised)
                && registry.active_palette().is_some_and(|palette| {
                    this.dark
                        && palette.id == "star-sage"
                        && theme::tokens().text == rgb(0xffffff)
                        && theme::tokens()
                            == theme::preview_theme_tokens(palette, true, &this.settings)
                })
        })?,
        "restart must preserve just Elegance 2.0 and its selected appearance"
    );
    completed.push("independent-process-reload-preserves-only-v2-and-its-selection");
    Ok(())
}
