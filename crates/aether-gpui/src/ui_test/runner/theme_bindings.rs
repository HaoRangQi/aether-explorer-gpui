use super::*;
use crate::theme;

async fn settle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    theme_menus::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 16).await
}

fn top(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    category_settings::reveal_setting(handle, 0, ("appearance-mode", 1usize), cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme bootstrap", |this| {
        this.theme_binding_slot.is_some()
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(900.))))?;
    click(handle, "settings", cx)?;
    top(handle, cx)?;
    click(handle, ("appearance-mode", 1usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xFFFFFF
            && !this.dark)?,
        "light default is not white"
    );
    click(handle, ("appearance-mode", 2usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0 && this.dark)?,
        "dark default is not black"
    );
    polish::capture(handle, "bindings-default-dark", cx)?;
    completed.push("default-light-white-dark-black-switch-with-real-buttons");

    click(handle, ("appearance-mode", 1usize), cx)?;
    category_settings::reveal_setting(handle, 0, ("seed", 2usize), cx)?;
    click(handle, ("seed", 2usize), cx)?;
    settle(handle, entity, cx).await?;
    let sprout = inspect(handle, entity, cx, |_, _, _| theme::tokens())?;
    top(handle, cx)?;
    click(handle, ("appearance-mode", 2usize), cx)?;
    category_settings::reveal_setting(handle, 0, ("seed", 13usize), cx)?;
    click(handle, ("seed", 13usize), cx)?;
    settle(handle, entity, cx).await?;
    let graphite = inspect(handle, entity, cx, |_, _, _| theme::tokens())?;
    top(handle, cx)?;
    click(handle, ("appearance-mode", 1usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xC7EDCC
            && theme::tokens() == sprout)?,
        "light binding did not restore its exact appearance"
    );
    click(handle, "theme-bind-current-dark", cx)?;
    settle(handle, entity, cx).await?;
    click(handle, ("appearance-mode", 2usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xC7EDCC
            && theme::tokens() == sprout)?,
        "same palette changed when bound to another theme"
    );
    ensure!(sprout != graphite);
    completed.push("independent-bindings-and-identical-palette-paint-across-slots");

    theme_menus::install_fixture(handle, entity, cx).await?;
    theme_menus::reveal_palette(handle, entity, 9, cx).await?;
    click(handle, theme_menus::palette_id(9), cx)?;
    settle(handle, entity, cx).await?;
    let exact = inspect(handle, entity, cx, |_, _, _| theme::tokens())?;
    top(handle, cx)?;
    click(handle, "theme-bind-current-light", cx)?;
    click(handle, ("appearance-mode", 1usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |_, _, _| theme::tokens() == exact)?,
        "plugin palette recolored after mode switch"
    );
    polish::capture(handle, "bindings-elegance-settings", cx)?;
    completed.push("elegance-whole-palette-binding-does-not-recolor");

    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Bound midnight", cx)?;
    key(handle, "enter", cx)?;
    settle(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, ("seed", 0usize), cx)?;
    click(handle, ("seed", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, ("apply-palette", 0usize), cx)?;
    click(handle, ("apply-palette", 0usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| theme::tokens() == exact
            && this.settings.theme_bindings().unwrap().light.name
                == "Bound midnight")?,
        "custom palette did not bind and restore"
    );
    completed.push("saved-custom-palette-binds-with-complete-color-snapshot");

    top(handle, cx)?;
    click(handle, ("appearance-mode", 3usize), cx)?;
    settle(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-edit-themeLightTime", cx)?;
    click(handle, "settings-edit-themeLightTime", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "25:00", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_some()
            && this.settings.string("themeLightTime") == "07:00")?,
        "invalid scheduled time was accepted"
    );
    key(handle, "escape", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("themeLightTime", "22:30".into(), cx);
        this.set_setting("themeDarkTime", "06:15".into(), cx);
    });
    settle(handle, entity, cx).await?;
    top(handle, cx)?;
    polish::capture(handle, "bindings-schedule-settings", cx)?;
    completed.push("schedule-controls-validate-and-cross-midnight-preferences-persist");

    entity.update(cx, |this, cx| {
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("listZoom", 50.into(), cx);
        this.set_setting("listDensity", "ultra".into(), cx);
    });
    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-1", cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.row_pitch() >= 24.
            && this.settings.number("listZoom") == 50.)?,
        "50% list geometry invalid"
    );
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    polish::capture(handle, "bindings-elegance-list-50", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("accentColor", "#FFFFFF".into(), cx)
    });
    settle(handle, entity, cx).await?;
    polish::capture(handle, "bindings-white-list-50", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("accentColor", "#000000".into(), cx)
    });
    settle(handle, entity, cx).await?;
    polish::capture(handle, "bindings-black-list-50", cx)?;
    completed.push("fifty-percent-list-renders-and-remains-interactive-in-light-dark-elegance");
    entity.update(cx, |this, cx| {
        this.set_setting("accentColor", "#C7EDCC".into(), cx)
    });
    settle(handle, entity, cx).await?;
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "binding reload", |this| {
        this.theme_binding_slot.is_some()
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xC7EDCC
            && !this.dark
            && this.settings.number("listZoom") == 50.
            && this.settings.string("themeLightTime") == "22:30")?,
        "bindings or schedule did not survive independent process reload"
    );
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| theme::active_palette(
            &this.settings
        )
        .is_some_and(|p| p.id == "star-sage"))?,
        "dark plugin binding did not survive restart"
    );
    completed.push("independent-process-reload-preserves-both-bindings-schedule-and-list-floor");
    Ok(())
}
