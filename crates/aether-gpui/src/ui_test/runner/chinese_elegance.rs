//! 独立主题包沿现有安装、颜色角色、保存和恢复路径验收。
use super::*;
use crate::theme;
use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};

const ID: &str = "official.chinese-elegance";

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance.json"
    ))?;
    let legacy = ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-colors.json"
    ))?;
    let mut legacy_registry = ThemeRegistry::default();
    legacy_registry.install(legacy, true)?;
    legacy_registry.set_enabled("official.chinese-colors", true)?;
    legacy_registry.select("official.chinese-colors", "yanzhi")?;
    entity.update(cx, |this, cx| {
        this.set_setting("themePlugins", json!(legacy_registry), cx);
    });
    entity.update(cx, |this, cx| -> Result<()> {
        let before = this.settings.values["themePlugins"].clone();
        this.install_plugin_bytes(
            include_bytes!("../../../../../plugins/themes/chinese-colors.json"),
            cx,
        );
        ensure!(
            this.settings.values["themePlugins"] == before && this.error.is_some(),
            "the unsupported theme package was accepted"
        );
        this.error = None;
        Ok(())
    })?;
    wait(
        handle,
        entity,
        cx,
        "only the supported bundled themes",
        |this| {
            let mut available = this
                .plugin_workbench
                .available_themes
                .iter()
                .map(|package| (package.id.as_str(), package.version.as_str()))
                .collect::<Vec<_>>();
            available.sort_unstable();
            available
                == [
                    ("official.chinese-elegance", "1.1.0"),
                    ("official.chinese-elegance-v2", "2.0.0"),
                ]
        },
    )
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.packages.len() == 1
                && registry.packages[0].package.id == "official.chinese-colors"
                && registry.packages[0].enabled
                && theme::active_palette(&this.settings).is_none()
        })?,
        "a legacy theme should remain stored but have no runtime effect"
    );
    ensure!(
        !plugin_rows::present(handle, "plugin-row:official.chinese-colors", cx)?,
        "an unsupported legacy theme appeared in the plugin UI"
    );
    completed.push("legacy-theme-import-is-rejected-and-existing-data-remains-hidden-and-inactive");
    plugin_platform::press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.packages.len() == 2
                && registry
                    .packages
                    .iter()
                    .any(|p| p.package.id == ID && p.enabled)
                && registry
                    .packages
                    .iter()
                    .any(|p| p.package.id == "official.chinese-colors" && p.enabled)
                && theme::active_palette(&this.settings).is_none()
        })?,
        "installing elegance activated a hidden legacy theme"
    );
    ensure!(
        !plugin_rows::present(handle, "plugin-row:official.chinese-colors", cx)?,
        "the unsupported legacy theme appeared after installing Elegance"
    );
    completed.push("only-elegance-installs-and-legacy-theme-remains-hidden");

    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    for (mode, width, height) in [("light", 1250., 850.), ("dark", 900., 700.)] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        theme_menus::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        for (index, palette) in package.contributes.palettes.iter().enumerate() {
            let card = format!("theme-palette:{ID}:{}", palette.id);
            category_settings::reveal_setting(handle, 0, card.clone(), cx)?;
            click(handle, card.clone(), cx)?;
            theme_menus::saved(handle, entity, cx).await?;
            let (
                selected,
                active,
                dark,
                actual,
                expected,
                resolved,
                exact,
                text_override,
                panel_override,
            ) = inspect(handle, entity, cx, |this, _, _| {
                (
                    ThemeRegistry::from_settings(&this.settings).active_palette() == Some(palette),
                    theme::active_palette(&this.settings).map(|active| {
                        (active.id.clone(), active.colors.map(|colors| colors.exact))
                    }),
                    this.dark,
                    theme::tokens(),
                    theme::preview_theme_tokens(palette, this.dark, &this.settings),
                    theme::resolve(&this.settings),
                    theme::exact_palette_colors(&this.settings),
                    this.settings.string("colorTextPrimary").to_owned(),
                    this.settings.string("colorPanelBg").to_owned(),
                )
            })?;
            ensure!(
                selected && actual == expected,
                "{} {mode}: applied appearance differs from preview; selected={selected} active={active:?} dark={dark} exact={exact} overrides=({text_override},{panel_override}) actual={actual:?} expected={expected:?} resolved={resolved:?}",
                palette.id,
            );
            let bounds = theme_menus::bounds(handle, card)?;
            let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
            ensure!(bounds.left() >= px(0.) && bounds.right() <= viewport.width);
            for (swatch, value) in palette.colors.as_ref().unwrap().swatches.iter().enumerate() {
                let swatch_bounds = theme_menus::bounds(
                    handle,
                    format!("theme-swatch:{ID}:{}:{swatch}", palette.id),
                )?;
                ensure!(bounds.contains(&swatch_bounds.center()));
                theme_menus::paint_matches(
                    handle,
                    swatch_bounds.center(),
                    theme::parse_rgba(value).unwrap(),
                    "three-color reference swatch",
                    cx,
                )?;
            }
            if index == 0 {
                polish::capture(handle, &format!("elegance-{mode}-cards"), cx)?;
            }
            click(handle, "settings-back-to-files", cx)?;
            polish::frames(handle, cx, 12).await?;
            row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
            theme_menus::move_pointer(handle, point(px(4.), px(4.)), cx).await?;
            let main = theme::parse_rgba(&palette.colors.as_ref().unwrap().swatches[0]).unwrap();
            let heading = theme_menus::bounds(handle, "list-heading-0-name")?;
            theme_menus::paint_matches(
                handle,
                point(heading.right() - px(28.), heading.center().y),
                main,
                "file heading uses the main reference color",
                cx,
            )?;
            let rows = inspect(handle, entity, cx, |this, _, _| {
                this.pointer
                    .rows
                    .borrow()
                    .iter()
                    .filter(|((pane, key), _)| {
                        *pane == this.tab().pane().id
                            && !this.tab().pane().selection.selected.contains(key)
                    })
                    .map(|(_, bounds)| *bounds)
                    .collect::<Vec<_>>()
            })?;
            for bounds in rows.into_iter().take(3) {
                theme_menus::paint_matches(
                    handle,
                    point(bounds.right() - px(8.), bounds.center().y),
                    main,
                    "unselected and alternating rows use the main reference color",
                    cx,
                )?;
            }
            polish::capture(handle, &format!("elegance-{mode}-{}", palette.id), cx)?;
            click(handle, "settings", cx)?;
            polish::frames(handle, cx, 12).await?;
            let scroll = super::super::SETTINGS_SCROLLS
                .with(|all| all.borrow().get(&(handle.window_id(), 0usize)).cloned())
                .context("appearance scroll missing after reopening settings")?;
            scroll.set_offset(Point::default());
            polish::frames(handle, cx, 2).await?;
            theme_menus::reveal_palette(handle, entity, 0, cx).await?;
        }
        completed.push(if mode == "light" {
            "ten-light-palettes-apply-and-thirty-reference-swatch-pixels-match"
        } else {
            "ten-dark-palettes-apply-in-narrow-window-and-thirty-reference-swatch-pixels-match"
        });
    }
    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "国风雅色快照", cx)?;
    click(handle, "dialog-confirm", cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            theme::tokens(),
            theme::scheme_for_settings(this.seed, this.dark, &this.settings),
        )
    })?;
    category_settings::reveal_setting(handle, 0, ("seed", 1usize), cx)?;
    click(handle, ("seed", 1usize), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, ("apply-palette", 0usize), cx)?;
    click(handle, ("apply-palette", 0usize), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            theme::tokens() == before.0
                && theme::scheme_for_settings(this.seed, this.dark, &this.settings) == before.1
        })?,
        "saved three-color appearance did not restore"
    );
    completed.push("saved-three-color-palette-restores-complete-scheme-without-a-provider");

    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:star-sage"), cx)?;
    click(handle, format!("theme-palette:{ID}:star-sage"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, format!("theme-disable:{ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.active.is_none()
                && registry
                    .packages
                    .iter()
                    .any(|p| p.package.id == "official.chinese-colors" && p.enabled)
        })?,
        "disabling new theme changed the original package"
    );
    plugin_platform::press(handle, format!("theme-enable:{ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:star-sage"), cx)?;
    click(handle, format!("theme-palette:{ID}:star-sage"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    completed.push("independent-disable-enable-and-final-selection-persisted-for-restart");

    let mut outdated = inspect(handle, entity, cx, |this, _, _| {
        ThemeRegistry::from_settings(&this.settings)
    })?;
    let mut outdated_package = package.clone();
    outdated_package.version = "1.0.0".into();
    outdated.install(outdated_package, true)?;
    entity.update(cx, |this, cx| {
        this.set_setting("themePlugins", serde_json::to_value(outdated).unwrap(), cx);
    });
    click(handle, ("settings-section", 8usize), cx)?;
    ensure!(
        plugin_rows::present(handle, &format!("theme-install:{ID}"), cx)?,
        "an older bundled Elegance version must offer the current bundled package"
    );
    plugin_platform::press(handle, format!("theme-install:{ID}"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.packages.iter().any(|installed| {
                installed.package.id == ID
                    && installed.package.version == package.version
                    && installed.enabled
                    && installed.bundled
            }) && registry
                .active_palette()
                .is_some_and(|palette| palette.id == "star-sage")
        })?,
        "updating bundled Elegance must retain its enabled state and active palette"
    );
    completed.push("bundled-elegance-1.0-upgrades-to-1.1-and-retains-selection");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(
        handle,
        entity,
        cx,
        "restored three-color selection",
        |this| {
            ThemeRegistry::from_settings(&this.settings)
                .active_palette()
                .is_some_and(|p| p.id == "star-sage")
        },
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            let palette = registry.active_palette().unwrap();
            registry.packages.len() == 2
                && this.dark
                && theme::tokens() == theme::preview_theme_tokens(palette, true, &this.settings)
        })?,
        "restart lost the hidden legacy package or the selected appearance"
    );
    completed.push("restart-restores-hidden-legacy-data-and-elegance-selection");
    Ok(())
}
