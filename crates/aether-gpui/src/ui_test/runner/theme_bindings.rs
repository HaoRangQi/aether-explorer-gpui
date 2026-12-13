use super::*;
use crate::theme;
use gpui_kit::test::TestWindowExt as _;

fn time_button(handle: AnyWindowHandle, part: &'static str, cx: &mut AsyncApp) -> Result<()> {
    let id = ElementId::NamedChild(ElementId::from("theme-time").into(), part.into());
    let position = handle
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window
                .try_find(id)
                .filter(|element| element.visible())
                .map(|element| element.bounds().center())
        })?
        .with_context(|| format!("missing Material time picker button: {part}"))?;
    pointer(handle, position, Modifiers::default(), 1, cx)
}

fn enter_time(handle: AnyWindowHandle, digits: [&'static str; 4], cx: &mut AsyncApp) -> Result<()> {
    time_button(handle, "mode", cx)?;
    for digit in digits {
        key(handle, digit, cx)?;
    }
    Ok(())
}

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
    let mode_card = theme_menus::bounds(handle, "settings-card-mode")?;
    let colors_card = theme_menus::bounds(handle, "settings-card-colors")?;
    let icons = theme_menus::bounds(handle, "settings-icons-default")?;
    let layout = theme_menus::bounds(handle, "settings-card-layout")?;
    let light_slot = theme_menus::bounds(handle, "theme-binding-slot-light")?;
    let dark_slot = theme_menus::bounds(handle, "theme-binding-slot-dark")?;
    let light_name = theme_menus::bounds(handle, "theme-binding-name-light")?;
    let dark_name = theme_menus::bounds(handle, "theme-binding-name-dark")?;
    let light_action = theme_menus::bounds(handle, "theme-bind-current-light")?;
    let dark_action = theme_menus::bounds(handle, "theme-bind-current-dark")?;
    ensure!(
        mode_card.top() < colors_card.top()
            && colors_card.top() < icons.top()
            && icons.top() < layout.top(),
        "appearance order must keep theme and palette before icons and file layout"
    );
    ensure!(
        (light_slot.top() - dark_slot.top()).abs() <= px(2.)
            && dark_slot.left() > light_slot.right()
            && light_name.top() >= light_slot.top()
            && dark_name.top() >= dark_slot.top()
            && light_name.right() <= light_slot.right()
            && dark_name.right() <= dark_slot.right()
            && (light_name.center().y - dark_name.center().y).abs() <= px(2.)
            && light_action.left() >= light_name.right()
            && dark_action.left() >= dark_name.right(),
        "light and dark bindings must be distinct aligned groups with actions beside their palette names"
    );
    completed.push(
        "appearance-theme-and-palette-lead-icons-and-layout; bindings-are-distinct-aligned-groups",
    );
    click(handle, ("appearance-mode", 1usize), cx)?;
    settle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xFFFFFF
            && !this.dark)?,
        "light default is not white"
    );
    polish::capture(handle, "bindings-default-light", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(840.), px(700.))))?;
    polish::frames(handle, cx, 5).await?;
    top(handle, cx)?;
    let narrow_light = theme_menus::bounds(handle, "theme-binding-slot-light")?;
    let narrow_dark = theme_menus::bounds(handle, "theme-binding-slot-dark")?;
    ensure!(
        narrow_dark.top() > narrow_light.bottom() && narrow_light.left() == narrow_dark.left(),
        "bindings should wrap as whole groups in a narrow window: {narrow_light:?} {narrow_dark:?}"
    );
    polish::capture(handle, "bindings-narrow-light", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(900.))))?;
    polish::frames(handle, cx, 5).await?;
    top(handle, cx)?;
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
    let (initial_time, format) = inspect(handle, entity, cx, |this, _, cx| {
        let picker = this.settings_search.theme_time.as_ref().unwrap().read(cx);
        (picker.time(), picker.current_format())
    })?;
    ensure!(
        initial_time.hour() == 7
            && initial_time.minute() == 0
            && format == gpui_kit_material::prelude::TimeFormat::TwentyFourHour,
        "time picker must start at the stored value in 24-hour mode"
    );
    time_button(handle, "minute", cx)?;
    polish::capture(handle, "bindings-time-picker", cx)?;
    enter_time(handle, ["0", "7", "0", "2"], cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .settings_search
            .theme_time
            .as_ref()
            .unwrap()
            .read(cx)
            .time()
            .minute())?
            == 2,
        "time picker did not edit its selected minute"
    );
    time_button(handle, "confirm", cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.settings.string("themeLightTime") == "07:02")?,
        "confirmed time was not saved through Settings"
    );
    let saved_revision = inspect(handle, entity, cx, |this, _, _| {
        this.services
            .store
            .load_settings()
            .map(|settings| settings.revision)
    })??;

    category_settings::reveal_setting(handle, 0, "settings-edit-themeLightTime", cx)?;
    click(handle, "settings-edit-themeLightTime", cx)?;
    enter_time(handle, ["0", "7", "0", "3"], cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .settings_search
            .theme_time
            .as_ref()
            .unwrap()
            .read(cx)
            .time()
            .minute())?
            == 3,
        "time picker cancel fixture did not change the draft"
    );
    time_button(handle, "cancel", cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none()
            && this.settings.string("themeLightTime") == "07:02")?
            && inspect(handle, entity, cx, |this, _, _| this
                .services
                .store
                .load_settings()
                .is_ok_and(|settings| settings.revision == saved_revision))?,
        "cancelling a time edit must leave the stored time and revision unchanged"
    );

    category_settings::reveal_setting(handle, 0, "settings-edit-themeLightTime", cx)?;
    click(handle, "settings-edit-themeLightTime", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .settings_search
            .theme_time
            .as_ref()
            .unwrap()
            .read(cx)
            .time()
            .minute())?
            == 2,
        "reopened picker did not restore the stored time"
    );
    time_button(handle, "confirm", cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(|settings| settings.revision == saved_revision))?,
        "confirming the unchanged time must not write a redundant setting"
    );
    click(handle, "settings-edit-themeLightTime", cx)?;
    enter_time(handle, ["1", "9", "0", "0"], cx)?;
    time_button(handle, "confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_some()
            && this.settings.string("themeLightTime") == "07:02"
            && this.dialog.is_some())?,
        "matching start times must keep the picker open without changing settings"
    );
    time_button(handle, "cancel", cx)?;
    for (field, digits) in [
        ("themeLightTime", ["2", "2", "3", "0"]),
        ("themeDarkTime", ["0", "6", "1", "5"]),
    ] {
        let id = format!("settings-edit-{field}");
        category_settings::reveal_setting(handle, 0, id.clone(), cx)?;
        click(handle, id, cx)?;
        enter_time(handle, digits, cx)?;
        time_button(handle, "confirm", cx)?;
        theme_menus::saved(handle, entity, cx).await?;
    }
    settle(handle, entity, cx).await?;
    top(handle, cx)?;
    polish::capture(handle, "bindings-schedule-settings", cx)?;
    completed.push("time-picker-edits-saves-cancels-restores-and-no-ops-on-the-same-time");
    completed.push("cross-midnight-schedule-preferences-persist");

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
            && this.settings.string("themeLightTime") == "22:30"
            && this.settings.string("themeDarkTime") == "06:15")?,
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
