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
