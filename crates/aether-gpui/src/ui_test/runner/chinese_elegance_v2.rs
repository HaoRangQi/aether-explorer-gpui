//! 国风雅色 2.0 沿官方包发现、预览、选择与禁用链路独立验收。
use super::*;
use crate::theme;
use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};

const ORIGINAL_ID: &str = "official.chinese-elegance";
const V2_ID: &str = "official.chinese-elegance-v2";

fn package() -> Result<ThemePackage> {
    Ok(ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance-v2.json"
    ))?)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let original = ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance.json"
    ))?;
    let revised = package()?;
    wait(
        handle,
        entity,
        cx,
        "both independent official packages",
        |this| {
            let mut available = this
                .plugin_workbench
                .available_themes
                .iter()
                .map(|package| (package.id.as_str(), package.version.as_str()))
                .collect::<Vec<_>>();
            available.sort_unstable();
            available == [(ORIGINAL_ID, "1.1.0"), (V2_ID, "2.0.0")]
        },
    )
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(900.))))?;
    click(handle, "settings", cx)?;

    entity.update(cx, |this, cx| {
        this.change_theme_plugins(
            |registry| {
                for package in [original.clone(), revised.clone()] {
                    registry.install(package.clone(), true)?;
                    registry.set_enabled(&package.id, true)?;
                }
                registry.select(ORIGINAL_ID, "star-sage")
            },
            cx,
        );
    });
    theme_menus::saved(handle, entity, cx).await?;
    let original_install = inspect(handle, entity, cx, |this, _, _| {
        let registry = ThemeRegistry::from_settings(&this.settings);
        ensure!(
            registry.packages.len() == 2
                && registry
                    .active
                    .as_ref()
                    .is_some_and(|active| active.plugin_id == ORIGINAL_ID)
                && registry.packages.iter().any(|installed| {
                    installed.package.id == V2_ID
                        && installed.package.version == "2.0.0"
                        && installed.enabled
                        && installed.bundled
                }),
            "both official versions must coexist while the original remains active"
        );
        registry
            .packages
            .into_iter()
            .find(|installed| installed.package.id == ORIGINAL_ID)
            .context("the original Elegance package disappeared")
    })??;
    completed.push("bundled-v1-and-v2-install-independently-and-preserve-the-original");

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
            let (active, actual, expected, original_unchanged) =
                inspect(handle, entity, cx, |this, _, _| {
                    let registry = ThemeRegistry::from_settings(&this.settings);
                    (
                        registry.active_palette() == Some(palette),
                        theme::tokens(),
                        theme::preview_theme_tokens(palette, this.dark, &this.settings),
                        registry
                            .packages
                            .iter()
                            .find(|installed| installed.package.id == ORIGINAL_ID)
                            == Some(&original_install),
                    )
                })?;
            let expected_surface = palette
                .colors
                .as_ref()
                .and_then(|colors| colors.light.get("colorAppBg"))
                .map(String::as_str)
                .context("v2 palette surface missing")?;
            ensure!(
                active
                    && actual == expected
                    && actual.app
                        == theme::parse_rgba(expected_surface)
                            .context("invalid v2 surface color")?,
                "{} {mode}: applied palette must match its preview and light surface; active={active} actual={actual:?} expected={expected:?}",
                palette.id,
            );
            ensure!(
                original_unchanged,
                "selecting a 2.0 palette modified the original package"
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
            }
        }
        completed.push(if mode == "light" {
            "ten-light-v2-palettes-preview-apply-and-thirty-reference-swatches-match"
        } else {
            "ten-dark-v2-palettes-preview-apply-and-thirty-reference-swatches-match"
        });
    }

    let original_card = format!("theme-palette:{ORIGINAL_ID}:star-sage");
    category_settings::reveal_setting(handle, 0, original_card.clone(), cx)?;
    click(handle, original_card, cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, format!("theme-disable:{V2_ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry
                .active
                .as_ref()
                .is_some_and(|active| active.plugin_id == ORIGINAL_ID)
                && registry
                    .packages
                    .iter()
                    .find(|installed| installed.package.id == ORIGINAL_ID)
                    == Some(&original_install)
                && registry
                    .packages
                    .iter()
                    .any(|installed| installed.package.id == V2_ID && !installed.enabled)
        })?,
        "disabling Elegance 2.0 must leave the original active and unchanged"
    );
    plugin_platform::press(handle, format!("theme-enable:{V2_ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    let v2_star_sage = format!("theme-palette:{V2_ID}:star-sage");
    category_settings::reveal_setting(handle, 0, v2_star_sage.clone(), cx)?;
    click(handle, v2_star_sage, cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    completed.push("v2-disable-enable-does-not-replace-original-selection");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let original = ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance.json"
    ))?;
    let revised = package()?;
    wait(handle, entity, cx, "restored 2.0 palette", |this| {
        ThemeRegistry::from_settings(&this.settings)
            .active
            .as_ref()
            .is_some_and(|active| active.plugin_id == V2_ID && active.palette_id == "star-sage")
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            let original_install = registry
                .packages
                .iter()
                .find(|installed| installed.package.id == ORIGINAL_ID);
            let v2_install = registry
                .packages
                .iter()
                .find(|installed| installed.package.id == V2_ID);
            registry.packages.len() == 2
                && original_install.is_some_and(|installed| {
                    installed.enabled
                        && installed.package.version == original.version
                        && installed.package.contributes.palettes.len() == 10
                })
                && v2_install.is_some_and(|installed| {
                    installed.enabled
                        && installed.package.version == revised.version
                        && installed.package.contributes.palettes.len() == 10
                })
                && registry.active_palette().is_some_and(|palette| {
                    this.dark
                        && palette.id == "star-sage"
                        && theme::tokens()
                            == theme::preview_theme_tokens(palette, true, &this.settings)
                })
        })?,
        "restart must preserve both official packages and the selected 2.0 appearance"
    );
    completed.push("independent-process-reload-preserves-v1-v2-and-v2-selection");
    Ok(())
}
