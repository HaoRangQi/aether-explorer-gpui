use super::*;
use aether_core::{Location, menu_plugins::MenuRegistry};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "maintenance fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    ensure!(!inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("useSystemContextMenu"))?);
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, "menu-install:official.system-context-menu", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            !this.settings.bool("useSystemContextMenu")
                && MenuRegistry::from_settings(&this.settings).uses_system_menu()
        })?,
        "installing the menu plugin replaced MD menus"
    );
    completed.push("fresh-profile-and-installed-menu-provider-retain-md-style");

    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-menu-system", cx)?;
    click(handle, "settings-menu-system", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .settings
        .bool("useSystemContextMenu"))?);
    click(handle, "settings-menu-material", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        !this.settings.bool("useSystemContextMenu")
            && this
                .services
                .store
                .load_settings()
                .is_ok_and(|s| !s.bool("useSystemContextMenu"))
            && MenuRegistry::from_settings(&this.settings).uses_system_menu()
    })?);
    polish::capture(handle, "context-menu-md-choice", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 12).await?;
    category_settings::reveal_setting(handle, 0, "settings-menu-material", cx)?;
    polish::capture(handle, "context-menu-narrow", cx)?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    for id in ["settings-menu-material", "settings-menu-system"] {
        let b = theme_menus::bounds(handle, id)?;
        ensure!(
            b.left() >= px(0.)
                && b.right() <= viewport.width
                && b.top() >= px(0.)
                && b.bottom() <= viewport.height,
            "clipped control {id}: {b:?}"
        );
    }
    completed
        .push("explicit-md-system-choice-persists-and-remains-discoverable-in-narrow-settings");

    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 12).await?;
    category_settings::select_section(handle, entity, 5, cx).await?;
    category_settings::reveal_setting(handle, 5, "reset-preferences-global", cx)?;
    let reset = theme_menus::bounds(handle, "reset-preferences-global")?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        reset.bottom() <= viewport.height,
        "restore initial settings is not visible in the system group: {reset:?}"
    );

    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let (second, other) = cx.update(|cx| {
        crate::app::create_window(services.clone(), paths, location, None, true, cx)
    })?;
    wait(second, &other, cx, "second reset window", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    services
        .store
        .set_favorite(&Location::Local(root.into()), true)?;
    services.store.assign_tags(
        &Location::Local(root.join("alpha.txt")),
        &["keep-reset-tag".into()],
    )?;
    let wallpaper = root.join("reset-wallpaper.png");
    image::RgbaImage::from_pixel(1200, 800, image::Rgba([25, 80, 230, 255])).save(&wallpaper)?;
    let wallpaper_value = aether_core::Settings::local_path_value(&wallpaper)?;
    entity.update(cx, |this, cx| {
        this.set_setting("wallpaperUrl", wallpaper_value, cx);
        this.set_setting("fontSize", 18.into(), cx);
        this.set_setting("useSystemContextMenu", true.into(), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    wait(second, &other, cx, "reset fixture broadcast", |this| {
        this.settings.number("fontSize") == 18.
    })
    .await?;
    wait(
        handle,
        entity,
        cx,
        "reset fixture wallpaper loaded",
        |this| this.assets.wallpaper.is_some(),
    )
    .await?;
    let public = services.store.export_public()?;
    let code = services.store.load_code_plugins()?;
    let profiles = services.store.load_workbench_profiles()?;
    let before = services.store.load_settings()?;
    category_settings::reveal_setting(handle, 5, "reset-preferences-global", cx)?;
    click(handle, "reset-preferences-global", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| matches!(
        this.dialog,
        Some(Dialog::ResetPreferences(_))
    ))?);
    polish::capture(handle, "restore-initial-confirm", cx)?;
    key(handle, "escape", cx)?;
    ensure!(services.store.load_settings()?.values == before.values);
    category_settings::reveal_setting(handle, 5, "reset-preferences-global", cx)?;
    click(handle, "reset-preferences-global", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(services.store.load_settings()?.revision == before.revision);
    completed.push("initial-settings-review-escape-and-cancel-make-no-writes");

    category_settings::reveal_setting(handle, 5, "reset-preferences-global", cx)?;
    click(handle, "reset-preferences-global", cx)?;
    other.update(cx, |this, cx| this.set_setting("fontSize", 16.into(), cx));
    settings_controls::saved(second, &other, cx).await?;
    wait(
        handle,
        entity,
        cx,
        "changed settings in reset review",
        |this| this.settings.number("fontSize") == 16.,
    )
    .await?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .dialog_error
        .is_some()
        && !this.dialog_busy)?);
    ensure!(services.store.load_settings()?.number("fontSize") == 16.);
    click(handle, "dialog-cancel", cx)?;
    completed.push("stale-initialization-review-cannot-overwrite-another-window");

    category_settings::reveal_setting(handle, 5, "reset-preferences-global", cx)?;
    click(handle, "reset-preferences-global", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "initial settings restored", |this| {
        this.dialog.is_none() && !this.settings_saving && this.settings.number("fontSize") == 14.
    })
    .await?;
    wait(second, &other, cx, "reset reaches second window", |this| {
        this.settings.number("fontSize") == 14.
            && this.settings.string("wallpaperUrl").is_empty()
            && !this.settings.bool("useSystemContextMenu")
    })
    .await?;
    wait(handle, entity, cx, "reset releases wallpaper", |this| {
        this.assets.wallpaper.is_none() && this.assets.wallpaper_source().is_none()
    })
    .await?;
    let saved = services.store.load_settings()?;
    ensure!(saved.values == aether_core::Settings::default().values);
    let after = services.store.export_public()?;
    for key in ["favorites", "recentItems", "tagAssignments", "connections"] {
        ensure!(public[key] == after[key], "reset changed {key}");
    }
    ensure!(services.store.load_code_plugins()?.installed == code.installed);
    ensure!(services.store.load_workbench_profiles()?.profiles == profiles.profiles);
    ensure!(std::fs::read(root.join("alpha.txt"))? == b"alpha fixture\n");
    ensure!(inspect(handle, entity, cx, |this, _, _| !this
        .show_preview
        && this.error.is_none())?);
    polish::capture(handle, "restore-initial-complete", cx)?;
    completed
        .push("confirmed-reset-restores-defaults-broadcasts-and-preserves-files-and-user-records");
    cx.update(|cx| second.update(cx, |_, window, _| window.remove_window()))?;
    Ok(())
}
