use super::*;

async fn hold(handle: AnyWindowHandle, position: Point<Pixels>, cx: &mut AsyncApp) -> Result<()> {
    theme_menus::move_pointer(handle, position, cx).await?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 32).await?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 8).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    aether_platform::terminal::testing::execute_command_files_without_terminal_app();
    let output = root.join("terminal-profile.txt");
    let missing = aether_core::Settings::local_path_value(&root.join("Missing.app"))?;
    let original = entity.update(cx, |this, cx| {
        let original = this.settings.clone();
        this.settings
            .values
            .insert("terminalApp".into(), missing.clone());
        cx.notify();
        original
    });
    polish::frames(handle, cx, 6).await?;
    ensure!(
        settings_position::present(handle, "terminal-default-icon", cx)?
            && !settings_position::present(handle, "terminal-active-icon", cx)?
            && entity.read_with(cx, |this, _| this.settings.values["terminalApp"] == missing),
        "missing application must use the default icon without switching terminal"
    );
    polish::capture(handle, "terminal-fallback", cx)?;
    completed.push("unavailable-terminal-keeps-profile-and-uses-default-glyph");
    entity.update(cx, |this, cx| {
        this.settings = original;
        this.set_setting("terminalOptions", json!(["Terminal", "iTerm", "Otty"]), cx);
        this.set_setting(
            "customTerminalCommand",
            json!("printf system > terminal-profile.txt"),
            cx,
        );
        this.set_setting(
            "terminalScripts",
            json!([{"enabled":true,"script":"printf row >> terminal-profile.txt"}]),
            cx,
        );
        this.set_setting("mode", json!("light"), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 12).await?;
    let button = theme_menus::bounds(handle, "open-terminal")?;
    let trigger_icon = theme_menus::bounds(handle, "terminal-active-icon")?;
    ensure!(
        trigger_icon.size == size(crate::theme::text_size(20.), crate::theme::text_size(20.)),
        "terminal icon must match the toolbar glyph size: {trigger_icon:?}"
    );
    theme_menus::right_click(handle, button.center(), cx).await?;
    polish::capture(handle, "quick-switch-light", cx)?;
    let popup = theme_menus::bounds(handle, "terminal-switcher")?;
    let actions = theme_menus::bounds(handle, "toolbar-actions")?;
    ensure!(
        (popup.size.height - actions.size.height).abs() <= px(1.),
        "terminal bar and toolbar heights differ: {popup:?} / {actions:?}"
    );
    ensure!(
        popup.top() >= button.bottom() && popup.right() <= px(1200.) && popup.left() >= px(0.),
        "terminal switcher clipped or overlaps the button: {popup:?} / {button:?}"
    );
    for i in 0..=3usize {
        let item = theme_menus::bounds(handle, ("terminal-quick", i))?;
        ensure!(
            popup.contains(&item.center()),
            "choice {i} outside switcher"
        );
    }
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 5).await?;
    ensure!(
        !settings_position::present(handle, "terminal-switcher", cx)?,
        "Escape left switcher open"
    );
    hold(handle, button.center(), cx).await?;
    ensure!(
        settings_position::present(handle, "terminal-switcher", cx)?,
        "hold did not open the switcher"
    );
    let first = theme_menus::bounds(handle, ("terminal-quick", 0usize))?;
    theme_menus::move_pointer(handle, first.center(), cx).await?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "quick-switch-hover", cx)?;
    click(handle, ("terminal-quick", 2usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let otty = store.load_settings()?;
    ensure!(
        otty.string("terminalApp") == "Otty"
            && !otty.has_terminal_startup("Otty")
            && !output.exists(),
        "hold or switching ran/inherited the previous profile"
    );
    if Path::new("/Applications/Otty.app").is_dir() {
        theme_menus::bounds(handle, "terminal-active-icon")?;
    }
    completed.push("native-icon-right-click-escape-and-hold-switch-without-launch");
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    polish::frames(handle, cx, 12).await?;
    category_settings::reveal_setting(handle, 2, "open-terminal-settings", cx)?;
    click(handle, "open-terminal-settings", cx)?;
    polish::frames(handle, cx, 20).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 1)?,
        "old shortcut did not open terminal settings"
    );
    category_settings::reveal_setting(handle, 1, "settings-edit-terminalArgs", cx)?;
    click(handle, "settings-edit-terminalArgs", cx)?;
    click(handle, "preference-value", cx)?;
    text(handle, "echo otty", cx)?;
    click(handle, "preference-save", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 1, "script-add", cx)?;
    click(handle, "script-add", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 1, ("script-command", 0usize), cx)?;
    click(handle, ("script-command", 0usize), cx)?;
    text(handle, "echo ready", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 1, "terminalCommandsEnabled", cx)?;
    click(handle, "terminalCommandsEnabled", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        !store.load_settings()?.bool("terminalCommandsEnabled"),
        "Otty startup switch did not persist"
    );
    category_settings::reveal_setting(handle, 1, ("terminal-choice", 0usize), cx)?;
    polish::frames(handle, cx, 8).await?;
    polish::capture(handle, "terminal-settings-otty", cx)?;
    click(handle, ("terminal-remove", 2usize), cx)?;
    theme_menus::bounds(handle, "confirm-terminal-removal")?;
    click(handle, ("terminal-choice", 0usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let system = store.load_settings()?;
    ensure!(
        system.string("terminalApp") == "Terminal"
            && system.bool("terminalCommandsEnabled")
            && system.string("terminalArgs").is_empty()
            && system.values["terminalScripts"][0]["script"]
                == "printf row >> terminal-profile.txt",
        "terminal settings overwrote the other app"
    );
    completed.push("per-app-command-script-and-enable-switch-with-removal-guard");
    click(handle, "settings-back-to-files", cx)?;
    click(handle, "open-terminal", cx)?;
    wait(handle, entity, cx, "only the selected startup runs", |_| {
        std::fs::read_to_string(&output).is_ok_and(|value| value == "systemrow")
    })
    .await?;
    completed.push("explicit-launch-executes-only-restored-profile");
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 15).await?;
    let button = theme_menus::bounds(handle, "open-terminal")?;
    theme_menus::right_click(handle, button.center(), cx).await?;
    click(handle, ("terminal-quick", 2usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    theme_menus::right_click(handle, button.center(), cx).await?;
    let plus = theme_menus::bounds(handle, ("terminal-quick", 3usize))?;
    let popup = theme_menus::bounds(handle, "terminal-switcher")?;
    let actions = theme_menus::bounds(handle, "toolbar-actions")?;
    ensure!(
        (popup.size.height - actions.size.height).abs() <= px(1.),
        "narrow terminal bar and toolbar heights differ: {popup:?} / {actions:?}"
    );
    ensure!(plus.right() <= px(900.), "plus clipped in narrow window");
    polish::capture(handle, "quick-switch-dark-otty", cx)?;
    click(handle, ("terminal-quick", 3usize), cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        aether_platform::dialogs::testing::is_open(),
        "plus did not open the picker"
    );
    aether_platform::dialogs::testing::cancel();
    polish::frames(handle, cx, 12).await?;
    ensure!(
        store.load_settings()?.string("terminalApp") == "Otty",
        "cancel lost the selected terminal"
    );
    completed.push("narrow-switcher-add-cancel-keeps-otty");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let mut settings = inspect(handle, entity, cx, |this, _, _| this.settings.clone())?;
    ensure!(
        settings.string("terminalApp") == "Otty"
            && settings.string("terminalArgs") == "echo otty"
            && !settings.bool("terminalCommandsEnabled")
            && settings.values["terminalScripts"][0]["script"] == "echo ready",
        "selected terminal or settings lost on restart"
    );
    settings.remember_terminal("Terminal", &[])?;
    ensure!(
        settings.string("terminalArgs").is_empty()
            && settings.string("customTerminalCommand") == "printf system > terminal-profile.txt"
            && settings.bool("terminalCommandsEnabled"),
        "inactive settings lost on restart"
    );
    completed.push("active-and-inactive-startup-profiles-survive-restart");
    Ok(())
}
