use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(2400.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    polish::frames(handle, cx, 3).await?;
    entity.update(cx, |this, cx| {
        this.set_setting(
            "terminalApp",
            aether_core::Settings::local_path_value(Path::new(
                "/System/Applications/Utilities/Terminal.app",
            ))
            .unwrap(),
            cx,
        );
    });
    wait(
        handle,
        entity,
        cx,
        "custom terminal preference saved",
        |this| !this.settings_saving && !this.settings_dirty,
    )
    .await?;
    polish::frames(handle, cx, 3).await?;
    let label = super::super::BOUNDS.with(|all| {
        all.borrow()
            .get(&(handle.window_id(), ElementId::from("terminal-current-app")))
            .copied()
    });
    ensure!(
        label.is_some(),
        "selected terminal app name is missing from Settings"
    );
    polish::capture(handle, "selected-terminal-name", cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("native picker AX tree unavailable")?;
    ensure!(
        tree.contains("/System/Applications/Utilities/Terminal.app"),
        "selected application path is not exposed in Settings"
    );
    completed.push("selected-custom-terminal-name-and-path-rendered");
    let before = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    let started = Instant::now();
    click(handle, "terminal-choose-app", cx)?;
    ensure!(
        started.elapsed() < Duration::from_secs(1),
        "picker blocked the GPUI event loop"
    );
    polish::frames(handle, cx, 30).await?;
    ensure!(
        aether_platform_macos::dialogs::testing::is_open(),
        "terminal picker did not open"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == before.values)?,
        "opening a picker changed Settings"
    );
    aether_platform_macos::dialogs::testing::cancel();
    polish::frames(handle, cx, 6).await?;
    ensure!(
        !aether_platform_macos::dialogs::testing::is_open(),
        "cancel left picker open"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == before.values)?,
        "cancelling changed Settings"
    );
    completed.push("terminal-picker-open-cancel-no-mutation-and-live-frames");
    for _ in 0..3 {
        click(handle, "terminal-choose-app", cx)?;
        polish::frames(handle, cx, 8).await?;
        ensure!(
            aether_platform_macos::dialogs::testing::is_open(),
            "repeated picker did not open"
        );
        aether_platform_macos::dialogs::testing::cancel();
        polish::frames(handle, cx, 6).await?;
    }
    completed.push("terminal-picker-reopens-after-cancellation");
    let before_home = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    category_settings::reveal_setting(handle, 1, "choose-default-home", cx)?;
    click(handle, "choose-default-home", cx)?;
    polish::frames(handle, cx, 15).await?;
    ensure!(
        aether_platform_macos::dialogs::testing::is_open(),
        "default home directory picker did not open"
    );
    aether_platform_macos::dialogs::testing::cancel();
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == before_home.values)?,
        "cancelling the default home picker changed settings"
    );
    category_settings::reveal_setting(handle, 1, "current-default-home", cx)?;
    click(handle, "current-default-home", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .local_path("defaultHomePath")
            == this.local_directory()
            && this.services.store.load_settings().is_ok_and(|saved| saved
                .local_path("defaultHomePath")
                == this.local_directory()))?,
        "Use current folder did not persist the default home path"
    );
    category_settings::reveal_setting(handle, 1, "settings-value-defaultHomePath", cx)?;
    let current_home = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string("defaultHomePath").to_owned()
    })?;
    ensure!(
        settings_controls::visible_value(handle, "settings-value-defaultHomePath", cx)?
            == current_home,
        "default home summary did not show the current directory"
    );
    settings_controls::no_text_inputs(handle, cx)?;
    category_settings::reveal_setting(handle, 1, "reset-default-home", cx)?;
    click(handle, "reset-default-home", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("defaultHomePath")
            == "aether://home")?,
        "default home reset did not return to the home dashboard"
    );
    completed.push("default-home-native-picker-cancel-current-directory-and-dashboard-reset");
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "choose-wallpaper", cx)?;
    let before_wallpaper = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    click(handle, "choose-wallpaper", cx)?;
    polish::frames(handle, cx, 15).await?;
    ensure!(
        aether_platform_macos::dialogs::testing::is_open(),
        "wallpaper file picker did not open"
    );
    aether_platform_macos::dialogs::testing::cancel();
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == before_wallpaper.values)?,
        "cancelling the wallpaper file picker changed settings"
    );
    completed.push("wallpaper-native-file-picker-cancels-without-changing-settings");
    for kind in 0..3 {
        let done = std::rc::Rc::new(std::cell::Cell::new(false));
        let completed = done.clone();
        entity.update(cx, |this, cx| {
            let selection = async move {
                use aether_platform_macos::dialogs;
                match kind {
                    0 => dialogs::choose_directory(Some(Path::new("/tmp")))
                        .await
                        .map(|path| path.into_iter().collect()),
                    1 => dialogs::choose_files(true, &["json"]).await,
                    _ => dialogs::save_file(Some(Path::new("/tmp")), "Aether-test.json")
                        .await
                        .map(|path| path.into_iter().collect()),
                }
            };
            this.native_dialog(selection, cx, move |_, result, _| {
                assert!(result.unwrap().is_empty(), "cancel returned selected paths");
                completed.set(true);
            });
        });
        polish::frames(handle, cx, 15).await?;
        ensure!(
            aether_platform_macos::dialogs::testing::is_open(),
            "sibling native picker did not open"
        );
        aether_platform_macos::dialogs::testing::cancel();
        polish::frames(handle, cx, 8).await?;
        ensure!(done.get(), "cancel did not deliver completion");
    }
    completed.push("directory-multiple-file-and-save-cancellation");
    Ok(())
}
