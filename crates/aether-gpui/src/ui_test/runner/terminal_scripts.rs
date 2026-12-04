use super::*;

async fn reveal(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    category_settings::reveal_setting(handle, 2, id, cx)?;
    polish::frames(handle, cx, 6).await
}

async fn command(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    index: usize,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    reveal(handle, ("script-command", index), cx).await?;
    click(handle, ("script-command", index), cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)?;
    settings_controls::saved(handle, entity, cx).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    polish::frames(handle, cx, 30).await?;
    category_settings::reveal_setting(handle, 2, "script-add", cx)?;
    click(handle, "script-add", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Add row must create an inline command field, not open a dialog"
    );
    category_settings::reveal_setting(handle, 2, ("script-command", 0usize), cx)?;
    click(handle, ("script-command", 0usize), cx)?;
    text(handle, "printf first", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalScripts"][0]["script"] == "printf first"
        )?,
        "Inline command did not save"
    );
    completed.push("terminal-script-add-creates-an-inline-row-and-saves-input");
    command(
        handle,
        entity,
        0,
        "printf 'first\\n' >> script-output.txt",
        cx,
    )
    .await?;
    for value in [
        "printf 'disabled\\n' >> script-output.txt",
        "printf 'last\\n' >> script-output.txt",
        "",
    ] {
        reveal(handle, "script-add", cx).await?;
        click(handle, "script-add", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        let index = inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["terminalScripts"]
                .as_array()
                .unwrap()
                .len()
                - 1
        })?;
        if !value.is_empty() {
            command(handle, entity, index, value, cx).await?;
        }
    }
    reveal(handle, ("script-enabled", 1usize), cx).await?;
    click(handle, ("script-enabled", 1usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalScripts"][1]["enabled"] == false
        )?,
        "row checkbox did not disable its command"
    );

    let before = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values["terminalScripts"].clone()
    })?;
    reveal(handle, ("script-file", 2usize), cx).await?;
    click(handle, ("script-file", 2usize), cx)?;
    polish::frames(handle, cx, 20).await?;
    ensure!(
        aether_platform_macos::dialogs::testing::is_open(),
        "row file button did not open the native picker"
    );
    aether_platform_macos::dialogs::testing::cancel();
    polish::frames(handle, cx, 10).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalScripts"] == before
        )?,
        "cancelling picker changed script rows"
    );
    let file = root.join("startup's file.sh");
    std::fs::write(&file, "printf 'file\\n' >> script-output.txt\n")?;
    aether_platform_macos::dialogs::testing::select_files_on_next_open(vec![file.clone()]);
    click(handle, ("script-file", 2usize), cx)?;
    wait(handle, entity, cx, "selected script file saved", |this| {
        this.settings.values["terminalScripts"][2]["script"]
            .as_str()
            .is_some_and(|s| s.starts_with("sh '"))
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    completed.push("each-row-picker-opens-cancels-and-saves-quoted-file-command");

    for (mode, width, height) in [("light", 1200., 800.), ("dark", 900., 600.)] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        handle.update(cx, |_, window, cx| {
            entity.read(cx).workspace_focus.clone().focus(window, cx)
        })?;
        polish::frames(handle, cx, 12).await?;
        reveal(handle, ("script-row", 0usize), cx).await?;
        let row = theme_menus::bounds(handle, ("script-row", 1usize))?;
        let field = theme_menus::bounds(handle, ("script-command", 1usize))?;
        let remove = theme_menus::bounds(handle, ("script-remove", 1usize))?;
        ensure!(
            field.size.width >= px(220.)
                && row.size.height <= px(56.)
                && remove.right() <= px(width)
                && row.top() >= px(50.)
                && row.bottom() <= px(height),
            "script row clips at {width}: {row:?} / {field:?}"
        );
        polish::capture(handle, &format!("terminal-scripts-{mode}-{width}"), cx)?;
    }
    click(handle, "settings-back-to-files", cx)?;
    aether_platform_macos::terminal::testing::execute_command_files_without_terminal_app();
    click(handle, "open-terminal", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::ExtensionRun))?,
        "startup commands did not require confirmation"
    );
    let preview = inspect(handle, entity, cx, |this, _, _| {
        this.extension.plan.as_ref().unwrap().preview()
    })?;
    ensure!(
        preview.find("first").unwrap() < preview.find("startup").unwrap()
            && !preview.contains("disabled")
            && !preview.contains("last"),
        "enabled rows were not previewed in order: {preview}"
    );
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        !root.join("script-output.txt").exists(),
        "cancelled terminal plan executed"
    );
    click(handle, "open-terminal", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "real startup command file execution",
        |_| root.join("script-output.txt").exists(),
    )
    .await?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        std::fs::read_to_string(root.join("script-output.txt"))? == "first\nfile\n",
        "commands were not executed in order or disabled/blank row ran"
    );
    completed.push(
        "confirmation-cancel-and-real-command-file-execution-respect-row-order-and-enabled-state",
    );

    entity.update(cx, |this, cx| {
        this.set_setting("terminalCommandsEnabled", json!(false), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "open-terminal", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?
            && std::fs::read_to_string(root.join("script-output.txt"))? == "first\nfile\n",
        "global disable still ran startup commands"
    );
    entity.update(cx, |this, cx| {
        this.set_setting("terminalCommandsEnabled", json!(true), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 2usize), cx)?;
    polish::frames(handle, cx, 20).await?;
    reveal(handle, ("script-remove", 0usize), cx).await?;
    click(handle, ("script-remove", 0usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    command(handle, entity, 0, "printf changed", cx).await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalScripts"]
                .as_array()
                .unwrap()
                .len()
                == 3
                && this.settings.values["terminalScripts"][0]["enabled"] == false
                && this.settings.values["terminalScripts"][1]["script"]
                    .as_str()
                    .unwrap()
                    .starts_with("sh '")
        )?,
        "deletion redirected editing or changed adjacent rows"
    );
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let exported = store.export_public()?;
    ensure!(
        exported["settings"]["terminalScripts"] == store.load_settings()?.values["terminalScripts"],
        "single configuration export omitted script rows"
    );
    completed.push("global-disable-delete-edit-and-single-document-export-preserve-row-state");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "persisted script rows", |this| {
        this.settings.values["terminalScripts"]
            .as_array()
            .is_some_and(|rows| rows.len() == 3)
    })
    .await?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["terminalScripts"][0]["script"] == "printf changed"
                && this.settings.values["terminalScripts"][0]["enabled"] == false
                && this.settings.values["terminalScripts"][2]["script"] == ""
        )?,
        "script row state did not survive restart"
    );
    completed.push("script-commands-disabled-state-order-and-blank-draft-survive-process-restart");
    Ok(())
}
