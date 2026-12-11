use super::*;
use crate::theme;
use aether_core::theme_plugins::ThemeRegistry;

const ID: &str = "official.chinese-colors";

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme catalog", |this| {
        !this.plugin_workbench.available_themes.is_empty()
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    let package = theme_menus::package();
    let choices = &package.contributes.palettes[24..];
    ensure!(choices.len() == 6);
    for (mode, width, height) in [("light", 1250., 850.), ("dark", 900., 700.)] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        theme_menus::saved(handle, entity, cx).await?;
        for (index, palette) in choices.iter().enumerate() {
            let card_id = format!("theme-palette:{ID}:{}", palette.id);
            category_settings::reveal_setting(handle, 0, card_id.clone(), cx)?;
            click(handle, card_id.clone(), cx)?;
            theme_menus::saved(handle, entity, cx).await?;
            ensure!(
                inspect(handle, entity, cx, |this, _, _| {
                    let registry = ThemeRegistry::from_settings(&this.settings);
                    registry
                        .active_palette()
                        .is_some_and(|active| active.id == palette.id)
                        && theme::tokens()
                            == theme::preview_theme_tokens(palette, this.dark, &this.settings)
                })?,
                "{} {mode}: applied colors differ from preview",
                palette.id
            );
            let card = theme_menus::bounds(handle, card_id)?;
            let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
            ensure!(card.left() >= px(0.) && card.right() <= viewport.width);
            for (swatch, value) in palette.colors.as_ref().unwrap().swatches.iter().enumerate() {
                let bounds = theme_menus::bounds(
                    handle,
                    format!("theme-swatch:{ID}:{}:{swatch}", palette.id),
                )?;
                ensure!(
                    card.contains(&bounds.center()),
                    "color swatch escaped its card"
                );
                theme_menus::paint_matches(
                    handle,
                    bounds.center(),
                    theme::parse_rgba(value).unwrap(),
                    "reference swatch",
                    cx,
                )?;
            }
            if index == 0 {
                polish::capture(handle, &format!("inspiration-{mode}-cards"), cx)?;
            }
            click(handle, "settings-back-to-files", cx)?;
            polish::frames(handle, cx, 20).await?;
            row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
            // 移开鼠标后检查选中色，避免悬停覆盖遮住实际的选中背景。
            theme_menus::move_pointer(handle, point(px(4.), px(4.)), cx).await?;
            polish::capture(handle, &format!("inspiration-{mode}-{}", palette.id), cx)?;
            click(handle, "settings", cx)?;
            // 页面重新挂载后先等待新的滚动句柄和布局，避免沿用离开前的几何。
            polish::frames(handle, cx, 20).await?;
            let scroll = super::super::SETTINGS_SCROLLS
                .with(|all| all.borrow().get(&(handle.window_id(), 0usize)).cloned())
                .context("appearance scroll missing after reopening settings")?;
            scroll.set_offset(point(px(0.), px(0.)));
            polish::frames(handle, cx, 4).await?;
            theme_menus::reveal_palette(handle, entity, 0, cx).await?;
        }
        completed.push(if mode == "light" {
            "six-light-palettes-apply-real-colors-and-thirty-exact-swatch-pixels"
        } else {
            "six-dark-palettes-fit-narrow-window-and-thirty-exact-swatch-pixels"
        });
    }
    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "灵感快照", cx)?;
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
        inspect(handle, entity, cx, |this, _, _| theme::tokens() == before.0
            && theme::scheme_for_settings(
                this.seed,
                this.dark,
                &this.settings
            ) == before.1)?,
        "saved inspiration colors did not restore"
    );
    completed.push("saved-inspiration-palette-restores-complete-colors-without-active-provider");
    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:moss-iris"), cx)?;
    click(handle, format!("theme-palette:{ID}:moss-iris"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    completed.push("inspiration-selection-is-saved-for-independent-restart");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "restored inspiration", |this| {
        ThemeRegistry::from_settings(&this.settings)
            .active_palette()
            .is_some_and(|p| p.id == "moss-iris")
    })
    .await?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            let palette = registry.active_palette().unwrap();
            this.dark
                && palette.colors.is_some()
                && registry.packages[0].package.contributes.palettes.len() == 30
                && theme::tokens()
                    == theme::preview_theme_tokens(palette, this.dark, &this.settings)
        })?,
        "restart lost inspiration appearance or source colors"
    );
    completed.push("independent-process-restores-inspiration-selection-and-full-colors");
    Ok(())
}
