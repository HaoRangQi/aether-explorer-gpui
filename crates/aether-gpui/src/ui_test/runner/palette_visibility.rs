use super::*;
use crate::theme;
use aether_core::theme_plugins::ThemeRegistry;

async fn hidden(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .remove(&(handle.window_id(), "settings-palette-library-toggle".into()))
    });
    entity.update(cx, |_, cx| cx.notify());
    polish::frames(handle, cx, 12).await?;
    ensure!(
        theme_menus::bounds(handle, "settings-palette-library-toggle").is_err(),
        "hidden palette library still mounted"
    );
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("showMorePalettes"))?);
    category_settings::reveal_setting(handle, 0, "settings-palette-library-empty", cx)?;
    polish::capture(handle, "palettes-visible-default-empty", cx)?;
    completed.push("palette-library-visible-by-default-with-theme-plugin-guidance");
    theme_menus::install_fixture(handle, entity, cx).await?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    completed.push("installing-theme-exposes-palettes-without-an-extra-visibility-step");
    click(handle, ("settings-section", 8usize), cx)?;
    category_settings::reveal_setting(handle, 8, "showMorePalettes", cx)?;
    click(handle, "showMorePalettes", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    hidden(handle, entity, cx).await?;

    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let (second, other) =
        cx.update(|cx| crate::app::create_window(services, paths, location, None, true, cx))?;
    wait(second, &other, cx, "second window ready", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    theme_menus::enable_palette_library(handle, entity, cx).await?;
    wait(second, &other, cx, "visibility enabled broadcast", |this| {
        this.settings.bool("showMorePalettes")
    })
    .await?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    click(handle, theme_menus::palette_id(0), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("colorTextPrimary", "#203040".into(), cx)
    });
    theme_menus::saved(handle, entity, cx).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.values.clone(), theme::tokens())
    })?;
    polish::capture(handle, "palettes-enabled-library", cx)?;
    completed.push("plugin-switch-enables-real-palette-library-and-syncs-other-windows");

    click(handle, ("settings-section", 8usize), cx)?;
    category_settings::reveal_setting(handle, 8, "showMorePalettes", cx)?;
    click(handle, "showMorePalettes", cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "visibility disabled broadcast",
        |this| !this.settings.bool("showMorePalettes"),
    )
    .await?;
    let mut expected = before.0;
    expected.insert("showMorePalettes".into(), false.into());
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == expected
            && theme::tokens() == before.1)?,
        "hiding palettes changed settings or painted colors"
    );
    cx.update(|cx| second.update(cx, |_, window, _| window.remove_window()))?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(650.))))?;
    polish::frames(handle, cx, 16).await?;
    category_settings::reveal_setting(handle, 8, "settings-target-showMorePalettes", cx)?;
    polish::capture(handle, "palettes-switch-off-narrow", cx)?;
    hidden(handle, entity, cx).await?;
    polish::capture(handle, "palettes-hidden-selected-theme", cx)?;
    completed.push("switch-off-hides-library-and-preserves-complete-theme-and-overrides");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            !this.settings.bool("showMorePalettes")
                && this.settings.string("colorTextPrimary") == "#203040"
                && ThemeRegistry::from_settings(&this.settings)
                    .active_palette()
                    .is_some_and(|palette| {
                        palette.id == theme_menus::package().contributes.palettes[0].id
                    })
        })?,
        "restart lost hidden state, theme, or custom color"
    );
    click(handle, "settings", cx)?;
    hidden(handle, entity, cx).await?;
    theme_menus::enable_palette_library(handle, entity, cx).await?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    ensure!(theme_menus::bounds(handle, theme_menus::palette_id(0)).is_ok());
    polish::capture(handle, "palettes-restored-after-restart", cx)?;
    completed
        .push("independent-restart-keeps-hidden-library-theme-and-overrides-and-can-show-again");
    Ok(())
}
